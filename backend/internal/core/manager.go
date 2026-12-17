package core

import (
	"bufio"
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/LastNever/Concord-docker/backend/internal/auth"
	"github.com/LastNever/Concord-docker/backend/internal/config"
	"github.com/LastNever/Concord-docker/backend/internal/store"
)

// Status represents the live state of the managed Concord process.
type Status struct {
	Running           bool               `json:"running"`
	PID               int                `json:"pid"`
	StartedAt         *time.Time         `json:"startedAt,omitempty"`
	UptimeSeconds     int64              `json:"uptimeSeconds"`
	RestartCount      int                `json:"restartCount"`
	ConcordVersion    string             `json:"concordVersion"`
	ControlVersion    string             `json:"controlVersion"`
	CoreAddr          string             `json:"coreAddr"`
	ActiveProfileID   string             `json:"activeProfileId"`
	ActiveProfileName string             `json:"activeProfileName"`
	MemoryRSSBytes    int64              `json:"memoryRssBytes"`
	LastError         string             `json:"lastError,omitempty"`
	LastCheck         *store.CheckResult `json:"lastCheck,omitempty"`
	Platform          string             `json:"platform"`
}

// Manager supervises the Concord core binary, configuration synthesis, `concord -t` precheck,
// hot reloading via SIGHUP, crash backoff restarts, and periodic subscription refresh.
type Manager struct {
	cfg            config.AppConfig
	store          *store.Store
	internalSecret string

	mu            sync.RWMutex
	cmd           *exec.Cmd
	running       bool
	stopping      bool
	wantRunning   bool
	startedAt     time.Time
	restartCount  int
	concordVer    string
	lastError     string
	lastCheck     *store.CheckResult
	backoff       time.Duration
	coreLogs      []string
	activeCfgPath string

	stopAutoUpdate chan struct{}
	httpClient     *http.Client
}

// NewManager constructs a Concord process manager.
func NewManager(cfg config.AppConfig, st *store.Store) (*Manager, error) {
	if err := os.MkdirAll(cfg.ConcordDir, 0o755); err != nil {
		return nil, fmt.Errorf("create concord home dir: %w", err)
	}
	if err := os.MkdirAll(cfg.StateDir, 0o755); err != nil {
		return nil, fmt.Errorf("create state dir: %w", err)
	}

	internalSecret, err := loadOrCreateCoreSecret(cfg.StateDir)
	if err != nil {
		return nil, err
	}

	m := &Manager{
		cfg:            cfg,
		store:          st,
		internalSecret: internalSecret,
		activeCfgPath:  filepath.Join(cfg.StateDir, "active-config.yaml"),
		backoff:        time.Second,
		coreLogs:       make([]string, 0, 200),
		stopAutoUpdate: make(chan struct{}),
		httpClient:     &http.Client{Timeout: 10 * time.Second},
	}
	m.concordVer = m.detectConcordVersion()
	return m, nil
}

func loadOrCreateCoreSecret(stateDir string) (string, error) {
	p := filepath.Join(stateDir, "core_secret")
	if data, err := os.ReadFile(p); err == nil {
		if s := strings.TrimSpace(string(data)); s != "" {
			return s, nil
		}
	}
	secret, err := auth.GenerateRandomSecret(24)
	if err != nil {
		return "", err
	}
	if err := os.WriteFile(p, []byte(secret+"\n"), 0o600); err != nil {
		return "", err
	}
	return secret, nil
}

// InternalSecret returns the secret injected into Concord's external-controller.
func (m *Manager) InternalSecret() string {
	return m.internalSecret
}

// CoreAddr returns the address Concord's Clash API listens on (e.g. 127.0.0.1:9090).
func (m *Manager) CoreAddr() string {
	return m.cfg.CoreAddr
}

// ConcordDir returns Concord's home directory (-d).
func (m *Manager) ConcordDir() string {
	return m.cfg.ConcordDir
}

func (m *Manager) detectConcordVersion() string {
	if data, err := os.ReadFile("/etc/concord-version"); err == nil {
		if v := strings.TrimSpace(string(data)); v != "" {
			return v
		}
	}
	return "unknown"
}

