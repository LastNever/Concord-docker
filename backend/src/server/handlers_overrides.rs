use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::config::preset_overrides;
use crate::store::Overrides;

use super::{error_response, AppState};

pub async fn handle_get_overrides(State(state): State<AppState>) -> Response {
    match state.store.get_overrides() {
        Ok(ov) => Json(ov).into_response(),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub async fn handle_save_overrides(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    let Ok(ov) = serde_json::from_slice::<Overrides>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid overrides payload");
    };
    let prev = state.store.get_overrides().unwrap_or_default();
    if let Err(e) = state.store.save_overrides(&ov) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        let _ = state.store.save_overrides(&prev);
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check_res,
            })),
        )
            .into_response();
    }
    Json(json!({
        "ok": true,
        "overrides": ov,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_apply_preset(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Response {
    let prev = match state.store.get_overrides() {
        Ok(v) => v,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let Some(next) = preset_overrides(&name, prev.clone()) else {
        return error_response(StatusCode::BAD_REQUEST, format!("unknown preset: {name}"));
    };
    if let Err(e) = state.store.save_overrides(&next) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        let _ = state.store.save_overrides(&prev);
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check_res,
            })),
        )
            .into_response();
    }
    Json(json!({
        "ok": true,
        "preset": name,
        "overrides": next,
        "check": check_res,
    }))
    .into_response()
}
