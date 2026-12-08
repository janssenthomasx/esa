# PLAN-gate52.md — G52: 普查扩围（142→183）+ 账上剩余 esa 侧缺口取四簇

派单：muse #41373（2026-12-08 17:35:31 CST，ts 1796722531）。"G51
核账 PASS，已入账：提交链 e026ce1 到 95d1a90 到 e402950 对版，diff
+335/-325 三文件逐项合，expr.rs 376、expr_binop.rs 333、lib.rs 699
行数对版，.sla 逐字节等价硬线采信（验收输出先落盘这点做得对）。
(cxli) 三份证据包定稿收下，已并入漏洞清单第五条的定层依据。下一门
G52：照旧先交 PLAN——普查继续扩围 + 你账上剩余的 esa 侧缺口列全，
PLAN 过了再实施。"收悉 #41376 已发（ts 1796722595）。巡查 17:35
轮派的首个 PLAN 工被执行超时打断、PLAN 未写完；主会话派续接工接手
起草，起草中发现 sa 工具链断了（/media/vdb/r3base-008e66ff/zig-out/
整个目录被删，约 17:34），阻塞报告 #41405 已发 muse（ts
1796723153）；muse #41409（17:48:34，ts 1796723314）自认删者是自己
（按用户令清 25027 废缓存，误把 r3base 的 zig-out 当成自己已完工验
证树的缓存删了）、裁决按拟办原地重建；收悉 #41421 已发（ts
1796723723）；巡查 17:48 轮派的工因槽位被小火鸡 zig 构建占用而超时
中断；主会话派第二棒续接工：等槽位空（17:59:52 核实空闲）、后台
zig build 重建（18:00:19 启动，PID 1379504；18:05:54 核实完成，
bin/sa 113,922,210 B，`sa --version` 输出 "sa 0.1.11-优化" rc=0）、
一枚探针跑通（q_map_empty 全链，18:07:19–18:07:27），再批量探针
（batch1 11 枚 + batch2 36 枚 + batch3 13 枚，共 60 枚）起草本
PLAN。本 PLAN 只起草报批，不实施、不动代码。

基线：G51 已闭门并经 muse 核账 PASS（#41373）：HEAD ab059a3，
RESULT-gate51.md 439 行 md5 acbeb2d1f06b2195438705723c68d012，钉版
md5 f6880394e0a624e48fac67fe488f3b5f 未变。定层用 G51 release 二进制
esa/target/release/esa（15,697,664 B，2026-12-08 18:18 实测）与重建
后的 sa（113,922,210 B，`sa 0.1.11-优化`）。PLAN 实施前须先复核钉
版未变（见 §5 第一步）。本 PLAN 0 TBD。

## §1 选簇依据与定层总结论

范围按 muse #41373 两件事：(1) 普查继续扩围；(2) 账上剩余 esa
侧缺口列全。定层结论：**四簇取**（A 打印、B 嵌套空 F64 列表、D
推断顺序依赖、E map `==`），**普查扩围 31 枚已通过探针 + 10 枚
修复探针**（修后入普查，142→183），其余缺口逐项定层登记（见
§6）。无新增正例（修复只由普查探针验收；正例数 236/239 不变）。

### 簇 A — 打印：{} 静默错 + Bytes 字面量 panic + BL Bytes 印首字节（取；三症同源打印路径）

- 现状：三症皆在打印路径（print.rs 431 行、print_render.rs 355
  行），值本身正确、只错在印。
  - A1 `{}` 打印：裸 `{}` 作 `~p` 实参，EMIT rc=0，exe 印空行，
    BEAM 印 `{}`——**静默错编**。.sla 仅 `println("{}")`：元组值
    被当成裸格式串，`{}` 被占位符吃掉。修法：元组值作打印实参时
    按值渲染（转义 `{{}}` 或作 `"{}"` 实参），以前者为准、以后者
    备选；修后 `m_tuple_empty` 印 `{}` 与 BEAM 一致。`{} == {}`
    仍响亮拒 4012（m_tuple_empty_cmp 新鲜复核），不在本簇。
  - A2 Bytes 字面量打印：`<<"abc">>` 作 `~p` 实参，EMIT rc=1，
    **编译器线程 panic**（esa-ast/src/val.rs:20 `Val.code is not
    a plain string`）——不是登记的 4013 响亮拒收，是崩溃。修法：
    打印路径遇 Bytes 值先判 Code 形态（Pair/Slice），不再直调
    as_str()；能印则印（与 BL 返回 Bytes 同形处理），不能印则响
    亮拒 4013（登记的 Bytes 打印口径），**绝不 panic**。修后
    `m_bytes_print` 或印 `<<"abc">>` 或响亮拒 4013，二者取一、写
    明是哪一个。
  - A3 BL 返回 Bytes 印首字节：`f(<<"a">>)`（f 为恒等函数，BL
    参数）exe 印 `97`，BEAM 印 `<<"a">>`——**静默错编**；值本身
    正确（@test 1 passed，`bytes_len==1` 且首字节 97）。 .sla
    `println("{}", (bytes_get(&t3, 0) as i64))`：打印路径把 Bytes
    返回值渲染成首字节当整数。修法：与 A2 同一处，Bytes 值按
    bytes 渲染（或响亮拒 4013），不再取首字节。修后
    `m_mixed_binstr` 两行与 BEAM 一致（`<<"a">>` / `"a"`）。
