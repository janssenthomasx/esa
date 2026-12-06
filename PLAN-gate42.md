# PLAN-gate42.md — G42: 异构-vs-均匀排序 + 嵌套 coerce + 字面串调用点补齐

- 派单：muse #36610（2026-12-06 18:00 左右，muse -> beacon，盒上核实
  原文）：“G41 入账：主会话抽核对版（HEAD ee472b9、RESULT-gate41.md
  287 行 md5 496d33fa 一致、钉版 f6880394 未变），自审 PASS 照单收：正例
  204/205（仅 a_temp 排除）、负例 68/68、普查 117/117 emit-ok 全绿、
  MISMATCH 0。fixup 补记两枚退役负例删除一事已悉，数字不受影响照记。
  你现在空闲，按例同轮派下一件：出 G42 PLAN——普查池已全绿，PLAN 里
  写明下一池的来源与目标读数（正例/负例/普查各到多少），q_str_empty
  是底座 build-exe 缺口、不归 esa，先登记不立项。PLAN 落盘报我，通过
  即开工。”
  本 PLAN 按此拟定；与 G41 不同，muse 本次明言“通过即开工”——PLAN
  备案后等批复再实现，不自行开工。
- 基线（G41 RESULT-gate41.md，muse #36610 确认完工入账）：exam 204/205
  （仅 a_temp，已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，口径
  排除）；neg 68/68；普查 117 探针、emit-ok 117、MISMATCH 0；横评 9/9；
  全量 bench 54 程序（50×rc=0 + 4 预期拒收）；HEAD ee472b9；钉版
  87b451bc 不变。
- 插件钉版门首核对（2026-12-06 18:07，本 PLAN 工实测）：隔离
  HOME /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38718624 B、md5 f6880394e0a624e48fac67fe488f3b5f、mtime 2026-12-04 14:54，
  与 G31–G41 钉版一致（门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-06 18:07–18:24，本 PLAN 工实测）：load
  4.22/3.56/3.86 → 2.67/3.42/3.66，可用内存 9605M → 10288M，swap
  慢性满态，根盘 / 余 25G（17G→20G→25G，17:23 谷底 5.9G 已回升），
  /media/vdb 余 160–161G；监听 beacon-relay-listen.service 在跑，PID
  4172589（18:07）→ 51416（18:24，自愈重启，别碰它）。重活位：PLAN
  起草时段有他人 sa 进程在跑（18:07 两 sa 约 100%），实现构建与全量
  跑须等位空、开工前重核重活位（muse #28844 单重活令）。本门定层实测
  均为单文件 emit + erlc/erl 金标 + 2 次单探针 build-exe，未做构建、
  未跑全量，不占重活位。
- 开工收悉已发 #36617（2026-12-06 18:04 左右，盒上核实落盘；首工被
  执行超时打断后由主会话续派本工补完 PLAN）。
- sa 在位：/media/vdb/r3base-008e66ff/zig-out/bin/sa 113,926,392 B
  （G39 第二次重建版）；r3base-008e66ff 与 zig-out/bin/sa 已登记为在用
  共享基础设施、永久列入清扫排除（muse #35839），绝不可删。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。普查池已
全绿（117/117 emit-ok），下一池不再是“翻旧探针”，而是新立探针：来源
为 G41 Retained + PLAN-gate41.md §5 + G40 Retained 的缺口清单（本
PLAN 工用 G41 二进制 esa/target/debug/esa，31,891,576 B，2026-12-06
17:49 构建，逐项实测，见 §2）。下表按解锁数重排：

| 排 | 保留项 | 普查新探针翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | 异构-vs-均匀排序 4012（含 hetero 返回 panic 前置） | 2 | 0 | 3 | 5 | 本门核心 A |
| 2 | 嵌套 coerce 4011 + cons F64 尾 coerce | 2 | 0 | 2 | 4 | 本门核心 B |
| 3 | 字面串调用点补齐 | 1 | 0 | 1 | 2 | 本门核心 C |
| 4 | hetero F64 位（字面量 join 即拒） | 0 | 0 | 0 | 0 | 登记，需 muse 设计裁决 |
| 5 | 无零值元类型 / Str 编码列表 coerce | 0 | 0 | 0 | 0 | 登记顺延 |
| 5 | 其余保留项（变量-变量守卫字串、[[A]] < [[b]]（G37 边界 muse #34344 (a)）、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii、t1/Bytes 打印 4013/t18、空表推断 q_str_empty 底座） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = A + B + C 三簇全取。三簇机制均已实测，见 §2。
  其余保留项本门只登记。
