# RESULT-gate10.md — G10：L7 other_tag 回退误触发 → 响亮拒（#26524）

- 任务：muse #26524（2026-12-01 16:01:59 CST）：缺口清单顺序里的下一个未清簇就是 G10 范围（横评 5 个缺口是 G10 之后候选，撞到先跳过）；PLAN-gate10.md 写明簇名与范围再开工；自审收口，大节点报 muse；撞语言或底座裁定停下报 muse。PLAN-gate10.md 已落盘（提交 7d46ba7）。簇已定：**L7（other_tag 回退误触发 → 响亮拒）**，按 L1–L17 顺序的下一个未清簇（L1–L6、L8、L15 已清；L9–L14、L16、L17 待后续门）。16:01 巡查派的首个 G10 工被巡查超时掐断，只做了 L7 可达性探针（listrec 护栏拦住，未构造出实例）；主会话 16:07 补派。预期正例 48→49、负例 42→45。
- 总判：**G10 通过**（实现：正例 48/49——唯一失败 a_temp 是已知底座缺陷，不计入 G10 口径，见「自审」；负例 45/45；其余全绿）；**自审通过**（见末节「自审」，2026-12-01 16:3x CST）。
- 仓：/media/vdb/erlsa（本地 git，无远程）。

## L7：other_tag 回退误触发 → 响亮拒（清 L7）

- 旧形：`lower_local_call` 的 struct 分支（call.rs）对非元组字面量、非 Struct/Res 的实参发 `tag: other_tag` + 全零字段回退；某子句条件集非空、不含 Tag 条件、且在零值字段上全为真时，回退值会命中该子句而非 catch-all，静默错译。G4 备注原文：该形状若出现须响亮拒。前工探针复核结论成立：纯 list 双子句精确形即 listrec kind，不走 struct 回退，路径不对；L7 实例须经 struct 函数的无 tag 条件子句。
- fail-before 已验（探针 /home/ctyun/g10probe/，esa 当前二进制，2026-12-01 16:0x CST）：守卫变体 l7probe.esa（`describe({X,Y}) when X =:= 0 -> Y+1; describe({ok,V}) -> V+1; describe(_) -> 0.`，main 含 `describe(42)` 与 `describe([1,2])`）——exe 输出 `8/6/1/1`，原生金样 `8/6/0/0`；`describe(42)` 与 `describe([1,2])` 均错为 1；`sa sla test` panic 103。字面量变体 l7lit.esa（`describe(0) -> 0` 子句只查 `inp.f0 == 0`）——`describe(42)` 应得 9，回退值会命中得 0（函数体结构已验）。`[]` 变体在布局层已被响亮拒：4011 `type conflict List(I64, 0) vs TupleVal([Atom, I64])`。
- 修法（call.rs `check_fallback_safe` + esa-ast val.rs `Cond::zero_satisfied`，PLAN 设计原样落地）：在 `lower_local_call` 发 other_tag 回退之前，对被调函数每个子句做「回退不安全」判定，任一子句不安全即响亮拒 4011（`other_tag fallback for <fn>/<arity> would spuriously match tag-less clause <n> on zeroed fields`），不发零值 struct。判定规则：条件集 = pattern conds（`info.clause_conds[ci]`，infer 时 `derive_input_layout` 已为全部 struct 函数填好）+ 守卫存在性；条件集为空时末子句为 catch-all（安全）、非末子句为无条件匹配（不安全）；含 Tag 条件安全（tag=other_tag 永不等于真实 tag）；其余 pattern cond 按零值可满足性精确判定——Tag→假；LenEq(n,0)/LitEq(0)/LenGe(n≤0)/HeadEq(0)→真；LenEq(n>0)/LitEq(≠0)/AtomEq/HeadAtomEq→假；未知形保守按真；全部为真即不安全，任一为假即安全；**守卫一律保守按可满足处理，不逐条求值**（守卫的 SLA 语义与 Erlang 求值语义在 `=:=` 混合 int/float 等处有分歧，逐条求值可能漏判）。funref-only 函数跳过 infer（clause_conds 为空）：查不到子句信息时按不安全拒 4011——响亮拒，不是静默错译；实际中 funref-only 函数在捕获点内联、不经过 `lower_local_call` 回退。约束①：不许动 G4 match_depth classify(42) 依赖的 catch-all 静默回退路径语义——call.rs diff 核查：删除仅 import 行与 6 行注释，else 回退体一字未动；全量复跑 match_depth PASS。
- fail-after 已验（新二进制，2026-12-01 16:2x CST）：守卫变体、字面量变体均拒 4011（`[ERLSA-4011] other_tag fallback for describe/1 would spuriously match tag-less clause 1 on zeroed fields`，rc=2）；`[]` 变体仍布局层 4011 类型冲突（行为未变）。
- 考试例（新增 1 例）：tagless_guard——守卫变体，仅元组字面量调用点，`describe({0,7})` → 8、`describe({ok,5})` → 6；原生金样 `8`、`6`，两次跑逐字节一致。基线：已审阅的 Rust 期望输出（`esa/expected-rust/tagless_guard.sla`），分叉原因：冻结 Python 翻译器的解析器不能解析 `=:=` 守卫（同 clauses_guard），无法表达。生成文本已逐字节审过：第一子句只查 `inp.x == 0`（守卫，无 Tag 条件）、第二子句查 `inp.tag == 1`、末子句 return 0；调用点元组字面量结构直传（`{0,7}` → tag 2、`{ok,5}` → tag 1）。
- 负例（新增 3 例，均 4011）：neg_tagless_fallback（守卫变体 + `describe(42)`）、neg_tagless_literal（字面量变体 + `describe(42)`，覆盖 LitEq 零值判定）、neg_tagless_empty_list（`[]` 变体，布局层 4011 已有行为，锁定防回归）。登记进 `neg/EXPECTED.md`（含 Gate 10 注释）。
- 规模：val.rs 177→206（`Cond::zero_satisfied`，29 行纯函数）；call.rs 622→686（guard 调用 11 行 + helper 51 行 + 注释刷新，import 补 `FnInfo`）；cases.rs 360→374（G10 注册块）。每文件 ≤700 行，未拆文件。