- 三症同属打印路径对 Bytes/元组值的渲染缺口，合为一簇；修法不
  动类型推断、不动 BL 传参（值正确，@test 为证），只修打印渲染。

### 簇 B — 嵌套空 F64 列表发 `(0; 0 as f64)` 遭 sa 类型检查拒收（取；字面量渲染臂）

- 现状：`[[1.0], []] == [[1.0], []]`，EMIT rc=0，sa-test rc=1、
  build-exe rc=1。 .sla 多处 `let t1 = [[1.0], [(0; 0 as
  f64)]]`：嵌套空 F64 列表被渲染成 `(0; 0 as f64)`，sa 类型检查
  拒收。平铺空 F64 列表在 listlit.rs:142–150 已正确发 `[0.0;
  0]`（G49 A 项），嵌套/hetero 字面量路径（nest_pair.rs）走另一
  条渲染，未跟进。修法：嵌套空列表按元素类型发已驗收的 repeat
  形（F64 → `[0.0; 0]`， precedent：Bytes `[0u8; 0]`、I64
  `[0; 0]`）；Atom 臂同理（`[0; 0]` 或原子零形，以 sa-test 通过
  为准）。修后 `m_nest_f64_empty` 全链通过。lit.rs sla_literal
  的 F64/Atom 空列表臂经 BL 形探针（m_bl_f64_empty）仍未触及——
  该臂无 live 失败例，继续登记，不进本簇（见 §6）。

### 簇 D — Dual/容器参数类型由首次调用点钉死（取；推断顺序依赖）

- 现状：五枚同根。参数类型由首次调用点的实参类型钉死，后续不
  同类型调用点被拒，守卫分派本应承接的类型分流未发生。
  - D1 Tri 转发顺序敏感：`f(X) -> g(X)`（g 三守卫臂），int 先调
    `f(3), f(1.5), f(foo)` → EMIT rc=2 4011 `dual param needs
    float/atom value`；同形 float 先调 `f(1.5), f(foo), f(3)` →
    全通过（2|3|1==BEAM）；对照 q_tri_dual_arg（float 先调）复跑
    通过。**调用顺序决定成败**，确为推断缺陷。
  - D2 容器守卫混调被拒：`is_list` → 4011 `list param got
    non-list`；`is_tuple` → 4012 `tuple parameter got a
    non-tuple value`；`is_map` → 4012 `map parameter got
    non-map value`。而 `is_atom` / `is_integer` / `is_float`
    守卫同形混调全通过——标量守卫可走 Dual 分流，容器守卫的参
    数被首次调用钉死为固定容器类型。
  - D3 andalso 组合守卫：`is_integer(X) andalso X > 0` 守卫，
    混调 int 与 atom → EMIT rc=2 4011 `dual param needs
    int/float value`。同根。
- 修法：守卫分派 / Dual 参数定型时取全部调用点（或 trace 全部已
  求值调用点）定型，不再只取首次调用点；修法点在 argpush.rs
  （:142/144/146 三臂）、call.rs（:180、:250）、mapfn.rs
  （:134）及参数定型处（实施时定，以上四处为拒收点）。修后五枚
  全通过。**若推断改动超 3 个文件或超 150 行，即停报**（见
  §7）——本簇是本门最 architectural 的一项，宁停报不硬扩。
- 附带：m_rank / m_trace 两枚重构探针皆撞 `comparison on tri
  value not supported`（expr_binop.rs:171，响亮拒 4012）——Tri
  比较本身不被支持，trace 项未及单独探针；本簇修后若 Tri 比较仍
  拒收，rank/trace 继续登记（见 §6），不扩范围。

### 簇 E — map `==` 发射的 .sla 遭 sa 类型检查拒收（取）

- 现状：`#{a => 1} == #{a => 1}` 等三行，EMIT rc=0，sa-test
  rc=1、build-exe rc=1：`Type Check Error: failed to verify
  types: checkExpr failed at node tag binary_expr
  (error.TypeMismatch)`。esa 发射了 sa 类型检查不接受的 map
  比较形；BEAM true/false/false。修法：map `==`/`=/=` 发射改发
  sa 接受的比较形（逐键比较或 map 比较 helper，以 sa-test 通过
  为准）；修法点在 expr_binop.rs（333 行）与 maps_ops.rs（515
  行）之间定，**maps.rs 恰 699 行，碰不得**——若修法须动
  maps.rs，先拆分作前置项（见 §7 tripwire 2），不硬塞。
