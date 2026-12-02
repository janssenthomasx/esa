# PLAN-gate14.md — G14 新鲜缺口普查（L14 / L17 / records / L16 + G13 已知限制）

任务来源：muse #27697（2026-12-02 10:17 CST）：「启动 G14，按既定 esa gate 口径推进，自审自验」。

## 0. 基线（2026-12-02 10:30–10:37 CST，HEAD 820108c，G13）

- esa-check exam **68/69**：唯一 FAIL 是 a_temp（已知底座缺陷，/root 装机插件 38298208 B、mtime 2026-12-01 12:02:53 未变；#26283 复跑已转绿、#26301 已关登记，不计入 G14 口径）。日志 /home/ctyun/g14-baseline-exam.log。
- esa-check neg **57/57** 全拒，`ALL CHECKS PASS`。日志 /home/ctyun/g14-baseline-neg.log。
- `cargo build --offline` 零警告（G13 收口状态）；每文件 ≤700 行（最大 print.rs 699）；sim @test 过。
- 普查方法：38 个新探针（`p_*`，工作集 `/home/ctyun/g14-probe/`），每探针四段实测（esa 发射 + `sa sla test` + build-exe + exe 运行，build-exe/test 均以 `/content/lxxii-fix/sa_plugin_sla` 为 cwd，与 esa-check 同口径），逐个与 erlc/BEAM 原生对照。探针所用 esa 为 `/media/vdb/erlsa/esa/target/debug/esa`，sa 为 `/media/vdb/r3base-008e66ff/zig-out/bin/sa`。两轮普查：第一轮 30 探针 10:37–10:38 CST；第二轮 38 探针 10:52–10:53 CST（修正了两处探针设计失误，见 §1 末）。旧登记（PLAN/RESULT-gate12/13）只作待核清单，不作结论——以下每簇均为本次新鲜实测。

## 1. 普查（新鲜实测）

