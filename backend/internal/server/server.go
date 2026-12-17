package server

import (
	"encoding/json"
	"io/fs"
	"net/http"
	"path"
	"strings"

	"github.com/LastNever/Concord-docker/backend/internal/auth"
	"github.com/LastNever/Concord-docker/backend/internal/core"
	"github.com/LastNever/Concord-docker/backend/internal/store"
	"github.com/LastNever/Concord-docker/backend/internal/webui"
)

// Server wires all HTTP API endpoints, Clash reverse proxy, auth middleware, and embedded SPA assets.
type Server struct {
	auth    *auth.Manager
	store   *store.Store
	core    *core.Manager
	mux     *http.ServeMux
	handler http.Handler
}

// New constructs a configured HTTP Server.
func New(authMgr *auth.Manager, st *store.Store, coreMgr *core.Manager) (*Server, error) {
	s := &Server{
		auth:  authMgr,
		store: st,
		core:  coreMgr,
		mux:   http.NewServeMux(),
	}

	s.registerRoutes()
	s.handler = s.withCommonHeaders(s.mux)
	return s, nil
}

// Handler returns the root http.Handler.
func (s *Server) Handler() http.Handler {
	return s.handler
}

func (s *Server) registerRoutes() {
	// Public health check
	s.mux.HandleFunc("GET /healthz", s.handleHealthz)

	// Public auth routes
	s.mux.HandleFunc("GET /api/v1/auth/status", s.handleAuthStatus)
	s.mux.HandleFunc("POST /api/v1/auth/login", s.handleAuthLogin)
	s.mux.HandleFunc("POST /api/v1/auth/logout", s.handleAuthLogout)

	// Protected auth route
	s.mux.Handle("POST /api/v1/auth/change-secret", s.requireAuth(http.HandlerFunc(s.handleChangeSecret)))

	// Protected core / system routes
	s.mux.Handle("GET /api/v1/core/status", s.requireAuth(http.HandlerFunc(s.handleCoreStatus)))
	s.mux.Handle("GET /api/v1/core/logs", s.requireAuth(http.HandlerFunc(s.handleCoreLogs)))
	s.mux.Handle("GET /api/v1/core/effective-config", s.requireAuth(http.HandlerFunc(s.handleEffectiveConfig)))
	s.mux.Handle("POST /api/v1/core/start", s.requireAuth(http.HandlerFunc(s.handleCoreStart)))
	s.mux.Handle("POST /api/v1/core/stop", s.requireAuth(http.HandlerFunc(s.handleCoreStop)))
	s.mux.Handle("POST /api/v1/core/restart", s.requireAuth(http.HandlerFunc(s.handleCoreRestart)))
	s.mux.Handle("POST /api/v1/core/reload", s.requireAuth(http.HandlerFunc(s.handleCoreReload)))

	// Protected profiles routes
	s.mux.Handle("GET /api/v1/profiles", s.requireAuth(http.HandlerFunc(s.handleListProfiles)))
	s.mux.Handle("POST /api/v1/profiles", s.requireAuth(http.HandlerFunc(s.handleCreateProfile)))
	s.mux.Handle("POST /api/v1/profiles/check-yaml", s.requireAuth(http.HandlerFunc(s.handleCheckYAML)))
	s.mux.Handle("GET /api/v1/profiles/{id}", s.requireAuth(http.HandlerFunc(s.handleGetProfile)))
	s.mux.Handle("PUT /api/v1/profiles/{id}", s.requireAuth(http.HandlerFunc(s.handleUpdateProfile)))
	s.mux.Handle("DELETE /api/v1/profiles/{id}", s.requireAuth(http.HandlerFunc(s.handleDeleteProfile)))
	s.mux.Handle("POST /api/v1/profiles/{id}/activate", s.requireAuth(http.HandlerFunc(s.handleActivateProfile)))
	s.mux.Handle("POST /api/v1/profiles/{id}/refresh", s.requireAuth(http.HandlerFunc(s.handleRefreshProfile)))
	s.mux.Handle("POST /api/v1/profiles/{id}/check", s.requireAuth(http.HandlerFunc(s.handleCheckProfile)))

	// Protected overrides routes
	s.mux.Handle("GET /api/v1/overrides", s.requireAuth(http.HandlerFunc(s.handleGetOverrides)))
	s.mux.Handle("PUT /api/v1/overrides", s.requireAuth(http.HandlerFunc(s.handleSaveOverrides)))
	s.mux.Handle("POST /api/v1/overrides/preset/{name}", s.requireAuth(http.HandlerFunc(s.handleApplyPreset)))

	// Protected MITM routes
	s.mux.Handle("GET /api/v1/mitm", s.requireAuth(http.HandlerFunc(s.handleGetMitm)))
	s.mux.Handle("PUT /api/v1/mitm", s.requireAuth(http.HandlerFunc(s.handleSaveMitm)))
	s.mux.Handle("POST /api/v1/mitm/modules", s.requireAuth(http.HandlerFunc(s.handleAddMitmModule)))
	s.mux.Handle("PUT /api/v1/mitm/modules/{id}", s.requireAuth(http.HandlerFunc(s.handleUpdateMitmModule)))
	s.mux.Handle("DELETE /api/v1/mitm/modules/{id}", s.requireAuth(http.HandlerFunc(s.handleDeleteMitmModule)))
	s.mux.Handle("POST /api/v1/mitm/modules/{id}/refresh", s.requireAuth(http.HandlerFunc(s.handleRefreshMitmModule)))
	s.mux.Handle("GET /api/v1/mitm/ca", s.requireAuth(http.HandlerFunc(s.handleDownloadMitmCA)))

	// Protected backup routes
	s.mux.Handle("GET /api/v1/backup/export", s.requireAuth(http.HandlerFunc(s.handleExportBackup)))
	s.mux.Handle("POST /api/v1/backup/import", s.requireAuth(http.HandlerFunc(s.handleImportBackup)))

	// Protected Clash REST & WebSocket reverse proxy
	s.mux.Handle("/api/clash/", s.requireAuth(s.newClashProxyHandler()))

	// Embedded frontend SPA fallback
	distFS, err := webui.DistFS()
	if err == nil {
		s.mux.Handle("/", s.spaHandler(distFS))
	}
}

