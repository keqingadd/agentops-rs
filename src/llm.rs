//! 手写 OpenAI 兼容异步客户端。
//!
//! 对应 Python 版 `agentops/llm.py`：同样是「无 SDK、只有 reqwest」的极简实现，
//! 便于对比两版在并发场景下的真实开销。
//!
//! 额外支持 **Ollama 原生通道**（`/api/chat`）：
//! Ollama 的 OpenAI 兼容层会**忽略** `think:false`，思考模型每次仍要烧 3000 token / 70 秒；
//! 原生接口真正支持关思考，实测 8.5 秒 / 50 token，快 8 倍。远端模型（mimo 等）仍走 OpenAI 兼容层。

use serde_json::{json, Value};

use crate::error::{Error, LlmError, Result};
use crate::types::Message;

/// LLM 响应。
#[derive(Debug, Clone)]
pub struct LlmReply {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
}

impl LlmReply {
    pub fn total_tokens(&self) -> u32 {
        self.prompt_tokens + self.completion_tokens
    }
}

/// 模型请求的一次工具调用。
///
/// 对外序列化必须是 OpenAI 的嵌套形态：
/// `{"id":"call_x","type":"function","function":{"name":"...","arguments":"{...}"}}`。
/// 若平铺成 `{"id":..,"name":..,"arguments":..}`，Ollama 的 OpenAI 兼容层会直接返回
/// 400 `invalid tool call arguments`。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCall {
    pub id: String,
    /// 固定为 `function`。
    #[serde(rename = "type", default = "tool_call_type")]
    pub call_type: String,
    /// 函数体（名称 + 参数字符串）。
    pub function: ToolCallFunction,
}

/// 工具调用的函数体。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCallFunction {
    pub name: String,
    /// 原始 JSON 字符串参数。
    #[serde(default)]
    pub arguments: String,
}

fn tool_call_type() -> String {
    "function".to_string()
}

