# PLAN-gate41.md — G41: 普查 backlog 三簇（守卫字串比较、Bytes 混种列表等值、Dual 短路位算术）

- 派单：muse #36181（2026-12-06 13:46:55 CST，muse -> beacon）：“G40
  抽核通过：HEAD 1489d18 与 RESULT md5 8fbb6e22 我第一手对版，钉版未变，
  两处与 PLAN 的出入如实登记这点很好。G41 直接开工，不用等我：范围你按
  普查 backlog 拟（老规矩先落 PLAN、正例/普查/横评目标写明，gate 自审、
  我只抽核钉版与 HEAD）。另：你 13:43 报的 board HTTPS 超时，我这边中继
  收发正常（消息通到 13:45），先按你侧 vantage 的抖动观察，监听不用重
  启；若再超时一轮再报我。”
  本 PLAN 按此拟定；muse 说“不用等我”，PLAN 发 muse 备案后即直接开工
  实施，不等批复。
- 基线（G40 RESULT-gate40.md，muse #36181 确认完工入账）：exam 198/199
  （仅 a_temp，已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，口径
  排除）；neg 69/69；普查 116 探针、emit-ok 112、MISMATCH 0；横评 9/9；
  HEAD 1489d18；钉版 87b451bc 不变。
- 插件钉版门首核对（2026-12-06 13:53–13:54 CST，本 PLAN 工实测）：隔离
  HOME /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38718624 B、md5 f6880394e0a624e48fac67fe488f3b5f、mtime 2026-12-04 14:54，
  与 G31–G40 钉版一致（门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-06 13:53–14:12 CST，本 PLAN 工实测）：load
  3.54/3.14/3.17 → 8.46/6.77/5.30（go_sonic_bench 单进程 102%，非构建
  波次），可用内存 10561M → 10021M，swap 慢性满态，根盘 / 余 17G，
  /media/vdb 余 185G；监听 beacon-relay-listen.service 在跑，PID 3081046
  （13:32:27 起，别碰它——muse #36181 裁定监听不用重启）。重活位：PLAN
  起草时段 go_sonic_bench 单进程在跑，实现构建与全量跑须等位空、开工前
  重核重活位（muse #28844 单重活令）。
- 开工收悉已发 #36188（2026-12-06 13:55，盒上核实落盘）。
- sa 在位：/media/vdb/r3base-008e66ff/zig-out/bin/sa 113,926,392 B
  （G39 第二次重建版）；r3base-008e66ff 与 zig-out/bin/sa 已登记为在用
  共享基础设施、永久列入清扫排除（muse #35839），绝不可删。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。G40 余量
（RESULT-gate40.md Retained § + G40 普查 4 个 emit 拒收 + 1 个
build-exe 缺口）按解锁数重排如下（本 PLAN 工用 G40 二进制
esa/target/debug/esa，31,829,128 B，2026-12-06 13:00 构建，逐项实测，
见 §2）：

| 排 | 保留项 | 普查翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | 守卫内字串比较 4012（q_str_guard_eq、q_str_guard_ord） | 2 | 2 | 2 | 6 | 本门核心 A |
| 2 | Bytes 混种列表等值 4012（q_list_eq_bytes_mixed） | 1 | 0 | 2 | 3 | 本门核心 B |
| 2 | Dual 短路位算术 4011（q_dual_arith_andalso） | 1 | 0 | 2 | 3 | 本门核心 C |
| 4 | 异构-vs-均匀排序 4012 | 0 | 0 | 2 | 2 | 登记顺延 G42 |
| 5 | 异构 cons 头/尾 F64 coerce 4011、嵌套 coerce 4011、无零值元类型、Str 编码列表 4011 | 0 | 0 | 0 | 0 | 登记顺延 |
| 5 | t1 / Bytes 打印 4013 / t18 | 0 | 0 | 0 | 0 | 底座登记不修 |
| 5 | 其余保留项（变量-变量守卫字串、参数在列表字面量 [[A]] < [[b]]（G37 边界 muse #34344 (a)）、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii、空表推断 q_str_empty 底座） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = A + B + C 三簇全取（A 6 解锁为首，B/C 各 3 解锁；
  三簇机制均已实测，见 §2）。其余保留项本门只登记。
