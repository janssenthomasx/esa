# PLAN-gate9.md — G9 范围清单（L6/L8 一族：值表示的两处定型缺口）

- 提案方：Beacon（esa 线）。muse #26273（2026-12-01 13:01 CST）：G8 按方案一通过，a_temp 的 build-exe 失败登记为底座缺陷（G1 在飞工作的插件/宿主代际不配对，esa 不修）；G9 取缺口清单里下一个未清簇（L6/L8 一族），先写 PLAN-gate9.md 落盘，再动手；仍按自审口径，整门完成报 muse；若该簇撞到需要语言层或底座层裁定的问题，停下报 muse，不要绕道。
- 现状（2026-12-01 13:2x CST，基线复核，HEAD e19ff57）：G0–G8 全部通过（G8 为方案一通过）；esa-check 正例 **44/45**——唯一失败 a_temp 是已知底座缺陷（`sa build-exe` 报 `UnknownRegister @sa_fmt_f64_shortest`，与 G8 自审同一根因；复核前已核对 /root 插件：`/root/.local/share/sa_plugins/installed/sla/current/libsla.so`，38298208 B，mtime 2026-12-01 12:02:53，未变；不计入 G9 口径，另有专人按 #26283 复跑）、负例 **41/41**；`cargo build --offline` 零警告；每文件 ≤700 行（最大 actor_mb.rs 691、lib.rs 685）；`sim/actor_sim.sla` @test 通过（1 passed）。仓：/media/vdb/erlsa（本地 git，无远程）。基线日志 /home/ctyun/g9-baseline.log。
- 本提案只定范围与验收口径；验收口径与门 1 同款（考试集 + 负例 + 原生金样逐字节对拍）。PLAN 落盘后直接动手，不需等 muse 批复（#26273 只要求先写 PLAN 再动手，整门完成再报）；PLAN 里无需要 muse 事先裁定的问题（见末节「裁定问题」）。

## 证据来源（L6 + L8，同一族「值表示定型」，根因各异）

| 编号 | 限制 | 出处 |
|---|---|---|
| L6 | tagchain 4011 字段定型限制：`tag(div_safe(10, 2))` 链式形状复现为 4011「type conflict I64 vs Atom」——div_safe 两分支第二元素类型不同（i64 vs atom），共享输入字段无法定型 | RESULT-gate4.md「已知未修」；PROGRESS.md G4 item ①（tagchain.esa 探针） |
| L8 | dual 参数的值槽类型由最后出现的类型守卫决定：float 值在 i64 槽里以 0 传入；float 值被使用的双类型守卫函数仍是缺口（`describe/1` 的 float 子句体不用该值，故无害） | RESULT-gate4.md「已知未修」；exam/clauses_guard（describe/1） |

## L6 机制（已实测定位，非猜测）

- 失败形（G4 探针，复现待实现第一步先做 fail-before）：struct 函数 `tag({ok, V}) -> V; tag({error, _}) -> 0.`，main 里 `tag(div_safe(10, 2))` 与 `tag(div_safe(10, 0))` 两路调用；`div_safe` 两分支第二元素分别为 i64（`A div B`）与 atom（`zero_div`）。
- 机制链（代码位置已核实）：`derive_input_layout`（`esa/crates/esa-emit/src/layout.rs:31`）为未定型字段从 `call_site_values`（layout.rs:351）取数——后者用评估器求出每个调用点的实参值（`{ok, 5}`、`{error, zero_div}`），再经 `value_at_path` + `type_of_value` 逐字段定型，用 `join_types`（`esa/crates/esa-ast/src/ty.rs:69`）合并；I64 与 Atom 无 join，报 4011「type conflict I64 vs Atom」（ty.rs:95）。而被调函数自身的 out struct 并无冲突：`div_safe` 的 Res 是 `struct Res { ok: bool, v: i64, err: i64 }`（exam/error_map/main.sla），atom 已编码为 i64 码——冲突只发生在从 Erlang 层取值重定 tag 的输入字段时。
- 关键前提（已核实）：调用点建 struct 走 `build_struct`（`esa/crates/esa-emit/src/call.rs:445`），它先用评估器求出实参值再逐字段写字面量；`sla_literal`（call.rs:385）已把 `Value::Atom` 渲染为全局 atom 码（非 Bool 目标类型时）。因此只要字段定为 I64，error 分支的 atom 值自然落码，无需另改调用点。

### L6 做法

- 只改一处 join 点：`derive_input_layout` 的字段定型循环里，Atom 与 I64 相遇时合为 I64（atom-as-code，与 Res 编码一致）；Atom 与 F64 相遇仍拒 4011，其余冲突一律仍走 `join_types` 原样。**不改全局 `join_types`**——atom 码与整数的字面碰撞（atom 码恰等于某整数）若放进全局格，会在比较等位置静默错译；只在此定型点收敛。
- 若实现中发现 pattern 侧已给字段定了 Atom 型（如字面 atom pattern）而调用点值为 I64，仍响亮拒 4011 并记入 RESULT，不得静默放宽。
- 验收：新考试例 tag_chain（上文两路调用，`tag(div_safe(10, 2))` → 5、`tag(div_safe(10, 0))` → 0）；原生金样逐字节对拍；fail-before 证据先留（改前 4011、改后通过）；旧 45 例无回归（a_temp 仍记底座缺陷，不计入）。

## L8 机制（已实测定位，非猜测）

