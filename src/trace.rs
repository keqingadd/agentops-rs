//! 极简 span 树：一个任务 = 一棵树，落成 JSON 就能回放。
//!
//! 对应 Python 版 `agentops/trace.py`。
//!
//! 设计说明：span 用 `Arc<Mutex<SpanData>>` 持有，`Trace` 持有一棵 `Mutex<Vec<...>>`，
//! 因此 span 可以在 `tokio::spawn` 的并发工具任务里各自 close，无需 unsafe。

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// span 的可变部分。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanData {
    pub span_id: String,
    pub parent_id: Option<String>,
    pub kind: String,
    pub name: String,
    pub start_ms: f64,
    pub end_ms: Option<f64>,
    pub duration_ms: f64,
    pub status: String,
    pub attrs: Value,
}

/// span 句柄：`close` 写回状态与属性。
#[derive(Clone)]
pub struct SpanHandle {
    pub data: Arc<Mutex<SpanData>>,
    pub t0: std::time::Instant,
}

impl SpanHandle {
    /// 结束 span。`attrs` 里 null 的字段会被忽略。
    pub fn close(&self, status: &str, attrs: Value) {
        let end_ms = self.t0.elapsed().as_secs_f64() * 1000.0;
        if let Ok(mut s) = self.data.lock() {
            s.end_ms = Some(end_ms);
            s.duration_ms = end_ms - s.start_ms;
            s.status = status.to_string();
            if let Some(src) = attrs.as_object() {
                if let Some(dst) = s.attrs.as_object_mut() {
                    for (k, v) in src.iter() {
                        if !v.is_null() {
                            dst.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
        }
    }

    /// 读当前 span 快照。
    pub fn snapshot(&self) -> SpanData {
        self.data.lock().map(|s| s.clone()).unwrap_or_else(|_| SpanData {
            span_id: String::new(),
            parent_id: None,
            kind: String::new(),
            name: String::new(),
            start_ms: 0.0,
            end_ms: None,
            duration_ms: 0.0,
            status: "poisoned".into(),
            attrs: Value::Null,
        })
    }
}

/// 一次任务的 trace：一棵 span 树。
#[derive(Clone)]
pub struct Trace {
    pub trace_id: String,
    pub goal: String,
    pub meta: Value,
    pub status: Arc<Mutex<String>>,
    t0: std::time::Instant,
    spans: Arc<Mutex<Vec<Arc<Mutex<SpanData>>>>>,
}

impl Default for Trace {
    fn default() -> Self {
        Self::new("", Value::Null)
    }
}

impl Trace {
    /// 新建 trace。`trace_id` 16 位十六进制。
    pub fn new(goal: &str, meta: Value) -> Self {
        Self {
            trace_id: random_hex(16),
            goal: goal.to_string(),
            meta,
            status: Arc::new(Mutex::new("ok".into())),
            t0: std::time::Instant::now(),
            spans: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// 开一个 span。
    pub fn span(&self, kind: &str, name: &str, parent: Option<&SpanHandle>) -> SpanHandle {
        let data = SpanData {
            span_id: random_hex(12),
            parent_id: parent.map(|p| p.data.lock().map(|d| d.span_id.clone()).unwrap_or_default()),
            kind: kind.to_string(),
            name: name.to_string(),
            start_ms: self.t0.elapsed().as_secs_f64() * 1000.0,
            end_ms: None,
            duration_ms: 0.0,
            status: "ok".into(),
            attrs: serde_json::json!({}),
        };
        let handle = SpanHandle { data: Arc::new(Mutex::new(data)), t0: std::time::Instant::now() };
        if let Ok(mut v) = self.spans.lock() {
            v.push(handle.data.clone());
        }
        handle
    }

    /// 结束 trace。
    pub fn finish(&self, status: &str) {
        if let Ok(mut s) = self.status.lock() {
            *s = status.to_string();
        }
    }

    /// 全部 span 的快照。
    pub fn span_snapshots(&self) -> Vec<SpanData> {
        self.spans
            .lock()
            .map(|v| v.iter().filter_map(|s| s.lock().ok().map(|d| d.clone())).collect())
            .unwrap_or_default()
    }

    /// 序列化成 JSON。
    pub fn to_json(&self) -> Value {
        let status = self.status.lock().map(|s| s.clone()).unwrap_or_else(|_| "unknown".into());
        serde_json::json!({
            "trace_id": self.trace_id,
            "goal": self.goal,
            "status": status,
            "total_ms": (self.t0.elapsed().as_secs_f64() * 1000.0 * 1000.0).round() / 1000.0,
            "meta": self.meta,
            "spans": self.span_snapshots(),
        })
    }

    /// 落盘到目录。
    pub async fn write(&self, out_dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        tokio::fs::create_dir_all(out_dir).await?;
        let p = out_dir.join(format!("{}.json", self.trace_id));
        let body = serde_json::to_string_pretty(&self.to_json())?;
        tokio::fs::write(&p, body).await?;
        Ok(p)
    }
}

/// 随机十六进制串（trace / span id）。
pub fn random_hex(n: usize) -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    (0..n).map(|_| std::char::from_digit(rng.gen_range(0..16), 16).unwrap()).collect()
}
