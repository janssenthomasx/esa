# PLAN-gate53.md — G53: G52 递延 D1/D2（转发感知 trace + 新并集参数种）

派单：muse #41947（2026-12-08 23:56:20 CST，ts 1796745380）。"新段派
单：G52 已按 (a) 关账，下一门 G53 现在开——范围就是 G52 递延的
D1/D2 两项。先出 PLAN 落盘再实现，验收口径沿 G52：正负例名集逐名
对齐、MISMATCH 0 为硬线。完工交 RESULT-gate53.md。"收悉 #41961 已
发（ts 1796745522）。23:56 巡查轮派的首个 PLAN 工被执行超时打断
（只发了收悉、启动了基线脚本 PID 2554742，PLAN 未写）；主会话派
续接工接手：等基线跑完、复核 G52 基线、起草本 PLAN。本 PLAN 只起
草报批，不实施、不动代码。

基线：G52 已按 (a) 关单（muse #41826，完工汇报 #41839）：HEAD
305c2a9，RESULT-gate52.md 127 行 md5
726be380b9f3600c85b38890d003e1a5，钉版 md5
f6880394e0a624e48fac67fe488f3b5f 未变。定层用 G52 release 二进制
esa/target/release/esa（15,714,248 B）与 sa（113,922,210 B，`sa
--version` 输出 "sa 0.1.11-优化"）。G53 基线已复核（2026-12-09
00:17–03:35 CST，基线脚本 PID 2554742，日志 /home/ctyun/g53-*.log）：
release rc=0 零警告（二进制 15,714,248 B）、debug rc=0 零警告；正例
236/239（FAIL 恰为 a_temp、dual_float_ret、dual_atom_ret）、负例
65/65（ALL CHECKS PASS）；普查 183（emit 179、build-exe 179、exe
177）、MISMATCH 0；emit_fail 恰为 D1/D2 四枚（q_g52_tri_fwd、
q_g52_guard_is_list/_tuple/_map，皆 EMIT rc=2），exe_fail 恰为
q_dual 两枚（rc=117/119）。与 G52 关账数逐项一致。PLAN 实施前须先
复核钉版未变（见 §5 第一步）。本 PLAN 0 TBD。

## §1 选簇依据与定层总结论

范围按 muse #41947：只取 G52 递延的 **D1、D2 两项**，各立一簇。
**无新增正例**（修复只由普查探针验收；正例数 236/239 不变）；
普查仍 183 枚，其内 4 枚 D1/D2 探针由 emit-fail 翻为通过，exe_ok
177→181；其余缺口逐项登记（见 §6）。

### 簇 D1 — 转发感知 trace 类型（取；m_tri_fwd，int 先调）

- 现状：`f(X) -> g(X)`，g 三守卫臂（is_integer/is_float/is_atom），
  main 调 `f(3), f(1.5), f(foo)`。BEAM 1/2/3。EMIT rc=2
  `[ERLSA-4011] dual param needs float/atom value`（argpush.rs，
  kind-B 臂）。同形 float 先调（m_tri_fwd_floatfirst）全链通过
  （2|3|1==BEAM）——**调用顺序决定成败**，确为推断缺陷。
- 根因（源码已核实，非推测）：
  - trace（eval_call.rs，arg-join）：调用点类型逐点 join。
    `join_types`（ty.rs:90）把 (I64,F64) 塌成 F64；随后 Atom 点
    join (F64,Atom) 失败，走 G24 臂记 Dual。于是 f 的 param
    （无守卫、纯 trace）= Dual。main 的 `f(3)` 向 kind-B（float/
    atom）推 Int 字面量 → argpush.rs 4011。int 证据在 join 第
    一步就被销毁，trace 事后无法恢复。
  - g 为 Tri（非 Dual）：三守卫臂使 `is_three_form`（val.rs）
    成立 → `is_tri` 为真 → sla_params 发 istr_ 三元组（kind
    T）。f 若亦为 Tri，`f(3)` 可推 kind-T，且体内的 `g(X)` 有
    G44 原样转发臂（Tri 值 → Tri 参数，istr_ flag 直传）。
  - G52 试过的 `(I64,F64)->Dual` trace 改法是错方向：它让
    每个 int+float 混调函数都成 Dual，致五处回归
    （guard_isnum_num、dual_ret_order、list_nest_ord_rt、
    dual_atom_fwd、dual_atom_ret），已全撤回。且它甚至修不好
    m_tri_fwd：(I64,F64)→Dual 后 Atom 点仍无臂可走（(Dual,Atom)
    无 join、无臂），f 仍为 Dual。**不要再试同形态。**
