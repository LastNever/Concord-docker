package store

import "time"

// SubscriptionInfo holds parsed Subscription-Userinfo metadata.
type SubscriptionInfo struct {
	Upload   int64 `json:"upload"`
	Download int64 `json:"download"`
	Total    int64 `json:"total"`
	Expire   int64 `json:"expire"`
}

// ProfileMeta describes a stored profile managed by the control plane.
type ProfileMeta struct {
	ID                  string            `json:"id"`
	Name                string            `json:"name"`
	Type                string            `json:"type"` // "url" | "file" | "inline"
	URL                 string            `json:"url,omitempty"`
	AutoUpdate          bool              `json:"autoUpdate"`
	UpdateIntervalHours int               `json:"updateIntervalHours"`
	UpdatedAt           time.Time         `json:"updatedAt"`
	CreatedAt           time.Time         `json:"createdAt"`
	Subscription        *SubscriptionInfo `json:"subscription,omitempty"`
	LastError           string            `json:"lastError,omitempty"`
	Size                int64             `json:"size"`
}

// ProfilesState is persisted to /data/state/profiles.json.
type ProfilesState struct {
	ActiveID string        `json:"activeId"`
	Items    []ProfileMeta `json:"items"`
}

// NetworkOverride controls basic listeners, routing mode, LAN access, and logging.
type NetworkOverride struct {
	Enable          bool     `json:"enable"`
	Mode            string   `json:"mode,omitempty"` // rule | global | direct
	MixedPort       *int     `json:"mixedPort,omitempty"`
	Port            *int     `json:"port,omitempty"`
	SocksPort       *int     `json:"socksPort,omitempty"`
	RedirPort       *int     `json:"redirPort,omitempty"`
	TProxyPort      *int     `json:"tproxyPort,omitempty"`
	AllowLAN        *bool    `json:"allowLan,omitempty"`
	BindAddress     string   `json:"bindAddress,omitempty"`
	IPv6            *bool    `json:"ipv6,omitempty"`
	LogLevel        string   `json:"logLevel,omitempty"` // silent | error | warning | info | debug
	UnifiedDelay    *bool    `json:"unifiedDelay,omitempty"`
	TCPConcurrent   *bool    `json:"tcpConcurrent,omitempty"`
	FindProcessMode string   `json:"findProcessMode,omitempty"` // always | strict | off
	LANAllowedIPs   []string `json:"lanAllowedIps,omitempty"`
	LANDisallowedIPs []string `json:"lanDisallowedIps,omitempty"`
	Authentication  []string `json:"authentication,omitempty"`
}

// DNSOverride controls DNS settings merged into the active profile.
type DNSOverride struct {
	Enable            bool     `json:"enable"`
	Listen            string   `json:"listen,omitempty"`
	IPv6              *bool    `json:"ipv6,omitempty"`
	EnhancedMode      string   `json:"enhancedMode,omitempty"` // fake-ip | redir-host
	FakeIPRange       string   `json:"fakeIpRange,omitempty"`
	FakeIPFilter      []string `json:"fakeIpFilter,omitempty"`
	DefaultNameserver []string `json:"defaultNameserver,omitempty"`
	Nameserver        []string `json:"nameserver,omitempty"`
	Fallback          []string `json:"fallback,omitempty"`
	UseHosts          *bool    `json:"useHosts,omitempty"`
	RespectRules      *bool    `json:"respectRules,omitempty"`
	AppendSystem      *bool    `json:"appendSystem,omitempty"`
}

// TUNOverride controls Concord's built-in Rust TUN stack.
// ForceDisable is a tri-state override: when true, tun.enable is forced to false even
// if the active profile itself enables TUN (e.g. subscription-bundled desktop configs),
// which keeps unprivileged containers from failing on "Operation not permitted".
// Older overrides.json files without this field simply keep the legacy behavior.
type TUNOverride struct {
	Enable               bool     `json:"enable"`
	ForceDisable         bool     `json:"forceDisable,omitempty"`
	Device               string   `json:"device,omitempty"`
	AutoRoute            *bool    `json:"autoRoute,omitempty"`
	AutoRedirect         *bool    `json:"autoRedirect,omitempty"`
	AutoDetectInterface  *bool    `json:"autoDetectInterface,omitempty"`
	StrictRoute          *bool    `json:"strictRoute,omitempty"`
	MTU                  *int     `json:"mtu,omitempty"`
	CongestionController string   `json:"congestionController,omitempty"` // cubic | reno | bbr
	DNSHijack            []string `json:"dnsHijack,omitempty"`
	RouteExcludeAddress  []string `json:"routeExcludeAddress,omitempty"`
}

