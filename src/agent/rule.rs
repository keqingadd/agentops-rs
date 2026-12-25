//! 规则基线 planner：不调 LLM，用关键词打分决定调用哪些工具。
//!
//! 与 Python 版 `agentops/agent/rule.py` **逐条对齐**：
//! 关键词表、日期抽取、metrics action 选择、工具调用顺序、答案渲染格式都一致，
//! 这样 A/B 对照时两版规则基线的得分差异只来自实现语言，不来自规则本身。

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// 一个计划项：要调哪个工具、传什么参数、为什么。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanItem {
    pub tool: String,
    pub args: Value,
    pub reason: String,
    pub score: f64,
}

const POLICY_WORDS: &[&str] = &[
    "奖学金",
    "助学金",
    "评奖",
    "评优",
    "学籍",
    "转专业",
    "学分",
    "重修",
    "资助",
    "贷款",
    "贫困",
    "政策",
    "校历",
    "开学",
    "认定",
    "绿色通道",
    "基层就业",
    "勤工助学",
    "补偿",
    "代偿",
    "学费",
    "助学",
    "公示",
    "热线",
];
const METRIC_WORDS: &[&str] =
    &["负荷", "用电", "峰值", "MW", "指标", "统计", "趋势", "最大", "最小", "负荷率", "电量"];
const VISION_WORDS: &[&str] = &["缺陷", "划痕", "图片", "检测", "瑕疵", "异常分", ".png", ".jpg"];

/// 规则 planner。
#[derive(Debug, Clone, Default)]
pub struct RulePlanner;

impl RulePlanner {
    pub fn new() -> Self {
        Self
    }

    /// 产出执行计划（顺序与 Python 版一致：web → vision → metrics → policy）。
    pub fn plan(&self, question: &str) -> Vec<PlanItem> {
        let q = question;
        let mut items: Vec<PlanItem> = Vec::new();

        // URL 抽取：命中就优先抓网页。
        if let Some(url) = extract_url(q) {
            items.push(PlanItem {
                tool: "web_fetch".into(),
                args: json!({ "url": url }),
                reason: "问题含 URL".into(),
                score: 1.0,
            });
        }

        let pol = score(q, POLICY_WORDS);
        let met = score(q, METRIC_WORDS);
        // 视觉词只有在问题里出现真实图片路径时才触发（与 Python 版一致）。
        let vis = if extract_image_path(q).is_some() { score(q, VISION_WORDS) } else { 0 };

        if vis > 0 {
            let path = extract_image_path(q).unwrap_or_default();
            let cat = detect_category(q);
            items.push(PlanItem {
                tool: "defect_check".into(),
                args: json!({ "image_path": path, "category": cat }),
                reason: format!("问题含图片路径且命中视觉词 {} 个", vis),
                score: vis as f64,
            });
        }
        if met > 0 {
            // 年份对比题（"2019年和2020年…"）需要按年分别取数，
            // 单次跨年区间只会返回一个聚合值，评测判不到每年的具体数值。
            let years = extract_years(q);
            if years.len() >= 2 {
                for (i, y) in years.iter().enumerate() {
                    let mut a = metric_args(q);
                    a["start"] = json!(format!("{}-01-01", y));
                    a["end"] = json!(format!("{}-12-31", y));
                    items.push(PlanItem {
                        tool: "metrics_query".into(),
                        args: a,
                        reason: format!("问题命中监控词 {} 个，按年份 {} 分别取数", met, y),
                        score: met as f64 - i as f64 * 0.01,
                    });
                }
            } else {
                items.push(PlanItem {
                    tool: "metrics_query".into(),
                    args: metric_args(q),
                    reason: format!("问题命中监控词 {} 个", met),
                    score: met as f64,
                });
            }
        }
        if pol > 0 {
            items.push(PlanItem {
                tool: "policy_search".into(),
                args: json!({ "question": q.chars().take(120).collect::<String>(), "top_k": 5 }),
                reason: format!("问题命中政策词 {} 个", pol),
                score: pol as f64,
            });
        }

        items
    }
}