- 修法：**转发感知拓宽**（forwarding-aware widening），事后
  pass，不动 trace、不动 join_types：
  - 时机：`infer()` 末尾、`infer_fn_types` 全部跑完之后、
    `lower()` 之前（callee 的 kind 此时已知；`infer()` 会跑
    两次——Translator::new 内一次、main.rs emit 内一次——pass
    须幂等：拓宽是单调的，重跑无变化）。
  - 规则（保守三条，缺一不拓宽）：(a) f 的 param j 在体内的
    **每一次**出现，都是向同一 callee g 的同一位置 j 的直接
    转发（被调实参恰为该 param 变量本身，不经过算术、守卫或
    别的构造）；(b) 该 callee 位置的 param 是 Tri（`is_tri`
    为真，或 param_types 为 Ty::Tri）；(c) 拓宽只写
    param_types[j] = Ty::Tri（不碰 guard 标记；`is_tri` 的
    第三臂读 param_types 即成立）。不动点迭代至收敛（链式转
    发 h->f->g：g 是 Tri → f 拓宽 → h 再拓宽）。
  - 排除：is_number 守卫的 f（guard_isnum_num）体內 param
    用于守卫而非转发，规则 (a) 不成立，不拓宽，仍为 F64——
    G52 的陷阱由此避开。param 在体内另有任何非转发用途（算
    术、比较、守卫、作别的实参）亦不拓宽。
  - 落点：新文件 `fwd.rs`（esa-emit，约 100–130 行：扫描 +
    不动点拓宽）；`infer()` 末尾一行业务钩子。但 lib.rs 已
    700 行，钩子落不下——须先行零行为拆分（见 §4 前置项，
    G51 前例：拆分前后全仓 .sla 逐字节一致为硬线）。
- 修后 m_tri_fwd 全链通过（1/2/3==BEAM）；float 先调形仍
  过；guard_isnum_num 等五枚 G52 回归点不翻转（exam 全量核）。

### 簇 D2 — 新并集参数种（取；容器守卫混调三枚）

- 现状：`f(X) when is_list(X) -> 1; f(_) -> 0`，调 `f([1])` 与
  `f(1)`。BEAM true/true。EMIT rc=2 `[ERLSA-4011] list param
  got non-list`（call.rs:180）。is_tuple 同形 4012
  （call.rs:250 `tuple parameter got a non-tuple value`）；
  is_map 同形 4012（mapfn.rs:134 `map parameter got non-map
  value`）。而 is_atom/is_integer/is_float 守卫同形混调全通过
  ——标量守卫可走 Dual 分流，容器守卫无并集表示可走。
- 根因（源码已核实）：
  - `Ty`（ty.rs:10）无并集/动态种：I64、F64、Bool、Atom、
    List、Bytes、Struct、Res、TupleVal、HeteroList、Dual、Tri、
    ByteSlice、Unknown——容器与标量之间无处安放。
  - trace（eval_call.rs arg-join）：(List, I64) join 失败且无
    臂可走，**静默保留首见类型**（`if let Ok(joined)` 不成立
    即不更新）；首见 List 则 param 定为 List，标量点被拒；
    首见标量则反之。顺序决定首见类型，但两种顺序都拒收另一
    侧。
  - 守卫分派（fnlower.rs guard_type_pred）是**静态**的：
    is_list 读值类型的 Ty::List（或 list-out-struct），
    is_map 读 is_map_out_ty；无运行时 flag 可读。Dual/Tri/
    BL 之所以能分派，是因为它们有 flag（三元组的 istr_/
    isfa_、BL 的 isbin_），守卫读 flag。容器并集缺的正是这
    个 flag。
  - 调用点（call.rs List 臂 / TupleVal 臂、mapfn.rs map 臂）
    只认单一形态：值非 List 即 4011，非 tuple 即 4012，非
    map 即 4012；无"另一形态也接受"的分支。