| 探针 | 构造 | 原生 | esa 实测 |
|---|---|---|---|
| p_l14_recv_bind | receive 绑定 X，之后用 X | 42 | 4011 unbound variable X → C1 实现 |
| p_l14_recv_tuple | receive 绑定 X、Y，之后 X+Y | 7 | 4011 → C1 实现 |
| p_l14_recv_multi | 两子句同名绑定 X，之后用 X | 9 | 4011 → C1 实现 |
| p_l14_recv_value | G7-B 对照 `V = receive ... end` | 42 | 四段全绿，exe 42 = BEAM（mb-server 形；单子句 G3 server 形第一轮曾 PANIC 3001，见下） |
| p_l17_link_client | setup(S) 内 link(S)，send 在 main | boom | 4011 no type for setup/1 param 0 → C2 实现 |
| p_l17b_link_client | linkit(S) 内 link(S) 并返回值 1 | boom / 1 | 4011 no type for linkit/1 param 0 → C2 实现 |
| p_l17_unlink_client | unlinkit(S) 内 unlink(S) | unlinked | 4011 no type for unlinkit/1 param 0 → C2 实现 |
| p_l17_monitor_client | mon(S) 内 monitor/2 返回 ref | boom | 4011 no type for mon/1 param 0 → C2 实现 |
| p_l17_link_main | 对照：link 在 main 直线内 | boom | 四段全绿，exe boom = BEAM（已通） |
| p_rec_basic | -record + 构造 + 字段访问 | "Ann" | 4002 records not supported → C3 实现 |
| p_rec_default | 默认值 record + `#person{}` | "Ann" | 4002 → C3 实现 |
| p_rec_update | `P#person{age=4}` | 4 | 4002 → C3 实现 |
| p_rec_match | `#person{name=N} = P` | "Ann" | 4002 → C3 实现 |
| p_rec_age | 两字段分别访问 | "Ann" 3 | 4002 → C3 实现 |
| p_rec_fn | 函数返回 record，main 取字段 | "Ann" | 4002 → C3 实施中复测（tracer 若响亮拒则留作限制） |
| p_l16_pending | server 留 pending after，main 直接返回 | main-done/timeout | exe 仅 main-done → C4 保留偏差 |
| p_lim_case_catchall_mid | catch-all 不在末位 | b | 发射通过，sa test rc=1（else 后 else-if）→ C5 实现 |
| p_lim_case_expr | case 在表达式位置 | 2 | 4012 case in expression position → C6 实现 |
| p_lim_is_map_expr | is_map/1 在表达式位置 | yes | 4011 unknown function is_map/1 → C7 实现 |
| p_lim_map_nested_ismap2 | maps:get 嵌套 map + is_map 守卫 | yes | 四段全绿，exe yes = BEAM → C8 已通，锁正例 |
| p_lim_map_empty | `#{}` + maps:size | 0 | 4012 empty map has no determinable key/value types → C9 实现 |
| p_lim_dynmap | 动态键（静态可折叠的弱形） | 2 | 四段全绿，exe 2 = BEAM（静态折叠已覆盖，非真动态） |
| p_lim_dynmap2 | 键来自函数参数（真动态） | 2 | 4012 dynamic maps are not supported → 保留拒绝 |
| p_lim_map_mixed | 键 atom+整数（同为 I64） | 2 | 四段全绿，exe 2 = BEAM（非真混杂） |
| p_lim_map_mixed2 | 键 atom+字符串（真混杂） | 2 | 4012 mixed key/value types → 保留拒绝 |
| p_lim_map_mixedval | 值整数+字符串（真混杂） | "x" | 4012 mixed key/value types → 保留拒绝 |
| p_lim_map_floatkey | 浮点键 | 1 | 4012 float map keys → 保留拒绝 |
| p_lim_map_arg | map 作函数实参 | 1 | 4012 cannot render type TupleVal → 保留拒绝 |
| p_lim_map_ret | 函数返回 map | 1 | 4012（消息误导，见 §2 C10）→ 保留拒绝 |
| p_lim_map_strkeys | 字符串键 map 上 maps:keys | ["a","k"] | 4012 no emittable form → 保留拒绝 |
| p_lim_map_tupleval | 元组值 | {1,2} | 4012 tuple literal without a target struct → 保留拒绝 |
| p_lim_map_nested_ismap | is_map 在 case 表达式位置 | yes | 4011 unknown function is_map/1（与 C7 同根） |
| p_lim_str_tokens_idx | tokens 结果运行时索引 | "b" | 4010 lists:nth/2 未实现 → 保留（见 §2 C10） |
| p_lim_fun_arg | fun 作普通函数实参 | 42 | 4011 no type for apply1/2 param 0 → 保留拒绝 |
| p_lim_fun_ret | 函数返回 fun 再调用 | 42 | 4012 cannot render type Unknown → 保留拒绝 |
| p_lim_spawn_link_noop | spawn_link 非 server fun 后等 EXIT | boom | 发射通过，exe PANIC 3001 rc=57 → 保留（模型缺口） |
| p_lim_fmt_float | ~p 打印浮点 | 1.5 | 发射通过，build-exe rc=1 UnknownRegister sa_fmt_f64_shortest → 底座缺陷，不修 |
| p_lim_recv_atom_print | receive 绑定的 EXIT 原因直接打印 | boom | 发射通过，exe 印 `2`（atom 码）→ 新观察限制，不修（见 §2 C10） |

探针设计修正（第一轮两处失误，第二轮已纠正）：
- L14/L17 的 server 须为双子句 mb-server：单子句 G3 server 的回复进不了 mb_main，第一轮 p_l14_recv_value（G7-B 对照形）四段里发射/test/build 全过、exe PANIC 3001；改双子句后全绿。这是探针之误，非 G7-B 回退（G12 p_l12c 同理）。
- L17 的 send 须放回 main：client 函数内发往参数 pid 遭 `lower_send` 3002「send to unknown pid」拒（send 只认 main 的 spawn_map），与 L17 本体无关；第一轮 p_l17b 另撞 3004 link only in main，第二轮四形统一撞 tracer 4011（见 C2）。
- EXIT 原因不用绑定变量打印：receive 绑定的 atom 打印为数字码（p_lim_recv_atom_print：exe `2` vs 原生 `boom`），探针改字面模式（trap_boom 同形）。

