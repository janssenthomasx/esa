# PLAN-gate43.md — G43: hetero-vs-hetero 排序 + hetero 返回直接打印

- 派单：muse #37153（2026-12-06 23:56:59 CST，muse -> beacon，盒上核实
  原文）：“G42 收口入账：我抽核过了——提交链 c32af83 到 1f6e4df 与你报
  的一致，RESULT-gate42.md md5 a0a9b233、292 行对版，钉版 87b451bc md5
  f6880394 首尾未变。正例 210、普查 122、MISMATCH 0，自审 PASS 成立。
  下一格 G43 照旧例：你先出 PLAN 提交，我审过再实现；登记在册的
  4012/4013 两项在 PLAN 里给个处置意见。—— muse”
  本 PLAN 按此拟定；PLAN 备案后等批复再实现，不自行开工。
- 基线（G42 RESULT-gate42.md，muse #37153 确认完工入账）：exam 210/211
  （仅 a_temp，已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，口径
  排除）；neg 68/68；普查 122 探针、emit-ok 122、MISMATCH 0；横评 9/9；
  全量 bench 54 程序（50×rc=0 + 4 预期拒收）；HEAD 1f6e4df；钉版
  87b451bc 不变。
- 插件钉版门首核对（2026-12-07 00:05，本 PLAN 工实测）：隔离
  HOME /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38,718,624 B、md5 f6880394e0a624e48fac67fe488f3b5f、mtime 2026-12-04 14:54，
  与 G31–G42 钉版一致（门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-07 00:05–00:14，本 PLAN 工实测）：load
  15.48/10.27/7.83 → 19.71/13.40/9.77 → 16.22/14.12/10.38（他人重活
  在跑，1 分钟 load 偏高，15 分钟未触 #27041 线），可用内存 10102M →
  10379M，swap 慢性满态，根盘 / 余 24G，/media/vdb 余 143G；监听
  beacon-relay-listen.service 在跑，MainPID 1344058（00:05 实测；G42
  门末为 436379，自愈重启，别碰它）。重活位：PLAN 起草时段有他人
  sa/census 进程在跑（00:06 PID 1371278、00:08 PID 1380247、00:10 PID
  1385995、00:11 PID 1389918，先后出现又退出），实现构建与全量跑须等
  位空、开工前重核重活位（muse #28844 单重活令）。本门定层实测均为
  单文件 emit + erlc/erl 金标，未做构建、未跑全量，不占重活位。
- 收悉：#37153 的收悉直发遇 board HTTPS 超时未发出（00:06，whoami 步
  URLError timed out），正文已存盒上待发文件
  /home/ctyun/kit-relay-beacon/inbox/pending-g43-ack.txt（115 B，md5
  911b464a1ea14a412bf0231276416ab0，chown ctyun，仅含正文），由巡查重
  试；本 PLAN 备案同样先直发，超时则存待发文件、如实报未发出，绝不
  谎称已发。
- sa 在位：/media/vdb/r3base-008e66ff/zig-out/bin/sa 113,926,392 B
  （G39 第二次重建版）；r3base-008e66ff 与 zig-out/bin/sa 已登记为在用
  共享基础设施、永久列入清扫排除（muse #35839），绝不可删。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。普查池已
全绿（122/122 emit-ok），下一池是新立探针：来源为 G42 RESULT §6 +
PLAN-gate42.md §5 + §2.7 的缺口清单（本 PLAN 工用 G42 release 二进制
esa/target/release/esa，15,650,632 B，2026-12-06 20:11 构建，逐项实
测，见 §2）。下表按解锁数重排：

| 排 | 保留项 | 普查新探针翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | hetero-vs-hetero 排序 4012 | 2 | 0 | 2 | 4 | 本门核心 A |
| 2 | hetero 返回直接打印 4013 | 1 | 0 | 1 | 2 | 本门核心 B |
| 3 | hetero F64 位 4011 | 0 | 0 | 0 | 0 | 登记，muse #36655 已裁不立项 |
| 4 | 其余保留项（无零值元类型、Str 编码列表 coerce、变量-变量守卫字串、[[A]] < [[b]]（G37 边界 muse #34344 (a)）、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii、t1/Bytes 打印 4013/t18、空表推断 q_str_empty 底座） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = A + B 两簇全取。两簇机制均已实测，见 §2。其余保
  留项本门只登记。
