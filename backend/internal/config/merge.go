package config

import (
	"bytes"
	"fmt"
	"strings"

	"github.com/LastNever/concord-client/backend/internal/store"
	"gopkg.in/yaml.v3"
)

// SynthesizeOptions defines the inputs for building an effective Concord config.yaml.
type SynthesizeOptions struct {
	BaseYAML           string
	Overrides          store.Overrides
	Mitm               store.MitmConfig
	ExternalController string
	InternalSecret     string
}

// Synthesize merges a base profile YAML with user overrides, MITM config, and enforced
// internal controller settings, returning valid YAML bytes ready for `concord -t` / `concord run`.
func Synthesize(opts SynthesizeOptions) ([]byte, error) {
	base := strings.TrimSpace(opts.BaseYAML)
	if base == "" {
		base = DefaultProfileYAML
	}

	root := make(map[string]any)
	if err := yaml.Unmarshal([]byte(base), &root); err != nil {
		return nil, fmt.Errorf("parse base profile yaml: %w", err)
	}
	if root == nil {
		root = make(map[string]any)
	}

	applyNetworkOverride(root, opts.Overrides.Network)
	applyDNSOverride(root, opts.Overrides.DNS)
	applyTUNOverride(root, opts.Overrides.TUN)
	applySnifferOverride(root, opts.Overrides.Sniffer)
	applyRulesOverride(root, opts.Overrides.Rules)
	applyMitmConfig(root, opts.Mitm)

	// Always enforce control-plane managed controller & secret so WebUI auth cannot be bypassed.
	if opts.ExternalController != "" {
		root["external-controller"] = opts.ExternalController
	}
	if opts.InternalSecret != "" {
		root["secret"] = opts.InternalSecret
	}
	delete(root, "external-ui")

	var buf bytes.Buffer
	enc := yaml.NewEncoder(&buf)
	enc.SetIndent(2)
	if err := enc.Encode(root); err != nil {
		return nil, fmt.Errorf("encode merged yaml: %w", err)
	}
	_ = enc.Close()
	return buf.Bytes(), nil
}

func ensureMap(root map[string]any, key string) map[string]any {
	if existing, ok := root[key]; ok {
		if m, ok := existing.(map[string]any); ok && m != nil {
			return m
		}
	}
	m := make(map[string]any)
	root[key] = m
	return m
}

func cleanStrings(items []string) []string {
	out := make([]string, 0, len(items))
	for _, s := range items {
		s = strings.TrimSpace(s)
		if s != "" {
			out = append(out, s)
		}
	}
	return out
}

func applyNetworkOverride(root map[string]any, n store.NetworkOverride) {
	if !n.Enable {
		return
	}
	if n.Mode != "" {
		root["mode"] = n.Mode
	}
	if n.MixedPort != nil {
		root["mixed-port"] = *n.MixedPort
	}
	if n.Port != nil {
		root["port"] = *n.Port
	}
	if n.SocksPort != nil {
		root["socks-port"] = *n.SocksPort
	}
	if n.RedirPort != nil {
		root["redir-port"] = *n.RedirPort
	}
	if n.TProxyPort != nil {
		root["tproxy-port"] = *n.TProxyPort
	}
	if n.AllowLAN != nil {
		root["allow-lan"] = *n.AllowLAN
	}
	if strings.TrimSpace(n.BindAddress) != "" {
		root["bind-address"] = strings.TrimSpace(n.BindAddress)
	}
	if n.IPv6 != nil {
		root["ipv6"] = *n.IPv6
	}
	if n.LogLevel != "" {
		root["log-level"] = n.LogLevel
	}
	if n.UnifiedDelay != nil {
		root["unified-delay"] = *n.UnifiedDelay
	}
	if n.TCPConcurrent != nil {
		root["tcp-concurrent"] = *n.TCPConcurrent
	}
	if n.FindProcessMode != "" {
		root["find-process-mode"] = n.FindProcessMode
	}
	if ips := cleanStrings(n.LANAllowedIPs); len(ips) > 0 {
		root["lan-allowed-ips"] = ips
	}
	if ips := cleanStrings(n.LANDisallowedIPs); len(ips) > 0 {
		root["lan-disallowed-ips"] = ips
	}
	if auth := cleanStrings(n.Authentication); len(auth) > 0 {
		root["authentication"] = auth
	}
}