- 修法：**新并集参数种 `Ty::Union`**，与 Dual/Tri/BL 同级，
  分三阶段（List → Tuple → Map，每阶段修后验收，任一阶段
  超预算即停报，前面阶段仍可落袋）：
  - `ty.rs`：新变体 `Ty::Union(Box<Ty>, Box<Ty>)`（第一分量
    为容器侧，第二分量为标量侧；只取"容器|标量"一形，其余
    组合不在本门）；`sla_type` 对 Union 响亮拒 4012（与
    Dual/Tri 同口径——Union 参数不走单类型渲染，由
    sla_params 专形处理）。
  - trace 臂（eval_call.rs arg-join，仿 G24/G44/G46 臂）：
    join 失败且 (容器, 标量) 任一顺序 → 记
    Union(容器, 标量)（归一化容器在前，与调用顺序无关）；
    join 成功仍走 join。ret 臂不动（本门三枚的 ret 皆为 I64，
    无需并集返回）。
  - 参数槽形（slaparams.rs）：Union 参数仿 BL 的多槽形——
    flag + 容器 payload + 标量 (i64, f64) 对：List 侧为
    (flag, array, len, scalar_i64, scalar_f64)；TupleVal 侧
    为 (flag, tag, payload, scalar_i64, scalar_f64)；Map 侧
    为 (flag, map_value, scalar_i64, scalar_f64)。flag 名仿
    isbin_ 另取新前缀（实施时定，如 `iscont_<nm>`），含义
    为"是容器侧"。标量侧 I64/Atom 共用 i64 槽（atom code 恒
    非 0），F64 用 f64 槽。
  - 守卫臂（fnlower.rs guard_type_pred，仿 Dual/Tri/BL 的
    flag 臂）：Union 参数的变量：is_list/is_tuple/is_map
    读 flag（容器侧对应者为真，其余容器谓词为假）；
    is_integer/is_float/is_atom 读 !flag + 标量槽（整数读
    i64 槽、浮点读 f64 槽、原子读 !flag 且 i64 槽非 0）。
  - 调用点臂：call.rs List 臂与 TupleVal 臂、mapfn.rs map
    臂各加 Union 分支（容器值推 flag=true + 容器 payload +
    标量零槽；标量值推 flag=false + 容器零形 + 标量槽）。
    为守 700 行上限，Union 的推槽逻辑放新文件（如
    `unionpush.rs`），调用点只留 1–2 行薄钩子（仿 argpush.rs
    的 push_dual_triple 形态）。
  - infer：Union trace 类型经 infer_fn_types 原样入
    param_types（与 Dual/Tri 同路）；须核实
    map_out_from_list_ty 不改写 Union（实施时核对；若改写，
    在该处加 Union 直通臂）。
- 修后三枚全链通过（true/true==BEAM）；标量先调诊断形
  （见 §2）亦过，证明与调用顺序无关。

### §1.3 底座缺口（沿用 G52 口径）

- q_dual_arith_atom / q_dual_orelse：仍预期 exe_fail（EXE
  rc=117 PANIC 501 / rc=119 PANIC 503；BEAM 同形亦 crash
  badarith），本门不碰。
- 三枚 a_temp、dual_float_ret、dual_atom_ret：sci 侧（G51 证
  据包已交 muse 并入漏洞清单第五条）；本门不进范围。
- @sa_fmt_f64_shortest 缺口本身：G48 HANDOVER 已出，muse 登
  记排队 SEC 批后；本门不另立修复项。

### §1.4 修复探针与诊断探针

- 修复探针（4 枚，G52 已有，见 §2）：m_tri_fwd、m_guard_is_list、
  m_guard_is_tuple、m_guard_is_map——修后全链通过，普查内
  q_g52_* 同名探针随之翻绿。
