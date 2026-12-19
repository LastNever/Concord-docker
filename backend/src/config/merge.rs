use std::collections::HashSet;

use serde_yaml::{Mapping, Value};

use crate::config::DEFAULT_PROFILE_YAML;
use crate::store::{
    DNSOverride, MitmConfig, NetworkOverride, Overrides, RulesOverride, SnifferOverride,
    TUNOverride,
};

pub struct SynthesizeOptions<'a> {
    pub base_yaml: &'a str,
    pub overrides: &'a Overrides,
    pub mitm: &'a MitmConfig,
    pub external_controller: &'a str,
    pub internal_secret: &'a str,
}

pub fn synthesize(opts: &SynthesizeOptions<'_>) -> Result<Vec<u8>, String> {
    let base = opts.base_yaml.trim();
    let base_src = if base.is_empty() {
        DEFAULT_PROFILE_YAML
    } else {
        base
    };

    let parsed: Value = serde_yaml::from_str(base_src)
        .map_err(|e| format!("parse base profile yaml: {e}"))?;

    let mut root = match parsed {
        Value::Mapping(m) => m,
        Value::Null => Mapping::new(),
        _ => return Err("parse base profile yaml: root document must be a mapping".to_string()),
    };

    apply_network_override(&mut root, &opts.overrides.network);
    apply_dns_override(&mut root, &opts.overrides.dns);
    apply_tun_override(&mut root, &opts.overrides.tun);
    apply_sniffer_override(&mut root, &opts.overrides.sniffer);
    apply_rules_override(&mut root, &opts.overrides.rules);
    apply_mitm_config(&mut root, opts.mitm);

    // Always enforce control-plane managed controller & secret so WebUI auth cannot be bypassed.
    if !opts.external_controller.is_empty() {
        set_str(&mut root, "external-controller", opts.external_controller);
    }
    if !opts.internal_secret.is_empty() {
        set_str(&mut root, "secret", opts.internal_secret);
    }
    root.remove(Value::String("external-ui".to_string()));

    let encoded = serde_yaml::to_string(&Value::Mapping(root))
        .map_err(|e| format!("encode merged yaml: {e}"))?;
    Ok(encoded.into_bytes())
}

fn key(k: &str) -> Value {
    Value::String(k.to_string())
}

fn set_str(map: &mut Mapping, k: &str, v: &str) {
    map.insert(key(k), Value::String(v.to_string()));
}

fn set_bool(map: &mut Mapping, k: &str, v: bool) {
    map.insert(key(k), Value::Bool(v));
}

fn set_i64(map: &mut Mapping, k: &str, v: i64) {
    map.insert(key(k), Value::Number(v.into()));
}

fn set_str_vec(map: &mut Mapping, k: &str, items: Vec<String>) {
    let seq = items.into_iter().map(Value::String).collect();
    map.insert(key(k), Value::Sequence(seq));
}

fn ensure_map<'a>(root: &'a mut Mapping, k: &str) -> &'a mut Mapping {
    let kv = key(k);
    let is_mapping = matches!(root.get(&kv), Some(Value::Mapping(_)));
    if !is_mapping {
        root.insert(kv.clone(), Value::Mapping(Mapping::new()));
    }
    match root.get_mut(&kv) {
        Some(Value::Mapping(m)) => m,
        _ => unreachable!(),
    }
}

