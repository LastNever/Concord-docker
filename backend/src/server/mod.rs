mod handlers_auth;
mod handlers_backup;
mod handlers_core;
mod handlers_mitm;
mod handlers_overrides;
mod handlers_profiles;
mod proxy;
mod spa;

use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post, put};
use axum::{Json, Router};
use serde_json::json;

use crate::auth::AuthManager;
use crate::core::CoreManager;
use crate::store::Store;

const MAX_REQUEST_BODY_BYTES: usize = 20 * 1024 * 1024; // 20 MiB

#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthManager>,
    pub store: Arc<Store>,
    pub core: Arc<CoreManager>,
    pub proxy_client: reqwest::Client,
}

pub fn build_router(
    auth: Arc<AuthManager>,
    store: Arc<Store>,
    core: Arc<CoreManager>,
) -> Router {
    let proxy_client = reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("build proxy http client");

    let state = AppState {
        auth,
        store,
        core,
        proxy_client,
    };

    let protected = Router::new()
        // Protected auth
        .route("/api/v1/auth/change-secret", post(handlers_auth::handle_change_secret))
        // Core
        .route("/api/v1/core/status", get(handlers_core::handle_core_status))
        .route("/api/v1/core/logs", get(handlers_core::handle_core_logs))
        .route(
            "/api/v1/core/effective-config",
            get(handlers_core::handle_effective_config),
        )
        .route("/api/v1/core/start", post(handlers_core::handle_core_start))
        .route("/api/v1/core/stop", post(handlers_core::handle_core_stop))
        .route("/api/v1/core/restart", post(handlers_core::handle_core_restart))
        .route("/api/v1/core/reload", post(handlers_core::handle_core_reload))
        // Profiles
        .route(
            "/api/v1/profiles",
            get(handlers_profiles::handle_list_profiles)
                .post(handlers_profiles::handle_create_profile),
        )
        .route(
            "/api/v1/profiles/check-yaml",
            post(handlers_profiles::handle_check_yaml),
        )
        .route(
            "/api/v1/profiles/{id}",
            get(handlers_profiles::handle_get_profile)
                .put(handlers_profiles::handle_update_profile)
                .delete(handlers_profiles::handle_delete_profile),
        )
        .route(
            "/api/v1/profiles/{id}/activate",
            post(handlers_profiles::handle_activate_profile),
        )
        .route(
            "/api/v1/profiles/{id}/refresh",
            post(handlers_profiles::handle_refresh_profile),
        )
        .route(
            "/api/v1/profiles/{id}/check",
            post(handlers_profiles::handle_check_profile),
        )
        // Overrides
        .route(
            "/api/v1/overrides",
            get(handlers_overrides::handle_get_overrides)
                .put(handlers_overrides::handle_save_overrides),
        )
        .route(
            "/api/v1/overrides/preset/{name}",
            post(handlers_overrides::handle_apply_preset),
        )
        // MITM
        .route(
            "/api/v1/mitm",
            get(handlers_mitm::handle_get_mitm).put(handlers_mitm::handle_save_mitm),
        )
        .route(
            "/api/v1/mitm/modules",
            post(handlers_mitm::handle_add_mitm_module),
        )
        .route(
            "/api/v1/mitm/modules/{id}",
            put(handlers_mitm::handle_update_mitm_module)
                .delete(handlers_mitm::handle_delete_mitm_module),
        )
        .route(
            "/api/v1/mitm/modules/{id}/refresh",
            post(handlers_mitm::handle_refresh_mitm_module),
        )
        .route("/api/v1/mitm/ca", get(handlers_mitm::handle_download_mitm_ca))
        // Backup
        .route(
            "/api/v1/backup/export",
            get(handlers_backup::handle_export_backup),
        )
        .route(
            "/api/v1/backup/import",
            post(handlers_backup::handle_import_backup),
        )
        // Clash reverse proxy (HTTP + WebSocket)
        .route("/api/clash", any(proxy::proxy_clash))
        .route("/api/clash/", any(proxy::proxy_clash))
        .route("/api/clash/{*path}", any(proxy::proxy_clash))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .route("/healthz", get(handle_healthz))
        .route("/api/v1/auth/status", get(handlers_auth::handle_auth_status))
        .route("/api/v1/auth/login", post(handlers_auth::handle_auth_login))
        .route("/api/v1/auth/logout", post(handlers_auth::handle_auth_logout))
        .merge(protected)
        .fallback(spa::spa_fallback)
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES))
        .layer(middleware::from_fn(common_security_headers))
        .with_state(state)
}

async fn common_security_headers(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("SAMEORIGIN"));
    headers.insert("referrer-policy", HeaderValue::from_static("same-origin"));
    resp
}

async fn require_auth(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !state.auth.is_authenticated(req.headers(), req.uri()) {
        return error_response(StatusCode::UNAUTHORIZED, "unauthorized");
    }
    next.run(req).await
}

async fn handle_healthz(State(state): State<AppState>) -> Response {
    let st = state.core.status();
    Json(json!({
        "status": "ok",
        "coreRunning": st.running,
        "version": st.control_version,
    }))
    .into_response()
}

