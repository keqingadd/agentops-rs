//! 评测：40 道题，机械判定，产出可对比的指标。
//!
//! 对应 Python 版 `agentops/eval/runner.py`。判定逻辑保持一致：
//! - 工具集合必须**完全相等**（多调/少调都算错）；
//! - 答案里必须命中 `expect_any` 中任一子串。

use std::collections::BTreeMap;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::agent::loop_::Agent;
use crate::agent::memory::SessionMemory;
use crate::error::Result;

/// 一道题。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Task {
    pub id: String,
    pub category: String,
    pub question: String,
    #[serde(default)]
    pub expected_tools: Vec<String>,
    /// 命中任意一组即可；每组是「所有子串都要出现」。
    #[serde(default)]
    pub expect_any: Vec<Vec<String>>,
    #[serde(default)]
    pub max_steps: Option<usize>,
    #[serde(default)]
    pub note: Option<String>,
}

/// 单题结果。
#[derive(Debug, Clone, Serialize)]
pub struct TaskResult {
    pub id: String,
    pub category: String,
    pub success: bool,
    pub tools_used: Vec<String>,
    pub expected_tools: Vec<String>,
    pub steps: usize,
    pub tokens: u32,
    pub latency_ms: f64,
    pub stop_reason: String,
    pub answer: String,
    pub trace_id: String,
}

/// 汇总指标。
#[derive(Debug, Clone, Serialize)]
pub struct EvalReport {
    pub planner: String,
    pub total: usize,
    pub success: usize,
    pub success_rate: f64,
    pub avg_steps: f64,
    pub avg_tokens: f64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
    pub by_category: BTreeMap<String, (usize, usize)>,
    pub results: Vec<TaskResult>,
}

/// 归一化：小写、去空白与逗号。
pub fn norm(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| {
            // 与 Python 版 `_norm` 一致：去半角逗号、全角逗号、全角空格与各类空白。
            !c.is_whitespace() && *c != ',' && *c != '\u{FF0C}' && *c != '\u{3000}'
        })
        .collect()
}

/// 机械判定。
pub fn judge(task: &Task, tools_used: &[String], answer: &str) -> bool {
    // 工具集合完全相等（按 Python 版：集合去重后比较，忽略重复调用）
    let mut used: Vec<String> = tools_used.iter().map(|t| t.to_lowercase()).collect();
    let mut expected: Vec<String> = task.expected_tools.iter().map(|t| t.to_lowercase()).collect();
    used.sort();
    used.dedup();
    expected.sort();
    expected.dedup();
    if used != expected {
        return false;
    }

    if task.expect_any.is_empty() {
        return true;
    }

    // 每组内是「或」：命中组内任一子串即可；组与组之间是「且」。
    let a = norm(answer);
    task.expect_any.iter().all(|group| group.iter().any(|s| a.contains(&norm(s))))
}

/// 插值分位数。
pub fn pct(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let idx = p * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        return sorted[lo];
    }
    sorted[lo] + (sorted[hi] - sorted[lo]) * (idx - lo as f64)
}

/// 载入题库。
pub async fn load_tasks(path: &std::path::Path) -> Result<Vec<Task>> {
    let text = tokio::fs::read_to_string(path)
        .await
        .map_err(|e| crate::error::Error::Config(format!("读题库失败 {}: {}", path.display(), e)))?;
    let mut tasks = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<Task>(line) {
            Ok(t) => tasks.push(t),
            Err(e) => {
                return Err(crate::error::Error::Config(format!("题库解析失败: {}", e)));
            }
        }
    }
    Ok(tasks)
}