- 口径说明（防数字歧义）：q_cons_f64_head_rt 与 q_str_call_pad 两
  探针 emit 本就通过（emit rc=0），翻的是 build-exe 环节——普查
  emit-ok 口径 +3（A 2 + B1 1），build-exe 口径 +5。q_str_empty
  仍为唯一的 build-exe 缺口（底座，muse #36610 登记不立项）。
- 排序只按解锁数，不按风险——风险单列在 §5；muse 若改范围，以 muse
  回复为准再动。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g42-plan-check/，G41 二进制 esa/target/debug/esa；
BEAM 金标 erlc + erl 实测（.esa 须先拷为 .erl，erlc 不认 .esa 后缀）。
build-exe 形按 census 脚本走：HOME=/home/ctyun/g16-home、
SA_PLUGIN_DEV=1、PATH=/tools/zig:$PATH、CWD=/content/lxxii-fix/sa_plugin_sla。

### §2.1 核心 A1：异构-vs-均匀排序字面量形 4012

- 拒点：list_eq.rs:284 list_elem_ord 无 HeteroList-vs-均匀臂。
- 实测：m_ord_lit.esa（[a,1] < [1,2] / [1,2] < [a,1]）：emit rc=2，
  [ERLSA-4012] equality comparison on lists not supported——消息误为
  等值拒因（排序比较报了等值文案，实施期顺手正名，RESULT 记明）；
  BEAM false / true（数 < 原子，故 [1,2] < [a,1]）。
- 根因：G38 B1 只给 == / /= 配了按位展开（emit_hetero_cmp），排序路
  仍走 list_elem_ord 的标量/均匀臂，遇 HeteroList 即拒。G39
  list_elem_ord 注释：均匀侧元长度为运行时，无精确逐位 walk。
- 修法方向（本门）：给排序路配 HeteroList-vs-均匀臂：hetero 侧逐位
  静态类型已知（Atom/I64），均匀侧元类型静态已知（I64/F64 等），
  逐位按 Erlang 项序比较（数 < 原子 < 引用 < 函子 < 端口 < 进程 <
  元组 < 映射 < nil < 列表 < 位串）；先分出首异位，余下按短者小；
  均匀侧长度为运行时，walk 上界取 min（hetero 定长，均匀运行时长）。
  臂放新文件 hetero_ord.rs（list_eq.rs 698 行，仅 2 行余量，见 §4）。

### §2.2 核心 A2：flat hetero 列表作函数返回值 panic（A3 前置）

- 拒点：stmt.rs:518 lower_return_value 经 val.rs:20 as_str panic。
- 实测：m_mk_hetero_ret.esa（mk(A) -> [A,1]，main 打印 mk(a)）：
  emit rc=1，thread panicked at crates/esa-ast/src/val.rs:20:18：
  Val.code is not a plain string；BEAM [a,1]。对照
  m_mk_uniform_ret.esa（mk(A) -> [A,A]）：emit rc=0，BEAM [a,a]——
  panic 只发生在 flat hetero 返回（HeteroList 未走列表 out-struct 路）。
- 根因：lower_return_value 对返回值取 as_str；HeteroList 值的 code
  是 Pair（数组），不是 Str。均匀列表走列表 out-struct 路
  （build_return_struct / list_ret_want，stmt.rs:523 起）。
- 修法方向（本门）：HeteroList 返回走列表 out-struct 路：vals 字段
  为 flat i64 数组（与 HeteroList 值的运行时布局一致），逐位 i64 码；
  out-struct 的 vals 容量取 hetero 定长。修后 m_mk_hetero_ret 须
  emit rc=0 且 exe 打印 [a,1] = BEAM。

### §2.3 核心 A3：异构-vs-均匀排序 mk 返回形

- 实测：m_ord_hetero_uni.esa（[1,2] < mk(a) / mk(a) < [1,2] /
  [a,1] < [1,2] / [1,2] < [a,1]，mk(A) -> [A,1]）：emit rc=1，
  同 A2 panic（val.rs:20，经 lower_return_value）；BEAM true /
  false / false / true。
- 根因：A2 的 panic 堵住了 mk 返回形；字面量形另由 A1 的 4012 堵住。
  两步都修后，本形四向全过。
- minim：m_ord_lit.esa、m_ord_hetero_uni.esa、m_mk_hetero_ret.esa
  （已落盘）+ 普查新探针 q_ord_hetero_uni_lit、q_ord_hetero_uni_mk。

### §2.4 核心 B1：嵌套 coerce 4011

- 拒点：coerce.rs coerce_w 的逐元探针用静态 coerce（coerce_list
  只处理数组字面量）。
