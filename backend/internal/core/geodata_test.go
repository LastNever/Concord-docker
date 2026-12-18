package core

import (
	"errors"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/LastNever/Concord-docker/backend/internal/config"
)

// swapBundledGeodataDir redirects the package-level bundled geodata dir for the
// duration of a test and returns a restore func.
func swapBundledGeodataDir(t *testing.T, dir string) func() {
	t.Helper()
	orig := bundledGeodataDir
	bundledGeodataDir = dir
	return func() { bundledGeodataDir = orig }
}

func TestEnsureGeodataCopiesMissingFiles(t *testing.T) {
	srcDir := t.TempDir()
	files := map[string]string{
		"GeoSite.dat":  "geosite-payload",
		"Country.mmdb": "mmdb-payload",
		"ASN.mmdb":     "asn-payload",
	}
	for name, content := range files {
		if err := os.WriteFile(filepath.Join(srcDir, name), []byte(content), 0o644); err != nil {
			t.Fatalf("write %s: %v", name, err)
		}
	}

	restore := swapBundledGeodataDir(t, srcDir)
	defer restore()

	m := &Manager{cfg: config.AppConfig{ConcordDir: t.TempDir()}}
	m.ensureGeodata()

	for name, want := range files {
		data, err := os.ReadFile(filepath.Join(m.cfg.ConcordDir, name))
		if err != nil {
			t.Fatalf("expected %s provisioned: %v", name, err)
		}
		if string(data) != want {
			t.Fatalf("%s = %q, want %q", name, string(data), want)
		}
	}
}

func TestEnsureGeodataDoesNotOverwriteExisting(t *testing.T) {
	srcDir := t.TempDir()
	if err := os.WriteFile(filepath.Join(srcDir, "GeoSite.dat"), []byte("new-payload"), 0o644); err != nil {
		t.Fatal(err)
	}

	restore := swapBundledGeodataDir(t, srcDir)
	defer restore()

	dstDir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dstDir, "GeoSite.dat"), []byte("user-updated"), 0o644); err != nil {
		t.Fatal(err)
	}

	m := &Manager{cfg: config.AppConfig{ConcordDir: dstDir}}
	m.ensureGeodata()

	data, err := os.ReadFile(filepath.Join(dstDir, "GeoSite.dat"))
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "user-updated" {
		t.Fatalf("existing geodata was overwritten: %q", string(data))
	}
}

func TestEnsureGeodataRepairsZeroByteFile(t *testing.T) {
	srcDir := t.TempDir()
	if err := os.WriteFile(filepath.Join(srcDir, "ASN.mmdb"), []byte("asn-payload"), 0o644); err != nil {
		t.Fatal(err)
	}

	restore := swapBundledGeodataDir(t, srcDir)
	defer restore()

	dstDir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dstDir, "ASN.mmdb"), []byte(""), 0o644); err != nil {
		t.Fatal(err)
	}

	m := &Manager{cfg: config.AppConfig{ConcordDir: dstDir}}
	m.ensureGeodata()

	data, err := os.ReadFile(filepath.Join(dstDir, "ASN.mmdb"))
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "asn-payload" {
		t.Fatalf("zero-byte file not repaired: %q", string(data))
	}
}

func TestEnsureGeodataToleratesMissingBundledDir(t *testing.T) {
	restore := swapBundledGeodataDir(t, filepath.Join(t.TempDir(), "does-not-exist"))
	defer restore()

	m := &Manager{cfg: config.AppConfig{ConcordDir: t.TempDir()}}
	m.ensureGeodata() // must not panic or error
}

// newFakeCore starts an httptest server that mimics the core's PUT /configs endpoint.
// When body is non-empty it answers 400 with that body (rejected reload); otherwise 204.
func newFakeCore(t *testing.T, rejectBody string) *httptest.Server {
	t.Helper()
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/configs" {
			http.NotFound(w, r)
			return
		}
		if rejectBody != "" {
			w.WriteHeader(http.StatusBadRequest)
			_, _ = w.Write([]byte(rejectBody))
			return
		}
		w.WriteHeader(http.StatusNoContent)
	}))
	t.Cleanup(srv.Close)
	return srv
}

func trimScheme(url string) string {
	return strings.TrimPrefix(strings.TrimPrefix(url, "http://"), "https://")
}

func TestReloadViaRESTSurfacesCoreError(t *testing.T) {
	fake := newFakeCore(t, `{"message":"can't download GeoSite.dat: context deadline exceeded"}`)
	m := &Manager{cfg: config.AppConfig{CoreAddr: trimScheme(fake.URL)}, internalSecret: "sec"}

	err := m.reloadViaREST()
	if err == nil {
		t.Fatal("expected reload error from fake core, got nil")
	}
	if !strings.Contains(err.Error(), "can't download GeoSite.dat") {
		t.Fatalf("error should carry core message, got: %v", err)
	}
	if isRESTUnavailable(err) {
		t.Fatalf("core rejection must not be classified as REST unavailable: %v", err)
	}
}

func TestReloadViaRESTAcceptsSuccess(t *testing.T) {
	fake := newFakeCore(t, "")
	m := &Manager{cfg: config.AppConfig{CoreAddr: trimScheme(fake.URL)}, internalSecret: "sec"}

	if err := m.reloadViaREST(); err != nil {
		t.Fatalf("expected nil error, got: %v", err)
	}
}

func TestReloadViaRESTReportsUnavailable(t *testing.T) {
	// Port 1 is reserved and nothing listens there.
	m := &Manager{cfg: config.AppConfig{CoreAddr: "127.0.0.1:1"}, internalSecret: "sec"}
	err := m.reloadViaREST()
	if err == nil {
		t.Fatal("expected error, got nil")
	}
	if !isRESTUnavailable(err) {
		t.Fatalf("expected errRESTUnavailable, got: %v", err)
	}
	if !errors.Is(err, errRESTUnavailable) {
		t.Fatalf("error should wrap errRESTUnavailable: %v", err)
	}
}