func applyDNSOverride(root map[string]any, d store.DNSOverride) {
	if !d.Enable {
		return
	}
	dns := ensureMap(root, "dns")
	dns["enable"] = true
	if strings.TrimSpace(d.Listen) != "" {
		dns["listen"] = strings.TrimSpace(d.Listen)
	}
	if d.IPv6 != nil {
		dns["ipv6"] = *d.IPv6
	}
	if d.EnhancedMode != "" {
		dns["enhanced-mode"] = d.EnhancedMode
	}
	if strings.TrimSpace(d.FakeIPRange) != "" {
		dns["fake-ip-range"] = strings.TrimSpace(d.FakeIPRange)
	}
	if items := cleanStrings(d.FakeIPFilter); len(items) > 0 {
		// Union-merge with any fake-ip-filter entries already defined by the profile
		// so subscription-specific exclusions (e.g. private/NAS/Tailscale domains) are preserved.
		dns["fake-ip-filter"] = mergeUniqueStrings(dns["fake-ip-filter"], items)
	}
	if items := cleanStrings(d.DefaultNameserver); len(items) > 0 {
		dns["default-nameserver"] = items
	}
	if items := cleanStrings(d.Nameserver); len(items) > 0 {
		dns["nameserver"] = items
	}
	if items := cleanStrings(d.Fallback); len(items) > 0 {
		dns["fallback"] = items
	}
	if d.UseHosts != nil {
		dns["use-hosts"] = *d.UseHosts
	}
	if d.RespectRules != nil {
		dns["respect-rules"] = *d.RespectRules
	}
	if d.AppendSystem != nil {
		dns["append-system"] = *d.AppendSystem
	}
}

func applyTUNOverride(root map[string]any, t store.TUNOverride) {
	if t.ForceDisable {
		// Explicitly disable TUN even when the profile itself enables it
		// (e.g. desktop subscriptions with tun.enable: true) so unprivileged
		// containers don't fail on "Operation not permitted".
		tun := ensureMap(root, "tun")
		tun["enable"] = false
		return
	}
	if !t.Enable {
		// If user explicitly disabled TUN override, do not force-enable,
		// and leave existing profile TUN untouched unless previously forced.
		return
	}
	tun := ensureMap(root, "tun")
	tun["enable"] = true
	if strings.TrimSpace(t.Device) != "" {
		tun["device"] = strings.TrimSpace(t.Device)
	}
	if t.AutoRoute != nil {
		tun["auto-route"] = *t.AutoRoute
	}
	// Only write auto-redirect when explicitly requested: older cores may not
	// support this key and would emit unknown-key warnings otherwise.
	if t.AutoRedirect != nil {
		tun["auto-redirect"] = *t.AutoRedirect
	}
	if t.AutoDetectInterface != nil {
		tun["auto-detect-interface"] = *t.AutoDetectInterface
	}
	if t.StrictRoute != nil {
		tun["strict-route"] = *t.StrictRoute
	}
	if t.MTU != nil && *t.MTU > 0 {
		tun["mtu"] = *t.MTU
	}
	if strings.TrimSpace(t.CongestionController) != "" {
		tun["congestion-controller"] = strings.TrimSpace(t.CongestionController)
	}
	if items := cleanStrings(t.DNSHijack); len(items) > 0 {
		tun["dns-hijack"] = items
	}
	if items := cleanStrings(t.RouteExcludeAddress); len(items) > 0 {
		// Union-merge with any route-exclude-address entries already defined by the profile
		// so subscription-specific LAN/VPN exclusions are preserved alongside gateway defaults.
		tun["route-exclude-address"] = mergeUniqueStrings(tun["route-exclude-address"], items)
	}
}

