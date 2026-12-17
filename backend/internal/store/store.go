package store

import (
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

var (
	ErrNotFound = errors.New("not found")
	ErrInvalid  = errors.New("invalid input")
)

// Store manages persistent control plane metadata under stateDir.
type Store struct {
	mu          sync.RWMutex
	stateDir    string
	profilesDir string
}

// New creates and initializes a Store under stateDir.
func New(stateDir string) (*Store, error) {
	profilesDir := filepath.Join(stateDir, "profiles")
	if err := os.MkdirAll(profilesDir, 0o755); err != nil {
		return nil, fmt.Errorf("create state dirs: %w", err)
	}
	return &Store{
		stateDir:    stateDir,
		profilesDir: profilesDir,
	}, nil
}

// StateDir returns the store's root state directory.
func (s *Store) StateDir() string {
	return s.stateDir
}

func (s *Store) profilesMetaPath() string { return filepath.Join(s.stateDir, "profiles.json") }
func (s *Store) overridesPath() string    { return filepath.Join(s.stateDir, "overrides.json") }
func (s *Store) mitmPath() string         { return filepath.Join(s.stateDir, "mitm.json") }

func (s *Store) profileYAMLPath(id string) (string, error) {
	if !isSafeID(id) {
		return "", fmt.Errorf("%w: invalid profile id", ErrInvalid)
	}
	return filepath.Join(s.profilesDir, id+".yaml"), nil
}

func isSafeID(id string) bool {
	if id == "" || len(id) > 64 {
		return false
	}
	for _, r := range id {
		if !((r >= 'a' && r <= 'z') || (r >= 'A' && r <= 'Z') || (r >= '0' && r <= '9') || r == '-' || r == '_') {
			return false
		}
	}
	return true
}

// NewID generates a random 16-char hex ID.
func NewID() string {
	var b [8]byte
	_, _ = rand.Read(b[:])
	return hex.EncodeToString(b[:])
}

func writeJSONAtomic(path string, v any) error {
	data, err := json.MarshalIndent(v, "", "  ")
	if err != nil {
		return err
	}
	return writeFileAtomic(path, data, 0o600)
}

func writeFileAtomic(path string, data []byte, perm os.FileMode) error {
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	tmp := path + ".tmp." + NewID()
	if err := os.WriteFile(tmp, data, perm); err != nil {
		return err
	}
	if err := os.Rename(tmp, path); err != nil {
		_ = os.Remove(tmp)
		return err
	}
	return nil
}

func (s *Store) loadProfilesStateLocked() (ProfilesState, error) {
	var st ProfilesState
	data, err := os.ReadFile(s.profilesMetaPath())
	if errors.Is(err, os.ErrNotExist) {
		return ProfilesState{Items: []ProfileMeta{}}, nil
	}
	if err != nil {
		return st, err
	}
	if err := json.Unmarshal(data, &st); err != nil {
		return st, err
	}
	if st.Items == nil {
		st.Items = []ProfileMeta{}
	}
	return st, nil
}

// ListProfiles returns all stored profiles and the active profile ID.
func (s *Store) ListProfiles() (ProfilesState, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.loadProfilesStateLocked()
}

// GetProfile returns metadata and YAML content for a profile.
func (s *Store) GetProfile(id string) (ProfileMeta, string, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return ProfileMeta{}, "", err
	}
	for _, p := range st.Items {
		if p.ID == id {
			path, err := s.profileYAMLPath(id)
			if err != nil {
				return ProfileMeta{}, "", err
			}
			raw, err := os.ReadFile(path)
			if err != nil {
				return ProfileMeta{}, "", err
			}
			return p, string(raw), nil
		}
	}
	return ProfileMeta{}, "", ErrNotFound
}

// GetActiveProfile returns the active profile's metadata and content, or nil if none exists.
func (s *Store) GetActiveProfile() (*ProfileMeta, string, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return nil, "", err
	}
	if st.ActiveID == "" {
		return nil, "", nil
	}
	for _, p := range st.Items {
		if p.ID == st.ActiveID {
			path, err := s.profileYAMLPath(p.ID)
			if err != nil {
				return nil, "", err
			}
			raw, err := os.ReadFile(path)
			if err != nil {
				return nil, "", err
			}
			meta := p
			return &meta, string(raw), nil
		}
	}
	return nil, "", nil
}

