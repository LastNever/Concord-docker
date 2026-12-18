use std::fs::{self, OpenOptions};
use std::path::Path;

const CAP_NET_ADMIN_BIT: u32 = 12;

/// Checks whether the current Linux runtime (Docker container or native host) has both
/// `/dev/net/tun` access and `CAP_NET_ADMIN`, required for Concord's built-in TUN transparent gateway.
pub fn detect_tun_capability() -> (bool, String) {
    if cfg!(not(target_os = "linux")) {
        return (
            false,
            format!(
                "TUN transparent gateway requires Linux (current: {})",
                std::env::consts::OS
            ),
        );
    }
    check_tun_capability(Path::new("/dev/net/tun"), Path::new("/proc/self/status"))
}

pub fn check_tun_capability(tun_dev_path: &Path, proc_status_path: &Path) -> (bool, String) {
    let mut missing = Vec::new();

    if let Err(reason) = check_tun_device(tun_dev_path) {
        missing.push(reason);
    }

    match fs::read_to_string(proc_status_path) {
        Err(_) => missing.push("cannot verify CAP_NET_ADMIN".to_string()),
        Ok(content) => {
            if !parse_cap_eff_has_net_admin(&content) {
                missing.push("NET_ADMIN capability".to_string());
            }
        }
    }

    if !missing.is_empty() {
        return (false, format!("Missing {}", missing.join(" and ")));
    }
    (true, String::new())
}

fn check_tun_device(tun_dev_path: &Path) -> Result<(), String> {
    let meta = fs::metadata(tun_dev_path).map_err(|_| format!("{} device", tun_dev_path.display()))?;
    if meta.is_dir() {
        return Err(format!("{} device", tun_dev_path.display()));
    }
    // Opening /dev/net/tun read-write without TUNSETIFF creates no interface
    // and verifies device access (including container device cgroups).
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(tun_dev_path)
        .map_err(|e| format!("{} access ({e})", tun_dev_path.display()))?;
    Ok(())
}

/// Parses Linux `/proc/<pid>/status` and checks bit 12 (`CAP_NET_ADMIN`) in `CapEff`.
pub fn parse_cap_eff_has_net_admin(proc_status: &str) -> bool {
    for line in proc_status.lines() {
        if !line.starts_with("CapEff:") {
            continue;
        }
        let mut fields = line.split_whitespace();
        let _label = fields.next();
        let Some(hex_val) = fields.next() else {
            return false;
        };
        let Ok(mask) = u64::from_str_radix(hex_val, 16) else {
            return false;
        };
        return (mask & (1u64 << CAP_NET_ADMIN_BIT)) != 0;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_parse_cap_eff_has_net_admin() {
        let cases = [
            ("Name:\tconcord-webui\nCapEff:\t00000000a80425fb\n", false),
            ("Name:\tconcord-webui\nCapEff:\t00000000a80435fb\n", true),
            ("CapEff:\t0000000000001000\n", true),
            ("Name:\tconcord-webui\nPid:\t1\n", false),
            ("CapEff:\tzzzz\n", false),
        ];
        for (status, want) in cases {
            assert_eq!(parse_cap_eff_has_net_admin(status), want, "status={status}");
        }
    }

    #[test]
    fn test_check_tun_capability() {
        let dir = TempDir::new().unwrap();
        let fake_tun = dir.path().join("tun");
        fs::write(&fake_tun, b"").unwrap();

        let status_ok = dir.path().join("status_ok");
        fs::write(&status_ok, "CapEff:\t0000000000001000\n").unwrap();

        let status_nocap = dir.path().join("status_nocap");
        fs::write(&status_nocap, "CapEff:\t00000000a80425fb\n").unwrap();

        let (ok, reason) = check_tun_capability(&fake_tun, &status_ok);
        assert!(ok && reason.is_empty());

        let (ok, reason) = check_tun_capability(&fake_tun, &status_nocap);
        assert!(!ok && reason.contains("NET_ADMIN"));

        let (ok, reason) = check_tun_capability(&dir.path().join("missing_tun"), &status_nocap);
        assert!(!ok && reason.contains("missing_tun") && reason.contains("NET_ADMIN"));
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn test_detect_tun_capability_non_linux_message() {
        let (ok, reason) = detect_tun_capability();
        assert!(!ok);
        assert!(reason.contains("requires Linux"), "unexpected reason: {reason}");
        assert!(!reason.contains("container"), "should not assume container: {reason}");
    }
}
