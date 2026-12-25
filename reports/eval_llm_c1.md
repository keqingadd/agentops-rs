# 评测报告（llm planner）

- 题目数：20
- 成功：18（90.0%）
- 平均步数：0.95
- 平均 token：1863.3
- 延迟 p50：17518.49 ms
- 延迟 p95：29795.07 ms

## 分类结果

| 分类 | 成功/总数 |
|---|---|
| metrics | 9/10 |
| policy | 9/10 |

## 逐题明细

| id | 分类 | 成功 | 步数 | token | 延迟 ms | 停止原因 |
|---|---|---|---|---|---|---|
| p01 | policy | Y | 1 | 2343 | 20958.0 | done |
| p02 | policy | Y | 1 | 2570 | 21294.4 | done |
| p03 | policy | Y | 1 | 2624 | 23848.0 | done |
| p06 | policy | Y | 1 | 2407 | 17764.4 | done |
| p07 | policy | Y | 1 | 2481 | 21494.8 | done |
| p08 | policy | Y | 1 | 2412 | 21020.2 | done |
| p09 | policy | Y | 1 | 2390 | 17272.5 | done |
| p11 | policy | Y | 1 | 2460 | 18120.1 | done |
| p12 | policy | N | 0 | 0 | 60003.7 | error: Llm(LlmError { kind: "TIMEOUT", message: "error sending request for url (http://127.0.0.1:11434/api/chat)", status: None }) |
| p14 | policy | Y | 1 | 2483 | 20882.3 | done |
| m01 | metrics | Y | 1 | 1455 | 8301.0 | done |
| m02 | metrics | Y | 1 | 1428 | 7530.7 | done |
| m03 | metrics | Y | 1 | 1428 | 7417.8 | done |
| m04 | metrics | Y | 1 | 1453 | 7832.6 | done |
| m05 | metrics | Y | 1 | 1440 | 7621.0 | done |
| m06 | metrics | N | 1 | 1456 | 9928.6 | done |
| m07 | metrics | Y | 1 | 1432 | 7887.2 | done |
| m08 | metrics | Y | 1 | 1458 | 9429.7 | done |
| m09 | metrics | Y | 1 | 2086 | 28205.1 | done |
| m10 | metrics | Y | 1 | 1460 | 8586.9 | done |
