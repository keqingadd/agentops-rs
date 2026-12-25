use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use async_trait::async_trait;

use crate::error::{Error, Result, ToolError};
use crate::tools::schema::Validator;
/// 工具参数集合：校验规则 + 工具自描述。
#[derive(Clone)]
pub struct ArgSchema {
    /// 字段名 -> 校验器
    pub fields: BTreeMap<String, Arc<dyn Validator>>,
    /// 字段说明（喂给模型看的）
    pub descriptions: BTreeMap<String, String>,
    /// 必填字段
    pub required: Vec<String>,
    /// 可选字段的默认值（模型漏传时由 apply_defaults 回填）。
    pub defaults: BTreeMap<String, Value>,
}

impl ArgSchema {
    pub fn new() -> Self {
        Self {
            fields: BTreeMap::new(),
            descriptions: BTreeMap::new(),
            required: Vec::new(),
            defaults: BTreeMap::new(),
        }
    }

    /// 登记一个必填字段。
    pub fn required_field(&mut self, v: Arc<dyn Validator>, desc: &str) -> &mut Self {
        let name = v.field().to_string();
        self.descriptions.insert(name.clone(), desc.to_string());
        self.required.push(name.clone());
        self.fields.insert(name, v);
        self
    }

    /// 登记一个可选字段（带默认值）。
    pub fn optional_field(&mut self, v: Arc<dyn Validator>, default: Value, desc: &str) -> &mut Self {
        let name = v.field().to_string();
        self.descriptions.insert(name.clone(), desc.to_string());
        self.fields.insert(name.clone(), v);
        self.required.retain(|r| r != &name);
        self.defaults.insert(name, default);
        self
    }

    /// 生成 OpenAI function calling 的 parameters schema。
    pub fn to_json_schema(&self) -> Value {
        let mut props = Map::new();
        for name in self.fields.keys() {
            let desc = self.descriptions.get(name).cloned().unwrap_or_default();
            let mut node = match name.as_str() {
                "top_k" | "limit" | "max_chars" | "times" => json!({ "type": "integer" }),
                _ => json!({ "type": "string" }),
            };
            if let Some(obj) = node.as_object_mut() {
                obj.insert("description".into(), Value::String(desc));
            }
            props.insert(name.clone(), node);
        }
        json!({
            "type": "object",
            "properties": Value::Object(props),
            "required": self.required.clone(),
        })
    }

    /// 校验参数，返回结构化的字段级错误。
    pub fn validate(&self, args: &Value) -> std::result::Result<(), ToolError> {
        let obj = args.as_object().ok_or_else(|| {
            ToolError::with_details(
                "INVALID_ARGS",
                "参数必须是 JSON 对象",
                json!({ "fields": [{ "field": "", "message": "必须是对象", "type": "object_type" }] }),
            )
        })?;

        let mut fields: Vec<Value> = Vec::new();
        for name in &self.required {
            match obj.get(name) {
                None | Some(Value::Null) => fields.push(json!({
                    "field": name,
                    "message": "缺少必填参数",
                    "type": "missing",
                })),
                Some(v) => {
                    if let Some(validator) = self.fields.get(name) {
                        if let Err(msg) = validator.validate(v) {
                            fields.push(json!({
                                "field": name,
                                "message": msg,
                                "type": "value_error",
                            }));
                        }
                    }
                }
            }
        }
        // 可选字段：存在就校验
        for (name, v) in &self.fields {
            if self.required.contains(name) {
                continue;
            }
            if let Some(value) = obj.get(name) {
                if let Err(msg) = v.validate(value) {
                    fields.push(json!({
                        "field": name,
                        "message": msg,
                        "type": "value_error",
                    }));
                }
            }
        }

        if fields.is_empty() {
            Ok(())
        } else {
            Err(ToolError::with_details(
                "INVALID_ARGS",
                "参数校验失败，请按 schema 修正后重试",
                json!({ "fields": fields }),
            ))
        }
    }

