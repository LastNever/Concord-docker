package auth

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"
)

func TestAuthLifecycle(t *testing.T) {
	dir := t.TempDir()
	mgr, err := NewManager(dir, "", false)
	if err != nil {
		t.Fatalf("NewManager: %v", err)
	}
	if !mgr.AuthEnabled() || !mgr.GeneratedNew() {
		t.Fatalf("expected auth enabled and newly generated secret")
	}
	secret := mgr.CurrentSecret()
	if len(secret) < 16 {
		t.Fatalf("generated secret too short: %q", secret)
	}

	// Secret file persisted
	if _, err := os.Stat(filepath.Join(dir, "web_secret")); err != nil {
		t.Fatalf("web_secret file missing: %v", err)
	}

	// Unauthenticated request rejected
	req := httptest.NewRequest(http.MethodGet, "/api/v1/profiles", nil)
	if mgr.IsAuthenticated(req) {
		t.Fatal("expected unauthenticated request to fail")
	}

	// Bearer token accepted
	reqBearer := httptest.NewRequest(http.MethodGet, "/api/v1/profiles", nil)
	reqBearer.Header.Set("Authorization", "Bearer "+secret)
	if !mgr.IsAuthenticated(reqBearer) {
		t.Fatal("expected valid bearer token to authenticate")
	}

	// Session cookie issued and verified
	rec := httptest.NewRecorder()
	mgr.IssueSessionCookie(rec, req)
	cookies := rec.Result().Cookies()
	if len(cookies) == 0 || cookies[0].Name != SessionCookieName || !cookies[0].HttpOnly {
		t.Fatalf("expected HttpOnly session cookie, got %+v", cookies)
	}
	reqCookie := httptest.NewRequest(http.MethodGet, "/api/v1/profiles", nil)
	reqCookie.AddCookie(cookies[0])
	if !mgr.IsAuthenticated(reqCookie) {
		t.Fatal("expected valid session cookie to authenticate")
	}

	// ChangeSecret invalidates old cookie
	if err := mgr.ChangeSecret(secret, "new-super-secret-2026"); err != nil {
		t.Fatalf("ChangeSecret: %v", err)
	}
	if mgr.IsAuthenticated(reqCookie) {
		t.Fatal("old session cookie should be invalidated after secret change")
	}
	if !mgr.VerifySecret("new-super-secret-2026") {
		t.Fatal("new secret should verify")
	}
}

func TestNoAuthMode(t *testing.T) {
	mgr, err := NewManager(t.TempDir(), "", true)
	if err != nil {
		t.Fatalf("NewManager: %v", err)
	}
	if mgr.AuthEnabled() {
		t.Fatal("expected auth disabled")
	}
	req := httptest.NewRequest(http.MethodGet, "/api/v1/profiles", nil)
	if !mgr.IsAuthenticated(req) {
		t.Fatal("expected all requests allowed in no-auth mode")
	}
}