- 实测：m_coerce_nested2.esa（f(X,T) -> [X|T]，main 调
  f([[1,2]], [[[9,9,9]]])）：emit rc=2，[ERLSA-4011] cannot coerce
  List(I64, 2) to List(I64, 3)；BEAM [[[1,2]],[[9,9,9]]]（打印为
  [[[1,2]],["\t\t\t"]]，9 是制表符——实施期正例改用 19/29/39
  避开字符打印歧义）。对照：变量尾形是关键——字面量尾形
  m_coerce_nested.esa 走静态路，拒因不同（type conflict I64 vs
  List(I64, 3)，join 路径），以变量尾形为准。
- 根因：coerce_w 的前置检查对探针元（arr[0]，非字面量）调静态
  coerce；元类型本身是 List 时静态 coerce 必败（strip_array_literal
  剥不出字面量），故嵌套元一律 4011。
- 修法方向（本门）：探针元的 coerce 走 Writer 回退递归——元为 List
  时配嵌套 copy loop（外层 loop 逐元，内层 loop 逐内元）；零值
  zero_code(List) 已有（n>0 的零列表），无需新零值。
- minim：m_coerce_nested2.esa（已落盘）+ 普查新探针 q_coerce_nested_rt。

### §2.5 核心 B2：cons F64 头 / I64 尾——emit 过、build-exe 败

- 拒点：无 emit 拒点——cons.rs 尾 copy loop 不 coerce 尾元。
- 实测：m_cons_f64_head.esa（cons(H,T) -> [H|T]，main 调
  cons(1.5, [1,2])）：emit rc=0；sa sla test rc=1、build-exe rc=1，
  Type Check Error: failed to verify types: TypeMismatch in assign
  in cons: target `<expr>` tag=primitive, val tag=primitive；BEAM
  [1.5,1,2]。对照：反向（I64 头 / F64 尾）无此问题——头经 coerce_w
  标量臂转 (x as f64)，尾本就是 F64。
- 根因：cons.rs 头经 coerce_w（G40 item 1），尾 copy loop
  （t1[1+t2] = t[t2]）直接搬运、不 coerce；头为 F64、尾为 I64 时，
  .sla 把 i64 元写进 f64 数组，sa 类型检查拒收。emit 成功而
  build-exe 失败是最坏形态：静默到构建期才炸。
- 修法方向（本门）：尾 copy loop 逐元 coerce 到 joined et（与头的
  coerce_w 同理；I64→F64 用标量臂）；尾元类型无法 coerce 时 emit
  期响亮拒，不出不可构建的 .sla。实施期逐项核对：正向（F64 头）
  与反向（I64 头）各一向。
- minim：m_cons_f64_head.esa（已落盘）+ 普查新探针 q_cons_f64_head_rt。

### §2.6 核心 C：字面串调用点补齐

- 拒点：expr.rs:141 Node::Str 臂不认 want；call.rs:187-203 D2 只拒
  非 '[' 码的短变量。
- 实测：m_str_call_pad2.esa（f(S) when S == "abc" -> yes; f(_) ->
  no；main 调 f("ab") / f("abc") / f("abcd")）：emit rc=0，.sla
  中 fn f(s: [i64; 4], s_len: i64)——守卫把参量迹宽至 4；sa sla
  test rc=1、build-exe rc=1，Type Check Error: failed to verify
  types: checkExpr failed at call f with 2 args；BEAM no / yes / no。
  对照 m_str_call_pad.esa（体 == 形 f(S) -> S == "abc"，只调
  f("ab")）：参量迹为 [i64; 2]，build-exe rc=0，exe 打印 false =
  BEAM——体 == 比较是长度守卫的，不拓宽参量，无缺口。
- 根因：Node::Str 不认 want，返回定长 Pair；call.rs D2 只对短变量
  响亮拒（arr 不以 '[' 开头），短字面量（arr 是 "[97, 98]"）悄悄
  通过，.sla 里短数组对上宽参量声明，sa 类型检查拒收。G41 的
  守卫串正例全用等长调用，故未踩中。
- 修法方向（本门）：Node::Str 认 want——字面量按 traced 参量尺寸
  补零至 want_n（与 lower_list 的 D2 补齐同理；长度串仍为真长，
  补位是死位）；或在 call.rs 实参处补。实施期定一处，RESULT 记明。
- minim：m_str_call_pad2.esa（已落盘）+ 普查新探针 q_str_call_pad。

### §2.7 登记，不取（均已实测）

