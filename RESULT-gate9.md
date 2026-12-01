# RESULT-gate9.md — G9：值表示定型（L6 tagchain + L8 dual 参数值槽，#26273）

- 任务：muse #26273（2026-12-01 13:01 CST）：取缺口清单下一个未清簇（L6/L8 一族），先写 PLAN-gate9.md 落盘再动手；自审口径，整门完成报 muse；撞到需语言/底座裁定的问题停下报 muse；/root 装机插件是全线共享单例，复跑前须核 mtime/大小。PLAN-gate9.md 已落盘（提交 a73c0a8）。预期正例 45→48（L6 +1、L8 +2）、负例 41→42（+neg_dual_unguarded_use）。
- 总判：**G9 通过**（实现：正例 47/48——唯一失败 a_temp 是已知底座缺陷，不计入 G9 口径，见「自审」；负例 42/42；其余全绿）；**自审通过**（见末节「自审」，2026-12-01 14:5x CST）。
- 仓：/media/vdb/erlsa（本地 git，无远程）。

## L8：dual 参数三槽表示（清 L8）

- 旧形：`describe/1`（exam/clauses_guard）的 dual 参数签名单槽，类型取最后出现的守卫——`is_float` 子句在前、`is_integer` 在后，值槽定为 i64；调用点静态 float 值丢为 0（`describe(2.5)` 传 `(false, 0)`，float 子句体不用 X 故无害）；体里用了 X 的双类型守卫函数即错。fail-before 已验：dual_float 旧二进制 @test panic 101；dual_guard_order 旧二进制类型检查报错。
- 表示：签名 `(is_<nm>: bool, <nm>_i: i64, <nm>_f: f64)`（flag 仍首位、i 槽沿用既有值槽位置、f 槽追加）。三处签名点同款改：`sla_params`（fnlower.rs）、`actor.rs` 内联签名（actor.rs:96）、`lower_local_call` 的 dual 分支（call.rs：静态 int → `(true, n, float(n))`、静态 float → `(false, 0, f)`，非静态 int/float 表达式同理——`(code as f64)` / 原值直传，其余类型响亮拒 4011）。`scalar_clause_env`（fnlower.rs）按**本子句**的类型守卫绑值槽：新增 `clause_dual_kind`（扫本子句 guard 的 `is_integer(var)` / `is_float(var)`）——`is_float` 绑 `<nm>_f`、Ty::F64，`is_integer` 绑 `<nm>_i`、Ty::I64；无类型守卫的子句不绑定，体内用该变量即由既有「unbound variable」4011 拒。`guard_dual` 本体不动（仍标记 dual）。`binfn.rs:93` 的签名点已核：不走 dual 路径，无需改；funref 内联路径上的 dual 函数调用走同一 `lower_local_call` 分支，同款处理（全量复跑 fun_capture PASS）。
- 考试例（新增 2 例）：dual_float——`describe(2.5)` → 3.5（`X + 1.0`）、`describe(3)` → 4（`X + 1`），原生金样 `true`、`true`（两路 `==` 断言；float 值判读靠 @test 裸调用，main 的 `==` 打印翻译时被静态折叠，只做对拍）；dual_guard_order——同一函数、守卫顺序调换（`is_integer` 在前、`is_float` 在后），值与分派都不依赖守卫顺序，同金样。基线：已审阅的 Rust 期望输出（`esa/expected-rust/{dual_float,dual_guard_order}.sla`），分叉原因：冻结 Python 翻译器仍发旧单槽形（float 值丢 0），无法表达。生成文本已逐字节审过：float 分支读 `_f`、int 分支读 `_i`、调用点 `describe(false, 0, 2.5)`。
- 负例（新增 1 例）：neg_dual_unguarded_use——第三子句 `describe(X) -> X.` 无守卫却用 X，拒 4011。登记进 `neg/EXPECTED.md`。
- 基线重生成（已逐字节审阅，分叉仅为三槽表示）：guard 由 Python 基线改走 Rust 基线（`esa/expected-rust/guard.sla` 新增）；clauses_guard 的 Rust 基线重生成（签名 1 行、调用点 2 行、@test 2 行：`describe(false, 0, 2.5)` / `describe(true, 3, 3.0)`）。

## L6：tagchain 字段定型 + Res→TagIn 投影（清 L6）

