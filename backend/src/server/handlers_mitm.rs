use std::collections::HashMap;
use std::fs;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;

use crate::store::{fetch_subscription, new_id, MitmConfig, MitmModule};

use super::{error_response, AppState};

pub async fn handle_get_mitm(State(state): State<AppState>) -> Response {
    let cfg = match state.store.get_mitm() {
        Ok(c) => c,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let (ca_available, ca_filename) = match state.core.find_mitm_ca_cert() {
        Ok(p) => (
            true,
            p.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| ".".to_string()),
        ),
        Err(_) => (false, ".".to_string()),
    };
    Json(json!({
        "config": cfg,
        "caAvailable": ca_available,
        "caFilename": ca_filename,
        "mitmDir": state.core.concord_dir().join("mitm").to_string_lossy(),
    }))
    .into_response()
}

pub async fn handle_save_mitm(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    let Ok(cfg) = serde_json::from_slice::<MitmConfig>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid MITM configuration");
    };
    let prev = state.store.get_mitm().unwrap_or_default();
    if let Err(e) = state.store.save_mitm(&cfg) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        let _ = state.store.save_mitm(&prev);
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
        "config": cfg,
        "check": check_res,
    }))
    .into_response()
}

#[derive(Deserialize)]
pub struct AddMitmModuleRequest {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub arguments: Option<HashMap<String, String>>,
}

pub async fn handle_add_mitm_module(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<AddMitmModuleRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid module payload");
    };

    let mut content = req.content;
    let mut name = req.name.trim().to_string();
    if !req.url.trim().is_empty() && content.trim().is_empty() {
        let res = match fetch_subscription(&req.url, None).await {
            Ok(r) => r,
            Err(e) => {
                return error_response(
                    StatusCode::BAD_GATEWAY,
                    format!("fetch module failed: {e}"),
                )
            }
        };
        content = res.content;
        if name.is_empty() {
            name = res.suggested_name;
        }
    }
    if content.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "module content cannot be empty");
    }
    if name.is_empty() {
        let suffix: String = new_id().chars().take(6).collect();
        name = format!("module-{suffix}");
    }
    let format = {
        let f = req.format.trim();
        if f.is_empty() {
            detect_module_format(&req.url, &content).to_string()
        } else {
            f.to_string()
        }
    };

    let mut cfg = match state.store.get_mitm() {
        Ok(c) => c,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let prev = cfg.clone();

    let module = MitmModule {
        id: new_id(),
        name,
        format,
        enabled: req.enabled,
        url: req.url.trim().to_string(),
        content,
        arguments: req.arguments,
        updated_at: Utc::now(),
    };
    cfg.modules.push(module.clone());

    if let Err(e) = state.store.save_mitm(&cfg) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        let _ = state.store.save_mitm(&prev);
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check_res,
            })),
        )
            .into_response();
    }

    (
        StatusCode::CREATED,
        Json(json!({
            "module": module,
            "config": cfg,
            "check": check_res,
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct UpdateMitmModuleRequest {
    pub name: Option<String>,
    pub format: Option<String>,
    pub enabled: Option<bool>,
    pub url: Option<String>,
    pub content: Option<String>,
    pub arguments: Option<HashMap<String, String>>,
}

pub async fn handle_update_mitm_module(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<UpdateMitmModuleRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid module payload");
    };

    let mut cfg = match state.store.get_mitm() {
        Ok(c) => c,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let prev = cfg.clone();

    let Some(idx) = cfg.modules.iter().position(|m| m.id == id) else {
        return error_response(StatusCode::NOT_FOUND, "module not found");
    };

    if let Some(name) = req.name {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            cfg.modules[idx].name = trimmed.to_string();
        }
    }
    if let Some(format) = req.format {
        let trimmed = format.trim();
        if !trimmed.is_empty() {
            cfg.modules[idx].format = trimmed.to_string();
        }
    }
    if let Some(enabled) = req.enabled {
        cfg.modules[idx].enabled = enabled;
    }
    if let Some(url) = req.url {
        cfg.modules[idx].url = url.trim().to_string();
    }
    if let Some(content) = req.content {
        cfg.modules[idx].content = content;
    }
    if let Some(args) = req.arguments {
        cfg.modules[idx].arguments = Some(args);
    }
    cfg.modules[idx].updated_at = Utc::now();

    if let Err(e) = state.store.save_mitm(&cfg) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        let _ = state.store.save_mitm(&prev);
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": e,
                "check": check_res,
            })),
        )
            .into_response();
    }

    let updated_mod = cfg.modules[idx].clone();
    Json(json!({
        "module": updated_mod,
        "config": cfg,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_delete_mitm_module(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    let mut cfg = match state.store.get_mitm() {
        Ok(c) => c,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let Some(idx) = cfg.modules.iter().position(|m| m.id == id) else {
        return error_response(StatusCode::NOT_FOUND, "module not found");
    };
    cfg.modules.remove(idx);
    if let Err(e) = state.store.save_mitm(&cfg) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, _) = state.core.reload().await;
    Json(json!({
        "ok": true,
        "config": cfg,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_refresh_mitm_module(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    let mut cfg = match state.store.get_mitm() {
        Ok(c) => c,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let Some(idx) = cfg.modules.iter().position(|m| m.id == id) else {
        return error_response(StatusCode::NOT_FOUND, "module not found");
    };
    if cfg.modules[idx].url.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "module has no remote URL");
    }
    let res = match fetch_subscription(&cfg.modules[idx].url, None).await {
        Ok(r) => r,
        Err(e) => return error_response(StatusCode::BAD_GATEWAY, e),
    };
    cfg.modules[idx].content = res.content;
    cfg.modules[idx].updated_at = Utc::now();
    if let Err(e) = state.store.save_mitm(&cfg) {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let (check_res, _) = state.core.reload().await;
    let updated_mod = cfg.modules[idx].clone();
    Json(json!({
        "module": updated_mod,
        "config": cfg,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_download_mitm_ca(State(state): State<AppState>) -> Response {
    let ca_path = match state.core.find_mitm_ca_cert() {
        Ok(p) => p,
        Err(e) => return error_response(StatusCode::NOT_FOUND, e),
    };
    let data = match fs::read(&ca_path) {
        Ok(d) => d,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/x-x509-ca-cert")
        .header(
            header::CONTENT_DISPOSITION,
            r#"attachment; filename="concord-mitm-ca.crt""#,
        )
        .body(Body::from(data))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn detect_module_format(raw_url: &str, content: &str) -> &'static str {
    let lower_url = raw_url.to_ascii_lowercase();
    if lower_url.ends_with(".sgmodule") {
        return "surge";
    }
    if lower_url.ends_with(".plugin") || lower_url.ends_with(".lpx") {
        return "loon";
    }
    if lower_url.ends_with(".stoverride") {
        return "stash";
    }
    if lower_url.ends_with(".conf") || lower_url.ends_with(".qx") {
        return "qx";
    }

    let lower = content.to_ascii_lowercase();
    if lower.contains("[rewrite_local]") || lower.contains("[filter_local]") {
        return "qx";
    }
    if lower.contains("#!name=") && lower.contains("[rewrite]") {
        return "loon";
    }
    if lower.contains("#!name=") {
        return "surge";
    }
    if lower.contains("http:") && lower.contains("mitm:") {
        return "stash";
    }
    "auto"
}
