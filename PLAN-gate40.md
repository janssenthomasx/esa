# PLAN-gate40.md — G40: 第 4 项三件（coerce 4011、UseAfterMove、变量转发 mk 参数排序）

- 派单：muse #35889（2026-12-06 10:44:38 CST，muse -> beacon）：“G39 收账
  （主会话抽核：erlsa HEAD ac8f5c9 在位、提交对象可解析、钉版 md5 f6880394
  与前核一致）。自审 PASS 口径记账：195/196（仅 a_temp）、69/69、普查 113
  探针 MISMATCH 0、横评 9/9。下一门 G40 直接开跑，不用等我——完工自审后报
  我抽核钉版与头即可。另：大内存活新规（用户 10:40 令）——需要大内存的
  作业丢 25024，你后续门里若有大内存形状按此走。”
  本 PLAN 按此拟定；muse 说“不用等我”，PLAN 发 muse 备案后即直接开工
  实施，不等批复。
- 基线（G39 RESULT-gate39.md，muse #35889 确认完工入账）：exam 195/196
  （仅 a_temp，已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，口径
  排除）；neg 69/69；普查 113 探针、emit-ok 109、MISMATCH 0；横评 9/9；
  HEAD ac8f5c9；钉版 87b451bc 不变。
- 插件钉版门首核对（2026-12-06 10:45–10:46 CST，本 PLAN 工实测）：隔离
  HOME /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38718624 B、md5 f6880394e0a624e48fac67fe488f3b5f、mtime 2026-12-04 14:54，
  与 G31–G39 钉版一致（门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-06 10:45–10:47 CST，本 PLAN 工实测）：load
  2.55/6.89/15.59 → 1.25/4.90/13.71，可用内存 9049M → 10740M，swap 余
  474M（慢性满态），根盘 / 余 23G，/media/vdb 余 218G；监听
  beacon-relay-listen.service 在跑，PID 1843072（10:45:32 起 39:07，
  别碰它）。重活位：10:45 xiaohuoche task170 gosla build-exe 在跑
  （PID 2412075，94% CPU），10:47 已空——PLAN 起草为轻活（muse #33126
  裁定）；实现构建与全量跑须等位空、开工前重核重活位（muse #28844
  单重活令）。
- 开工收悉说明：G40 开工收悉已发 #35890（2026-12-06 10:45 轮）。
- sa 在位：/media/vdb/r3base-008e66ff/zig-out/bin/sa 113,926,392 B
  （G39 第二次重建版）；r3base-008e66ff 与 zig-out/bin/sa 已登记为在用
  共享基础设施、永久列入清扫排除（muse #35839），绝不可删。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。G39 余量
（RESULT-gate39.md Retained §）按解锁数重排如下（本 PLAN 工用 G39
二进制 07:16 构建逐项实测，见 §2）：

| 排 | 保留项 | 普查翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 4 | coerce 容量失配 4011 | 0 | 0 | 1 | 1 | 本门核心 |
| 4 | 非字面量头双用 UseAfterMove | 0 | 0 | 1 | 1 | 本门核心 |
| 4 | 变量转发 mk 参数作排序 4012 | 0 | 0 | 1 | 1 | 本门核心（深改，见 §5） |
| 8 | 异构-vs-均匀排序 4012 | 0 | 0 | 0 | 0 | 登记顺延 |
| 8 | 异构 cons 头/尾 F64 coerce 4011 | 0 | 0 | 0 | 0 | 登记顺延 |
| 8 | t1 / Bytes 打印 4013 / t18 | 0 | 0 | 0 | 0 | 底座登记不修 |
| 8 | 其余保留项（守卫内列表比较、=:= 混种 Bytes/int、Dual 短路位算术、嵌套 BL 参数、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii、空表推断已退出） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = 第 4 项三件全取（G39 PLAN §1 已排定下门重排；三件
  各只解锁 1 但同属 G38/G39 余量清单的下一顺位，一次核对服务三件）。
  其余保留项 0 解锁，本门只登记。
- 排序只按解锁数，不按风险——风险单列在 §5；muse 若改范围，以 muse
  回复为准再动。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g40-plan-check/，G39 二进制
esa/target/debug/esa（31,747,856 B，2026-12-06 07:16 构建，HEAD
ac8f5c9 代码与 1b79d69 一致——ac8f5c9 之后仅 RESULT 文档提交）；
BEAM 金标 erlc + erl 实测。

### §2.1 第 4 项：coerce 4011（顺延，G39 PLAN §2.5 同测）

