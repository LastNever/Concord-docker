package server

import (
	"net/http"

	"github.com/LastNever/Concord-docker/backend/internal/config"
	"github.com/LastNever/Concord-docker/backend/internal/store"
)

func (s *Server) handleGetOverrides(w http.ResponseWriter, _ *http.Request) {
	ov, err := s.store.GetOverrides()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, ov)
}

func (s *Server) handleSaveOverrides(w http.ResponseWriter, r *http.Request) {
	var ov store.Overrides
	if err := decodeJSON(r, &ov); err != nil {
		writeError(w, http.StatusBadRequest, "invalid overrides payload")
		return
	}
	prev, _ := s.store.GetOverrides()
	if err := s.store.SaveOverrides(ov); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, err := s.core.Reload(r.Context())
	if err != nil {
		_ = s.store.SaveOverrides(prev)
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error": err.Error(),
			"check": checkRes,
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":        true,
		"overrides": ov,
		"check":     checkRes,
	})
}

func (s *Server) handleApplyPreset(w http.ResponseWriter, r *http.Request) {
	name := r.PathValue("name")
	prev, err := s.store.GetOverrides()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	next, ok := config.PresetOverrides(name, prev)
	if !ok {
		writeError(w, http.StatusBadRequest, "unknown preset: "+name)
		return
	}
	if err := s.store.SaveOverrides(next); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, rerr := s.core.Reload(r.Context())
	if rerr != nil {
		_ = s.store.SaveOverrides(prev)
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error": rerr.Error(),
			"check": checkRes,
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":        true,
		"preset":    name,
		"overrides": next,
		"check":     checkRes,
	})
}
