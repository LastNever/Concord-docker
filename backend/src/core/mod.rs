pub mod geodata;
pub mod signal;
pub mod tun_cap;

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{oneshot, Notify};
use tracing::{info, warn};

use crate::auth::generate_random_secret;
use crate::config::{synthesize, AppConfig, SynthesizeOptions};
use crate::store::{fetch_subscription, CheckResult, CheckWarning, Store};

const MAX_CORE_LOGS: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct CoreStatus {
    pub running: bool,
    pub pid: u32,
    #[serde(rename = "startedAt", skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(rename = "uptimeSeconds")]
    pub uptime_seconds: i64,
    #[serde(rename = "restartCount")]
    pub restart_count: i32,
    #[serde(rename = "concordVersion")]
    pub concord_version: String,
    #[serde(rename = "controlVersion")]
    pub control_version: String,
    #[serde(rename = "coreAddr")]
    pub core_addr: String,
    #[serde(rename = "activeProfileId")]
    pub active_profile_id: String,
    #[serde(rename = "activeProfileName")]
    pub active_profile_name: String,
    #[serde(rename = "memoryRssBytes")]
    pub memory_rss_bytes: i64,
    #[serde(rename = "lastError", skip_serializing_if = "String::is_empty")]
    pub last_error: String,
    #[serde(rename = "lastCheck", skip_serializing_if = "Option::is_none")]
    pub last_check: Option<CheckResult>,
    pub platform: String,
    #[serde(rename = "tunCapable")]
    pub tun_capable: bool,
    #[serde(rename = "tunIncapableReason", skip_serializing_if = "String::is_empty")]
    pub tun_incapable_reason: String,
}

#[derive(Debug)]
enum RestReloadError {
    Unavailable(String),
    Rejected(String),
}

impl std::fmt::Display for RestReloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RestReloadError::Unavailable(m) => write!(f, "concord REST API unavailable: {m}"),
            RestReloadError::Rejected(m) => write!(f, "{m}"),
        }
    }
}

struct CoreRuntime {
    generation: u64,
    pid: Option<u32>,
    kill_tx: Option<oneshot::Sender<()>>,
    running: bool,
    stopping: bool,
    want_running: bool,
    started_at: Option<DateTime<Utc>>,
    started_instant: Option<Instant>,
    restart_count: i32,
    concord_ver: String,
    last_error: String,
    last_check: Option<CheckResult>,
    backoff: Duration,
    core_logs: VecDeque<String>,
}

pub struct CoreManager {
    cfg: AppConfig,
    store: Arc<Store>,
    internal_secret: String,
    active_cfg_path: PathBuf,
    runtime: RwLock<CoreRuntime>,
    stop_notify: Notify,
    http_client: reqwest::Client,
    tun_capable: bool,
    tun_incapable_reason: String,
}

impl CoreManager {
    pub fn new(cfg: AppConfig, store: Arc<Store>) -> Result<Self, String> {
        fs::create_dir_all(&cfg.concord_dir)
            .map_err(|e| format!("create concord home dir: {e}"))?;
        fs::create_dir_all(&cfg.state_dir)
            .map_err(|e| format!("create state dir: {e}"))?;

        let internal_secret = load_or_create_core_secret(&cfg.state_dir)?;
        let active_cfg_path = cfg.state_dir.join("active-config.yaml");
        let concord_ver = detect_concord_version();
        let (tun_capable, tun_incapable_reason) = tun_cap::detect_tun_capability();

        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .no_proxy()
            .build()
            .map_err(|e| format!("create http client: {e}"))?;

        Ok(Self {
            cfg,
            store,
            internal_secret,
            active_cfg_path,
            runtime: RwLock::new(CoreRuntime {
                generation: 0,
                pid: None,
                kill_tx: None,
                running: false,
                stopping: false,
                want_running: false,
                started_at: None,
                started_instant: None,
                restart_count: 0,
                concord_ver,
                last_error: String::new(),
                last_check: None,
                backoff: Duration::from_secs(1),
                core_logs: VecDeque::with_capacity(MAX_CORE_LOGS),
            }),
            stop_notify: Notify::new(),
            http_client,
            tun_capable,
            tun_incapable_reason,
        })
    }

