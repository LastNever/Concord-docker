use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use super::{error_response, AppState};

pub async fn handle_auth_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    Json(json!({
        "authEnabled": state.auth.auth_enabled(),
        "authenticated": state.auth.is_authenticated(&headers, &uri),
        "fromEnv": state.auth.from_env(),
    }))
    .into_response()
}

#[derive(Deserialize)]
pub struct LoginRequest {
    #[serde(default)]
    pub secret: String,
}

pub async fn handle_auth_login(
    State(state): State<AppState>,
    req_headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if !state.auth.auth_enabled() {
        return Json(json!({"ok": true, "authEnabled": false})).into_response();
    }
    let Ok(req) = serde_json::from_slice::<LoginRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid request body");
    };
    if !state.auth.verify_secret(&req.secret) {
        return error_response(StatusCode::UNAUTHORIZED, "invalid secret");
    }
    let mut resp = Json(json!({"ok": true})).into_response();
    state
        .auth
        .set_session_cookie_header(&req_headers, resp.headers_mut());
    resp
}

pub async fn handle_auth_logout(
    State(state): State<AppState>,
    req_headers: HeaderMap,
) -> Response {
    let mut resp = Json(json!({"ok": true})).into_response();
    state
        .auth
        .clear_session_cookie_header(&req_headers, resp.headers_mut());
    resp
}

#[derive(Deserialize)]
pub struct ChangeSecretRequest {
    #[serde(rename = "currentSecret", default)]
    pub current_secret: String,
    #[serde(rename = "newSecret", default)]
    pub new_secret: String,
}

pub async fn handle_change_secret(
    State(state): State<AppState>,
    req_headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<ChangeSecretRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid request body");
    };
    if let Err(e) = state
        .auth
        .change_secret(&req.current_secret, &req.new_secret)
    {
        return error_response(StatusCode::BAD_REQUEST, e);
    }
    let mut resp = Json(json!({
        "ok": true,
        "fromEnv": state.auth.from_env(),
    }))
    .into_response();
    state
        .auth
        .set_session_cookie_header(&req_headers, resp.headers_mut());
    resp
}