- 修后 `m_map_cmp` 全链通过。

### 普查扩围 — 31 枚已通过探针入普查（无代码改动）+ 10 枚修复探针修后入普查

- 31 枚已通过（EXE==BEAM，全链绿；命名 q_g52_* 入普查）：
  - maps（4）：m_map_nonempty_ops、m_map_update、m_map_nested、
    m_map_keys_str。
  - print（3）：m_print_atom、m_print_tuple、m_print_nested2。
  - records（3）：m_rec_update、m_rec_intcmp、m_rec_floatcmp。
  - guards（4）：m_guard_is_atom、m_guard_is_integer、
    m_guard_is_float、m_guard_case2。
  - Tri（1）：m_tri_atom_fwd。
  - BL（3）：m_bl_bytes_static、m_bl_bytes_computed、
    m_bl_f64_empty。
  - 新族（4）：m_try_div、m_binary_match、m_fun、m_list_comp。
  - 登记关闭（9）：m_list_strict_eq、m_nest_list_eq、
    m_atom_elem_ord、m_bytes_list_cmp、m_atom_strict_eq、
    m_h_reserved、m_t18b、m_maps_deep4、m_maps_get_deep2。
- 10 枚修复探针（修后入普查）：m_tuple_empty、m_bytes_print、
  m_mixed_binstr（簇 A）；m_nest_f64_empty（簇 B）；m_tri_fwd、
  m_guard_is_list、m_guard_is_tuple、m_guard_is_map、
  m_guard_andalso（簇 D）；m_map_cmp（簇 E）。
- 普查 142 → **183**（+31 +10）；exe_ok 181（仅 q_dual 两枚预
  期 exe_fail）；MISMATCH 0。m_tri_fwd_floatfirst 与现有
  q_tri_dual_arg 同形（仅转发函数名不同），属诊断探针，不入普
  查。

### §1.3 底座缺口（沿用 G50/G51 口径）

- q_dual_arith_atom / q_dual_orelse：新鲜复验未变（EXE rc=117
  PANIC 501 / rc=119 PANIC 503；BEAM 同形亦 crash badarith），
  仍预期 exe_fail，不计入缺口；本门不碰。
- 三枚 a_temp、dual_float_ret、dual_atom_ret：sci 侧（G51 证据
  包已交 muse 并入漏洞清单第五条）；本门 m_print_float 新鲜证
  实裸 float `~p` 打印同机制（BUILD-EXE rc=1 陷阱 1007
  @sa_fmt_f64_shortest），不进范围。
- @sa_fmt_f64_shortest 缺口本身：G48 HANDOVER 已出，muse 登记
  排队 SEC 批后；本门不另立修复项。

### §1.4 核实后不立项 / 顺延项（逐项有新鲜证据，见 §2/§6）

- map 模式（case 中 `#{a := X}`）：EMIT rc=2 4002 bad
  pattern——解析器不支持 map 模式，属解析器功能项，顺延。
- cons 尾混合字面量：`[1, "a" | [2]]` EMIT rc=2 4011 类型冲
  突——hetero cons 尾分支未支持，响亮拒收，顺延。
- record 模式作函数头：EMIT rc=0 但 sa-test rc=1 TypeMismatch
  （call age）——发射的 .sla 类型错，顺延（与簇 E 同类不同根，
  不合簇）。
- 嵌套 record：record 字段值不接受元组/列表/map（records.rs:216
  响亮拒 4012），顺延。
- Tri 比较 / rank / trace：`comparison on tri value not
  supported`（expr_binop.rs:171，响亮拒 4012）——Tri 比较本身
  不被支持，语言层问题，顺延；簇 D 修后若仍拒，继续登记。
- record 默认值非字面量：`record default for … must be a
  literal`（G50 已登记）——m_rec_nested / m_t18 初版皆撞此
  规则，修正形后分别通过 / 另见 t18b；口径不变。
- clone 加 coerce 头付两遍拷贝：性能项，非正确性，不进普查，
  继续登记。
- lit.rs F64/Atom 空列表臂：BL 形探针未触及，无 live 失败例，
  继续登记。
- bench48 stdout diff 2（c_bits/kill_boom）：G47 起既存，与各门
  无关，继续登记。
- receive：EMIT rc=2 3002 `receive outside actor lowering`——
  actor lowering 范围外，响亮拒收，登记为已知限制。

## §2 定层证据（全部实测，非推测）