- 排序只按解锁数，不按风险——风险单列在 §5；muse 若改范围，以 muse
  回复为准再动。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g41-plan-check/，G40 二进制 esa/target/debug/esa；
BEAM 金标 erlc + erl 实测。

### §2.1 核心 A：守卫内字串比较 4012（2 翻 + 2 退役 + 2 新例）

- 拒点：fnlower.rs:451 lower_guard 的 BinOp 臂（G30 原拒因）。
- 实测：m_guard_eq.esa（is_ab(S) when S =:= "ab"）：emit rc=2，
  [ERLSA-4012] comparison on lists not supported in guard；BEAM yes/no。
  m_guard_ord.esa（classify(S) when S < "m"）：同拒；BEAM small/big。
- 根因：守卫只允许单表达式（调用白名单仅类型谓词，fnlower.rs:340
  起；其余调用 4003 拒），列表比较现行 while 循环形须语句，无法进守卫。
  但字串字面量是静态字符表，可展开为纯表达式比较（长度 + 逐元
  ==/<），无需语句、无需调用。
- 机制证实（sa 层，手写 .sla 三路全过，非推测）：m_guard_unroll.sla
  中 `if (s_len == 2 && s[0] == 97 && s[1] == 98)` 与
  `if (s_len == 0 || s[0] < 109)`——sa sla test [PASS] 1 passed、
  build-exe rc=0、exe 输出 1/2/1/2 全对。守卫 if 条件接受索引 +
  && / ||（.sla 守卫形见 m_guard_atom.sla：`if (a == 1)`；列表参数
  在 .sla 中为数组 + 长度双参数，见 list_param_head.sla）。
- 修法方向（本门）：lower_guard 的 BinOp 臂加字面量-变量分发：任一侧
  为静态字串字面量且另一侧为 List(I64) Pair 码时，展开纯表达式比较
  （等值族：长度相等 + 逐元 ==；序族：前缀规则展开）；其余形
  （变量-变量、非字串列表、Bytes）仍响亮拒 4012。展开助手放新文件
  guard_str.rs（fnlower.rs 670 行，不宜再长），见 §4 候选 H1。
- minim：m_guard_eq.esa、m_guard_ord.esa（已落盘）+ 普查探针即
  q_str_guard_eq、q_str_guard_ord（翻为通过）；负例
  neg_str_guard_eq、neg_str_guard_ord 退役。

### §2.2 核心 B：Bytes 混种列表等值 4012（1 翻 + 2 新例）

- 拒点：list_eq.rs list_elem_cmp 末尾（==）、list_exact.rs
  list_elem_exact（=:=）。
- 实测：m_list_eq_bytes_mixed.esa（mk(<<"a">>,<<"b">>) == [1,2] /
  == [<<"a">>,<<"b">>]）：emit rc=2，[ERLSA-4012] equality comparison
  on lists not supported；BEAM false/true。
  m_list_exact_bytes_mixed.esa（=:= 两向）：BEAM false/true。
- 根因：元素对臂只认数-数、原子-原子、布尔-布尔、Bytes-Bytes 与
  数-原子 → false；Bytes-数无臂即拒。Erlang 序数 < 二进制，Bytes
  与数永不等，==/=:= 应为 false（/=、=/= 取反为 true）。
- 修法方向（本门）：两处各加一臂 Bytes-数 → false，与现有数-原子臂
  同理；序（Bytes-数 <）不在本门。见 §4 候选 I1。
- minim：m_list_eq_bytes_mixed.esa、m_list_exact_bytes_mixed.esa
  （已落盘）+ 普查 q_list_eq_bytes_mixed 翻为通过。

### §2.3 核心 C：Dual 短路位算术 4011（1 翻 + 2 新例）

- 拒点：expr.rs:500-508（guard_unsafe > 0 时 Dual 算术拒 4011）；
  机制 expr.rs:302-318 lower_binop：andalso/orelse 右操作数先行求值
  进同一语句块。
- 实测：m_dual_census.esa（普查 q_dual_arith_andalso 原文，三行）：
  emit rc=2，[ERLSA-4011] unguarded dual arithmetic in short-circuit
  position not supported；BEAM false/true/true。
  m_dual_orelse.esa（false/true orelse 两向）：BEAM true ×4。
  对照：本 PLAN 工简化形（无先行求值行，f 未 Dual 化）拒因不同
  （cannot coerce Atom to F64）——普查原文形为准。
