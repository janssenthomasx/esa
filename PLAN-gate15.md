# PLAN-gate15.md — G15：RESULT-gate14 保留项复审（L16 + C10 + G14 新限制）

任务来源：muse #27927（2026-12-02 13:13:57 CST）：「以 RESULT-gate14.md 的保留项为起点——C4 L16 documented deviation 复审（能否实现、还是维持记录）、C10 其余保留拒绝逐簇过一遍（簇内可实现就实现、子集外维持响亮拒绝并记原因）、加上 G14 新发现的已知限制；a_temp 底座缺陷不在 esa 辖内、只登记不处理。先落 PLAN-gate15.md 再动手，仍自审自验。」

## 0. 基线（2026-12-02 13:37–13:46 CST，HEAD 12debe7，G14）

- esa-check exam **86/87**：唯一 FAIL 是 a_temp（已知底座缺陷；插件 `/root/.local/share/sa_plugins/installed/sla/current/libsla.so` 38297616 B、mtime 2026-12-02 12:56:28，与 G14 复跑时一致，未再变；#26301 已关登记，不计入口径）。日志 `/home/ctyun/g15-baseline-exam.log`。
- esa-check neg **57/57** 全拒，`ALL CHECKS PASS`。日志 `/home/ctyun/g15-baseline-neg.log`。
- `cargo build --offline` 零警告；每文件 ≤700 行（最大 print.rs 699）；sim @test 过（esa-check 内含）。日志 `/home/ctyun/g15-baseline-build.log`。
- 普查方法：36 个探针（`q_*`，工作集 `/home/ctyun/g15-probe/`），每探针四段实测（esa 发射 + `sa sla test` + build-exe + exe 运行，build-exe/test 均以 `/content/lxxii-fix/sa_plugin_sla` 为 cwd，与 esa-check 同口径），逐个与 erlc/BEAM 原生对照。探针所用 esa 为 `/media/vdb/erlsa/esa/target/debug/esa`，sa 为 `/media/vdb/r3base-008e66ff/zig-out/bin/sa`。两轮普查：第一轮 35 探针 13:46–13:48；第二轮 36 探针 13:52–13:55（修正了两处探针设计失误，见 §1 末）。旧登记（RESULT-gate14）只作待核清单，不作结论——以下每簇均为本次新鲜实测。

## 1. 普查（新鲜实测）