/// 抽取裸年份列表（如「2019年和2020年」→ ["2019","2020"]）。
/// 与 extract_dates 不同：这里只取 4 位年份，不要求后面跟「月日」。
fn extract_years(q: &str) -> Vec<String> {
    let re = match Regex::new(r"(20\d{2})年") {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    let mut out: Vec<String> = Vec::new();
    for c in re.captures_iter(q) {
        let y = c[1].to_string();
        if !out.contains(&y) {
            out.push(y);
        }
    }
    out
}

/// 命中词个数。
fn score(q: &str, words: &[&str]) -> usize {
    words.iter().filter(|w| q.contains(**w)).count()
}

/// 抽取 URL。
fn extract_url(q: &str) -> Option<String> {
    let re = Regex::new(r"https?://\S+").ok()?;
    re.find(q).map(|m| m.as_str().to_string()).map(|s| s.trim_end_matches(['，', '。', ')', ',']).to_string())
}

/// 抽取 Windows 图片路径（形如 `C:\path\a.png`）。
fn extract_image_path(q: &str) -> Option<String> {
    let re = Regex::new(r"(?i)[A-Za-z]:[\\/][^\s，。；;]+?\.(?:png|jpg|jpeg|bmp)").ok()?;
    re.find(q).map(|m| m.as_str().to_string())
}

/// 猜测 MVTec 类别。
fn detect_category(q: &str) -> String {
    for c in ["bottle", "screw", "carpet", "hazelnut", "metal_nut", "transistor", "cable", "pill"] {
        if q.contains(c) {
            return c.to_string();
        }
    }
    "bottle".to_string()
}

/// metrics 参数：action + 日期区间（与 Python 版 `_metric_args` 对齐）。
fn metric_args(q: &str) -> Value {
    let action = if q.contains("峰值") || q.contains("最大") {
        "peaks"
    } else if q.contains("每天") || q.contains("逐日") || q.contains("趋势") || q.contains("序列") {
        "daily"
    } else {
        "summary"
    };
    let mut args = json!({ "action": action });
    let ds = extract_dates(q);
    if ds.len() >= 2 {
        args["start"] = json!(ds[0]);
        args["end"] = json!(ds[1]);
    } else if ds.len() == 1 {
        args["start"] = json!(ds[0]);
        args["end"] = json!(ds[0]);
    } else if let Some(y) = extract_year(q) {
        args["start"] = json!(format!("{}-01-01", y));
        args["end"] = json!(format!("{}-12-31", y));
    }
    if action == "peaks" {
        args["limit"] = json!(5);
    }
    args
}

/// 日期抽取：支持 `2020-01-02`、`2020年1月2日`、`1月2日` 三种写法。
fn extract_dates(q: &str) -> Vec<String> {
    let cn = Regex::new(r"(20\d{2})年(\d{1,2})月(\d{1,2})[日号]").ok();
    if let Some(re) = &cn {
        let mut out: Vec<String> = Vec::new();
        for c in re.captures_iter(q) {
            out.push(format!("{}-{}-{}", &c[1], two(&c[2]), two(&c[3])));
        }
        if !out.is_empty() {
            // 支持「2020年7月1日到7月7日」这类省略年份的第二个日期
            let md = Regex::new(r"(\d{1,2})月(\d{1,2})[日号]").ok();
            if let Some(md) = md {
                let md_all: Vec<(String, String)> =
                    md.captures_iter(q).map(|c| (c[1].to_string(), c[2].to_string())).collect();
                if md_all.len() > out.len() {
                    if let Some(first) = re.captures_iter(q).next() {
                        let y = first[1].to_string();
                        let last = md_all.last().unwrap();
                        out.push(format!("{}-{}-{}", y, two(&last.0), two(&last.1)));
                    }
                }
            }
            return out;
        }
    }
    let iso = Regex::new(r"(\d{4})-(\d{2})-(\d{2})").ok();
    match iso {
        Some(re) => re.captures_iter(q).map(|c| format!("{}-{}-{}", &c[1], &c[2], &c[3])).collect(),
        None => Vec::new(),
    }
}

/// 两位数补零。
fn two(s: &str) -> String {
    let n: u32 = s.parse().unwrap_or(0);
    format!("{:02}", n)
}

/// 年份抽取。
fn extract_year(q: &str) -> Option<String> {
    let re = Regex::new(r"(20\d{2})年").ok()?;
    re.captures(q).map(|c| c[1].to_string())
}
