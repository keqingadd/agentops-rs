//! 工具层：通用框架（注册表/校验/超时）+ 具体工具。

pub mod base;
pub mod metrics;
pub mod policy;
pub mod registry;
pub mod schema;
pub mod vision;
pub mod web;

pub use base::{ToolRegistry, ToolResult, ToolSpec};
pub use registry::build_registry;
