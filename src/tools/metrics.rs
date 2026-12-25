//! 监控指标工具：查后端 metrics 服务。
//!
//! 对应 Python 版 `agentops/tools/metrics.py`。

use std::sync::Arc;

use serde_json::{json, Value};

use crate::error::ToolError;
use crate::tools::base::{ArgSchema, FnHandler, ToolSpec};
use crate::tools::schema::{IntRange, OneOf, RequiredString};

/// 构造 metrics_query 工具。
pub fn metrics_query(base_url: &str, api_key: &str) -> ToolSpec {
    let base = std::sync::Arc::new(base_url.trim_end_matches('/').to_string());
    let key = std::sync::Arc::new(api_key.to_string());
    let handler = FnHandler(move |args: Value| {
        let base = base.clone();
        let key = key.clone();
        async move {
            // 本地后端直连：显式禁用系统代理（与 Python 版 httpx trust_env=False 一致），
            // 否则 HTTP_PROXY 会把 127.0.0.1 请求也转发出去导致超时。
            let client = reqwest::Client::builder()
                .no_proxy()
                .build()
                .map_err(|e| ToolError::new("CLIENT", format!("构造 HTTP 客户端失败: {}", e)))?;
            let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("summary").to_string();

            // 查询参数：start / end / limit（peaks 用），与 Python 版一致。
            let mut query = Vec::new();
            if let Some(s) = args.get("start").and_then(|v| v.as_str()) {
                if !s.is_empty() {
                    query.push(("start", s.to_string()));
                }
            }
            if let Some(e) = args.get("end").and_then(|v| v.as_str()) {
                if !e.is_empty() {
                    query.push(("end", e.to_string()));
                }
            }
            if action == "peaks" {
                // 注意：后端 /metrics/peaks 的参数名是 `top`（不是 `limit`），
                // 发错名字会被后端忽略、静默返回默认 10 条。
                let top = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(5);
                query.push(("top", top.to_string()));
            }

            let resp = client
                .get(format!("{}/metrics/{}", base, action))
                .header("X-API-Key", key.as_str())
                .query(&query)
                .send()
                .await;

            let resp = match resp {
                Ok(r) => r,
                Err(e) => {
                    return Err(ToolError::new("NETWORK", format!("指标服务不可达: {}", e)));
                }
            };

            if resp.status().as_u16() == 401 {
                return Err(ToolError::new("TOOL_AUTH", "指标服务鉴权失败（API Key 无效）"));
            }
            if resp.status().as_u16() == 404 {
                return Ok(json!({ "hit": false, "action": action, "note": "没有该指标" }));
            }
            if !resp.status().is_success() {
                return Err(ToolError::new("HTTP", format!("指标服务 HTTP {}", resp.status().as_u16())));
            }

            let body: Value = resp
                .json()
                .await
                .map_err(|e| ToolError::new("PARSE", format!("指标服务响应不是 JSON: {}", e)))?;

            Ok(json!({ "hit": true, "action": action, "data": body }))
        }
    });

    let mut schema = ArgSchema::new();
    schema.required_field(
        Arc::new(OneOf::new("action", vec!["summary".to_string(), "daily".to_string(), "peaks".to_string()])),
        "查询类型：summary(汇总) / daily(按日) / peaks(峰值)",
    );
    schema.optional_field(
        Arc::new(RequiredString::new("start").with_len(0, 10)),
        json!(""),
        "开始日期 YYYY-MM-DD，可省略",
    );
    schema.optional_field(
        Arc::new(RequiredString::new("end").with_len(0, 10)),
        json!(""),
        "结束日期 YYYY-MM-DD，可省略",
    );
    schema.optional_field(Arc::new(IntRange::new("limit", 1, 100)), json!(5), "仅 peaks 用：返回几个峰");

    ToolSpec::new("metrics_query", "查询用电/负荷监控指标（汇总、按日曲线、峰值）", schema, Arc::new(handler))
        .with_timeout(15)
        .with_tags(&["metrics", "monitor"])
}