    pub fn internal_secret(&self) -> &str {
        &self.internal_secret
    }

    pub fn core_addr(&self) -> &str {
        &self.cfg.core_addr
    }

    pub fn concord_dir(&self) -> &Path {
        &self.cfg.concord_dir
    }

    pub fn ensure_geodata(&self) {
        if let Some(bundled) = geodata::resolve_bundled_geodata_dir(self.cfg.geodata_dir.as_deref()) {
            geodata::ensure_geodata_from(&bundled, &self.cfg.concord_dir);
        }
    }

    pub async fn check_yaml(&self, yaml_content: &[u8]) -> Result<CheckResult, String> {
        let tmp_name = format!("check-{}.yaml", crate::store::new_id());
        let tmp_path = self.cfg.state_dir.join(tmp_name);
        fs::write(&tmp_path, yaml_content)
            .map_err(|e| format!("create temp config: {e}"))?;

        let concord_bin = self.cfg.concord_bin.clone();
        let tmp_path_arg = tmp_path.clone();

        let run_future = Command::new(&concord_bin)
            .arg("-t")
            .arg("-c")
            .arg(&tmp_path_arg)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        let result = tokio::time::timeout(Duration::from_secs(15), run_future).await;
        let _ = fs::remove_file(&tmp_path);

        match result {
            Ok(Ok(output)) => {
                let raw_out = String::from_utf8_lossy(&output.stdout).trim().to_string();
                let raw_err = String::from_utf8_lossy(&output.stderr).trim().to_string();
                let raw = if raw_out.is_empty() { raw_err } else { raw_out };
                let run_err = if output.status.success() {
                    None
                } else {
                    Some(format!("exit status {}", output.status))
                };
                Ok(parse_check_output(&raw, run_err.as_deref()))
            }
            Ok(Err(e)) => Ok(parse_check_output("", Some(&e.to_string()))),
            Err(_) => Ok(parse_check_output("", Some("concord -t timed out after 15s"))),
        }
    }

    pub fn synthesize_current(&self) -> Result<Vec<u8>, String> {
        let base_yaml = match self.store.get_active_profile() {
            Ok(Some((_, content))) => content,
            Ok(None) => String::new(),
            Err(e) => return Err(e.to_string()),
        };
        let ov = self.store.get_overrides().map_err(|e| e.to_string())?;
        let mitm = self.store.get_mitm().map_err(|e| e.to_string())?;

        synthesize(&SynthesizeOptions {
            base_yaml: &base_yaml,
            overrides: &ov,
            mitm: &mitm,
            external_controller: &self.cfg.core_addr,
            internal_secret: &self.internal_secret,
        })
    }

    pub async fn apply_and_validate(&self) -> (Option<CheckResult>, Result<(), String>) {
        self.ensure_geodata();

        let merged = match self.synthesize_current() {
            Ok(m) => m,
            Err(e) => return (None, Err(e)),
        };

        let check_res = match self.check_yaml(&merged).await {
            Ok(r) => r,
            Err(e) => return (None, Err(e)),
        };

        {
            let mut rt = self.runtime.write().unwrap();
            rt.last_check = Some(check_res.clone());
        }

        if !check_res.valid {
            let err = format!("config validation failed: {}", check_res.error);
            return (Some(check_res), Err(err));
        }

        if let Err(e) = write_private_file(&self.active_cfg_path, &merged) {
            return (Some(check_res), Err(format!("write active config: {e}")));
        }
        let concord_cfg = self.cfg.concord_dir.join("config.yaml");
        if let Err(e) = write_private_file(&concord_cfg, &merged) {
            return (
                Some(check_res),
                Err(format!("write concord-dir config copy: {e}")),
            );
        }

        (Some(check_res), Ok(()))
    }

