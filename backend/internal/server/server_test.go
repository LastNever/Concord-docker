package server

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"github.com/LastNever/concord-client/backend/internal/auth"
	"github.com/LastNever/concord-client/backend/internal/config"
	"github.com/LastNever/concord-client/backend/internal/core"
	"github.com/LastNever/concord-client/backend/internal/store"
)

func newTestServer(t *testing.T, clashBackendAddr string) (*Server, *auth.Manager) {
	t.Helper()
	dir := t.TempDir()
	cfg := config.AppConfig{
		DataDir:    dir,
		ConcordDir: dir + "/concord",
		StateDir:   dir + "/state",
		WebSecret:  "test-secret-123",
		ConcordBin: "nonexistent-concord-bin",
		CoreAddr:   clashBackendAddr,
		Version:    "test",
	}
	st, err := store.New(cfg.StateDir)
	if err != nil {
		t.Fatalf("store.New: %v", err)
	}
	authMgr, err := auth.NewManager(cfg.StateDir, cfg.WebSecret, false)
	if err != nil {
		t.Fatalf("auth.NewManager: %v", err)
	}
	coreMgr, err := core.NewManager(cfg, st)
	if err != nil {
		t.Fatalf("core.NewManager: %v", err)
	}
	srv, err := New(authMgr, st, coreMgr)
	if err != nil {
		t.Fatalf("server.New: %v", err)
	}
	return srv, authMgr
}

func TestHealthzAndAuthFlow(t *testing.T) {
	srv, _ := newTestServer(t, "127.0.0.1:19090")

	// 1. /healthz is public
	rec := httptest.NewRecorder()
	srv.Handler().ServeHTTP(rec, httptest.NewRequest(http.MethodGet, "/healthz", nil))
	if rec.Code != http.StatusOK {
		t.Fatalf("/healthz status = %d, want 200", rec.Code)
	}

	// 2. Protected API returns 401 without auth
	rec = httptest.NewRecorder()
	srv.Handler().ServeHTTP(rec, httptest.NewRequest(http.MethodGet, "/api/v1/core/status", nil))
	if rec.Code != http.StatusUnauthorized {
		t.Fatalf("unauthed status = %d, want 401", rec.Code)
	}

	// 3. Login sets HttpOnly cookie
	loginBody := bytes.NewBufferString(`{"secret":"test-secret-123"}`)
	rec = httptest.NewRecorder()
	srv.Handler().ServeHTTP(rec, httptest.NewRequest(http.MethodPost, "/api/v1/auth/login", loginBody))
	if rec.Code != http.StatusOK {
		t.Fatalf("login status = %d, want 200", rec.Code)
	}
	cookies := rec.Result().Cookies()
	if len(cookies) == 0 {
		t.Fatal("login did not set session cookie")
	}

	// 4. Protected API succeeds with session cookie
	req := httptest.NewRequest(http.MethodGet, "/api/v1/core/status", nil)
	req.AddCookie(cookies[0])
	rec = httptest.NewRecorder()
	srv.Handler().ServeHTTP(rec, req)
	if rec.Code != http.StatusOK {
		t.Fatalf("authed status = %d, want 200", rec.Code)
	}
	var status map[string]any
	if err := json.Unmarshal(rec.Body.Bytes(), &status); err != nil {
		t.Fatalf("decode status: %v", err)
	}
	if status["controlVersion"] != "test" {
		t.Errorf("controlVersion = %v, want test", status["controlVersion"])
	}
}

func TestClashReverseProxyInjectsInternalSecret(t *testing.T) {
	var seenAuth string
	var seenPath string
	fakeCore := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		seenAuth = r.Header.Get("Authorization")
		seenPath = r.URL.Path
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"version":"0.1.0+3","meta":true}`))
	}))
	defer fakeCore.Close()

	addr := strings.TrimPrefix(fakeCore.URL, "http://")
	srv, _ := newTestServer(t, addr)

	req := httptest.NewRequest(http.MethodGet, "/api/clash/version", nil)
	req.Header.Set("Authorization", "Bearer test-secret-123")
	rec := httptest.NewRecorder()
	srv.Handler().ServeHTTP(rec, req)

	if rec.Code != http.StatusOK {
		t.Fatalf("proxy status = %d, body = %s", rec.Code, rec.Body.String())
	}
	if seenPath != "/version" {
		t.Errorf("upstream path = %q, want /version", seenPath)
	}
	if !strings.HasPrefix(seenAuth, "Bearer ") || seenAuth == "Bearer test-secret-123" {
		t.Errorf("proxy should inject internal core secret, got %q", seenAuth)
	}
}