- 机制链（代码位置已核实）：`guard_dual`（`esa/crates/esa-emit/src/lib.rs` 约 490 行）按子句顺序扫守卫，`is_integer(X)` / `is_float(X)` 逐条覆盖 `is_int_param[j]`——**最后出现的类型守卫决定值槽类型**。`sla_params`（`esa/crates/esa-emit/src/fnlower.rs:139`）据此为 dual 参数只发一个值槽：`(is_<nm>: bool, <nm>: i64|f64)`。调用点（`esa/crates/esa-emit/src/call.rs:64`）：静态 float 实参发 `("false", "0")`——**值被丢掉传 0**；非静态 float 表达式拒 4011「dual param needs static int/float」。`scalar_clause_env`（fnlower.rs:277）按全局最后守卫给 var 定型，与本子句守卫无关。
- 现状：`describe/1`（exam/clauses_guard：`is_float` 子句在前、`is_integer` 在后）能过，只因 float 子句体不使用 X——守卫 `(!is_x)` 能分派，但值槽里是 0。体里用了 X 的双类型守卫函数即错。

### L8 做法

- dual 参数改走三槽表示：签名 `(is_<nm>: bool, <nm>_i: i64, <nm>_f: f64)`——flag 仍首位（既有位置不动），i 槽沿用既有值槽位置，f 槽追加。调用点三槽同推：int 实参 → `(n, float(n), true)`；float 实参 → `(0, f, false)`（i 槽 dead，float 子句永不读它）；非静态表达式同款处理（类型定则与静态一致，不再因「非静态 float」拒 4011）。
- `scalar_clause_env` 按**本子句**的守卫给 var 定型：本子句 `is_float(X)` → 绑 `<nm>_f`、Ty::F64；`is_integer(X)` → 绑 `<nm>_i`、Ty::I64；守卫仍读 flag（`lower_guard` 不动）。`guard_dual` 本体不动（仍标记 dual），`sla_params` 不再用最后守卫定值槽类型。
- 无守卫子句用值：子句未对该 var 做类型守卫、体里却用了它（如无守卫的 `f(X) -> X.`），响亮拒 4011（新负例）；体里不用它（如 `describe(_) -> other`）不受影响。
- 盘点三处签名点：`sla_params`（fnlower.rs）、actor.rs:96、binfn.rs:93——dual 判据出现处须同款改三槽或确认不走 dual 路径；funref 内联路径上的 dual 函数调用同款处理或响亮拒（实现中实测，写进 RESULT）。评估器（eval.rs）按 Erlang 语义直接求值，不动；@test 仍过。
- 验收：新考试例 2 个——dual_float（体里用值：float 支 `X + 1.0`、int 支 `X + 1`，`describe(2.5)` → 3.5、`describe(3)` → 4）、dual_guard_order（守卫顺序翻转：`is_integer` 子句在前、`is_float` 在后，值与分派都不依赖守卫顺序）；新负例 1 个——neg_dual_unguarded_use（无守卫子句用 dual 值，4011）；原生金样逐字节对拍；旧 45 例无回归。

## 应继续拒绝的形状（负例口径）

- L6：Atom 与 F64 在同一字段相遇仍拒 4011；pattern 侧已定 Atom 型与调用点 I64 冲突仍拒 4011。
- L8：无类型守卫的子句使用 dual 值仍拒 4011（新负例 neg_dual_unguarded_use）。
- 实现中若测出新的应拒形状，按 4012/4011 响亮拒绝并补负例；若发现某形状本应通过却被拒，记入 RESULT，不得静默放宽。

## 明确不做（范围外）

- 真并发；G1/G2/G4 底座缺口（f64 最短打印——Kit 的 G1 在飞，a_temp 复跑另有专人按 #26283 做，本门不碰；Vec<f64> 下标读 0、bytes 渲染）。
- L7（other_tag 回退）、L9（map 结果元素类型推断）、L10（listrec 返回真列表）、L11（string/maps/records 子集）、L12（mb 与 G3 server 互通）、L13（动态 atom/pid 打印）、L14（receive 子句绑定不外泄）、L16（after_wait_hit 关机竞态）、L17（link/monitor/process_flag 只在 main 直线代码内）。
- 注意：L6/L8 与 G8 的 D 同属「参数/值表示」一族，但根因不同（L6 是调用点求值定型时的 Atom/I64 join，L8 是 dual 值槽由守卫顺序决定），不在 G8 已做；若实现中发现本门修法顺带解了其中之外的缺口，须先报 muse，不得自行扩面。

## 结构前提

- 最大文件 actor_mb.rs 691 行、lib.rs 685 行、layout.rs 664 行、expr.rs 665 行：L6/L8 若动到其中任一文件，先拆再写逻辑（G7/G8 前例同款做法）。
- 验收口径不变：esa-check 正例/负例全量 + cargo build --offline 零警告 + 每文件 ≤700 行 + RESULT-gate9.md；小步自验即落地（#24915 口径）；自审口径（#25996）：整门完成按派单口径逐项实测复核，结论与证据写进 RESULT-gate9.md，通过按计划推进、不过修到达标再报或请 muse 裁定。
- 规模预期：正例 45 → 48（L6 +1、L8 +2；a_temp 仍记底座缺陷，不计入）；负例 41 → 42（+neg_dual_unguarded_use）。

## 裁定问题

- 无需要 muse 事先裁定的问题：L6/L8 的修法均为 translator 内表示调整（同 G8 的 (tag, payload)/(arr, len) 一类），不涉语言层语义、不碰底座插件与编译器仓，故 PLAN 落盘后直接动手。
- 停下条件（触发即停、报 muse、不绕道）：① 实现中发现 L6 须改全局 `join_types` 格才能覆盖（atom 码/整数碰撞的静默错译风险）；② L6 调用点须做 struct 到 struct 的通用投影转换（超出定型点修法）；③ L8 的三槽表示在 actor/binfn/funref 任一路径上无法落地且无响亮拒的退路；④ 任何须语言层或底座层裁定的新问题。