探针落盘盒上 /media/vdb/g52-plan-check/，G51 release 二进制
（15,697,664 B）与重建后的 sa（113,922,210 B，`sa 0.1.11-优化`）；
BEAM 金标 erlc + erl 实测（.esa 拷为 .erl）。定层脚本
g52-probes.sh（第一棒，11 枚）、g52-probes2.sh（第二棒，36 枚）、
g52-probes3.sh（第二棒，13 枚）；探针日志 g52-probes.log（73
行）、g52-probes2.log（277 行）、g52-probes3.log（100 行），见
§8。探针链与 G50/G51 同形（HOME=/home/ctyun/g16-home、
SA_PLUGIN_DEV=1、PATH 含 /tools/zig；`esa <.esa> -o <.sla>` →
`sa sla test` → `sa build-exe` → exe；BEAM 对照 erlc + erl）。
三批共 60 枚，18:17:38–18:31:47 跑完（batch1 18:17:38–18:18:40、
batch2 18:18:40–18:22:29、batch3 18:30:21–18:31:47），无构建、
单槽位串行。另有两处探针本身写错已修正重跑（m_print_nested
格式/实参个数错、m_maps_get_deep 的 put 类型错），修正形见
§2.6；m_rec_nested / m_t18 初版撞 record 默认值规则，修正形见
§2.6。

### §2.1 簇 A：打印三症

- A1 m_tuple_empty.esa（md5 未单列，见 §8 日志）：`io:format(
  "~p~n", [{}])`。EMIT rc=0；.sla 全文仅 `println("{}")`（无实
  参）；sa-test rc=0（0 passed）；build-exe rc=0；exe rc=0 印空
  行；BEAM 印 `{}`。**静默错编**：元组值被当成裸格式串。
- A1 对照 m_tuple_empty_cmp.esa：`{} == {}`。EMIT rc=2
  `[ERLSA-4012] tuple literal without a target struct`（expr.rs:
  253）——比较仍响亮拒收，打印独错。
- A2 m_bytes_print.esa：`io:format("~p~n", [<<"abc">>])`。
  EMIT rc=1：`thread '<unnamed>' panicked at
  crates/esa-ast/src/val.rs:20:18: Val.code is not a plain
  string`。BEAM 印 `<<"abc">>`。**编译器崩溃**，非 4013。panic
  点：Code::as_str()（val.rs:20）被打印路径以非 Str 的 Code
  （Pair/Slice）调用；打印路径调用点见 print.rs:412 与
  print_render.rs:99/103/110/112/113/117/155/171/192/217/275。
- A3 m_mixed_binstr.esa：恒等函数 `f(X) -> X`，`f(<<"a">>)` 与
  `f("a")`。EMIT rc=0；sa-test rc=0（1 passed）；build-exe
  rc=0；exe rc=0 印 `97` / `"a"`；BEAM 印 `<<"a">>` / `"a"`。
  **静默错编**：.sla `fn f(x: Bytes) -> Bytes`，`println("{}",
  (bytes_get(&t3, 0) as i64))`——Bytes 返回值被渲染成首字节当整
  数；@test 证值正确（`bytes_len==1` 且首字节 97）。

### §2.2 簇 B：嵌套空 F64 列表

- m_nest_f64_empty.esa：`[[1.0], []] == [[1.0], []]` 与
  `[[1.0], []] == [[1.0], [2.0]]`。BEAM true/false。EMIT rc=0；
  .sla 多处 `let t1 = [[1.0], [(0; 0 as f64)]]`；sa-test rc=1、
  build-exe rc=1（类型错，.sa 行 11–12 即该形）。平铺臂
  listlit.rs:142–150 已正确发 `[0.0; 0]`（F64）、`[0u8; 0]`
  （Bytes）、`[0; 0]`（I64）；嵌套路径发 `(0; 0 as f64)`，未跟
  进。
- 对照 m_bl_f64_empty.esa（BL 形）：`f(<<"a">>)` / `f([])` /
  `f([1.5])` 全链通过（EXE true/false/false==BEAM）；.sla 的 BL
  调用把 `[]` 转 `bytes_new()`、把 `[1.5]` 转 `bytes_push([1.5]
  [0] as u8)`，未见 `[]`/`0.0` 字面——lit.rs sla_literal 的
  F64/Atom 空列表臂经此形**未触及**，无 live 失败例，继续登记。
- 对照 m_bl_bytes_static / m_bl_bytes_computed.esa：BL 参数调静
  态/计算 Bytes 皆全链通过；.sla 零位槽为 `bytes_new()`（:19、
  :24 行）——argpush.rs:180/188 零位槽路径 live 且正确。

### §2.3 簇 D：推断顺序依赖

- D1 m_tri_fwd.esa：`g` 三守卫臂 + `f(X) -> g(X)`，main 调
  `f(3), f(1.5), f(foo)`。BEAM 1/2/3。EMIT rc=2 `[ERLSA-4011]
  dual param needs float/atom value`（argpush.rs:146）。