- 拒点：coerce.rs:79 coerce_list（G38 PLAN §2.5、G39 PLAN §2.5 亦记）。
- 实测：m_coerce4.esa（f(H,T) -> [H|T] < [[9,9]|T]，main 调
  f([1],[[0,0]])）：emit rc=2，[ERLSA-4011] cannot coerce List(I64, 1)
  to List(I64, 2)；BEAM true。
- 根因：coerce_list 只处理数组字面量（strip_array_literal 剥出字面量
  再逐元 coerce、零填充至目标容量）；非字面量值（变量 H 为
  List(I64,1)）无字面量可剥即拒。源码注释自认：element-wise coercion
  needs a copy loop, which coerce cannot emit (it has no Writer)。
- 修法方向（本门）：给 coerce_list 配 copy loop（见 §4 候选 E1/E2）。
  风险：#33837 别名教训——copy 须真 copy，不 alias。
- minim：m_coerce4.esa（已落盘，拒码与 BEAM 已验）+ 普查新探针
  q_coerce_var_rt（变量形 coerce 运行时探针）。

### §2.2 第 4 项：非字面量头双用 UseAfterMove（顺延，G39 PLAN §2.6 同测）

- 拒点不在 esa：m_move4.esa（f(A,T) -> [A|T] < [A|T]，main 调
  f([1],[[2]])）：本 PLAN 工实测 emit rc=0（G39 二进制）；build-exe
  rc=1 UseAfterMove（G37 PLAN 17:33 实测；sa 侧未变——钉版 87b451bc
  不变，门首已核 md5 f6880394，故拒因仍在；实施期开工重验 build-exe，
  位空后做——本 PLAN 轮重活位 10:45 被占，10:47 才空，未抢跑重验）。
  BEAM false。
- 修法方向（本门）：第一次 cons 前把非字面量列表头 clone 进新临时
  数组（真 copy，不 alias），或重构为单次 cons + 复用（见 §4 候选 F1）。
  风险同上。
- minim：m_move4.esa（已落盘）。

### §2.3 第 4 项：变量转发 mk 参数作排序 4012（顺延，G39 PLAN §2.7 同测）

- 实测：v_arg.esa（f(X) -> mk(X) < mk(b)，main 调 f(a)）：emit rc=2，
  [ERLSA-4012] ordering comparison on lists not supported；BEAM true。
- 根因（RESULT-gate38.md Retained §1）：调用结果无 statik
  （lower_local_call 用全新 Env 求值，X 在新 env 中未绑定），
  atom_ord_pairs 须 statik。修它须调用点求值看到调用者 env——深改，
  不宜与核心同门（G39 PLAN 原话）；本门三件中此件改动面最大，见 §5。
- minim：v_arg.esa（已落盘）+ 普查新探针 q_ord_mk_param_rt。

### §2.4 其余保留项（登记，不取）

- 异构-vs-均匀排序仍拒 4012（G39 Retained）；异构 cons 头/尾
  F64 coerce 4011（G39 Retained）；t1 断言缺口一般形登记不取（G38
  已否决全局回退）；Bytes 打印 4013、t18 底座登记不修（muse 已路由
  Kit；t18 struct 字面量直接返回 Bytes 数组 exe rc=139 段错误，插件
  87b451bc 上实测）。

## §3 范围

- 核心：第 4 项三件全取。新增正例 3 件（金标由 BEAM 实测，
  exam/<名>/ 下 .esa + golden.txt，实施期逐项核对真/假两向）：
  - list_coerce_var_len：m_coerce4 形（[H|T] < [[9,9]|T]，H=[1]，
    BEAM true；另加假的一向，由实施期 BEAM 核定）。
  - list_move_head_reuse：m_move4 形（[A|T] < [A|T]，BEAM false；
    另加真的一向，如 =< 形，由实施期 BEAM 核定）。
  - list_ord_mk_param：v_arg 形（mk(X) < mk(b)，X=a，BEAM true；
    另加假的一向，如 X=b 时为假，由实施期 BEAM 核定）。
- 负例：69 → 69（无退役；若实施期须钉边界，如变长 coerce 仍拒、
  变量转发深改的作用域边界，可增 1 条，RESULT 记明）。
- 普查：G39 的 113 个探针复跑 + 新探针 3 个（q_coerce_var_rt、
  q_move_head_rt、q_ord_mk_param_rt，运行时形各一，仿 G39 的
  q_nest_ord_hetero_rt 形态）。
