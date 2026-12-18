use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::config::{synthesize, SynthesizeOptions, DEFAULT_PROFILE_YAML};
use crate::store::{fetch_subscription, CheckResult, ProfileMeta, StoreError};

use super::{error_response, AppState};

pub async fn handle_list_profiles(State(state): State<AppState>) -> Response {
    match state.store.list_profiles() {
        Ok(st) => Json(st).into_response(),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
pub struct CreateProfileRequest {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "type", default)]
    pub profile_type: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub content: String,
    #[serde(rename = "autoUpdate", default)]
    pub auto_update: bool,
    #[serde(rename = "updateIntervalHours", default)]
    pub update_interval_hours: i32,
    #[serde(default)]
    pub activate: bool,
}

pub async fn handle_create_profile(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    let Ok(mut req) = serde_json::from_slice::<CreateProfileRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid request body");
    };

    req.profile_type = req.profile_type.trim().to_string();
    if req.profile_type.is_empty() {
        req.profile_type = if !req.url.trim().is_empty() {
            "url".to_string()
        } else {
            "inline".to_string()
        };
    }

    let mut sub_info = None;
    let mut content = req.content;
    let mut name = req.name.trim().to_string();

    if req.profile_type == "url" {
        let res = match fetch_subscription(&req.url, None).await {
            Ok(r) => r,
            Err(e) => return error_response(StatusCode::BAD_REQUEST, e),
        };
        content = res.content;
        sub_info = res.subscription;
        if name.is_empty() {
            name = res.suggested_name;
        }
        if req.update_interval_hours <= 0 {
            req.update_interval_hours = 24;
        }
    } else if content.trim().is_empty() {
        content = DEFAULT_PROFILE_YAML.to_string();
    }

    let prev_state = state.store.list_profiles().unwrap_or_default();
    let was_empty = prev_state.active_id.is_empty();
    let should_activate = req.activate || was_empty;

    let meta = match state.store.save_profile(
        ProfileMeta {
            name,
            profile_type: req.profile_type,
            url: req.url.trim().to_string(),
            auto_update: req.auto_update,
            update_interval_hours: req.update_interval_hours,
            subscription: sub_info,
            ..Default::default()
        },
        &content,
        should_activate,
    ) {
        Ok(m) => m,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let mut check_res = None;
    if should_activate {
        let (cr, rerr) = state.core.reload().await;
        check_res = cr;
        if let Err(e) = rerr {
            if !prev_state.active_id.is_empty() {
                let _ = state.store.set_active_profile(&prev_state.active_id);
            }
            return (
                StatusCode::CREATED,
                Json(json!({
                    "profile": meta,
                    "activated": false,
                    "reloadError": e,
                    "check": check_res,
                })),
            )
                .into_response();
        }
    }

    (
        StatusCode::CREATED,
        Json(json!({
            "profile": meta,
            "activated": should_activate,
            "check": check_res,
        })),
    )
        .into_response()
}

pub async fn handle_get_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    match state.store.get_profile(&id) {
        Ok((meta, content)) => Json(json!({
            "meta": meta,
            "content": content,
        }))
        .into_response(),
        Err(StoreError::NotFound) => error_response(StatusCode::NOT_FOUND, "profile not found"),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub url: Option<String>,
    pub content: Option<String>,
    #[serde(rename = "autoUpdate")]
    pub auto_update: Option<bool>,
    #[serde(rename = "updateIntervalHours")]
    pub update_interval_hours: Option<i32>,
    #[serde(default)]
    pub apply: bool,
}