    pub async fn start(self: &Arc<Self>) -> (Option<CheckResult>, Result<(), String>) {
        let (check_res, res) = self.apply_and_validate().await;
        if let Err(e) = res {
            self.set_last_error(&e);
            return (check_res, Err(e));
        }

        {
            let mut rt = self.runtime.write().unwrap();
            if rt.running {
                return (check_res, Ok(()));
            }
            rt.want_running = true;
            rt.stopping = false;
        }

        if let Err(e) = self.spawn_locked() {
            self.set_last_error(&e);
            return (check_res, Err(e));
        }
        (check_res, Ok(()))
    }

    pub async fn stop(&self) -> Result<(), String> {
        let (running, pid, kill_tx) = {
            let mut rt = self.runtime.write().unwrap();
            rt.want_running = false;
            rt.stopping = true;
            (rt.running, rt.pid, rt.kill_tx.take())
        };

        if !running {
            return Ok(());
        }

        if let Some(p) = pid {
            let _ = signal::send_graceful_stop(p);
        }

        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if !self.runtime.read().unwrap().running {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        if let Some(tx) = kill_tx {
            let _ = tx.send(());
        }
        // Brief wait for child reaper to update running flag.
        for _ in 0..10 {
            if !self.runtime.read().unwrap().running {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Ok(())
    }

    pub async fn restart(self: &Arc<Self>) -> (Option<CheckResult>, Result<(), String>) {
        let (check_res, res) = self.apply_and_validate().await;
        if let Err(e) = res {
            self.set_last_error(&e);
            return (check_res, Err(e));
        }
        let _ = self.stop().await;
        {
            let mut rt = self.runtime.write().unwrap();
            rt.want_running = true;
            rt.stopping = false;
        }
        if let Err(e) = self.spawn_locked() {
            self.set_last_error(&e);
            return (check_res, Err(e));
        }
        (check_res, Ok(()))
    }

    pub async fn reload(self: &Arc<Self>) -> (Option<CheckResult>, Result<(), String>) {
        let (check_res, res) = self.apply_and_validate().await;
        if let Err(e) = res {
            self.set_last_error(&e);
            return (check_res, Err(e));
        }

        let (running, pid) = {
            let rt = self.runtime.read().unwrap();
            (rt.running, rt.pid)
        };

        if !running || pid.is_none() {
            return self.start().await;
        }

        match self.reload_via_rest().await {
            Ok(()) => {
                self.set_last_error("");
                (check_res, Ok(()))
            }
            Err(RestReloadError::Rejected(msg)) => {
                self.set_last_error(&msg);
                (check_res, Err(msg))
            }
            Err(RestReloadError::Unavailable(_)) => {
                if let Some(p) = pid {
                    if let Err(sig_err) = signal::send_reload_signal(p) {
                        warn!("[core] SIGHUP unavailable ({sig_err}), restarting concord instead");
                        return self.restart().await;
                    }
                    info!("[core] REST reload unavailable, fell back to SIGHUP");
                    self.set_last_error("");
                    (check_res, Ok(()))
                } else {
                    self.restart().await
                }
            }
        }
    }

    async fn reload_via_rest(&self) -> Result<(), RestReloadError> {
        let rest_path = self.cfg.concord_dir.join("config.yaml");
        let endpoint = format!("http://{}/configs?force=true", self.cfg.core_addr);
        let payload = serde_json::json!({
            "path": rest_path.to_string_lossy()
        });

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(0)
            .no_proxy()
            .build()
            .map_err(|e| RestReloadError::Unavailable(e.to_string()))?;

        let resp = client
            .put(&endpoint)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.internal_secret))
            .body(payload.to_string())
            .send()
            .await
            .map_err(|e| RestReloadError::Unavailable(e.to_string()))?;

        let status = resp.status();
        if status.is_success() {
            info!(
                "[core] REST reload accepted (status={}, path={})",
                status.as_u16(),
                rest_path.display()
            );
            return Ok(());
        }

        let body_bytes = resp.bytes().await.unwrap_or_default();
        let truncated = &body_bytes[..body_bytes.len().min(8 * 1024)];
        let msg = String::from_utf8_lossy(truncated).trim().to_string();
        let display_msg = if msg.is_empty() {
            format!("HTTP {}", status.as_u16())
        } else {
            msg
        };
        Err(RestReloadError::Rejected(format!(
            "core rejected reload (HTTP {}): {}",
            status.as_u16(),
            display_msg
        )))
    }

    fn spawn_locked(self: &Arc<Self>) -> Result<(), String> {
        let mut rt = self.runtime.write().unwrap();
        if rt.running {
            return Ok(());
        }

        let mut cmd = Command::new(&self.cfg.concord_bin);
        cmd.arg("run")
            .arg("-d")
            .arg(&self.cfg.concord_dir)
            .arg("-c")
            .arg(&self.active_cfg_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut child = cmd.spawn().map_err(|e| format!("start concord: {e}"))?;
        let pid = child.id();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let (kill_tx, kill_rx) = oneshot::channel::<()>();
        rt.generation += 1;
        let gen = rt.generation;
        rt.pid = pid;
        rt.kill_tx = Some(kill_tx);
        rt.running = true;
        rt.started_at = Some(Utc::now());
        rt.started_instant = Some(Instant::now());
        rt.last_error.clear();
        let need_ver = rt.concord_ver == "unknown" || rt.concord_ver.is_empty();
        drop(rt);

        if let Some(out) = stdout {
            let mgr = Arc::clone(self);
            tokio::spawn(async move {
                mgr.pipe_logs("stdout", out).await;
            });
        }
        if let Some(err) = stderr {
            let mgr = Arc::clone(self);
            tokio::spawn(async move {
                mgr.pipe_logs("stderr", err).await;
            });
        }

        {
            let mgr = Arc::clone(self);
            tokio::spawn(async move {
                mgr.wait_loop(gen, child, kill_rx).await;
            });
        }

        if need_ver {
            let mgr = Arc::clone(self);
            tokio::spawn(async move {
                mgr.refresh_version_from_api().await;
            });
        }

        Ok(())
    }

    async fn pipe_logs<R: tokio::io::AsyncRead + Unpin>(&self, stream: &str, reader: R) {
        let mut lines = BufReader::new(reader).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            info!("[concord:{stream}] {line}");
            let mut rt = self.runtime.write().unwrap();
            if rt.core_logs.len() >= MAX_CORE_LOGS {
                rt.core_logs.pop_front();
            }
            rt.core_logs.push_back(line);
        }
    }

    async fn wait_loop(
        self: Arc<Self>,
        gen: u64,
        mut child: tokio::process::Child,
        mut kill_rx: oneshot::Receiver<()>,
    ) {
        let exit_status = tokio::select! {
            res = child.wait() => res,
            _ = &mut kill_rx => {
                let _ = child.kill().await;
                child.wait().await
            }
        };

        let (want_restart, wait_dur, err_desc) = {
            let mut rt = self.runtime.write().unwrap();
            if rt.generation != gen {
                return;
            }
            let ran_duration = rt
                .started_instant
                .map(|t| t.elapsed())
                .unwrap_or_default();
            rt.running = false;
            rt.pid = None;
            rt.kill_tx = None;

            let want_restart = rt.want_running && !rt.stopping;
            let err_desc = match &exit_status {
                Ok(s) if s.success() => String::new(),
                Ok(s) => format!("exit status {s}"),
                Err(e) => e.to_string(),
            };
            if !err_desc.is_empty() && !rt.stopping {
                rt.last_error = format!("concord exited: {err_desc}");
            }
            if ran_duration > Duration::from_secs(30) {
                rt.backoff = Duration::from_secs(1);
            }
            let wait = rt.backoff;
            if rt.backoff < Duration::from_secs(30) {
                rt.backoff = (rt.backoff * 2).min(Duration::from_secs(30));
            }
            (want_restart, wait, err_desc)
        };

        if !want_restart {
            return;
        }

        warn!(
            "[core] concord exited unexpectedly ({err_desc}); restarting in {:?}",
            wait_dur
        );
        tokio::time::sleep(wait_dur).await;

        let still_want = {
            let rt = self.runtime.read().unwrap();
            rt.want_running && !rt.stopping
        };
        if !still_want {
            return;
        }

        {
            let mut rt = self.runtime.write().unwrap();
            rt.restart_count += 1;
        }

        if let Err(spawn_err) = self.spawn_locked() {
            self.set_last_error(&spawn_err);
            warn!("[core] restart failed: {spawn_err}");
        }
    }

    async fn refresh_version_from_api(&self) {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let url = format!("http://{}/version", self.cfg.core_addr);
        let Ok(resp) = self
            .http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.internal_secret))
            .send()
            .await
        else {
            return;
        };

