# 门 0 考试集

- 方法（借 psa / gosla / frontend-bench）：每例一个目录，
  `*.esa`（源）+ `golden.txt`（原生 erlc/erl 金样）+ `main.sla`（直译）
  + `expected.stdout`（= golden.txt）+ `README.md`（直译决策与改动登记）。
- 验收：`sa sla test` 的 @test 通过；build-exe 输出与 expected.stdout
  逐字节 cmp；不一致记 DIFF，不改规格迁就前端；表达不出记
  FAIL-TO-COMPILE + 精确缺口。
- 种子（探针三样本）：a_temp（模式匹配+递归）、b_actor（actor，
  见 sim/）、c_bits（位语法），在 /media/vdb/beacon-erlang-trial/。

| 例 | 覆盖 | 状态 |
|---|---|---|
| match_depth | 模式匹配深度（三层嵌套 + guard） | @test 过，CMP-OK |
| guard | guard 子句（is_integer + 比较 + 优先级） | @test 过，CMP-OK |
| list_ops | 列表（推导、求和、折叠、长度） | @test 过，CMP-OK |
| binary2 | 二进制（变长负载 + 半字节字段） | @test 过，CMP-OK |
| error_map | 错误处理映射（{ok, V} / {error, R} + try/catch） | @test 过，CMP-OK |

- 规模：新扩 5 例，全部通过；加探针 3 例共 8 例。
- 已知渲染口径：Erlang ~p 元组/列表逗号后无空格，SLA 格式串须照此写；
  f64 打印仍受 G1 所限（本集 stdout 一律避开 f64，f64 值走 @test 断言）。

- 扩展名（#24456，用户裁定）：esa 源文件一律用 `.esa`（与 gsa
  `.gsa`、tsa `.tsa`、psa `.psa` 统一）。2026-11-30 盘点：exam 8
  例、neg 17 例、g1 2 例共 27 个 `.erl` 已改 `.esa`；内容未变，
  仅扩展名变。注意：erlc / compile:file 只认 `.erl` 扩展名，
  直接编 `.esa` 会报 Unknown extension；重制原生金样时先把
  `.esa` 复制为同模块名的临时 `.erl` 再编，`golden.txt` 本身不动。