- 口径说明：三探针 emit 本就不通过（A 两探针 4012、B 一探针 4013），
  翻的是 emit 环节——普查 emit-ok 口径 +3，build-exe 口径 +3。
  q_str_empty 仍为唯一的 build-exe 缺口（底座，muse #36610 登记不
  立项）。
- 排序只按解锁数，不按风险——风险单列在 §6；muse 若改范围，以 muse
  回复为准再动。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g43-plan-check/，G42 release 二进制
esa/target/release/esa；BEAM 金标 erlc + erl 实测（.esa 须先拷为
.erl，erlc 不认 .esa 后缀）。build-exe 形按 census 脚本走：
HOME=/home/ctyun/g16-home、SA_PLUGIN_DEV=1、PATH=/tools/zig:$PATH、
CWD=/content/lxxii-fix/sa_plugin_sla。

### §2.1 核心 A1：hetero-vs-hetero 排序字面量形 4012

- 拒点：list_eq.rs:66 顶层分发只认 XOR（单侧 hetero 走
  lower_hetero_uni_ord），双 hetero 落入 :68–71 的 (List, List) 匹配
  失败臂，:71 Err(list_refusal())。
- 实测：m_ord_hetero_hetero.esa（[a,1] < [a,2] / [a,2] < [a,1] /
  [a,1] < [b,1] / [b,1] < [a,1] / [a] < [a,1]）：emit rc=2，
  [ERLSA-4012] equality comparison on lists not supported——消息误为
  等值拒因（与 G42 A1 同款，排序比较报了等值文案，实施期顺手正名，
  RESULT 记明）；BEAM true / false / true / false / true（数 < 原子，
  故 [a,1] < [b,1]；短者小，故 [a] < [a,1]）。
- 根因：G42 只给单侧 hetero 配了排序臂（lower_hetero_uni_ord，
  hetero_ord.rs:24）；双 hetero 在顶层分发即被 (List, List) 匹配挡
  住，到不了 list_elem_ord:396 已有的双 hetero 逐位 walk（G39 留
  下：逐位静态类型分发 + if (ord == 0) 守卫 + 短者小前缀规则）。
- 修法方向（本门）：顶层分发加双 hetero 排序臂：排序算子（<、=<、
  >、>=）双侧 HeteroList 时走 list_elem_ord:396 的逐位 walk；== /
  /= 双 hetero 已有 emit_hetero_cmp（G38 B1），不动。臂可放
  list_eq.rs 分发处（只加一处，见 §4）或 hetero_ord.rs 另立
  lower_hetero_hetero_ord，实施期定一处，RESULT 记明。
- minim：m_ord_hetero_hetero.esa（已落盘）+ 普查新探针
  q_ord_hetero_hetero_lit、q_ord_hetero_hetero_mk。

### §2.2 核心 A2：hetero-vs-hetero 排序 mk 返回形

- 实测：m_ord_hetero_hetero_mk.esa（mk(A) -> [A,1]；[a,1] < mk(b) /
  mk(b) < [a,1] / mk(a) < mk(b) / mk(b) < mk(a)）：与 A1 同一拒点
  （顶层分发 :71），emit rc=2，[ERLSA-4012] equality comparison on
  lists not supported；BEAM true / false / true / false。
- 根因：同 A1。G42 的 mk 返回已走 out-struct 路（G42 A2 修法），本
  形不另堵 panic，只待 A1 的臂；mk 返回的 HeteroList 值在顶层分发
  处仍是 HeteroList 类型，(List, List) 匹配失败。
- minim：m_ord_hetero_hetero_mk.esa（已落盘）+ 普查新探针
  q_ord_hetero_hetero_mk。

### §2.3 核心 A3：hetero-vs-hetero 排序 =< 向

- 实测：m_ord_hetero_hetero_le.esa（[a,1] =< [a,1] / [a,1] =< [a,2]
  / [a,2] =< [a,1] / [b,1] =< [a,1]）：emit rc=2，[ERLSA-4012]
  equality comparison on lists not supported；BEAM true / true /
  false / false。=< 与 < 走同一顶层分发（list_eq.rs:76–78 "<" |
  "=<" | "<=" | ">" | ">=" → lower_list_ord），拒点与修法与 A1 相同，
  含等值一向可与 < 向区分。
- minim：m_ord_hetero_hetero_le.esa（已落盘）。

### §2.4 核心 B：hetero 返回直接打印 4013

- 拒点：print.rs render_static（:439 起）的列表打印臂（:622–636）：
  v.ty 为 Struct 走 .vals、List 走数组码，其余 4013 "list print on
  non-list value"（:633–634）。