        #[derive(Deserialize)]
        struct VerBody {
            version: String,
        }

        if let Ok(raw) = resp.bytes().await {
            if let Ok(body) = serde_json::from_slice::<VerBody>(&raw) {
                if !body.version.is_empty() {
                    let mut rt = self.runtime.write().unwrap();
                    rt.concord_ver = body.version;
                }
            }
        }
    }

    fn set_last_error(&self, msg: &str) {
        let mut rt = self.runtime.write().unwrap();
        rt.last_error = msg.to_string();
    }

    pub fn recent_core_logs(&self) -> Vec<String> {
        let rt = self.runtime.read().unwrap();
        rt.core_logs.iter().cloned().collect()
    }

    pub fn status(&self) -> CoreStatus {
        let (running, pid, started_at, uptime_seconds, restart_count, ver, last_err, last_check) = {
            let rt = self.runtime.read().unwrap();
            let pid = rt.pid.unwrap_or(0);
            let (started, uptime) = if rt.running {
                let u = rt
                    .started_at
                    .map(|t| (Utc::now() - t).num_seconds().max(0))
                    .unwrap_or(0);
                (rt.started_at, u)
            } else {
                (None, 0)
            };
            (
                rt.running,
                pid,
                started,
                uptime,
                rt.restart_count,
                rt.concord_ver.clone(),
                rt.last_error.clone(),
                rt.last_check.clone(),
            )
        };

        let (active_id, active_name) = match self.store.get_active_profile() {
            Ok(Some((meta, _))) => (meta.id, meta.name),
            _ => (String::new(), String::new()),
        };

        let rss = if running && pid > 0 {
            read_process_rss(pid)
        } else {
            0
        };

        CoreStatus {
            running,
            pid,
            started_at,
            uptime_seconds,
            restart_count,
            concord_version: ver,
            control_version: self.cfg.version.clone(),
            core_addr: self.cfg.core_addr.clone(),
            active_profile_id: active_id,
            active_profile_name: active_name,
            memory_rss_bytes: rss,
            last_error: last_err,
            last_check,
            platform: platform_string(),
            tun_capable: self.tun_capable,
            tun_incapable_reason: self.tun_incapable_reason.clone(),
        }
    }

    pub fn start_auto_updater(self: &Arc<Self>) {
        let mgr = Arc::clone(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(15 * 60));
            interval.tick().await; // skip immediate tick
            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        mgr.run_scheduled_updates().await;
                    }
                    _ = mgr.stop_notify.notified() => {
                        return;
                    }
                }
            }
        });
    }

    pub async fn close(&self) {
        self.stop_notify.notify_waiters();
        let _ = self.stop().await;
    }

    async fn run_scheduled_updates(self: &Arc<Self>) {
        let Ok(st) = self.store.list_profiles() else {
            return;
        };
        let now = Utc::now();
        for mut p in st.items {
            if p.profile_type != "url"
                || !p.auto_update
                || p.url.is_empty()
                || p.update_interval_hours <= 0
            {
                continue;
            }
            let elapsed_secs = (now - p.updated_at).num_seconds();
            if elapsed_secs < i64::from(p.update_interval_hours) * 3600 {
                continue;
            }

            let res = match fetch_subscription(&p.url, None).await {
                Ok(r) => r,
                Err(e) => {
                    p.last_error = e.clone();
                    let _ = self.store.update_profile_meta(p.clone());
                    warn!("[auto-update] failed for profile {} ({}): {e}", p.name, p.id);
                    continue;
                }
            };

            p.subscription = res.subscription;
            p.last_error.clear();
            let id = p.id.clone();
            let name = p.name.clone();
            if let Err(e) = self.store.save_profile(p, &res.content, false) {
                warn!("[auto-update] save failed for {id}: {e}");
                continue;
            }
            info!("[auto-update] refreshed profile {name} ({id})");
            if id == st.active_id {
                let (_, rerr) = self.reload().await;
                if let Err(e) = rerr {
                    warn!("[auto-update] reload failed after refreshing active profile: {e}");
                }
            }
        }
    }

    pub fn find_mitm_ca_cert(&self) -> Result<PathBuf, String> {
        let mitm_dir = self.cfg.concord_dir.join("mitm");
        let candidates = [
            "ca.crt",
            "ca.pem",
            "root-ca.crt",
            "concord-ca.crt",
            "authority.crt",
        ];
        for name in candidates {
            let p = mitm_dir.join(name);
            if p.is_file() {
                return Ok(p);
            }
        }
        let entries = fs::read_dir(&mitm_dir).map_err(|_| {
            "MITM CA certificate not generated yet (enable MITM and reload core first)".to_string()
        })?;
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let lower = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if (lower.ends_with(".crt") || lower.ends_with(".pem")) && !lower.contains("key") {
                return Ok(path);
            }
        }
        Err("MITM CA certificate not generated yet (enable MITM and reload core first)".to_string())
    }
}