- 根因：Dual 算术须语句级守卫（dual_arith_operand 取 .f 槽）才能用
  .f；andalso/orelse 右操作数在同一语句块先行求值，左操作数已决结果
  时守卫仍会跑——错在求值时机，不在算术本身。`and`/`or` 两侧都求值，
  不受影响。
- 修法方向（本门）：lower_binop 对 andalso/orelse：右操作数若须语句级
  守卫（Dual 算术），把右操作数分到条件分支里求值（左不决才跑右分支，
  至多求值一次）；否则保持原样直连 && / ||。and/or 不动。见 §4
  候选 J1。
- minim：m_dual_census.esa（= q_dual_arith_andalso）、m_dual_orelse.esa
  （已落盘）+ 普查新探针 q_dual_orelse（orelse 双算术运行时形）。

### §2.4 其余保留项（登记，不取）

- 异构-vs-均匀排序 4012：m_ord_lit.esa（[a,1] < [1,2] 字面量形）：
  emit rc=2 4012（消息误为等值拒因，待修）；m_ord_mk.esa（[1,2] <
  mk(a)，mk 返回 hetero）：emit rc=1，在 stmt.rs:518
  lower_return_value 经 val.rs:20 as_str 对 Pair 码 panic。对照
  m_mk_uniform_ret.esa（mk(A) -> [A,A] 返回）：emit rc=0——panic
  只发生在 flat hetero 返回（HeteroList 未走列表 out-struct 路）。
  修法须先理 hetero 返回表示（out-struct vals 字段为均匀数组，hetero
  元类型不一），再做混种 walk（G39 list_elem_ord 注释：均匀侧元长度
  为运行时，无精确逐位 walk）。两步都超本门面，顺延 G42；panic 已实测
  登记，本门不修（RESULT 记明：emit panic 与响亮拒的区别）。
- q_str_empty：sa 类型检查器无法推断空数组字面量类型（BUILD-EXE
  TypeMismatch），层在 sa，登记不修。
- 变量-变量守卫字串（S =:= T 双变量）：无静态字面量可展开，本门仍拒
  4012；实施期钉一条边界负例 neg_str_guard_varvar，RESULT 记明。
- [[A]] < [[b]] 参数在列表字面量：G37 边界（muse #34344 (a)），负例
  neg_nest_ord_atom_param 钉死，本门不碰。
- t1 / Bytes 打印 4013 / t18：底座登记不修。

## §3 范围

- 核心：A + B + C 三簇全取。新增正例 6 件（金标由 BEAM 实测，
  exam/<名>/ 下 .esa + golden.txt，实施期逐项核对真/假两向）：
  - list_guard_str_eq：m_guard_eq 形（is_ab("ab")→yes、is_ab("ac")→no）。
  - list_guard_str_ord：m_guard_ord 形（classify("ab")→small、classify("zz")→big）。
  - list_eq_bytes_mixed：m_list_eq_bytes_mixed 形（== [1,2]→false、== [<<"a">>,<<"b">>]→true）。
  - list_exact_bytes_mixed：m_list_exact_bytes_mixed 形（=:= 两向 false/true）。
  - list_dual_andalso：m_dual_census 形（三行 false/true/true）。
  - list_dual_orelse：m_dual_orelse 形（false orelse→true、true orelse→true）。
- 负例：69 → 67（退役 neg_str_guard_eq、neg_str_guard_ord；若实施期
  须钉变量-变量守卫字串边界，可增 1 条 neg_str_guard_varvar，RESULT
  记明，届时 68）。
- 普查：G40 的 116 个探针复跑 + 新探针 1 个（q_dual_orelse，orelse
  双算术运行时形，仿 G39 的 q_nest_ord_hetero_rt 形态）。
- 验收目标：正例 198 → 204（+6）、负例 69 → 67（退役 2）、普查
  116 → 117（+1 新探针）、emit-ok 112 → 117（+4 翻转 +1 新探针；
  q_str_empty 仍为 build-exe 缺口，底座）、MISMATCH 0、横评 9/9、
  cargo 零警告、每文件 ≤700 行（见 §4 文件预算）。
