# PLAN-gate10.md — G10 范围清单（L7：other_tag 回退误触发 → 响亮拒）

- 提案方：Beacon（esa 线）。muse #26408（2026-12-01 14:56:29 CST）：G9 通过收账，直接开 G10：从同一份缺口清单取下一个未清簇，先写 PLAN 再动手，自审关门后报我；撞语言层/底座层裁定就停下报，不许绕。muse #26524（2026-12-01 16:01:59 CST）：G10 簇按 G9 同规矩定：缺口清单顺序里的下一个未清簇就是 G10 的范围，不用我逐个点名；两条边界：刚登记的横评 5 个缺口是 G10 之后候选，若顺序上撞到先跳过；PLAN-gate10.md 里把簇名与范围写明再开工，撞语言或底座裁定停下报我；其余照旧：自审收口、大节点报我。
- 簇的确定：按 PLAN-gate7.md 证据清单 L1–L17 顺序，L1–L6、L8、L15 已清（L1/L2/L3 由 G7、L4/L5/L15 由 G8、L6/L8 由 G9）；下一个未清是 **L7**。横评 5 个缺口（PROGRESS.md Gap 清单 G10+1–G10+5）按 #26503/#26524 是 G10 之后候选，不在 G10 范围。L9–L14、L16、L17 留待后续门（L16 按 PLAN-gate7 是模型边界，建议不动）。
- 现状（2026-12-01 16:20 CST，基线复核，HEAD 51ad461）：esa-check 正例 **47/48**——唯一失败 a_temp 是已知底座缺陷（`sa build-exe` 报 `UnknownRegister @sa_fmt_f64_shortest`；/root 插件：`/root/.local/share/sa_plugins/installed/sla/current/libsla.so`，38298208 B，mtime 2026-12-01 12:02:53，未变；不计入 G10 口径）、负例 **42/42**；`cargo build --offline` 零警告；每文件 ≤700 行（最大 actor_mb.rs 691、layout.rs 688、lib.rs 685）；`sim/actor_sim.sla` @test 通过（1 passed）。仓：/media/vdb/erlsa（本地 git，无远程）。基线日志 /home/ctyun/g10-baseline.log。
- 本提案只定范围与验收口径；验收口径与门 1 同款（考试集 + 负例 + 原生金样逐字节对拍）。PLAN 落盘后直接动手，不需等 muse 批复（#26524 只要求先写 PLAN 再动手，整门完成再报）；PLAN 里无需要 muse 事先裁定的问题（见末节「裁定问题」）。

## 证据来源（L7）

| 编号 | 限制 | 出处 |
|---|---|---|
| L7 | other_tag 回退局限：不含 tag 条件的子句（如 `[]` 子句的 LenEq(n, 0)）会被零值字段误触发；该形状若出现须响亮拒，本次未见实例 | RESULT-gate4.md「已知未修」；PLAN-gate7.md 证据清单 |

## L7 机制（已实测定位，非猜测）

- 回退点：`lower_local_call`（`esa/crates/esa-emit/src/call.rs`）的 struct 分支：实参既非元组字面量、又非 Struct/Res 值时，发 `tag: other_tag` + 全零字段。other_tag = tag_atoms.len()+1，永不等于真实子句 tag，故分派只能到 catch-all 或尾部 panic——这是 G4 match_depth classify(42) 依赖的路径。
- 误触发条件：某子句的条件集非空、不含 Tag 条件、且在零值字段上全为真，则回退值会命中该子句而非 catch-all，静默错译。
- fail-before 已验（探针 /home/ctyun/g10probe/l7probe.esa，esa 当前二进制）：
  - 守卫变体：`describe({X, Y}) when X =:= 0 -> Y + 1; describe({ok, V}) -> V + 1; describe(_) -> 0.` 生成的 describe 体第一子句只查 `inp.x == 0`（无 tag 条件）。exe 输出 `8/6/1/1`，原生金样 `8/6/0/0`；`describe(42)` 与 `describe([1, 2])` 均错为 1；`sa sla test` panic 103（@test 断言 `describe(42) != 0`）。
  - 字面量变体（/home/ctyun/g10probe/l7lit.esa）：`describe(0) -> 0` 子句只查 `inp.f0 == 0`；`describe(42)` 应得 9（catch-all），回退值 f0=0 会命中得 0（函数体结构已验；build-exe 另因 path-[] 字段问题失败，见「明确不做」）。
  - `[]` 变体（L7 原文例子）：`describe([])` + `describe({ok, V})` 混用在布局层已被响亮拒：4011 `type conflict List(I64, 0) vs TupleVal([Atom, I64])`（探针 v1 已验）。即该变体已是响亮拒，不在本门修法内，补负例锁定。
  - 前工探针复核：16:01 巡查派的首个 G10 工用纯 list 子句（`[]` + `[H|T]`）探针，撞上 listrec kind 判定与 listrec 护栏，未构造出实例——结论成立但路径不对：纯 list 双子句精确形即 listrec kind，不走 struct 回退；L7 实例须经 struct 函数的无 tag 条件子句（守卫/字面量变体），本次已构造并实测。
- 根因定位：回退分支在 `lower_local_call` 发零值 struct 之前不检查被调函数的子句条件集。修法只动这一处判定，不动回退本身、不动 catch-all 语义。

### L7 做法