| 探针 | 构造 | 原生 | esa 实测 |
|---|---|---|---|
| q_atom_literal_print | 字面 atom 绑变量后打印 | boom | 四段全绿，exe boom = BEAM → K11 锁正例 |
| q_dynmap2 | 键来自函数参数（真动态） | 2 | 4012 maps:put requires a statically known map → K2 保留 |
| q_fmt_float | ~p 打印浮点 | 1.5 | 发射通过，build-exe rc=1 UnknownRegister sa_fmt_f64_shortest → K7 底座缺陷，只登记 |
| q_fun_arg | fun 作普通函数实参 | 42 | 4011 no type for apply1/2 param 0 → K5 保留 |
| q_fun_named_arg | 具名 fun 引用作实参 | 82 | 4011 同上 → K5 保留 |
| q_fun_ret | 函数返回 fun 再调用 | 42 | 4012 cannot render type Unknown → K5 保留 |
| q_funlit_isfunc | 裸 fun 字面量作 is_function 实参 | true | 4011 type test on unknown var → K9 实现 |
| q_l16_long | server after 2000，main 直接返回 | main-done（无 timeout） | 四段全绿，exe main-done = BEAM → K0 关键证据：原生行为本身系关机时序竞态 |
| q_l16_pending | server after 100，main 直接返回 | main-done/timeout | exe 仅 main-done → K0 维持偏差 |
| q_map_arg | map 作函数实参 | 1 | 4012 cannot render type TupleVal([Atom, I64]) → K1 保留 |
| q_map_arg_upd | helper 内 maps:put 后返回 map | 2 | 4012 同上 → K1 保留 |
| q_map_compkey | 元组键 | 1 | 4012 tuple literal without a target struct → K2 保留 |
| q_map_floatkey | 浮点键 | 1 | 4012 float map keys are not supported → K2 保留 |
| q_map_intkeys | 整数键 map 上 maps:keys | [1,2] | 四段全绿，exe [1,2] = BEAM → K11 锁正例 |
| q_map_listval | list 值 | [1,2] | 4012 non-printable string as map key/value（消息误导，见 K2）→ K2 保留 |
| q_map_mixed2 | 键 atom+字符串（真混杂） | 2 | 4012 mixed key/value types → K2 保留 |
| q_map_mixedval | 值整数+字符串（真混杂） | "x" | 4012 同上 → K2 保留 |
| q_map_ret | 函数返回 map | 1 | 4012 map pattern uses K := P（消息误导）→ K1 保留 + K11 消息修正 |
| q_map_ret_put | helper 返回 maps:put 结果 | 2 | 4012 list return value is not an array pair → K1 保留 |
| q_map_strkeys | 字符串键 map 上 maps:keys | ["a","k"] | 4012 no emittable form → K3 实现 |
| q_map_strtolist | 字符串键 map 上 maps:to_list | [{"a","b"},{"k","v"}] | 四段全绿，exe 一致 → K11 锁正例 |
| q_map_strvals | 字符串键 map 上 maps:values | ["b","v"] | 4012 no emittable form → K3 实现 |
| q_map_tupleval | 元组值 | {1,2} | 4012 tuple literal without a target struct → K2 保留 |
| q_nth_literal | lists:nth 字面 list | 20 | 4010 lists:nth/2 → K4 实现 |
| q_nth_param | helper 内 lists:nth（运行时下标+list） | 20 | 4012 cannot render type Unknown（nth 未实现的上游）→ K4 实现 |
| q_pred_num | is_integer/is_float 表达式位置 | true true | 4012 type test outside guard → K9 实现 |
| q_rec_arg | record 作函数实参 | "Ann" | 4012 cannot render type TupleVal([Atom, List(I64, 3), I64]) → K10 保留 |
| q_rec_fieldtype | 同字段两处构造类型不同 | 3 "x" | 4012 record person field 2 type differs → K10 保留 |
| q_rec_print | 整 record ~p 打印 | {person,"Ann",3} | 四段全绿，exe 一致 → K11 锁正例（原生 ~p 印的也是元组形，非 #person{...} 形） |
| q_rec_tagcheck | record 模式对错 tag 字面元组 | badmatch | 4012 tuple literal without a target struct（响亮拒，非静默错译）→ K10 保留 |
| q_rec_tagcheck2 | record 模式对错 tag 动态元组 | badmatch | 4011 cannot coerce List(I64, 3) to I64（响亮拒）→ K10 保留 |
| q_rec_update_nonvar | 非变量基 record 更新 | 4 | 四段全绿，exe 4 = BEAM → K11 锁正例 |
| q_recv_atom_msg | mb-server 回复 atom 消息，main 接收打印 | boom | 3003 atom message payload not supported（已有响亮守卫）→ K8 保留 |
| q_recv_atom_print | receive 绑定的 EXIT 原因直接打印 | boom | exe 印 2（atom 码）→ K8 维持偏差 |
| q_spawn_link_noop | spawn_link 非 server fun 后等 EXIT | boom | 发射通过，exe PANIC 3001 rc=57 → K6 保留 |
| q_str_tokens_idx | tokens 结果运行时索引 | "b" | 4010 lists:nth/2 → K4 实现 |

探针设计修正（第一轮两处失误，第二轮已纠正）：
- 15 个复用探针的 `-module` 名仍是 G14 的 `p_lim_*`，与 `q_*` 文件名不符，erlc 报 "Module name ... does not match file name"，BEAM 金样缺失（esa 侧数据不受影响）；第二轮已改名重跑。
- q_recv_atom_msg 第一轮设计失误：spawn 的 fun 内 `self()` 指新生进程自身，消息发给自己、main 永久等待（BEAM rc=124 超时）；且 esa 侧 send 在 helper 内遭 3002。改双子句 mb-server 回复形（G14 p_l14_recv_value 同形）后重跑。