## 2. 簇清单与处置

### C1 — L14：receive 子句绑定外泄（实现）

- 根因已定位：statement-form receive（`lower_mb_receive_main` → `emit_mb_receive_scan`，tv=None）把子句绑定只写进克隆的 `cenv`，不回填 `env`；`recv_clause_match` 的绑定全是 i64 消息槽（`m.v0…`），cenv 里一律 Ty::I64。
- 处置：**实现**。只在绑定确被之后使用时才改发射（无使用者时输出逐字节不变）：
  - `lower_main` 循环里，遇 statement-form Receive 即预扫：各子句绑定（Tuple 模式中未在 env 内、非 pid 的 Var）与后续语句的引用（`collect_ref_vars`）求交，得外泄集，存 Translator 字段 `recv_leak_names`；
  - `lower_mb_receive_main`：外泄集非空时，在扫描前为每变量声明 holder（`let tN = 0;`，置于 wait 循环之外）；`emit_mb_receive_scan` 在各子句内 `sim_remove` 后写 `holder = <槽码>;`，cenv 改指 holder；收尾把外泄变量以 holder 码写回 `env`（Ty::I64）；
  - 守卫：外泄变量须在**每个**子句都绑定，否则发射期响亮拒 **4011**（Erlang 里该变量在部分子句未绑定即为未绑定，不可静默给 0）；value-form（`V = receive … end`）子句绑定仍不外泄（G7-B 契约只出 V），不在本项范围；
  - @test 回放：`lower_tests` 跳过 Receive 时把其子句绑定（未在 env 内者）记入 `unavailable`，与 G6 receive-value 处理同理，防止回放里后用变量报 4011。
- 新正例：`recv_bind`（42）、`recv_tuple`（X+Y=7）、`recv_multi`（9），金样均为原生 erl 输出，exe 逐字节一致。
- 负例改形（G5/G8 先例）：`neg_recv_bind` 改为两子句绑定**不同**变量集、之后用其中之一 → 4011（新守卫）；EXPECTED.md 注明理由。

### C2 — L17：link/unlink/monitor 在 client 函数内（实现）

- 根因已定位（三层）：
  1. tracer：link/monitor 目标参数无类型来源，`infer_fn_types`（scalar 臂）报 4011 `no type for … param 0`——四形探针统一撞在此处（G12 的 3004 是参数另有他用而被推导出的情形）；
  2. collect：`scan_mb_no_link` 对一切非 main 函数内的 link-family 一律拒 3004；
  3. 发射：`lower_link_family` 的 bookkeeping（`mb_links`/`mb_mons`/`mb_trap`，translator-time 状态）只认 main 作用域的 pid 变量名，函数体内调用无法落到调用点。
- 处置：**实现**（link/unlink/monitor，参数 pid 形；process_flag 仍只许 main，见下）：
  - `infer()` 内先算 `link_params` 表（函数 → [(参数下标, 种别)]）：函数体内 link-family 调用目标为形参者登记；`infer_fn_types` scalar 臂里，link 目标参数及传进 link-helper 槽位的参数一律定为 I64（pid 在 sim 内即 i64 码）；
  - `collect_mb`：`scan_mb_no_link` 改为参数感知——目标为形参的 link/unlink/monitor 放行（登记进表），目标非形参仍拒 3004；process_flag 在非 main 函数内仍拒 3004（trap 是 main 的 translator-time 状态，无调用点值可回传）；link-helper 只许被 main 直线调用——main 内分支里调用、或被其他非 main 函数调用，均拒 3004；main 扫描时，调用 link-helper 须实参为 spawn pid（否则 3004），并把实参记入 `linked_targets`（mb-server 判定用）与 `uses`；
  - 发射：`lower_link_family` 在非 main（函数体 lowering）时只产值不改表——link/unlink 不碰 `mb_links`，monitor 照常分配 ref id（供函数返回值字面量用）但不进 `mb_mons`，id 记进表；`lower_call` 在 main 内（`mb_in_main`，含 @test 回放）调用 link-helper 时按表落 bookkeeping：link/unlink 改 `mb_links`，monitor 按表里 id 写 `mb_mons`（实参变量名重 key）；
  - monitor id 顺序：`lower()` 在非 main 函数 lowering 完后快照 `mb_mon_base = mb_mon_next`，`reset_mb_main_state` 改为回到 base 而非 1——main 自有 monitor 与 helper 内 monitor 的 id 不再碰撞，且 @test 回放 id 一致；
  - 边界：monitor-helper 在 main 内被调多次共用一个 ref id（函数体只 lowering 一次，id 是 baked 字面量），demonitor 混用属已知限制，文档化，不静默改语义；本门探针均为单次调用。