pub async fn handle_update_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> Response {
    let (existing, old_content) = match state.store.get_profile(&id) {
        Ok(v) => v,
        Err(StoreError::NotFound) => {
            return error_response(StatusCode::NOT_FOUND, "profile not found")
        }
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let Ok(req) = serde_json::from_slice::<UpdateProfileRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid request body");
    };

    let mut updated = existing.clone();
    if let Some(name) = req.name {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            updated.name = trimmed.to_string();
        }
    }
    if let Some(url) = req.url {
        updated.url = url.trim().to_string();
    }
    if let Some(auto_update) = req.auto_update {
        updated.auto_update = auto_update;
    }
    if let Some(interval) = req.update_interval_hours {
        updated.update_interval_hours = interval;
    }
    let has_content = req.content.is_some();
    let content = req.content.unwrap_or_else(|| old_content.clone());

    let saved = match state.store.save_profile(updated, &content, false) {
        Ok(s) => s,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let st = state.store.list_profiles().unwrap_or_default();
    let mut check_res = None;
    if st.active_id == id && (req.apply || has_content) {
        let (cr, rerr) = state.core.reload().await;
        check_res = cr;
        if let Err(e) = rerr {
            let _ = state.store.save_profile(existing, &old_content, false);
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": e,
                    "check": check_res,
                })),
            )
                .into_response();
        }
    }

    Json(json!({
        "profile": saved,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_delete_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    let before = state.store.list_profiles().unwrap_or_default();
    match state.store.delete_profile(&id) {
        Ok(()) => {}
        Err(StoreError::NotFound) => {
            return error_response(StatusCode::NOT_FOUND, "profile not found")
        }
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }

    let mut check_res = None;
    if before.active_id == id {
        let (cr, _) = state.core.reload().await;
        check_res = cr;
    }
    let st = state.store.list_profiles().unwrap_or_default();
    Json(json!({
        "ok": true,
        "profiles": st,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_activate_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    let before = state.store.list_profiles().unwrap_or_default();
    match state.store.set_active_profile(&id) {
        Ok(()) => {}
        Err(StoreError::NotFound) => {
            return error_response(StatusCode::NOT_FOUND, "profile not found")
        }
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }

    let (check_res, res) = state.core.reload().await;
    if let Err(e) = res {
        let _ = state.store.set_active_profile(&before.active_id);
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
        "activeId": id,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_refresh_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    let (mut meta, _) = match state.store.get_profile(&id) {
        Ok(v) => v,
        Err(StoreError::NotFound) => {
            return error_response(StatusCode::NOT_FOUND, "profile not found")
        }
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    if meta.url.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "profile has no subscription URL");
    }

    let res = match fetch_subscription(&meta.url, None).await {
        Ok(r) => r,
        Err(e) => {
            meta.last_error = e.clone();
            let _ = state.store.update_profile_meta(meta);
            return error_response(StatusCode::BAD_GATEWAY, e);
        }
    };

    meta.subscription = res.subscription;
    meta.last_error.clear();
    let saved = match state.store.save_profile(meta, &res.content, false) {
        Ok(s) => s,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let st = state.store.list_profiles().unwrap_or_default();
    let mut check_res = None;
    if st.active_id == id {
        let (cr, rerr) = state.core.reload().await;
        check_res = cr;
        if let Err(e) = rerr {
            return Json(json!({
                "profile": saved,
                "reloadError": e,
                "check": check_res,
            }))
            .into_response();
        }
    }

    Json(json!({
        "profile": saved,
        "check": check_res,
    }))
    .into_response()
}

pub async fn handle_check_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Response {
    let (_, content) = match state.store.get_profile(&id) {
        Ok(v) => v,
        Err(StoreError::NotFound) => {
            return error_response(StatusCode::NOT_FOUND, "profile not found")
        }
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };

    let ov = state.store.get_overrides().unwrap_or_default();
    let mitm = state.store.get_mitm().unwrap_or_default();
    let merged = match synthesize(&SynthesizeOptions {
        base_yaml: &content,
        overrides: &ov,
        mitm: &mitm,
        external_controller: state.core.core_addr(),
        internal_secret: state.core.internal_secret(),
    }) {
        Ok(m) => m,
        Err(e) => {
            return Json(CheckResult {
                valid: false,
                error: e,
                warnings: Vec::new(),
                raw: String::new(),
            })
            .into_response()
        }
    };

    match state.core.check_yaml(&merged).await {
        Ok(res) => Json(res).into_response(),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

#[derive(Deserialize)]
pub struct CheckYamlRequest {
    #[serde(default)]
    pub content: String,
    #[serde(rename = "withOverrides", default)]
    pub with_overrides: bool,
}

pub async fn handle_check_yaml(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<CheckYamlRequest>(&body) else {
        return error_response(StatusCode::BAD_REQUEST, "invalid request body");
    };

    let payload = if req.with_overrides {
        let ov = state.store.get_overrides().unwrap_or_default();
        let mitm = state.store.get_mitm().unwrap_or_default();
        match synthesize(&SynthesizeOptions {
            base_yaml: &req.content,
            overrides: &ov,
            mitm: &mitm,
            external_controller: state.core.core_addr(),
            internal_secret: state.core.internal_secret(),
        }) {
            Ok(m) => m,
            Err(e) => {
                return Json(CheckResult {
                    valid: false,
                    error: e,
                    warnings: Vec::new(),
                    raw: String::new(),
                })
                .into_response()
            }
        }
    } else {
        req.content.into_bytes()
    };

    match state.core.check_yaml(&payload).await {
        Ok(res) => Json(res).into_response(),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}
