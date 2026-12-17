package config

import (
	"testing"

	"github.com/LastNever/Concord-docker/backend/internal/store"
	"gopkg.in/yaml.v3"
)

func TestSynthesizeMergesOverridesAndEnforcesController(t *testing.T) {
	baseYAML := `mixed-port: 1080
external-controller: 0.0.0.0:9999
secret: leaked-secret
external-ui: /tmp/ui
rules:
  - DOMAIN-SUFFIX,example.com,DIRECT
  - MATCH,Proxy
`
	ov := store.DefaultOverrides()
	ov, ok := PresetOverrides("gateway", ov)
	if !ok {
		t.Fatal("gateway preset not found")
	}
	ov.Rules.Enable = true
	ov.Rules.PrependRules = []string{"DOMAIN,top.example,DIRECT"}
	ov.Rules.AppendRules = []string{"DOMAIN,before-match.example,REJECT"}

	mitm := store.DefaultMitmConfig()
	mitm.Enable = true
	mitm.Hostname = []string{"*.example.org", "-api.example.org"}
	mitm.Limits.ScriptConcurrency = 6
	mitm.Modules = []store.MitmModule{
		{
			ID:      "m1",
			Name:    "adblock",
			Format:  "surge",
			Enabled: true,
			Content: "#!name=AdBlock\n[MITM]\nhostname = %APPEND% ads.example.com\n",
		},
	}

	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           baseYAML,
		Overrides:          ov,
		Mitm:               mitm,
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "internal-only-secret",
	})
	if err != nil {
		t.Fatalf("Synthesize failed: %v", err)
	}

	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal output yaml: %v", err)
	}

	if parsed["external-controller"] != "127.0.0.1:9090" {
		t.Errorf("external-controller = %v, want 127.0.0.1:9090", parsed["external-controller"])
	}
	if parsed["secret"] != "internal-only-secret" {
		t.Errorf("secret = %v, want internal-only-secret", parsed["secret"])
	}
	if _, exists := parsed["external-ui"]; exists {
		t.Errorf("external-ui should be stripped")
	}
	if parsed["mixed-port"] != 7890 {
		t.Errorf("mixed-port = %v, want 7890", parsed["mixed-port"])
	}
	if parsed["allow-lan"] != true {
		t.Errorf("allow-lan = %v, want true", parsed["allow-lan"])
	}

	// Verify rules order: prepend -> existing -> append -> MATCH
	rules, ok := parsed["rules"].([]any)
	if !ok || len(rules) != 4 {
		t.Fatalf("expected 4 rules, got %#v", parsed["rules"])
	}
	wantRules := []string{
		"DOMAIN,top.example,DIRECT",
		"DOMAIN-SUFFIX,example.com,DIRECT",
		"DOMAIN,before-match.example,REJECT",
		"MATCH,Proxy",
	}
	for i, w := range wantRules {
		if rules[i] != w {
			t.Errorf("rule[%d] = %v, want %s", i, rules[i], w)
		}
	}

	// Verify TUN & DNS from gateway preset
	tun, ok := parsed["tun"].(map[string]any)
	if !ok || tun["enable"] != true || tun["device"] != "concord0" {
		t.Errorf("unexpected tun config: %#v", parsed["tun"])
	}
	dns, ok := parsed["dns"].(map[string]any)
	if !ok || dns["listen"] != "0.0.0.0:53" {
		t.Errorf("unexpected dns config: %#v", parsed["dns"])
	}

	// Verify MITM section
	mitmOut, ok := parsed["mitm"].(map[string]any)
	if !ok || mitmOut["enable"] != true {
		t.Fatalf("unexpected mitm config: %#v", parsed["mitm"])
	}
	mods, ok := mitmOut["modules"].([]any)
	if !ok || len(mods) != 1 {
		t.Fatalf("expected 1 mitm module, got %#v", mitmOut["modules"])
	}
}

func TestSynthesizeFallbackDefaultProfile(t *testing.T) {
	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           "",
		Overrides:          store.DefaultOverrides(),
		Mitm:               store.DefaultMitmConfig(),
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "sec",
	})
	if err != nil {
		t.Fatalf("Synthesize empty base failed: %v", err)
	}
	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}
	if parsed["mixed-port"] != 7890 {
		t.Errorf("expected default mixed-port 7890, got %v", parsed["mixed-port"])
	}
}

func TestPresetLanProxy(t *testing.T) {
	ov, ok := PresetOverrides("lan-proxy", store.DefaultOverrides())
	if !ok {
		t.Fatal("lan-proxy preset missing")
	}
	if !ov.Network.Enable || ov.Network.AllowLAN == nil || !*ov.Network.AllowLAN {
		t.Fatalf("lan-proxy should enable allow-lan")
	}
	if ov.TUN.Enable {
		t.Fatalf("lan-proxy should keep TUN disabled")
	}
}