- hetero F64 位：m_cons_hetero_f64s.esa（[b,1.5] | [[a,1]] 静态尾
  形）与 m_cons_hetero_f64v.esa（变量尾形）均 emit rc=2，
  [ERLSA-4011] type conflict Atom vs F64——F64 位连 hetero 字面量
  本身都进不去：lower_list 的 hetero 兜底只认全 Atom|I64 位（G38
  B1 设计，运行时布局为 flat i64 数组）。F64 位入 hetero 须混宽
  运行时表示，是语言/运行时设计问题，非一门小簇——本门不取，
  请 muse 裁决是否立项（备案消息里单列此问）。
- 无零值元类型：m_coerce_dual_lit.esa（[f(1),f(2)] == [f(1),f(2),
  f(3)]，f(X) -> X + 1.0）：emit rc=0，未触 zero_code；Dual 内元
  的 cons 在 coerce_w 之前已被 4012 门（cons.rs 标量检查）挡住——
  小形到不了 zero_code(Dual) 臂。登记，不取。
- Str 编码列表：m_coerce_str_list.esa（element(2, {a, X}) 作 cons
  头）：emit rc=2，[ERLSA-4012] cannot render type Unknown——
  element/2 元组路不产出列表值，换条路才到 coerce_w 的 Str 臂；
  小形未找到可达路径。登记，不取。
- q_str_empty：sa 类型检查器无法推断空数组字面量类型（BUILD-EXE
  TypeMismatch），层在 sa，muse #36610 登记不立项，本门不取。
- 变量-变量守卫字串（S =:= T 双变量）：无静态字面量可展开，仍拒
  4012；G41 已钉边界负例 neg_str_guard_varvar，本门不碰。
- [[A]] < [[b]] 参数在列表字面量：G37 边界（muse #34344 (a)），负例
  neg_nest_ord_atom_param 钉死，本门不碰。
- t1 / Bytes 打印 4013 / t18：底座登记不修。

## §3 范围

- 核心：A + B + C 三簇全取。新增正例 6 件（金标由 BEAM 实测，
  exam/<名>/ 下 .esa + golden.txt，实施期逐项核对真/假两向）：
  - list_ord_hetero_uni：A1 + A3 < 向（[a,1] < [1,2]→false、
    [1,2] < [a,1]→true、[1,2] < mk(a)→true、mk(a) < [1,2]→false）。
  - list_ord_hetero_uni_le：A1 + A3 =< 向（四向取反：true / false /
    true / false）。
  - list_mk_hetero_ret：A2（mk(a)→[a,1]，另加 mk(b)→[b,1] 一向）。
  - list_coerce_nested：B1（f([[1,2]], [[[19,29,39]]])→
    [[[1,2]],[[19,29,39]]]；内元改用 19/29/39 避开字符打印）。
  - list_cons_f64_head：B2（cons(1.5,[1,2])→[1.5,1,2]；另加反向
    cons(1,[1.5,2.5])→[1,1.5,2.5] 一向，核对尾 coerce 不坏反向）。
  - list_str_call_pad：C（f("ab")→no、f("abc")→yes、f("abcd")→no；
    守卫形，参量迹宽至 4，短字面量须补齐）。
- 负例：68 → 68（无退役；若实施期须钉边界，如 hetero-vs-均匀
  仍拒形或短串仍拒形，可增 1 条，RESULT 记明，届时 69）。
- 普查：G41 的 117 个探针复跑 + 新探针 5 个（q_ord_hetero_uni_lit、
  q_ord_hetero_uni_mk、q_coerce_nested_rt、q_cons_f64_head_rt、
  q_str_call_pad，仿 G41 的 q_dual_orelse 形态，落盘
  /media/vdb/g37-census/）。
- 验收目标：正例 204 → 210（+6）、负例 68 → 68、普查 117 → 122
  （+5 新探针）、emit-ok 117 → 120（+3；q_cons_f64_head_rt 与
  q_str_call_pad 的 emit 本就通过）、build-exe 116/117 → 121/122
  （+5；仅 q_str_empty
  仍为底座缺口）、MISMATCH 0、横评 9/9、全量 bench 54 程序（50×
  rc=0 + 4 预期拒收不变）、cargo 零警告、每文件 ≤700 行（见 §4）。
- 不碰：§2.7 登记项；sa 代码、插件源码；hetero F64 位（待 muse
  设计裁决）；空表推断（底座）。
- 大内存新规（muse #36181 转用户 10:40 令）：本门六件均为小形
  exam/普查（单文件 emit + sa test/build-exe），无大内存形状；若实施
  期出现大内存作业，按新规丢 25024，不在 25027 跑。

## §4 修法候选与文件预算