pub fn parse_check_output(raw: &str, run_err: Option<&str>) -> CheckResult {
    let mut res = CheckResult {
        valid: run_err.is_none(),
        error: String::new(),
        warnings: Vec::new(),
        raw: raw.to_string(),
    };

    let trimmed = raw.trim();
    if !trimmed.is_empty() {
        if let Some(idx) = trimmed.find('{') {
            let candidate = &trimmed[idx..];
            #[derive(Deserialize)]
            struct ParsedCheck {
                #[serde(default)]
                error: String,
                #[serde(default)]
                warnings: Vec<CheckWarning>,
            }
            if let Ok(parsed) = serde_json::from_str::<ParsedCheck>(candidate) {
                res.warnings = parsed.warnings;
                if !parsed.error.is_empty() {
                    res.valid = false;
                    res.error = parsed.error;
                    return res;
                }
                if run_err.is_none() {
                    res.valid = true;
                    return res;
                }
            }
        }
    }

    if let Some(err) = run_err {
        res.valid = false;
        res.error = if !trimmed.is_empty() {
            trimmed.to_string()
        } else {
            err.to_string()
        };
    }
    res
}

fn load_or_create_core_secret(state_dir: &Path) -> Result<String, String> {
    let p = state_dir.join("core_secret");
    if let Ok(data) = fs::read_to_string(&p) {
        let s = data.trim().to_string();
        if !s.is_empty() {
            return Ok(s);
        }
    }
    let secret = generate_random_secret(24);
    write_private_file(&p, format!("{secret}\n").as_bytes())
        .map_err(|e| format!("write core_secret: {e}"))?;
    Ok(secret)
}

