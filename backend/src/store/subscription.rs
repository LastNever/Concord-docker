use std::time::Duration;

use futures_util::StreamExt;
use percent_encoding::percent_decode_str;
use url::Url;

use super::types::SubscriptionInfo;

const MAX_SUBSCRIPTION_BYTES: usize = 16 * 1024 * 1024; // 16 MiB

#[derive(Debug, Clone)]
pub struct FetchResult {
    pub content: String,
    pub suggested_name: String,
    pub subscription: Option<SubscriptionInfo>,
}

pub async fn fetch_subscription(
    raw_url: &str,
    client: Option<&reqwest::Client>,
) -> Result<FetchResult, String> {
    let parsed = Url::parse(raw_url.trim())
        .map_err(|_| "invalid input: subscription URL must be http or https".to_string())?;
    if (parsed.scheme() != "http" && parsed.scheme() != "https") || parsed.host_str().is_none() {
        return Err("invalid input: subscription URL must be http or https".to_string());
    }

    let owned_client;
    let http_client = match client {
        Some(c) => c,
        None => {
            owned_client = reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .map_err(|e| format!("create http client: {e}"))?;
            &owned_client
        }
    };

    let resp = http_client
        .get(parsed.as_str())
        .header("User-Agent", "clash-verge/v2.0.0 concord-client/1.0")
        .header("Accept", "application/yaml, text/yaml, text/plain, */*")
        .send()
        .await
        .map_err(|e| format!("fetch subscription: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        return Err(format!("subscription returned HTTP {}", status.as_u16()));
    }

    let userinfo_header = resp
        .headers()
        .get("subscription-userinfo")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let content_disp = resp
        .headers()
        .get("content-disposition")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let mut body = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("read subscription body: {e}"))?;
        if body.len() + chunk.len() > MAX_SUBSCRIPTION_BYTES {
            return Err(format!(
                "subscription exceeds {MAX_SUBSCRIPTION_BYTES} bytes limit"
            ));
        }
        body.extend_from_slice(&chunk);
    }

    let content = String::from_utf8_lossy(&body).into_owned();
    if content.trim().is_empty() {
        return Err("subscription body is empty".to_string());
    }

    let info = parse_subscription_userinfo(&userinfo_header);
    let suggested_name = extract_suggested_name(&content_disp, &parsed);

    Ok(FetchResult {
        content,
        suggested_name,
        subscription: info,
    })
}

/// Parses a Clash-style `Subscription-Userinfo` header.
/// Example: `upload=12345; download=67890; total=10737418240; expire=1767225600`
pub fn parse_subscription_userinfo(header: &str) -> Option<SubscriptionInfo> {
    let header = header.trim();
    if header.is_empty() {
        return None;
    }
    let mut info = SubscriptionInfo::default();
    let mut found = false;

    for part in header.split(';') {
        let Some((k, v)) = part.trim().split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val_str = v.trim();
        let val: i64 = match val_str.parse::<i64>() {
            Ok(i) => i,
            Err(_) => match val_str.parse::<f64>() {
                Ok(f) if f.is_finite() => f as i64,
                _ => continue,
            },
        };
        match key.as_str() {
            "upload" => {
                info.upload = val;
                found = true;
            }
            "download" => {
                info.download = val;
                found = true;
            }
            "total" => {
                info.total = val;
                found = true;
            }
            "expire" => {
                info.expire = val;
                found = true;
            }
            _ => {}
        }
    }

    if found { Some(info) } else { None }
}

fn strip_yaml_ext(s: &str) -> &str {
    s.strip_suffix(".yaml")
        .or_else(|| s.strip_suffix(".yml"))
        .unwrap_or(s)
}

fn extract_suggested_name(content_disposition: &str, parsed_url: &Url) -> String {
    if !content_disposition.is_empty() {
        for part in content_disposition.split(';') {
            let part = part.trim();
            let lower = part.to_ascii_lowercase();
            if lower.starts_with("filename*=") {
                let mut raw = part["filename*=".len()..].trim();
                if let Some(idx) = raw.find("''") {
                    raw = &raw[idx + 2..];
                }
                let unquoted = raw.trim_matches('"').replace('+', " ");
                if let Ok(decoded) = percent_decode_str(&unquoted).decode_utf8() {
                    let s = decoded.as_ref();
                    if !s.is_empty() {
                        return strip_yaml_ext(s).to_string();
                    }
                }
            }
            if lower.starts_with("filename=") {
                let raw = part["filename=".len()..].trim().trim_matches('"');
                if !raw.is_empty() {
                    return strip_yaml_ext(raw).to_string();
                }
            }
        }
    }

    if let Some(last_seg) = parsed_url
        .path_segments()
        .and_then(|mut segs| segs.next_back())
    {
        if !last_seg.is_empty() && last_seg != "." {
            let stripped = strip_yaml_ext(last_seg);
            if !stripped.is_empty() {
                return stripped.to_string();
            }
        }
    }

    parsed_url.host_str().unwrap_or("profile").to_string()
}
