//! 评测判定器（judge / norm / pct）的单元测试。
//!
//! 这些函数决定了「一题算不算过」，口径必须与 Python 版逐条对齐，
//! 所以用测试把语义钉死：工具集合完全相等、expect_any 组内或/组间且、
//! 归一化去空白与逗号、分位数线性插值。

use agentops_rs::eval::runner::{judge, norm, pct};
use agentops_rs::eval::Task;

fn task(expected_tools: &[&str], expect_any: &[&[&str]]) -> Task {
    Task {
        id: "t01".into(),
        category: "unit".into(),
        question: "q".into(),
        expected_tools: expected_tools.iter().map(|s| s.to_string()).collect(),
        expect_any: expect_any.iter().map(|g| g.iter().map(|s| s.to_string()).collect()).collect(),
        max_steps: None,
        note: None,
    }
}

#[test]
fn judge_requires_exact_tool_set() {
    let t = task(&["policy_search"], &[&["3700"]]);
    // 命中工具 + 命中答案 -> 过
    assert!(judge(&t, &["policy_search".to_string()], "资助标准为 3700 元"));
    // 多调一个工具 -> 错（集合必须完全相等）
    assert!(!judge(&t, &["policy_search".to_string(), "web_fetch".to_string()], "3700"));
    // 少调一个工具 -> 错
    assert!(!judge(&t, &[], "3700"));
}

#[test]
fn judge_ignores_tool_order_and_duplicate_calls() {
    let t = task(&["web_fetch", "policy_search"], &[&["3700"]]);
    assert!(judge(&t, &["policy_search".to_string(), "web_fetch".to_string()], "3700"));
    // 同一工具重复调用只算一次
    assert!(judge(
        &t,
        &["policy_search".to_string(), "policy_search".to_string(), "web_fetch".to_string()],
        "3700"
    ));
}

#[test]
fn judge_tool_names_are_case_insensitive() {
    let t = task(&["policy_search"], &[&["3700"]]);
    assert!(judge(&t, &["POLICY_SEARCH".to_string()], "3700"));
}

#[test]
fn judge_expect_any_group_semantics() {
    // 组内是「或」：命中任意一个子串即可
    let t = task(&["policy_search"], &[&["3700", "3500"]]);
    assert!(judge(&t, &["policy_search".to_string()], "标准是 3500 元"));
    // 组间是「且」：每一组都要至少命中一个
    let t = task(&["policy_search"], &[&["3700"], &["助学金"]]);
    assert!(judge(&t, &["policy_search".to_string()], "助学金 3700"));
    assert!(!judge(&t, &["policy_search".to_string()], "只有 3700"));
}

#[test]
fn judge_without_expect_any_only_checks_tools() {
    let t = task(&["policy_search"], &[]);
    assert!(judge(&t, &["policy_search".to_string()], "任意答案都行"));
    assert!(!judge(&t, &["metrics_query".to_string()], "任意答案都行"));
}

#[test]
fn judge_answer_matching_uses_normalized_text() {
    let t = task(&["policy_search"], &[&["3，700"]]);
    // 答案里的逗号/空格差异不应影响判定
    assert!(judge(&t, &["policy_search".to_string()], "金额 3,700 元"));
    assert!(judge(&t, &["policy_search".to_string()], "金额 3700 元"));
}

#[test]
fn norm_strips_case_space_and_commas() {
    assert_eq!(norm("  Hello, World "), "helloworld");
    assert_eq!(norm("3，700"), "3700");
    assert_eq!(norm("a\u{3000}b"), "ab");
    assert_eq!(norm("A B\tC"), "abc");
}

#[test]
fn norm_handles_decimal_comma() {
    // 阈值类答案常写成「56,768.48」，归一化后应与「56768.48」等价
    assert_eq!(norm("56,768.48"), norm("56768.48"));
    assert_eq!(norm("异常分，阈值"), norm("异常分阈值"));
}

#[test]
fn pct_interpolates_linearly() {
    let v = vec![1.0, 2.0, 3.0, 4.0];
    assert!((pct(&v, 0.0) - 1.0).abs() < 1e-9);
    assert!((pct(&v, 1.0) - 4.0).abs() < 1e-9);
    assert!((pct(&v, 0.5) - 2.5).abs() < 1e-9);
    assert_eq!(pct(&[], 0.5), 0.0);
    assert_eq!(pct(&[7.0], 0.9), 7.0);
}
