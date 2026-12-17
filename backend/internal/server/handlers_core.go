package server

import (
	"net/http"
	"strings"
)

func (s *Server) handleCoreStatus(w http.ResponseWriter, _ *http.Request) {
	writeJSON(w, http.StatusOK, s.core.Status())
}

func (s *Server) handleCoreLogs(w http.ResponseWriter, _ *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{
		"lines": s.core.RecentCoreLogs(),
	})
}

func (s *Server) handleEffectiveConfig(w http.ResponseWriter, _ *http.Request) {
	raw, err := s.core.SynthesizeCurrent()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	// Redact internal controller secret before returning to UI.
	redacted := strings.ReplaceAll(string(raw), s.core.InternalSecret(), "********")
	writeJSON(w, http.StatusOK, map[string]any{
		"yaml": redacted,
	})
}

func (s *Server) handleCoreStart(w http.ResponseWriter, r *http.Request) {
	check, err := s.core.Start(r.Context())
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error":  err.Error(),
			"check":  check,
			"status": s.core.Status(),
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":     true,
		"check":  check,
		"status": s.core.Status(),
	})
}

func (s *Server) handleCoreStop(w http.ResponseWriter, _ *http.Request) {
	if err := s.core.Stop(); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":     true,
		"status": s.core.Status(),
	})
}

func (s *Server) handleCoreRestart(w http.ResponseWriter, r *http.Request) {
	check, err := s.core.Restart(r.Context())
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error":  err.Error(),
			"check":  check,
			"status": s.core.Status(),
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":     true,
		"check":  check,
		"status": s.core.Status(),
	})
}

func (s *Server) handleCoreReload(w http.ResponseWriter, r *http.Request) {
	check, err := s.core.Reload(r.Context())
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error":  err.Error(),
			"check":  check,
			"status": s.core.Status(),
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":     true,
		"check":  check,
		"status": s.core.Status(),
	})
}