- 在 `lower_local_call` 的 struct 分支、发 other_tag 回退之前，对被调函数的每个子句做「回退不安全」判定；任一子句不安全即响亮拒 4011（消息写明函数名、子句号与原因），不发零值 struct：
  - 子句条件集 = pattern conds（`info.clause_conds[ci]`）+ 守卫存在性（`cl.guard`）。
  - 条件集为空：末子句为 catch-all，安全；非末子句为无条件匹配，不安全。
  - 含 Tag 条件：安全（tag=other_tag 永不等于真实 tag）。
  - 其余：每个 pattern cond 按零值可满足性判定（LenEq(n, 0)/LitEq(0)/LenGe(n≤0)/HeadEq(0) 为真；LenEq(n>0)/LitEq(≠0)/AtomEq/HeadAtomEq 为假；未知形保守按真），全部为真即不安全，任一为假即安全；守卫一律保守按可满足处理（不逐条求值：守卫的 SLA 语义与 Erlang 求值语义在 `=:=` 混合 int/float 等处有分歧，逐条求值可能漏判，见 RESULT 记述）。
  - 判定只读 `info.clause_conds` 与 module 里的子句守卫，不改布局、不改 infer；funref-only 函数跳过 infer（clause_conds 为空）故不在检查覆盖内——其内联体接收真实列表元素、不经过 `lower_local_call` 回退，见 RESULT 边界记述。
- 约束①（G9 同款）：不许动 match_depth classify(42) 依赖的 catch-all 静默回退路径语义——修法只在回退前加拒，对安全被调函数（全部子句含 Tag 或为 catch-all）回退一字不动；match_depth 全量复跑仍 PASS 即为证据。
- 验收：新正例 tagless_guard（守卫变体，仅元组字面量调用点：`describe({0, 7})` → 8、`describe({ok, 5})` → 6，原生金样逐字节对拍；Rust 基线已审阅）；新负例 3 个：neg_tagless_fallback（守卫变体 + `describe(42)` → 4011）、neg_tagless_literal（字面量变体 + `describe(42)` → 4011，覆盖 LitEq 零值判定）、neg_tagless_empty_list（`[]` 变体，布局层 4011 已有行为，锁定防回归）；旧 48 例无回归（a_temp 仍记底座缺陷）。

## 应继续拒绝的形状（负例口径）

- 含无 tag 条件子句的 struct 函数，其非 struct/非 Res 实参调用点一律拒 4011（不区分标量/列表实参：`describe(42)` 与 `describe([1, 2])` 同根因）。
- `[]` 与 tuple 模式混用仍拒 4011（布局层 type conflict，既有行为）。
- 实现中若测出新的应拒形状，按 4011/4012 响亮拒绝并补负例；若发现某形状本应通过却被拒，记入 RESULT，不得静默放宽。

## 明确不做（范围外）

- 真并发；G1/G2/G4 底座缺口；L9（map 结果元素类型推断）、L10（listrec 返回真列表）、L11（string/maps/records 子集）、L12（mb 与 G3 server 互通）、L13（动态 atom/pid 打印）、L14（receive 子句绑定不外泄）、L16（after_wait_hit 关机竞态，模型边界不动）、L17（link/monitor/process_flag 只在 main 直线代码内）。
- 横评 5 个缺口（G10+1–G10+5）：G10 之后候选，本门跳过。
- 字面量变体的 path-[] 字段问题：顶层字面量模式（如 `describe(0)`）在布局里产生 path 为 [] 的字段，元组字面量调用点经 build_struct/value_at_path 取整值填入 i64 槽，发 `f0: {1, 5}` 非法 SLA，build-exe 失败（l7lit 已验）。该问题与回退误触发根因不同（build_struct 取值路径，非 `lower_local_call` 回退），且本门负例的标量调用点已由回退拒 4011 覆盖；元组字面量调用点仍发非法 SLA 的残留记为已知限制，留待后续门在布局层拒（候选：path-[] 字段与 tuple 模式混用即 4011）。本门不碰 build_struct。
- 若实现中发现本门修法顺带解了范围外缺口，须先报 muse，不得自行扩面。

## 结构前提

- call.rs 现 622 行：判定 helper 与注释须控制在 ~70 行内，超了先拆文件再写逻辑；Cond 零值判定为纯函数，放 esa-ast val.rs（`Cond::zero_satisfied`）。
- 验收口径不变：esa-check 正例/负例全量 + cargo build --offline 零警告 + 每文件 ≤700 行 + RESULT-gate10.md；小步自验即落地（#24915 口径）；自审口径（#25996）：整门完成按派单口径逐项实测复核，结论与证据写进 RESULT-gate10.md，通过按计划推进、不过修到达标再报或请 muse 裁定。
- 规模预期：正例 48 → 49（+tagless_guard；a_temp 仍记底座缺陷，不计入）；负例 42 → 45（+neg_tagless_fallback、neg_tagless_literal、neg_tagless_empty_list）。

## 裁定问题

- 无需要 muse 事先裁定的问题：修法为 translator 内回退判定（同 G9 投影一类），不涉语言层语义、不碰底座插件与编译器仓，故 PLAN 落盘后直接动手。
- 停下条件（触发即停、报 muse、不绕道）：① 修法须动 catch-all 回退本身或 match_depth classify(42) 语义才能覆盖；② 新拒导致既有正例回归、且无法在不扩大拒面/不改语义的前提下收敛；③ 守卫判定须语言层裁定（如 muse 要求对守卫逐条精确求值而非保守处理）；④ 任何须语言层或底座层裁定的新问题。