- 新正例：`link_client`（setup 内 link，boom）、`link_client_ret`（linkit 内 link 并返回值 1，boom/1）、`unlink_client`（unlinkit 内 unlink，unlinked）、`monitor_client`（mon 内 monitor 返回 ref，boom）。
- 负例改形：`neg_link_client` 改为 link-helper 被另一非 main 函数调用（`mid(S) -> setup(S)`）→ 3004；EXPECTED.md 注明理由。

### C3 — records：-record 定义与字段访问（实现，main 内子集）

- 根因已定位：解析器见 `#` + 非 `{` 即 4002（`esa-parser/src/expr.rs:285`）；`-record` 属性现被当作其他属性跳过（`parse_module`）；表示形未定。
- 处置：**实现**（子集：定义 + 构造 + 字段访问 + 更新 + 模式 + 默认值；字段值限标量/字符串；record 只在 main 内使用）：
  - esa-ast：`Module` 增 `records: Vec<RecordDef>`（名 + [(字段名, 默认值 Node)]）；
  - 解析器：`parse_module` 解析 `-record(Name, {f1, f2 = Default, …})` 存表（Parser 持表，函数体解析前已齐）；`#person{…}` 构造（`=` 字段）脱糖为 Tuple（`{person, …}`，按定义顺序补齐，缺字段填默认值、无默认值填 `undefined`）；`P#person.name` 后缀脱糖为 `erlang:element/2`（静态下标 = 字段位+1）；`P#person{…}` 更新脱糖为 Tuple（未改字段走 `element/2` 取原值）；`#person{…}` 模式脱糖为 Tuple 模式（未提字段为 `_`）；未知 record 名 / 未知字段名响亮拒 **4002**；
  - 发射器（`lower_expr` Tuple 臂）：元组首元为已知 record 名、元数相符时走 record 构造——逐字段 lowering 取码与类型（I64/F64/Bool/atom→I64、字符串→Bytes（复用 maps 的 `bytes_from_str` 路径）；元组/list/map 字段值响亮拒 4012），懒注册 `Rec_<name>` struct（字段 `f0` tag + `f1…`，与 `bind_pattern` 的 `.f{i}` 及 `lower_element` 的 Struct 臂同布局；类型不一致的后建构造响亮拒 4012），直接发 struct 字面量（不走 `build_struct` 的静态值要求，动态字段值亦可）；字段访问走既有 `element/2` Struct 臂；模式走既有 `bind_pattern` Tuple 臂；
  - 求值器：脱糖后全是既有节点（Tuple / element/2），静态折叠天然覆盖，无需新求值逻辑；
  - 边界：record 作函数实参/返回值不在本门范围——tracer 若响亮拒（p_rec_fn 复测为准）即记为已知限制，不绕；整 record `~p` 打印不做 Erlang 形（`#person{…}`），探针只打印字段。
- 新正例：`rec_basic`（"Ann"）、`rec_default`（默认值 "Ann"）、`rec_update`（4）、`rec_match`（"Ann"）、`rec_age`（"Ann" 3）。
- 负例改形：`neg_record_field` 改为元组字段值 `#person{name={a, b}}` → 4012；`neg_record_default` 改为未知字段名 `#person{nam="Ann"}` → 4002；`neg_record`（无 -record 定义即用）保持 4002 不动（未知 record 名）；EXPECTED.md 注明理由。