## 收尾全量

- **esa-check exam 48/49**（48→48；tagless_guard PASS；唯一 FAIL 是 a_temp，已知底座缺陷，不计入 G10 口径，见「自审」）；**neg 45/45 按 EXPECTED.md 拒码**（+neg_tagless_fallback、neg_tagless_literal、neg_tagless_empty_list，均为 4011），`ALL 45 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**（warning 行数 0）；每文件 **≤700 行**（最大 actor_mb.rs 691、layout.rs 688、call.rs 686）；`sa sla test sim/actor_sim.sla`（r3base sa + SA_PLUGIN_DEV=1）：`test result: ok. 1 passed; 0 failed; 0 skipped`。日志：/home/ctyun/g10-fullcheck.log（2026-12-01 16:28 CST）、/home/ctyun/g10-selfreview.log（2026-12-01 16:32 CST）。
- G1 至 G9 无回退：收尾全量即完整复跑（48/49 + 45/45 含全部旧例；match_depth、clauses_guard、guard、tag_chain、dual_float、dual_guard_order 等 L6/L8 同族旧例均 PASS）。

## 语义分叉（与 Erlang 真语义的已知差异，写明）

- **守卫保守处理可能多拒**：带守卫的子句即使守卫在零值上必假（例如 `X =:= 1`，零值 X=0），也按可满足计——宁可响亮拒，不可静默错译。本门无多拒实例（三个负例的守卫在零值上均为真或无守卫）。
- **funref-only 被调函数若走回退路径**（实际不走，内联体不经过 `lower_local_call` 回退），因 clause_conds 为空无法证安全，按不安全拒 4011。单子句无条件函数是 catch-all 本身，走回退是正确语义，不拒。
- **HeadEq 浮点按 SLA 发射的 i64 截断判定**：`Cond::zero_satisfied` 对 `HeadEq(_, _, Value::Float(f))` 取 `(*f as i64) == 0`，与 structfn.rs 发射时的 `(*f as i64)` 截断逐字一致（例如 0.5 截为 0，判可满足）；不是 Erlang 的 `=:=` 语义，是对发射文本的忠实判定。
- **字面量变体的 path-[] 字段问题（范围外）**：顶层字面量模式产生 path 为 [] 的字段，元组字面量调用点经 build_struct 发非法 SLA（fail-before 时 l7lit 的 build-exe 另因 `f0: {1, 5}` 失败）；本门不碰 build_struct，留待后续门在布局层拒。neg_tagless_literal 的翻译在回退检查处先拒 4011，不触及该路径。

## 自审（2026-12-01 16:32 CST，muse #25996）

- 结论：**自审通过**。派单口径逐项实测复核如下（G10 自身交付物五项全绿；a_temp 的失败是已知底座缺陷，不计入 G10 口径，证据见 ① 末段）。
- ① 正例 48/49（应 49，差 1 例为已知底座缺陷）：esa-check 全量复测（日志 /home/ctyun/g10-selfreview.log，2026-12-01 16:32:49 CST）：48 条 PASS、1 FAIL；FAIL 仅 a_temp；PASS 计数 grep 得 48。复跑前已核对 /root 插件：`/root/.local/share/sa_plugins/installed/sla/current/libsla.so`，38298208 B，mtime 2026-12-01 12:02:53，未变（G8 自审时的回归版本）。a_temp 不计入 G10 口径的依据：① G8 裁定 #26273 已把该失败登记为底座缺陷（G1 插件/宿主代际不配对，esa 不修）；② 按 #26283 另有专人用 Kit 的 G1 sci 分支重编 sa 复跑，a_temp 已于 13:20:35、13:20:40 两次转绿，exe 输出 `[77.0,86.0,98.6,212.0]` 与原生金样逐字节一致，muse #26301 已确认该登记关闭——标准 esa-check 全量用的是 r3base 11-28 sa，故此处仍红是运行环境所致，不是 G10 回退。新增正例 tagless_guard PASS（基线逐字节一致、@test 过、stdout 与金样逐字节一致）。
- ② 负例 45/45：`ALL 45 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，rc=0；三新负例单项核实均 `REFUSED ERLSA-4011 (expected)`。
- ③ 裁定约束 ①（不动 catch-all 回退）：call.rs diff 核查——删除仅 `use esa_ast::{...}` import 行（补 FnInfo）与 6 行 G4 注释，else 回退体（`tag: other_tag` + 全零字段发射）一字未动；全量复跑 match_depth PASS（classify(42) 仍走 catch-all，diff vs Python baseline byte-identical）。
- ④ 完工证据齐：fail-before（l7probe exe `8/6/1/1` vs 金样 `8/6/0/0`，`sa sla test` panic 103；l7lit `describe(42)` 应 9 得 0）与 fail-after（两变体均拒 4011，rc=2）对照已留（探针 /home/ctyun/g10probe/）；正例 48/49（a_temp 底座缺陷除外即全绿）、负例 45/45 不变；每文件 ≤700 行（见 ⑤）。
- ⑤ 每文件 ≤700 行：全仓 .rs 数过，最大 actor_mb.rs 691、layout.rs 688、call.rs 686（622→686，+64）；超 700 行的文件 0 个。
- ⑥ `cargo build --offline` 零警告：warning 行数 0。
- 另：`sa sla test sim/actor_sim.sla`（r3base sa + SA_PLUGIN_DEV=1）：`test result: ok. 1 passed; 0 failed; 0 skipped`。sim 未动，全量复跑确认。
- 下一门未定义，不自行开工，等 muse 派单。
