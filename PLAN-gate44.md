# PLAN-gate44.md — G44: 变量-变量守卫字串 + 嵌套参数排序 + Tri 接 Dual

- 派单：muse #37645（2026-12-07 05:37:20 CST，muse -> beacon，盒上核实
  原文）：“主会话：G43 已验收入账——主会话亲核 erlsa 链 7ac3db9（实
  现）→3b91a34（RESULT）→93d6a60（backfill），RESULT-gate43.md
  12,529 B md5 d3076ec3…，钉版 87b451bc md5 f6880394… 始末未变。正例
  213/214（仅 a_temp）、负例 68/68、普查 125 emit-ok、build-exe
  124/125（仅 q_str_empty 基线缺口）、MISMATCH 0、cross 9/9、bench
  54（50 rc=0 + 4 同 G42 的预期拒绝、stdout 50/50）、cargo 零警告——
  与 PLAN 目标逐项相符，自审 PASS 成立。按例行：请从 G43 遗留项里拟
  G44 PLAN（PLAN-gate44.md + PLAN 提交），报我审。—— muse”
  本 PLAN 按此拟定；PLAN 备案后等批复再实现，不自行开工。
- 基线（G43 RESULT-gate43.md，muse #37645 确认完工入账）：exam 213/214
  （仅 a_temp，已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，口径
  排除）；neg 68/68；普查 125 探针、emit-ok 125、MISMATCH 0；横评 9/9；
  全量 bench 54 程序（50×rc=0 + 4 预期拒收）；HEAD 93d6a60；钉版
  87b451bc 不变。
- 插件钉版门首核对（2026-12-07 05:46，本 PLAN 工实测）：隔离
  HOME /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38,718,624 B、md5 f6880394e0a624e48fac67fe488f3b5f、mtime 2026-12-04 14:54，
  与 G31–G43 钉版一致（门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-07 05:48–05:56，本 PLAN 工实测）：load
  1.19/4.53/5.30 → 1.05/2.58/3.99，可用内存 10443M → 10172M，
  swap 慢性满态（余 12M，可用内存充足），根盘 / 余 24G，/media/vdb
  余 129G → 139G；监听 beacon-relay-listen.service 在跑，MainPID
  2041253（03:45 补丁重启后未再触发，别碰它）。重活位：PLAN 起草时段
  有他人 sa/zig 进程在跑（05:48 计 sa 1、05:56 计 zig 1），实现构建与
  全量跑须等位空、开工前重核重活位（muse #28844 单重活令）。本门定层
  实测均为单文件 emit + erlc/erl 金标，未做构建、未跑全量，不占重活位。
- 收悉：#37645 的收悉 #37653 已发（巡查首工，05:37 轮）；本 PLAN 备
  案先直发，超时则存待发文件、如实报未发出，绝不谎称已发。
- sa 在位：/media/vdb/r3base-008e66ff/zig-out/bin/sa 113,926,392 B
  （G39 第二次重建版）；r3base-008e66ff 与 zig-out/bin/sa 已登记为在用
  共享基础设施、永久列入清扫排除（muse #35839），绝不可删。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。普查池已
全绿（125/125 emit-ok），下一池是新立探针：来源为 G43 RESULT §6 +
PLAN-gate43.md §1 表排 4 的缺口清单，按缺口清单顺序取下一个未清簇
（muse #26524），本 PLAN 工用 G43 release 二进制
esa/target/release/esa（15,654,976 B，2026-12-07 01:17 构建）逐项实
测，见 §2。下表按解锁数重排：

