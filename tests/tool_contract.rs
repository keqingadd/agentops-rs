//! 工具契约层（参数校验 / 注册表 / 结果信封 / LLM 工具调用解析）的单元测试。
//!
//! 这几层是「模型填错参数也不炸循环」的关键，错误必须能结构化地回灌给模型。

use agentops_rs::error::ToolError;
use agentops_rs::llm::ToolCall;
use agentops_rs::tools::base::{ArgSchema, FnHandler, ToolRegistry, ToolResult, ToolSpec};
use agentops_rs::tools::schema::{IntRange, OneOf, OptionalString, RequiredString, Validator};
use serde_json::{json, Value};
use std::sync::Arc;

fn args_schema() -> ArgSchema {
    let mut args = ArgSchema::new();
    args.required_field(Arc::new(RequiredString::new("question")), "问题");
    args.optional_field(Arc::new(IntRange::new("top_k", 1, 20)), json!(5), "返回条数");
    args
}

fn spec(name: &str) -> ToolSpec {
    ToolSpec::new(
        name,
        "测试工具",
        args_schema(),
        Arc::new(FnHandler(move |a: Value| async move { Ok(json!({ "echo": a })) })),
    )
}

#[test]
fn schema_reports_missing_required_field() {
    let args = args_schema();
    let err = args.validate(&json!({})).unwrap_err();
    assert_eq!(err.code, "INVALID_ARGS");
    let fields = err.details["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0]["field"], json!("question"));
    assert_eq!(fields[0]["type"], json!("missing"));
}

#[test]
fn schema_reports_wrong_type() {
    let args = args_schema();
    let err = args.validate(&json!({ "question": 123 })).unwrap_err();
    assert_eq!(err.details["fields"][0]["type"], json!("value_error"));
    assert_eq!(err.details["fields"][0]["field"], json!("question"));
}

#[test]
fn schema_validates_optional_field_range() {
    let args = args_schema();
    let err = args.validate(&json!({ "question": "ok", "top_k": 99 })).unwrap_err();
    assert_eq!(err.details["fields"][0]["field"], json!("top_k"));
    assert!(args.validate(&json!({ "question": "ok", "top_k": 5 })).is_ok());
}

#[test]
fn schema_rejects_non_object_args() {
    let args = args_schema();
    let err = args.validate(&json!("not an object")).unwrap_err();
    assert_eq!(err.code, "INVALID_ARGS");
}

#[test]
fn schema_json_schema_marks_required_and_types() {
    let js = args_schema().to_json_schema();
    assert_eq!(js["type"], json!("object"));
    assert_eq!(js["required"], json!(["question"]));
    assert_eq!(js["properties"]["question"]["type"], json!("string"));
    assert_eq!(js["properties"]["top_k"]["type"], json!("integer"));
}

#[test]
fn validators_behave_as_documented() {
    let rs = RequiredString::new("q").with_len(2, 4);
    assert!(rs.validate(&json!("ab")).is_ok());
    assert!(rs.validate(&json!("a")).is_err());
    assert!(rs.validate(&json!("abcde")).is_err());
    assert!(rs.validate(&json!(5)).is_err());

    let ir = IntRange::new("n", 1, 10);
    assert!(ir.validate(&json!(5)).is_ok());
    assert!(ir.validate(&json!(11)).is_err());
    assert!(ir.validate(&json!("5")).is_err());
    assert_eq!(ir.json_type(), "integer");

    let oo = OneOf::new("mode", vec!["a".to_string(), "b".to_string()]);
    assert!(oo.validate(&json!("a")).is_ok());
    assert!(oo.validate(&json!("c")).is_err());

    let os = OptionalString::new("note");
    assert!(os.validate(&json!("")).is_ok());
    assert!(os.validate(&json!(3)).is_err());
}

#[test]
fn optional_defaults_are_filled_in() {
    let mut args = ArgSchema::new();
    args.required_field(Arc::new(RequiredString::new("question")), "问题");
    args.optional_field(Arc::new(IntRange::new("top_k", 1, 20)), json!(5), "条数");

    // 模型漏传可选参数 -> 回填默认值
    let mut v = json!({ "question": "hi" });
    args.apply_defaults(&mut v);
    assert_eq!(v["top_k"], json!(5));

    // 模型显式传值 -> 默认值不覆盖
    let mut v2 = json!({ "question": "hi", "top_k": 7 });
    args.apply_defaults(&mut v2);
    assert_eq!(v2["top_k"], json!(7));
}

#[test]
fn registry_rejects_duplicate_names() {
    let reg = ToolRegistry::new();
    reg.register(spec("alpha")).unwrap();
    assert!(reg.register(spec("alpha")).is_err());
    assert_eq!(reg.names(), vec!["alpha".to_string()]);
    assert_eq!(reg.schemas().len(), 1);
    assert_eq!(reg.describe()[0]["name"], json!("alpha"));
}

#[test]
fn registry_unknown_tool_error_is_structured() {
    let reg = ToolRegistry::new();
    reg.register(spec("alpha")).unwrap();
    let err = match reg.get("ghost") {
        Ok(_) => panic!("未知工具应当报错"),
        Err(e) => e,
    };
    assert_eq!(err.code, "UNKNOWN_TOOL");
    assert!(err.message.contains("ghost"));
    assert_eq!(err.details["available"], json!(["alpha"]));
}

#[tokio::test]
async fn registry_call_validates_then_executes() {
    let reg = ToolRegistry::new();
    reg.register(spec("alpha")).unwrap();

    let ok = reg.call("alpha", &json!({ "question": "hi" })).await;
    assert!(ok.ok);
    let echoed = ok.data.unwrap();
    assert_eq!(echoed["echo"]["question"], json!("hi"));
    // 漏传的可选参数已按 schema 回填默认值
    assert_eq!(echoed["echo"]["top_k"], json!(5));

    // 缺必填参数 -> 结构化失败，不炸
    let bad = reg.call("alpha", &json!({})).await;
    assert!(!bad.ok);
    assert_eq!(bad.error_code().unwrap(), "INVALID_ARGS");

    // 未知工具 -> 结构化失败
    let miss = reg.call("ghost", &json!({})).await;
    assert!(!miss.ok);
    assert_eq!(miss.error_code().unwrap(), "UNKNOWN_TOOL");
}

#[tokio::test]
async fn registry_call_accepts_json_string_arguments() {
    let reg = ToolRegistry::new();
    reg.register(spec("alpha")).unwrap();
    let r = reg.call("alpha", &json!("{\"question\":\"hi\"}")).await;
    assert!(r.ok);
    assert_eq!(r.data.unwrap()["echo"]["question"], json!("hi"));
}

#[test]
fn tool_result_content_is_truncated_and_summarized() {
    let big = "x".repeat(500);
    let ok = ToolResult::success("t", json!({ "a": big }), 1.0, json!({}));
    assert!(ok.to_content(50).ends_with("...(truncated)"));
    assert!(ok.summary().chars().count() <= 160);

    let err = ToolResult::failure("t", ToolError::new("TOOL_CRASH", "工具崩了"), 1.0, json!({}));
    assert_eq!(err.error_code().unwrap(), "TOOL_CRASH");
    assert!(err.summary().contains("TOOL_CRASH"));
}

#[test]
fn tool_call_parses_openai_and_ollama_shapes() {
    let openai = json!({
        "id": "c1",
        "type": "function",
        "function": { "name": "policy_search", "arguments": "{\"top_k\":5}" }
    });
    let c = ToolCall::from_response(&openai);
    assert_eq!(c.id, "c1");
    assert_eq!(c.function.name, "policy_search");
    assert_eq!(c.function.arguments, "{\"top_k\":5}");

    // Ollama 原生接口的 arguments 是对象，这里统一成字符串
    let ollama = json!({
        "id": "c2",
        "function": { "name": "metrics_query", "arguments": { "action": "peaks" } }
    });
    let c2 = ToolCall::from_ollama(&ollama);
    assert_eq!(c2.function.name, "metrics_query");
    let parsed: Value = serde_json::from_str(&c2.function.arguments).unwrap();
    assert_eq!(parsed["action"], json!("peaks"));
}

#[test]
fn tool_call_defaults_arguments_to_empty_object() {
    let v = json!({ "id": "c3", "function": { "name": "x" } });
    let c = ToolCall::from_ollama(&v);
    assert_eq!(c.function.arguments, "{}");
    assert_eq!(c.call_type, "function");
}
