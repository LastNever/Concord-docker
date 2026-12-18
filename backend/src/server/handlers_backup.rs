use axum::body::Body;
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde_json::json;

use crate::store::BackupBundle;

use super::{error_response, AppState};

pub async fn handle_export_backup(State(state): State<AppState>) -> Response {
    let bundle = match state.store.export_backup() {
        Ok(b) => b,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let body = match serde_json::to_vec_pretty(&bundle) {
        Ok(b) => b,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let filename = format!(
        "concord-backup-{}.json",
        Utc::now().format("%Y%m%d-%H%M%S")
    );
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!(r#"attachment; filename="{filename}""#),
        )
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub async fn handle_import_backup(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    let bundle = match serde_json::from_slice::<BackupBundle>(&body) {
        Ok(b) => b,
        Err(e) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                format!("invalid backup JSON: {e}"),
            )
        }
    };
    if bundle.version <= 0 {
        return error_response(
            StatusCode::BAD_REQUEST,
            "unsupported or missing backup version",
        );
    }
    if let Err(e) = state.store.import_backup(bundle) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        return Json(json!({
            "ok": true,
            "reloadError": e,
            "check": check_res,
        }))
        .into_response();
    }
    Json(json!({
        "ok": true,
        "check": check_res,
    }))
    .into_response()
}
