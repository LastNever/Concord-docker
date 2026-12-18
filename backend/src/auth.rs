use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::Utc;
use hmac::{Hmac, Mac};
use http::header::{AUTHORIZATION, COOKIE, SET_COOKIE};
use http::{HeaderMap, HeaderValue, Uri};
use rand::RngCore;
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE_NAME: &str = "concord_session";
const SESSION_TTL_SECS: i64 = 7 * 24 * 60 * 60;

struct AuthState {
    secret: String,
    from_env: bool,
    no_auth: bool,
    generated_new: bool,
}

/// Manages Web UI authentication via HttpOnly HMAC-signed session cookie,
/// Bearer token, or optional `?token=` query parameter (for WebSockets).
pub struct AuthManager {
    secret_file: PathBuf,
    state: RwLock<AuthState>,
}

impl AuthManager {
    /// Initializes authentication state.
    /// Priority: CONCORD_NO_AUTH -> CONCORD_WEB_SECRET env -> `<state_dir>/web_secret` -> newly generated secret.
    pub fn new(state_dir: PathBuf, env_secret: String, no_auth: bool) -> Result<Self, String> {
        fs::create_dir_all(&state_dir)
            .map_err(|e| format!("create state dir: {e}"))?;

        let secret_file = state_dir.join("web_secret");

        if no_auth {
            return Ok(Self {
                secret_file,
                state: RwLock::new(AuthState {
                    secret: String::new(),
                    from_env: false,
                    no_auth: true,
                    generated_new: false,
                }),
            });
        }

        let trimmed_env = env_secret.trim().to_string();
        if !trimmed_env.is_empty() {
            return Ok(Self {
                secret_file,
                state: RwLock::new(AuthState {
                    secret: trimmed_env,
                    from_env: true,
                    no_auth: false,
                    generated_new: false,
                }),
            });
        }

        if let Ok(data) = fs::read_to_string(&secret_file) {
            let trimmed = data.trim().to_string();
            if !trimmed.is_empty() {
                return Ok(Self {
                    secret_file,
                    state: RwLock::new(AuthState {
                        secret: trimmed,
                        from_env: false,
                        no_auth: false,
                        generated_new: false,
                    }),
                });
            }
        }

        let generated = generate_random_secret(18);
        write_secret_file(&secret_file, &generated)
            .map_err(|e| format!("write web_secret: {e}"))?;

        Ok(Self {
            secret_file,
            state: RwLock::new(AuthState {
                secret: generated,
                from_env: false,
                no_auth: false,
                generated_new: true,
            }),
        })
    }

    pub fn auth_enabled(&self) -> bool {
        !self.state.read().unwrap().no_auth
    }

    pub fn generated_new(&self) -> bool {
        self.state.read().unwrap().generated_new
    }

    pub fn from_env(&self) -> bool {
        self.state.read().unwrap().from_env
    }

    pub fn current_secret(&self) -> String {
        self.state.read().unwrap().secret.clone()
    }

    pub fn verify_secret(&self, candidate: &str) -> bool {
        let st = self.state.read().unwrap();
        if st.no_auth {
            return true;
        }
        if candidate.is_empty() || st.secret.is_empty() {
            return false;
        }
        constant_time_eq(candidate.as_bytes(), st.secret.as_bytes())
    }

    pub fn change_secret(&self, current_secret: &str, new_secret: &str) -> Result<(), String> {
        let new_secret = new_secret.trim();
        if new_secret.len() < 6 {
            return Err("new secret must be at least 6 characters".to_string());
        }

        let mut st = self.state.write().unwrap();
        if !st.no_auth && !constant_time_eq(current_secret.as_bytes(), st.secret.as_bytes()) {
            return Err("current secret is incorrect".to_string());
        }
        write_secret_file(&self.secret_file, new_secret)
            .map_err(|e| format!("persist web_secret: {e}"))?;
        st.secret = new_secret.to_string();
        st.generated_new = false;
        Ok(())
    }

    pub fn build_session_cookie(&self, req_headers: &HeaderMap) -> HeaderValue {
        let secret = self.state.read().unwrap().secret.clone();
        let exp = Utc::now().timestamp() + SESSION_TTL_SECS;
        let token = sign_token(&secret, exp);
        let secure = is_https_request(req_headers);
        let mut cookie = format!(
            "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_TTL_SECS}"
        );
        if secure {
            cookie.push_str("; Secure");
        }
        HeaderValue::from_str(&cookie).expect("valid set-cookie header")
    }

    pub fn build_clear_cookie(&self, req_headers: &HeaderMap) -> HeaderValue {
        let secure = is_https_request(req_headers);
        let mut cookie = format!(
            "{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0"
        );
        if secure {
            cookie.push_str("; Secure");
        }
        HeaderValue::from_str(&cookie).expect("valid clear-cookie header")
    }

    pub fn is_authenticated(&self, headers: &HeaderMap, uri: &Uri) -> bool {
        let (no_auth, secret) = {
            let st = self.state.read().unwrap();
            (st.no_auth, st.secret.clone())
        };

        if no_auth {
            return true;
        }

        // 1. Authorization: Bearer <secret>
        if let Some(auth_val) = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()) {
            let trimmed = auth_val.trim();
            if trimmed.len() > 7 && trimmed[..7].eq_ignore_ascii_case("Bearer ") {
                let token = trimmed[7..].trim();
                if constant_time_eq(token.as_bytes(), secret.as_bytes()) {
                    return true;
                }
            }
        }