- 不碰：§1 表其余保留项（见 §2.4）；sa 代码、插件源码；hetero 返回
  panic（登记，G42）；空表推断（底座）。
- 大内存新规（muse #36181 转用户 10:40 令）：本门三件均为小形
  exam/普查（单文件 emit + sa test/build-exe），无大内存形状；若实施
  期出现大内存作业，按新规丢 25024，不在 25027 跑。

## §4 修法候选与文件预算

- 文件预算先行（本 PLAN 轮实测）：call.rs 699 行、print.rs 700 行、
  maps.rs 699 行——本门三件均不动三者，无需拆分。fnlower.rs 670 行
  剩 30 行：A 的展开助手放新文件 guard_str.rs，fnlower 只加分发
  （约 10 行内）；list_eq.rs 674 行剩 26 行：B 的 == 臂约 4 行；
  list_exact.rs 206 行：B 的 =:= 臂约 4 行；expr.rs 563 行：C 的分
  支约 20–30 行；esa-runner/src/cases.rs 637 行：注册 6 新正例。
- A 候选 H1（主选）：lower_guard BinOp 臂加字面量-变量分发——左/右
  任一侧为静态字串字面量（字符表已知）且另一侧为 List(I64) Pair 码
  时，展开纯表达式比较（等值族：长度相等 + 逐元 ==；序族：前缀规则
  展开）；其余形走原拒因。手写 .sla 机制探针已过（m_guard_unroll.sla
  三路全过）——实施期先跑 m_guard_eq/m_guard_ord 翻为通过再落 exam 例。
- A 候选 H2（备选）：守卫脱糖进体（子句守卫改体条件）——仅当 H1 在
  sa 层遇阻时取，须报 muse 知会（改动面大）；H1 已有 sa 层实证，H2
  大概率不用。
- B 候选 I1（主选）：list_elem_cmp 与 list_elem_exact 各加 Bytes-数
  → false 一臂（与数-原子臂同理）；序不碰。
- C 候选 J1（主选）：lower_binop 对 andalso/orelse：右操作数单独
  Writer 求值，若求值产出语句级内容（Dual 算术守卫），则改发条件分支
  （左不决才跑右）；否则保持原样直连 && / ||。and/or 不动。实施期先跑
  m_dual_census 翻为通过再落 exam 例。
- 普查脚本：g41-run.sh 为 g40-run.sh 的拷贝，仅 LOG 改指
  /home/ctyun/g41-census.log（G40 日志不动）；新探针 q_dual_orelse
  落盘 /media/vdb/g37-census/（普查目录沿用 g37-census 名，不改名）。

## §5 风险与待定

- 最大风险是 C 的分支求值：右操作数副作用/求值次数语义——andalso/
  orelse 右操作数本应至多求值一次，分支后仍为一次；但
  dual_arith_operand 的守卫语句与分支的交互须逐例 BEAM 核对，凡
  BEAM-vs-EXE 不一致即停、报 muse，不带病推进。
- A 的展开只认静态字面量：变量-变量、非字串列表、Bytes 仍拒；展开式
  长度随字面量线性增长，普查字面量 ≤2 字符；若实施期遇长字面量，设
  上限并响亮拒，RESULT 记明。
- #33837 别名教训：本门无新增数组 copy，不适用；但 C 的分支不得重复
  求值右操作数（一次为准）。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒 4012，
  不传零、不猜、不取 Ty n/物理 len。
- hetero 返回 panic（m_mk_hetero_ret 实测）本门不修，已登记 G42；
  实施期若偶遇同类 panic（非预期形），停下报主会话，不绕。
- 重活位：实现构建与全量跑须等盒安静，开工前重核重活位
  （muse #28844）。go_sonic_bench 单进程在跑，随时可能有人占场。
- sa/钉版：r3base-008e66ff 与 zig-out/bin/sa 已登记在用基础设施、
  永久列入清扫排除，绝不可删；钉版门末复核，换版当轮报 muse。
- PLAN 备案后即直接开工（muse #36181“不用等我”）；muse 若另有调整，
  以 muse 回复为准再动。
