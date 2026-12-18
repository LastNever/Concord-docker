use std::sync::Arc;
use std::time::Duration;

use concord_webui::auth::AuthManager;
use concord_webui::config::AppConfig;
use concord_webui::core::CoreManager;
use concord_webui::server::build_router;
use concord_webui::store::Store;
use tokio::net::TcpListener;
use tracing::{error, info, warn};

const APP_VERSION: &str = match option_env!("APP_VERSION") {
    Some(v) if !v.is_empty() => v,
    _ => concat!("v", env!("CARGO_PKG_VERSION")),
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    let cfg = AppConfig::load_from_env(APP_VERSION);

    let st = match Store::new(cfg.state_dir.clone()) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            error!("failed to initialize state store: {e}");
            std::process::exit(1);
        }
    };

    let auth_mgr = match AuthManager::new(
        cfg.state_dir.clone(),
        cfg.web_secret.clone(),
        cfg.no_auth,
    ) {
        Ok(a) => Arc::new(a),
        Err(e) => {
            error!("failed to initialize auth manager: {e}");
            std::process::exit(1);
        }
    };

    if !auth_mgr.auth_enabled() {
        warn!("WARNING: CONCORD_NO_AUTH=true — Web UI authentication is DISABLED.");
    } else if auth_mgr.generated_new() {
        info!("=================================================================");
        info!("  Generated initial Web UI secret: {}", auth_mgr.current_secret());
        info!("  Saved to: {}/web_secret", cfg.state_dir.display());
        info!("  Set CONCORD_WEB_SECRET env var to customize.");
        info!("=================================================================");
    } else if auth_mgr.from_env() {
        info!("Web UI authentication enabled (using CONCORD_WEB_SECRET).");
    } else {
        info!(
            "Web UI authentication enabled (loaded from {}/web_secret).",
            cfg.state_dir.display()
        );
    }

    let core_mgr = match CoreManager::new(cfg.clone(), st.clone()) {
        Ok(c) => Arc::new(c),
        Err(e) => {
            error!("failed to initialize core manager: {e}");
            std::process::exit(1);
        }
    };

    match tokio::time::timeout(Duration::from_secs(20), core_mgr.start()).await {
        Ok((check_res, Err(start_err))) => {
            warn!(
                "WARNING: Concord core failed to start on boot: {start_err} (Web UI will still start so you can fix configuration)"
            );
            if let Some(cr) = check_res {
                if !cr.error.is_empty() {
                    warn!("concord -t output: {}", cr.error);
                }
            }
        }
        Ok((_, Ok(()))) => {
            let st_snap = core_mgr.status();
            info!(
                "Concord core started (version={}, controller={})",
                st_snap.concord_version, cfg.core_addr
            );
        }
        Err(_) => {
            warn!("WARNING: Concord core start timed out on boot (Web UI will still start)");
        }
    }

    core_mgr.start_auto_updater();

    let app = build_router(auth_mgr, st, core_mgr.clone());

    let bind_addr = cfg.bind_addr();
    let listener = match TcpListener::bind(&bind_addr).await {
        Ok(l) => l,
        Err(e) => {
            error!("failed to bind HTTP server on {bind_addr}: {e}");
            core_mgr.close().await;
            std::process::exit(1);
        }
    };

    info!(
        "Web UI & Control Plane listening on {} (version={})",
        cfg.listen_addr, cfg.version
    );

    let server_res = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    if let Err(e) = server_res {
        error!("HTTP server error: {e}");
    }

    core_mgr.close().await;
    info!("shutdown complete");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sigterm) = signal(SignalKind::terminate()) {
            sigterm.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("received SIGINT, shutting down gracefully...");
        }
        _ = terminate => {
            info!("received SIGTERM, shutting down gracefully...");
        }
    }
}
