package config

import (
	"os"
	"path/filepath"
	"strings"
)

// AppConfig holds runtime configuration loaded from environment variables.
type AppConfig struct {
	DataDir      string
	ConcordDir   string
	StateDir     string
	ListenAddr   string
	WebSecret    string
	WebSecretEnv bool
	NoAuth       bool
	ConcordBin   string
	CoreAddr     string
	Version      string
}

// LoadFromEnv loads configuration with sensible defaults for containerized runs.
func LoadFromEnv(version string) AppConfig {
	dataDir := strings.TrimSpace(os.Getenv("CONCORD_DATA_DIR"))
	if dataDir == "" {
		dataDir = "/data"
	}

	webPort := strings.TrimSpace(os.Getenv("CONCORD_WEB_PORT"))
	if webPort == "" {
		webPort = "8080"
	}
	listenAddr := strings.TrimSpace(os.Getenv("CONCORD_WEB_ADDR"))
	if listenAddr == "" {
		if strings.HasPrefix(webPort, ":") || strings.Contains(webPort, ":") {
			listenAddr = webPort
		} else {
			listenAddr = ":" + webPort
		}
	}

	concordBin := strings.TrimSpace(os.Getenv("CONCORD_BIN"))
	if concordBin == "" {
		concordBin = "concord"
	}

	coreAddr := strings.TrimSpace(os.Getenv("CONCORD_CORE_ADDR"))
	if coreAddr == "" {
		coreAddr = "127.0.0.1:9090"
	}

	webSecret, webSecretSet := os.LookupEnv("CONCORD_WEB_SECRET")
	webSecret = strings.TrimSpace(webSecret)

	noAuth := strings.EqualFold(strings.TrimSpace(os.Getenv("CONCORD_NO_AUTH")), "true") ||
		strings.TrimSpace(os.Getenv("CONCORD_NO_AUTH")) == "1"

	if version == "" {
		version = "dev"
	}

	return AppConfig{
		DataDir:      dataDir,
		ConcordDir:   filepath.Join(dataDir, "concord"),
		StateDir:     filepath.Join(dataDir, "state"),
		ListenAddr:   listenAddr,
		WebSecret:    webSecret,
		WebSecretEnv: webSecretSet && webSecret != "",
		NoAuth:       noAuth,
		ConcordBin:   concordBin,
		CoreAddr:     coreAddr,
		Version:      version,
	}
}