// CheckYAML runs `concord -t -d <concordDir> -c <tmpfile>` on arbitrary YAML content.
func (m *Manager) CheckYAML(ctx context.Context, yamlContent []byte) (*store.CheckResult, error) {
	tmpFile, err := os.CreateTemp(m.cfg.StateDir, "check-*.yaml")
	if err != nil {
		return nil, fmt.Errorf("create temp config: %w", err)
	}
	tmpPath := tmpFile.Name()
	defer os.Remove(tmpPath)

	if _, err := tmpFile.Write(yamlContent); err != nil {
		_ = tmpFile.Close()
		return nil, err
	}
	if err := tmpFile.Close(); err != nil {
		return nil, err
	}

	if ctx == nil {
		var cancel context.CancelFunc
		ctx, cancel = context.WithTimeout(context.Background(), 15*time.Second)
		defer cancel()
	}

	cmd := exec.CommandContext(ctx, m.cfg.ConcordBin, "-t", "-c", tmpPath)
	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr
	runErr := cmd.Run()

	rawOut := strings.TrimSpace(stdout.String())
	rawErr := strings.TrimSpace(stderr.String())
	if rawOut == "" {
		rawOut = rawErr
	}

	return ParseCheckOutput(rawOut, runErr), nil
}

// ParseCheckOutput parses `concord -t` JSON output into a structured CheckResult.
func ParseCheckOutput(raw string, runErr error) *store.CheckResult {
	res := &store.CheckResult{
		Valid:    runErr == nil,
		Warnings: []store.CheckWarning{},
		Raw:      raw,
	}

	trimmed := strings.TrimSpace(raw)
	if trimmed != "" {
		// Find first JSON object in output in case of leading log lines.
		if idx := strings.Index(trimmed, "{"); idx >= 0 {
			candidate := trimmed[idx:]
			var parsed struct {
				Error    string               `json:"error"`
				Warnings []store.CheckWarning `json:"warnings"`
			}
			if err := json.Unmarshal([]byte(candidate), &parsed); err == nil {
				if parsed.Warnings != nil {
					res.Warnings = parsed.Warnings
				}
				if parsed.Error != "" {
					res.Valid = false
					res.Error = parsed.Error
					return res
				}
				if runErr == nil {
					res.Valid = true
					return res
				}
			}
		}
	}

	if runErr != nil {
		res.Valid = false
		if trimmed != "" {
			res.Error = trimmed
		} else {
			res.Error = runErr.Error()
		}
	}
	return res
}

// SynthesizeCurrent builds the effective config.yaml bytes from the active profile, overrides, and MITM state.
func (m *Manager) SynthesizeCurrent() ([]byte, error) {
	_, baseYAML, err := m.store.GetActiveProfile()
	if err != nil {
		return nil, err
	}
	ov, err := m.store.GetOverrides()
	if err != nil {
		return nil, err
	}
	mitmCfg, err := m.store.GetMitm()
	if err != nil {
		return nil, err
	}
	return config.Synthesize(config.SynthesizeOptions{
		BaseYAML:           baseYAML,
		Overrides:          ov,
		Mitm:               mitmCfg,
		ExternalController: m.cfg.CoreAddr,
		InternalSecret:     m.internalSecret,
	})
}

// ApplyAndValidate synthesizes the current config, runs `concord -t`, and writes active-config.yaml.
func (m *Manager) ApplyAndValidate(ctx context.Context) (*store.CheckResult, error) {
	merged, err := m.SynthesizeCurrent()
	if err != nil {
		return nil, err
	}

	checkRes, err := m.CheckYAML(ctx, merged)
	if err != nil {
		return nil, err
	}

	m.mu.Lock()
	m.lastCheck = checkRes
	m.mu.Unlock()

	if !checkRes.Valid {
		return checkRes, fmt.Errorf("config validation failed: %s", checkRes.Error)
	}

	if err := os.WriteFile(m.activeCfgPath, merged, 0o600); err != nil {
		return checkRes, fmt.Errorf("write active config: %w", err)
	}
	// Also keep a readable copy at /data/concord/config.yaml when Concord is not running yet.
	_ = os.WriteFile(filepath.Join(m.cfg.ConcordDir, "config.yaml"), merged, 0o600)

	return checkRes, nil
}