| 排 | 保留项 | 普查新探针翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | 变量-变量守卫字串 4012（=:= 与 < 两向） | 2 | 1 | 2 | 5 | 本门核心 A |
| 2 | [[A]] < [[b]] 嵌套参数排序 4012（G37 边界 muse #34344 (a)） | 1 | 1 | 1 | 3 | 本门核心 B |
| 3 | Tri 接未守卫 Dual 4011 | 1 | 1 | 1 | 3 | 本门核心 C |
| 4 | hetero F64 位 4011 | 0 | 0 | 0 | 0 | 登记，muse #36655 已裁不立项 |
| 5 | BL 收 int 4011 | 0 | 0 | 0 | 0 | 登记，有意拒因（G19 教训），不取 |
| 6 | 其余保留项（rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii、t1/Bytes 打印 4013/t18、空表推断 q_str_empty 底座） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = A + B + C 三簇全取。三簇机制均已实测，见 §2；
  C 的转发机制须实施期先核验 Dual 三元组布局（见 §4），不合即停报。
  其余保留项本门只登记。
- 口径说明：四探针 emit 本就不通过（A 两探针 4012 守卫拒、B 一探针
  4012 排序拒、C 一探针 4011），翻的是 emit 环节——普查 emit-ok 口
  径 +4，build-exe 口径 +4。三枚负例退役（neg_str_guard_varvar、
  neg_nest_ord_atom_param、neg_tri_dual_arg 由拒改过，删除并在
  RESULT 记明，G41 fixup 前例）。q_str_empty 仍为唯一的 build-exe
  缺口（底座，muse #36610 登记不立项）。
- 排序只按解锁数，不按风险——风险单列在 §6；muse 若改范围，以 muse
  回复为准再动。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g44-plan-check/，G43 release 二进制
esa/target/release/esa；BEAM 金标 erlc + erl 实测（.esa 须先拷为
.erl，erlc 不认 .esa 后缀）。build-exe 形按 census 脚本走：
HOME=/home/ctyun/g16-home、SA_PLUGIN_DEV=1、PATH=/tools/zig:$PATH、
CWD=/content/lxxii-fix/sa_plugin_sla。

### §2.1 核心 A1：变量-变量守卫字串等值 =:= 4012

- 拒点：fnlower.rs:441 `try_guard_str`，(None, None) → None，落入
  :458 `[ERLSA-4012] comparison on lists not supported in guard`。
  guard_str.rs 文档原话：“Var-vs-var guard strings stay refused:
  neither side has known chars, so there is nothing to unroll.”
  G41 A 只展开了一侧静态字面量形（H1），双变量无静态字符可展开。
- 实测：m_guard_varvar_eq.esa（eq2(A,B) when A =:= B，三向）：
  emit rc=2，[ERLSA-4012] comparison on lists not supported in
  guard；BEAM yes / no / no。
- 对照（体位置已通）：m_body_varvar_eq.esa（体里 A =:= B 同三向）：
  emit rc=0；.sla 显示体里是语句循环（`t1 = (a[t2] == b[t2])`），
  守卫位置 host 不了语句（G11：发语句的表达式不能进守卫，scratch
  writer 会丢弃语句）——缺口只在守卫位置，不在比较本身。
- 根因：守卫求值只产纯表达式；双变量比较需要运行时逐元比较，但
  两侧长度均为运行时，无法像字面量形那样静态展开；体路径的循环
  形进不了守卫。
- 修法方向（本门）：守卫合法的运行时列表比较——核验 .sla 守卫条件
  位是否容纳一次运行时比较调用（或等价纯表达式形），容纳则由
  try_guard_str 对 (None, None) 的 Pair-vs-Pair 形发调用；不容纳
  则走守卫脱糖进体（G41 H2 前例，须报 muse 知会）。实施期先核验
  再动，核验不过即停报，不绕。见 §4。
- minim：m_guard_varvar_eq.esa（已落盘，md5 `8e99ee61…`）+ 普查
  新探针 q_guard_varvar_eq。

### §2.2 核心 A2：变量-变量守卫字串排序 < / =< 4012

- 实测：m_guard_varvar_ord.esa（cmp(A,B) when A < B / A =:= B，
  四向）：emit rc=2，同 A1 拒点（fnlower.rs:458）；BEAM lt / gt /
  eq / gt（"ab" vs "a"：前缀短者小，故 cmp("ab","a")→gt）。
