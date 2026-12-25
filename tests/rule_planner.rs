//! 规则 planner 的单元测试。
//!
//! 规则 planner 是 Rust 版与 Python 版**唯一公平**的 A/B 通道（不依赖模型），
//! 它的行为直接决定 A/B 报告里的 35/40 与 34/40，所以每条路由规则都要有测试。

use agentops_rs::agent::rule::RulePlanner;
use agentops_rs::agent::PlanItem;
use serde_json::json;

fn plan(q: &str) -> Vec<PlanItem> {
    RulePlanner::new().plan(q)
}

fn tools(items: &[PlanItem]) -> Vec<String> {
    items.iter().map(|i| i.tool.clone()).collect()
}

#[test]
fn policy_question_routes_to_policy_search() {
    let p = plan("国家助学金的平均资助标准是每生每年多少钱？");
    assert_eq!(tools(&p), vec!["policy_search".to_string()]);
    assert_eq!(p[0].args["top_k"], json!(5));
    // 传给后端的 question 被截断到 120 字，避免超长请求
    let q = p[0].args["question"].as_str().unwrap();
    assert!(q.chars().count() <= 120);
}

#[test]
fn metrics_question_picks_peaks_action_and_year_range() {
    let p = plan("2020年的负荷峰值是多少？");
    assert_eq!(tools(&p), vec!["metrics_query".to_string()]);
    assert_eq!(p[0].args["action"], json!("peaks"));
    assert_eq!(p[0].args["limit"], json!(5));
    assert_eq!(p[0].args["start"], json!("2020-01-01"));
    assert_eq!(p[0].args["end"], json!("2020-12-31"));
}

#[test]
fn metrics_daily_series_action() {
    let p = plan("2019年的每天负荷趋势");
    assert_eq!(p[0].args["action"], json!("daily"));
}

#[test]
fn metrics_default_action_is_summary() {
    let p = plan("2019年的用电统计");
    assert_eq!(p[0].args["action"], json!("summary"));
}

#[test]
fn explicit_date_range_is_parsed() {
    let p = plan("2020年3月1日到2020年3月7日的负荷峰值");
    assert_eq!(p[0].args["start"], json!("2020-03-01"));
    assert_eq!(p[0].args["end"], json!("2020-03-07"));
}

#[test]
fn year_comparison_splits_into_one_call_per_year() {
    let p = plan("2019年和2020年的平均负荷分别是多少？");
    assert_eq!(p.len(), 2);
    assert_eq!(tools(&p), vec!["metrics_query".to_string(), "metrics_query".to_string()]);
    assert_eq!(p[0].args["start"], json!("2019-01-01"));
    assert_eq!(p[1].args["start"], json!("2020-01-01"));
    assert_eq!(p[0].args["action"], json!("summary"));
}

#[test]
fn vision_tool_requires_a_real_image_path() {
    // 只说「图片/划痕」而不给路径时，不触发视觉工具（与 Python 版一致）
    let p = plan("这张图片有划痕吗？");
    assert!(!tools(&p).contains(&"defect_check".to_string()));

    let p2 = plan("检查 D:\\data\\bottle.png 有没有划痕缺陷");
    assert_eq!(tools(&p2), vec!["defect_check".to_string()]);
    assert_eq!(p2[0].args["category"], json!("bottle"));
    assert_eq!(p2[0].args["image_path"], json!("D:\\data\\bottle.png"));
}

#[test]
fn vision_detects_category_from_forward_slash_path() {
    let p = plan("检测这张图片是否有缺陷：D:/data/mvtec/screw/test/good/000.png，类别是 screw");
    assert_eq!(tools(&p), vec!["defect_check".to_string()]);
    assert_eq!(p[0].args["category"], json!("screw"));
    assert_eq!(p[0].args["image_path"], json!("D:/data/mvtec/screw/test/good/000.png"));
}

#[test]
fn url_question_routes_to_web_fetch_first() {
    let p = plan("总结一下 https://example.com/a 的内容");
    assert_eq!(p[0].tool, "web_fetch");
    assert_eq!(p[0].args["url"], json!("https://example.com/a"));
}

#[test]
fn plan_order_is_web_then_metrics_then_policy() {
    let p = plan("对比 https://example.com/x 的数据：2020年负荷峰值，以及助学金标准");
    let t = tools(&p);
    assert_eq!(t[0], "web_fetch");
    let m = t.iter().position(|x| x == "metrics_query").unwrap();
    let po = t.iter().position(|x| x == "policy_search").unwrap();
    assert!(m < po, "metrics 应排在 policy 之前：{:?}", t);
}

#[test]
fn unrelated_question_produces_empty_plan() {
    let p = plan("你好，今天天气怎么样？");
    assert!(p.is_empty());
}