// SnifferOverride controls protocol sniffing.
type SnifferOverride struct {
	Enable              bool     `json:"enable"`
	ParsePureIP         *bool    `json:"parsePureIp,omitempty"`
	OverrideDestination *bool    `json:"overrideDestination,omitempty"`
	ForceDomain         []string `json:"forceDomain,omitempty"`
	SkipDomain          []string `json:"skipDomain,omitempty"`
	HTTPPorts           []string `json:"httpPorts,omitempty"`
	TLSPorts            []string `json:"tlsPorts,omitempty"`
	QUICPorts           []string `json:"quicPorts,omitempty"`
}

// RulesOverride prepends or appends custom Clash/Concord rules.
type RulesOverride struct {
	Enable       bool     `json:"enable"`
	PrependRules []string `json:"prependRules,omitempty"`
	AppendRules  []string `json:"appendRules,omitempty"`
}

// Overrides holds all user-configured profile overrides persisted in /data/state/overrides.json.
type Overrides struct {
	Network NetworkOverride `json:"network"`
	DNS     DNSOverride     `json:"dns"`
	TUN     TUNOverride     `json:"tun"`
	Sniffer SnifferOverride `json:"sniffer"`
	Rules   RulesOverride   `json:"rules"`
}

// MitmLimits mirrors Concord's mitm.limits resource caps (0 keeps default).
type MitmLimits struct {
	MaxBodySize       int64 `json:"maxBodySize"`
	BodyBuffer        int64 `json:"bodyBuffer"`
	CertificateCache  int64 `json:"certificateCache"`
	MaxSessions       int64 `json:"maxSessions"`
	ScriptConcurrency int64 `json:"scriptConcurrency"`
	ScriptMemory      int64 `json:"scriptMemory"`
	CaptureEntries    int64 `json:"captureEntries"`
	CaptureBytes      int64 `json:"captureBytes"`
}

// MitmModule represents a Surge/Loon/Quantumult X/Stash module managed in the Web UI.
type MitmModule struct {
	ID        string            `json:"id"`
	Name      string            `json:"name"`
	Format    string            `json:"format"` // surge | loon | qx | stash | auto
	Enabled   bool              `json:"enabled"`
	URL       string            `json:"url,omitempty"`
	Content   string            `json:"content"`
	Arguments map[string]string `json:"arguments,omitempty"`
	UpdatedAt time.Time         `json:"updatedAt"`
}

// MitmConfig is persisted in /data/state/mitm.json and merged into config.yaml's mitm section.
type MitmConfig struct {
	Enable                       bool              `json:"enable"`
	Hostname                     []string          `json:"hostname"`
	HostnameDisabled             []string          `json:"hostnameDisabled"`
	SkipServerCertVerify         bool              `json:"skipServerCertVerify"`
	SkipServerCertVerifyHostname []string          `json:"skipServerCertVerifyHostname"`
	ClientSourceAddress          []string          `json:"clientSourceAddress"`
	H2                           bool              `json:"h2"`
	AutoQuicBlock                *bool             `json:"autoQuicBlock,omitempty"`
	ModuleLanguage               string            `json:"moduleLanguage,omitempty"`
	ModulePolicy                 map[string]string `json:"modulePolicy,omitempty"`
	Limits                       MitmLimits        `json:"limits"`
	Modules                      []MitmModule      `json:"modules"`
}

// CheckWarning matches Concord's `concord -t` JSON warning item.
type CheckWarning struct {
	Level   string         `json:"level"`
	Code    string         `json:"code"`
	Path    string         `json:"path,omitempty"`
	Key     string         `json:"key,omitempty"`
	Message string         `json:"message"`
	Subject map[string]any `json:"subject,omitempty"`
}

