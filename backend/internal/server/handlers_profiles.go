package server

import (
	"errors"
	"net/http"
	"strings"

	"github.com/LastNever/concord-client/backend/internal/config"
	"github.com/LastNever/concord-client/backend/internal/store"
)

func (s *Server) handleListProfiles(w http.ResponseWriter, _ *http.Request) {
	st, err := s.store.ListProfiles()
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, st)
}

func (s *Server) handleCreateProfile(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Name                string `json:"name"`
		Type                string `json:"type"` // url | file | inline
		URL                 string `json:"url"`
		Content             string `json:"content"`
		AutoUpdate          bool   `json:"autoUpdate"`
		UpdateIntervalHours int    `json:"updateIntervalHours"`
		Activate            bool   `json:"activate"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid request body")
		return
	}

	req.Type = strings.TrimSpace(req.Type)
	if req.Type == "" {
		if strings.TrimSpace(req.URL) != "" {
			req.Type = "url"
		} else {
			req.Type = "inline"
		}
	}

	var subInfo *store.SubscriptionInfo
	content := req.Content
	name := strings.TrimSpace(req.Name)

	if req.Type == "url" {
		res, err := store.FetchSubscription(r.Context(), req.URL, nil)
		if err != nil {
			writeError(w, http.StatusBadRequest, err.Error())
			return
		}
		content = res.Content
		subInfo = res.Subscription
		if name == "" {
			name = res.SuggestedName
		}
		if req.UpdateIntervalHours <= 0 {
			req.UpdateIntervalHours = 24
		}
	} else {
		if strings.TrimSpace(content) == "" {
			content = config.DefaultProfileYAML
		}
	}

	prevState, _ := s.store.ListProfiles()
	wasEmpty := prevState.ActiveID == ""

	meta, err := s.store.SaveProfile(store.ProfileMeta{
		Name:                name,
		Type:                req.Type,
		URL:                 strings.TrimSpace(req.URL),
		AutoUpdate:          req.AutoUpdate,
		UpdateIntervalHours: req.UpdateIntervalHours,
		Subscription:        subInfo,
	}, content, req.Activate || wasEmpty)
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}

	var checkRes *store.CheckResult
	if req.Activate || wasEmpty {
		var rerr error
		checkRes, rerr = s.core.Reload(r.Context())
		if rerr != nil {
			// Keep the saved profile, but restore previous active profile if validation failed.
			if prevState.ActiveID != "" {
				_ = s.store.SetActiveProfile(prevState.ActiveID)
			}
			writeJSON(w, http.StatusCreated, map[string]any{
				"profile":     meta,
				"activated":   false,
				"reloadError": rerr.Error(),
				"check":       checkRes,
			})
			return
		}
	}

	writeJSON(w, http.StatusCreated, map[string]any{
		"profile":   meta,
		"activated": req.Activate || wasEmpty,
		"check":     checkRes,
	})
}

func (s *Server) handleGetProfile(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	meta, content, err := s.store.GetProfile(id)
	if errors.Is(err, store.ErrNotFound) {
		writeError(w, http.StatusNotFound, "profile not found")
		return
	}
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"meta":    meta,
		"content": content,
	})
}

func (s *Server) handleUpdateProfile(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	existing, oldContent, err := s.store.GetProfile(id)
	if errors.Is(err, store.ErrNotFound) {
		writeError(w, http.StatusNotFound, "profile not found")
		return
	}
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}

	var req struct {
		Name                *string `json:"name"`
		URL                 *string `json:"url"`
		Content             *string `json:"content"`
		AutoUpdate          *bool   `json:"autoUpdate"`
		UpdateIntervalHours *int    `json:"updateIntervalHours"`
		Apply               bool    `json:"apply"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid request body")
		return
	}

	updated := existing
	if req.Name != nil && strings.TrimSpace(*req.Name) != "" {
		updated.Name = strings.TrimSpace(*req.Name)
	}
	if req.URL != nil {
		updated.URL = strings.TrimSpace(*req.URL)
	}
	if req.AutoUpdate != nil {
		updated.AutoUpdate = *req.AutoUpdate
	}
	if req.UpdateIntervalHours != nil {
		updated.UpdateIntervalHours = *req.UpdateIntervalHours
	}
	content := oldContent
	if req.Content != nil {
		content = *req.Content
	}

	saved, err := s.store.SaveProfile(updated, content, false)
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}

	st, _ := s.store.ListProfiles()
	var checkRes *store.CheckResult
	if st.ActiveID == id && (req.Apply || req.Content != nil) {
		var rerr error
		checkRes, rerr = s.core.Reload(r.Context())
		if rerr != nil {
			// Roll back content if reload failed.
			_, _ = s.store.SaveProfile(existing, oldContent, false)
			writeJSON(w, http.StatusBadRequest, map[string]any{
				"error": rerr.Error(),
				"check": checkRes,
			})
			return
		}
	}

	writeJSON(w, http.StatusOK, map[string]any{
		"profile": saved,
		"check":   checkRes,
	})
}

