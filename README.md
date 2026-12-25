# AgentOps-rs

把 Python 版多工具 Agent 运行时（[agentops-lite](https://github.com/keqingadd/agentops-lite)）用 Rust 重写，
并且只改一处结构：**同一个 step 里的多个工具调用，从串行改成并发**。

重写目标很克制——不改变答案质量，只改变执行方式，并让这件事可量化、可复现。

| 维度 | Python 版（agentops-lite） | Rust 版（本仓库） |
|---|---|---|
| 同 step 多工具调用 | 串行 `for` 循环同步 HTTP | `buffer_unordered` + 信号量限流 |
| 工具参数契约 | pydantic BaseModel | 手写 `Validator` trait（零依赖，错误信息可控） |
| 工具错误 | 异常 | 结构化错误信封（code / message / details），任何异常都不炸循环 |

## 实测结果

完整对照见 [reports/AB_对照报告_20261213.md](reports/AB_对照报告_20261213.md)。

**准确率**（40 题机械判定：实际调用工具集合与期望集合完全相等，且答案命中 `expect_any`）：

| planner | 成功率 | 平均步数 | 延迟 p50 |
|---|---|---|---|
| Python `rule` | 34/40 = 85.0% | 0.95 | 61.3 ms |
| Rust `rule` | **36/40 = 90.0%** | 1.15 | **40.5 ms** |

**并发**（12 次 `metrics_query`，并发度 4，3 轮）：

| 轮次 | Rust 串行 | Rust 并发 | 加速比 | Python 串行 |
|---|---|---|---|---|
| 1 | 483.9 ms | 153.6 ms | 3.15× | 493.8 ms |
| 2 | 452.3 ms | 146.6 ms | 3.09× | 459.2 ms |
| 3 | 527.9 ms | 153.3 ms | 3.44× | 458.9 ms |
| **均值** | **488.0 ms** | **151.2 ms** | **3.23×** | **470.6 ms** |

Rust 串行 488.0 ms vs Python 串行 470.6 ms，两者基本持平（差 3.7%）。
**加速完全来自「把同一步内的多工具调用改成并发」这一处架构改动，不是「Rust 更快」。**

### 哪些能比，哪些不能比

| 维度 | 能否直接比 | 原因 |
|---|---|---|
| 准确率（rule planner） | 能 | 规则 planner 不调模型，比的是路由 + 渲染逻辑 |
| 并发 / 延迟 | 能 | 同一套后端、同一份题库、同一台机器、同一次会话 |
| 准确率（llm planner） | 不能 | Python 基线用远端 `mimo-v2.6-flash`，Rust 用本地 `qwen3:14b`，模型不同 |
| token 成本 | 不能 | 同上，模型不同则 token 不可比 |

## 工具

四个工具接的都是真实服务，不是 mock：

| 工具 | 背后是什么 | 错误码 |
|---|---|---|
| `policy_search` | 校园政策 RAG 服务（[university-policy-rag](https://github.com/keqingadd/university-policy-rag)，FastAPI） | `TOOL_UNAVAILABLE` / `INDEX_NOT_READY` / `TOOL_HTTP_ERROR` |
| `metrics_query` | 电力负荷数据服务（[load-metrics-service](https://github.com/keqingadd/load-metrics-service)，SQLite + 鉴权 + 限流） | `TOOL_AUTH` / `TOOL_UNAVAILABLE` / `TOOL_HTTP_ERROR` |
| `defect_check` | 工业表面缺陷检测（[mvtec-defect-detection](https://github.com/keqingadd/mvtec-defect-detection)，ONNX） | `PATH_FORBIDDEN` / `FILE_NOT_FOUND` / `TOOL_UNAVAILABLE` |
| `web_fetch` | 网页抓取（禁私网 / 本地地址） | `FORBIDDEN_URL` / `TOOL_UNAVAILABLE` / `TOOL_HTTP_ERROR` |

工具声明是手写 `Validator` trait，校验失败把字段级错误回灌给模型自修。
统一的错误信封是 `{"code": ..., "message": ..., "details": {...}}`，运行时把它作为 tool 消息回灌，
并统计同一工具同一错误码的次数，连续两次就注入「不要再重试」的 system 提示。

## 护栏

与 Python 版一一对应，共 6 条：

| 护栏 | 默认值 | 作用 |
|---|---|---|
| 步数上限 | `AGENT_MAX_STEPS=6` | 防止模型无限调工具 |
| 工具调用上限 | `AGENT_MAX_TOOL_CALLS=8` | 按调用数计，单步可并行调多个工具 |
| token 预算 | `AGENT_MAX_TOKENS=60000` | 上下文成本可控 |
| 墙钟超时 | `AGENT_DEADLINE_S=120` | 对外接口不能被一个请求拖死 |
| 重复调用检测 | 同工具同参数第二次出现时注入 system 提示 | 实测有模型会原样重试同一问法 |
| 失败两次换思路 | 同工具同错误码 ≥2 次注入提示 | 服务挂了时不要死磕 |

## 跑起来

需要 Rust 1.75+（开发时用 1.100.1 GNU 工具链）。

```bash
cargo build --release

# 列出已注册工具
cargo run --release -- tools

# 跑一次问答（需要 .env 里配好 LLM 与三个依赖服务）
cargo run --release -- ask "国家助学金平均资助标准是多少"

# 评测：规则基线不调模型，不需要任何外部服务
cargo run --release -- eval --planner rule

# 并发 vs 串行跑分
cargo run --release -- bench --calls 12 --concurrency 4
```

配置全部走环境变量，代码里不出现任何密钥：

```bash
cp .env.example .env
```

| 变量 | 默认值 | 说明 |
|---|---|---|
| `LLM_BASE_URL` | `https://token-plan-cn.xiaomimimo.com/v1` | 任何 OpenAI 兼容端点 |
| `LLM_MODEL` | `mimo-v2.6-flash` | 模型名 |
| `LLM_API_KEY` | 空 | 留空则只能跑 rule planner |
| `POLICY_URL` | `http://127.0.0.1:8010` | 政策 RAG 服务 |
| `METRICS_URL` | `http://127.0.0.1:8011` | 负荷数据服务 |
| `METRICS_API_KEY` | `dev-key` | 数据服务鉴权 |
| `VISION_URL` | `http://127.0.0.1:8012/detect` | 缺陷检测服务 |
| `AGENT_MAX_CONCURRENCY` | `4` | 单步内同时执行的工具调用数 |

## 测试与 CI

```bash
cargo test                                  # 34 个单元测试
cargo clippy --all-targets -- -D warnings   # 0 warning
cargo fmt --check                           # 通过
```

34 个测试 = 判定口径 9 + 规则路由 11 + 工具契约 14，全部在 `tests/` 下，不在 `src/` 里
（Rust 的集成测试天然拿到 crate 的公开 API，跟 Python 版 `tests/` 目录是同一个道理）。

GitHub Actions 两个 job：`fmt + clippy`（格式与静态检查）和 `test`（单元测试）。

## 目录

```text
src/
  config.rs       环境变量配置
  error.rs        统一错误类型（工具错误 / LLM 错误）
  types.rs        消息、步骤、结果
  llm.rs          手写 OpenAI 兼容客户端（重试、错误分类）
  tools/
    base.rs       工具契约：schema、注册表、并发调用
    schema.rs     参数校验（手写 Validator trait）
    registry.rs   按配置装配工具
    policy.rs / metrics.rs / vision.rs / web.rs   四个真实工具
  agent/
    loop_.rs      ReAct 循环 + 6 条护栏 + 并发工具调用
    rule.rs       规则基线 planner（A/B 用）
    memory.rs     会话记忆（8 轮）
  trace.rs        span 树
  eval/runner.rs  题库加载、机械判定、报告渲染
tests/            34 个单元测试
reports/          A/B 对照报告与评测报告
```

## 已知局限

- 只跑过远端 `mimo-v2.6-flash` 与本地 `qwen3:14b` 两个模型，换模型需要重跑评测。
- LLM planner 的准确率与 token 成本和 Python 版不可比（模型不同）。
- 视觉工具委托给本地 HTTP 推理服务，本仓库不重复实现 ONNX 推理。
- 会话记忆只在进程内存，重启即失；多副本部署需要外部存储。
- trace 落本地 json，没有接 OpenTelemetry。
- 并发基准是 HTTP 等待占主导的场景，CPU 密集型任务的加速比会小于 3.2×。

## License

MIT