// SaveProfile creates or updates a profile and its YAML content.
// If activate is true or no profile is active yet, it sets the profile as active.
func (s *Store) SaveProfile(meta ProfileMeta, content string, activate bool) (ProfileMeta, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return ProfileMeta{}, err
	}

	now := time.Now().UTC()
	if meta.ID == "" {
		meta.ID = NewID()
		meta.CreatedAt = now
	}
	if strings.TrimSpace(meta.Name) == "" {
		meta.Name = "Profile-" + meta.ID[:6]
	}
	if meta.Type == "" {
		meta.Type = "inline"
	}
	meta.UpdatedAt = now
	meta.Size = int64(len(content))

	path, err := s.profileYAMLPath(meta.ID)
	if err != nil {
		return ProfileMeta{}, err
	}
	if err := writeFileAtomic(path, []byte(content), 0o600); err != nil {
		return ProfileMeta{}, err
	}

	found := false
	for i := range st.Items {
		if st.Items[i].ID == meta.ID {
			if meta.CreatedAt.IsZero() {
				meta.CreatedAt = st.Items[i].CreatedAt
			}
			st.Items[i] = meta
			found = true
			break
		}
	}
	if !found {
		if meta.CreatedAt.IsZero() {
			meta.CreatedAt = now
		}
		st.Items = append(st.Items, meta)
	}

	if activate || st.ActiveID == "" {
		st.ActiveID = meta.ID
	}

	if err := writeJSONAtomic(s.profilesMetaPath(), st); err != nil {
		return ProfileMeta{}, err
	}
	return meta, nil
}

// UpdateProfileMeta updates only metadata fields of an existing profile.
func (s *Store) UpdateProfileMeta(meta ProfileMeta) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return err
	}
	for i := range st.Items {
		if st.Items[i].ID == meta.ID {
			st.Items[i] = meta
			return writeJSONAtomic(s.profilesMetaPath(), st)
		}
	}
	return ErrNotFound
}

// SetActiveProfile marks an existing profile ID as active.
func (s *Store) SetActiveProfile(id string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return err
	}
	if id != "" {
		found := false
		for _, p := range st.Items {
			if p.ID == id {
				found = true
				break
			}
		}
		if !found {
			return ErrNotFound
		}
	}
	st.ActiveID = id
	return writeJSONAtomic(s.profilesMetaPath(), st)
}

// DeleteProfile deletes a profile and removes its YAML file.
func (s *Store) DeleteProfile(id string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return err
	}
	idx := -1
	for i, p := range st.Items {
		if p.ID == id {
			idx = i
			break
		}
	}
	if idx == -1 {
		return ErrNotFound
	}
	st.Items = append(st.Items[:idx], st.Items[idx+1:]...)
	if st.ActiveID == id {
		if len(st.Items) > 0 {
			st.ActiveID = st.Items[0].ID
		} else {
			st.ActiveID = ""
		}
	}
	if path, err := s.profileYAMLPath(id); err == nil {
		_ = os.Remove(path)
	}
	return writeJSONAtomic(s.profilesMetaPath(), st)
}

// GetOverrides returns persisted overrides or defaults.
func (s *Store) GetOverrides() (Overrides, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	data, err := os.ReadFile(s.overridesPath())
	if errors.Is(err, os.ErrNotExist) {
		return DefaultOverrides(), nil
	}
	if err != nil {
		return Overrides{}, err
	}
	var ov Overrides
	if err := json.Unmarshal(data, &ov); err != nil {
		return Overrides{}, err
	}
	return ov, nil
}

// SaveOverrides writes overrides to disk.
func (s *Store) SaveOverrides(ov Overrides) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	return writeJSONAtomic(s.overridesPath(), ov)
}

