package core

import (
	"fmt"
	"io"
	"log"
	"os"
	"path/filepath"
)

// geodataFiles maps the filenames Concord looks up under its home directory (-d)
// to the names bundled into the image at /usr/share/concord/geodata.
var geodataFiles = []struct {
	Target string // filename inside ConcordDir
	Source string // filename inside bundledGeodataDir
}{
	{Target: "GeoSite.dat", Source: "GeoSite.dat"},
	{Target: "Country.mmdb", Source: "Country.mmdb"},
	{Target: "ASN.mmdb", Source: "ASN.mmdb"},
}

// bundledGeodataDir is where the Docker image pre-bundles official MetaCubeX geodata.
var bundledGeodataDir = "/usr/share/concord/geodata"

// ensureGeodata copies any missing (or zero-byte) geodata file from the bundled
// directory into ConcordDir. Existing non-empty files are never overwritten so
// user-updated databases persist across container restarts.
// Missing bundled sources are tolerated (e.g. non-Docker local runs).
func (m *Manager) ensureGeodata() {
	info, err := os.Stat(bundledGeodataDir)
	if err != nil || !info.IsDir() {
		return
	}

	for _, f := range geodataFiles {
		dst := filepath.Join(m.cfg.ConcordDir, f.Target)
		if st, err := os.Stat(dst); err == nil && st.Size() > 0 {
			continue
		}
		src := filepath.Join(bundledGeodataDir, f.Source)
		if _, err := os.Stat(src); err != nil {
			continue
		}
		if err := copyFileSync(src, dst); err != nil {
			log.Printf("[geodata] copy %s -> %s failed: %v", src, dst, err)
			continue
		}
		log.Printf("[geodata] provisioned %s from bundled image data", dst)
	}
}

func copyFileSync(src, dst string) error {
	in, err := os.Open(src)
	if err != nil {
		return fmt.Errorf("open source: %w", err)
	}
	defer in.Close()

	tmp := dst + ".tmp"
	out, err := os.OpenFile(tmp, os.O_CREATE|os.O_TRUNC|os.O_WRONLY, 0o644)
	if err != nil {
		return fmt.Errorf("create temp file: %w", err)
	}
	if _, err := io.Copy(out, in); err != nil {
		_ = out.Close()
		_ = os.Remove(tmp)
		return fmt.Errorf("copy data: %w", err)
	}
	if err := out.Close(); err != nil {
		_ = os.Remove(tmp)
		return fmt.Errorf("close temp file: %w", err)
	}
	if err := os.Rename(tmp, dst); err != nil {
		_ = os.Remove(tmp)
		return fmt.Errorf("rename: %w", err)
	}
	return nil
}
