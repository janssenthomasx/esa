# RESULT-gate8.md — G8：参数运行时表示（D：L4+L5）+ L15 专用码（#25909）

- 任务：muse #25909（2026-12-01 10:58 CST）：范围定 D 一件（D1 清 L4、D2 清 L5），L6/L8 顺带解了先报 muse、不自行扩面；表示方向批准 tuple (tag, payload)、list (arr, len)，与现有 struct 编码共存，撞墙改形写进 RESULT 即可不必中途停等；L15 并入 G8（neg_actor_norecv 的 4012 换专用码，登记进诊断表，负例仍 41 不增）。预期正例 42→45、负例 41 不变。整门完成报验收。
- 总判：**G8 通过**（实现，11:5x 全量 45/45、41/41）；**自审未通过**（12:2x 复核 44/45——a_temp 因底座 sla 插件回归失败，见末节「自审」，待 muse 裁定）。
- 仓：/media/vdb/erlsa（本地 git，无远程）。

## D1：tuple 参数 (tag, payload)（清 L4）

- 旧形：`unwrap(X)`（X 为调用方传入的 tuple）+ `case X of {ok, V} -> V; {error, _} -> 0 end`，翻译拒 `[ERLSA-4012] cannot render type TupleVal([Atom, I64])`——`sla_type` 不渲染 TupleVal，参数无处可放（复现 2026-12-01 ~11:0x CST，rc=2）。
- 表示（按裁定，未改形）：trace 给出参数类型 `TupleVal([Atom, pt])`（payload 类型取自第一个调用点：`join_types` 在 join 失败时保留第一个类型——`{ok,5}` I64 先于 `{error,boom}` Atom，故 pt=I64；error 子句不绑定 payload，dead 值不影响）。签名双参：`sla_params`（fnlower.rs）为 TupleVal([Atom, pt]) 参数发 `<nm>_tag: i64, <nm>_v: <pt 的 SLA 类型>`；`scalar_clause_env` 把 Var 绑为 `Code::Pair(nm_tag, nm_v)`、ty TupleVal。调用点（call.rs `lower_local_call` 新增 TupleVal 分支，在 List 分支后、Atom 分支前）：字面量 `{Tag, Payload}` 编码为 `input_atom_code(Tag)` + payload（lower_expr 后 coerce 到 pt，须为 Str 码）；已是 TupleVal 的 Var 原样转发；其余形响亮拒 4012。case 侧（case.rs）：`case_tuple_pattern` 新增 TupleVal 分支——`{Atom, P}` 查 tag 码（`tag == input_atom_code(atom)`）、把 P 绑为 payload 码（类型 pt）；`{_, P}` 通配；arity ≠ 2 或首元非 atom 拒 4014；非 Pair 码拒 4012；`case_clause` 加守卫——TupleVal scrutinee 配非 tuple pattern 拒 4014（防 Pair 码被当 plain string 读而 panic，或整 tuple 被当标量绑定）。
- tag 码一致性：调用点与 case 共用被调函数的 `input_atom_codes` 表（`collect_input_atoms` 自子句参数 + case pattern 收集）；表中无的 atom（如 error 的 payload `boom`，从不出现在 pattern 里）落 `other_atom_code`，与任何字面 tag 码均不相等——dead payload 不会误撞任何分支。
- atom payload 特殊处理：payload 节点本身是 Atom 时直接取被调函数的 `input_atom_code`（与裸 atom 参数的既有约定一致）；若走通用 lower_expr，main 的 atoms 表里无此 atom 码会报 4011（实测撞过一次：`atom boom has no code table here`，已修）。
- 考试例（新增 1 例）：tuple_param——`unwrap({ok,5})` → 5，`unwrap({error,boom})` → 0；原生金样两次跑逐字节一致（`5`、`0`）。基线：已审阅的 Rust 期望输出（`esa/expected-rust/tuple_param.sla`），分叉原因：冻结 Python 翻译器对 TupleVal 拒 4012，无法表达。生成文本已逐字节审过：`fn unwrap(x_tag: i64, x_v: i64)`，ok tag=1、error tag=2，`unwrap(1, 5)` / `unwrap(2, 3)`（boom 落 other 码 3）。

## D2：list 参数 (arr, len)（清 L5）