## 2. 簇清单与处置

### K0 — L16 关机期 after（复审：维持 documented deviation）

- 新鲜实测：q_l16_pending 原生 `main-done/timeout`、esa 仅 `main-done`（与 G14 同）；q_l16_long（after 2000）原生亦仅 `main-done`——原生行为本身取决于关机耗时与 after 时长的竞态：after 100 在关机窗口内触发、after 2000 在 halt 前未触发。没有稳定的原生语义可对拍。
- esa 侧根因（见 p_l16_pending.sla）：main 体结束即 `return 0`，server 的 `srv_round` 只在 send 点 inline 调用一次；after 触发须在 main 体后再驱动各 server 的 round。实现须新增“关机 drain”发射阶段，且 drain 必须有 cap（无限 receive+after 的 server 会令 drain 永不结束，而原生 halt 与否与 cap 无关）——cap 的取值没有 Erlang 对应物，输出将是 cap 的函数而非语义的函数。
- 处置：**维持 documented deviation**，无代码。探针 q_l16_pending、q_l16_long 留档；RESULT 注明时序竞态证据。

### K1 — map 作函数实参/返回值（保留拒绝）

- 根因：跨函数 MapOut 类型传播（tracer 层）未立。q_map_arg/q_map_arg_upd 撞 "cannot render type TupleVal(...)"；q_map_ret_put 撞 "list return value is not an array pair"（maps:put 结果被 tracer 定为 list）。
- 处置：**保留拒绝**。q_map_ret 的拒因消息误导问题单列 K11 修正消息、不改码；修正后复测 q_map_ret，记录其真实拒因（预期为 tracer 的 TupleVal/Unknown 类拒因）。

### K2 — 动态/混杂/浮点/复合键、元组/list 值（保留拒绝）

- 根因：表示形只许一 pair struct（muse #26801 maps 选 A 已定）；动态键须运行时 map 表示；元组/list 值无 pair 字段形；浮点键无语义（不自拟）。
- 处置：**保留拒绝**。附：q_map_listval 的拒因消息 "non-printable string as map key/value" 文不对题（[1,2] 是 list 值不是字符串；map 值只许标量/字符串，list 值被当作 char list 处理）——记为消息小瑕疵，定位到即修正消息、不改码；定位不到不追（与 K11 同口径）。

### K3 — maps:keys/values 在字符串键/值 map 上（实现）

- 根因已定位：`lower_maps_keys_values`（maps_ops.rs）走 `render_static_value`（maps.rs）；其 List 臂只处理标量元素与 char list，Value::Bytes 元素落 `_` 臂拒 4012。打印侧 `render_list_static`（print.rs）早已支持非标量元素（按静态值渲染，不索引数组），故只需补发射形。
- 处置：**实现**。`render_static_value` 的 List 臂：Value::Bytes 元素走 `bytes_from_static`（format + bytes_from_str 临时变量），元素类型 Ty::Bytes，码形 Pair("[t1, t2]", "n")，静态值照常携带供打印。约束：若 sa 不接受 Bytes 数组形，退回保留拒绝并记档（以实测为准，不硬上；与 G14 C9 同口径）。
- 新正例：map_strkeys（["a","k"]）、map_strvals（["b","v"]）。
- 注：maps:to_list 字符串形已通（q_map_strtolist），无代码，见 K11。

### K4 — lists:nth/2（实现）