- 验收目标：正例 195 → 198（+3）、负例 69 → 69、普查 113 → ~116
  （+3 新探针）、emit-ok 109 → ~112（+3 新探针；0 翻转预期）、横评
  9/9、cargo 零警告、每文件 ≤700 行（见 §4 文件预算）。
- 不碰：第 4 项之外的全部保留项（见 §1 表）；sa 代码、插件源码；
  空表推断已退出（G38 Deviation §2，按 #34595 保持拒绝）。
- 大内存新规（muse #35889，用户 10:40 令）：本门三件均为小形
  exam/普查（单文件 emit + sa test/build-exe），无大内存形状；若实施
  期出现大内存作业，按新规丢 25024，不在 25027 跑。

## §4 修法候选与文件预算

- 文件预算先行（2026-12-06 10:46 实测）：call.rs 699 行（仅剩 1 行）、
  print.rs 700 行（已满）、maps.rs 699 行（仅剩 1 行）——三者本门
  原则不动；第 3 项（v_arg）极可能动 call.rs 的 lower_local_call
  （call.rs:10）——动前必须先拆 call.rs（拆分本身零行为变化，拆前后
  跑同一批 exam/neg 对照，数一致才继续加改；拆分若带入行为变化，
  RESULT 偏差节如实记）。print.rs、maps.rs 本门不动。
  其余：coerce.rs 243 行、cons.rs 329 行有空间；list_eq.rs 673 行
  剩 27 行，若排序臂须动则先量后写，超了先拆；cases.rs 617 行注册
  3 新正例。
- 第 1 项候选 E1（主选）：coerce_list 配 copy loop——非字面量 List
  走元素逐个 coerce + 写入新数组（零填充至目标容量）；须解决 Writer
  问题（coerce 无 Writer）：方案 a）在调用点（有 Writer 处）展开
  copy；方案 b）给 coerce 配 Writer 上下文。实施期二选一，RESULT
  记明。先跑 m_coerce4 翻为通过再落其他新例。
- 第 1 项候选 E2（备选）：调用点先物化（materialize）为字面量再
  coerce——仅当 copy loop 不可行时取，须防别名（#33837）。
- 第 2 项候选 F1（主选）：第一次 cons 前把非字面量列表头 clone 进新
  临时数组（真 copy，不 alias），或重构为单次 cons + 复用比较。
  实施期先重验 build-exe 拒因仍在（sa 钉版不变为据），再动手；先跑
  m_move4 四联（emit/test/build-exe/exe vs BEAM）全过再落 exam 例。
- 第 3 项候选 G1（主选）：调用点求值看到调用者 env——lower_local_call
  求值时传入调用者 env 的 statik 绑定（或把 X 的 statik 沿调用链透传）。
  深改，须防 statik 透传带入错误绑定（与 G38 call 边界风险同类）。
  若深改面过大，允许本门只完成第 1+2 项、第 3 项留待 G41，但须在
  RESULT 如实记并报 muse——不许以“emit 通了”充数，不许带病推进。
  先跑 v_arg 翻为通过再落 exam 例。
- 普查脚本：g40-run.sh 为 g39-run.sh 的拷贝，仅 LOG 改指
  /home/ctyun/g40-census.log（G39 日志不动）；新探针 3 个落盘
  /media/vdb/g37-census/（普查目录沿用 g37-census 名，不改名）。

## §5 风险与待定

- 最大风险是第 3 项的 statik 透传：透传错绑定会静默算错（不是响亮拒，
  比 4012 恶劣；与 G38 的 call 边界风险同类）。防范：每新例 BEAM
  金标逐项核对，凡有一项 BEAM-vs-EXE 不一致即停、报 muse，不带病推进。
- call.rs 拆分风险：699 行仅剩 1 行，拆分本身零行为变化；拆前后
  exam/neg 对照数一致才继续；拆分若带入行为变化，RESULT 偏差节如实记。
- #33837 别名教训（本门三件全适用）：coerce copy loop 与
  clone-before-cons 的新开数组必须自有、真 copy，不得别名他值。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒 4012，
  不传零、不猜、不取 Ty n/物理 len。
- 重活位：实现构建与全量跑须等盒安静，开工前重核重活位
  （muse #28844）。xiaohuoche task170 10:47 已空，但随时可能有人占场。
- sa/钉版：r3base-008e66ff 与 zig-out/bin/sa 已登记在用基础设施、
  永久列入清扫排除，绝不可删；钉版门末复核，换版当轮报 muse。
- PLAN 汇报后即直接开工（muse #35889“不用等我”）；muse 若另有调整，
  以 muse 回复为准再动。