fn clean_strings(items: &[String]) -> Vec<String> {
    items
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn merge_unique_strings(existing_raw: Option<&Value>, extra: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut add = |s: &str| {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return;
        }
        if seen.insert(trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
    };

    if let Some(Value::Sequence(seq)) = existing_raw {
        for item in seq {
            if let Value::String(s) = item {
                add(s);
            }
        }
    }
    for s in extra {
        add(s);
    }
    out
}

fn apply_network_override(root: &mut Mapping, n: &NetworkOverride) {
    if !n.enable {
        return;
    }
    if !n.mode.is_empty() {
        set_str(root, "mode", &n.mode);
    }
    if let Some(v) = n.mixed_port {
        set_i64(root, "mixed-port", v as i64);
    }
    if let Some(v) = n.port {
        set_i64(root, "port", v as i64);
    }
    if let Some(v) = n.socks_port {
        set_i64(root, "socks-port", v as i64);
    }
    if let Some(v) = n.redir_port {
        set_i64(root, "redir-port", v as i64);
    }
    if let Some(v) = n.tproxy_port {
        set_i64(root, "tproxy-port", v as i64);
    }
    if let Some(v) = n.allow_lan {
        set_bool(root, "allow-lan", v);
    }
    if !n.bind_address.trim().is_empty() {
        set_str(root, "bind-address", n.bind_address.trim());
    }
    if let Some(v) = n.ipv6 {
        set_bool(root, "ipv6", v);
    }
    if !n.log_level.is_empty() {
        set_str(root, "log-level", &n.log_level);
    }
    if let Some(v) = n.unified_delay {
        set_bool(root, "unified-delay", v);
    }
    if let Some(v) = n.tcp_concurrent {
        set_bool(root, "tcp-concurrent", v);
    }
    if !n.find_process_mode.is_empty() {
        set_str(root, "find-process-mode", &n.find_process_mode);
    }
    let ips = clean_strings(&n.lan_allowed_ips);
    if !ips.is_empty() {
        set_str_vec(root, "lan-allowed-ips", ips);
    }
    let ips = clean_strings(&n.lan_disallowed_ips);
    if !ips.is_empty() {
        set_str_vec(root, "lan-disallowed-ips", ips);
    }
    let auth = clean_strings(&n.authentication);
    if !auth.is_empty() {
        set_str_vec(root, "authentication", auth);
    }
}

fn apply_dns_override(root: &mut Mapping, d: &DNSOverride) {
    if !d.enable {
        return;
    }
    let dns = ensure_map(root, "dns");
    set_bool(dns, "enable", true);
    if !d.listen.trim().is_empty() {
        set_str(dns, "listen", d.listen.trim());
    }
    if let Some(v) = d.ipv6 {
        set_bool(dns, "ipv6", v);
    }
    if !d.enhanced_mode.is_empty() {
        set_str(dns, "enhanced-mode", &d.enhanced_mode);
    }
    if !d.fake_ip_range.trim().is_empty() {
        set_str(dns, "fake-ip-range", d.fake_ip_range.trim());
    }
    let items = clean_strings(&d.fake_ip_filter);
    if !items.is_empty() {
        let merged = merge_unique_strings(dns.get(key("fake-ip-filter")), &items);
        set_str_vec(dns, "fake-ip-filter", merged);
    }
    let items = clean_strings(&d.default_nameserver);
    if !items.is_empty() {
        set_str_vec(dns, "default-nameserver", items);
    }
    let items = clean_strings(&d.nameserver);
    if !items.is_empty() {
        set_str_vec(dns, "nameserver", items);
    }
    let items = clean_strings(&d.fallback);
    if !items.is_empty() {
        set_str_vec(dns, "fallback", items);
    }
    if let Some(v) = d.use_hosts {
        set_bool(dns, "use-hosts", v);
    }
    if let Some(v) = d.respect_rules {
        set_bool(dns, "respect-rules", v);
    }
    if let Some(v) = d.append_system {
        set_bool(dns, "append-system", v);
    }
}

fn apply_tun_override(root: &mut Mapping, t: &TUNOverride) {
    if t.force_disable {
        // Explicitly disable TUN even when the profile itself enables it.
        let tun = ensure_map(root, "tun");
        set_bool(tun, "enable", false);
        return;
    }
    if !t.enable {
        return;
    }
    let tun = ensure_map(root, "tun");
    set_bool(tun, "enable", true);
    if !t.device.trim().is_empty() {
        set_str(tun, "device", t.device.trim());
    }
    if let Some(v) = t.auto_route {
        set_bool(tun, "auto-route", v);
    }
    if let Some(v) = t.auto_redirect {
        set_bool(tun, "auto-redirect", v);
    }
    if let Some(v) = t.auto_detect_interface {
        set_bool(tun, "auto-detect-interface", v);
    }
    if let Some(v) = t.strict_route {
        set_bool(tun, "strict-route", v);
    }
    if let Some(mtu) = t.mtu {
        if mtu > 0 {
            set_i64(tun, "mtu", mtu as i64);
        }
    }
    if !t.congestion_controller.trim().is_empty() {
        set_str(tun, "congestion-controller", t.congestion_controller.trim());
    }
    let items = clean_strings(&t.dns_hijack);
    if !items.is_empty() {
        set_str_vec(tun, "dns-hijack", items);
    }
    let items = clean_strings(&t.route_exclude_address);
    if !items.is_empty() {
        let merged = merge_unique_strings(tun.get(key("route-exclude-address")), &items);
        set_str_vec(tun, "route-exclude-address", merged);
    }
}

fn apply_sniffer_override(root: &mut Mapping, s: &SnifferOverride) {
    if !s.enable {
        return;
    }
    let sniffer = ensure_map(root, "sniffer");
    set_bool(sniffer, "enable", true);
    if let Some(v) = s.parse_pure_ip {
        set_bool(sniffer, "parse-pure-ip", v);
    }
    if let Some(v) = s.override_destination {
        set_bool(sniffer, "override-destination", v);
    }
    let items = clean_strings(&s.force_domain);
    if !items.is_empty() {
        set_str_vec(sniffer, "force-domain", items);
    }
    let items = clean_strings(&s.skip_domain);
    if !items.is_empty() {
        set_str_vec(sniffer, "skip-domain", items);
    }

    let mut sniff_map = Mapping::new();
    let ports = clean_strings(&s.http_ports);
    if !ports.is_empty() {
        let mut m = Mapping::new();
        set_str_vec(&mut m, "ports", ports);
        set_bool(&mut m, "override-destination", true);
        sniff_map.insert(key("HTTP"), Value::Mapping(m));
    }
    let ports = clean_strings(&s.tls_ports);
    if !ports.is_empty() {
        let mut m = Mapping::new();
        set_str_vec(&mut m, "ports", ports);
        sniff_map.insert(key("TLS"), Value::Mapping(m));
    }
    let ports = clean_strings(&s.quic_ports);
    if !ports.is_empty() {
        let mut m = Mapping::new();
        set_str_vec(&mut m, "ports", ports);
        sniff_map.insert(key("QUIC"), Value::Mapping(m));
    }
    if !sniff_map.is_empty() {
        sniffer.insert(key("sniff"), Value::Mapping(sniff_map));
    }
}

fn apply_rules_override(root: &mut Mapping, r: &RulesOverride) {
    if !r.enable {
        return;
    }
    let prepend = clean_strings(&r.prepend_rules);
    let append_rules = clean_strings(&r.append_rules);
    if prepend.is_empty() && append_rules.is_empty() {
        return;
    }

    let mut existing: Vec<String> = Vec::new();
    if let Some(Value::Sequence(seq)) = root.get(key("rules")) {
        for item in seq {
            if let Value::String(s) = item {
                existing.push(s.clone());
            }
        }
    }

    // Insert append_rules right before any final MATCH rule so they remain reachable.
    let mut match_idx: Option<usize> = None;
    for i in (0..existing.len()).rev() {
        if existing[i].trim().to_ascii_uppercase().starts_with("MATCH,") {
            match_idx = Some(i);
            break;
        }
    }

    let mut merged = Vec::with_capacity(prepend.len() + existing.len() + append_rules.len());
    merged.extend(prepend);
    if let Some(idx) = match_idx {
        merged.extend(existing[..idx].iter().cloned());
        merged.extend(append_rules);
        merged.extend(existing[idx..].iter().cloned());
    } else {
        merged.extend(existing);
        merged.extend(append_rules);
    }
    set_str_vec(root, "rules", merged);
}

fn apply_mitm_config(root: &mut Mapping, m: &MitmConfig) {
    if !m.enable && m.modules.is_empty() && m.hostname.is_empty() {
        return;
    }
    let mut mitm = Mapping::new();
    set_bool(&mut mitm, "enable", m.enable);

    let hosts = clean_strings(&m.hostname);
    if !hosts.is_empty() {
        set_str_vec(&mut mitm, "hostname", hosts);
    }
    let hosts = clean_strings(&m.hostname_disabled);
    if !hosts.is_empty() {
        set_str_vec(&mut mitm, "hostname-disabled", hosts);
    }
    if m.skip_server_cert_verify {
        set_bool(&mut mitm, "skip-server-cert-verify", true);
    }
    let hosts = clean_strings(&m.skip_server_cert_verify_hostname);
    if !hosts.is_empty() {
        set_str_vec(&mut mitm, "skip-server-cert-verify-hostname", hosts);
    }
    let addrs = clean_strings(&m.client_source_address);
    if !addrs.is_empty() {
        set_str_vec(&mut mitm, "client-source-address", addrs);
    }
    if m.h2 {
        set_bool(&mut mitm, "h2", true);
    }
    if let Some(v) = m.auto_quic_block {
        set_bool(&mut mitm, "auto-quic-block", v);
    }
    if !m.module_language.trim().is_empty() {
        set_str(&mut mitm, "module-language", m.module_language.trim());
    }
    if !m.module_policy.is_empty() {
        let mut pol = Mapping::new();
        for (k, v) in &m.module_policy {
            pol.insert(key(k), Value::String(v.clone()));
        }
        mitm.insert(key("module-policy"), Value::Mapping(pol));
    }

    let mut limits = Mapping::new();
    if m.limits.max_body_size > 0 {
        set_i64(&mut limits, "max-body-size", m.limits.max_body_size);
    }
    if m.limits.body_buffer > 0 {
        set_i64(&mut limits, "body-buffer", m.limits.body_buffer);
    }
    if m.limits.certificate_cache > 0 {
        set_i64(&mut limits, "certificate-cache", m.limits.certificate_cache);
    }
    if m.limits.max_sessions > 0 {
        set_i64(&mut limits, "max-sessions", m.limits.max_sessions);
    }
    if m.limits.script_concurrency > 0 {
        set_i64(&mut limits, "script-concurrency", m.limits.script_concurrency);
    }
    if m.limits.script_memory > 0 {
        set_i64(&mut limits, "script-memory", m.limits.script_memory);
    }
    if m.limits.capture_entries > 0 {
        set_i64(&mut limits, "capture-entries", m.limits.capture_entries);
    }
    if m.limits.capture_bytes > 0 {
        set_i64(&mut limits, "capture-bytes", m.limits.capture_bytes);
    }
    if !limits.is_empty() {
        mitm.insert(key("limits"), Value::Mapping(limits));
    }

    if !m.modules.is_empty() {
        let mut mods = Vec::with_capacity(m.modules.len());
        for mod_item in &m.modules {
            if mod_item.name.trim().is_empty() || mod_item.content.trim().is_empty() {
                continue;
            }
            let mut entry = Mapping::new();
            set_str(&mut entry, "name", mod_item.name.trim());
            set_str(&mut entry, "text", &mod_item.content);
            set_bool(&mut entry, "enabled", mod_item.enabled);
            if let Some(args) = &mod_item.arguments {
                if !args.is_empty() {
                    let mut arg_map = Mapping::new();
                    for (k, v) in args {
                        arg_map.insert(key(k), Value::String(v.clone()));
                    }
                    entry.insert(key("arguments"), Value::Mapping(arg_map));
                }
            }
            mods.push(Value::Mapping(entry));
        }
        if !mods.is_empty() {
            mitm.insert(key("modules"), Value::Sequence(mods));
        }
    }

    root.insert(key("mitm"), Value::Mapping(mitm));
}

/// Returns one-click override configurations for common deployment scenarios.
pub fn preset_overrides(name: &str, current: Overrides) -> Option<Overrides> {
    match name {
        "lan-proxy" => {
            let mut ov = current;
            ov.network.enable = true;
            ov.network.mode = "rule".to_string();
            ov.network.mixed_port = Some(7890);
            ov.network.allow_lan = Some(true);
            ov.network.bind_address = "*".to_string();
            ov.network.ipv6 = Some(false);
            ov.network.log_level = "info".to_string();
            ov.network.unified_delay = Some(true);
            ov.network.tcp_concurrent = Some(true);
            ov.network.find_process_mode = "off".to_string();

            ov.dns.enable = true;
            ov.dns.listen = "0.0.0.0:1053".to_string();
            ov.dns.ipv6 = Some(false);
            ov.dns.enhanced_mode = "fake-ip".to_string();
            ov.dns.fake_ip_range = "198.18.0.1/16".to_string();
            ov.dns.use_hosts = Some(true);
            ov.dns.append_system = Some(false);
            if ov.dns.default_nameserver.is_empty() {
                ov.dns.default_nameserver =
                    vec!["223.5.5.5".to_string(), "119.29.29.29".to_string()];
            }
            if ov.dns.nameserver.is_empty() {
                ov.dns.nameserver = vec![
                    "https://dns.alidns.com/dns-query".to_string(),
                    "https://doh.pub/dns-query".to_string(),
                ];
            }

            ov.tun.enable = false;
            // Explicitly force TUN off so subscriptions with tun.enable: true don't break unprivileged containers.
            ov.tun.force_disable = true;
            Some(ov)
        }
        "gateway" => {
            let mut ov = current;
            ov.network.enable = true;
            ov.network.mode = "rule".to_string();
            ov.network.mixed_port = Some(7890);
            ov.network.allow_lan = Some(true);
            ov.network.bind_address = "*".to_string();
            ov.network.ipv6 = Some(false);
            ov.network.log_level = "info".to_string();
            ov.network.unified_delay = Some(true);
            ov.network.tcp_concurrent = Some(true);
            ov.network.find_process_mode = "off".to_string();

            ov.dns.enable = true;
            ov.dns.listen = "0.0.0.0:53".to_string();
            ov.dns.ipv6 = Some(false);
            ov.dns.enhanced_mode = "fake-ip".to_string();
            ov.dns.fake_ip_range = "198.18.0.1/16".to_string();
            ov.dns.use_hosts = Some(true);
            ov.dns.append_system = Some(false);
            ov.dns.fake_ip_filter = vec![
                "*.lan".to_string(),
                "*.local".to_string(),
                "geosite:private".to_string(),
                "geosite:cn".to_string(),
                "geosite:connectivity-check".to_string(),
                "localhost.ptlogin2.qq.com".to_string(),
                "+.msftconnecttest.com".to_string(),
                "+.msftncsi.com".to_string(),
                "ntp.*.com".to_string(),
                "time.*.com".to_string(),
            ];
            ov.dns.default_nameserver = vec!["223.5.5.5".to_string(), "119.29.29.29".to_string()];
            ov.dns.nameserver = vec![
                "https://dns.alidns.com/dns-query".to_string(),
                "https://doh.pub/dns-query".to_string(),
            ];

            ov.tun.enable = true;
            ov.tun.force_disable = false;
            ov.tun.device = "concord0".to_string();
            ov.tun.auto_route = Some(true);
            ov.tun.auto_redirect = None;
            ov.tun.auto_detect_interface = Some(true);
            ov.tun.strict_route = Some(true);
            ov.tun.mtu = Some(1500);
            ov.tun.congestion_controller = "cubic".to_string();
            ov.tun.dns_hijack = vec!["any:53".to_string(), "tcp://any:53".to_string()];
            ov.tun.route_exclude_address = vec![
                "10.0.0.0/8".to_string(),
                "172.16.0.0/12".to_string(),
                "192.168.0.0/16".to_string(),
                "169.254.0.0/16".to_string(),
                "100.64.0.0/10".to_string(),
                "fc00::/7".to_string(),
                "fe80::/10".to_string(),
            ];

            ov.sniffer.enable = true;
            ov.sniffer.parse_pure_ip = Some(true);
            ov.sniffer.override_destination = Some(false);
            ov.sniffer.http_ports = vec!["80".to_string(), "8080-8880".to_string()];
            ov.sniffer.tls_ports = vec!["443".to_string(), "8443".to_string()];
            ov.sniffer.quic_ports = vec!["443".to_string(), "8443".to_string()];
            Some(ov)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{default_mitm_config, default_overrides, MitmModule};
    use chrono::Utc;

    fn get_str_vec(val: &Value) -> Vec<String> {
        val.as_sequence()
            .map(|seq| {
                seq.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn test_synthesize_merges_overrides_and_enforces_controller() {
        let base_yaml = r#"mixed-port: 1080
external-controller: 0.0.0.0:9999
secret: leaked-secret
external-ui: /tmp/ui
rules:
  - DOMAIN-SUFFIX,example.com,DIRECT
  - MATCH,Proxy
"#;
        let mut ov = preset_overrides("gateway", default_overrides()).unwrap();
        ov.rules.enable = true;
        ov.rules.prepend_rules = vec!["DOMAIN,top.example,DIRECT".to_string()];
        ov.rules.append_rules = vec!["DOMAIN,before-match.example,REJECT".to_string()];

        let mut mitm = default_mitm_config();
        mitm.enable = true;
        mitm.hostname = vec!["*.example.org".to_string(), "-api.example.org".to_string()];
        mitm.limits.script_concurrency = 6;
        mitm.modules = vec![MitmModule {
            id: "m1".to_string(),
            name: "adblock".to_string(),
            format: "surge".to_string(),
            enabled: true,
            url: String::new(),
            content: "#!name=AdBlock\n[MITM]\nhostname = %APPEND% ads.example.com\n".to_string(),
            arguments: None,
            updated_at: Utc::now(),
        }];

        let out = synthesize(&SynthesizeOptions {
            base_yaml,
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "internal-only-secret",
        })
        .unwrap();

        let parsed: Value = serde_yaml::from_slice(&out).unwrap();
        assert_eq!(parsed["external-controller"].as_str(), Some("127.0.0.1:9090"));
        assert_eq!(parsed["secret"].as_str(), Some("internal-only-secret"));
        assert!(parsed.get("external-ui").is_none());
        assert_eq!(parsed["mixed-port"].as_i64(), Some(7890));
        assert_eq!(parsed["allow-lan"].as_bool(), Some(true));

        let rules = get_str_vec(&parsed["rules"]);
        assert_eq!(
            rules,
            vec![
                "DOMAIN,top.example,DIRECT",
                "DOMAIN-SUFFIX,example.com,DIRECT",
                "DOMAIN,before-match.example,REJECT",
                "MATCH,Proxy",
            ]
        );

        assert_eq!(parsed["tun"]["enable"].as_bool(), Some(true));
        assert_eq!(parsed["tun"]["device"].as_str(), Some("concord0"));
        assert_eq!(parsed["dns"]["listen"].as_str(), Some("0.0.0.0:53"));
        assert_eq!(parsed["mitm"]["enable"].as_bool(), Some(true));
        assert_eq!(parsed["mitm"]["modules"].as_sequence().unwrap().len(), 1);
    }

    #[test]
    fn test_synthesize_fallback_default_profile() {
        let ov = default_overrides();
        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml: "",
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();
        assert_eq!(parsed["mixed-port"].as_i64(), Some(7890));
    }

    #[test]
    fn test_lan_proxy_forces_tun_off_despite_profile_tun() {
        let base_yaml = r#"mixed-port: 7890
tun:
  enable: true
  stack: mixed
  dns-hijack:
    - any:53
rules:
  - MATCH,DIRECT
"#;
        let ov = preset_overrides("lan-proxy", default_overrides()).unwrap();
        assert!(!ov.tun.enable);
        assert!(ov.tun.force_disable);

        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml,
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();
        assert_eq!(parsed["tun"]["enable"].as_bool(), Some(false));
    }

    #[test]
    fn test_gateway_preset_omits_auto_redirect() {
        let ov = preset_overrides("gateway", default_overrides()).unwrap();
        assert!(ov.tun.enable);
        assert!(ov.tun.auto_redirect.is_none());

        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml: "mixed-port: 7890\nrules:\n  - MATCH,DIRECT\n",
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();
        assert_eq!(parsed["tun"]["enable"].as_bool(), Some(true));
        assert!(parsed["tun"].get("auto-redirect").is_none());
    }

    #[test]
    fn test_tun_override_explicit_enable_writes_auto_redirect() {
        let mut ov = default_overrides();
        ov.tun.enable = true;
        ov.tun.auto_redirect = Some(true);

        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml: "",
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();
        assert_eq!(parsed["tun"]["auto-redirect"].as_bool(), Some(true));
    }

    #[test]
    fn test_gateway_preset_disables_append_system_and_excludes_all_private_cidrs() {
        let base_yaml = r#"mixed-port: 7890
dns:
  enable: true
  append-system: true
rules:
  - MATCH,DIRECT
"#;
        let ov = preset_overrides("gateway", default_overrides()).unwrap();
        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml,
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();
        assert_eq!(parsed["dns"]["append-system"].as_bool(), Some(false));

        let excl = get_str_vec(&parsed["tun"]["route-exclude-address"]);
        for want in [
            "10.0.0.0/8",
            "172.16.0.0/12",
            "192.168.0.0/16",
            "169.254.0.0/16",
            "100.64.0.0/10",
            "fc00::/7",
            "fe80::/10",
        ] {
            assert!(excl.contains(&want.to_string()), "missing {want}");
        }
    }

    #[test]
    fn test_gateway_preset_union_merges_fake_ip_filter_and_route_exclude() {
        let base_yaml = r#"mixed-port: 7890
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
"#;
        let ov = preset_overrides("gateway", default_overrides()).unwrap();
        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml,
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();

        let fif = get_str_vec(&parsed["dns"]["fake-ip-filter"]);
        for want in [
            "nas.example.com",
            "+.ts.net",
            "*.lan",
            "geosite:private",
            "geosite:cn",
            "geosite:connectivity-check",
        ] {
            assert!(fif.contains(&want.to_string()), "fake-ip-filter missing {want}");
        }
        assert_eq!(fif.iter().filter(|s| s.as_str() == "*.lan").count(), 1);

        let excl = get_str_vec(&parsed["tun"]["route-exclude-address"]);
        for want in ["198.51.100.0/24", "10.0.0.0/8", "100.64.0.0/10", "fc00::/7"] {
            assert!(excl.contains(&want.to_string()), "route-exclude missing {want}");
        }
        assert_eq!(excl.iter().filter(|s| s.as_str() == "10.0.0.0/8").count(), 1);
    }

    #[test]
    fn test_gateway_preset_sniffer_override_destination_and_tun_mtu() {
        let def = default_overrides();
        assert_eq!(def.sniffer.override_destination, Some(false));

        let ov = preset_overrides("gateway", def).unwrap();
        assert_eq!(ov.sniffer.override_destination, Some(false));
        assert_eq!(ov.tun.mtu, Some(1500));

        let mitm = default_mitm_config();
        let out = synthesize(&SynthesizeOptions {
            base_yaml: "mixed-port: 7890\nrules:\n  - MATCH,DIRECT\n",
            overrides: &ov,
            mitm: &mitm,
            external_controller: "127.0.0.1:9090",
            internal_secret: "sec",
        })
        .unwrap();
        let parsed: Value = serde_yaml::from_slice(&out).unwrap();

        assert_eq!(
            parsed["sniffer"]["override-destination"].as_bool(),
            Some(false)
        );
        assert_eq!(
            parsed["sniffer"]["sniff"]["HTTP"]["override-destination"].as_bool(),
            Some(true)
        );
        assert!(parsed["sniffer"]["sniff"]["TLS"]
            .get("override-destination")
            .is_none());
        assert!(parsed["sniffer"]["sniff"]["QUIC"]
            .get("override-destination")
            .is_none());
        assert_eq!(parsed["tun"]["mtu"].as_i64(), Some(1500));
    }
}