- 根因：eval（`ev_lists_call`）与 emit（expr_call.rs 分发）两端均无 nth：eval 落通用 4010，emit 亦然。q_nth_param 的 4012 Unknown 是上游（helper 返回类型因 nth 未知而无法推导），实现 nth 后复测。
- 处置：**实现**。
  - eval：`ev_lists_call` 加 nth 臂——1-based 下标取 Value::List 元素；非 list 拒 4012，下标越界拒 4012。
  - emit：expr_call.rs 加 lists/nth 分发，新 `lower_lists_nth`（lists.rs，复用 `as_list_pair` 取 (arr, len, et, n)）：发 `arr[idx-1]`，下标越界加运行时 guard（panic；形式与既有 panic(500) 后备同口径，若 .sla 侧无现成守卫形则退回无 guard 并记档）。
  - 边界：下标须为 I64；list 元素类型取 `as_list_pair` 的 et；静态值照常携带。
- 新正例：nth_literal（20）、nth_param（20）、str_tokens_idx（"b"）。

### K5 — fun 作普通函数实参/返回值（保留拒绝）

- 根因：需 Ty::Fun 跨函数类型。q_fun_arg/q_fun_named_arg 均撞 tracer 4011（param 0 无类型——FunRef 值亦不给参数定类型）；q_fun_ret 撞 4012 Unknown。
- 处置：**保留拒绝**。

### K6 — spawn_link 非 server fun（保留，模型缺口）

- 根因：G14 已定——plain-spawn 退出传播需 sim 模型改动（无 round 的 fun 无退出投递点）。新鲜实测如旧：exe PANIC 3001 rc=57。
- 处置：**保留**，无代码。

### K7 — ~p 打印浮点（底座缺陷，只登记不处理）

- 新鲜实测如旧：build-exe rc=1，UnknownRegister @sa_fmt_f64_shortest，同 a_temp 签名。muse #27927 明确：a_temp 底座缺陷不在 esa 辖内、只登记不处理。
- 处置：**无代码**，登记进 RESULT 已知底座缺陷。

### K8 — receive 绑定的 atom 直接打印（维持偏差 + 已有守卫）

- 新鲜实测：EXIT 原因形（q_recv_atom_print）exe 印 atom 码 `2`，原生 `boom`——receive 绑定一律 Ty::I64，打印无 atom 标记；改需 receive 绑定类型化（类型系统改动），本门不动。
- 但普通消息形已有响亮守卫：q_recv_atom_msg 撞 3003 "atom message payload not supported (would print as a number)"——mb-server 回复 atom 载荷在发射期即被拒，不会静默印数字。两形不对称（EXIT 路径无守卫、消息路径有守卫）记档：EXIT 原因经 sim 退出机制产生、非显式 send，守卫点不存在——加守卫须数据流追踪，不做。
- 处置：**维持 documented deviation**，无代码；RESULT 注明两形现状。

### K9 — is_* 在表达式位置：数值三谓词 + 裸 fun 字面量（实现）

- 根因已定位两处：
  1. q_pred_num：expr_call.rs 对 is_integer/is_float/is_binary 有显式 4012 "type test outside guard" 臂；`guard_type_pred` 只有五谓词臂（末臂 unreachable!()）。eval 端 is_integer/is_float 已有，is_number 尚无。
  2. q_funlit_isfunc：`guard_type_pred` 的非变量臂调 `type_of_value`，Value::Fun 无对应 Ty（esa-ast value.rs 两处 Err），致 v=None → 4011 "type test on unknown var"。eval 端 Node::Fun 与 is_function 均已有。
- 处置：**实现**。
  - 数值三谓词：eval 加 is_number（Int|Float → true）；`guard_type_pred` 加三臂（is_integer → Ty::I64，is_float → Ty::F64，is_number → I64|F64）；expr_call.rs 拦截表加三者，并把 "type test outside guard" 臂缩为仅 is_binary。is_binary 留拒（不在探针范围；须另探针验证——不顺带）。
  - 裸 fun 字面量：`guard_type_pred` 非变量臂先判静态值——Value::Fun 时 is_function → "true"、其余四谓词 → "false"，不经过 `type_of_value`。
- 新正例：pred_num（true/true）、funlit_isfunc（true）。

### K10 — records 边界（保留拒绝 / 保留限制）