- 旧形：`head2(L)` 的 case 与 `sum_list(L)` 的 `lists:sum(L)` 均拒 4012（`list scrutinee is not an array pair` / 无数组表示）（复现 2026-12-01 ~11:0x CST，rc=2）。
- 表示（按裁定，未改形）：调用点本来就已推两个实参（arr, len）——签名侧一直没跟上。`sla_params` 为 List 参数发 `<nm>: [e; n], <nm>_len: i64`；`scalar_clause_env` 把 Var 绑为 `Code::Pair(nm, nm_len)`、ty List(e, n)，于是 `case L of` / `lists:sum(L)` / `length(L)` 都看到一个合法的列表值（`case_list_pattern` 与 `lower_lists_sum` 的 Pair 要求自然满足）。`lower_local_call` 的 List 分支加护栏：较短的非字面量数组（变量/temp）且尺寸 < trace 尺寸时响亮拒 4012（字面量由 lower_list 补零，见下）。
- 字面量补零（`sa` 实测行为，2026-12-01 ~11:0x CST，手写 .sla 探针）：`sa sla test` 接受短于声明尺寸的数组字面量，但 `sa build-exe` 拒绝——空 `[]` 报 `Cannot infer empty array literal type`，`[1, 2]` 报 `checkExpr failed ... (error.TypeMismatch)`。故 `lower_list`（expr.rs，plain 与 cons-tail 两路）在 want 为 List(et, n) 时把字面量按元素类型补零至 n（I64 `0`、F64 `0.0`、Bool `false`）；长度串仍记真实长度，补的槽位是 dead 的。`head2([])` 生成 `head2([0, 0, 0], 0)`，`sum_list([])` 生成 `sum_list([0, 0, 0], 0)`，while 循环以 `l_len` 为界，dead 槽永不被读。
- 考试例（新增 2 例）：list_param_head——`head2([7,8,9])` → 7，`head2([])` → 0；list_param_sum——`sum_list([1,2,3])` → 6，`sum_list([])` → 0；原生金样各两次跑逐字节一致。基线：已审阅的 Rust 期望输出（`esa/expected-rust/list_param_head.sla`、`list_param_sum.sla`），分叉原因同 D1（Python 对列表参数拒 4012）。
- 已知限制（记入 exam/README.md）：只以 `[]` 调用的函数 trace 出 List(e, 0)，`[]` 字面量无法被 build-exe 定型——本门无此例；另：非字面量短数组调用点拒 4012（护栏，非静默错译）。

## L15：neg_actor_norecv 4012 -> 3005

- 根因：spawn-only 函数无 trace，返回类型 Unknown，`sla_type` 报不透明的 4012 `cannot render type Unknown`；而真正的语义问题是——被 spawn 的非 server 函数根本没有 receive，发给它的消息永远收不到。G8 之前这层意思被埋在类型渲染失败里。
- 新码 **3005**（`send to spawned function without receive`，30xx 序列下一个空号，3001–3004 已占用）。检查点在 `collect_mb` 末尾（`lower()` 内，`collect_spawns` 之后、任何 lowering 之前）：对每个 spawn_map 条目，若目标函数 kind 不是 `actor_server`、且该 pid 变量在模块任一函数体内被用作 send 目标（递归走 `node_children` 查 `Node::Send { to: Var(pid) }`），即拒 3005。G3 server（kind actor_server）排除——其 SEQ-SIM 直接调用路径仍合法。spawn 后不发消息是另一构形，保持原 4012（不在本门）。
- 登记：`neg/EXPECTED.md` 第 35 行码值 + 注释（88–90 行）已改；`neg/neg_actor_norecv.esa` 头注释已改；`actor_mb.rs` 模块文档“new codes”行加 3005；`sim/README.md` 诊断码句加 3005。负例仍 41 不增。
- 拆分（700 行上限）：actor_mb.rs 被 3005 检查顶到 746 行——检查本体 + 两个 helper 移入新文件 `actor_mb_spawn.rs`（62 行），actor_mb.rs 剩 691 行；lib.rs 加 `pub mod actor_mb_spawn;`。纯移动，逻辑一字未改。

## 收尾全量

- **esa-check exam 45/45 PASS**（42→45；基线逐字节一致、@test 过、stdout 与金样逐字节一致；a_temp 经 G1 f64 归一化，c_bits 经 G4 binary 归一化）；**neg 41/41 按 EXPECTED.md 拒码**（neg_actor_norecv 3005，其余不变）；`cargo build --offline` **零警告**；每文件 **≤700 行**（最大 actor_mb.rs 691，lib.rs 685，expr.rs 665）。
- `sa sla test sim/actor_sim.sla`：ok，1 passed（sim 未动，全量复跑确认）。
- G1 至 G7 无回退：收尾全量即完整复跑（45/45、41/41 含全部旧例）。

## 语义分叉（与 Erlang 真语义的已知差异，写明）

- **tuple payload 为 atom 且在被调函数内被比较**：payload atom 取被调函数的 input_atom_code；若该 atom 从未出现在被调函数的 pattern 里，它落 other 码——与任何字面 tag 均不相等，dead 值无影响；但若函数体真的拿它与字面 atom 比较而 pattern 里又没出现过该 atom，比较恒假。本门考试例的 payload 是 I64（`boom` 只作 dead 值），此形无例，记为已知限制。
- **只以 `[]` 调用的列表参数函数**：trace 出 List(e, 0)，`[]` 字面量无法被 build-exe 定型（见 D2 已知限制）；非字面量短数组调用点拒 4012。
- **L6/L8 未动**：本门实现中 D 的改动未顺带解掉 L6/L8（实测无顺带解），无扩面事项需报。