func mergeUniqueStrings(existingRaw any, extra []string) []string {
	seen := make(map[string]struct{})
	var out []string
	add := func(s string) {
		trimmed := strings.TrimSpace(s)
		if trimmed == "" {
			return
		}
		if _, dup := seen[trimmed]; dup {
			return
		}
		seen[trimmed] = struct{}{}
		out = append(out, trimmed)
	}
	switch v := existingRaw.(type) {
	case []any:
		for _, item := range v {
			if s, ok := item.(string); ok {
				add(s)
			}
		}
	case []string:
		for _, s := range v {
			add(s)
		}
	}
	for _, s := range extra {
		add(s)
	}
	return out
}

func applySnifferOverride(root map[string]any, s store.SnifferOverride) {
	if !s.Enable {
		return
	}
	sniffer := ensureMap(root, "sniffer")
	sniffer["enable"] = true
	if s.ParsePureIP != nil {
		sniffer["parse-pure-ip"] = *s.ParsePureIP
	}
	if s.OverrideDestination != nil {
		sniffer["override-destination"] = *s.OverrideDestination
	}
	if items := cleanStrings(s.ForceDomain); len(items) > 0 {
		sniffer["force-domain"] = items
	}
	if items := cleanStrings(s.SkipDomain); len(items) > 0 {
		sniffer["skip-domain"] = items
	}

	sniffMap := map[string]any{}
	if ports := cleanStrings(s.HTTPPorts); len(ports) > 0 {
		sniffMap["HTTP"] = map[string]any{"ports": ports, "override-destination": true}
	}
	if ports := cleanStrings(s.TLSPorts); len(ports) > 0 {
		sniffMap["TLS"] = map[string]any{"ports": ports}
	}
	if ports := cleanStrings(s.QUICPorts); len(ports) > 0 {
		sniffMap["QUIC"] = map[string]any{"ports": ports}
	}
	if len(sniffMap) > 0 {
		sniffer["sniff"] = sniffMap
	}
}

func applyRulesOverride(root map[string]any, r store.RulesOverride) {
	if !r.Enable {
		return
	}
	prepend := cleanStrings(r.PrependRules)
	appendRules := cleanStrings(r.AppendRules)
	if len(prepend) == 0 && len(appendRules) == 0 {
		return
	}

	var existing []string
	if raw, ok := root["rules"].([]any); ok {
		for _, item := range raw {
			if s, ok := item.(string); ok {
				existing = append(existing, s)
			}
		}
	} else if rawStr, ok := root["rules"].([]string); ok {
		existing = append(existing, rawStr...)
	}

	// Insert appendRules right before any final MATCH rule so they remain reachable.
	matchIdx := -1
	for i := len(existing) - 1; i >= 0; i-- {
		trimmed := strings.ToUpper(strings.TrimSpace(existing[i]))
		if strings.HasPrefix(trimmed, "MATCH,") {
			matchIdx = i
			break
		}
	}

	merged := make([]string, 0, len(prepend)+len(existing)+len(appendRules))
	merged = append(merged, prepend...)
	if matchIdx >= 0 {
		merged = append(merged, existing[:matchIdx]...)
		merged = append(merged, appendRules...)
		merged = append(merged, existing[matchIdx:]...)
	} else {
		merged = append(merged, existing...)
		merged = append(merged, appendRules...)
	}
	root["rules"] = merged
}