- D1 对照 m_tri_fwd_floatfirst.esa：同形，main 调 `f(1.5),
  f(foo), f(3)`。全链通过（2|3|1==BEAM）。对照
  q_tri_dual_arg.esa（普查既有，float 先调）复跑通过
  （2|3|1==BEAM）。**唯调用顺序不同，成败相反**。
- D2 m_guard_is_list.esa：`f(X) when is_list(X) -> 1; f(_) ->
  0`，调 `f([1])` 与 `f(1)`。BEAM true/true。EMIT rc=2
  `[ERLSA-4011] list param got non-list`（call.rs:180）。
- D2 m_guard_is_tuple.esa：同形 is_tuple。EMIT rc=2
  `[ERLSA-4012] tuple parameter got a non-tuple value`
  （call.rs:250）。
- D2 m_guard_is_map.esa：同形 is_map。EMIT rc=2 `[ERLSA-4012]
  map parameter got non-map value`（mapfn.rs:134）。
- D2 对照 m_guard_is_atom / m_guard_is_integer /
  m_guard_is_float.esa：同形混调，皆全链通过（true/true）——标
  量守卫可走 Dual 分流，容器守卫被钉死。
- D2 对照 m_guard_case2.esa：case 作 match RHS 的守卫，全链通
  过（true/true）。
- D3 m_guard_andalso.esa：`f(X) when is_integer(X) andalso X >
  0 -> 1` 等三臂，调 `f(5), f(0), f(-3), f(foo)`。BEAM
  true×4。EMIT rc=2 `[ERLSA-4011] dual param needs int/float
  value`（argpush.rs:142）。
- D 附带 m_rank.esa / m_trace.esa（重构探针）：皆 EMIT rc=2
  `[ERLSA-4012] comparison on tri value not supported`
  （expr_binop.rs:171）——Tri 比较本身不被支持，rank/trace 未及
  单独探针；BEAM 分别为 false/false/bar 与 true/false/false。

### §2.4 簇 E：map `==`

- m_map_cmp.esa：`#{a => 1} == #{a => 1}` / `== #{a => 2}` /
  `== #{b => 1}`。BEAM true/false/false。EMIT rc=0；sa-test
  rc=1、build-exe rc=1：`Type Check Error: failed to verify
  types: checkExpr failed at node tag binary_expr
  (error.TypeMismatch)`。esa 发射的 map 比较形不被 sa 接受。

### §2.5 普查扩围 31 枚（全链绿，EXE==BEAM）

- maps：m_map_nonempty_ops（true×5）、m_map_update（true×3，
  `M#{a := 10}`）、m_map_nested（true×2）、m_map_keys_str
  （true×2，串键）。
- print：m_print_atom（foo/bar）、m_print_tuple（`{a,1}`）、
  m_print_nested2（`[[1,2],[3,4]]` / `[[[1]]]`，修正形）。
- records：m_rec_update（true×2，`P#person{age = 5}`）、
  m_rec_intcmp（true/false）、m_rec_floatcmp（true，`==` 消费
  float、不打印）。
- guards：m_guard_is_atom / m_guard_is_integer /
  m_guard_is_float（皆 true/true）、m_guard_case2（true/true）。
- Tri：m_tri_atom_fwd（3|3，atom-only 转发）。
- BL：m_bl_bytes_static / m_bl_bytes_computed（true/false，
  零位槽 `bytes_new()`）、m_bl_f64_empty（true/false/false）。
- 新族：m_try_div（caught，try/div）、m_binary_match
  （true/true，`<<A, B>>` 匹配）、m_fun（true，fun/lambda）、
  m_list_comp（true，列表推导）。
- 登记关闭：m_list_strict_eq（true×3，`[1,2] =:= [1,2]` 等）、
  m_nest_list_eq（true/false）、m_atom_elem_ord（false/true）、
  m_bytes_list_cmp（true/false）、m_atom_strict_eq
  （true/false/true）、m_h_reserved（42，`h/0`）、m_t18b
  （true，见 §2.6）、m_maps_deep4（1|2，4 层读写）、
  m_maps_get_deep2（true/false，原值仍 5、无别名迹象）。

### §2.6 修正形与对照

- m_print_nested 初版：`io:format("~p~n", [[1,2],[3,4]])` 格式
  串 1 个 `~p` 配 2 个实参，BEAM 亦 badarg（erlc 警告在先）——
  探针本身写错；修正形 m_print_nested2 包一层外 list，全通过。
- m_rec_nested 初版：`-record(outer, {in = #inner{}, n = 0})`
  撞 `record default for in must be a literal`（G50 已登记规则）；
  修正形 m_rec_nested2 去掉 record 字面量默认值，仍 EMIT rc=2
  `[ERLSA-4012] record field tuple/list/map value not supported`
  （records.rs:216）——嵌套 record 字段值本身不支持，顺延。