// GetMitm returns persisted MITM config or defaults.
func (s *Store) GetMitm() (MitmConfig, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	data, err := os.ReadFile(s.mitmPath())
	if errors.Is(err, os.ErrNotExist) {
		return DefaultMitmConfig(), nil
	}
	if err != nil {
		return MitmConfig{}, err
	}
	var cfg MitmConfig
	if err := json.Unmarshal(data, &cfg); err != nil {
		return MitmConfig{}, err
	}
	if cfg.Hostname == nil {
		cfg.Hostname = []string{}
	}
	if cfg.HostnameDisabled == nil {
		cfg.HostnameDisabled = []string{}
	}
	if cfg.SkipServerCertVerifyHostname == nil {
		cfg.SkipServerCertVerifyHostname = []string{}
	}
	if cfg.ClientSourceAddress == nil {
		cfg.ClientSourceAddress = []string{}
	}
	if cfg.ModulePolicy == nil {
		cfg.ModulePolicy = map[string]string{}
	}
	if cfg.Modules == nil {
		cfg.Modules = []MitmModule{}
	}
	return cfg, nil
}

// SaveMitm writes MITM config to disk.
func (s *Store) SaveMitm(cfg MitmConfig) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if cfg.Modules == nil {
		cfg.Modules = []MitmModule{}
	}
	return writeJSONAtomic(s.mitmPath(), cfg)
}

// ExportBackup builds a full BackupBundle snapshot.
func (s *Store) ExportBackup() (BackupBundle, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	st, err := s.loadProfilesStateLocked()
	if err != nil {
		return BackupBundle{}, err
	}
	profiles := make([]BackupProfile, 0, len(st.Items))
	for _, p := range st.Items {
		path, err := s.profileYAMLPath(p.ID)
		if err != nil {
			continue
		}
		raw, err := os.ReadFile(path)
		if err != nil {
			continue
		}
		profiles = append(profiles, BackupProfile{
			Meta:    p,
			Content: string(raw),
		})
	}
	s.mu.RUnlock()
	ov, err := s.GetOverrides()
	if err != nil {
		s.mu.RLock()
		return BackupBundle{}, err
	}
	mitmCfg, err := s.GetMitm()
	s.mu.RLock()
	if err != nil {
		return BackupBundle{}, err
	}

	return BackupBundle{
		Version:    1,
		ExportedAt: time.Now().UTC(),
		ActiveID:   st.ActiveID,
		Profiles:   profiles,
		Overrides:  ov,
		Mitm:       mitmCfg,
	}, nil
}

// ImportBackup replaces profiles, overrides, and MITM config from a BackupBundle.
func (s *Store) ImportBackup(bundle BackupBundle) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	// Clear existing profile YAML files.
	if entries, err := os.ReadDir(s.profilesDir); err == nil {
		for _, e := range entries {
			if strings.HasSuffix(e.Name(), ".yaml") {
				_ = os.Remove(filepath.Join(s.profilesDir, e.Name()))
			}
		}
	}

	st := ProfilesState{
		ActiveID: bundle.ActiveID,
		Items:    make([]ProfileMeta, 0, len(bundle.Profiles)),
	}
	validActive := false
	for _, bp := range bundle.Profiles {
		meta := bp.Meta
		if !isSafeID(meta.ID) {
			meta.ID = NewID()
		}
		meta.Size = int64(len(bp.Content))
		path, err := s.profileYAMLPath(meta.ID)
		if err != nil {
			return err
		}
		if err := writeFileAtomic(path, []byte(bp.Content), 0o600); err != nil {
			return err
		}
		st.Items = append(st.Items, meta)
		if meta.ID == st.ActiveID {
			validActive = true
		}
	}
	if !validActive {
		if len(st.Items) > 0 {
			st.ActiveID = st.Items[0].ID
		} else {
			st.ActiveID = ""
		}
	}
	if err := writeJSONAtomic(s.profilesMetaPath(), st); err != nil {
		return err
	}
	if err := writeJSONAtomic(s.overridesPath(), bundle.Overrides); err != nil {
		return err
	}
	if err := writeJSONAtomic(s.mitmPath(), bundle.Mitm); err != nil {
		return err
	}
	return nil
}