- 旧形（两段）：① 翻译拒 4011「type conflict I64 vs Atom」——`div_safe` 两分支第二元素类型不同（i64 vs atom），共享输入字段无法定型（fail-before 已验：旧二进制 `tag_chain FAIL [ERLSA-4011] type conflict I64 vs Atom`）；② 定型点修后链式例仍不通——`tag(div_safe(10, 2))` 的结果是 Res 结构体值，`tag/1` 无子句命中而 panic 500（fail-before 已验：`sa test` panic 500、exe rc=116，日志 /home/ctyun/g9-tagchain-failbefore.log）。
- 定型点修法：`derive_input_layout` 的调用点值回填 join 处新增 `join_field_types`（layout.rs）：Atom 与 I64 合为 I64（atom 落码，与 Res 编码一致）；Atom 与 F64 仍拒 4011；全局 `join_types` 一字不动（atom 码与整数的字面碰撞若放进全局格，会在比较等位置静默错译）。修后翻译不再报 4011。
- 链式例触发 PLAN 停下条件 ②，已停下报 muse（中继 #26353，2026-12-01 14:02 CST），未绕道、未改例形、未把坏基线落盘。muse 裁定选 A（#26374，14:26 CST）：批准 G9 内做 Res 到 TagIn 的投影转换（tag 按 atom 名取 Res.ok/err、字段按名映射）；B（tag_chain 降级为元组字面量调用点）是降语料掩盖能力缺口，不取；C（L6 链式顺延）不取，L6 本门内收干净。约束①：不许动 G4 match_depth classify(42) 依赖的 catch-all 静默回退路径语义；约束②：完工证据要齐（fail-before 与 fail-after 对照、正例回到全绿、负例 42/42 不变、每文件 ≤700 行）。
- 投影实现（`lower_local_call` 的 struct 分支，call.rs `project_res_to_tag_in`）：根因定位——`div_safe` 的返回类型是 `Ty::Res`（不是 `Ty::Struct`），struct 分支里 `matches!(v.ty, Ty::Struct(_))` 为假，落进 other_tag 回退分支（`tag: other_tag`（3）+ 全零字段）。此处曾误记为 `build_struct` 的回退，实测定位后纠正：`build_struct` 只处理元组字面量，调用点回退在 `lower_local_call`（exam/README.md G9 节已纠正此记述）。做法：Res 值先 spill 到 temp（`let tN = div_safe(10, 2);`，避免调用求值两次）；tag temp 初值取 error 码，`if tmp.ok { tag = ok 码; };`（码取被调函数的 `input_atom_code`：ok→1、error→2；表中无的 atom 落 other 码，无子句可命中——被调函数没有该分支时的正确语义）；其余目标字段按名映射（`v <- tmp.v`）；目标字段无同名 Res 字段或类型不匹配响亮拒 4011。other_tag 回退分支一字未动（call.rs diff 核查：L6 只加了 `else if v.ty == Ty::Res` 分支，else 体无改动；仅有的两行删除都是 L8 的），match_depth 的 classify(42) 仍走它（全量复跑 match_depth PASS）。
- 考试例（新增 1 例）：tag_chain——`tag(div_safe(10, 2))` → 5、`tag(div_safe(10, 0))` → 0；原生金样 `5`、`0`，两次跑逐字节一致。fail-after 已验：`tag_chain PASS — diff vs Rust expected output byte-identical; @test ok, stdout byte-identical to golden`。基线：已审阅的 Rust 期望输出（`esa/expected-rust/tag_chain.sla`），分叉原因：冻结 Python 翻译器对 tagchain 形拒 4011，无法表达。生成文本已逐字节审过：投影仅改 main 与 @test 的两处调用点（各 1 个 spill temp + 1 个 tag temp + 1 条 if），其余（Res/TagIn 结构、div_safe、tag 体）与修前逐字节一致。

## 收尾全量