// Start synthesizes, validates, and starts the Concord subprocess.
func (m *Manager) Start(ctx context.Context) (*store.CheckResult, error) {
	checkRes, err := m.ApplyAndValidate(ctx)
	if err != nil {
		m.setLastError(err.Error())
		return checkRes, err
	}

	m.mu.Lock()
	if m.running {
		m.mu.Unlock()
		return checkRes, nil
	}
	m.wantRunning = true
	m.stopping = false
	m.mu.Unlock()

	if err := m.spawnLocked(); err != nil {
		m.setLastError(err.Error())
		return checkRes, err
	}
	return checkRes, nil
}

// Stop stops the Concord subprocess cleanly without triggering auto-restart.
func (m *Manager) Stop() error {
	m.mu.Lock()
	m.wantRunning = false
	m.stopping = true
	cmd := m.cmd
	running := m.running
	m.mu.Unlock()

	if !running || cmd == nil || cmd.Process == nil {
		return nil
	}

	_ = sendGracefulStop(cmd.Process)

	deadline := time.Now().Add(5 * time.Second)
	for time.Now().Before(deadline) {
		m.mu.RLock()
		stillRunning := m.running
		m.mu.RUnlock()
		if !stillRunning {
			return nil
		}
		time.Sleep(100 * time.Millisecond)
	}

	_ = cmd.Process.Kill()
	return nil
}

// Restart stops and starts Concord with a freshly synthesized and validated config.
func (m *Manager) Restart(ctx context.Context) (*store.CheckResult, error) {
	checkRes, err := m.ApplyAndValidate(ctx)
	if err != nil {
		m.setLastError(err.Error())
		return checkRes, err
	}
	_ = m.Stop()
	m.mu.Lock()
	m.wantRunning = true
	m.stopping = false
	m.mu.Unlock()
	if err := m.spawnLocked(); err != nil {
		m.setLastError(err.Error())
		return checkRes, err
	}
	return checkRes, nil
}

// Reload validates and writes the synthesized config, then sends SIGHUP to Concord (or restarts if not running/unsupported).
func (m *Manager) Reload(ctx context.Context) (*store.CheckResult, error) {
	checkRes, err := m.ApplyAndValidate(ctx)
	if err != nil {
		m.setLastError(err.Error())
		return checkRes, err
	}

	m.mu.RLock()
	running := m.running
	cmd := m.cmd
	m.mu.RUnlock()

	if !running || cmd == nil || cmd.Process == nil {
		return m.Start(ctx)
	}

	if err := sendReloadSignal(cmd.Process); err != nil {
		log.Printf("[core] SIGHUP unavailable (%v), restarting concord instead", err)
		return m.Restart(ctx)
	}
	m.setLastError("")
	return checkRes, nil
}

func (m *Manager) spawnLocked() error {
	m.mu.Lock()
	defer m.mu.Unlock()
	if m.running {
		return nil
	}

	cmd := exec.Command(m.cfg.ConcordBin, "run", "-d", m.cfg.ConcordDir, "-c", m.activeCfgPath)
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		return fmt.Errorf("concord stdout pipe: %w", err)
	}
	stderr, err := cmd.StderrPipe()
	if err != nil {
		return fmt.Errorf("concord stderr pipe: %w", err)
	}

	if err := cmd.Start(); err != nil {
		return fmt.Errorf("start concord: %w", err)
	}

	m.cmd = cmd
	m.running = true
	m.startedAt = time.Now().UTC()
	m.lastError = ""

	go m.pipeLogs("stdout", stdout)
	go m.pipeLogs("stderr", stderr)
	go m.waitLoop(cmd)

	if m.concordVer == "unknown" || m.concordVer == "" {
		go m.refreshVersionFromAPI()
	}
	return nil
}