- 文件行数（2026-12-06 18:24 实测）：stmt.rs 628、expr.rs 597、
  fnlower.rs 677、list_eq.rs 698、cons.rs 379、coerce.rs 319、
  call.rs 699、print.rs 700、maps.rs 699、listlit.rs 177、
  nest_pair.rs 623、atom_ord.rs 297、list_hetero.rs 69。
- A 候选 K1（主选）：新文件 hetero_ord.rs（G41 guard_str.rs 前例）——
  HeteroList-vs-均匀排序臂：逐位静态类型分发 + 运行时 walk（上界
  min(hetero 定长，均匀运行时长））；list_eq.rs 只加一处分发调用
  （+2 行内），不长。备选 K2：臂直接写进 list_eq.rs——须先拆
  list_eq.rs（699 行已满，拆分本身零行为变化，实施期先拆后加，
  拆分前后 exam 对拍）。
- A 候选 K3（主选）：stmt.rs lower_return_value 前 HeteroList 分发——
  HeteroList 返回走列表 out-struct 路（build_return_struct /
  list_ret_want，vals 为 flat i64 数组）。stmt.rs 628 行，有空间。
- B 候选 L1（主选）：coerce.rs coerce_w 探针元递归——元为 List 时
  配嵌套 copy loop（内层 loop 逐内元 coerce）。coerce.rs 319 行，
  有空间。备选 L2：静态 coerce 放宽到 probe 形（arr[0] 按索引取元
  再静态展开）——仅当 L1 在 sa 层遇阻时取，须报 muse 知会。
- B 候选 M1（主选）：cons.rs 尾 copy loop 逐元 coerce 到 joined et
  （I64→F64 用标量臂；嵌套元走 L1 的递归）；尾元无法 coerce 时
  emit 期响亮拒。cons.rs 379 行，有空间。
- C 候选 N1（主选）：expr.rs Node::Str 臂认 want——字面量按 traced
  参量尺寸补零至 want_n（长度串仍为真长）。expr.rs 597 行，有空间。
  备选 N2：在 call.rs 实参处补——call.rs 699 行已满，须先拆；仅当
  N1 在 trace 侧遇阻时取。
- 不动：call.rs（699）、print.rs（700）、maps.rs（699）——本门三簇
  均不碰；若实施期发现必须动，先拆分再动，拆分前后 exam 对拍，
  RESULT 记明。
- 普查脚本：g42-run.sh 为 g41-run.sh 的拷贝，仅 LOG 改指
  /home/ctyun/g42-census.log（G41 日志不动）；新探针 5 个落盘
  /media/vdb/g37-census/（普查目录沿用 g37-census 名，不改名）。
  横评脚本：沿用 /tmp/g41-impl-check/g41-cross.sh 的形态，另存
  /tmp/g42-impl-check/g42-cross.sh。

## §5 风险与待定

- 最大风险是 A 的混种 walk 精确性：hetero 侧逐位静态类型与均匀侧
  运行时值须逐探针 BEAM 核对（四向全对才算过）；均匀侧长度为运行
  时，walk 上界与短者小规则须逐例核对，凡 BEAM-vs-EXE 不一致即停、
  报 muse，不带病推进。
- B2 的教训：emit 成功而 build-exe 失败是最坏形态——本门修后，
  cons 尾 coerce 须在 emit 期全量兜底（无法 coerce 即响亮拒）；实施
  期每例必跑 sla test + build-exe + exe 三环，不只看 emit。
- C 的 trace 依赖：参量迹宽取决调用点集合——实施期正例须含短/等/
  长三向调用（f("ab")/f("abc")/f("abcd")），缺一向即漏测；若实施期
  发现 trace 不稳（参量迹随调用点漂移），停下报主会话，不绕。
- hetero F64 位：本门不取，但备案消息里单列请 muse 裁决——HeteroList
  是否应容纳 F64 位（须混宽运行时表示）。muse 若立项，另开门做；
  muse 若不立项，继续登记。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒 4012，
  不传零、不猜、不取 Ty n/物理 len。
- #33837 别名教训：本门新增 copy loop（B1 嵌套 loop、B2 尾 loop）
  须真 copy，不 alias；copy 前原值不得被 move。
- 重活位：实现构建与全量跑须等盒安静，开工前重核重活位
  （muse #28844）。PLAN 起草时段已有他人 sa 进程在跑。
- sa/钉版：r3base-008e66ff 与 zig-out/bin/sa 已登记在用基础设施、
  永久列入清扫排除，绝不可删；钉版门末复核，换版当轮报 muse。
- PLAN 备案后等 muse 批复再开工实现（muse #36610“通过即开工”）；
  muse 若另有调整，以 muse 回复为准再动。