// CheckResult is the structured output of `concord -t`.
type CheckResult struct {
	Valid    bool           `json:"valid"`
	Error    string         `json:"error,omitempty"`
	Warnings []CheckWarning `json:"warnings"`
	Raw      string         `json:"raw,omitempty"`
}

// BackupProfile stores metadata + raw YAML content in a backup archive.
type BackupProfile struct {
	Meta    ProfileMeta `json:"meta"`
	Content string      `json:"content"`
}

// BackupBundle is exported/imported by /api/v1/backup/*.
type BackupBundle struct {
	Version    int             `json:"version"`
	ExportedAt time.Time       `json:"exportedAt"`
	ActiveID   string          `json:"activeId"`
	Profiles   []BackupProfile `json:"profiles"`
	Overrides  Overrides       `json:"overrides"`
	Mitm       MitmConfig      `json:"mitm"`
}

// DefaultOverrides returns sane defaults for the overrides form (disabled by default until customized).
func DefaultOverrides() Overrides {
	mixedPort := 7890
	allowLan := true
	ipv6 := false
	unifiedDelay := true
	tcpConcurrent := true
	dnsIPv6 := false
	useHosts := true
	autoRoute := true
	autoDetect := true
	strictRoute := false
	mtu := 9000
	parsePureIP := true
	overrideDest := true

	return Overrides{
		Network: NetworkOverride{
			Enable:          false,
			Mode:            "rule",
			MixedPort:       &mixedPort,
			AllowLAN:        &allowLan,
			BindAddress:     "*",
			IPv6:            &ipv6,
			LogLevel:        "info",
			UnifiedDelay:    &unifiedDelay,
			TCPConcurrent:   &tcpConcurrent,
			FindProcessMode: "off",
		},
		DNS: DNSOverride{
			Enable:       false,
			Listen:       "0.0.0.0:1053",
			IPv6:         &dnsIPv6,
			EnhancedMode: "fake-ip",
			FakeIPRange:  "198.18.0.1/16",
			FakeIPFilter: []string{
				"*.lan",
				"*.local",
				"localhost.ptlogin2.qq.com",
				"+.msftconnecttest.com",
				"+.msftncsi.com",
			},
			DefaultNameserver: []string{"223.5.5.5", "119.29.29.29"},
			Nameserver: []string{
				"https://dns.alidns.com/dns-query",
				"https://doh.pub/dns-query",
			},
			UseHosts: &useHosts,
		},
		TUN: TUNOverride{
			Enable:               false,
			Device:               "concord0",
			AutoRoute:            &autoRoute,
			AutoDetectInterface:  &autoDetect,
			StrictRoute:          &strictRoute,
			MTU:                  &mtu,
			CongestionController: "cubic",
			DNSHijack:            []string{"any:53", "tcp://any:53"},
			RouteExcludeAddress: []string{
				"192.168.0.0/16",
				"10.0.0.0/8",
				"172.16.0.0/12",
			},
		},
		Sniffer: SnifferOverride{
			Enable:              false,
			ParsePureIP:         &parsePureIP,
			OverrideDestination: &overrideDest,
			HTTPPorts:           []string{"80", "8080-8880"},
			TLSPorts:            []string{"443", "8443"},
			QUICPorts:           []string{"443", "8443"},
		},
		Rules: RulesOverride{
			Enable:       false,
			PrependRules: []string{},
			AppendRules:  []string{},
		},
	}
}

// DefaultMitmConfig returns an initialized empty MitmConfig.
func DefaultMitmConfig() MitmConfig {
	return MitmConfig{
		Enable:                       false,
		Hostname:                     []string{},
		HostnameDisabled:             []string{},
		SkipServerCertVerify:         false,
		SkipServerCertVerifyHostname: []string{},
		ClientSourceAddress:          []string{},
		H2:                           true,
		ModuleLanguage:               "zh-Hans",
		ModulePolicy:                 map[string]string{},
		Modules:                      []MitmModule{},
	}
}
