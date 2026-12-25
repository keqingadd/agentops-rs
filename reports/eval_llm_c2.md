# 评测报告（llm planner）

- 题目数：20
- 成功：15（75.0%）
- 平均步数：1.35
- 平均 token：1940.2
- 延迟 p50：13684.51 ms
- 延迟 p95：29702.45 ms

## 分类结果

| 分类 | 成功/总数 |
|---|---|
| multi | 6/6 |
| reason | 2/4 |
| vision | 6/8 |
| web | 1/2 |

## 逐题明细

| id | 分类 | 成功 | 步数 | token | 延迟 ms | 停止原因 |
|---|---|---|---|---|---|---|
| v01 | vision | N | 1 | 1531 | 15005.2 | done |
| v02 | vision | Y | 1 | 1478 | 9865.4 | done |
| v03 | vision | Y | 1 | 1515 | 11772.6 | done |
| v04 | vision | Y | 1 | 1483 | 9383.2 | done |
| v05 | vision | Y | 1 | 1461 | 9013.0 | done |
| v06 | vision | Y | 1 | 1528 | 13459.0 | done |
| v07 | vision | N | 1 | 1375 | 6123.3 | done |
| v08 | vision | Y | 1 | 1442 | 7508.7 | done |
| w01 | web | N | 0 | 596 | 987.2 | done |
| w02 | web | Y | 2 | 2962 | 31467.4 | done |
| x01 | multi | Y | 2 | 2613 | 29609.6 | done |
| x02 | multi | Y | 2 | 2842 | 29271.6 | done |
| x03 | multi | Y | 2 | 2914 | 26476.1 | done |
| x04 | multi | Y | 2 | 2745 | 23767.7 | done |
| x05 | multi | Y | 2 | 2733 | 24344.1 | done |
| x06 | multi | Y | 2 | 2865 | 27822.5 | done |
| r01 | reason | Y | 2 | 1769 | 16328.7 | done |
| r02 | reason | Y | 1 | 1702 | 9930.3 | done |
| r03 | reason | N | 1 | 1480 | 9988.5 | done |
| r04 | reason | N | 1 | 1770 | 13910.0 | done |