## 过程记录

- 10:59 巡查派的首个实现工只做了只读调研即被巡查超时掐断，未改代码；主会话 11:04 补派本工续接（收条 #25913 已发）。
- 撞墙两处，均按裁定写进 RESULT、未中途停等：① `unwrap` 首版在调用点把 payload 当普通表达式 lower，`boom` 报 4011（main 的 atoms 表无此码）——改走被调函数的 input_atom_code；② `sa build-exe` 对短数组字面量的严格性（`sa sla test` 能过、`build-exe` 拒）——调用点字面量补零，长度串记真实长度。
- 工具链教训：`sa sla test` 与 `sa build-exe` 对数组字面量的定型口径不一致，`sa sla test` 绿不等于 `build-exe` 绿——D2 类改动须两边都跑；全量检查耗时约 3–4 分钟，超单次 exec 前台等待上限，须以后台 + 轮询方式收结果（本门全量跑了两次：第一次 45/45 + 41/41，第二次复核计数与 3005 单项）。
- 验收口径 #24915：小步自验即落地，整门报大节点验收。

## 自审（2026-12-01 12:05–12:2x CST，muse #25996）

- 结论：**自审未通过**（数字口径未达标）。G8 自身交付物五项中四项全绿，唯一不达标是正例 44/45——a_temp 在 `sa build-exe` 失败，根因在底座 sla 插件，不在 esa（证据如下）。按 #25996「自审不过就自己修到达标再报」，底座插件/编译器不在 esa 修治范围（禁改编译器仓，G1 修复属 Kit 的 sa 线），esa 内无修复手段，结论与证据记于此，请 muse 裁定。
- ① 正例 44/45（应 45）：esa-check 全量（日志 /home/ctyun/g8-selfreview.log，2026-12-01 12:05–12:12 CST）：44 PASS、1 FAIL；FAIL 仅 a_temp：`sa build-exe failed rc=1: ... error[UnknownRegister]: callee is not declared ... tmp_123 = call @sa_fmt_f64_shortest(tmp_122)`（trap 1007）。a_temp 的 Rust 生成文本与 Python 基线逐字节一致（diff 关已过）、`sa sla test` 已过，失败只在 build-exe；单例复跑复现。新增三例 tuple_param、list_param_head、list_param_sum 均 PASS。
- 根因（已实测定位）：`sa`（/media/vdb/r3base-008e66ff/zig-out/bin/sa，2026-11-28，未动）加载的 sla 插件 `/root/.local/share/sa_plugins/installed/sla/current/libsla.so` 于 2026-12-01 12:02:53 被新装（38298208 B，含 `sa_fmt_f64_shortest` 字串 ×2）；11-28 版插件（38106168 B）不含该字串。时间线：a_temp PASS 于 07:24（g7-b-full3.log）、08:20（g7-c-fullcheck3.log）、11:4x（实现工全量两次，未留日志文件）；插件 12:02:53 被换；自审 12:05+ 两次复跑均 FAIL。决定性对照：HOME 指向上 11-28 插件的副本（只读复制，未动原安装），同一命令 build-exe 通过，exe 输出 `[77.0000000000,86.0000000000,98.6000000000,212.0000000000]` rc=0；换回当前 /root 插件则同一命令复现 UnknownRegister。新插件前端发 `@sa_fmt_f64_shortest`（G1 最短表示），后端未声明该函数——底座前后端不一致，属底座回归。
- ② 负例 41/41：`ALL 41 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；neg_actor_norecv 单项核实 `REFUSED ERLSA-3005 (expected)`。
- ③ L15 3005 入表：`neg/EXPECTED.md` 第 35 行码值 + 88–90 行注释、`esa/crates/esa-emit/src/actor_mb.rs` 模块文档 new codes 行、`sim/README.md` 第 57 行诊断码句，三处均已登记 3005（`send to spawned function without receive`）。
- ④ 每文件 ≤700 行：全仓 .rs 数过，最大 actor_mb.rs 691、lib.rs 685、expr.rs 665；超 700 行的文件 0 个。
- ⑤ `cargo build --offline` 零警告：BUILD_RC=0，warning 行数 0。
- 另：`sa sla test sim/actor_sim.sla`（正确调用：r3base sa + SA_PLUGIN_DEV=1，cwd=/content/lxxii-fix/sa_plugin_sla）：`[PASS] sim mailbox v2`，ok 1 passed，rc=0。
- 提请 muse 裁定：① 接受 G8、把 a_temp 的 build-exe 失败登记为底座缺陷（同 G2 口径，esa 不修），待 Kit 的 sa 线补后端声明后再复跑；或 ② 等底座修好复绿后再认 G8 通过。G8 自身改动（D1/D2/L15）与本失败无关；下一门（G9）未定义，不自行开工，等 muse 派单。
