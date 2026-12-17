package server

import (
	"net/http"
)

func (s *Server) handleAuthStatus(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{
		"authEnabled":   s.auth.AuthEnabled(),
		"authenticated": s.auth.IsAuthenticated(r),
		"fromEnv":       s.auth.FromEnv(),
	})
}

func (s *Server) handleAuthLogin(w http.ResponseWriter, r *http.Request) {
	if !s.auth.AuthEnabled() {
		writeJSON(w, http.StatusOK, map[string]any{"ok": true, "authEnabled": false})
		return
	}
	var req struct {
		Secret string `json:"secret"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid request body")
		return
	}
	if !s.auth.VerifySecret(req.Secret) {
		writeError(w, http.StatusUnauthorized, "invalid secret")
		return
	}
	s.auth.IssueSessionCookie(w, r)
	writeJSON(w, http.StatusOK, map[string]any{"ok": true})
}

func (s *Server) handleAuthLogout(w http.ResponseWriter, r *http.Request) {
	s.auth.ClearSessionCookie(w, r)
	writeJSON(w, http.StatusOK, map[string]any{"ok": true})
}

func (s *Server) handleChangeSecret(w http.ResponseWriter, r *http.Request) {
	var req struct {
		CurrentSecret string `json:"currentSecret"`
		NewSecret     string `json:"newSecret"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid request body")
		return
	}
	if err := s.auth.ChangeSecret(req.CurrentSecret, req.NewSecret); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	s.auth.IssueSessionCookie(w, r)
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":      true,
		"fromEnv": s.auth.FromEnv(),
	})
}