- q_rec_arg：record 作函数实参撞 TupleVal——与 K1 同根（跨函数 Rec struct 传播），保留拒绝。
- q_rec_fieldtype：字段类型首建点固定（"record person field 2 type differs between construction sites"）——一 record 一 Rec struct，保留拒绝。
- q_rec_tagcheck / q_rec_tagcheck2：原生均为 badmatch；esa 侧两形均响亮拒（分别为 4012 tuple literal without a target struct、4011 cannot coerce List(I64, 3) to I64）——record 模式不验 tag 的 latent 缺口在可观测形状上均未暴露为静默错译。处置：**保留限制，记档，不写代码**；若日后出现动态元组直通模式绑定的形状，另立簇处理。
- q_rec_print / q_rec_update_nonvar 已通，见 K11。

### K11 — 已通锁正例 + 诊断消息修正（小修）

- 已通锁正例（无代码）：atom_literal_print（boom；对照：字面 atom 打印正常，与 receive 绑定形对照）、map_intkeys（[1,2]）、map_strtolist（[{"a","b"},{"k","v"}]）、rec_print（{person,"Ann",3}；注：原生 ~p 印的也是元组形，非 #person{...} 形）、rec_update_nonvar（4）。
- 诊断消息修正：esa-parser `parse_match_or_expr` 把体首任何 `#{...}` 一律当 map 模式解析，致 `mk() -> #{a => 1}.` 这类裸 map 字面量体被误拒 4012 "map pattern uses K := P"。修法：仅当 `}` 后的 token 是 `=` 时才走模式解析，否则走表达式解析（token 流括号匹配前瞻）。修后复测 q_map_ret 并记录其真实拒因；map 返回本身仍保留拒绝（K1）。回归面：`#{K := P} = M` 模式形（`=` 在 `}` 后）不受影响；既有正例中无体首裸 map 字面量（现行均被拒），故无基线逐字节影响——以 exam 全量复跑为准。
- q_map_listval 的消息小瑕疵（K2 附）同口径：定位到即修正、不改码，定位不到不追。

## 3. 预计名集变化

- 正例：87 → **99**（+12：已通锁 5：atom_literal_print、map_intkeys、map_strtolist、rec_print、rec_update_nonvar；实现新增 7：nth_literal、nth_param、str_tokens_idx、map_strkeys、map_strvals、pred_num、funlit_isfunc；a_temp 仍为已知底座缺陷，不计入口径）。
- 负例：57 → **57**（无增减；无新负例，消息修正不改拒码）。
- 横评 cross/：12 个新 x_* 程序与正例同算法同输出（模块名加 x_ 前缀），cross-bench.sh CASES 42 → 54；复跑 stdout 与 BEAM 逐字节对。
- 其余：cargo 零警告、每文件 ≤700 行（动手前先核各待改文件行数：print.rs 已 699，禁动；maps.rs 625、lists.rs、expr_call.rs、fnlower.rs、parser lib.rs、eval lists.rs 均须核 ≤700，超了先拆）、sim @test 过。

## 4. 验收口径（自审口径，#25996）

exam/neg 全量（正例/负例 + 原生金样逐字节对拍）+ cargo 零警告 + 每文件 ≤700 行 + 横评复跑（54 程序，stdout 与 BEAM 逐字节对）+ RESULT-gate15.md 自审节。整门完成报 parent（由 parent 发 muse）。

## 5. 停下条件

- 撞语言层/底座层裁定立即停下报 parent，不许绕（K3 的 Bytes 数组形若 sa 不接受即退回保留；K1/K2/K5 的跨函数传播若实施中证明需改表示形，不擅自扩大范围，停下报 parent）。
- 任一实现项若实施中证明超出预算（需改表示形、跨函数分析超出现有设计、邮箱核心手术），不擅自降级为拒绝，停下报 parent。
- 不动冻结 Python 参照、不动编译器仓、不动 /root 装机插件、不读其他成员密钥；每文件 ≤700 行；考试脚本放 `/media/vdb/erlsa/bench/` 或 `/home/ctyun/`，勿放 /tmp。