        // 2. HttpOnly signed session cookie
        let now_ts = Utc::now().timestamp();
        for cookie_header in headers.get_all(COOKIE) {
            if let Ok(raw) = cookie_header.to_str() {
                for part in raw.split(';') {
                    let part = part.trim();
                    if let Some((name, val)) = part.split_once('=') {
                        if name.trim() == SESSION_COOKIE_NAME {
                            let val = val.trim();
                            if !val.is_empty() && verify_token(&secret, val, now_ts) {
                                return true;
                            }
                        }
                    }
                }
            }
        }

        // 3. Optional ?token=<secret> for WebSocket clients
        if let Some(query) = uri.query() {
            for (k, v) in url::form_urlencoded::parse(query.as_bytes()) {
                if k == "token" {
                    let trimmed = v.trim();
                    if !trimmed.is_empty()
                        && constant_time_eq(trimmed.as_bytes(), secret.as_bytes())
                    {
                        return true;
                    }
                }
            }
        }

        false
    }

    pub fn set_session_cookie_header(
        &self,
        req_headers: &HeaderMap,
        resp_headers: &mut HeaderMap,
    ) {
        resp_headers.append(SET_COOKIE, self.build_session_cookie(req_headers));
    }

    pub fn clear_session_cookie_header(
        &self,
        req_headers: &HeaderMap,
        resp_headers: &mut HeaderMap,
    ) {
        resp_headers.append(SET_COOKIE, self.build_clear_cookie(req_headers));
    }
}

pub fn generate_random_secret(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(&buf)
}

fn write_secret_file(path: &PathBuf, secret: &str) -> std::io::Result<()> {
    let content = format!("{secret}\n");
    fs::write(path, content.as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn is_https_request(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().eq_ignore_ascii_case("https"))
        .unwrap_or(false)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.ct_eq(b).into()
}

pub fn sign_token(secret: &str, exp: i64) -> String {
    let payload = exp.to_string();
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");
    mac.update(b"concord-webui-session:");
    mac.update(payload.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());
    format!("{payload}.{sig}")
}

pub fn verify_token(secret: &str, token: &str, now_unix: i64) -> bool {
    let mut parts = token.split('.');
    let (Some(exp_str), Some(_sig), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let Ok(exp) = exp_str.parse::<i64>() else {
        return false;
    };
    if exp <= now_unix {
        return false;
    }
    let expected = sign_token(secret, exp);
    constant_time_eq(token.as_bytes(), expected.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_auth_lifecycle() {
        let dir = TempDir::new().unwrap();
        let mgr = AuthManager::new(dir.path().to_path_buf(), String::new(), false).unwrap();
        assert!(mgr.auth_enabled());
        assert!(mgr.generated_new());
        let secret = mgr.current_secret();
        assert!(secret.len() >= 16);
        assert!(dir.path().join("web_secret").exists());

        let uri: Uri = "/api/v1/profiles".parse().unwrap();
        let empty_headers = HeaderMap::new();
        assert!(!mgr.is_authenticated(&empty_headers, &uri));

        // Bearer token accepted
        let mut bearer_headers = HeaderMap::new();
        bearer_headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {secret}")).unwrap(),
        );
        assert!(mgr.is_authenticated(&bearer_headers, &uri));

        // Session cookie issued and verified
        let set_cookie = mgr.build_session_cookie(&empty_headers);
        let set_cookie_str = set_cookie.to_str().unwrap();
        assert!(set_cookie_str.starts_with("concord_session="));
        assert!(set_cookie_str.contains("HttpOnly"));
        let cookie_pair = set_cookie_str.split(';').next().unwrap();

        let mut cookie_headers = HeaderMap::new();
        cookie_headers.insert(COOKIE, HeaderValue::from_str(cookie_pair).unwrap());
        assert!(mgr.is_authenticated(&cookie_headers, &uri));

        // Query token accepted
        let q_uri: Uri = format!("/api/clash/logs?token={secret}").parse().unwrap();
        assert!(mgr.is_authenticated(&empty_headers, &q_uri));

        // ChangeSecret invalidates old cookie
        mgr.change_secret(&secret, "new-super-secret-2026").unwrap();
        assert!(!mgr.is_authenticated(&cookie_headers, &uri));
        assert!(mgr.verify_secret("new-super-secret-2026"));
    }

    #[test]
    fn test_no_auth_mode() {
        let dir = TempDir::new().unwrap();
        let mgr = AuthManager::new(dir.path().to_path_buf(), String::new(), true).unwrap();
        assert!(!mgr.auth_enabled());
        let uri: Uri = "/api/v1/profiles".parse().unwrap();
        assert!(mgr.is_authenticated(&HeaderMap::new(), &uri));
    }

    #[test]
    fn test_token_compat_with_go_hmac() {
        // Verify HMAC signing format matches Go's signToken(secret, exp).
        let token = sign_token("my-secret", 1800000000);
        assert!(verify_token("my-secret", &token, 1700000000));
        assert!(!verify_token("my-secret", &token, 1800000000));
        assert!(!verify_token("wrong-secret", &token, 1700000000));
    }
}
