# 评测报告（llm planner）

- 题目数：40
- 成功：0（0.0%）
- 平均步数：0.00
- 平均 token：0.0
- 延迟 p50：0.42 ms
- 延迟 p95：0.71 ms

## 分类结果

| 分类 | 成功/总数 |
|---|---|
| metrics | 0/10 |
| multi | 0/6 |
| policy | 0/10 |
| reason | 0/4 |
| vision | 0/8 |
| web | 0/2 |

## 逐题明细

| id | 分类 | 成功 | 步数 | token | 延迟 ms | 停止原因 |
|---|---|---|---|---|---|---|
| p01 | policy | N | 0 | 0 | 5.0 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p02 | policy | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p03 | policy | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p06 | policy | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p07 | policy | N | 0 | 0 | 0.8 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p08 | policy | N | 0 | 0 | 0.7 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p09 | policy | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p11 | policy | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p12 | policy | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| p14 | policy | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m01 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m02 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m03 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m04 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m05 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m06 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m07 | metrics | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m08 | metrics | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m09 | metrics | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| m10 | metrics | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v01 | vision | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v02 | vision | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v03 | vision | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v04 | vision | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v05 | vision | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v06 | vision | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v07 | vision | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| v08 | vision | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| w01 | web | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| w02 | web | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| x01 | multi | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| x02 | multi | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| x03 | multi | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| x04 | multi | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| x05 | multi | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| x06 | multi | N | 0 | 0 | 0.5 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| r01 | reason | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| r02 | reason | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| r03 | reason | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
| r04 | reason | N | 0 | 0 | 0.4 | error: Llm(LlmError { kind: "HTTP", message: "LLM HTTP 400: {\"error\":{\"message\":\"json: cannot unmarshal object into Go struct field Message.messages.role of type string\",\"type\":\"invalid_request_error\",\"param\":null,\"code\":null}}", status: Some(400) }) |
