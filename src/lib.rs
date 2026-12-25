//! AgentOps Rust 版：把 Python 版 Agent 工具运行时用 Rust 重写，
//! 并把「同一步内多个工具调用」从串行改成**并发**。
//!
//! 模块划分：
//! - `error`：统一错误类型（工具错误 / LLM 错误）；
//! - `config`：环境变量配置；
//! - `types`：消息、步骤、结果；
//! - `llm`：手写 OpenAI 兼容客户端；
//! - `tools`：工具框架 + 4 个真实工具 + 注册表；
//! - `agent`：ReAct 循环、规则 planner、会话记忆；
//! - `trace`：span 树；
//! - `eval`：题库、机械判定、报告。

pub mod agent;
pub mod config;
pub mod error;
pub mod eval;
pub mod llm;
pub mod tools;
pub mod trace;
pub mod types;

pub use agent::loop_::{Agent, AgentConfig};
pub use agent::memory::SessionMemory;
pub use config::Settings;
pub use error::{Error, Result};
pub use llm::ChatLlm;
pub use tools::base::ToolRegistry;
pub use types::{AgentResult, Message, Step};
