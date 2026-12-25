//! 工具装配：按配置把工具装进注册表。
//!
//! 对应 Python 版 `agentops/tools/registry.py` 的 `build_registry`。

use std::sync::Arc;

use crate::config::Settings;
use crate::error::Result;
use crate::tools::base::ToolRegistry;
use crate::tools::metrics::metrics_query;
use crate::tools::policy::policy_search;
use crate::tools::web::web_fetch;

/// 按配置装配工具注册表。
pub fn build_registry(settings: &Settings, with_vision: bool, with_web: bool) -> Result<Arc<ToolRegistry>> {
    let registry = Arc::new(ToolRegistry::new());

    if !settings.policy_url.is_empty() {
        registry.register(policy_search(&settings.policy_url))?;
    }
    if !settings.metrics_url.is_empty() {
        registry.register(metrics_query(&settings.metrics_url, &settings.metrics_api_key))?;
    }
    if with_web {
        registry.register(web_fetch())?;
    }
    if with_vision && !settings.vision_url.is_empty() {
        // 视觉工具依赖本地 ONNX 模型，配置缺失时不注册（与 Python 版一致）。
        registry.register(crate::tools::vision::defect_check(&settings.vision_url))?;
    }

    Ok(registry)
}