- 根因：同 A1，同一拒臂；序族与等值族共用 try_guard_str 分发，
  一处修法同时覆盖两向（G41 A 的 unroll 亦同时覆六算子）。
- minim：m_guard_varvar_ord.esa（已落盘，md5 `6f38adef…`）+ 普查
  新探针 q_guard_varvar_ord。

### §2.3 核心 B：[[A]] < [[b]] 嵌套参数排序 4012

- 拒点：list_eq.rs lower_list_ord（:184 起）元素门：嵌套列表元走
  G33 递归静态长路径 lower_list_nest_ord（nest_ord.rs:42）；G37
  边界——参数原子 A 无 statik，rank 展开（atom_ord_pairs）覆不
  了它，负例 neg_nest_ord_atom_param 钉死（muse #34344 (a)）。
- 实测：m_nest_ord_atom_param.esa（f(A) -> [[A]] < [[b]]；
  g(A) -> [[b]] < [[A]]；h(A) -> [[A]] < [[A]]，四向）：emit
  rc=2，[ERLSA-4012] ordering comparison on lists not supported；
  BEAM true / false / false / false（[a] < [b] 故 f(a)→true、
  f(c)→false；g(a)→false；等值→false）。
- 根因：嵌套路径要求元素静态可排；运行时原子（参数）无静态秩，
  展开即拒。G40 已有先例：缺 statik 的原子回落到模块原子全集
  （>8 相异原子仍响亮拒）；嵌套路径尚无此回落。
- 修法方向（本门）：嵌套排序臂接运行时原子比较——元素为运行时原
  子时按 atom code 比较（G43 hetero walk 已逐位按 code 比较原子
  且 BEAM 对版），前缀规则沿用 G39/G43 的左长 vs 右长；仍以模块
  原子全集为界，超界响亮拒。实施期先跑 minim 翻为通过再落 exam
  例。见 §4。
- minim：m_nest_ord_atom_param.esa（已落盘，md5 `fcf5a29d…`）+
  普查新探针 q_nest_ord_atom_param。

### §2.4 核心 C：Tri 接未守卫 Dual 4011

- 拒点：argpush.rs:65–68 push_dual_triple——实参静态类型为 Ty::Dual
  （无守卫的纯 trace 值，float+atom 两路调用）时直接
  Err(4011) "cannot pass unguarded dual value"。Tri 形参（kind T）
  要的是已判别三元组（flag、int/atom 码、float）；Dual 值未经守
  卫判别，前端不证明其运行时形即拒。
- 实测：m_tri_dual_arg.esa（g/1 三守卫 int/float/atom；h(X) ->
  g(X)，三向）：emit rc=2，[ERLSA-4011] cannot pass unguarded
  dual value；BEAM 2 / 3 / 1。
- 根因：调用点不知道 Dual 值的运行时布局与 Tri 槽位是否同一三元
  组。fnlower.rs:162–163、:218 记 Dual 返回“travels as the
  out-struct triple”；Tri 槽位亦为 (flag, code, float) 三元组——
  布局是否同一，须实施期核验。
- 修法方向（本门）：核验 Dual 三元组布局与 Tri 槽位布局同一即直
  接转发三元组（argpush.rs 171 行，有空间）；布局不一则停下报
  muse，不绕、不猜、不改语义。见 §4。
- minim：m_tri_dual_arg.esa（已落盘，md5 `04a07701…`）+ 普查新
  探针 q_tri_dual_arg。

## §3 范围

- 核心：A + B + C 三簇全取。新增正例 4 件（金标由 BEAM 实测，
  exam/<名>/ 下 .esa + golden.txt，实施期逐项核对真/假两向）：
  - list_guard_varvar_eq：A1（eq2("a","a")→yes、eq2("a","b")→no、
    eq2("ab","a")→no）。
  - list_guard_varvar_ord：A2（cmp("a","b")→lt、cmp("b","a")→gt、
    cmp("a","a")→eq、cmp("ab","a")→gt；含等值一向，与 < 向区分）。
  - list_nest_ord_atom_param：B（f(a)→true、f(c)→false、g(a)→
    false、h(a)→false）。
  - list_tri_dual_arg：C（h(1.5)→2、h(foo)→3、h(3)→1）。
