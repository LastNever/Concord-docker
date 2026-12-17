package auth

import (
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"
)

const (
	SessionCookieName = "concord_session"
	sessionTTL        = 7 * 24 * time.Hour
)

// Manager handles Web UI authentication using either an HttpOnly signed session cookie
// or a Bearer token matching the active secret.
type Manager struct {
	mu           sync.RWMutex
	secret       string
	secretFile   string
	fromEnv      bool
	noAuth       bool
	generatedNew bool
}

// NewManager initializes authentication state.
// Priority: CONCORD_NO_AUTH -> CONCORD_WEB_SECRET env -> <stateDir>/web_secret -> newly generated secret.
func NewManager(stateDir string, envSecret string, noAuth bool) (*Manager, error) {
	if err := os.MkdirAll(stateDir, 0o755); err != nil {
		return nil, fmt.Errorf("create state dir: %w", err)
	}
	secretFile := filepath.Join(stateDir, "web_secret")
	m := &Manager{
		secretFile: secretFile,
		noAuth:     noAuth,
	}

	if noAuth {
		return m, nil
	}

	if strings.TrimSpace(envSecret) != "" {
		m.secret = strings.TrimSpace(envSecret)
		m.fromEnv = true
		return m, nil
	}

	if data, err := os.ReadFile(secretFile); err == nil {
		if s := strings.TrimSpace(string(data)); s != "" {
			m.secret = s
			return m, nil
		}
	}

	generated, err := GenerateRandomSecret(18)
	if err != nil {
		return nil, fmt.Errorf("generate secret: %w", err)
	}
	if err := os.WriteFile(secretFile, []byte(generated+"\n"), 0o600); err != nil {
		return nil, fmt.Errorf("write web_secret: %w", err)
	}
	m.secret = generated
	m.generatedNew = true
	return m, nil
}

// GenerateRandomSecret creates a URL-safe high-entropy secret.
func GenerateRandomSecret(numBytes int) (string, error) {
	b := make([]byte, numBytes)
	if _, err := rand.Read(b); err != nil {
		return "", err
	}
	return base64.RawURLEncoding.EncodeToString(b), nil
}

// AuthEnabled returns true when authentication is active.
func (m *Manager) AuthEnabled() bool {
	m.mu.RLock()
	defer m.mu.RUnlock()
	return !m.noAuth
}

// GeneratedNew returns true if a fresh secret was auto-generated on this startup.
func (m *Manager) GeneratedNew() bool {
	m.mu.RLock()
	defer m.mu.RUnlock()
	return m.generatedNew
}

// FromEnv returns true if the initial secret came from CONCORD_WEB_SECRET.
func (m *Manager) FromEnv() bool {
	m.mu.RLock()
	defer m.mu.RUnlock()
	return m.fromEnv
}

// CurrentSecret returns the active secret (only for startup banner logging).
func (m *Manager) CurrentSecret() string {
	m.mu.RLock()
	defer m.mu.RUnlock()
	return m.secret
}

// VerifySecret checks a candidate secret in constant time.
func (m *Manager) VerifySecret(candidate string) bool {
	m.mu.RLock()
	defer m.mu.RUnlock()
	if m.noAuth {
		return true
	}
	if len(candidate) == 0 || len(m.secret) == 0 {
		return false
	}
	return subtle.ConstantTimeCompare([]byte(candidate), []byte(m.secret)) == 1
}

// ChangeSecret updates the active secret and persists it to disk.
func (m *Manager) ChangeSecret(currentSecret, newSecret string) error {
	newSecret = strings.TrimSpace(newSecret)
	if len(newSecret) < 6 {
		return errors.New("new secret must be at least 6 characters")
	}
	m.mu.Lock()
	defer m.mu.Unlock()
	if !m.noAuth {
		if subtle.ConstantTimeCompare([]byte(currentSecret), []byte(m.secret)) != 1 {
			return errors.New("current secret is incorrect")
		}
	}
	if err := os.WriteFile(m.secretFile, []byte(newSecret+"\n"), 0o600); err != nil {
		return fmt.Errorf("persist web_secret: %w", err)
	}
	m.secret = newSecret
	m.generatedNew = false
	return nil
}

// IssueSessionCookie sets an HttpOnly HMAC-signed session cookie on the response.
func (m *Manager) IssueSessionCookie(w http.ResponseWriter, r *http.Request) {
	m.mu.RLock()
	secret := m.secret
	m.mu.RUnlock()

	exp := time.Now().Add(sessionTTL).Unix()
	token := signToken(secret, exp)

	secure := r.TLS != nil || strings.EqualFold(r.Header.Get("X-Forwarded-Proto"), "https")
	http.SetCookie(w, &http.Cookie{
		Name:     SessionCookieName,
		Value:    token,
		Path:     "/",
		HttpOnly: true,
		Secure:   secure,
		SameSite: http.SameSiteLaxMode,
		MaxAge:   int(sessionTTL.Seconds()),
	})
}

// ClearSessionCookie removes the session cookie.
func (m *Manager) ClearSessionCookie(w http.ResponseWriter, r *http.Request) {
	secure := r.TLS != nil || strings.EqualFold(r.Header.Get("X-Forwarded-Proto"), "https")
	http.SetCookie(w, &http.Cookie{
		Name:     SessionCookieName,
		Value:    "",
		Path:     "/",
		HttpOnly: true,
		Secure:   secure,
		SameSite: http.SameSiteLaxMode,
		MaxAge:   -1,
	})
}

// IsAuthenticated checks whether a request holds a valid session cookie, Bearer token, or token query param.
func (m *Manager) IsAuthenticated(r *http.Request) bool {
	m.mu.RLock()
	noAuth := m.noAuth
	secret := m.secret
	m.mu.RUnlock()

	if noAuth {
		return true
	}

	// 1. Authorization: Bearer <secret>
	if authHeader := strings.TrimSpace(r.Header.Get("Authorization")); authHeader != "" {
		if len(authHeader) > 7 && strings.EqualFold(authHeader[:7], "Bearer ") {
			token := strings.TrimSpace(authHeader[7:])
			if subtle.ConstantTimeCompare([]byte(token), []byte(secret)) == 1 {
				return true
			}
		}
	}

	// 2. HttpOnly signed session cookie
	if cookie, err := r.Cookie(SessionCookieName); err == nil && cookie.Value != "" {
		if verifyToken(secret, cookie.Value, time.Now()) {
			return true
		}
	}

	// 3. Optional ?token=<secret> for WebSocket clients that cannot set custom headers
	if qToken := strings.TrimSpace(r.URL.Query().Get("token")); qToken != "" {
		if subtle.ConstantTimeCompare([]byte(qToken), []byte(secret)) == 1 {
			return true
		}
	}

	return false
}

func signToken(secret string, exp int64) string {
	payload := strconv.FormatInt(exp, 10)
	mac := hmac.New(sha256.New, []byte(secret))
	mac.Write([]byte("concord-webui-session:"))
	mac.Write([]byte(payload))
	sig := hex.EncodeToString(mac.Sum(nil))
	return payload + "." + sig
}

func verifyToken(secret, token string, now time.Time) bool {
	parts := strings.Split(token, ".")
	if len(parts) != 2 {
		return false
	}
	exp, err := strconv.ParseInt(parts[0], 10, 64)
	if err != nil || exp <= now.Unix() {
		return false
	}
	expected := signToken(secret, exp)
	return subtle.ConstantTimeCompare([]byte(token), []byte(expected)) == 1
}
