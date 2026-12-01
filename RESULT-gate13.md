# RESULT-gate13

G13 总判：**G13 通过**（自审通过）。

- 裁定依据：muse #26801（2026-12-01 20:01:18 CST），回 #26796，PLAN c2dedd4 已阅。
  K1 L12 互通选 A（守卫维持、互通顺延单独立项；helper 形与凡会掉进运行时的形锁成发射期响亮拒绝，理由写清「互通未立项」）；
  K2 maps 选 A（排序关联表表示，全 12 形一门做完，{K,V} 按 term 序、复用 list 机制；键限子集内已实现精确相等 + term 序的类型，范围外响亮拒绝，不自拟浮点键语义）。
- PLAN：PLAN-gate13.md（提交 c2dedd4，19920 字节），36 探针四段实测 19:50:38–19:52:06 CST，基线正例 55/56（仅 a_temp）、负例 53/53、cargo 零警告。
- 本提交：见文末（父提交 c2dedd4）。

## 验证总表（2026-12-02 00:12 CST 前后，盒上实测）

| 项 | 结果 |
|---|---|
| 正例 exam | **68/69**（仅 a_temp，已知底座缺陷，不计入口径；见下） |
| 负例 neg | **57/57**，全部按 EXPECTED.md 预期码拒绝 |
| cargo build --offline | **零警告、零错误** |
| 源文件行数 | **最大 699 行**（print.rs），**0 个文件超 700 行** |
| 横评 cross（25 程序） | **21/21 可比程序 stdout 与 BEAM 逐字节一致**；其余 4 个为已知拒形（见下） |
| sim @test | 正例全量 @test 通过（esa-check 内含） |
| 插件 | /root/.local/share/sa_plugins/installed/sla/current/libsla.so，**38298208 B、mtime 2026-12-01 12:02:53**，复跑前后未变 |

正例 68/69：a_temp 的 build-exe 仍是已知底座缺陷（`sa_fmt_f64_shortest` 未声明，与 G8 登记同一签名；G8 登记已按 muse #26301 关闭，#26283 复跑曾转绿，本次插件仍为 12:02:53 版本故复现）。其发射步成功（单次计时约 14 ms，见 BENCH-esa 口径），不计入 G13 口径。G13 新增 13 正例全部通过（见下）。

## 各簇实施结果

### K1 — L12 互通（选 A，守卫维持）

