use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub data_dir: PathBuf,
    pub concord_dir: PathBuf,
    pub state_dir: PathBuf,
    pub listen_addr: String,
    pub web_secret: String,
    pub web_secret_env: bool,
    pub no_auth: bool,
    pub concord_bin: String,
    pub core_addr: String,
    pub geodata_dir: Option<PathBuf>,
    pub version: String,
}

impl AppConfig {
    pub fn load_from_env(version: &str) -> Self {
        let data_dir = env_trimmed("CONCORD_DATA_DIR").unwrap_or_else(|| "/data".to_string());
        let data_dir_path = PathBuf::from(&data_dir);

        let web_port = env_trimmed("CONCORD_WEB_PORT").unwrap_or_else(|| "8080".to_string());
        let listen_addr = env_trimmed("CONCORD_WEB_ADDR").unwrap_or_else(|| {
            if web_port.starts_with(':') || web_port.contains(':') {
                web_port
            } else {
                format!(":{web_port}")
            }
        });

        let concord_bin = env_trimmed("CONCORD_BIN").unwrap_or_else(|| "concord".to_string());
        let core_addr =
            env_trimmed("CONCORD_CORE_ADDR").unwrap_or_else(|| "127.0.0.1:9090".to_string());

        let (web_secret, web_secret_env) = match env::var("CONCORD_WEB_SECRET") {
            Ok(val) => {
                let t = val.trim().to_string();
                let is_set = !t.is_empty();
                (t, is_set)
            }
            Err(_) => (String::new(), false),
        };

        let no_auth = env_trimmed("CONCORD_NO_AUTH")
            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
            .unwrap_or(false);

        let geodata_dir = env_trimmed("CONCORD_GEODATA_DIR").map(PathBuf::from);

        let ver = if version.trim().is_empty() {
            "dev".to_string()
        } else {
            version.to_string()
        };

        Self {
            concord_dir: data_dir_path.join("concord"),
            state_dir: data_dir_path.join("state"),
            data_dir: data_dir_path,
            listen_addr,
            web_secret,
            web_secret_env,
            no_auth,
            concord_bin,
            core_addr,
            geodata_dir,
            version: ver,
        }
    }

    /// Converts Go-style `:8080` listen addresses into Rust `SocketAddr`-compatible `0.0.0.0:8080`.
    pub fn bind_addr(&self) -> String {
        if let Some(port) = self.listen_addr.strip_prefix(':') {
            format!("0.0.0.0:{port}")
        } else {
            self.listen_addr.clone()
        }
    }
}

fn env_trimmed(key: &str) -> Option<String> {
    env::var(key).ok().and_then(|v| {
        let t = v.trim().to_string();
        if t.is_empty() { None } else { Some(t) }
    })
}