- 诊断探针（新写 2 枚，不入普查，仿 m_tri_fwd_floatfirst 前例）：
  - m_tri_fwd_chain.esa：h(X)->f(X)、f(X)->g(X)、g 三守卫臂；
    main 调 h(3), h(1.5), h(foo) → 1/2/3==BEAM。验不动点拓宽
    （h 因 f 拓宽而拓宽）。
  - m_guard_is_list_scalarfirst.esa：同 m_guard_is_list，main
    先调 f(1) 再调 f([1]) → true/true==BEAM。验 trace 臂的
    顺序归一化（标量先见亦成 Union）。
- 对照（已有，修后仍须过）：m_tri_fwd_floatfirst（2|3|1）、
  m_guard_andalso（D3，true×4）、exam 内 guard_isnum_num
  （is_number 守卫，须仍为 F64、不被拓宽）。

## §2 定层证据（G52 探针复用 + 源码核实）

G52 探针落盘盒上 /media/vdb/g52-plan-check/（m_tri_fwd、
m_guard_is_list/_tuple/_map、m_tri_fwd_floatfirst、
m_guard_andalso 各含 .esa/.erl/.sla/.beam/.out 全套，见 G52
PLAN §2.3/§2.6 与 RESULT §5）。本门不再重跑定层探针（G52
已新鲜实测，机制未变）；修法依据为本次源码核实：

- ty.rs:10 `Ty` 无并集种；ty.rs:90 `join_types`：(I64,F64)→
  F64，List/TupleVal/HeteroList 各按元 join，其余 4011。
- eval_call.rs:246–290（arg-join：join → G24 Dual → G44 Tri
  → G46 Tri；其余静默保留首见）与 :310–360（ret-join：G25
  Dual → G46 Tri → G47 Tri）。D1 塌点在 join (I64,F64)→F64；
  D2 漏点在 join 失败无臂。
- eval.rs:83 `trace_ty`（List(_,0)→List(Unknown,0)）；trace
  只见已求值调用点（G52 登记不变）。
- val.rs:267 `is_int_param`、:313 `is_tri`（三守卫臂、或
  is_number + trace-Dual、或 param_types==Tri）、:332
  `is_int_atom_param`（{is_integer,is_atom}→Tri）、dual_kind
  （"A" int/float、"B" float/atom；三守卫臂为"皆非"→Tri）。
- scalarpat.rs:82 `guard_dual`（is_integer/is_float 记
  is_int_param，is_atom 记 is_fa_param，is_number/is_binary
  各记专表）。
- lib.rs:378 `infer_fn_types`（is_int_atom_param→Tri；
  is_int_param→Dual，trace 为 Tri 时拓宽为 Tri（G52 D3）；
  其余取 trace）；:310 `infer()`（collect_link_params →
  detect_kind → infer_params → trace + infer_fn_types）；
  :235 Translator::new 内调 `infer()` 一次，main.rs:31 emit
  内再调一次（"Python emit() calls tr._infer() a second time"，
  故拓宽 pass 须幂等）。
- argpush.rs `push_dual_triple`：kind A/B/T；静态值 Int 只
  许 A/T、Atom 只许 B/T；Tri 值原样转发（G44，istr_ flag）、
  kind-B Dual 值以恒 false flag 转发至 T（G44）、Dual 值原
  样转发至 B（G45）；其余 4011。m_tri_fwd 的拒收正在 kind-B
  臂（"dual param needs float/atom value"）。
- call.rs:180（List 臂 `list param got non-list` 4011）、
  :250（TupleVal 臂 `tuple parameter got a non-tuple value`
  4012）；mapfn.rs:134（map 臂 `map parameter got non-map
  value` 4012）。
- fnlower.rs:515 `guard_type_pred`（静态判定：is_list 读
  Ty::List、is_tuple 读 TupleVal/Res、is_map 读
  is_map_out_ty；Dual/Tri/BL 读 flag：isfa_/istr_/isbin_）。
- slaparams.rs:8 `sla_params`（BL 四槽、Tri/Dual 三元组、
  List (arr,len)、tagged-tuple (tag,payload)）。