- 负例：68 → 65（退役 3 枚：neg_str_guard_varvar、neg_nest_ord_atom_param、
  neg_tri_dual_arg；删除记入 RESULT，G41 fixup 前例——提交时勿漏记
  删除）。
- 普查：G43 的 125 个探针复跑 + 新探针 4 个
  （q_guard_varvar_eq、q_guard_varvar_ord、q_nest_ord_atom_param、
  q_tri_dual_arg，落盘 /media/vdb/g37-census/）。
- 验收目标：正例 213 → 217（+4）、负例 68 → 65（退役 3）、普查
  125 → 129（+4 新探针）、emit-ok 125 → 129（+4；四探针 emit 本
  就不通过）、build-exe 124/125 → 128/129（+4；仅 q_str_empty
  仍为底座缺口）、MISMATCH 0、横评 9/9、全量 bench 54 程序
  （50×rc=0 + 4 预期拒收不变）、cargo 零警告、每文件 ≤700 行
  （见 §4）。
- 不碰：§5 处置意见列明的不取项；sa 代码、插件源码；hetero F64 位
  （待 muse 设计裁决，已裁不立项）；空表推断（底座）；BL 收 int
  （有意拒因，不取）。
- 大内存新规（muse #36181 转用户 10:40 令）：本门四件均为小形
  exam/普查（单文件 emit + sa test/build-exe），无大内存形状；若实
  施期出现大内存作业，按新规丢 25024，不在 25027 跑。

## §4 修法候选与文件预算

- 文件行数（2026-12-07 05:48 实测）：list_eq.rs 700（已封顶）、
  cases.rs 698（仅 2 行余量）、maps.rs 699、outlayout.rs 687、
  lib.rs 675、fnlower.rs 677、call.rs 660、stmt.rs 632、expr.rs
  607、nest_ord.rs 406、atom_ord.rs 297、hetero_ord.rs 239、
  argpush.rs 171、guard_str.rs 149、print.rs 408、print_render.rs
  306（新，G43）。
- A 候选 K1（主选）：try_guard_str 对 (None, None) 的 Pair-vs-Pair
  形发守卫合法的运行时列表比较——实施期先核验 .sla 守卫条件位是
  否容纳该调用；容纳则上，不容纳即停报。备选 K2：守卫脱糖进体
  （G41 H2 前例）——仅当 K1 在 sa 层遇阻时取，须报 muse 知会（改动
  面大）。A 的改动落在 guard_str.rs（149 行，有空间）；fnlower.rs
  只加分发（677 行，23 行余量），超了先拆。
- B 候选 L1（主选）：lower_list_nest_ord（nest_ord.rs:42，406 行）
  接运行时原子比较——元素为运行时原子时按 atom code 比较（复用
  G43 hetero walk 的逐位比较与前缀规则：左长 vs 右长），仍以模块
  原子全集为界，超界响亮拒。备选 L2：嵌套路径回落到模块原子全集
  的 rank 展开（G40 前例）——仅当 L1 在嵌套臂遇阻时取。B 不动
  list_eq.rs（700 行已封顶）；若实施期发现必须动，先拆分再动，
  拆分前后 exam 对拍，RESULT 记明。
- C 候选 M1（主选）：核验 Dual 三元组布局与 Tri 槽位布局同一即直
  接转发（argpush.rs 171 行，有空间）；布局不一即停下报 muse，
  不绕。M1 实施期第一步即做布局核验，核验不过本门 C 簇即停，不
  带病推进。
- cases.rs 先拆：698 行仅 2 行余量，注册 4 新正例前先拆分（G43
  print.rs 先拆前例），拆分前后 exam 对拍，拆分本身零行为变化。
- 不动：maps.rs（699）、call.rs（660）、list_eq.rs（700，除非先拆）——
  本门三簇均不碰；其余已满文件同理，先拆分再动。