func (m *Manager) pipeLogs(stream string, r io.Reader) {
	scanner := bufio.NewScanner(r)
	buf := make([]byte, 0, 64*1024)
	scanner.Buffer(buf, 512*1024)
	for scanner.Scan() {
		line := scanner.Text()
		log.Printf("[concord:%s] %s", stream, line)
		m.mu.Lock()
		if len(m.coreLogs) >= 200 {
			m.coreLogs = m.coreLogs[1:]
		}
		m.coreLogs = append(m.coreLogs, line)
		m.mu.Unlock()
	}
}

func (m *Manager) waitLoop(cmd *exec.Cmd) {
	err := cmd.Wait()

	m.mu.Lock()
	if m.cmd != cmd {
		m.mu.Unlock()
		return
	}
	ranDuration := time.Since(m.startedAt)
	m.running = false
	m.cmd = nil
	wantRestart := m.wantRunning && !m.stopping
	if err != nil && !m.stopping {
		m.lastError = fmt.Sprintf("concord exited: %v", err)
	}
	if ranDuration > 30*time.Second {
		m.backoff = time.Second
	}
	wait := m.backoff
	if m.backoff < 30*time.Second {
		m.backoff *= 2
		if m.backoff > 30*time.Second {
			m.backoff = 30 * time.Second
		}
	}
	m.mu.Unlock()

	if !wantRestart {
		return
	}

	log.Printf("[core] concord exited unexpectedly (%v); restarting in %s", err, wait)
	time.Sleep(wait)

	m.mu.RLock()
	stillWant := m.wantRunning && !m.stopping
	m.mu.RUnlock()
	if !stillWant {
		return
	}

	m.mu.Lock()
	m.restartCount++
	m.mu.Unlock()

	if spawnErr := m.spawnLocked(); spawnErr != nil {
		m.setLastError(spawnErr.Error())
		log.Printf("[core] restart failed: %v", spawnErr)
	}
}