func (s *Server) handleDeleteProfile(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	before, _ := s.store.ListProfiles()
	if err := s.store.DeleteProfile(id); errors.Is(err, store.ErrNotFound) {
		writeError(w, http.StatusNotFound, "profile not found")
		return
	} else if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}

	var checkRes *store.CheckResult
	if before.ActiveID == id {
		checkRes, _ = s.core.Reload(r.Context())
	}
	st, _ := s.store.ListProfiles()
	writeJSON(w, http.StatusOK, map[string]any{
		"ok":       true,
		"profiles": st,
		"check":    checkRes,
	})
}

func (s *Server) handleActivateProfile(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	before, _ := s.store.ListProfiles()
	if err := s.store.SetActiveProfile(id); errors.Is(err, store.ErrNotFound) {
		writeError(w, http.StatusNotFound, "profile not found")
		return
	} else if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}

	checkRes, err := s.core.Reload(r.Context())
	if err != nil {
		_ = s.store.SetActiveProfile(before.ActiveID)
		writeJSON(w, http.StatusBadRequest, map[string]any{
			"error": err.Error(),
			"check": checkRes,
		})
		return
	}

	writeJSON(w, http.StatusOK, map[string]any{
		"ok":       true,
		"activeId": id,
		"check":    checkRes,
	})
}

func (s *Server) handleRefreshProfile(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	meta, _, err := s.store.GetProfile(id)
	if errors.Is(err, store.ErrNotFound) {
		writeError(w, http.StatusNotFound, "profile not found")
		return
	}
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	if meta.URL == "" {
		writeError(w, http.StatusBadRequest, "profile has no subscription URL")
		return
	}

	res, err := store.FetchSubscription(r.Context(), meta.URL, nil)
	if err != nil {
		meta.LastError = err.Error()
		_ = s.store.UpdateProfileMeta(meta)
		writeError(w, http.StatusBadGateway, err.Error())
		return
	}

	meta.Subscription = res.Subscription
	meta.LastError = ""
	saved, err := s.store.SaveProfile(meta, res.Content, false)
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}

	st, _ := s.store.ListProfiles()
	var checkRes *store.CheckResult
	if st.ActiveID == id {
		checkRes, err = s.core.Reload(r.Context())
		if err != nil {
			writeJSON(w, http.StatusOK, map[string]any{
				"profile":     saved,
				"reloadError": err.Error(),
				"check":       checkRes,
			})
			return
		}
	}

	writeJSON(w, http.StatusOK, map[string]any{
		"profile": saved,
		"check":   checkRes,
	})
}

func (s *Server) handleCheckProfile(w http.ResponseWriter, r *http.Request) {
	id := r.PathValue("id")
	_, content, err := s.store.GetProfile(id)
	if errors.Is(err, store.ErrNotFound) {
		writeError(w, http.StatusNotFound, "profile not found")
		return
	}
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	ov, _ := s.store.GetOverrides()
	mitmCfg, _ := s.store.GetMitm()
	merged, err := config.Synthesize(config.SynthesizeOptions{
		BaseYAML:           content,
		Overrides:          ov,
		Mitm:               mitmCfg,
		ExternalController: s.core.CoreAddr(),
		InternalSecret:     s.core.InternalSecret(),
	})
	if err != nil {
		writeJSON(w, http.StatusOK, store.CheckResult{Valid: false, Error: err.Error(), Warnings: []store.CheckWarning{}})
		return
	}
	res, err := s.core.CheckYAML(r.Context(), merged)
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, res)
}

func (s *Server) handleCheckYAML(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Content       string `json:"content"`
		WithOverrides bool   `json:"withOverrides"`
	}
	if err := decodeJSON(r, &req); err != nil {
		writeError(w, http.StatusBadRequest, "invalid request body")
		return
	}
	var payload []byte
	if req.WithOverrides {
		ov, _ := s.store.GetOverrides()
		mitmCfg, _ := s.store.GetMitm()
		var err error
		payload, err = config.Synthesize(config.SynthesizeOptions{
			BaseYAML:           req.Content,
			Overrides:          ov,
			Mitm:               mitmCfg,
			ExternalController: s.core.CoreAddr(),
			InternalSecret:     s.core.InternalSecret(),
		})
		if err != nil {
			writeJSON(w, http.StatusOK, store.CheckResult{Valid: false, Error: err.Error(), Warnings: []store.CheckWarning{}})
			return
		}
	} else {
		payload = []byte(req.Content)
	}
	res, err := s.core.CheckYAML(r.Context(), payload)
	if err != nil {
		writeError(w, http.StatusInternalServerError, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, res)
}