func applyMitmConfig(root map[string]any, m store.MitmConfig) {
	if !m.Enable && len(m.Modules) == 0 && len(m.Hostname) == 0 {
		return
	}
	mitm := make(map[string]any)
	mitm["enable"] = m.Enable
	if hosts := cleanStrings(m.Hostname); len(hosts) > 0 {
		mitm["hostname"] = hosts
	}
	if hosts := cleanStrings(m.HostnameDisabled); len(hosts) > 0 {
		mitm["hostname-disabled"] = hosts
	}
	if m.SkipServerCertVerify {
		mitm["skip-server-cert-verify"] = true
	}
	if hosts := cleanStrings(m.SkipServerCertVerifyHostname); len(hosts) > 0 {
		mitm["skip-server-cert-verify-hostname"] = hosts
	}
	if addrs := cleanStrings(m.ClientSourceAddress); len(addrs) > 0 {
		mitm["client-source-address"] = addrs
	}
	if m.H2 {
		mitm["h2"] = true
	}
	if m.AutoQuicBlock != nil {
		mitm["auto-quic-block"] = *m.AutoQuicBlock
	}
	if strings.TrimSpace(m.ModuleLanguage) != "" {
		mitm["module-language"] = strings.TrimSpace(m.ModuleLanguage)
	}
	if len(m.ModulePolicy) > 0 {
		mitm["module-policy"] = m.ModulePolicy
	}

	limits := map[string]any{}
	if m.Limits.MaxBodySize > 0 {
		limits["max-body-size"] = m.Limits.MaxBodySize
	}
	if m.Limits.BodyBuffer > 0 {
		limits["body-buffer"] = m.Limits.BodyBuffer
	}
	if m.Limits.CertificateCache > 0 {
		limits["certificate-cache"] = m.Limits.CertificateCache
	}
	if m.Limits.MaxSessions > 0 {
		limits["max-sessions"] = m.Limits.MaxSessions
	}
	if m.Limits.ScriptConcurrency > 0 {
		limits["script-concurrency"] = m.Limits.ScriptConcurrency
	}
	if m.Limits.ScriptMemory > 0 {
		limits["script-memory"] = m.Limits.ScriptMemory
	}
	if m.Limits.CaptureEntries > 0 {
		limits["capture-entries"] = m.Limits.CaptureEntries
	}
	if m.Limits.CaptureBytes > 0 {
		limits["capture-bytes"] = m.Limits.CaptureBytes
	}
	if len(limits) > 0 {
		mitm["limits"] = limits
	}

	if len(m.Modules) > 0 {
		mods := make([]map[string]any, 0, len(m.Modules))
		for _, mod := range m.Modules {
			if strings.TrimSpace(mod.Name) == "" || strings.TrimSpace(mod.Content) == "" {
				continue
			}
			entry := map[string]any{
				"name":    strings.TrimSpace(mod.Name),
				"text":    mod.Content,
				"enabled": mod.Enabled,
			}
			if len(mod.Arguments) > 0 {
				entry["arguments"] = mod.Arguments
			}
			mods = append(mods, entry)
		}
		if len(mods) > 0 {
			mitm["modules"] = mods
		}
	}

	root["mitm"] = mitm
}