func (m *Manager) refreshVersionFromAPI() {
	time.Sleep(1500 * time.Millisecond)
	req, err := http.NewRequest(http.MethodGet, "http://"+m.cfg.CoreAddr+"/version", nil)
	if err != nil {
		return
	}
	req.Header.Set("Authorization", "Bearer "+m.internalSecret)
	resp, err := m.httpClient.Do(req)
	if err != nil {
		return
	}
	defer resp.Body.Close()
	var body struct {
		Version string `json:"version"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&body); err == nil && body.Version != "" {
		m.mu.Lock()
		m.concordVer = body.Version
		m.mu.Unlock()
	}
}

func (m *Manager) setLastError(msg string) {
	m.mu.Lock()
	m.lastError = msg
	m.mu.Unlock()
}

// RecentCoreLogs returns recent stderr/stdout lines captured from the Concord process.
func (m *Manager) RecentCoreLogs() []string {
	m.mu.RLock()
	defer m.mu.RUnlock()
	out := make([]string, len(m.coreLogs))
	copy(out, m.coreLogs)
	return out
}

// Status returns a snapshot of the Concord process and control plane metadata.
func (m *Manager) Status() Status {
	m.mu.RLock()
	running := m.running
	var pid int
	if m.cmd != nil && m.cmd.Process != nil {
		pid = m.cmd.Process.Pid
	}
	var startedAt *time.Time
	var uptime int64
	if running && !m.startedAt.IsZero() {
		t := m.startedAt
		startedAt = &t
		uptime = int64(time.Since(m.startedAt).Seconds())
	}
	restarts := m.restartCount
	ver := m.concordVer
	lastErr := m.lastError
	lastCheck := m.lastCheck
	m.mu.RUnlock()

	var activeID, activeName string
	if meta, _, err := m.store.GetActiveProfile(); err == nil && meta != nil {
		activeID = meta.ID
		activeName = meta.Name
	}

	var rss int64
	if running && pid > 0 {
		rss = readProcessRSS(pid)
	}

	return Status{
		Running:           running,
		PID:               pid,
		StartedAt:         startedAt,
		UptimeSeconds:     uptime,
		RestartCount:      restarts,
		ConcordVersion:    ver,
		ControlVersion:    m.cfg.Version,
		CoreAddr:          m.cfg.CoreAddr,
		ActiveProfileID:   activeID,
		ActiveProfileName: activeName,
		MemoryRSSBytes:    rss,
		LastError:         lastErr,
		LastCheck:         lastCheck,
		Platform:          runtime.GOOS + "/" + runtime.GOARCH,
	}
}

func readProcessRSS(pid int) int64 {
	// Works on Linux containers (/proc/<pid>/status -> VmRSS: 12345 kB).
	data, err := os.ReadFile(fmt.Sprintf("/proc/%d/status", pid))
	if err != nil {
		return 0
	}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "VmRSS:") {
			fields := strings.Fields(line)
			if len(fields) >= 2 {
				if kb, err := strconv.ParseInt(fields[1], 10, 64); err == nil {
					return kb * 1024
				}
			}
		}
	}
	return 0
}

// StartAutoUpdater launches a background ticker that refreshes URL profiles whose update interval has elapsed.
func (m *Manager) StartAutoUpdater() {
	go func() {
		ticker := time.NewTicker(15 * time.Minute)
		defer ticker.Stop()
		for {
			select {
			case <-ticker.C:
				m.runScheduledUpdates()
			case <-m.stopAutoUpdate:
				return
			}
		}
	}()
}

// Close shuts down background goroutines and stops Concord.
func (m *Manager) Close() {
	select {
	case <-m.stopAutoUpdate:
	default:
		close(m.stopAutoUpdate)
	}
	_ = m.Stop()
}

func (m *Manager) runScheduledUpdates() {
	st, err := m.store.ListProfiles()
	if err != nil {
		return
	}
	now := time.Now().UTC()
	for _, p := range st.Items {
		if p.Type != "url" || !p.AutoUpdate || p.URL == "" || p.UpdateIntervalHours <= 0 {
			continue
		}
		if now.Sub(p.UpdatedAt) < time.Duration(p.UpdateIntervalHours)*time.Hour {
			continue
		}
		ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
		res, err := store.FetchSubscription(ctx, p.URL, nil)
		cancel()
		if err != nil {
			p.LastError = err.Error()
			_ = m.store.UpdateProfileMeta(p)
			log.Printf("[auto-update] failed for profile %s (%s): %v", p.Name, p.ID, err)
			continue
		}
		p.Subscription = res.Subscription
		p.LastError = ""
		if _, err := m.store.SaveProfile(p, res.Content, false); err != nil {
			log.Printf("[auto-update] save failed for %s: %v", p.ID, err)
			continue
		}
		log.Printf("[auto-update] refreshed profile %s (%s)", p.Name, p.ID)
		if p.ID == st.ActiveID {
			rctx, rcancel := context.WithTimeout(context.Background(), 15*time.Second)
			if _, rerr := m.Reload(rctx); rerr != nil {
				log.Printf("[auto-update] reload failed after refreshing active profile: %v", rerr)
			}
			rcancel()
		}
	}
}

// EnsureCAInfo inspects Concord's MITM directory for an existing CA certificate.
func (m *Manager) FindMitmCACert() (string, error) {
	mitmDir := filepath.Join(m.cfg.ConcordDir, "mitm")
	candidates := []string{
		filepath.Join(mitmDir, "ca.crt"),
		filepath.Join(mitmDir, "ca.pem"),
		filepath.Join(mitmDir, "root-ca.crt"),
		filepath.Join(mitmDir, "concord-ca.crt"),
		filepath.Join(mitmDir, "authority.crt"),
	}
	for _, c := range candidates {
		if st, err := os.Stat(c); err == nil && !st.IsDir() {
			return c, nil
		}
	}
	// Fallback: search for any *.crt or *.pem (excluding private key files) under mitmDir.
	entries, err := os.ReadDir(mitmDir)
	if err != nil {
		return "", errors.New("MITM CA certificate not generated yet (enable MITM and reload core first)")
	}
	for _, e := range entries {
		if e.IsDir() {
			continue
		}
		lower := strings.ToLower(e.Name())
		if (strings.HasSuffix(lower, ".crt") || strings.HasSuffix(lower, ".pem")) &&
			!strings.Contains(lower, "key") {
			return filepath.Join(mitmDir, e.Name()), nil
		}
	}
	return "", errors.New("MITM CA certificate not generated yet (enable MITM and reload core first)")
}
