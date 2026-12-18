package server

import (
	"encoding/json"
	"fmt"
	"net/http"
	"time"

	"github.com/LastNever/concord-client/backend/internal/store"
)

func (s *Server) handleExportBackup(w http.ResponseWriter, _ *http.Request) {
	bundle, err := s.store.ExportBackup()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	filename := fmt.Sprintf("concord-backup-%s.json", time.Now().UTC().Format("20060102-150405"))
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.Header().Set("Content-Disposition", fmt.Sprintf(`attachment; filename="%s"`, filename))
	w.WriteHeader(http.StatusOK)
	enc := json.NewEncoder(w)
	enc.SetIndent("", "  ")
	_ = enc.Encode(bundle)
}

func (s *Server) handleImportBackup(w http.ResponseWriter, r *http.Request) {
	var bundle store.BackupBundle
	if err := decodeJSON(r, &bundle); err != nil {
		writeError(w, http.StatusBadRequest, "invalid backup JSON: "+err.Error())
		return
	}
	if bundle.Version <= 0 {
		writeError(w, http.StatusBadRequest, "unsupported or missing backup version")
		return
	}
	if err := s.store.ImportBackup(bundle); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, err := s.core.Reload(r.Context())
	if err != nil {
		writeJSON(w, http.StatusOK, map[string]any{
			"ok":          true,
			"reloadError": err.Error(),
			"check":       checkRes,
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":    true,
		"check": checkRes,
	})
}
