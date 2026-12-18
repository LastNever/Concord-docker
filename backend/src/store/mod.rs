pub mod subscription;
pub mod types;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use chrono::Utc;
use rand::RngCore;
use serde::Serialize;

pub use subscription::{fetch_subscription, parse_subscription_userinfo, FetchResult};
pub use types::*;

#[derive(Debug, Clone)]
pub enum StoreError {
    NotFound,
    Invalid(String),
    Io(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::NotFound => write!(f, "not found"),
            StoreError::Invalid(m) => write!(f, "invalid input: {m}"),
            StoreError::Io(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for StoreError {}

pub struct Store {
    mu: RwLock<()>,
    state_dir: PathBuf,
    profiles_dir: PathBuf,
}

impl Store {
    pub fn new(state_dir: PathBuf) -> Result<Self, StoreError> {
        let profiles_dir = state_dir.join("profiles");
        fs::create_dir_all(&profiles_dir)
            .map_err(|e| StoreError::Io(format!("create state dirs: {e}")))?;
        Ok(Self {
            mu: RwLock::new(()),
            state_dir,
            profiles_dir,
        })
    }

    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    fn profiles_meta_path(&self) -> PathBuf {
        self.state_dir.join("profiles.json")
    }

    fn overrides_path(&self) -> PathBuf {
        self.state_dir.join("overrides.json")
    }

    fn mitm_path(&self) -> PathBuf {
        self.state_dir.join("mitm.json")
    }

    fn profile_yaml_path(&self, id: &str) -> Result<PathBuf, StoreError> {
        if !is_safe_id(id) {
            return Err(StoreError::Invalid("invalid profile id".to_string()));
        }
        Ok(self.profiles_dir.join(format!("{id}.yaml")))
    }

    fn load_profiles_state_locked(&self) -> Result<ProfilesState, StoreError> {
        let path = self.profiles_meta_path();
        match fs::read(&path) {
            Ok(data) => serde_json::from_slice::<ProfilesState>(&data)
                .map_err(|e| StoreError::Io(format!("parse profiles.json: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(ProfilesState::default()),
            Err(e) => Err(StoreError::Io(e.to_string())),
        }
    }

    pub fn list_profiles(&self) -> Result<ProfilesState, StoreError> {
        let _guard = self.mu.read().unwrap();
        self.load_profiles_state_locked()
    }

    pub fn get_profile(&self, id: &str) -> Result<(ProfileMeta, String), StoreError> {
        let _guard = self.mu.read().unwrap();
        let st = self.load_profiles_state_locked()?;
        for p in st.items {
            if p.id == id {
                let path = self.profile_yaml_path(id)?;
                let raw = fs::read_to_string(&path)
                    .map_err(|e| StoreError::Io(e.to_string()))?;
                return Ok((p, raw));
            }
        }
        Err(StoreError::NotFound)
    }

    pub fn get_active_profile(&self) -> Result<Option<(ProfileMeta, String)>, StoreError> {
        let _guard = self.mu.read().unwrap();
        let st = self.load_profiles_state_locked()?;
        if st.active_id.is_empty() {
            return Ok(None);
        }
        for p in st.items {
            if p.id == st.active_id {
                let path = self.profile_yaml_path(&p.id)?;
                let raw = fs::read_to_string(&path)
                    .map_err(|e| StoreError::Io(e.to_string()))?;
                return Ok(Some((p, raw)));
            }
        }
        Ok(None)
    }

    pub fn save_profile(
        &self,
        mut meta: ProfileMeta,
        content: &str,
        activate: bool,
    ) -> Result<ProfileMeta, StoreError> {
        let _guard = self.mu.write().unwrap();
        let mut st = self.load_profiles_state_locked()?;

        let now = Utc::now();
        let is_new = meta.id.is_empty();
        if is_new {
            meta.id = new_id();
            meta.created_at = now;
        }
        if meta.name.trim().is_empty() {
            let prefix: String = meta.id.chars().take(6).collect();
            meta.name = format!("Profile-{prefix}");
        }
        if meta.profile_type.is_empty() {
            meta.profile_type = "inline".to_string();
        }
        meta.updated_at = now;
        meta.size = content.len() as i64;

        let path = self.profile_yaml_path(&meta.id)?;
        write_file_atomic(&path, content.as_bytes())?;

        let mut found = false;
        for item in &mut st.items {
            if item.id == meta.id {
                meta.created_at = item.created_at;
                *item = meta.clone();
                found = true;
                break;
            }
        }
        if !found {
            if is_new {
                meta.created_at = now;
            }
            st.items.push(meta.clone());
        }

        if activate || st.active_id.is_empty() {
            st.active_id = meta.id.clone();
        }

        write_json_atomic(&self.profiles_meta_path(), &st)?;
        Ok(meta)
    }

    pub fn update_profile_meta(&self, meta: ProfileMeta) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();
        let mut st = self.load_profiles_state_locked()?;
        for item in &mut st.items {
            if item.id == meta.id {
                *item = meta;
                return write_json_atomic(&self.profiles_meta_path(), &st);
            }
        }
        Err(StoreError::NotFound)
    }

    pub fn set_active_profile(&self, id: &str) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();
        let mut st = self.load_profiles_state_locked()?;
        if !id.is_empty() && !st.items.iter().any(|p| p.id == id) {
            return Err(StoreError::NotFound);
        }
        st.active_id = id.to_string();
        write_json_atomic(&self.profiles_meta_path(), &st)
    }

    pub fn delete_profile(&self, id: &str) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();
        let mut st = self.load_profiles_state_locked()?;
        let Some(idx) = st.items.iter().position(|p| p.id == id) else {
            return Err(StoreError::NotFound);
        };
        st.items.remove(idx);
        if st.active_id == id {
            st.active_id = st
                .items
                .first()
                .map(|p| p.id.clone())
                .unwrap_or_default();
        }
        if let Ok(path) = self.profile_yaml_path(id) {
            let _ = fs::remove_file(path);
        }
        write_json_atomic(&self.profiles_meta_path(), &st)
    }

    pub fn get_overrides(&self) -> Result<Overrides, StoreError> {
        let _guard = self.mu.read().unwrap();
        self.load_overrides_locked()
    }

    fn load_overrides_locked(&self) -> Result<Overrides, StoreError> {
        match fs::read(self.overrides_path()) {
            Ok(data) => serde_json::from_slice::<Overrides>(&data)
                .map_err(|e| StoreError::Io(format!("parse overrides.json: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(default_overrides()),
            Err(e) => Err(StoreError::Io(e.to_string())),
        }
    }

    pub fn save_overrides(&self, ov: &Overrides) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();
        write_json_atomic(&self.overrides_path(), ov)
    }

    pub fn get_mitm(&self) -> Result<MitmConfig, StoreError> {
        let _guard = self.mu.read().unwrap();
        self.load_mitm_locked()
    }

    fn load_mitm_locked(&self) -> Result<MitmConfig, StoreError> {
        match fs::read(self.mitm_path()) {
            Ok(data) => serde_json::from_slice::<MitmConfig>(&data)
                .map_err(|e| StoreError::Io(format!("parse mitm.json: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(default_mitm_config()),
            Err(e) => Err(StoreError::Io(e.to_string())),
        }
    }

    pub fn save_mitm(&self, cfg: &MitmConfig) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();
        write_json_atomic(&self.mitm_path(), cfg)
    }

    pub fn export_backup(&self) -> Result<BackupBundle, StoreError> {
        let _guard = self.mu.read().unwrap();
        let st = self.load_profiles_state_locked()?;
        let mut profiles = Vec::with_capacity(st.items.len());
        for p in st.items {
            if let Ok(path) = self.profile_yaml_path(&p.id) {
                if let Ok(content) = fs::read_to_string(&path) {
                    profiles.push(BackupProfile { meta: p, content });
                }
            }
        }
        let overrides = self.load_overrides_locked()?;
        let mitm = self.load_mitm_locked()?;

        Ok(BackupBundle {
            version: 1,
            exported_at: Utc::now(),
            active_id: st.active_id,
            profiles,
            overrides,
            mitm,
        })
    }

    pub fn import_backup(&self, bundle: BackupBundle) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();

        if let Ok(entries) = fs::read_dir(&self.profiles_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name.to_string_lossy().ends_with(".yaml") {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }

        let mut st = ProfilesState {
            active_id: bundle.active_id,
            items: Vec::with_capacity(bundle.profiles.len()),
        };
        let mut valid_active = false;
        for bp in bundle.profiles {
            let mut meta = bp.meta;
            if !is_safe_id(&meta.id) {
                meta.id = new_id();
            }
            meta.size = bp.content.len() as i64;
            let path = self.profile_yaml_path(&meta.id)?;
            write_file_atomic(&path, bp.content.as_bytes())?;
            if meta.id == st.active_id {
                valid_active = true;
            }
            st.items.push(meta);
        }
        if !valid_active {
            st.active_id = st
                .items
                .first()
                .map(|p| p.id.clone())
                .unwrap_or_default();
        }

        write_json_atomic(&self.profiles_meta_path(), &st)?;
        write_json_atomic(&self.overrides_path(), &bundle.overrides)?;
        write_json_atomic(&self.mitm_path(), &bundle.mitm)?;
        Ok(())
    }
}

pub fn is_safe_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 64 {
        return false;
    }
    id.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn new_id() -> String {
    let mut b = [0u8; 8];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), StoreError> {
    let data = serde_json::to_vec_pretty(value)
        .map_err(|e| StoreError::Io(format!("encode json: {e}")))?;
    write_file_atomic(path, &data)
}

pub fn write_file_atomic(path: &Path, data: &[u8]) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| StoreError::Io(e.to_string()))?;
    }
    let tmp = path.with_file_name(format!(
        "{}.tmp.{}",
        path.file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default(),
        new_id()
    ));
    fs::write(&tmp, data).map_err(|e| StoreError::Io(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(StoreError::Io(e.to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;
    use axum::Router;
    use http::header;
    use tempfile::TempDir;
    use tokio::net::TcpListener;

    #[test]
    fn test_store_profiles_and_backup_roundtrip() {
        let dir = TempDir::new().unwrap();
        let st = Store::new(dir.path().to_path_buf()).unwrap();

        let p1 = st
            .save_profile(
                ProfileMeta {
                    name: "Main".to_string(),
                    profile_type: "inline".to_string(),
                    ..Default::default()
                },
                "mode: rule\n",
                true,
            )
            .unwrap();
        let p2 = st
            .save_profile(
                ProfileMeta {
                    name: "Backup".to_string(),
                    profile_type: "inline".to_string(),
                    ..Default::default()
                },
                "mode: direct\n",
                false,
            )
            .unwrap();

        let list = st.list_profiles().unwrap();
        assert_eq!(list.active_id, p1.id);
        assert_eq!(list.items.len(), 2);

        // Delete active -> falls back to p2
        st.delete_profile(&p1.id).unwrap();
        let list = st.list_profiles().unwrap();
        assert_eq!(list.active_id, p2.id);
        assert_eq!(list.items.len(), 1);

        // Backup export & import
        let mut ov = default_overrides();
        ov.network.enable = true;
        st.save_overrides(&ov).unwrap();
        let bundle = st.export_backup().unwrap();

        let dir2 = TempDir::new().unwrap();
        let st2 = Store::new(dir2.path().to_path_buf()).unwrap();
        st2.import_backup(bundle).unwrap();
        let list2 = st2.list_profiles().unwrap();
        assert_eq!(list2.active_id, p2.id);
        assert_eq!(list2.items.len(), 1);
        let ov2 = st2.get_overrides().unwrap();
        assert!(ov2.network.enable);
    }

    #[test]
    fn test_legacy_go_json_compatibility() {
        // Go sometimes writes null for nil slices/maps and omits newer optional fields.
        let dir = TempDir::new().unwrap();
        let st = Store::new(dir.path().to_path_buf()).unwrap();

        let legacy_overrides = r#"{
          "network": { "enable": true, "mixedPort": 7890, "allowLan": true, "lanAllowedIps": null },
          "dns": { "enable": true, "fakeIpFilter": null, "nameserver": ["https://doh.pub/dns-query"] },
          "tun": { "enable": false, "device": "concord0", "dnsHijack": null },
          "sniffer": { "enable": false },
          "rules": { "enable": false, "prependRules": null, "appendRules": null }
        }"#;
        fs::write(dir.path().join("overrides.json"), legacy_overrides).unwrap();
        let ov = st.get_overrides().unwrap();
        assert!(ov.network.enable);
        assert_eq!(ov.network.mixed_port, Some(7890));
        assert!(!ov.tun.force_disable);
        assert!(ov.dns.fake_ip_filter.is_empty());

        let legacy_mitm = r#"{
          "enable": false,
          "hostname": null,
          "hostnameDisabled": null,
          "skipServerCertVerify": false,
          "skipServerCertVerifyHostname": null,
          "clientSourceAddress": null,
          "h2": true,
          "modulePolicy": null,
          "limits": { "maxBodySize": 0 },
          "modules": null
        }"#;
        fs::write(dir.path().join("mitm.json"), legacy_mitm).unwrap();
        let mitm = st.get_mitm().unwrap();
        assert!(mitm.h2);
        assert!(mitm.modules.is_empty());
        assert!(mitm.hostname.is_empty());

        let legacy_profiles = r#"{
          "activeId": "abc123",
          "items": [
            {
              "id": "abc123",
              "name": "ExistingNAS",
              "type": "url",
              "url": "https://example.com/sub",
              "autoUpdate": true,
              "updateIntervalHours": 24,
              "updatedAt": "2026-01-01T00:00:00Z",
              "createdAt": "2026-01-01T00:00:00Z",
              "size": 42
            }
          ]
        }"#;
        fs::write(dir.path().join("profiles.json"), legacy_profiles).unwrap();
        fs::write(dir.path().join("profiles").join("abc123.yaml"), "mode: rule\n").unwrap();
        let active = st.get_active_profile().unwrap().unwrap();
        assert_eq!(active.0.name, "ExistingNAS");
        assert_eq!(active.1, "mode: rule\n");
    }

    #[test]
    fn test_parse_subscription_userinfo() {
        let info = parse_subscription_userinfo(
            "upload=1048576; download=2097152; total=10737418240; expire=1798761600",
        )
        .unwrap();
        assert_eq!(info.upload, 1048576);
        assert_eq!(info.download, 2097152);
        assert_eq!(info.total, 10737418240);
        assert_eq!(info.expire, 1798761600);
        assert!(parse_subscription_userinfo("").is_none());

        let sci = parse_subscription_userinfo("total=1.07e+10; upload=0").unwrap();
        assert_eq!(sci.total, 10700000000);
    }

    #[tokio::test]
    async fn test_fetch_subscription() {
        let app = Router::new().route(
            "/sub",
            get(|| async {
                (
                    [
                        (
                            header::HeaderName::from_static("subscription-userinfo"),
                            "upload=100; download=200; total=1000; expire=1800000000",
                        ),
                        (
                            header::CONTENT_DISPOSITION,
                            r#"attachment; filename="MyAirport.yaml""#,
                        ),
                    ],
                    "mode: rule\nrules:\n  - MATCH,DIRECT\n",
                )
            }),
        );
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let res = fetch_subscription(&format!("http://{addr}/sub"), None)
            .await
            .unwrap();
        assert_eq!(res.suggested_name, "MyAirport");
        assert_eq!(res.subscription.unwrap().total, 1000);
    }
}