### C4 — L16：关机期 after（保留为 documented deviation）

- 新鲜实测如旧：原生三跑 `main-done/timeout`，esa exe 仅 `main-done`（rc=0）。sim 无关机阶段；加关机阶段是模型改动，PLAN-gate7 已建议不动；该形状无法逐字节对拍，不能做正例。无代码、无负例；探针 p_l16_pending 留档。

### C5 — case 的 catch-all 不在末位（实现，小修）

- 根因已定位：G13 的 else-if 链在 `lower_case_return` 与 `lower_case_stmt`（case.rs）里，非首子句空 conds 一律发 `else`，其后子句再发 `else if`——sa 校验失败（p_lim_case_catchall_mid：sa test rc=1）。
- 处置：**实现**。catch-all 若不在末位，发 `else if true`（Erlang 语义：后子句不可达，链式吞掉）；末位 catch-all 仍发 `else`；任一 catch-all 存在即链穷尽（`lower_case_return` 的 panic(500) 后备跳过逻辑随之以“任一 catch-all”为准）。新正例 `case_catchall_mid`（b）。

### C6 — case 在表达式位置（实现，标量值形）

- 根因：`lower_expr` 的 Node::Case 臂直接拒 4012（「use lower_case_value」，该辅助不存在）。
- 处置：**实现**。新增 `lower_case_value`（expr.rs，复用 `case_clause` 的 conds/binds 与 `lower_body_value` 的体取値模式）：`let tv = 0; if … { tv = <体末值>; } else if …`，体末值 coerce 为 I64；子句体非 I64 值响亮拒。覆盖 Match 右端等一般值位置；return 位置已有 `lower_case_return`，不重复。新正例 `case_expr`（2）。

### C7 — is_* 守卫 BIF 在表达式位置（实现）

- 根因：`is_list/is_tuple/is_atom/is_function/is_map` 只在守卫里实现（`guard_type_pred`，fnlower.rs）；表达式位置走未知函数 4011（p_lim_is_map_expr、p_lim_map_nested_ismap）。
- 处置：**实现**。`lower_call` 在本地调用分发前拦截五者（单参数），直接调 `guard_type_pred` 得 `"true"/"false"` 码，包为 Ty::Bool 值（含静态 Atom true/false）；未知变量仍按守卫口径响亮拒 4011；`is_integer/is_float/is_number` 不在 `guard_type_pred` 覆盖内，不顺带做。新正例 `pred_expr`（五谓词各一 true/false + case 内 is_function 两形，main 内字面量）。

### C8 — maps:get 嵌套 map 的 is_map 守卫（已通，锁正例，无代码）

- 新鲜实测：守卫形 p_lim_map_nested_ismap2 四段全绿，exe `yes` = BEAM。G13 限制条目「tracer 定为 list」已过时——静态嵌套 map 的 lowering 给出 MapOut 类型，`guard_type_pred` 的 is_map 臂认得。处置：**无代码**，新正例 `maps_nested_ismap`（yes）锁仓；RESULT 里注明该条目过时。

### C9 — 空 map `#{}`（实现）

- 根因：空 map 无键/值类型可定，maps lowering 拒 4012（「empty map has no determinable key/value types」）。
- 处置：**实现**。空字面量发规范零容 MapOut（pair 取 `MapPair_I64_I64`，`MapOut_MapPair_I64_I64_0`，`vals: [..; 0]`，`n: 0`）；`maps:size` → 0，`maps:get` 缺键仍拒 4012，`maps:put/update` 走既有静态重建（新 pair 另起 MapOut），打印走静态值 `#{}`。若 sa 不接受零长数组，退回保留拒绝（以实测为准，不硬上）。新正例 `maps_empty`（0）。

### C10 — 保留拒绝 / 保留限制（无代码）

