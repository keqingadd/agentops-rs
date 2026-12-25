use serde::{Deserialize, Serialize};

/// 工具层错误：结构化错误码 + 消息 + 详情。
///
/// 与 Python 版 `agentops/tools/base.py` 的 `ToolError` 一一对应，
/// 保证 Rust 版产出的错误信封能被同一套评测判定器消费。
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{code}: {message}")]
pub struct ToolError {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub details: serde_json::Value,
}

impl ToolError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.to_string(), message: message.into(), details: serde_json::Value::Null }
    }

    pub fn with_details(code: &str, message: impl Into<String>, details: serde_json::Value) -> Self {
        Self { code: code.to_string(), message: message.into(), details }
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "code": self.code,
            "message": self.message,
            "details": self.details,
        })
    }
}

/// LLM 调用错误。`kind` 区分可重试与不可重试，与 Python 版一致。
#[derive(Debug, Clone, thiserror::Error)]
#[error("{kind}: {message}")]
pub struct LlmError {
    pub kind: String,
    pub message: String,
    pub status: Option<u16>,
}

impl LlmError {
    pub fn new(kind: &str, message: impl Into<String>) -> Self {
        Self { kind: kind.to_string(), message: message.into(), status: None }
    }

    pub fn with_status(kind: &str, message: impl Into<String>, status: u16) -> Self {
        Self { kind: kind.to_string(), message: message.into(), status: Some(status) }
    }
}

/// 全局错误类型。
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Tool(#[from] ToolError),
    #[error(transparent)]
    Llm(#[from] LlmError),
    #[error("配置错误: {0}")]
    Config(String),
    #[error("HTTP 错误: {0}")]
    Http(String),
    #[error("JSON 解析错误: {0}")]
    Json(String),
    #[error("IO 错误: {0}")]
    Io(String),
}

pub type Result<T> = std::result::Result<T, Error>;