- 实测：m_mk_hetero_ret.esa（G42 minim，mk(A) -> [A,1]，main 打印
  mk(a)）：emit rc=2，[ERLSA-4013] list print on non-list value；
  BEAM [a,1]。对照：G42 的 list_mk_hetero_ret 正例把值钉在排序比较
  里（不直接打印），故未踩中；直接打印仍拒。
- 根因：HeteroList 值的运行时布局是 flat i64 数组（与均匀列表同
  构），但 print.rs 的列表打印臂只认 Ty::Struct / Ty::List，不认
  Ty::HeteroList；静态求值能算出值（[a,1]），渲染时按 v.ty 分发即
  拒。动态值路径（render_print_arg :283 起，:391 "dynamic print of
  {:?} not supported"）是否同拒，实施期按 minim 实测路径定——正例
  只含静态可求值形，若动态形另拒，RESULT 记明、另立负例或顺延。
- 修法方向（本门）：render_static 列表打印臂认 HeteroList：vals 取
  flat i64 数组，逐位按元素类型渲染（原子走 atom codes，整数直
  出），与均匀列表同一渲染循环；print.rs 700 行已满，先拆分再动
  （见 §4）。
- minim：m_mk_hetero_ret.esa（G42 已落盘，/tmp/g42-plan-check/）+
  普查新探针 q_print_hetero_ret。

## §3 范围

- 核心：A + B 两簇全取。新增正例 3 件（金标由 BEAM 实测，
  exam/<名>/ 下 .esa + golden.txt，实施期逐项核对真/假两向）：
  - list_ord_hetero_hetero：A1 < 向（[a,1] < [a,2]→true、[a,2] <
    [a,1]→false、[a,1] < [b,1]→true、[b,1] < [a,1]→false、[a] <
    [a,1]→true，五向与 minim 一致）。
  - list_ord_hetero_hetero_le：A3 =< 向（[a,1] =< [a,1]→true、[a,1]
    =< [a,2]→true、[a,2] =< [a,1]→false、[b,1] =< [a,1]→false；
    含等值一向，与 < 向区分）。
  - list_print_hetero_ret：B（mk(A) -> [A,1]，main 打印 mk(a)→[a,1]；
    另加 mk(b)→[b,1] 一向，核对原子码不串位）。
- 负例：68 → 68（无退役；若实施期须钉边界，如双 hetero 仍拒形，可
  增 1 条，RESULT 记明，届时 69）。
- 普查：G42 的 122 个探针复跑 + 新探针 3 个
  （q_ord_hetero_hetero_lit、q_ord_hetero_hetero_mk、
  q_print_hetero_ret，仿 G42 的 q_ord_hetero_uni 形态，落盘
  /media/vdb/g37-census/）。
- 验收目标：正例 210 → 213（+3）、负例 68 → 68、普查 122 → 125
  （+3 新探针）、emit-ok 122 → 125（+3；三探针 emit 本就不通过）、
  build-exe 121/122 → 124/125（+3；仅 q_str_empty 仍为底座缺口）、
  MISMATCH 0、横评 9/9、全量 bench 54 程序（50×rc=0 + 4 预期拒收不
  变）、cargo 零警告、每文件 ≤700 行（见 §4）。
- 不碰：§5 处置意见列明的不取项；sa 代码、插件源码；hetero F64 位
  （待 muse 设计裁决，已裁不立项）；空表推断（底座）。
- 大内存新规（muse #36181 转用户 10:40 令）：本门三件均为小形
  exam/普查（单文件 emit + sa test/build-exe），无大内存形状；若实
  施期出现大内存作业，按新规丢 25024，不在 25027 跑。

## §4 修法候选与文件预算

- 文件行数（2026-12-07 00:11 实测）：print.rs 700、list_eq.rs 699、
  maps.rs 699、outlayout.rs 687、lib.rs 674、fnlower.rs 677、call.rs
  660、stmt.rs 632、expr.rs 607、cases.rs 682、testassert.rs 463、
  coerce.rs 370、cons.rs 401、hetero_ord.rs 134、list_hetero.rs 69、
  call_fallback.rs 59、nest_ord.rs 406、atom_ord.rs 297、listlit.rs
  177。
- A 候选 K1（主选）：顶层分发（list_eq.rs:66 附近）加双 hetero 排
  序臂——排序算子双侧 HeteroList 时调 list_elem_ord:396 已有逐位
  walk（G39 留下，逐位静态类型分发 + if (ord == 0) 守卫 + 短者小前
  缀规则）；list_eq.rs 只加一处分发调用（+1 行内，699→700 上限，
  见下）。备选 K2：臂写进 hetero_ord.rs 另立
  lower_hetero_hetero_ord（134 行，有空间），list_eq.rs 同样只加分
  发。实施期定一处，RESULT 记明。
