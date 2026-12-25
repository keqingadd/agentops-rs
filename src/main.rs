//! CLI 入口。
//!
//! 用法：
//! ```
//! cargo run --release -- ask "国家助学金平均资助标准是多少"
//! cargo run --release -- eval --planner llm   # LLM 规划
//! cargo run --release -- eval --planner rule  # 规则基线（不调模型）
//! cargo run --release -- tools                  # 列出已注册工具
//! cargo run --release -- bench                 # 并发 vs 串行 跑分
//! ```

use futures::StreamExt;
use std::sync::Arc;
use std::time::Instant;

use agentops_rs::agent::loop_::{Agent, AgentConfig};
use agentops_rs::agent::memory::SessionMemory;
use agentops_rs::agent::rule::RulePlanner;
use agentops_rs::config::Settings;
use agentops_rs::eval::runner;
use agentops_rs::llm::ChatLlm;
use agentops_rs::tools::registry::build_registry;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 优先加载 `.env.ollama`（本地 Ollama 跑 LLM planner），否则回退到 `.env`。
    // dotenvy 不会覆盖已存在的环境变量，所以顺序必须是「先 ollama 再默认」的反面：
    // 这里先用 `.env` 打底，再用 `.env.ollama` 覆盖。
    let _ = dotenvy::dotenv();
    let _ = dotenvy::from_filename_override(".env.ollama");

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return Ok(());
    }

    let settings = Settings::from_env();

    match args[0].as_str() {
        "ask" => {
            let q = args[1..].join(" ");
            if q.is_empty() {
                print_usage();
                return Ok(());
            }
            let registry = build_registry(&settings, true, true)?;
            let llm = ChatLlm::new(&settings)?;
            let agent = Agent::new(llm, registry, agent_config(&settings));
            let mut memory = SessionMemory::new(8);
            let res = agent.run(&q, &mut memory).await?;
            println!("== 回答 ==\n{}", res.answer);
            println!(
                "\n== 指标 == 步数 {} / 工具调用 {} / token {} / 延迟 {:.1} ms / 停止原因 {} / trace {}",
                res.steps.len(),
                res.tool_calls,
                res.tokens,
                res.latency_ms,
                res.stop_reason,
                res.trace_id
            );
        }
        "eval" => {
            let planner = flag_value(&args, "--planner").unwrap_or_else(|| "llm".to_string());
            let path = flag_value(&args, "--tasks").unwrap_or_else(|| "data/eval/tasks.jsonl".to_string());
            let out = flag_value(&args, "--out");

            let mut tasks = runner::load_tasks(std::path::Path::new(&path)).await?;
            // 分批评测：--offset 跳过前 N 题，--limit 取 M 题（便于在单次执行时限内跑完）。
            let offset: usize = flag_value(&args, "--offset").and_then(|v| v.parse().ok()).unwrap_or(0);
            let limit: Option<usize> = flag_value(&args, "--limit").and_then(|v| v.parse().ok());
            if offset > 0 {
                tasks = tasks.into_iter().skip(offset).collect();
            }
            if let Some(l) = limit {
                tasks.truncate(l);
            }
            let jsonl = flag_value(&args, "--jsonl").map(std::path::PathBuf::from);
            let registry = build_registry(&settings, true, true)?;

            let mut agent = {
                let llm = ChatLlm::new(&settings)?;
                Agent::new(llm, registry, agent_config(&settings))
            };
            if planner == "rule" {
                agent = agent.with_planner(Arc::new(RulePlanner::new()));
            }

            let report = runner::run_eval(&agent, &tasks, &planner, jsonl.as_deref()).await;
            let md = runner::render_md(&report);
            println!("{}", md);

            let out_path = out.unwrap_or_else(|| format!("reports/eval_{}.md", planner));
            // 同时输出 JSON 报告，便于跨批次合并统计。
            if let Some(dir) = std::path::Path::new(&out_path).parent() {
                tokio::fs::create_dir_all(dir).await.ok();
            }
            tokio::fs::write(&out_path, &md).await?;
            println!("报告已写入 {}", out_path);
        }
        "debug" => {
            // 调试单题：打印 plan、工具调用、最终答案，便于定位判定失败原因。
            let path = flag_value(&args, "--tasks").unwrap_or_else(|| "data/eval/tasks.jsonl".to_string());
            let id = flag_value(&args, "--id").unwrap_or_default();
            let tasks = runner::load_tasks(std::path::Path::new(&path)).await?;
            let registry = build_registry(&settings, true, true)?;
            let llm = ChatLlm::new(&settings)?;
            let agent =
                Agent::new(llm, registry, agent_config(&settings)).with_planner(Arc::new(RulePlanner::new()));
            for t in tasks.iter().filter(|t| t.id == id || id.is_empty()) {
                let mut memory = SessionMemory::new(8);
                let res = agent.run(&t.question, &mut memory).await?;
                let tools: Vec<String> = res.steps.iter().filter_map(|s| s.tool.clone()).collect();
                let ok = runner::judge(t, &tools, &res.answer);
                println!("== {} [{}] 判定={}", t.id, t.category, if ok { "Y" } else { "N" });
                println!("问题: {}", t.question);
                println!("期望工具: {:?}  实际工具: {:?}", t.expected_tools, tools);
                println!("expect_any: {:?}", t.expect_any);
                println!("答案: {}", res.answer);
                println!("---");
            }
        }
        "schemas" => {
            let registry = build_registry(&settings, true, true)?;
            println!("{}", serde_json::to_string_pretty(&registry.schemas())?);
        }
        "tools" => {
            let registry = build_registry(&settings, true, true)?;
            println!("{}", serde_json::to_string_pretty(&registry.describe())?);
        }
        "bench" => {
            // 并发对照基准：同样的 N 次工具调用，串行 vs 并发。
            // Python 版 agent 在一个 step 内串行执行多个 tool_call，
            // Rust 版用 buffer_unordered + 信号量并发执行，这里量出两者差距。
            let n: usize = flag_value(&args, "--calls").and_then(|v| v.parse().ok()).unwrap_or(8);
            let conc: usize = flag_value(&args, "--concurrency")
                .and_then(|v| v.parse().ok())
                .unwrap_or(settings.max_concurrency);
            let registry = build_registry(&settings, true, true)?;
            // 只用后端真有数据的年份：2021 及以后返回 404 NO_DATA。
            let years = ["2018", "2019", "2020"];
            let calls: Vec<(String, serde_json::Value)> = (0..n)
                .map(|i| {
                    let y = years[i % years.len()];
                    (
                        "metrics_query".to_string(),
                        serde_json::json!({
                            "action": "summary",
                            "start": format!("{}-01-01", y),
                            "end": format!("{}-12-31", y)
                        }),
                    )
                })
                .collect();

            // 串行（等价于 Python 版的执行方式）
            let t0 = Instant::now();
            let mut ok_serial = 0usize;
            for (name, args) in &calls {
                if registry.call(name, args).await.ok {
                    ok_serial += 1;
                }
            }
            let serial_ms = t0.elapsed().as_secs_f64() * 1000.0;

            // 并发（Rust 版）
            let t0 = Instant::now();
            let results = futures::stream::iter(calls.iter().map(|(n, a)| registry.call(n, a)))
                .buffer_unordered(conc)
                .collect::<Vec<_>>()
                .await;
            let concurrent_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let ok_concurrent = results.iter().filter(|r| r.ok).count();

            let out = serde_json::json!({
                "calls": n,
                "concurrency": conc,
                "serial_ms": serial_ms,
                "concurrent_ms": concurrent_ms,
                "speedup": if concurrent_ms > 0.0 { serial_ms / concurrent_ms } else { 0.0 },
                "ok_serial": ok_serial,
                "ok_concurrent": ok_concurrent,
            });
            println!("{}", serde_json::to_string_pretty(&out)?);
        }

        other => {
            eprintln!("未知命令: {}", other);
            print_usage();
        }
    }

    Ok(())
}

/// 由配置构造 Agent 行为参数。
fn agent_config(s: &Settings) -> AgentConfig {
    AgentConfig {
        max_steps: s.max_steps,
        max_tool_calls: s.max_tool_calls,
        max_tokens: s.max_tokens as u32,
        deadline_s: s.deadline_s,
        max_concurrency: s.max_concurrency,
        max_tool_content_chars: 6000,
        memory_turns: 8,
    }
}

/// 取 --flag value 形式的参数值。
fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let pos = args.iter().position(|a| a == flag)?;
    args.get(pos + 1).cloned()
}

fn print_usage() {
    eprintln!(
        "用法：
  agentops-rs ask <问题>
  agentops-rs eval [--planner llm|rule] [--tasks 路径] [--out 路径]
  agentops-rs tools"
    );
}
