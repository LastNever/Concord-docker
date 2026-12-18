package core

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestParseCapEffHasNetAdmin(t *testing.T) {
	cases := []struct {
		name   string
		status string
		want   bool
	}{
		{
			name:   "default docker bridge caps without NET_ADMIN",
			status: "Name:\tconcord-webui\nCapEff:\t00000000a80425fb\n",
			want:   false,
		},
		{
			name:   "docker with CAP_NET_ADMIN (bit 12 = 0x1000)",
			status: "Name:\tconcord-webui\nCapEff:\t00000000a80435fb\n",
			want:   true,
		},
		{
			name:   "exact CAP_NET_ADMIN bit only",
			status: "CapEff:\t0000000000001000\n",
			want:   true,
		},
		{
			name:   "missing CapEff line",
			status: "Name:\tconcord-webui\nPid:\t1\n",
			want:   false,
		},
		{
			name:   "invalid hex",
			status: "CapEff:\tzzzz\n",
			want:   false,
		},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got := parseCapEffHasNetAdmin(tc.status)
			if got != tc.want {
				t.Fatalf("parseCapEffHasNetAdmin() = %v, want %v", got, tc.want)
			}
		})
	}
}

func TestCheckTUNCapability(t *testing.T) {
	dir := t.TempDir()
	fakeTun := filepath.Join(dir, "tun")
	if err := os.WriteFile(fakeTun, nil, 0o666); err != nil {
		t.Fatal(err)
	}

	statusWithCap := filepath.Join(dir, "status_ok")
	if err := os.WriteFile(statusWithCap, []byte("CapEff:\t0000000000001000\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	statusNoCap := filepath.Join(dir, "status_nocap")
	if err := os.WriteFile(statusNoCap, []byte("CapEff:\t00000000a80425fb\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	ok, reason := checkTUNCapability(fakeTun, statusWithCap)
	if !ok || reason != "" {
		t.Fatalf("expected capable, got ok=%v reason=%q", ok, reason)
	}

	ok, reason = checkTUNCapability(fakeTun, statusNoCap)
	if ok || !strings.Contains(reason, "NET_ADMIN") {
		t.Fatalf("expected NET_ADMIN missing, got ok=%v reason=%q", ok, reason)
	}

	ok, reason = checkTUNCapability(filepath.Join(dir, "missing_tun"), statusNoCap)
	if ok || !strings.Contains(reason, "missing_tun") || !strings.Contains(reason, "NET_ADMIN") {
		t.Fatalf("expected both missing, got ok=%v reason=%q", ok, reason)
	}
}