fn write_private_file(path: &Path, data: &[u8]) -> std::io::Result<()> {
    fs::write(path, data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn detect_concord_version() -> String {
    for path in [
        "/etc/concord-version",
        "/usr/local/share/concord-client/concord-version",
    ] {
        if let Ok(data) = fs::read_to_string(path) {
            let v = data.trim();
            if !v.is_empty() {
                return v.to_string();
            }
        }
    }
    "unknown".to_string()
}

fn read_process_rss(pid: u32) -> i64 {
    let Ok(data) = fs::read_to_string(format!("/proc/{pid}/status")) else {
        return 0;
    };
    for line in data.lines() {
        if line.starts_with("VmRSS:") {
            let mut fields = line.split_whitespace();
            let _ = fields.next();
            if let Some(kb_str) = fields.next() {
                if let Ok(kb) = kb_str.parse::<i64>() {
                    return kb * 1024;
                }
            }
        }
    }
    0
}

fn platform_string() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os}/{arch}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use axum::routing::put;
    use axum::Router;
    use tempfile::TempDir;
    use tokio::net::TcpListener;

    #[test]
    fn test_parse_check_output_warnings() {
        let raw = r#"{"warnings":[{"level":"warning","code":"unknown_key","key":"foo","message":"ignored key foo"}]}"#;
        let res = parse_check_output(raw, None);
        assert!(res.valid);
        assert_eq!(res.warnings.len(), 1);
        assert_eq!(res.warnings[0].code, "unknown_key");
    }

    #[test]
    fn test_parse_check_output_error() {
        let raw = r#"{"error":"invalid rule on line 12"}"#;
        let res = parse_check_output(raw, Some("exit status 1"));
        assert!(!res.valid);
        assert_eq!(res.error, "invalid rule on line 12");
    }

    async fn spawn_fake_core(reject_body: &'static str) -> String {
        let app = Router::new().route(
            "/configs",
            put(move || async move {
                if !reject_body.is_empty() {
                    (StatusCode::BAD_REQUEST, reject_body)
                } else {
                    (StatusCode::NO_CONTENT, "")
                }
            }),
        );
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        addr
    }

    fn test_manager(dir: &Path, core_addr: String) -> CoreManager {
        let cfg = AppConfig {
            data_dir: dir.to_path_buf(),
            concord_dir: dir.join("concord"),
            state_dir: dir.join("state"),
            listen_addr: ":8080".to_string(),
            web_secret: String::new(),
            web_secret_env: false,
            no_auth: false,
            concord_bin: "concord".to_string(),
            core_addr,
            geodata_dir: None,
            version: "test".to_string(),
        };
        let st = Arc::new(Store::new(cfg.state_dir.clone()).unwrap());
        CoreManager::new(cfg, st).unwrap()
    }

    #[tokio::test]
    async fn test_reload_via_rest_surfaces_core_error() {
        let dir = TempDir::new().unwrap();
        let addr = spawn_fake_core(
            r#"{"message":"can't download GeoSite.dat: context deadline exceeded"}"#,
        )
        .await;
        let mgr = test_manager(dir.path(), addr);
        let err = mgr.reload_via_rest().await.unwrap_err();
        match err {
            RestReloadError::Rejected(msg) => {
                assert!(msg.contains("can't download GeoSite.dat"), "got: {msg}");
            }
            RestReloadError::Unavailable(msg) => {
                panic!("core rejection must not be classified as unavailable: {msg}");
            }
        }
    }

    #[tokio::test]
    async fn test_reload_via_rest_accepts_success() {
        let dir = TempDir::new().unwrap();
        let addr = spawn_fake_core("").await;
        let mgr = test_manager(dir.path(), addr);
        mgr.reload_via_rest().await.unwrap();
    }

    #[tokio::test]
    async fn test_reload_via_rest_reports_unavailable() {
        let dir = TempDir::new().unwrap();
        let mgr = test_manager(dir.path(), "127.0.0.1:1".to_string());
        let err = mgr.reload_via_rest().await.unwrap_err();
        assert!(matches!(err, RestReloadError::Unavailable(_)));
    }
}