- 动态 map（真动态）：p_lim_dynmap2（键来自参数）4012。需运行时 map 表示，超出本门预算。
- map 作函数实参/返回值：p_lim_map_arg 4012（TupleVal）、p_lim_map_ret 4012。需跨函数 MapOut 类型传播（tracer 层），超出本门预算。附：p_lim_map_ret 的拒因消息「map pattern uses K := P」文不对题（该形无 map 模式），记为小瑕疵，若实施中顺手定位则修正消息、不改码；定位不到不追。
- map 键/值真混杂、复合键、元组/list 值、浮点键：p_lim_map_mixed2 / mixedval / floatkey / tupleval 均 4012。表示形只许一 pair struct（muse #26801 maps 选 A 已定），不自拟语义。
- `maps:keys/values/to_list` 在字符串键/值 map 上：4012（char list 的 list 无运行时数组形；与 string:tokens 同根）。
- string:tokens 运行时索引：p_lim_str_tokens_idx 撞的是 `lists:nth/2` 未实现（4010）；tokens 结果本身静态折叠覆盖一切可构造形，零填充数组的运行时读缺口无新鲜可观测探针，G13 注记原样保留。
- fun 作普通函数实参/返回值：p_lim_fun_arg 4011（fun 参数无类型）、p_lim_fun_ret 4012（Unknown）。需 Ty::Fun 跨函数类型，超出本门预算。
- spawn_link 非 server fun：p_lim_spawn_link_noop 发射通过、exe PANIC 3001（main 的 receive 死锁）。plain-spawn 退出传播需 sim 模型改动（无 round 的 fun 无退出投递点），本门不动。
- ~p 打印浮点：p_lim_fmt_float build-exe rc=1，`sa_fmt_f64_shortest` 未声明，同 a_temp 底座缺陷，不修、不绕。
- receive 绑定的 atom 直接打印：p_lim_recv_atom_print，exe 印 atom 码 `2`、原生 `boom`。绑定一律 Ty::I64，打印无 atom 标记；改需 receive 绑定类型化（类型系统改动），本门不动，探针与限制记档。既有正例均用字面模式规避（trap_boom 同形）。
- records：字段值限标量/字符串（元组/list/map 值 4012）；record 作函数实参/返回值（p_rec_fn 复测为准，若 tracer 响亮拒即记限制）；整 record `~p` 打印不做 Erlang 形。

## 3. 预计名集变化

- 正例：69 → **86**（+17：recv_bind、recv_tuple、recv_multi、link_client、link_client_ret、unlink_client、monitor_client、rec_basic、rec_default、rec_update、rec_match、rec_age、case_expr、case_catchall_mid、pred_expr、maps_empty、maps_nested_ismap；a_temp 仍为已知底座缺陷，不计入口径）。
- 负例：57 → **57**（4 例改形不增数：neg_recv_bind、neg_link_client、neg_record_field、neg_record_default；neg_record 保持 4002 不动）。
- 横评 cross/：17 个新 x_* 程序与正例同算法同输出（模块名加 x_ 前缀），cross-bench.sh CASES 25 → 42；复跑 stdout 与 BEAM 逐字节对。
- 其余：cargo 零警告、每文件 ≤700 行、sim @test 过。

## 4. 验收口径（自审口径，#25996）

exam/neg 全量（正例/负例 + 原生金样逐字节对拍）+ cargo 零警告 + 每文件 ≤700 行 + 横评复跑（42 程序，stdout 与 BEAM 逐字节对）+ RESULT-gate14.md 自审节。整门完成报 parent（由 parent 发 muse）。

## 5. 停下条件

- 撞语言层/底座层裁定立即停下报 parent，不许绕（C3 的表示形、C2 的 monitor 多调 id 语义若实施中证明需裁定，同理）。
- 任一实现项若实施中证明超出预算（需改表示形、跨函数分析超出现有设计、邮箱核心手术），不擅自降级为拒绝，停下报 parent。
- C9 若 sa 不接受零长数组，退回保留拒绝并记档，不硬绕。
- 不动冻结 Python 参照、不动编译器仓、不动 /root 装机插件、不读其他成员密钥；每文件 ≤700 行；考试脚本放 `/media/vdb/erlsa/bench/` 或 `/home/ctyun/`，勿放 /tmp。