pub fn error_response(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::ws::{Message as WsMsg, WebSocketUpgrade};
    use axum::http::{header, Method, Request};
    use futures_util::{SinkExt, StreamExt};
    use http_body_util::BodyExt;
    use tempfile::TempDir;
    use tokio::net::TcpListener;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tower::ServiceExt;

    use crate::config::AppConfig;

    fn make_test_app(clash_addr: &str) -> (TempDir, Router, Arc<CoreManager>) {
        let dir = TempDir::new().unwrap();
        let cfg = AppConfig {
            data_dir: dir.path().to_path_buf(),
            concord_dir: dir.path().join("concord"),
            state_dir: dir.path().join("state"),
            listen_addr: ":8080".to_string(),
            web_secret: "test-secret-123".to_string(),
            web_secret_env: true,
            no_auth: false,
            concord_bin: "nonexistent-concord-bin".to_string(),
            core_addr: clash_addr.to_string(),
            geodata_dir: None,
            version: "test".to_string(),
        };
        let st = Arc::new(Store::new(cfg.state_dir.clone()).unwrap());
        let auth = Arc::new(
            AuthManager::new(cfg.state_dir.clone(), cfg.web_secret.clone(), false).unwrap(),
        );
        let core = Arc::new(CoreManager::new(cfg, st.clone()).unwrap());
        let router = build_router(auth, st, core.clone());
        (dir, router, core)
    }

    #[tokio::test]
    async fn test_healthz_and_auth_flow() {
        let (_dir, app, _core) = make_test_app("127.0.0.1:19090");

        // 1. /healthz is public
        let resp = app
            .clone()
            .oneshot(Request::builder().uri("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get("x-content-type-options").unwrap(),
            "nosniff"
        );

        // 2. Protected API returns 401 without auth
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/core/status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 3. Login sets HttpOnly cookie
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/auth/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"secret":"test-secret-123"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let set_cookie = resp
            .headers()
            .get(header::SET_COOKIE)
            .expect("missing set-cookie")
            .to_str()
            .unwrap()
            .to_string();
        assert!(set_cookie.contains("HttpOnly"));
        let cookie_pair = set_cookie.split(';').next().unwrap().to_string();

        // 4. Protected API succeeds with session cookie
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/core/status")
                    .header(header::COOKIE, cookie_pair)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["controlVersion"], "test");

        // 5. Unknown /api/ route returns 404 JSON, non-API returns SPA HTML
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/does-not-exist")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);

        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/proxies")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert!(resp
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("text/html"));
    }

    #[tokio::test]
    async fn test_clash_reverse_proxy_injects_internal_secret() {
        let seen_auth = Arc::new(std::sync::Mutex::new(String::new()));
        let seen_path = Arc::new(std::sync::Mutex::new(String::new()));

        let sa = seen_auth.clone();
        let sp = seen_path.clone();
        let fake_core = Router::new().fallback(move |req: Request<Body>| {
            let sa = sa.clone();
            let sp = sp.clone();
            async move {
                *sa.lock().unwrap() = req
                    .headers()
                    .get(header::AUTHORIZATION)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .to_string();
                *sp.lock().unwrap() = req.uri().path().to_string();
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    r#"{"version":"0.1.0+3","meta":true}"#,
                )
            }
        });

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let core_addr = listener.local_addr().unwrap().to_string();
        tokio::spawn(async move {
            let _ = axum::serve(listener, fake_core).await;
        });

        let (_dir, app, core) = make_test_app(&core_addr);

        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/clash/version")
                    .header(header::AUTHORIZATION, "Bearer test-secret-123")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(*seen_path.lock().unwrap(), "/version");
        assert_eq!(
            *seen_auth.lock().unwrap(),
            format!("Bearer {}", core.internal_secret())
        );
    }

    #[tokio::test]
    async fn test_clash_websocket_proxy_bidirectional() {
        let seen_auth = Arc::new(std::sync::Mutex::new(String::new()));
        let sa = seen_auth.clone();

        let fake_core = Router::new().route(
            "/traffic",
            get(move |headers: http::HeaderMap, ws: WebSocketUpgrade| {
                let sa = sa.clone();
                async move {
                    *sa.lock().unwrap() = headers
                        .get(header::AUTHORIZATION)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    ws.on_upgrade(|mut sock| async move {
                        let _ = sock.send(WsMsg::Text(r#"{"up":12,"down":34}"#.into())).await;
                        if let Some(Ok(WsMsg::Text(msg))) = sock.next().await {
                            let _ = sock.send(WsMsg::Text(format!("echo:{msg}").into())).await;
                        }
                    })
                }
            }),
        );

        let core_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let core_addr = core_listener.local_addr().unwrap().to_string();
        tokio::spawn(async move {
            let _ = axum::serve(core_listener, fake_core).await;
        });

        let (_dir, app, core) = make_test_app(&core_addr);
        let srv_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let srv_addr = srv_listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(srv_listener, app).await;
        });

        let ws_url = format!("ws://{srv_addr}/api/clash/traffic?token=test-secret-123");
        let (mut ws_stream, _) = tokio_tungstenite::connect_async(ws_url.into_client_request().unwrap())
            .await
            .unwrap();

        let first = ws_stream.next().await.unwrap().unwrap();
        assert_eq!(first.into_text().unwrap(), r#"{"up":12,"down":34}"#);

        ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Text("ping-msg".into()))
            .await
            .unwrap();
        let second = ws_stream.next().await.unwrap().unwrap();
        assert_eq!(second.into_text().unwrap(), "echo:ping-msg");
        assert_eq!(
            *seen_auth.lock().unwrap(),
            format!("Bearer {}", core.internal_secret())
        );
    }
}