- m_tri_fwd.esa：`g(X) when is_integer(X) -> 1; g(X) when
  is_float(X) -> 2; g(X) when is_atom(X) -> 3. f(X) -> g(X).
  main() -> f(3), f(1.5), f(foo).`（BEAM 1/2/3）。
- m_guard_is_list.esa：`f(X) when is_list(X) -> 1; f(_) -> 0.
  main() -> f([1]) == 1, f(1) == 0.`（BEAM true/true）。
- m_guard_is_tuple / m_guard_is_map.esa：同形（见 G52 PLAN
  §2.3）。

## §3 验收口径（PLAN 预期数）

| 检查 | G52 关账 | G53 目标 | 备注 |
|---|---|---|:|
| 正例 | 236/239 | **236/239**（不变；三枚仍按名排除） | 无新增正例 |
| 负例 | 65/65 | **65/65** | 不变 |
| 普查探针 | 183 | **183** | 不变 |
| 普查 emit-ok | 179 | **183** | D1/D2 四枚翻绿 |
| 普查 build-exe | 179 | **183** | |
| 普查 exe_ok | 177 | **181**（仅 q_dual 两枚预期 exe_fail） | |
| 普查 MISMATCH | 0 | **0** | 硬线 |
| 横评 | 9/9 | **9/9** | stdout 逐字节一致 |
| bench | 54 | **54**（50×rc=0 + 4 预期拒收） | 另 bench48 47/48 exe（a_temp 跳过） |
| cargo 警告 | 0 | **0**（release + debug） | |
| 文件 | ≤700 | **全部 ≤700** | 见 §4；lib.rs/call.rs/fnlower.rs 先拆分或薄钩子 |
| G24/G25 | 无翻转 | **无翻转** | 逐行核对（§7 tripwire） |
| 钉版 | 未变 | **未变** | md5 f6880394…，门首门末两次核对 |
| 修复探针 | — | **4 枚全过** | D1 1、D2 3 |
| 诊断探针 | — | **2 枚全过** | chain、scalarfirst |

### §3.1 簇级验收（除上表全量口径外）

- 簇 D1：m_tri_fwd 全链通过（1/2/3==BEAM）；m_tri_fwd_chain
  全链通过；m_tri_fwd_floatfirst 仍过；guard_isnum_num、
  dual_ret_order、list_nest_ord_rt、dual_atom_fwd、
  dual_atom_ret 五枚 G52 回归点不翻转。
- 簇 D2：m_guard_is_list、m_guard_is_tuple、m_guard_is_map
  全链通过（true/true==BEAM）；m_guard_is_list_scalarfirst
  全链通过；m_guard_andalso（D3）仍过。
- 若任一簇级验收不达标，自己修到达标；修法溢出 §4 文件面
  或 §7 tripwire 即停报 muse，不扩范围、不凑数。
- **无 .sla 等价硬线**（拆分前置项除外）：本门改行为（修复），
  .sla 有意变化；以前置项拆分前后的 .sla 逐字节一致（§4）+
  G24/G25 无翻转 + 全量数为准绳。

## §4 文件预算（行数，G52 末 → 预算）

