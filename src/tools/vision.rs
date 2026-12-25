//! 视觉缺陷检测工具：走本地 ONNX 模型。
//!
//! 对应 Python 版 `agentops/tools/vision.py`。
//!
//! 说明：本仓库的 Rust 版不重新实现 ONNX 推理（那部分 Python 版已用
//! PatchCore-lite 完成并有独立数字），这里把推理委托给本地 HTTP 推理服务，
//! 保证工具层可测、可复现，同时不重复造轮子。

use std::sync::Arc;

use serde_json::{json, Value};

use crate::error::ToolError;
use crate::tools::base::{ArgSchema, FnHandler, ToolSpec};
use crate::tools::schema::RequiredString;

/// 构造 defect_check 工具。`model` 是本地推理服务地址或模型标识。
pub fn defect_check(model: &str) -> ToolSpec {
    let model = std::sync::Arc::new(model.to_string());
    let handler = FnHandler(move |args: Value| {
        let model = model.clone();
        async move {
            let image_path = args.get("image_path").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            if image_path.is_empty() {
                return Err(ToolError::new("INVALID_ARGS", "缺少 image_path"));
            }
            let category = args.get("category").and_then(|v| v.as_str()).unwrap_or("bottle").to_string();

            // 本地后端直连：显式禁用系统代理（与 Python 版 httpx trust_env=False 一致），
            // 否则 HTTP_PROXY 会把 127.0.0.1 请求也转发出去导致超时。
            let client = reqwest::Client::builder()
                .no_proxy()
                .build()
                .map_err(|e| ToolError::new("CLIENT", format!("构造 HTTP 客户端失败: {}", e)))?;
            let resp = client
                .post(model.as_str())
                .json(&json!({ "image_path": image_path, "category": category }))
                .send()
                .await
                .map_err(|e| ToolError::new("TOOL_UNAVAILABLE", format!("视觉服务不可达: {}", e)))?;

            let body: Value = resp
                .json()
                .await
                .map_err(|e| ToolError::new("PARSE", format!("视觉服务响应不是 JSON: {}", e)))?;

            // 服务用 200 + {"error": code, "message": ...} 表达结构化失败。
            if let Some(code) = body.get("error").and_then(|x| x.as_str()) {
                let message = body.get("message").and_then(|x| x.as_str()).unwrap_or("");
                return Err(ToolError::new(code, message));
            }

            Ok(body)
        }
    });

    let mut schema = ArgSchema::new();
    schema
        .required_field(Arc::new(RequiredString::new("image_path").with_len(1, 400)), "待检测图片的本地路径");
    schema.optional_field(
        Arc::new(RequiredString::new("category").with_len(1, 40)),
        json!("bottle"),
        "MVTec 类别，例如 bottle / screw / carpet",
    );

    ToolSpec::new("defect_check", "对工业表面图片做缺陷检测，返回缺陷类型与置信度", schema, Arc::new(handler))
        .with_timeout(30)
        .with_tags(&["vision", "defect"])
}