/// 跑整套题。
pub async fn run_eval(
    agent: &Agent,
    tasks: &[Task],
    planner: &str,
    jsonl: Option<&std::path::Path>,
) -> EvalReport {
    let mut results = Vec::new();
    for t in tasks {
        let mut memory = SessionMemory::new(8);
        let t0 = Instant::now();
        let outcome = agent.run(&t.question, &mut memory).await;
        let elapsed = t0.elapsed().as_secs_f64() * 1000.0;

        let (success, tools_used, steps, tokens, stop_reason, answer, trace_id) = match outcome {
            Ok(r) => {
                let tools: Vec<String> = r.steps.iter().filter_map(|s| s.tool.clone()).collect();
                (
                    judge(t, &tools, &r.answer),
                    tools,
                    r.steps.len(),
                    r.tokens,
                    r.stop_reason,
                    r.answer,
                    r.trace_id,
                )
            }
            Err(e) => (false, vec![], 0, 0, format!("error: {:?}", e), String::new(), String::new()),
        };

        let tr = TaskResult {
            id: t.id.clone(),
            category: t.category.clone(),
            success,
            tools_used,
            expected_tools: t.expected_tools.clone(),
            steps,
            tokens,
            latency_ms: elapsed,
            stop_reason,
            answer,
            trace_id,
        };
        // 追加到 JSONL：分批跑评测时可以跨批次累积结果。
        if let Some(path) = jsonl {
            if let Ok(line) = serde_json::to_string(&tr) {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                    let _ = writeln!(f, "{}", line);
                }
            }
        }
        results.push(tr);
    }

    summarize(planner.to_string(), results)
}

/// 汇总。
pub fn summarize(planner: String, results: Vec<TaskResult>) -> EvalReport {
    let total = results.len();
    let success = results.iter().filter(|r| r.success).count();
    let avg_steps =
        if total == 0 { 0.0 } else { results.iter().map(|r| r.steps as f64).sum::<f64>() / total as f64 };
    let avg_tokens =
        if total == 0 { 0.0 } else { results.iter().map(|r| r.tokens as f64).sum::<f64>() / total as f64 };
    let mut lats: Vec<f64> = results.iter().map(|r| r.latency_ms).collect();
    lats.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut by_category: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &results {
        let e = by_category.entry(r.category.clone()).or_insert((0, 0));
        e.1 += 1;
        if r.success {
            e.0 += 1;
        }
    }
    EvalReport {
        planner,
        total,
        success,
        success_rate: if total == 0 { 0.0 } else { success as f64 * 100.0 / total as f64 },
        avg_steps,
        avg_tokens,
        latency_p50_ms: pct(&lats, 0.5),
        latency_p95_ms: pct(&lats, 0.95),
        by_category,
        results,
    }
}

/// 出 Markdown 报告。
pub fn render_md(report: &EvalReport) -> String {
    let mut s = String::new();
    s.push_str(&format!("# 评测报告（{} planner）\n\n", report.planner));
    s.push_str(&format!("- 题目数：{}\n", report.total));
    s.push_str(&format!("- 成功：{}（{:.1}%）\n", report.success, report.success_rate));
    s.push_str(&format!("- 平均步数：{:.2}\n", report.avg_steps));
    s.push_str(&format!("- 平均 token：{:.1}\n", report.avg_tokens));
    s.push_str(&format!("- 延迟 p50：{:.2} ms\n", report.latency_p50_ms));
    s.push_str(&format!("- 延迟 p95：{:.2} ms\n", report.latency_p95_ms));
    s.push_str("\n## 分类结果\n\n| 分类 | 成功/总数 |\n|---|---|\n");
    for (k, (ok, n)) in &report.by_category {
        s.push_str(&format!("| {} | {}/{} |\n", k, ok, n));
    }
    s.push_str("\n## 逐题明细\n\n| id | 分类 | 成功 | 步数 | token | 延迟 ms | 停止原因 |\n|---|---|---|---|---|---|---|\n");
    for r in &report.results {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:.1} | {} |\n",
            r.id,
            r.category,
            if r.success { "Y" } else { "N" },
            r.steps,
            r.tokens,
            r.latency_ms,
            r.stop_reason
        ));
    }
    s
}