- 守卫维持：main 直发 G3 server 并等回复仍响亮拒 3002（p_l12a_main_g3、p_l12d_two 复测，L12 守卫正常开火）。
- helper 形锁仓：新增 `check_l12_interop`（actor_mb_emit.rs），在 collect_mb 内、mb_servers 填好后调用；helper 函数内 `S ! {…, self()}`（S 为非本地 spawn 的 pid）拒 **3002「L12 互通未立项：… sends a message carrying self() to pid … outside the mailbox; the reply has no route back (muse #26801)」**。新负例 `neg/neg_l12_helper.esa`（3002），注册进 EXPECTED.md。
- 转发型/参数化 server：`neg/neg_server_params.esa` 拒 **3002「actor server with parameters not supported (L12 互通未立项：the parameter pid is used to forward messages, and reply routing across the mailbox boundary is not established)」**，注册进 EXPECTED.md。
- 实施中发现并修复的过宽问题：首版 `check_l12_interop` 对所有非 main 函数无条件开火，误拒了纯 G3 模块的旧正例 b_actor、actor_msg、actor_two（全量回归 2026-12-01 22:33 发现，三例均拒 3002）。根因：纯 G3 模块无 mb-server，直连往返（direct-round）本可把回复带回，只有模块含 mb-server、main 进 mailbox 模式时 G3 回复才绕过邮箱无路回。修复：在检查入口加 `if self.mb_servers.is_empty() { return Ok(()); }`（mb_servers 在 collect_mb 内先填好，调用点在其后）。修复后三旧例恢复通过（esa-check exam4：b_actor PASS），两新负例仍拒 3002（neg_l12_helper、neg_server_params 实测）。互通实现本身未做，顺延单独立项（按裁定）。
- 4 形覆盖：main 直发（守卫）、helper 形（本门新锁）、转发形/参数化 server（定义点拒）、多 server 形（守卫）均响亮拒绝；faf 对照（p_l12e_faf）全绿，不新增正例。

### K2 — maps（选 A，排序关联表，全 12 形）

- 表示：map = 按 term 序排好的 `{K, V}` 关联表；运行时为 MapOut out-struct `{vals: [Pair; CAP], n}`（Pair 为 `{k, v}` struct，按 (key 类型, value 类型) 懒注册；与 G12 list 结果同一 out-struct 形，`as_list_pair` 已理解它）。Pair 名 `MapPair_<K>_<V>`，MapOut 名 `MapOut_<pair>_<cap>`（容量 = pair 数，put/remove 产生不同 MapOut）。
- 字段类型：atom → I64（atom 码，与 `tag` struct 同）；整数 → I64；浮点 → F64；布尔 → Bool；字符串/binary → Bytes（`bytes_from_str`）；嵌套 map → 其 MapOut struct 类型。一张 map 内键或值类型混杂、复合键、元组/list 值、浮点键、空 map 均拒 4012。
- 求值器：新文件 `esa/crates/esa-eval/src/maps.rs`（term_cmp：Erlang term 序 number < atom < tuple < map < list < bitstring；`map_from_pairs` 稳定排序、重键取后值、浮点键拒 4012；`ev_maps_call`：from_list/get/get3/put/update/remove/size/keys/values/to_list/is_key；get/2 或 update/3 遇缺键拒 4012，remove 缺键为 no-op，get/3 返回默认值）。`maps:` 前缀的拒因一律以 `maps:` 开头，供发射器区分真失败与动态 map 失败。
- 解析器：`#{K => V,…}` 字面量（`:=` 项拒 4012）脱糖为 `maps:from_list([{K,V},…])`；`M#{K := V}` / `M#{K => V}` 后缀（左结合、后项胜）脱糖为 maps:update/3 / maps:put/3；`#{K := P,…} = M` 模式脱糖为 Begin（M 绑 fresh temp `MapTmpN`，各 P 绑 `maps:get(K, Temp)`，`=>` 项拒 4012）。
- 发射器：新文件 `esa/crates/esa-emit/src/maps.rs` + `maps_ops.rs`（见下“文件拆分”）；静态优先（env 由当前作用域 VEnv statiks 构造，而非空 env）；动态 map（任一实参无静态值）拒 4012「dynamic maps are not supported」；from_list/put/update/remove 按求值器同规则排序去重后重建；get/get3（嵌套 map 结果为 pair 的 v 字段，即 MapOut 值）；size/is_key 走静态值；keys/values/to_list 走静态值（字符串键/值时结果为 char list 的 list，无运行时数组形，拒 4012）；to_list 返回 MapOut 自身 vals 数组（`Ty::List(pair_struct, cap)`）；`~p` 打印为 `#{K => V,…}`（嵌套递归，字符串键/值走 render_erlang）。
- 两处配套修（K2 测试中发现）：① `Translator::lower()`（print.rs）改为先把 body 降入独立 Writer 再组装头 + struct 定义 + body（MapOut/pair struct 在降低中懒注册，旧代码已先写 struct 定义，导致 build-exe `NotAStruct: unknown struct MapOut_…`；输出顺序不变，非 map 用例逐字节一致）；② `uses_bytes()` 含 maps:* 调用时亦为真（AST 走查 `node_uses_maps`），保证 `sla_std/bytes.sla` 导入在场（原 `Undefined call: bytes_from_str`）。
- 12 探针全程跑通（发射 + build-exe + 运行，输出与 PLAN §1 K2 期望一致）：get `1`、keys `[a,b]`、literal `7`、match `4`、nested `5`、put `2`、remove `1`、size `3`、tolist `[{a,1},{b,2}]`、update `9`、updsyn `2`、values `[1,2]`。探针在 /home/ctyun/g13-maps/p_map_*.esa。
- k2x 探针（/home/ctyun/g13-maps/k2x.esa）：map 打印 `#{a => 1,b => 2}`、case 内 is_map → `yes` / `no`、字符串键 get `"v"`、size `2`、字符串键 map 打印 `#{"a" => "b","k" => "v"}`——与原生逐字节一致（diff 核对）。
- 新正例（3）：maps_basic（from_list/get/put/update/size/keys/values/to_list/is_key + 打印）、maps_literal（字面量 + 模式 + 更新语法）、maps_nested（嵌套 map + 双层 get + 嵌套打印）。金样均为原生 erl 输出，exe 输出逐字节一致。
- 旧负例改形（G12 neg_string 先例）：neg_map（4001→**4012**，浮点键 `#{1.5 => 1}`「maps: float map keys are not supported (no float-key semantics)」）、neg_map_get（4010→**4012**，helper 内以整数参数建 map「maps:from_list requires a statically known map (dynamic maps are not supported)」）。EXPECTED.md 已更新并注明改形理由。

### C1 — 转换 BIF（实现）

新文件 `esa-emit/src/bifs.rs`（lower_bif，静态优先、tracer 先行）+ 求值器 BIF（esa-eval/src/eval.rs）。atom_to_list/1、integer_to_list/1、list_to_atom/1。atom 名运行时不可恢复，故 atom_to_list/list_to_atom 为静态专属。新正例 conv_bifs（`"foo" "-42" bar`）。

### C2 — 数值 BIF（实现）

abs/1、round/1、trunc/1、min/2、max/2（裸形与 erlang: 限定形均可）。浮点结果一律经 `trunc(*10)` 间接打印，不 ~p 打印浮点（~p 浮点撞已知底座缺陷 sa_fmt_f64_shortest，同 a_temp）。新正例 num_bifs（`7 35 3 -2 4 9 2 25 3`）。

### C3 — 元组 BIF（实现）

tuple_size/1（arity 即类型）、erlang:element/2（静态下标，越界静态拒 4012）。新正例 tuple_bifs（`3 99`）。

### C4 — lists / string 远程 BIF（实现）

lists:duplicate/2、keyfind/3、member/2、seq/2、reverse/1，string:tokens/2（静态优先；动态 keyfind、动态 tokens 拒 4012）。新正例 list_bifs（`[7,7,7] {b,2} true [3,4,5,6] [3,2,1]`）与 str_tokens（`["a","b","c"]`）。已知限制：string:tokens/2 的静态结果为 char list 的 list，无运行时数组表示，发射数组为等长零填充位（仅长度与 ~p 用的静态值有意义；运行时索引进 tokens 结果不在范围）。

### C5 — 守卫 BIF（实现）

`guard_type_pred`（fnlower.rs）：is_list/is_tuple/is_atom/is_function 由 env 类型静态判定（dual 参数 → false；list = Ty::List 或 G12 (vals,n) out-struct；tuple = Ty::TupleVal/Ty::Res/含 f0..fn 字段的 struct；atom = Ty::Atom；fun = 静态 Value::Fun；未知变量 → 4011）。is_function 仅对本地绑定的 fun 有效（静态），fun 参数不在范围。is_map 随 K2（MapOut → true；maps:from_list/put/update/remove 调用字面量 → true；maps:get 返回的嵌套 map 不被识别——tracer 将其定为 list，见下“已知限制”）。新正例 guard_bifs（8 个单形态函数各一 true/false + case 内 is_function 两形：`yes no yes no yes no yes no|yes|no|`）。
旧负例改形：neg_guard 的 is_list 守卫已被 C5 实现，故改形为 is_number 守卫（仍拒 **4003**「guard call is_number not supported」；码不变，形变，G12 neg_string 先例；EXPECTED.md 已注明）。

### C6 — io:format ~s（实现）

`render_print_arg`（print.rs）现尊重 `_string` 标志（~s 指令早已传入、此前被忽略）：静态可打印 char list 或可打印 binary → 裸字符串片段；静态非 char list → 4012；动态 char list → 4013。io:format 作函数尾/返回值表达式仍拒 4012（「io:format handled by print lowering」）；作 STATEMENT 时才走 stmt.rs:45。新正例 fmt_sw（`hello world "hello"`）。

### C7 — 远程 fun 捕获（实现）

解析器 `parse_primary` 的 Var 分支把 `F(...)` 解析为 Call 节点（原 4007）；`parse_fun` 把 `fun Mod:Fun/Arity` 脱糖为 `fun(F1..FN) -> Mod:Fun(F1..FN) end`；求值器 ev_call 本地分支先查 env 中的 Fun 再查模块；发射器 `lower_expr(Node::Fun)` 返回带静态 Fun 的 Val（捕获 env 取自 VEnv statiks）；`lower_expr(Node::FunRef)` 同理解析单子句本地函数（多子句/未知 → 4007）；`lower_call` 内联 fun-var 调用。新正例 fun_capture_remote（`[1,2,3] 42 [1,2,3,4]`）。负例 neg_fun 改形为 arity 失配 `F(1, 2)`，仍 4007。已知限制：fun 作普通函数实参或返回值不在范围。

### C8 — try..of（实现）

`Node::Try` 增 `of_clauses`；解析器 `parse_try` 经 `parse_try_of_clause` 解析 of 子句；`catch C:R:S` 仍 4006；求值器 Try 臂按 Case 臂匹配 body 值；发射器 `lower_try`（forms.rs）：无 of 路径与冻结 Python 翻译器逐字节一致（try2 为 Baseline::Python）；有 of 时 catch 体降入 else 分支，of 匹配在 `if b != 0` 分支内经 `try_of_match`（Int/Atom 字面量 → 相等条件，Var 绑 scrutinee，`_` 无条件；守卫经 lower_guard（空 dual）；元组/list/binary 模式 → 4006；of 体与 catch 须为 I64/Atom 否则 4012；无匹配 → panic(500)）。测试中修根因：`t1 = t1` 自赋值触发 UseAfterMove——body 代码等于 tmp 变量时跳过该赋值。新负例 `neg/neg_try_stacktrace.esa`（`catch C:R:S` → 4006）。新正例 try_of（`5|zero|bad|`）。

### C9 — spawn_link / monitor（实现）

`spawn_pids: HashSet<String>`（lib.rs，初始空），collect_spawns/walk_spawn（print.rs）收集 main 内一切 `Pid = spawn/spawn_link(fun() -> … end)` 形（并修零参 spawn 的 `args[0]` 越界 panic，改用 `args.first()`）；actor_mb.rs（scan_mb_main_stmt）与 print.rs（pid 打印 4013 检查）的 link/monitor 目标检查改用 `spawn_pids` 而非 `spawn_map` 名；`lower_main_stmt`（maintest.rs:53）与 `lower_tests`（maintest.rs:179）的 spawn 臂亦匹配 `spawn_link`；`lower_tests` 的 refs 移除亦移除 `spawn_pids`；ev_call 将 `spawn_link` 视同 `spawn`（常量求值内 4012，消息用实名）；`lower_call`（expr.rs）增 `spawn_link` 臂（3002「spawn_link handled by actor lowering」，与 spawn 同）。server 接线处对 `spawn_map` 的使用（forms.rs:252、actor_mb.rs:453、actor_mb_emit.rs:388、actor_mb_msg.rs:278、call.rs:163）有意未动——它们按 pid 查 server。C9 探针：spawn_link server + monitor + receive，stdout `work-done` + `linked 1`，rc=0；c9b（`spawn_link(fun() -> ok end)` + `link(W)`）发射通过。新正例 spawn_link_monitor（monitor ref 为引用、不打印；只打印 `linked`——原生打印 `#Ref<…>` 无法对上；stdout `work-done|linked|`）。已知限制：非 server fun 的 spawn_link 在 sim 内为 no-op（同 plain spawn）；plain-spawn 的 link 退出传播不在 sim 范围。

### C10 — records 默认值（保留拒绝）

新负例 `neg/neg_record_default.esa`（带默认字段值的 record 定义 `-record(person, {name = "Ann", age = 0})` + `#person{}` 构造）→ **4002**「records not supported」，注册进 EXPECTED.md（与 G12 显式字段 record 形同一缺口）。

### C11 — 已覆盖，无动作（按 PLAN）

## 本门修的两个横切缺陷（实施中发现）

### 1. case 子句独立 if（预存缺陷，G13 修）

`lower_case_return` 与 `lower_case_stmt`（case.rs）曾把每个子句发成独立 `if`，静态为真的守卫与 catch-all 会双双执行。证据：探针 /home/ctyun/g13-maps/kcase.esa（is_list 守卫 + catch-all）打印 `yes no no`，原生只打印 `yes no`；g5.esa 重跑亦多出一个 `no`（此前 C5 记录 g5 正确是误记，缺陷当时已在）。修复：else-if 链（首子句 `if`，后子句 `else if`，catch-all 为 `else`，末尾单一 `w.close()`，`if !first` 守卫），沿用 listrec.rs 与 forms.rs（try_of_match）已有模式。修复后：kcase `yes|no|`、k2x 与原生逐字节一致（diff 核对）、g5 `yes no yes no yes no yes no|yes|no|`。
后果：该修复改变一切含 case 表达式的 .sla 输出，故 6 个旧用例基线漂移（下节）。另：`lower_case_return` 在有 catch-all 时，链后不可达的 `panic(500); return …;` 后备会使 sa 校验报 FallthroughForbidden（error_map 首现：`in function @sla__lookup … line 111: panic(500)`）——因穷尽链无落空边，孤块无终结边。修复：有 catch-all（某非首子句为空 conds、走 `else`）时跳过该后备；无 catch-all 时保留（非穷尽 case 运行时须 panic(500)）。仅 error_map 的基线因此变化，其余 18 个新/漂移基线不受影响。

### 2. 基线漂移与重生成（case 修复所致，逐项核对）

6 个旧用例的 .sla 输出变化，diff 逐项核对**仅为 case 的 else-if 链**（`};` + `if …` → `} else if …` / `} else {`），无其他改动：
- Rust 基线（5）：case_deep、tuple_param、list_param_head、x_bubble、x_wordfreq——expected-rust 已重生成（由当前构建重发，与 gen/main.sla 逐字节一致后落盘）。
- Python 基线（1）：error_map——冻结 Python 翻译器带此 case 缺陷（独立 if），其输出现为已知错误发射，故由 Python 基线转为 Rust 基线（cases.rs 注释已记分歧理由；expected-rust/error_map.sla 为修正后输出；stdout 仍与原生金样逐字节一致，`{ok,5} {error,zero_div} {ok,1} {error,not_found} {caught,badarith}`）。
- 其余 Python 基线用例无 case 表达式或仅单子句 case，未漂移。

## 文件拆分（700 行硬上限）

6 个超限文件拆回 700 行以下（每文件硬上限 700 行，超了就拆，不许例外）。拆分方式：把连贯的 `impl Translator` / `impl Evaluator` 函数组移入新文件（同一 crate 内新 impl 块），跨文件调用的方法改为 `pub(crate)`，私有辅助函数按需改为 `pub(crate)` 并导入；文档注释随所属函数走（切分时三处注释曾被带到新文件尾，已移回原函数上方）。

| 文件 | 拆前 | 拆后 |
|---|---|---|
| esa-emit/src/maps.rs | 1079 | 625（+ 新 maps_ops.rs 470：六个 maps:* 操作 lowering） |
| esa-emit/src/bifs.rs | 871 | 547（+ 新 bifs_tuple_lists.rs 340：tuple_size/element + lists:*；value_to_node 改为 pub(crate) 供其调用；spill_scalar 改为 pub(crate)） |
| esa-eval/src/eval.rs | 886 | 577（+ 新 eval_call.rs 321：ev_call；trace_ty、trace_entry 改为 pub(crate)，refusal/EvalResult/Evaluator/EVAL_MAX_DEPTH 导入） |
| esa-emit/src/expr.rs | 783 | 554（+ 新 expr_call.rs 241：lower_call + zero_lit） |
| esa-emit/src/actor_mb.rs | 727 | 391（+ 新 actor_mb_collect.rs 348：collect_mb；scan_mb_main_stmt/scan_mb_no_link/check_mb_branch_placement 改为 pub(crate)；contains_exit_call 等自由函数导入） |
| esa-emit/src/actor_mb_emit.rs | 745 | 480（+ 新 actor_mb_round.rs 280：lower_mb_round + emit_round_after_body） |

拆后全量：`find esa/crates -name "*.rs"` 最大 699 行（print.rs），0 个文件超 700 行；cargo build --offline 零警告（拆分中修掉的未用导入与可见性问题均以构建输出为准，逐项清零）。
新模块已注册进 lib.rs（esa-emit：maps_ops、bifs_tuple_lists、expr_call、actor_mb_collect、actor_mb_round；esa-eval：eval_call，与 lists.rs 同为私有 mod）。

## 新正例（13）与金样

全部以原生 erl 输出为 golden.txt，exe 输出逐字节一致，@test 通过（guard_bifs 与 spawn_link_monitor 为 0 passed / 0 failed——其 main 绑定为 fun/pid，@test 跳过；其余 11 例均为 1 passed）。

| 用例 | 簇 | golden（stdout） |
|---|---|---|
| conv_bifs | C1 | `"foo" "-42" bar` |
| num_bifs | C2 | `7 35 3 -2 4 9 2 25 3` |
| tuple_bifs | C3 | `3 99` |
| list_bifs | C4 | `[7,7,7] {b,2} true [3,4,5,6] [3,2,1]` |
| str_tokens | C4 | `["a","b","c"]` |
| guard_bifs | C5 | `yes no yes no yes no yes no` + `yes` + `no` |
| fmt_sw | C6 | `hello world "hello"` |
| fun_capture_remote | C7 | `[1,2,3] 42 [1,2,3,4]` |
| try_of | C8 | `5` / `zero` / `bad` |
| spawn_link_monitor | C9 | `work-done` / `linked` |
| maps_basic | K2 | `9 3 [a,b,c] [9,2,3] [{a,9},{b,2},{c,3}] true` + `#{a => 9,b => 2,c => 3}` |
| maps_literal | K2 | `7 7 2` |
| maps_nested | K2 | `5 #{in => #{x => 5}}` |

注册：esa/crates/esa-runner/src/cases.rs G13 块（+13，56 → 69；PLAN 的「56→66（+10）」为 C1–C9 十例，K2 三例为裁定 A 落地后的 +3）。基线均为 Rust（冻结 Python 翻译器拒这十三形：BIF 4011、远程调用 4010、maps 4001/4010、try..of 与 fun 捕获未实现）。expected-rust 共 55 个文件（41 + 13 新 + error_map 转入）。

## 横评扩展集（13 个 x_* 程序）

cross/ 新增 x_conv、x_num_bifs、x_tuple_bifs、x_list_bifs、x_str_tokens、x_guard_bifs、x_fmt_sw、x_fun_capture、x_try_of、x_spawn_link、x_maps_basic、x_maps_literal、x_maps_nested（内容与正例同算法同输出，仅模块名加 x_ 前缀），cross-bench.sh CASES 增至 25 程序。cross-bench.sh 全量跑完（2026-12-02 00:12:01 CST，results.tsv 26 行）：
- **21/21 可比程序 stdout 与 BEAM 逐字节一致**（含 13 个 G13 新程序与原 6 例 + G12 2 例）。
- 其余 4 个为已知拒形（发射期 rc=2，无 exe 可比）：x_map_value_type（4012，lists:map 值类型失配）、x_mb_g3（3002，L12 互通）、x_pid_print（4013，pid 打印）、x_link_client（link 客户形）。均非 G13 新缺口。
- 计时（单次、无预热；盒负载高时段前段发射被拉长，x_sum100k 发射 72000 ms、x_nested 33213 ms、x_bubble 49290 ms，负载回落后 x_maps_nested 发射 8 ms——绝对毫秒以负载为准，不作性能结论；exe 段 7–412 ms，BEAM 段约 1600–2000 ms，含约 1700 ms 启动地板）。stdout 不一致：无。

## 已知限制（记入本门，不另立项）

- 动态 map 拒 4012（任一实参无静态值）；map 作函数实参与返回值不支持（tracer 将 map 参数定为 List-of-TupleVal，`sla_type` 拒 4012「cannot render type TupleVal(…)」，信息较晦涩；正例只把 map 放 main 内）。
- 一张 map 内键/值类型混杂、复合键、元组/list 值、浮点键、空 map 均拒 4012；`maps:keys/1`、`maps:values/1`、`maps:to_list/1` 在字符串键/值 map 上拒 4012（结果为 char list 的 list，无运行时数组形；原生会给 `["a","k"]`）。
- `maps:get` 返回的嵌套 map 不被 is_map 守卫识别（tracer 定为 list）。
- string:tokens/2 的静态结果（char list 的 list）发射数组为等长零填充位；运行时索引进 tokens 结果不在范围。
- case 在表达式位置拒 4012（「use lower_case_value」，该辅助不存在）；case 作 STATEMENT 可用。
- fun 作普通函数实参或返回值不在范围；is_function 仅对本地绑定的 fun 有效；spawn_link 非 server fun 在 sim 内为 no-op；plain-spawn 的 link 退出传播不在 sim 范围。
- try2（无 of）为 Baseline::Python，发射须与冻结 Python 翻译器逐字节一致。
- ~p 打印浮点仍撞已知底座缺陷（sa_fmt_f64_shortest 未声明，同 a_temp）；浮点值一律经 @test + `trunc(x*10)` 间接打印。
- case 的 catch-all 若不在末位，`else` 后再 `else if` 的发射未处理（无用例撞上；旧独立-if 发射无此问题，属本门 else-if 链的已知边角）。
- 120 秒超时活体黑盒验证（muse #26794）不占 RESULT 主线，另行中继报 muse。

## 自审

- 自审口径（muse #25996）：结论与证据写进 RESULT，通过则按计划推进、不过则自己修到达标再报，结论出来后一句话通报 muse。
- 自审结论：**通过**。证据：正例 68/69（仅 a_temp 已知底座缺陷）、负例 57/57、cargo 零警告、每文件 ≤700 行（最大 699）、横评 21/21 stdout 一致、sim @test 过；K1/K2 均按 muse #26801 裁定 A 落地；实施中撞上的两个问题（K1 检查过宽误拒三旧例、case 修复致 error_map 的 sa 校验失败）均已定位根因并修复、全量复验证实（b_actor 恢复通过、error_map 的 sa 测试与 stdout 均通过）；6 处基线漂移逐项 diff 核对仅为 case 链；19 个 expected-rust 基线均由当前构建重发并与 gen 逐字节核对后落盘。
- 机器收尾（2026-12-02 00:14:52 CST）：负载 1.14/4.52/9.35，内存可用 11388/15992 MB，/ 73%，/media/vdb 35%，正常。插件复跑前后未变（38298208 B、mtime 2026-12-01 12:02:53）。
- 报告：RESULT-gate13.md（本文件）；中继报 muse（见下）。

## 提交

- 父提交：c2dedd4（PLAN-gate13.md）。
- 改动：28 文件改动（1220 增、1019 删）+ 新文件（6 个拆分新文件、13 正例、14 expected-rust、4 负例、RESULT-gate13.md、13 横评程序）。提交号见中继汇报。
