package server

import (
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"time"

	"github.com/LastNever/Concord-docker/backend/internal/store"
)

func (s *Server) handleGetMitm(w http.ResponseWriter, _ *http.Request) {
	cfg, err := s.store.GetMitm()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	caPath, caErr := s.core.FindMitmCACert()
	writeJSON(w, http.StatusOK, map[string]any{
		"config":      cfg,
		"caAvailable": caErr == nil,
		"caFilename":  filepath.Base(caPath),
		"mitmDir":     filepath.Join(s.core.ConcordDir(), "mitm"),
	})
}

func (s *Server) handleSaveMitm(w http.ResponseWriter, r *http.Request) {
	var cfg store.MitmConfig
	if err := decodeJSON(r, &cfg); err != nil {
		writeError(w, http.StatusBadRequest, "invalid MITM configuration")
		return
	}
	prev, _ := s.store.GetMitm()
	if err := s.store.SaveMitm(cfg); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, err := s.core.Reload(r.Context())
	if err != nil {
		_ = s.store.SaveMitm(prev)
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error": err.Error(),
			"check": checkRes,
		})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":     true,
		"config": cfg,
		"check":  checkRes,
	})
}

func (s *Server) handleAddMitmModule(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Name      string            `json:"name"`
		Format    string            `json:"format"`
		Enabled   bool              `json:"enabled"`
		URL       string            `json:"url"`
		Content   string            `json:"content"`
		Arguments map[string]string `json:"arguments"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid module payload")
		return
	}

	content := req.Content
	name := strings.TrimSpace(req.Name)
	if strings.TrimSpace(req.URL) != "" && strings.TrimSpace(content) == "" {
		res, err := store.FetchSubscription(r.Context(), req.URL, nil)
		if err != nil {
			writeError(w, http.StatusBadGateway, "fetch module failed: "+err.Error())
			return
		}
		content = res.Content
		if name == "" {
			name = res.SuggestedName
		}
	}
	if strings.TrimSpace(content) == "" {
		writeError(w, http.StatusBadRequest, "module content cannot be empty")
		return
	}
	if name == "" {
		name = "module-" + store.NewID()[:6]
	}
	format := strings.TrimSpace(req.Format)
	if format == "" {
		format = detectModuleFormat(req.URL, content)
	}

	cfg, err := s.store.GetMitm()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	prev := cfg
	mod := store.MitmModule{
		ID:        store.NewID(),
		Name:      name,
		Format:    format,
		Enabled:   req.Enabled,
		URL:       strings.TrimSpace(req.URL),
		Content:   content,
		Arguments: req.Arguments,
		UpdatedAt: time.Now().UTC(),
	}
	cfg.Modules = append(cfg.Modules, mod)

	if err := s.store.SaveMitm(cfg); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, rerr := s.core.Reload(r.Context())
	if rerr != nil {
		_ = s.store.SaveMitm(prev)
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error": rerr.Error(),
			"check": checkRes,
		})
		return
	}

	writeJSON(w, http.StatusCreated, map[string]any{
		"module": mod,
		"config": cfg,
		"check":  checkRes,
	})
}

func (s *Server) handleUpdateMitmModule(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	var req struct {
		Name      *string           `json:"name"`
		Format    *string           `json:"format"`
		Enabled   *bool             `json:"enabled"`
		URL       *string           `json:"url"`
		Content   *string           `json:"content"`
		Arguments map[string]string `json:"arguments"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid module payload")
		return
	}

	cfg, err := s.store.GetMitm()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	prev := cfg
	prevMods := make([]store.MitmModule, len(cfg.Modules))
	copy(prevMods, cfg.Modules)
	prev.Modules = prevMods

	idx := -1
	for i := range cfg.Modules {
		if cfg.Modules[i].ID == id {
			idx = i
			break
		}
	}
	if idx == -1 {
		writeError(w, http.StatusNotFound, "module not found")
		return
	}

	if req.Name != nil && strings.TrimSpace(*req.Name) != "" {
		cfg.Modules[idx].Name = strings.TrimSpace(*req.Name)
	}
	if req.Format != nil && strings.TrimSpace(*req.Format) != "" {
		cfg.Modules[idx].Format = strings.TrimSpace(*req.Format)
	}
	if req.Enabled != nil {
		cfg.Modules[idx].Enabled = *req.Enabled
	}
	if req.URL != nil {
		cfg.Modules[idx].URL = strings.TrimSpace(*req.URL)
	}
	if req.Content != nil {
		cfg.Modules[idx].Content = *req.Content
	}
	if req.Arguments != nil {
		cfg.Modules[idx].Arguments = req.Arguments
	}
	cfg.Modules[idx].UpdatedAt = time.Now().UTC()

	if err := s.store.SaveMitm(cfg); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, rerr := s.core.Reload(r.Context())
	if rerr != nil {
		_ = s.store.SaveMitm(prev)
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error": rerr.Error(),
			"check": checkRes,
		})
		return
	}

	writeJSON(w, http.StatusOK, map[string]any{
		"module": cfg.Modules[idx],
		"config": cfg,
		"check":  checkRes,
	})
}

