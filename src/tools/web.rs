//! 网页抓取工具：只允许公网地址，剥标签取正文。
//!
//! 对应 Python 版 `agentops/tools/web.py`。

use std::sync::Arc;

use serde_json::{json, Value};

use crate::error::ToolError;
use crate::tools::base::{ArgSchema, FnHandler, ToolSpec};
use crate::tools::schema::RequiredString;

/// 判断是否是内网/本机地址（SSRF 防护）。
pub fn is_public_host(url: &str) -> bool {
    let u = match url::Url::parse(url) {
        Ok(u) => u,
        Err(_) => return false,
    };
    let host = match u.host_str() {
        Some(h) => h.to_lowercase(),
        None => return false,
    };
    if host == "localhost" || host.ends_with(".local") || host == "0.0.0.0" {
        return false;
    }
    // 私网网段字面量
    for pfx in ["127.", "10.", "192.168.", "169.254."] {
        if host.starts_with(pfx) {
            return false;
        }
    }
    true
}

/// 构造 web_fetch 工具。
pub fn web_fetch() -> ToolSpec {
    let handler = FnHandler(move |args: Value| async move {
        let url = args.get("url").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        if !is_public_host(&url) {
            return Err(ToolError::new("UNSAFE_URL", format!("拒绝抓取非公网地址: {}", url)));
        }

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .map_err(|e| ToolError::new("CLIENT", e.to_string()))?;

        let resp = client
            .get(&url)
            .header("User-Agent", "agentops-rs/0.1 (+https://example.local)")
            .send()
            .await
            .map_err(|e| ToolError::new("NETWORK", format!("抓取失败: {}", e)))?;

        if !resp.status().is_success() {
            return Err(ToolError::new("HTTP", format!("HTTP {}", resp.status().as_u16())));
        }

        let html = resp.text().await.map_err(|e| ToolError::new("NETWORK", e.to_string()))?;

        let text = strip_tags(&html);
        Ok(
            json!({ "url": url, "chars": text.chars().count(), "text": text.chars().take(4000).collect::<String>() }),
        )
    });

    let mut schema = ArgSchema::new();
    schema.required_field(
        Arc::new(RequiredString::new("url").with_len(8, 500)),
        "要抓取的 http/https 网址（必须是公网地址）",
    );

    ToolSpec::new("web_fetch", "抓取公网网页并返回正文纯文本（已剥离 HTML 标签）", schema, Arc::new(handler))
        .with_timeout(20)
        .with_tags(&["web"])
}

/// 粗略剥标签：删 script/style，去标签，压缩空白。
fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut skip_until: Option<&str> = None;
    let lower = html.to_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(tag) = skip_until {
            let close = format!("</{}>", tag);
            if lower[i..].starts_with(&close) {
                i += close.len();
                skip_until = None;
                continue;
            }
            i += 1;
            continue;
        }
        if !in_tag && lower[i..].starts_with("<script") {
            skip_until = Some("script");
            in_tag = true;
            i += 1;
            continue;
        }
        if !in_tag && lower[i..].starts_with("<style") {
            skip_until = Some("style");
            in_tag = true;
            i += 1;
            continue;
        }
        if bytes[i] == b'<' {
            in_tag = true;
            i += 1;
            continue;
        }
        if bytes[i] == b'>' {
            in_tag = false;
            out.push(' ');
            i += 1;
            continue;
        }
        if !in_tag {
            let ch = html[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        i += 1;
    }

    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