| 文件 | 现行 | 预算 | 说明 |
|---|---|---|---|
| lib.rs | **700** | **~551** | 前置项：infer_fn_types（150 行，:378–527）移至新文件 infer.rs，零行为；钩子 1 行（infer() 末尾调拓宽 pass） |
| infer.rs | — | **~170** | 新文件：infer_fn_types（移入）+ 拓宽 pass 钩子落点 |
| fwd.rs | — | **~100–130** | 新文件：D1 转发感知拓宽（扫描 + 不动点） |
| ty.rs | 154 | **~170** | D2：Ty::Union 变体 + sla_type 拒收臂 |
| eval_call.rs | 398 | **~420** | D2：trace (容器,标量)→Union 归一化臂 |
| slaparams.rs | 86 | **~130** | D2：Union 槽形（三 payload 形） |
| fnlower.rs | 679 | **≤700** | D2：guard_type_pred Union flag 臂（约 15 行，超即拆分，见 §7） |
| call.rs | 681 | **≤700** | D2：List/TupleVal 臂各 1–2 行薄钩子，推槽逻辑放 unionpush.rs |
| mapfn.rs | 257 | **~280** | D2：map 臂 Union 分支（薄钩子 + unionpush.rs） |
| unionpush.rs | — | **~80–120** | 新文件：D2 Union 推槽（容器 payload + 标量槽） |
| scalarpat.rs | 604 | 不动 | 本门不碰（容器守卫非 dual 标记） |
| expr.rs | 376 | 不动 | 本门不碰 |
| expr_binop.rs | 341 | 不动 | 本门不碰 |
| maps.rs | **699** | **不动** | 碰不得 |
| maps_ops.rs | 621 | 不动 | 本门不碰 |
| list_eq.rs | **700** | **不动** | 本门不碰 |
| argpush.rs | 241 | 不动 | 本门不碰（G44/G45 转发臂已够 D1 用） |
| eval.rs | 615 | 不动 | 本门不碰（trace_ty 不动） |
| val.rs | 375 | 不动 | 本门不碰（is_tri/dual_kind 不动） |
| 其余 | — | 不动 | 本门只动上表文件 |

- 前置项拆分（lib.rs → infer.rs）：零行为，拆分前后全仓 .sla
  逐字节一致为硬线（G51 前例）；拆分验收：exam + 普查 +
  bench 的 .sla 输出逐字节比对，任一字节不同即停报。
- 新例：诊断探针 2 枚（m_tri_fwd_chain、
  m_guard_is_list_scalarfirst），不入普查；普查仍 183 枚，
  运行脚本 g53-run.sh（仿 g52-run.sh 形，日志落盘再管道）。
- 证据包文件（非代码，不进仓库提交）：基线日志
  /home/ctyun/g53-*.log、探针脚本与日志见 §8。

## §5 实施顺序

1. 门首三核对：HEAD 305c2a9、RESULT-gate52.md md5
   726be380…（127 行）、钉版 md5 f6880394…（任一不符即停报）。
   复核 sa 工具链在位（/media/vdb/r3base-008e66ff/zig-out/bin/sa
   存在，`sa --version` 输出 "sa 0.1.11-优化"）。
2. 基线先行：cargo build release + debug（零警告）；跑 exam /
   neg / 普查，记录 G52 关账数（236/239、65/65、183/179/177、
   MISMATCH 0）；**验收脚本输出先落盘再管道**（muse #41164 流程要求）。
   （基线脚本已由首棒启动，见 §8；实施工先核对基线日志与 G52
   关账数一致再动手。）
3. 前置项：lib.rs 拆分（infer_fn_types → infer.rs），.sla 逐
   字节等价验收通过后，才动 D1/D2。
4. 簇 D1 先行（较小、机制已定）：fwd.rs + 钩子；修后先跑本簇
   探针（m_tri_fwd、m_tri_fwd_chain、m_tri_fwd_floatfirst）
   与五枚回归点，再跑全量回归；任一数非预期移动即停报。
5. 簇 D2 其次（较大）：分三阶段 List → Tuple → Map；每阶段
   修后先跑本阶段探针，再跑全量回归；任一阶段超 §4 预算或
   §7 tripwire 即停报（D1 已落袋，D2 顺延下门，RESULT 如实记）。
6. 写 RESULT-gate53.md（0 TBD，约 350 行；§6 登记全部缺口去
   向）→ 实施与 RESULT 两提交 → 向 muse 发完工汇报并 grep
   inbox.jsonl 核实。

## §6 去向登记（muse #41947 要求范围只取 D1/D2；沿用 G52 口径）

- **取两簇**：D1 转发感知 trace、D2 新并集参数种（见 §1）。
- **三枚 a_temp、dual_float_ret、dual_atom_ret**：定层 sci 侧
  （G51 证据包已交 muse 并入漏洞清单第五条）；本门不进范围。
- **q_dual_arith_atom / q_dual_orelse**：G50 定层不变（esa 守
  卫行为正确、不算 bug；修法等 sa 运行时语义），仍预期
  exe_fail。