func (s *Server) withCommonHeaders(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("X-Content-Type-Options", "nosniff")
		w.Header().Set("X-Frame-Options", "SAMEORIGIN")
		w.Header().Set("Referrer-Policy", "same-origin")
		next.ServeHTTP(w, r)
	})
}

func (s *Server) requireAuth(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if !s.auth.IsAuthenticated(r) {
			writeError(w, http.StatusUnauthorized, "unauthorized")
			return
		}
		next.ServeHTTP(w, r)
	})
}

func (s *Server) spaHandler(distFS fs.FS) http.Handler {
	fileServer := http.FileServer(http.FS(distFS))
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if strings.HasPrefix(r.URL.Path, "/api/") {
			writeError(w, http.StatusNotFound, "api endpoint not found")
			return
		}
		clean := strings.TrimPrefix(path.Clean(r.URL.Path), "/")
		if clean == "" || clean == "." {
			serveIndex(w, distFS)
			return
		}
		if f, err := distFS.Open(clean); err == nil {
			stat, serr := f.Stat()
			_ = f.Close()
			if serr == nil && !stat.IsDir() {
				if strings.HasPrefix(clean, "assets/") {
					w.Header().Set("Cache-Control", "public, max-age=31536000, immutable")
				}
				fileServer.ServeHTTP(w, r)
				return
			}
		}
		serveIndex(w, distFS)
	})
}

func serveIndex(w http.ResponseWriter, distFS fs.FS) {
	data, err := fs.ReadFile(distFS, "index.html")
	if err != nil {
		http.Error(w, "UI assets missing", http.StatusInternalServerError)
		return
	}
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.Header().Set("Cache-Control", "no-cache")
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write(data)
}

func (s *Server) handleHealthz(w http.ResponseWriter, _ *http.Request) {
	st := s.core.Status()
	writeJSON(w, http.StatusOK, map[string]any{
		"status":      "ok",
		"coreRunning": st.Running,
		"version":     st.ControlVersion,
	})
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func writeError(w http.ResponseWriter, status int, msg string) {
	writeJSON(w, status, map[string]any{"error": msg})
}

func decodeJSON(r *http.Request, dst any) error {
	dec := json.NewDecoder(http.MaxBytesReader(nil, r.Body, 20*1024*1024))
	return dec.Decode(dst)
}
