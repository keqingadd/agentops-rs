//! 政策检索工具：查后端 RAG 服务。
//!
//! 对应 Python 版 `agentops/tools/policy.py`。

use std::sync::Arc;

use serde_json::{json, Value};

use crate::error::ToolError;
use crate::tools::base::{ArgSchema, FnHandler, ToolSpec};
use crate::tools::schema::{IntRange, RequiredString};

/// 构造 policy_search 工具。
pub fn policy_search(base_url: &str) -> ToolSpec {
    let base = base_url.trim_end_matches('/').to_string();
    let url = std::sync::Arc::new(format!("{}/query", base));
    let handler = FnHandler(move |args: Value| {
        let url = url.clone();
        async move {
            // 本地后端直连：显式禁用系统代理（与 Python 版 httpx trust_env=False 一致），
            // 否则 HTTP_PROXY 会把 127.0.0.1 请求也转发出去导致超时。
            let client = reqwest::Client::builder()
                .no_proxy()
                .build()
                .map_err(|e| ToolError::new("CLIENT", format!("构造 HTTP 客户端失败: {}", e)))?;
            let question = args.get("question").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let top_k = args.get("top_k").and_then(|v| v.as_u64()).unwrap_or(3) as usize;

            let resp =
                client.post(url.as_str()).json(&json!({ "question": question, "top_k": top_k })).send().await;

            let resp = match resp {
                Ok(r) => r,
                Err(e) => {
                    return Err(ToolError::new("NETWORK", format!("政策服务不可达: {}", e)));
                }
            };

            if resp.status().as_u16() == 503 {
                return Err(ToolError::new("INDEX_NOT_READY", "政策索引尚未就绪"));
            }
            if !resp.status().is_success() {
                return Err(ToolError::new("HTTP", format!("政策服务 HTTP {}", resp.status().as_u16())));
            }

            let body: Value = resp
                .json()
                .await
                .map_err(|e| ToolError::new("PARSE", format!("政策服务响应不是 JSON: {}", e)))?;

            // 只回传命中摘要 + 少量上下文，控制在 token 预算内。
            // 输出 shape 与 Python 版一致：contexts 每项为 {title, snippet, text, score}，
            // 这样 rule planner 的答案渲染能引用《title》/snippet（评测按子串判定）。
            let raw: Vec<Value> = body
                .get("contexts")
                .and_then(|c| c.as_array())
                .map(|a| a.iter().take(3).cloned().collect())
                .unwrap_or_default();

            let contexts: Vec<Value> = raw
                .iter()
                .map(|c| {
                    let title = c
                        .get("title")
                        .and_then(|v| v.as_str())
                        .or_else(|| c.get("doc_id").and_then(|v| v.as_str()))
                        .unwrap_or("")
                        .to_string();
                    let snippet = take(c.get("snippet").and_then(|v| v.as_str()).unwrap_or(""), 420);
                    let text = take(c.get("text").and_then(|v| v.as_str()).unwrap_or(""), 600);
                    let score = c.get("score").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    json!({ "title": title, "snippet": snippet, "text": text, "score": score })
                })
                .collect();

            let answer = take(body.get("answer").and_then(|v| v.as_str()).unwrap_or(""), 800);
            let hit = body.get("hit").and_then(|v| v.as_bool()).unwrap_or(!contexts.is_empty());

            if contexts.is_empty() {
                return Ok(json!({ "hit": false, "answer": answer, "contexts": [] }));
            }

            Ok(json!({
                "hit": hit,
                "answer": answer,
                "contexts": contexts,
            }))
        }
    });

    let mut schema = ArgSchema::new();
    schema.required_field(
        Arc::new(RequiredString::new("question").with_len(2, 500)),
        "要检索的政策问题原文（保持用户问法，不要改写）",
    );
    schema.optional_field(Arc::new(IntRange::new("top_k", 1, 10)), json!(3), "返回上下文条数，默认 3");

    ToolSpec::new(
        "policy_search",
        "检索公司政策库（补贴、资助标准、申请条件）并返回答案与依据片段",
        schema,
        Arc::new(handler),
    )
    .with_timeout(15)
    .with_tags(&["policy", "rag"])
}

/// 按字符截断字符串（Python 版用切片 [:n]，此处按 Unicode 字符边界截断更安全）。
fn take(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