// PresetOverrides returns one-click override configurations for common deployment scenarios.
func PresetOverrides(name string, current store.Overrides) (store.Overrides, bool) {
	switch name {
	case "lan-proxy":
		mixedPort := 7890
		allowLan := true
		ipv6 := false
		unifiedDelay := true
		tcpConcurrent := true
		dnsIPv6 := false
		useHosts := true
		appendSystem := false

		ov := current
		ov.Network.Enable = true
		ov.Network.Mode = "rule"
		ov.Network.MixedPort = &mixedPort
		ov.Network.AllowLAN = &allowLan
		ov.Network.BindAddress = "*"
		ov.Network.IPv6 = &ipv6
		ov.Network.LogLevel = "info"
		ov.Network.UnifiedDelay = &unifiedDelay
		ov.Network.TCPConcurrent = &tcpConcurrent
		ov.Network.FindProcessMode = "off"

		ov.DNS.Enable = true
		ov.DNS.Listen = "0.0.0.0:1053"
		ov.DNS.IPv6 = &dnsIPv6
		ov.DNS.EnhancedMode = "fake-ip"
		ov.DNS.FakeIPRange = "198.18.0.1/16"
		ov.DNS.UseHosts = &useHosts
		ov.DNS.AppendSystem = &appendSystem
		if len(ov.DNS.DefaultNameserver) == 0 {
			ov.DNS.DefaultNameserver = []string{"223.5.5.5", "119.29.29.29"}
		}
		if len(ov.DNS.Nameserver) == 0 {
			ov.DNS.Nameserver = []string{"https://dns.alidns.com/dns-query", "https://doh.pub/dns-query"}
		}

		ov.TUN.Enable = false
		// Explicitly force TUN off: subscriptions that ship tun.enable: true would
		// otherwise break unprivileged containers ("Operation not permitted").
		ov.TUN.ForceDisable = true
		return ov, true

	case "gateway":
		mixedPort := 7890
		allowLan := true
		ipv6 := false
		unifiedDelay := true
		tcpConcurrent := true
		dnsIPv6 := false
		useHosts := true
		appendSystem := false
		autoRoute := true
		autoDetect := true
		strictRoute := true
		mtu := 9000
		parsePureIP := true
		overrideDest := true

		ov := current
		ov.Network.Enable = true
		ov.Network.Mode = "rule"
		ov.Network.MixedPort = &mixedPort
		ov.Network.AllowLAN = &allowLan
		ov.Network.BindAddress = "*"
		ov.Network.IPv6 = &ipv6
		ov.Network.LogLevel = "info"
		ov.Network.UnifiedDelay = &unifiedDelay
		ov.Network.TCPConcurrent = &tcpConcurrent
		ov.Network.FindProcessMode = "off"

		ov.DNS.Enable = true
		ov.DNS.Listen = "0.0.0.0:53"
		ov.DNS.IPv6 = &dnsIPv6
		ov.DNS.EnhancedMode = "fake-ip"
		ov.DNS.FakeIPRange = "198.18.0.1/16"
		ov.DNS.UseHosts = &useHosts
		// Disable append-system in containers: /etc/resolv.conf (127.0.0.11) would
		// otherwise loop back through TUN dns-hijack (any:53) and return fake-ip
		// addresses to Concord itself, breaking all DIRECT domain connections.
		ov.DNS.AppendSystem = &appendSystem
		ov.DNS.FakeIPFilter = []string{
			"*.lan",
			"*.local",
			"geosite:private",
			"geosite:cn",
			"geosite:connectivity-check",
			"localhost.ptlogin2.qq.com",
			"+.msftconnecttest.com",
			"+.msftncsi.com",
			"ntp.*.com",
			"time.*.com",
		}
		ov.DNS.DefaultNameserver = []string{"223.5.5.5", "119.29.29.29"}
		ov.DNS.Nameserver = []string{
			"https://dns.alidns.com/dns-query",
			"https://doh.pub/dns-query",
		}

		ov.TUN.Enable = true
		ov.TUN.ForceDisable = false
		ov.TUN.Device = "concord0"
		ov.TUN.AutoRoute = &autoRoute
		ov.TUN.AutoRedirect = nil
		ov.TUN.AutoDetectInterface = &autoDetect
		ov.TUN.StrictRoute = &strictRoute
		ov.TUN.MTU = &mtu
		ov.TUN.CongestionController = "cubic"
		ov.TUN.DNSHijack = []string{"any:53", "tcp://any:53"}
		ov.TUN.RouteExcludeAddress = []string{
			"10.0.0.0/8",
			"172.16.0.0/12",
			"192.168.0.0/16",
			"169.254.0.0/16",
			"100.64.0.0/10",
			"fc00::/7",
			"fe80::/10",
		}

		ov.Sniffer.Enable = true
		ov.Sniffer.ParsePureIP = &parsePureIP
		ov.Sniffer.OverrideDestination = &overrideDest
		ov.Sniffer.HTTPPorts = []string{"80", "8080-8880"}
		ov.Sniffer.TLSPorts = []string{"443", "8443"}
		ov.Sniffer.QUICPorts = []string{"443", "8443"}
		return ov, true

	default:
		return current, false
	}
}