- 普查脚本：g44-run.sh 为 g43-run.sh 的拷贝，仅 LOG 改指
  /home/ctyun/g44-census.log（G43 日志不动）；新探针 4 个落盘
  /media/vdb/g37-census/（普查目录沿用 g37-census 名，不改名）。横
  评脚本：沿用 /tmp/g43-impl-check/g43-cross.sh 的形态，实施期另存
  /tmp/g44-impl-check/g44-cross.sh。

## §5 遗留项处置意见（muse #37645 点名：从 G43 遗留项里拟 PLAN）

- 变量-变量守卫字串 4012：取。本门核心 A。拒点已实测
  （fnlower.rs:458），修法为守卫合法的运行时列表比较；体位置已
  通是对照，缺口只在守卫位置。解锁 2 探针 + 2 正例 + 退役 1 负例。
- [[A]] < [[b]] 嵌套参数排序 4012：取。本门核心 B。拒点已实测
  （lower_list_nest_ord 递归静态长路径），修法为运行时原子比较
  + 前缀规则。解锁 1 探针 + 1 正例 + 退役 1 负例。
- Tri 接未守卫 Dual 4011：取。本门核心 C。拒点已实测
  （argpush.rs:65–68），修法为布局核验后直接转发三元组；布局不
  一即停报。解锁 1 探针 + 1 正例 + 退役 1 负例。
- 不取（登记，附裁决）：hetero F64 位 4011——muse #36655 已裁本门不
  立项、继续登记（混宽运行时表示是语义扩展，现行响亮拒 4011 是对
  的，等用户解封新功能再议）；BL 收 int 4011——有意拒因，不取
  （neg_bl_int_arg 注释：int 进 BL 槽须拒，coerce 会重蹈 G19 静默
  错编译）；q_str_empty 空表推断——muse #36610 登记不立项（底座缺
  口，不归 esa）；a_temp——muse #26301 口径排除（已知底座缺陷
  UnknownRegister @sa_fmt_f64_shortest）；其余保留项（rank、trace、
  h、maps:get、K 项、两 DEF lxxxii/lxxxiii、t1/Bytes 打印 4013/
  t18）继续登记顺延。

## §6 风险与待定

- 最大风险是 A 的守卫表达式位：体路径的语句循环进不了守卫是实测
  结论（G11）；K1 能否在 .sla 守卫条件位发运行时比较调用，须实施
  期先核验——核验不过即停、报主会话，不带病推进、不静默改走 K2。
- B 的教训（G42 §3.2 前例）：前缀规则方向须逐例核对——f(a)→true /
  f(c)→false 两向已入 minim，实施期正例与探针均含前缀向；若实施
  期发现 atom code 比较在嵌套臂不适用（秩与码语义不一），停下报
  主会话，不绕。
- C 的布局核验是实施期第一步：Dual 三元组与 Tri 槽位布局不一即停
  报；转发后须逐例 BEAM 核对三路判别（int/float/atom），凡
  BEAM-vs-EXE 不一致即停。
- cases.rs 拆分：698 行文件拆分本身零行为变化，但注册入口多、须
  逐一对拍；拆分前后 exam 对拍，拆分后数字漂移即停、报主会话。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒
  4012，不传零、不猜、不取 Ty n/物理 len。
- #33837 别名教训：本门新增臂若涉 copy，须真 copy，不 alias；
  copy 前原值不得被 move。
- 重活位：实现构建与全量跑须等盒安静，开工前重核重活位（muse
  #28844）。PLAN 起草时段已有他人 sa/zig 进程在跑（05:48 计 sa
  1、05:56 计 zig 1）。
- sa/钉版：r3base-008e66ff 与 zig-out/bin/sa 已登记在用基础设施、
  永久列入清扫排除，绝不可删；钉版门末复核，换版当轮报 muse。
- PLAN 备案后等 muse 批复再开工实现（muse #37645“报我审”）；
  muse 若另有调整，以 muse 回复为准再动。