    /// 填充默认值（缺失的可选字段）。
    pub fn apply_defaults(&self, args: &mut Value) {
        let Some(obj) = args.as_object_mut() else { return };
        for name in self.fields.keys() {
            if self.required.contains(name) {
                continue;
            }
            let missing = obj.get(name).map(|x| x.is_null()).unwrap_or(true);
            if !missing {
                continue;
            }
            if let Some(default) = self.defaults.get(name) {
                if !default.is_null() {
                    obj.insert(name.clone(), default.clone());
                }
            }
        }
    }
}

impl Default for ArgSchema {
    fn default() -> Self {
        Self::new()
    }
}

/// 工具执行结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub name: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
    pub latency_ms: f64,
    #[serde(default)]
    pub args: Value,
}

impl ToolResult {
    pub fn success(name: &str, data: Value, latency_ms: f64, args: Value) -> Self {
        Self { name: name.to_string(), ok: true, data: Some(data), error: None, latency_ms, args }
    }

    pub fn failure(name: &str, error: ToolError, latency_ms: f64, args: Value) -> Self {
        Self { name: name.to_string(), ok: false, data: None, error: Some(error.to_json()), latency_ms, args }
    }

    /// 失败时的错误码（成功返回 None）。
    pub fn error_code(&self) -> Option<String> {
        self.error.as_ref().and_then(|e| e.get("code")).and_then(|c| c.as_str()).map(|s| s.to_string())
    }

    /// 一句话摘要：给 Step 用。
    pub fn summary(&self) -> String {
        if self.ok {
            let s = self.data.as_ref().map(|d| d.to_string()).unwrap_or_default();
            let cut: String = s.chars().take(160).collect();
            cut
        } else {
            let code = self.error_code().unwrap_or_else(|| "UNKNOWN".to_string());
            let msg =
                self.error.as_ref().and_then(|e| e.get("message")).and_then(|m| m.as_str()).unwrap_or("");
            format!("{}: {}", code, msg.chars().take(120).collect::<String>())
        }
    }

    /// 转成回灌给模型的文本（与 Python 版 `to_content` 一致）。
    pub fn to_content(&self, max_chars: usize) -> String {
        let body = if self.ok {
            json!({ "tool": self.name, "ok": true, "result": self.data })
        } else {
            json!({ "tool": self.name, "ok": false, "error": self.error })
        };
        let text = serde_json::to_string(&body).unwrap_or_else(|_| "{}".to_string());
        if text.chars().count() <= max_chars {
            text
        } else {
            let cut: String = text.chars().take(max_chars).collect();
            format!("{cut}...(truncated)")
        }
    }
}
/// 工具处理器：异步函数，可直接做 HTTP / IO。
#[async_trait]
pub trait ToolHandler: Send + Sync {
    /// 处理一次工具调用。
    async fn call(&self, args: &Value) -> std::result::Result<Value, ToolError>;
}

/// 基于闭包的处理器。
pub struct FnHandler<F>(pub F);

#[async_trait]
impl<F, Fut> ToolHandler for FnHandler<F>
where
    F: Fn(Value) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = std::result::Result<Value, ToolError>> + Send,
{
    async fn call(&self, args: &Value) -> std::result::Result<Value, ToolError> {
        self.0(args.clone()).await
    }
}

/// 工具规格：名字、描述、参数契约、处理器、护栏元数据。
#[derive(Clone)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub args: ArgSchema,
    pub handler: Arc<dyn ToolHandler>,
    pub timeout_s: u64,
    /// 有副作用的工具（发邮件/写库）默认不进自动执行。
    pub side_effect: bool,
    pub tags: Vec<String>,
}

