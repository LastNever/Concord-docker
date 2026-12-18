use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use super::{error_response, AppState};

pub async fn handle_core_status(State(state): State<AppState>) -> Response {
    Json(state.core.status()).into_response()
}

pub async fn handle_core_logs(State(state): State<AppState>) -> Response {
    Json(json!({
        "lines": state.core.recent_core_logs(),
    }))
    .into_response()
}

pub async fn handle_effective_config(State(state): State<AppState>) -> Response {
    match state.core.synthesize_current() {
        Ok(raw) => {
            let text = String::from_utf8_lossy(&raw);
            let redacted = text.replace(state.core.internal_secret(), "********");
            Json(json!({ "yaml": redacted })).into_response()
        }
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub async fn handle_core_start(State(state): State<AppState>) -> Response {
    let (check, res) = state.core.start().await;
    match res {
        Ok(()) => Json(json!({
            "ok": true,
            "check": check,
            "status": state.core.status(),
        }))
        .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check,
                "status": state.core.status(),
            })),
        )
            .into_response(),
    }
}

pub async fn handle_core_stop(State(state): State<AppState>) -> Response {
    if let Err(e) = state.core.stop().await {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    Json(json!({
        "ok": true,
        "status": state.core.status(),
    }))
    .into_response()
}

pub async fn handle_core_restart(State(state): State<AppState>) -> Response {
    let (check, res) = state.core.restart().await;
    match res {
        Ok(()) => Json(json!({
            "ok": true,
            "check": check,
            "status": state.core.status(),
        }))
        .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check,
                "status": state.core.status(),
            })),
        )
            .into_response(),
    }
}

pub async fn handle_core_reload(State(state): State<AppState>) -> Response {
    let (check, res) = state.core.reload().await;
    match res {
        Ok(()) => Json(json!({
            "ok": true,
            "check": check,
            "status": state.core.status(),
        }))
        .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check,
                "status": state.core.status(),
            })),
        )
            .into_response(),
    }
}