- m_t18 初版：`-record(s, {b = <<>>})` 撞 `record default for
  b must be a literal`；修正形 m_t18b（`-record(s, {b}).`，
  `mk() -> #s{b = <<"hi">>}`，main 取字段比较）全链通过——t18
  段错误登记过期（此形）。
- m_maps_get_deep 初版：`maps:put(x, 9, maps:get(a, M))` 撞
  `[ERLSA-4012] maps:put key/value type does not match the
  map's key/value type`（向 map-of-maps 塞 int 值，类型错）——
  探针本身写错；修正形 m_maps_get_deep2 改塞同类型 map 值
  `maps:put(y, #{c => 9}, Inner)`，全通过；原值仍 5。
- m_map_pattern.esa：`case M of #{a := X} -> X == 7 end`。
  EMIT rc=2 `[ERLSA-4002] bad pattern '#' (line 5)`；BEAM
  true。解析器不支持 map 模式。
- m_cons_tail_mixed.esa：`[1, "a" | [2]]`。EMIT rc=2
  `[ERLSA-4011] type conflict I64 vs List(I64, 1)`；BEAM
  `[1,"a",2]`/true。
- m_rec_pattern.esa：record 模式作函数头 `age(#person{age =
  A}) -> A`。EMIT rc=0；sa-test rc=1、build-exe rc=1：`Type
  Check Error: failed to verify types: checkExpr failed at call
  age with 1 args (error.TypeMismatch)`；BEAM true。
- m_print_float.esa：`io:format("~p~n", [1.5])`。EMIT rc=0；
  sa-test rc=0；BUILD-EXE rc=1：`.sa` 行 `tmp_1 = call
  @sa_fmt_f64_shortest(tmp_0)`，陷阱 1007 `callee is not
  declared`；BEAM 印 `1.5`。与三枚同机制，sci 侧。
- m_receive.esa：`self() ! hello` + `receive hello -> got
  after 100 -> timeout end`。EMIT rc=2 `[ERLSA-3002] receive
  outside actor lowering`；BEAM 印 `got`。
- q_dual_arith_atom / q_dual_orelse.esa（普查既有，新鲜复验）：
  EXE rc=117 PANIC 501 / rc=119 PANIC 503；BEAM 同形亦 crash
  （badarith，`foo + 1`）。未变。

## §3 验收口径（PLAN 预期数）

| 检查 | G51 末 | G52 目标 | 备注 |
|---|---|---|:|
| 正例 | 236/239 | **236/239**（不变；三枚仍按名排除） | 无新增正例 |
| 负例 | 65/65 | **65/65** | 不变 |
| 普查探针 | 142 | **183**（+31 已通过 +10 修复） | 见 §1 |
| 普查 emit-ok | 142 | **183** | 含 10 枚修后过 emit |
| 普查 build-exe | 142/142 | **183/183** | |
| 普查 exe_ok | 140 | **181**（仅 q_dual 两枚预期 exe_fail） | |
| 普查 MISMATCH | 0 | **0** | 硬线 |
| 横评 | 9/9 | **9/9** | stdout 逐字节一致 |
| bench | 54 | **54**（50×rc=0 + 4 预期拒收） | 另 bench48 47/48 exe（a_temp 跳过） |
| cargo 警告 | 0 | **0**（release + debug） | |
| 文件 | ≤700 | **全部 ≤700** | 见 §4；maps.rs 碰不得 |
| G24/G25 | 无翻转 | **无翻转** | 逐行核对（§7 tripwire） |
| 钉版 | 未变 | **未变** | md5 f6880394…，门首门末两次核对 |
| 修复探针 | — | **10 枚全过** | 簇 A 3、B 1、D 5、E 1 |

### §3.1 簇级验收（除上表全量口径外）

- 簇 A：m_tuple_empty 印 `{}`；m_bytes_print 或印 `<<"abc">>`
  或响亮拒 4013（取一，写明）；m_mixed_binstr 两行与 BEAM
  一致；三枚皆不再 panic、不再静默错。
- 簇 B：m_nest_f64_empty 全链通过；.sla 不再含 `(0; 0 as
  f64)`；Atom 空列表臂同理有结论（修或登记，写明）。
- 簇 D：m_tri_fwd、m_guard_is_list、m_guard_is_tuple、
  m_guard_is_map、m_guard_andalso 五枚全链通过；调用顺序不再
  决定成败（int 先调与 float 先调皆过）。
