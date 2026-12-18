package config

import (
	"testing"

	"github.com/LastNever/concord-client/backend/internal/store"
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
	if !ov.TUN.ForceDisable {
		t.Fatalf("lan-proxy should set TUN.ForceDisable to override subscription TUN")
	}
}

func TestLanProxyForcesTUNOffDespiteProfileTUN(t *testing.T) {
	// A real-world desktop subscription that ships tun.enable: true.
	baseYAML := `mixed-port: 7890
tun:
  enable: true
  stack: mixed
  dns-hijack:
    - any:53
rules:
  - MATCH,DIRECT
`
	ov, ok := PresetOverrides("lan-proxy", store.DefaultOverrides())
	if !ok {
		t.Fatal("lan-proxy preset missing")
	}

	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           baseYAML,
		Overrides:          ov,
		Mitm:               store.DefaultMitmConfig(),
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "sec",
	})
	if err != nil {
		t.Fatalf("Synthesize failed: %v", err)
	}

	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}
	tun, ok := parsed["tun"].(map[string]any)
	if !ok {
		t.Fatalf("tun section missing: %#v", parsed["tun"])
	}
	if tun["enable"] != false {
		t.Fatalf("tun.enable should be forced to false by lan-proxy preset, got %v", tun["enable"])
	}
}

func TestGatewayPresetOmitsAutoRedirect(t *testing.T) {
	ov, ok := PresetOverrides("gateway", store.DefaultOverrides())
	if !ok {
		t.Fatal("gateway preset missing")
	}
	if !ov.TUN.Enable {
		t.Fatal("gateway should enable TUN")
	}
	if ov.TUN.AutoRedirect != nil {
		t.Fatal("gateway preset must not write tun.auto-redirect (unsupported by current core)")
	}

	baseYAML := `mixed-port: 7890
rules:
  - MATCH,DIRECT
`
	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           baseYAML,
		Overrides:          ov,
		Mitm:               store.DefaultMitmConfig(),
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "sec",
	})
	if err != nil {
		t.Fatalf("Synthesize failed: %v", err)
	}
	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}
	tun, ok := parsed["tun"].(map[string]any)
	if !ok || tun["enable"] != true {
		t.Fatalf("unexpected tun config: %#v", parsed["tun"])
	}
	if _, exists := tun["auto-redirect"]; exists {
		t.Fatalf("auto-redirect should not appear in synthesized yaml: %#v", tun)
	}
}

func TestTUNOverrideExplicitEnableWritesAutoRedirect(t *testing.T) {
	autoRedirect := true
	ov := store.DefaultOverrides()
	ov.TUN.Enable = true
	ov.TUN.AutoRedirect = &autoRedirect

	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           "",
		Overrides:          ov,
		Mitm:               store.DefaultMitmConfig(),
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "sec",
	})
	if err != nil {
		t.Fatalf("Synthesize failed: %v", err)
	}
	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}
	tun, ok := parsed["tun"].(map[string]any)
	if !ok || tun["enable"] != true || tun["auto-redirect"] != true {
		t.Fatalf("explicit enable should write tun settings incl. auto-redirect: %#v", tun)
	}
}

func TestGatewayPresetDisablesAppendSystemAndExcludesAllPrivateCIDRs(t *testing.T) {
	baseYAML := `mixed-port: 7890
dns:
  enable: true
  append-system: true
rules:
  - MATCH,DIRECT
`
	ov, ok := PresetOverrides("gateway", store.DefaultOverrides())
	if !ok {
		t.Fatal("gateway preset missing")
	}

	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           baseYAML,
		Overrides:          ov,
		Mitm:               store.DefaultMitmConfig(),
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "sec",
	})
	if err != nil {
		t.Fatalf("Synthesize failed: %v", err)
	}

	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}

	dns, ok := parsed["dns"].(map[string]any)
	if !ok {
		t.Fatalf("expected dns map, got %T", parsed["dns"])
	}
	if appendSys, ok := dns["append-system"].(bool); !ok || appendSys {
		t.Fatalf("expected dns.append-system=false to prevent Docker DNS fake-ip loop, got %#v", dns["append-system"])
	}

	tun, ok := parsed["tun"].(map[string]any)
	if !ok {
		t.Fatalf("expected tun map, got %T", parsed["tun"])
	}
	rawExclude, ok := tun["route-exclude-address"].([]any)
	if !ok {
		t.Fatalf("expected route-exclude-address slice, got %T", tun["route-exclude-address"])
	}
	gotSet := make(map[string]bool, len(rawExclude))
	for _, item := range rawExclude {
		if s, ok := item.(string); ok {
			gotSet[s] = true
		}
	}
	for _, want := range []string{"10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "169.254.0.0/16", "100.64.0.0/10", "fc00::/7", "fe80::/10"} {
		if !gotSet[want] {
			t.Fatalf("gateway route-exclude-address missing %s (got %v)", want, rawExclude)
		}
	}
}

func TestGatewayPresetUnionMergesFakeIPFilterAndRouteExclude(t *testing.T) {
	baseYAML := `mixed-port: 7890
dns:
  enable: true
  fake-ip-filter:
    - nas.example.com
    - +.ts.net
    - "*.lan"
tun:
  enable: true
  route-exclude-address:
    - 198.51.100.0/24
    - 10.0.0.0/8
rules:
  - MATCH,DIRECT
`
	ov, ok := PresetOverrides("gateway", store.DefaultOverrides())
	if !ok {
		t.Fatal("gateway preset missing")
	}

	out, err := Synthesize(SynthesizeOptions{
		BaseYAML:           baseYAML,
		Overrides:          ov,
		Mitm:               store.DefaultMitmConfig(),
		ExternalController: "127.0.0.1:9090",
		InternalSecret:     "sec",
	})
	if err != nil {
		t.Fatalf("Synthesize failed: %v", err)
	}

	var parsed map[string]any
	if err := yaml.Unmarshal(out, &parsed); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}

	dns := parsed["dns"].(map[string]any)
	fif := toStrSlice(dns["fake-ip-filter"])
	for _, want := range []string{"nas.example.com", "+.ts.net", "*.lan", "geosite:private", "geosite:cn", "geosite:connectivity-check"} {
		if !containsStr(fif, want) {
			t.Fatalf("fake-ip-filter missing %q (got %v)", want, fif)
		}
	}
	if countStr(fif, "*.lan") != 1 {
		t.Fatalf("expected *.lan deduplicated once, got %v", fif)
	}

	tun := parsed["tun"].(map[string]any)
	excl := toStrSlice(tun["route-exclude-address"])
	for _, want := range []string{"198.51.100.0/24", "10.0.0.0/8", "100.64.0.0/10", "fc00::/7"} {
		if !containsStr(excl, want) {
			t.Fatalf("route-exclude-address missing %q (got %v)", want, excl)
		}
	}
	if countStr(excl, "10.0.0.0/8") != 1 {
		t.Fatalf("expected 10.0.0.0/8 deduplicated once, got %v", excl)
	}
}

func toStrSlice(v any) []string {
	raw, _ := v.([]any)
	out := make([]string, 0, len(raw))
	for _, item := range raw {
		if s, ok := item.(string); ok {
			out = append(out, s)
		}
	}
	return out
}

func containsStr(list []string, target string) bool {
	return countStr(list, target) > 0
}

func countStr(list []string, target string) int {
	n := 0
	for _, s := range list {
		if s == target {
			n++
		}
	}
	return n
}