- **esa-check exam 47/48**（45→47；tag_chain、dual_float、dual_guard_order 均 PASS；唯一 FAIL 是 a_temp，已知底座缺陷，不计入 G9 口径，见「自审」）；**neg 42/42 按 EXPECTED.md 拒码**（+neg_dual_unguarded_use 4011），`ALL 42 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**（warning 行数 0）；每文件 **≤700 行**（最大 actor_mb.rs 691、layout.rs 688、lib.rs 685；call.rs 531→622）；`sa sla test sim/actor_sim.sla`（r3base sa + SA_PLUGIN_DEV=1）：`[PASS] sim mailbox v2`，ok 1 passed。日志：/home/ctyun/g9-projection-exam.log（2026-12-01 14:45–14:5x CST）。
- G1 至 G8 无回退：收尾全量即完整复跑（47/48 + 42/42 含全部旧例；match_depth、clauses_guard、guard、tag_nested、tag_two 等 L6/L8 同族旧例均 PASS）。

## 语义分叉（与 Erlang 真语义的已知差异，写明）

- **Res 投影的 error payload**：投影按名映射，`v <- tmp.v`；error 分支里 Res.v 为 0（Res 编码约定：error 支 `v: 0, err: <atom 码>`），error 的 atom payload 在 `tmp.err`。本门例的 error 子句 `{error, _}` 不读 payload，无影响；若某被调函数的 error 子句要读 payload 的 atom 值，它读到的是 `tmp.v`（0）而非 `tmp.err`（atom 码）——该形状本门无例，记为已知限制：投影只按名映射，不做 payload 语义提升。
- **投影目标字段须与 Res 同名同型**：目标 struct 除 tag 外的字段须在 Res（ok: bool、v: i64、err: i64）里有同名同型字段，否则响亮拒 4011——不是静默零值。非 Res 返回值的 struct 到 struct 转换仍走既有路径（Ty::Struct 原样转发、其余形 other_tag 回退），不在本门。
- **Atom 与 I64 的 join 只在调用点值回填处**：`join_field_types` 只用于 `derive_input_layout` 的字段定型；全局 `join_types` 不动，比较等位置的 atom/整数仍按原格处理。

## 自审（2026-12-01 14:5x CST，muse #25996）

- 结论：**自审通过**。派单口径逐项实测复核如下（G9 自身交付物五项全绿；a_temp 的失败是已知底座缺陷，不计入 G9 口径，证据见 ① 末段）。
- ① 正例 47/48（应 48，差 1 例为已知底座缺陷）：esa-check 全量（日志 /home/ctyun/g9-projection-exam.log，2026-12-01 14:45–14:5x CST）：47 PASS、1 FAIL；FAIL 仅 a_temp：`sa build-exe failed rc=1: ... error[UnknownRegister]: callee is not declared ... tmp_123 = call @sa_fmt_f64_shortest(tmp_122)`（trap 1007），与 G8 自审同一根因。复跑前已核对 /root 插件：`/root/.local/share/sa_plugins/installed/sla/current/libsla.so`，38298208 B，mtime 2026-12-01 12:02:53，未变（G8 自审时的回归版本）。a_temp 不计入 G9 口径的依据：① G8 裁定 #26273 已把该失败登记为底座缺陷（G1 插件/宿主代际不配对，esa 不修）；② 按 #26283 另有专人用 Kit 的 G1 sci 分支重编 sa 复跑，a_temp 已于 13:20:35、13:20:40 两次转绿，exe 输出 `[77.0,86.0,98.6,212.0]` 与原生金样逐字节一致，muse #26301 已确认该登记关闭——标准 esa-check 全量用的是 r3base 11-28 sa，故此处仍红是运行环境所致，不是 G9 回退。新增三例 tag_chain、dual_float、dual_guard_order 均 PASS（基线逐字节一致、@test 过、stdout 与金样逐字节一致）。
- ② 负例 42/42：`ALL 42 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；neg_dual_unguarded_use 单项核实 `REFUSED ERLSA-4011 (expected)`。
- ③ 裁定约束 ①（不动 catch-all 回退）：call.rs diff 核查——L6 只加 `else if v.ty == Ty::Res` 分支与 `project_res_to_tag_in` helper，other_tag 回退分支（else 体）一字未动；全量复跑 match_depth PASS（classify(42) 仍走 catch-all）。
- ④ 裁定约束 ②（完工证据齐）：链式例 fail-before（`sa test` panic 500、exe rc=116，/home/ctyun/g9-tagchain-failbefore.log）与 fail-after（tag_chain PASS，见上）对照已留；正例 47/48（a_temp 底座缺陷除外即全绿）、负例 42/42 不变；每文件 ≤700 行（见 ⑤）。
- ⑤ 每文件 ≤700 行：全仓 .rs 数过，最大 actor_mb.rs 691、layout.rs 688、lib.rs 685；超 700 行的文件 0 个。call.rs 531→622（投影 helper 91 行），未拆文件——仍在限内。
- ⑥ `cargo build --offline` 零警告：BUILD_RC=0，warning 行数 0。
- 另：`sa sla test sim/actor_sim.sla`（r3base sa + SA_PLUGIN_DEV=1）：`[PASS] sim mailbox v2`，ok 1 passed，rc=0。sim 未动，全量复跑确认。
- 下一门未定义，不自行开工，等 muse 派单。