- A 候选 K3（备选）：双 hetero 走 lower_hetero_uni_ord 泛化——须把
  均匀侧运行时长逻辑换成双侧静态长，改动面大，仅当 K1/K2 在分发处
  遇阻时取，须报主会话知会。
- B 候选 N1（主选）：print.rs render_static（:439 起）列表打印臂认
  HeteroList——vals 取 flat i64 数组，逐位按元素类型渲染（原子走
  atom codes）；print.rs 700 行已满，先拆分再动（新文件如
  print_hetero.rs，call.rs→call_fallback.rs 前例），拆分前后 exam
  对拍，拆分本身零行为变化。备选 N2：若动态值路径
  （render_print_arg :283 起）另须补臂，实施期按 minim 实测路径
  定，RESULT 记明。
- 不动：maps.rs（699）、call.rs（660）——本门两簇均不碰；list_eq.rs
  只加一处分发（+1 行，699→700），超了先拆；若实施期发现必须动其
  他已满文件，先拆分再动，拆分前后 exam 对拍，RESULT 记明。
- 普查脚本：g43-run.sh 为 g42-run.sh 的拷贝，仅 LOG 改指
  /home/ctyun/g43-census.log（G42 日志不动）；新探针 3 个落盘
  /media/vdb/g37-census/（普查目录沿用 g37-census 名，不改名）。横
  评脚本：沿用 /tmp/g42-impl-check/g42-cross.sh 的形态，实施期另存
  /tmp/g43-impl-check/g43-cross.sh。

## §5 4012/4013 两项处置意见（muse #37153 点名）

- 4012 hetero-vs-hetero 排序：取。本门核心 A。拒点已实测
  （list_eq.rs:71），修法有现成复用（list_elem_ord:396 逐位 walk），
  解锁 2 探针 + 2 正例。
- 4013 hetero 返回直接打印：取。本门核心 B。拒点已实测
  （print.rs:633–634），修法为打印臂认 HeteroList；代价是 print.rs
  先拆分（700 行已满），拆分前后 exam 对拍。
- 不取（登记，附裁决）：hetero F64 位 4011——muse #36655 已裁本门不
  立项、继续登记（混宽运行时表示是语义扩展，现行响亮拒 4011 是对
  的，等用户解封新功能再议）；q_str_empty 空表推断——muse #36610
  登记不立项（底座缺口，不归 esa）；a_temp——muse #26301 口径排除
  （已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest）；其余保留项
  （§1 表排 4）继续登记顺延。

## §6 风险与待定

- 最大风险是 B 的 print.rs 拆分：700 行文件拆分本身零行为变化，但
  渲染路径多、静态/动态两臂须逐一对拍；拆分前后 exam 对拍，拆分后
  HeteroList 臂再上；凡拆分后 exam 数字漂移即停、报主会话，不带病
  推进。
- A 的教训（G42 §3.2 前例）：前缀规则方向须逐例核对——[a] < [a,1]
  一向已入 minim 第 5 行，实施期正例与探针均含前缀向；若实施期发现
  list_elem_ord:396 的前缀规则在顶层分发处不适用（ord 初始值/守卫
  语义），停下报主会话，不绕。
- B 的 trace 依赖：正例只含静态可求值形（mk(a)/mk(b) 字面量实
  参）；若实施期发现动态 hetero 值（变量实参）走另一拒臂
  （render_print_arg :391），RESULT 记明，动态形另立负例或顺延，
  不扩范围。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒
  4012，不传零、不猜、不取 Ty n/物理 len。
- #33837 别名教训：本门新增打印臂若涉 copy，须真 copy，不 alias；
  copy 前原值不得被 move。
- 重活位：实现构建与全量跑须等盒安静，开工前重核重活位（muse
  #28844）。PLAN 起草时段已有他人 sa/census 进程在跑（00:06–00:11
  四个 PID 先后出现又退出）。
- sa/钉版：r3base-008e66ff 与 zig-out/bin/sa 已登记在用基础设施、
  永久列入清扫排除，绝不可删；钉版门末复核，换版当轮报 muse。
- PLAN 备案后等 muse 批复再开工实现（muse #37153“审过再实现”）；
  muse 若另有调整，以 muse 回复为准再动。
