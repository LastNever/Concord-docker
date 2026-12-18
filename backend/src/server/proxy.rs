use std::time::Duration;

use axum::body::Body;
use axum::extract::ws::{Message as AxumWsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::{FromRequestParts, Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message as TungMessage;

use super::{error_response, AppState};

pub async fn proxy_clash(State(state): State<AppState>, req: Request) -> Response {
    if is_websocket_upgrade(req.headers()) {
        return proxy_clash_ws(state, req).await;
    }
    proxy_clash_http(state, req).await
}

fn is_websocket_upgrade(headers: &HeaderMap) -> bool {
    headers
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false)
}

fn strip_clash_path(raw_path: &str) -> &str {
    let stripped = raw_path.strip_prefix("/api/clash").unwrap_or(raw_path);
    if stripped.is_empty() {
        "/"
    } else {
        stripped
    }
}

fn filter_query_without_token(raw_query: Option<&str>) -> String {
    let Some(q) = raw_query else {
        return String::new();
    };
    let mut ser = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in url::form_urlencoded::parse(q.as_bytes()) {
        if k == "token" {
            continue;
        }
        ser.append_pair(&k, &v);
    }
    ser.finish()
}

fn build_upstream_url(scheme: &str, core_addr: &str, req_uri: &http::Uri) -> String {
    let path = strip_clash_path(req_uri.path());
    let query = filter_query_without_token(req_uri.query());
    if query.is_empty() {
        format!("{scheme}://{core_addr}{path}")
    } else {
        format!("{scheme}://{core_addr}{path}?{query}")
    }
}

fn is_hop_by_hop(name: &HeaderName) -> bool {
    let lower = name.as_str();
    matches!(
        lower,
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
    )
}

async fn proxy_clash_http(state: AppState, req: Request) -> Response {
    let upstream_url = build_upstream_url("http", state.core.core_addr(), req.uri());
    let method = req.method().clone();
    let req_headers = req.headers().clone();

    let body_bytes = match req.into_body().collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(e) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                format!("failed to read request body: {e}"),
            )
        }
    };

    let mut upstream_req = state.proxy_client.request(method, &upstream_url);
    for (name, value) in &req_headers {
        if is_hop_by_hop(name)
            || name == header::HOST
            || name == header::COOKIE
            || name == header::AUTHORIZATION
            || name == header::CONTENT_LENGTH
        {
            continue;
        }
        upstream_req = upstream_req.header(name, value);
    }
    upstream_req = upstream_req.header(
        header::AUTHORIZATION,
        format!("Bearer {}", state.core.internal_secret()),
    );
    if !body_bytes.is_empty() {
        upstream_req = upstream_req.body(body_bytes);
    }

    let upstream_resp = match upstream_req.send().await {
        Ok(r) => r,
        Err(e) => {
            return error_response(
                StatusCode::BAD_GATEWAY,
                format!("concord core unreachable: {e}"),
            )
        }
    };

    let status = upstream_resp.status();
    let mut resp_builder = Response::builder().status(status);
    for (name, value) in upstream_resp.headers() {
        if is_hop_by_hop(name) {
            continue;
        }
        resp_builder = resp_builder.header(name, value);
    }

    let stream = upstream_resp.bytes_stream();
    resp_builder
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn proxy_clash_ws(state: AppState, req: Request) -> Response {
    let upstream_url = build_upstream_url("ws", state.core.core_addr(), req.uri());

    let mut ws_req = match upstream_url.into_client_request() {
        Ok(r) => r,
        Err(e) => {
            return error_response(
                StatusCode::BAD_GATEWAY,
                format!("concord websocket unreachable: {e}"),
            )
        }
    };
    if let Ok(auth_val) = HeaderValue::from_str(&format!("Bearer {}", state.core.internal_secret()))
    {
        ws_req.headers_mut().insert(header::AUTHORIZATION, auth_val);
    }

    let connect_res = tokio::time::timeout(
        Duration::from_secs(10),
        tokio_tungstenite::connect_async(ws_req),
    )
    .await;

    let upstream_ws = match connect_res {
        Ok(Ok((stream, _resp))) => stream,
        Ok(Err(tokio_tungstenite::tungstenite::Error::Http(resp))) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            return error_response(
                status,
                format!("concord websocket unreachable: HTTP {}", status.as_u16()),
            );
        }
        Ok(Err(e)) => {
            return error_response(
                StatusCode::BAD_GATEWAY,
                format!("concord websocket unreachable: {e}"),
            )
        }
        Err(_) => {
            return error_response(
                StatusCode::BAD_GATEWAY,
                "concord websocket unreachable: handshake timeout",
            )
        }
    };

    let (mut parts, _body) = req.into_parts();
    let ws = match WebSocketUpgrade::from_request_parts(&mut parts, &state).await {
        Ok(upgrade) => upgrade,
        Err(rejection) => return rejection.into_response(),
    };

    ws.on_upgrade(move |client_ws| bridge_ws(client_ws, upstream_ws))
}

async fn bridge_ws(
    client_ws: WebSocket,
    upstream_ws: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) {
    let (mut client_tx, mut client_rx) = client_ws.split();
    let (mut upstream_tx, mut upstream_rx) = upstream_ws.split();

    let c2u = async {
        while let Some(Ok(msg)) = client_rx.next().await {
            let mapped = match msg {
                AxumWsMessage::Text(t) => TungMessage::Text(t.to_string().into()),
                AxumWsMessage::Binary(b) => TungMessage::Binary(b),
                AxumWsMessage::Ping(p) => TungMessage::Ping(p),
                AxumWsMessage::Pong(p) => TungMessage::Pong(p),
                AxumWsMessage::Close(_) => {
                    let _ = upstream_tx.send(TungMessage::Close(None)).await;
                    break;
                }
            };
            if upstream_tx.send(mapped).await.is_err() {
                break;
            }
        }
    };

    let u2c = async {
        while let Some(Ok(msg)) = upstream_rx.next().await {
            let mapped = match msg {
                TungMessage::Text(t) => AxumWsMessage::Text(t.to_string().into()),
                TungMessage::Binary(b) => AxumWsMessage::Binary(b),
                TungMessage::Ping(p) => AxumWsMessage::Ping(p),
                TungMessage::Pong(p) => AxumWsMessage::Pong(p),
                TungMessage::Close(_) => {
                    let _ = client_tx.send(AxumWsMessage::Close(None)).await;
                    break;
                }
                TungMessage::Frame(_) => continue,
            };
            if client_tx.send(mapped).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = c2u => {}
        _ = u2c => {}
    }
}