impl ToolSpec {
    pub fn new(name: &str, description: &str, args: ArgSchema, handler: Arc<dyn ToolHandler>) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            args,
            handler,
            timeout_s: 20,
            side_effect: false,
            tags: Vec::new(),
        }
    }

    pub fn with_timeout(mut self, s: u64) -> Self {
        self.timeout_s = s;
        self
    }

    pub fn with_tags(mut self, tags: &[&str]) -> Self {
        self.tags = tags.iter().map(|s| s.to_string()).collect();
        self
    }

    /// 生成 OpenAI function calling schema。
    pub fn openai_schema(&self) -> Value {
        json!({
            "type": "function",
            "function": {
                "name": self.name,
                "description": self.description,
                "parameters": self.args.to_json_schema(),
            },
        })
    }

    pub fn describe(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "side_effect": self.side_effect,
            "tags": self.tags,
        })
    }
}
/// 工具注册表：只读共享（`Arc`），可被并发任务同时访问。
#[derive(Clone, Default)]
pub struct ToolRegistry {
    tools: Arc<std::sync::RwLock<BTreeMap<String, ToolSpec>>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册工具；重名返回错误。
    pub fn register(&self, spec: ToolSpec) -> Result<()> {
        let mut guard = self.tools.write().map_err(|_| Error::Config("工具注册表锁已中毒".into()))?;
        if guard.contains_key(&spec.name) {
            return Err(Error::Config(format!("工具重名: {}", spec.name)));
        }
        guard.insert(spec.name.clone(), spec);
        Ok(())
    }

    pub fn names(&self) -> Vec<String> {
        self.read().map(|g| g.keys().cloned().collect()).unwrap_or_default()
    }

    fn read(&self) -> std::result::Result<std::sync::RwLockReadGuard<'_, BTreeMap<String, ToolSpec>>, ()> {
        self.tools.read().map_err(|_| ())
    }

    pub fn get(&self, name: &str) -> std::result::Result<ToolSpec, ToolError> {
        let guard = self.read().map_err(|_| ToolError::new("REGISTRY_LOCKED", "工具注册表不可读"))?;
        guard.get(name).cloned().ok_or_else(|| {
            let available = guard.keys().cloned().collect::<Vec<_>>();
            ToolError::with_details(
                "UNKNOWN_TOOL",
                format!("没有叫 {} 的工具，可用工具：{}", name, available.join(", ")),
                json!({ "available": available }),
            )
        })
    }

    /// 所有工具的 OpenAI schema。
    pub fn schemas(&self) -> Vec<Value> {
        self.read().map(|g| g.values().map(|t| t.openai_schema()).collect()).unwrap_or_default()
    }

    pub fn describe(&self) -> Vec<Value> {
        self.read().map(|g| g.values().map(|t| t.describe()).collect()).unwrap_or_default()
    }

    /// 调用工具：校验 -> 超时 -> 执行，任何异常都转成结构化错误，不炸掉循环。
    pub async fn call(&self, name: &str, raw_args: &Value) -> ToolResult {
        let t0 = std::time::Instant::now();
        let elapsed = |t0: std::time::Instant| t0.elapsed().as_secs_f64() * 1000.0;

        let spec = match self.get(name) {
            Ok(s) => s,
            Err(e) => {
                return ToolResult::failure(name, e, elapsed(t0), Value::Null);
            }
        };

        // 参数解析：字符串按 JSON 解析
        let args = match raw_args {
            Value::String(s) => match serde_json::from_str::<Value>(s.trim()) {
                Ok(v) => v,
                Err(e) => {
                    let err = ToolError::with_details(
                        "INVALID_ARGS",
                        format!("arguments 不是合法 JSON: {}", e),
                        json!({ "raw": s.chars().take(300).collect::<String>() }),
                    );
                    return ToolResult::failure(name, err, elapsed(t0), Value::Null);
                }
            },
            v => v.clone(),
        };

        // 模型漏传可选参数时，先回填默认值，再校验（与 Python 版 pydantic 默认值一致）。
        let mut args = args;
        spec.args.apply_defaults(&mut args);

        if let Err(e) = spec.args.validate(&args) {
            return ToolResult::failure(name, e, elapsed(t0), args);
        }

        // 超时执行
        let fut = spec.handler.call(&args);
        let outcome = match tokio::time::timeout(std::time::Duration::from_secs(spec.timeout_s), fut).await {
            Ok(res) => res,
            Err(_) => {
                let err = ToolError::with_details(
                    "TOOL_TIMEOUT",
                    format!("工具 {} 超过 {}s 超时", name, spec.timeout_s),
                    json!({ "timeout_s": spec.timeout_s }),
                );
                return ToolResult::failure(name, err, elapsed(t0), args);
            }
        };

        match outcome {
            Ok(data) => ToolResult::success(name, data, elapsed(t0), args),
            Err(te) => ToolResult::failure(name, te, elapsed(t0), args),
        }
    }
}
