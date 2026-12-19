use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    let opt = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscriptionInfo {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub upload: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub download: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub total: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub expire: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileMeta {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub name: String,
    #[serde(rename = "type", default, deserialize_with = "deserialize_null_default")]
    pub profile_type: String,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub url: String,
    #[serde(rename = "autoUpdate", default, deserialize_with = "deserialize_null_default")]
    pub auto_update: bool,
    #[serde(rename = "updateIntervalHours", default, deserialize_with = "deserialize_null_default")]
    pub update_interval_hours: i32,
    #[serde(rename = "updatedAt", default = "Utc::now")]
    pub updated_at: DateTime<Utc>,
    #[serde(rename = "createdAt", default = "Utc::now")]
    pub created_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<SubscriptionInfo>,
    #[serde(rename = "lastError", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub last_error: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub size: i64,
}

impl Default for ProfileMeta {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            id: String::new(),
            name: String::new(),
            profile_type: String::new(),
            url: String::new(),
            auto_update: false,
            update_interval_hours: 0,
            updated_at: now,
            created_at: now,
            subscription: None,
            last_error: String::new(),
            size: 0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfilesState {
    #[serde(rename = "activeId", default, deserialize_with = "deserialize_null_default")]
    pub active_id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub items: Vec<ProfileMeta>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkOverride {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enable: bool,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub mode: String,
    #[serde(rename = "mixedPort", default, skip_serializing_if = "Option::is_none")]
    pub mixed_port: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<i32>,
    #[serde(rename = "socksPort", default, skip_serializing_if = "Option::is_none")]
    pub socks_port: Option<i32>,
    #[serde(rename = "redirPort", default, skip_serializing_if = "Option::is_none")]
    pub redir_port: Option<i32>,
    #[serde(rename = "tproxyPort", default, skip_serializing_if = "Option::is_none")]
    pub tproxy_port: Option<i32>,
    #[serde(rename = "allowLan", default, skip_serializing_if = "Option::is_none")]
    pub allow_lan: Option<bool>,
    #[serde(rename = "bindAddress", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub bind_address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<bool>,
    #[serde(rename = "logLevel", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub log_level: String,
    #[serde(rename = "unifiedDelay", default, skip_serializing_if = "Option::is_none")]
    pub unified_delay: Option<bool>,
    #[serde(rename = "tcpConcurrent", default, skip_serializing_if = "Option::is_none")]
    pub tcp_concurrent: Option<bool>,
    #[serde(rename = "findProcessMode", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub find_process_mode: String,
    #[serde(rename = "lanAllowedIps", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub lan_allowed_ips: Vec<String>,
    #[serde(rename = "lanDisallowedIps", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub lan_disallowed_ips: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub authentication: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DNSOverride {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enable: bool,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub listen: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<bool>,
    #[serde(rename = "enhancedMode", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub enhanced_mode: String,
    #[serde(rename = "fakeIpRange", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub fake_ip_range: String,
    #[serde(rename = "fakeIpFilter", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub fake_ip_filter: Vec<String>,
    #[serde(rename = "defaultNameserver", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub default_nameserver: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub nameserver: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub fallback: Vec<String>,
    #[serde(rename = "useHosts", default, skip_serializing_if = "Option::is_none")]
    pub use_hosts: Option<bool>,
    #[serde(rename = "respectRules", default, skip_serializing_if = "Option::is_none")]
    pub respect_rules: Option<bool>,
    #[serde(rename = "appendSystem", default, skip_serializing_if = "Option::is_none")]
    pub append_system: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TUNOverride {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enable: bool,
    #[serde(rename = "forceDisable", default, skip_serializing_if = "is_false", deserialize_with = "deserialize_null_default")]
    pub force_disable: bool,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub device: String,
    #[serde(rename = "autoRoute", default, skip_serializing_if = "Option::is_none")]
    pub auto_route: Option<bool>,
    #[serde(rename = "autoRedirect", default, skip_serializing_if = "Option::is_none")]
    pub auto_redirect: Option<bool>,
    #[serde(rename = "autoDetectInterface", default, skip_serializing_if = "Option::is_none")]
    pub auto_detect_interface: Option<bool>,
    #[serde(rename = "strictRoute", default, skip_serializing_if = "Option::is_none")]
    pub strict_route: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mtu: Option<i32>,
    #[serde(rename = "congestionController", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub congestion_controller: String,
    #[serde(rename = "dnsHijack", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub dns_hijack: Vec<String>,
    #[serde(rename = "routeExcludeAddress", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub route_exclude_address: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SnifferOverride {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enable: bool,
    #[serde(rename = "parsePureIp", default, skip_serializing_if = "Option::is_none")]
    pub parse_pure_ip: Option<bool>,
    #[serde(rename = "overrideDestination", default, skip_serializing_if = "Option::is_none")]
    pub override_destination: Option<bool>,
    #[serde(rename = "forceDomain", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub force_domain: Vec<String>,
    #[serde(rename = "skipDomain", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub skip_domain: Vec<String>,
    #[serde(rename = "httpPorts", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub http_ports: Vec<String>,
    #[serde(rename = "tlsPorts", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub tls_ports: Vec<String>,
    #[serde(rename = "quicPorts", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub quic_ports: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RulesOverride {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enable: bool,
    #[serde(rename = "prependRules", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub prepend_rules: Vec<String>,
    #[serde(rename = "appendRules", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "deserialize_null_default")]
    pub append_rules: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Overrides {
    #[serde(default)]
    pub network: NetworkOverride,
    #[serde(default)]
    pub dns: DNSOverride,
    #[serde(default)]
    pub tun: TUNOverride,
    #[serde(default)]
    pub sniffer: SnifferOverride,
    #[serde(default)]
    pub rules: RulesOverride,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MitmLimits {
    #[serde(rename = "maxBodySize", default, deserialize_with = "deserialize_null_default")]
    pub max_body_size: i64,
    #[serde(rename = "bodyBuffer", default, deserialize_with = "deserialize_null_default")]
    pub body_buffer: i64,
    #[serde(rename = "certificateCache", default, deserialize_with = "deserialize_null_default")]
    pub certificate_cache: i64,
    #[serde(rename = "maxSessions", default, deserialize_with = "deserialize_null_default")]
    pub max_sessions: i64,
    #[serde(rename = "scriptConcurrency", default, deserialize_with = "deserialize_null_default")]
    pub script_concurrency: i64,
    #[serde(rename = "scriptMemory", default, deserialize_with = "deserialize_null_default")]
    pub script_memory: i64,
    #[serde(rename = "captureEntries", default, deserialize_with = "deserialize_null_default")]
    pub capture_entries: i64,
    #[serde(rename = "captureBytes", default, deserialize_with = "deserialize_null_default")]
    pub capture_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MitmModule {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub format: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub url: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<HashMap<String, String>>,
    #[serde(rename = "updatedAt", default = "Utc::now")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MitmConfig {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub enable: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub hostname: Vec<String>,
    #[serde(rename = "hostnameDisabled", default, deserialize_with = "deserialize_null_default")]
    pub hostname_disabled: Vec<String>,
    #[serde(rename = "skipServerCertVerify", default, deserialize_with = "deserialize_null_default")]
    pub skip_server_cert_verify: bool,
    #[serde(rename = "skipServerCertVerifyHostname", default, deserialize_with = "deserialize_null_default")]
    pub skip_server_cert_verify_hostname: Vec<String>,
    #[serde(rename = "clientSourceAddress", default, deserialize_with = "deserialize_null_default")]
    pub client_source_address: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub h2: bool,
    #[serde(rename = "autoQuicBlock", default, skip_serializing_if = "Option::is_none")]
    pub auto_quic_block: Option<bool>,
    #[serde(rename = "moduleLanguage", default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub module_language: String,
    #[serde(rename = "modulePolicy", default, skip_serializing_if = "HashMap::is_empty", deserialize_with = "deserialize_null_default")]
    pub module_policy: HashMap<String, String>,
    #[serde(default)]
    pub limits: MitmLimits,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub modules: Vec<MitmModule>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheckWarning {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub level: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub code: String,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub path: String,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub key: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheckResult {
    pub valid: bool,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub error: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub warnings: Vec<CheckWarning>,
    #[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "deserialize_null_default")]
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupProfile {
    pub meta: ProfileMeta,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBundle {
    #[serde(default)]
    pub version: i32,
    #[serde(rename = "exportedAt", default = "Utc::now")]
    pub exported_at: DateTime<Utc>,
    #[serde(rename = "activeId", default, deserialize_with = "deserialize_null_default")]
    pub active_id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub profiles: Vec<BackupProfile>,
    #[serde(default)]
    pub overrides: Overrides,
    #[serde(default)]
    pub mitm: MitmConfig,
}

pub fn default_overrides() -> Overrides {
    Overrides {
        network: NetworkOverride {
            enable: false,
            mode: "rule".to_string(),
            mixed_port: Some(7890),
            allow_lan: Some(true),
            bind_address: "*".to_string(),
            ipv6: Some(false),
            log_level: "info".to_string(),
            unified_delay: Some(true),
            tcp_concurrent: Some(true),
            find_process_mode: "off".to_string(),
            ..Default::default()
        },
        dns: DNSOverride {
            enable: false,
            listen: "0.0.0.0:1053".to_string(),
            ipv6: Some(false),
            enhanced_mode: "fake-ip".to_string(),
            fake_ip_range: "198.18.0.1/16".to_string(),
            fake_ip_filter: vec![
                "*.lan".to_string(),
                "*.local".to_string(),
                "localhost.ptlogin2.qq.com".to_string(),
                "+.msftconnecttest.com".to_string(),
                "+.msftncsi.com".to_string(),
            ],
            default_nameserver: vec!["223.5.5.5".to_string(), "119.29.29.29".to_string()],
            nameserver: vec![
                "https://dns.alidns.com/dns-query".to_string(),
                "https://doh.pub/dns-query".to_string(),
            ],
            use_hosts: Some(true),
            ..Default::default()
        },
        tun: TUNOverride {
            enable: false,
            force_disable: false,
            device: "concord0".to_string(),
            auto_route: Some(true),
            auto_redirect: None,
            auto_detect_interface: Some(true),
            strict_route: Some(false),
            mtu: Some(9000),
            congestion_controller: "cubic".to_string(),
            dns_hijack: vec!["any:53".to_string(), "tcp://any:53".to_string()],
            route_exclude_address: vec![
                "192.168.0.0/16".to_string(),
                "10.0.0.0/8".to_string(),
                "172.16.0.0/12".to_string(),
            ],
        },
        sniffer: SnifferOverride {
            enable: false,
            parse_pure_ip: Some(true),
            override_destination: Some(false),
            http_ports: vec!["80".to_string(), "8080-8880".to_string()],
            tls_ports: vec!["443".to_string(), "8443".to_string()],
            quic_ports: vec!["443".to_string(), "8443".to_string()],
            ..Default::default()
        },
        rules: RulesOverride {
            enable: false,
            prepend_rules: Vec::new(),
            append_rules: Vec::new(),
        },
    }
}

pub fn default_mitm_config() -> MitmConfig {
    MitmConfig {
        enable: false,
        hostname: Vec::new(),
        hostname_disabled: Vec::new(),
        skip_server_cert_verify: false,
        skip_server_cert_verify_hostname: Vec::new(),
        client_source_address: Vec::new(),
        h2: true,
        auto_quic_block: None,
        module_language: "zh-Hans".to_string(),
        module_policy: HashMap::new(),
        limits: MitmLimits::default(),
        modules: Vec::new(),
    }
}
