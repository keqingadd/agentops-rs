use crate::error::{Error, Result};

/// 运行配置：全部来自环境变量，代码里不出现任何密钥。
///
/// 与 Python 版 `agentops/config.py` 字段一一对应，便于 A/B 对照。
#[derive(Debug, Clone)]
pub struct Settings {
    // ---- LLM（任何 OpenAI 兼容端点）----
    pub llm_base_url: String,
    pub llm_model: String,
    pub llm_api_key: String,
    pub llm_timeout_s: u64,
    pub llm_temperature: f32,

    // ---- 预算 / 退出条件 ----
    pub max_steps: usize,
    pub max_tool_calls: usize,
    pub max_tokens: u64,
    pub deadline_s: u64,

    // ---- 工具后端 ----
    pub policy_url: String,
    pub metrics_url: String,
    pub metrics_api_key: String,
    pub web_max_chars: usize,
    /// 本地视觉模型（ONNX）路径；空表示不注册视觉工具。
    pub vision_url: String,

    // ---- Rust 版特有：并发度 ----
    /// 单步内同时执行多少个工具调用。Python 版串行，Rust 版并发。
    pub max_concurrency: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            llm_base_url: String::new(),
            llm_model: String::new(),
            llm_api_key: String::new(),
            llm_timeout_s: 60,
            llm_temperature: 0.0,
            max_steps: 6,
            max_tool_calls: 8,
            max_tokens: 60_000,
            deadline_s: 120,
            policy_url: String::new(),
            metrics_url: String::new(),
            metrics_api_key: String::new(),
            web_max_chars: 1500,
            vision_url: String::new(),
            max_concurrency: 4,
        }
    }
}

fn env_str(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string()).trim().to_string()
}

fn env_parse<T: std::str::FromStr>(name: &str, default: T) -> T {
    match std::env::var(name) {
        Ok(raw) => raw.trim().parse::<T>().unwrap_or(default),
        Err(_) => default,
    }
}

impl Settings {
    /// 从环境变量读取配置；缺失项用默认值。
    ///
    /// `.env` 文件由 `main` 启动时用 `dotenvy` 载入。
    pub fn from_env() -> Self {
        Self {
            llm_base_url: env_str("LLM_BASE_URL", "https://token-plan-cn.xiaomimimo.com/v1"),
            llm_model: env_str("LLM_MODEL", "mimo-v2.6-flash"),
            llm_api_key: env_str("LLM_API_KEY", ""),
            llm_timeout_s: env_parse("LLM_TIMEOUT_S", 60),
            llm_temperature: env_parse("LLM_TEMPERATURE", 0.0),
            max_steps: env_parse("AGENT_MAX_STEPS", 6),
            max_tool_calls: env_parse("AGENT_MAX_TOOL_CALLS", 8),
            max_tokens: env_parse("AGENT_MAX_TOKENS", 60_000),
            deadline_s: env_parse("AGENT_DEADLINE_S", 120),
            policy_url: env_str("POLICY_URL", "http://127.0.0.1:8010"),
            metrics_url: env_str("METRICS_URL", "http://127.0.0.1:8011"),
            metrics_api_key: env_str("METRICS_API_KEY", "dev-key"),
            web_max_chars: env_parse("WEB_MAX_CHARS", 1500),
            vision_url: env_str("VISION_URL", "http://127.0.0.1:8012/detect"),
            max_concurrency: env_parse("AGENT_MAX_CONCURRENCY", 4).max(1),
        }
    }

    /// LLM 是否已配置可用。
    pub fn llm_ready(&self) -> bool {
        !self.llm_api_key.is_empty() && !self.llm_base_url.is_empty() && !self.llm_model.is_empty()
    }

    /// 派生一份改过字段的副本。
    pub fn with(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }

    /// 校验配置是否可用，不可用时返回明确错误。
    pub fn validate(&self) -> Result<()> {
        if self.llm_api_key.is_empty() {
            return Err(Error::Config("LLM_API_KEY 未配置".into()));
        }
        if self.max_concurrency == 0 {
            return Err(Error::Config("AGENT_MAX_CONCURRENCY 必须 >= 1".into()));
        }
        Ok(())
    }
}
