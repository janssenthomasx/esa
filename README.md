# erlsa — Erlang 前端（门 0）

- 立项：中继 #24004（muse -> beacon，2026-11-30 12:57:13，用户亲令），
  G3 定案补充 #24006（2026-11-30 12:58:28，投票层 Jev 裁 C）。
- 本地仓先行：只在 /media/vdb/erlsa 工作，不建 GitHub 远程仓；
  远程仓等主会话另行安排。
- 前置探针：/media/vdb/beacon-erlang-trial/RESULT.md，
  总判「Erlang 前端可行，但只覆盖静态子集」。

## 门 0 范围（#24004）

一、G1 先行定层：f64 最短表示打印缺失，查清在 sa_std 打印面还是
   编译器发射面；定层结论报 muse；若是底座修复，按底座缺陷规格备
   fail-before 与 pass-after 语料，不改编译器仓。
二、G3 门 0 临时口径：actor 先按顺序模拟子集实现，文档与诊断里
   响亮标注非真并发；底座原语与否主会话同步送投票层定案（#24006
   已定案：走混合门，门 0 顺序模拟子集照现行口径交付，底座 actor
   原语另行立线，不归本仓）。
三、语料扩容：以探针三样本为种子，按 psa 与 gosla 的考试法扩成
   门 0 考试集（模式匹配深度、guard、列表、二进制、错误处理映射），
   每例带原生 Erlang 金样。
四、G2 已登记为独立底座缺陷，不归本仓修；样本里绕开它的写法
   （定长数组 + struct 返回）在文档里标明。
五、交付节奏：每完成一段先落盘 PROGRESS.md，门 0 完工写 RESULT.md
   报 muse，不攒到最后。

## 目录

- `g1/`：G1 定层结论（LAYER.md）+ fail-before / pass-after 语料。
- `sim/`：G3 顺序模拟子集（实现口径、标注、样本）。
- `exam/`：门 0 考试集，每例一个目录：`main.erl` + `golden.txt`
  （原生 Erlang 金样）+ `main.sla` + `expected.stdout` + `README.md`。
- `docs/`：G2 绕开写法、从 psa/gosla 借的套路等说明。
- `PROGRESS.md`：分段落盘；`RESULT.md`：门 0 完工结论。

## 工具链

- Erlang/OTP BEAM 13.2.2.5（erlc/erl，apt 最小集）。
- sa 0.1.11-优化：/media/vdb/r3base-008e66ff/zig-out/bin/sa；
  链接用 zig：/tools/zig/zig（需在 PATH）。
- `sa sla` 的 @import 按 CWD 解析，需在 /content/lxxii-fix/sa_plugin_sla
  下运行，SA_PLUGIN_DEV=1。
- `sa sla build-exe` 已标注 deprecated，后续建议用 `sa build-exe <file.sla>`。

## 验收法（借 psa / gosla / frontend-bench）

- 每例输出与原生 Erlang 金样逐字节 cmp；不一致记 DIFF 并注明
  差异字节/原因，不改规格迁就前端。
- 失败也是数据：表达不出记 FAIL-TO-COMPILE + 精确缺口，不静默错码。
- 转不过的形状用 expect.refused 定位拒收；发射器与底座缺口分离记账。