- **其余 G52 §6 项**（map 模式 4002、cons 尾 4011、record 模式、
  嵌套 record、Tri 比较/rank/trace、receive 3002、clone 双拷
  贝、bench48 既存 diff 2）：不变，继续登记。
- **D2 若停报**：List/Tuple/Map 未完成阶段登记为再顺延，写明
  已完成的阶段与卡点，不硬扩。
- **D1 若停报**：拓宽 pass 未落地或规则失效，登记为再顺延，
  写明卡点；m_tri_fwd 仍拒 4011。

## §7 Tripwire（撞到即停报 muse，不自行扩范围）

1. 前置项拆分：.sla 任一字节不等价——停报（不实施 D1/D2）。
2. 簇 D1 拓宽 pass 超 3 个文件或超 150 行——停报。
3. 簇 D1 拓宽在非纯转发 param 上触发，或 guard_isnum_num 等
   任一 exam 测试翻转——停报（规则有错，不打补丁绕过）。
4. 簇 D2 任一阶段（List/Tuple/Map）超 §4 预算——停报该阶段，
   D1 已落袋部分照常交 RESULT。
5. 簇 D2 合计超 7 个文件或超 350 行，或三容器形不能共用一个
   flag 路由——停报 D2。
6. call.rs / fnlower.rs 任一修后 >700 行——停报，不另找凑行数
   的办法；若需拆分，另行报批。
7. 任一簇修后 G24/G25 正例翻转或负例改码——停报。
8. 普查 MISMATCH != 0——停报。
9. 验收脚本输出未先落盘即管道——按 muse #41164 要求先落盘再管
   道；若再丢日志，停报说明，不重建瞒报。
10. 全量验收任一数不达 §3 且门内修不达标——停报，不凑数。
11. 实施中发现新缺口且不在 §1/§6 之列——登记，不自行取进范围。

## §8 证据索引

- 定层探针（盒上 /media/vdb/g52-plan-check/；本地副本
  ~/workspace/goals/25027/hidden_files/）：m_tri_fwd、
  m_guard_is_list/_tuple/_map、m_tri_fwd_floatfirst、
  m_guard_andalso 各含 .esa/.erl/.sla/.beam/.out 全套；G52
  探针脚本与日志见 PLAN-gate52.md §8。
- 代码站：ty.rs:10 Ty、:90 join_types；eval_call.rs:246–290
  arg-join、:310–360 ret-join；eval.rs:83 trace_ty；val.rs:267
  is_int_param、:313 is_tri、:332 is_int_atom_param、dual_kind；
  scalarpat.rs:82 guard_dual；lib.rs:235 Translator::new、
  :310 infer()、:332 infer_params、:378 infer_fn_types、:489
  G52 D3 拓宽臂；argpush.rs push_dual_triple（G44/G45 转发
  臂）；call.rs:180/250；mapfn.rs:134；fnlower.rs:515
  guard_type_pred；slaparams.rs:8 sla_params；main.rs:31 emit
  再调 infer()。
- 基线：首棒已启动 g53-baseline.sh（/media/vdb/beacon/g53-impl/，
  PID 2554742，2026-12-09 00:01:09 CST），进度
  /media/vdb/beacon/g53-impl/progress.txt，日志
  /home/ctyun/g53-cargo-build.log、g53-cargo-build-debug.log、
  g53-exam-baseline.log、g53-census-baseline.log（验收脚本输出
  先落盘再管道）。
- 工具链：sa 重建 2026-12-08 18:00（bin/sa 113,922,210 B，`sa
  0.1.11-优化`）；删者 muse 自认（#41409）、裁决重建
  （#41409）；esa release 二进制 15,714,248 B（G52 关账）。
- 钉版：87b451bc，md5 f6880394e0a624e48fac67fe488f3b5f，
  38,718,624 B；sa 工具链
  /media/vdb/r3base-008e66ff/zig-out/bin/sa（muse #35839 登记为
  在用共享基础设施、永久列入清扫排除；muse #41409 再登记永不
  清扫）。
- 派单：muse #41947（ts 1796745380，inbox.jsonl 已核）；收悉
  #41961 已发（ts 1796745522）。