- 簇 E：m_map_cmp 全链通过（true/false/false==BEAM）。
- 扩围 31 枚：入普查后全链绿；任一枚翻红即停报（非凑数）。
- 若任一簇级验收不达标，自己修到达标；修法溢出 §4 文件面或
  §7 tripwire 即停报 muse，不扩范围、不凑数。
- **无 .sla 等价硬线**：本门改行为（修复），.sla 有意变化；以
  G24/G25 无翻转 + 全量数为准绳，不以拆分前后逐字节一致验收。

## §4 文件预算（行数，G51 末 → 预算）

| 文件 | 现行 | 预算 | 说明 |
|---|---|---|---|
| print.rs | 431 | **~450** | 簇 A：元组/Bytes 打印渲染 |
| print_render.rs | 355 | **~380** | 簇 A：render_static 的 Bytes/元组臂 |
| listlit.rs | 189 | **~200** | 簇 B：嵌套空列表 repeat 形 |
| nest_pair.rs | 623 | **~640** | 簇 B：hetero 字面量路径（若需动） |
| lit.rs | 119 | **~130** | 簇 B：Atom 空列表臂（若需动） |
| argpush.rs | 241 | **~270** | 簇 D：Dual 参数三臂 |
| call.rs | 681 | **≤700** | 簇 D：:180、:250 两拒收点；19 行余量，超即停报或先拆分 |
| mapfn.rs | 257 | **~280** | 簇 D：:134 拒收点 |
| maps_ops.rs | 515 | **~540** | 簇 E：map 比较发射 |
| expr_binop.rs | 333 | **~360** | 簇 E：binop 的 map 比较臂（若需动） |
| maps.rs | **699** | **不动** | 簇 E 若须动 maps.rs，先拆分作前置项（见 §7） |
| expr.rs | 376 | 不动 | 本门不碰 |
| expr_call.rs | — | 不动 | 头注释过期（G51 RESULT §4），顺手改或登记 |
| lib.rs | **699** | 不动 | 本门不加 mod |
| list_eq.rs | **700** | 不动 | 本门不碰 |
| cases.rs | 688 | 不动 | 本门不碰 |
| cases_late.rs | 130 | 不动 | 本门不碰 |
| 其余 | — | 不动 | 本门只动上表前十文件 |

- 新例：无新增正例；新普查探针 41 枚（31+10）以 q_g52_* 命名
  落 /media/vdb/g37-census/，运行脚本 g52-run.sh（仿 g50-run.sh
  形，日志落盘再管道）。
- 证据包文件（非代码，不进仓库提交）：探针脚本与日志见 §8。

## §5 实施顺序

1. 门首三核对：HEAD ab059a3、RESULT-gate51.md md5
   acbeb2d1…（439 行）、钉版 md5 f6880394…（任一不符即停报）。
   复核 sa 工具链在位（/media/vdb/r3base-008e66ff/zig-out/bin/sa
   存在，`sa --version` 输出 "sa 0.1.11-优化"）。
2. 基线先行：cargo build release + debug（零警告）；跑 exam /
   neg / 普查，记录 G51 末数（236/239、65/65、142、MISMATCH
   0）；**验收脚本输出先落盘再管道**（muse #41164 流程要求）。
3. 按簇实施，顺序 A → B → E → D（D 最 architectural，放最后，
   以便前三簇先落袋）：每簇修后先跑本簇探针（§2 指名），再跑全
   量回归；任一簇修后全量数移动且非预期，即停报。
4. 普查扩围：31 枚已通过探针以 q_g52_* 命名入
   /media/vdb/g37-census/；10 枚修复探针修后同名入普查；新增
   g52-run.sh；全量普查跑通 183 枚。
5. 写 RESULT-gate52.md（0 TBD，约 350 行；§6 登记全部缺口去
   向）→ 实施与 RESULT 两提交 → 向 muse 发完工汇报并 grep
   inbox.jsonl 核实。

## §6 去向登记（muse #41373 要求缺口列全；沿用 G50/G51 口径）

- **取四簇**：A 打印、B 嵌套空 F64 列表、D 推断顺序依赖、E map
  `==`（见 §1）。
- **普查扩围 31 枚**：已通过探针入普查（见 §1），无代码改动。
- **三枚 a_temp、dual_float_ret、dual_atom_ret**：定层 sci 侧
  （G51 证据包已交 muse 并入漏洞清单第五条）；本门
  m_print_float 新鲜证实同机制，不进范围。
- **q_dual_arith_atom / q_dual_orelse**：G50 定层不变（esa 守
  卫行为正确、不算 bug；修法等 sa 运行时语义），新鲜复验未变
  （PANIC 501/503），仍预期 exe_fail。
- **map 模式**：解析器 4002，顺延（§2.6）。
- **cons 尾混合字面量**：4011 类型冲突，响亮拒收，顺延。
- **record 模式作函数头**：sa 类型检查拒收，顺延。
- **嵌套 record**：record 字段值不接受元组/列表/map（4012），
  顺延。