impl ToolCall {
    /// 从 OpenAI 兼容响应里解析一条工具调用。
    pub fn from_response(v: &serde_json::Value) -> Self {
        let f = v.get("function");
        Self {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            call_type: v.get("type").and_then(|x| x.as_str()).unwrap_or("function").to_string(),
            function: ToolCallFunction {
                name: f.and_then(|x| x.get("name")).and_then(|x| x.as_str()).unwrap_or_default().to_string(),
                arguments: f
                    .and_then(|x| x.get("arguments"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("{}")
                    .to_string(),
            },
        }
    }

    /// 从 Ollama 原生响应里解析一条工具调用。
    ///
    /// 原生接口的 `arguments` 直接是 JSON **对象**（不是字符串），这里统一成字符串，
    /// 与 OpenAI 形态保持一致，后续解析逻辑只有一份。
    pub fn from_ollama(v: &serde_json::Value) -> Self {
        let f = v.get("function");
        let args = f.and_then(|x| x.get("arguments"));
        let arguments = match args {
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
            None => "{}".to_string(),
        };
        Self {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            call_type: "function".to_string(),
            function: ToolCallFunction {
                name: f.and_then(|x| x.get("name")).and_then(|x| x.as_str()).unwrap_or_default().to_string(),
                arguments,
            },
        }
    }
}

/// 请求通道。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// OpenAI 兼容（`/v1/chat/completions`）：远端模型用。
    OpenAiCompat,
    /// Ollama 原生（`/api/chat`）：本地模型用，支持真正关闭思考。
    OllamaNative,
}

/// 异步 LLM 客户端。
#[derive(Clone)]
pub struct ChatLlm {
    client: reqwest::Client,
    base_url: String,
    /// 去掉 `/v1` 后缀的根地址，Ollama 原生接口用它。
    root_url: String,
    model: String,
    api_key: Option<String>,
    timeout_s: u64,
    transport: Transport,
    pub calls: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl ChatLlm {
    /// 从 Settings 构造。
    pub fn new(cfg: &crate::config::Settings) -> Result<Self> {
        // 本地 Ollama（127.0.0.1）不能走代理：走代理会拿到 400。
        // 远端 LLM（mimo 等）必须走代理，所以按 base_url 是否本地来决定。
        let is_local_llm = cfg.llm_base_url.contains("127.0.0.1") || cfg.llm_base_url.contains("localhost");
        let mut builder =
            reqwest::Client::builder().timeout(std::time::Duration::from_secs(cfg.llm_timeout_s.max(5)));
        if is_local_llm {
            builder = builder.no_proxy();
        }
        let client = builder.build().map_err(|e| Error::Config(format!("构造 HTTP 客户端失败: {}", e)))?;
        let base_url = cfg.llm_base_url.trim_end_matches('/').to_string();
        let root_url = base_url.strip_suffix("/v1").unwrap_or(&base_url).to_string();
        // Ollama 原生端口用原生通道：兼容层不认 think:false，思考模型会慢 8 倍。
        let transport = if cfg.llm_base_url.contains(":11434") {
            Transport::OllamaNative
        } else {
            Transport::OpenAiCompat
        };
        Ok(Self {
            client,
            base_url,
            root_url,
            model: cfg.llm_model.clone(),
            api_key: if cfg.llm_api_key.is_empty() { None } else { Some(cfg.llm_api_key.clone()) },
            timeout_s: cfg.llm_timeout_s,
            transport,
            calls: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
        })
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    /// 单次请求超时（秒）。
    pub fn timeout_s(&self) -> u64 {
        self.timeout_s
    }

    /// 当前请求通道。
    pub fn transport(&self) -> Transport {
        self.transport
    }

    /// 发起一次对话补全。`tools` 为空表示不带工具。
    pub async fn chat(&self, messages: &[Message], tools: &[Value]) -> Result<LlmReply> {
        match self.transport {
            Transport::OllamaNative => self.chat_ollama(messages, tools).await,
            Transport::OpenAiCompat => self.chat_openai(messages, tools).await,
        }
    }

    /// OpenAI 兼容通道。
    async fn chat_openai(&self, messages: &[Message], tools: &[Value]) -> Result<LlmReply> {
        let mut body = json!({
            "model": self.model,
            "messages": messages,
            "temperature": 0.0,
        });
        if !tools.is_empty() {
            body["tools"] = json!(tools);
            body["tool_choice"] = json!("auto");
        }

        if std::env::var("LLM_REQ_DUMP").is_ok() {
            let _ =
                std::fs::write("llm_req_dump.json", serde_json::to_string_pretty(&body).unwrap_or_default());
        }

        let url = format!("{}/chat/completions", self.base_url);
        let mut req = self.client.post(&url).json(&body);
        if let Some(k) = &self.api_key {
            req = req.bearer_auth(k);
        }
        let resp = req.send().await.map_err(|e| {
            let kind = if e.is_timeout() {
                "TIMEOUT"
            } else if e.is_connect() {
                "NETWORK"
            } else {
                "HTTP"
            };
            Error::Llm(LlmError { kind: kind.to_string(), message: e.to_string(), status: None })
        })?;

        let status = resp.status();
        let text = resp.text().await.map_err(|e| {
            Error::Llm(LlmError {
                kind: "NETWORK".into(),
                message: e.to_string(),
                status: Some(status.as_u16()),
            })
        })?;

        if !status.is_success() {
            let kind = match status.as_u16() {
                401 | 403 => "AUTH",
                429 => "RATE_LIMIT",
                _ => "HTTP",
            };
            let snippet: String = text.chars().take(400).collect();
            return Err(Error::Llm(LlmError {
                kind: kind.to_string(),
                message: format!("LLM HTTP {}: {}", status.as_u16(), snippet),
                status: Some(status.as_u16()),
            }));
        }

        self.calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let parsed: Value = serde_json::from_str(&text).map_err(|e| {
            Error::Llm(LlmError {
                kind: "PARSE".into(),
                message: format!("响应不是合法 JSON: {}", e),
                status: Some(status.as_u16()),
            })
        })?;

        let choice = parsed.get("choices").and_then(|c| c.get(0)).ok_or_else(|| {
            Error::Llm(LlmError {
                kind: "PARSE".into(), message: "响应缺少 choices[0]".into(), status: None
            })
        })?;
        let msg = choice.get("message").cloned().unwrap_or_else(|| json!({}));

        let content = msg.get("content").and_then(|c| c.as_str()).unwrap_or("").trim().to_string();
        let tool_calls: Vec<ToolCall> = msg
            .get("tool_calls")
            .and_then(|t| t.as_array())
            .map(|arr| arr.iter().map(ToolCall::from_response).collect())
            .unwrap_or_default();

        let usage = parsed.get("usage").cloned().unwrap_or_else(|| json!({}));
        let prompt_tokens = usage.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let completion_tokens = usage.get("completion_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

        Ok(LlmReply { content, tool_calls, prompt_tokens, completion_tokens })
    }

    /// Ollama 原生通道：`/api/chat`，真正支持 `think: false`。
    async fn chat_ollama(&self, messages: &[Message], tools: &[Value]) -> Result<LlmReply> {
        let mut body = json!({
            "model": self.model,
            "messages": messages,
            "stream": false,
            // 关思考：实测 8.5 秒 / 50 token（兼容层是 70 秒 / 3000 token）。
            "think": false,
            "options": { "temperature": 0.0 },
        });
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }

        // Ollama 原生接口要求工具调用的 `arguments` 是 JSON **对象**，
        // 而 OpenAI 兼容层要求是 JSON **字符串**。
        // 同一份 Message 结构要同时喂两个后端，所以这里只改 Ollama 通道的请求体。
        if let Some(Value::Array(msgs)) = body.get_mut("messages") {
            for m in msgs.iter_mut() {
                let Some(calls) = m.get_mut("tool_calls").and_then(|c| c.as_array_mut()) else {
                    continue;
                };
                for call in calls.iter_mut() {
                    let Some(f) = call.get_mut("function") else { continue };
                    let Some(args) = f.get("arguments") else { continue };
                    if let Value::String(s) = args.clone() {
                        if let Ok(obj) = serde_json::from_str::<Value>(&s) {
                            f["arguments"] = obj;
                        }
                    }
                }
            }
        }

        if std::env::var("LLM_REQ_DUMP").is_ok() {
            let _ =
                std::fs::write("llm_req_dump.json", serde_json::to_string_pretty(&body).unwrap_or_default());
        }

        let url = format!("{}/api/chat", self.root_url);
        let resp = self.client.post(&url).json(&body).send().await.map_err(|e| {
            let kind = if e.is_timeout() {
                "TIMEOUT"
            } else if e.is_connect() {
                "NETWORK"
            } else {
                "HTTP"
            };
            Error::Llm(LlmError { kind: kind.to_string(), message: e.to_string(), status: None })
        })?;

        let status = resp.status();
        let text = resp.text().await.map_err(|e| {
            Error::Llm(LlmError {
                kind: "NETWORK".into(),
                message: e.to_string(),
                status: Some(status.as_u16()),
            })
        })?;

        if !status.is_success() {
            let kind = match status.as_u16() {
                401 | 403 => "AUTH",
                429 => "RATE_LIMIT",
                _ => "HTTP",
            };
            let snippet: String = text.chars().take(400).collect();
            return Err(Error::Llm(LlmError {
                kind: kind.to_string(),
                message: format!("LLM HTTP {}: {}", status.as_u16(), snippet),
                status: Some(status.as_u16()),
            }));
        }

        self.calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let parsed: Value = serde_json::from_str(&text).map_err(|e| {
            Error::Llm(LlmError {
                kind: "PARSE".into(),
                message: format!("响应不是合法 JSON: {}", e),
                status: Some(status.as_u16()),
            })
        })?;

        let msg = parsed.get("message").cloned().unwrap_or_else(|| json!({}));
        let content = msg.get("content").and_then(|c| c.as_str()).unwrap_or("").trim().to_string();
        let tool_calls: Vec<ToolCall> = msg
            .get("tool_calls")
            .and_then(|t| t.as_array())
            .map(|arr| arr.iter().map(ToolCall::from_ollama).collect())
            .unwrap_or_default();

        let prompt_tokens = parsed.get("prompt_eval_count").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let completion_tokens = parsed.get("eval_count").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

        Ok(LlmReply { content, tool_calls, prompt_tokens, completion_tokens })
    }
}