func (s *Server) handleDeleteMitmModule(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	cfg, err := s.store.GetMitm()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	idx := -1
	for i := range cfg.Modules {
		if cfg.Modules[i].ID == id {
			idx = i
			break
		}
	}
	if idx == -1 {
		writeError(w, http.StatusNotFound, "module not found")
		return
	}
	cfg.Modules = append(cfg.Modules[:idx], cfg.Modules[idx+1:]...)
	if err := s.store.SaveMitm(cfg); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, _ := s.core.Reload(r.Context())
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":     true,
		"config": cfg,
		"check":  checkRes,
	})
}

func (s *Server) handleRefreshMitmModule(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	cfg, err := s.store.GetMitm()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	idx := -1
	for i := range cfg.Modules {
		if cfg.Modules[i].ID == id {
			idx = i
			break
		}
	}
	if idx == -1 {
		writeError(w, http.StatusNotFound, "module not found")
		return
	}
	if cfg.Modules[idx].URL == "" {
		writeError(w, http.StatusBadRequest, "module has no remote URL")
		return
	}
	res, err := store.FetchSubscription(r.Context(), cfg.Modules[idx].URL, nil)
	if err != nil {
		writeError(w, http.StatusBadGateway, err.Error())
		return
	}
	cfg.Modules[idx].Content = res.Content
	cfg.Modules[idx].UpdatedAt = time.Now().UTC()
	if err := s.store.SaveMitm(cfg); err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	checkRes, _ := s.core.Reload(r.Context())
	writeJSON(w, http.StatusOK, map[string]any{
		"module": cfg.Modules[idx],
		"config": cfg,
		"check":  checkRes,
	})
}

func (s *Server) handleDownloadMitmCA(w http.ResponseWriter, _ *http.Request) {
	caPath, err := s.core.FindMitmCACert()
	if err != nil {
		writeError(w, http.StatusNotFound, err.Error())
		return
	}
	data, err := os.ReadFile(caPath)
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	w.Header().Set("Content-Type", "application/x-x509-ca-cert")
	w.Header().Set("Content-Disposition", `attachment; filename="concord-mitm-ca.crt"`)
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write(data)
}

func detectModuleFormat(rawURL, content string) string {
	lowerURL := strings.ToLower(rawURL)
	switch {
	case strings.HasSuffix(lowerURL, ".sgmodule"):
		return "surge"
	case strings.HasSuffix(lowerURL, ".plugin") || strings.HasSuffix(lowerURL, ".lpx"):
		return "loon"
	case strings.HasSuffix(lowerURL, ".stoverride"):
		return "stash"
	case strings.HasSuffix(lowerURL, ".conf") || strings.HasSuffix(lowerURL, ".qx"):
		return "qx"
	}
	lower := strings.ToLower(content)
	switch {
	case strings.Contains(lower, "[rewrite_local]") || strings.Contains(lower, "[filter_local]"):
		return "qx"
	case strings.Contains(lower, "#!name=") && strings.Contains(lower, "[rewrite]"):
		return "loon"
	case strings.Contains(lower, "#!name="):
		return "surge"
	case strings.Contains(lower, "http:") && strings.Contains(lower, "mitm:"):
		return "stash"
	default:
		return "auto"
	}
}