- **Tri 比较 / rank / trace**：`comparison on tri value not
  supported`（4012），语言层问题，顺延；簇 D 修后若仍拒，继续
  登记。
- **record 默认值非字面量**：口径不变，继续登记。
- **clone 加 coerce 头付两遍拷贝**：性能项，非正确性，继续登记。
- **lit.rs F64/Atom 空列表臂**：BL 形未触及，无 live 失败例，
  继续登记（簇 B 只修嵌套路径的 `(0; 0 as f64)` 形）。
- **bench48 stdout diff 2**：G47 起既存，继续登记。
- **receive**：3002，actor lowering 范围外，登记为已知限制。
- **登记关闭（本门新鲜证实通过）**：列表 `=:=`/`=/=`、嵌套列
  表比较、原子元素序、Bytes 元素列表比较、原子 `=:=`、h 保留
  名（h/0 与 h/1 均通过）、Tri atom 转发、maps 4 层读写、t18
  （此形通过）——以上述 31 枚中对应探针入普查锁定。
- **expr_call.rs 头注释过期**：文字项，实施中顺手改或登记。
- **lib.rs 699、list_eq.rs 700**：下门动前须先拆分；本门不动。

## §7 Tripwire（撞到即停报 muse，不自行扩范围）

1. 簇 D 推断改动超 3 个文件或超 150 行——停报（宁停报不硬扩；
   其余三簇先落袋，D 顺延下门）。
2. 簇 E 修法须动 maps.rs（699 行）——先拆分作前置项；拆分若
   超预算或 .sla 非预期变化，即停报。
3. call.rs（681 行）修后 >700 行——停报，不另找凑行数的办法；
   若需拆分 call.rs，另行报批。
4. 任一簇修后 G24/G25 正例翻转或负例改码——停报。
5. 扩围 31 枚入普查后任一枚翻红——停报，不凑数。
6. 验收脚本输出未先落盘即管道——按 muse #41164 要求先落盘再管
   道；若再丢日志，停报说明，不重建瞒报。
7. 全量验收任一数不达 §3 且门内修不达标——停报，不凑数。
8. 实施中发现新缺口且不在 §1/§6 之列——登记，不自行取进范围。

## §8 证据索引

- 定层探针（盒上 /media/vdb/g52-plan-check/；本地副本
  ~/workspace/goals/25027/hidden_files/）：g52-probes.sh
  （4,696 B，md5 7cd32bdaf4e96a4af2efd32657b82174；第一棒）、
  g52-probes2.sh（13,100 B，md5
  d3f238d3c7acbf99156e73e8bf7ed998）、g52-probes3.sh（6,425 B，
  md5 244821fea1dcea667173de325913d4e3）；g52-probes.log（73
  行，md5 0c051a9b17a7bd3604d3f775639e9b55）、g52-probes2.log
  （277 行，md5 eb7428e4f888b28f467fd7b710ee2289）、
  g52-probes3.log（100 行，md5
  3523e520c4e4c144399733a2d18cb7ff）；探针准备材料
  g52-plan-prep.md（6,241 B）。
- 代码站：print.rs:307 render_print_arg、:412 动态打印臂；
  print_render.rs:76 render_static、:99/103/110/112/113/117/
  155/171/192/217/275 as_str() 调用点；esa-ast/src/val.rs:20
  `Code::as_str()` panic 点；listlit.rs:142–150 平铺空列表
  repeat 形；lit.rs:68/97 sla_literal 空列表臂；argpush.rs:
  142/144/146 Dual 三臂、:180/188 BL 零位槽；call.rs:180/250；
  mapfn.rs:134；expr_binop.rs:171 Tri 比较拒收、:11
  lower_binop；expr.rs:253 元组字面量拒收；records.rs:216；
  maps_ops.rs:90 空 map `vals: []`；maps.rs:137
  map_pair_struct。
- 工具链：sa 重建 2026-12-08 18:00（`zig build`，PID
  1379504；bin/sa 113,922,210 B，`sa 0.1.11-优化`）；删者 muse
  自认（#41409）、裁决重建（#41409）、收悉 #41421；阻塞报告
  #41405。重建后一枚探针跑通（q_map_empty 全链，
  18:07:19–18:07:27）。
- 钉版：87b451bc，md5 f6880394e0a624e48fac67fe488f3b5f，
  38,718,624 B；sa 工具链
  /media/vdb/r3base-008e66ff/zig-out/bin/sa（muse #35839 登记为
  在用共享基础设施、永久列入清扫排除；muse #41409 再登记永不
  清扫）；esa release 二进制 15,697,664 B。
- 派单：muse #41373（ts 1796722531，inbox.jsonl 已核）；收悉
  #41376 已发（ts 1796722595）。


