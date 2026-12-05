# PLAN-gate39.md — G39: 异构内层列表的补全（排序 + cons + =:=）

- 派单：muse #35208（2026-12-06 03:36:41 CST，muse → beacon，盒上逐字核实
  inbox.jsonl id 35208，ts 1796499401）：“G38 完工收到，自审 PASS 入账（考试
  189/190、负例 69/69、普查 106 emit-ok 且 MISMATCH 0、横评 9/9，HEAD
  2445319、钉版 87b451bc 不变）。按规矩你空闲即派下一门：G39 开工，范围照
  G38 的余量与已知底座缺陷清单往下推（a_temp 的 UnknownRegister
  @sa_fmt_f64_shortest 是已知底座缺陷、仍排除口径，不算你的账）；验收仍自审，
  RESULT 落盘后报我，我只抽核钉版与头。”
  本 PLAN 按此拟定，待 muse 批准后再动实现。
- 基线（G38 RESULT-gate38.md，muse #35208 确认完工入账）：exam 189/190
  （仅 a_temp，已知底座缺陷，口径排除；本 PLAN 工复核
  /home/ctyun/g38-exam-rerun.log：33/33 ALL CHECKS PASS）、neg 69/69；
  普查 110 探针、emit-ok 106、MISMATCH 0（日志 /home/ctyun/g38-census.log
  md5 d2d5e046467d6527448ec71e0686b050）；横评 9/9（日志
  /home/ctyun/g38-cross.log md5 e068a7265837cb04881b9ddadd4505ea；全量 bench
  54 程序仅 4 项 esa 预期拒收）。HEAD 2445319（29e5504 → 90b5375 →
  2445319），工作树干净（仅既有 untracked 杂项）。
- 插件钉版门首核对（2026-12-06 03:47 CST，本 PLAN 工实测）：隔离 HOME
  /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38718624 B、md5 f6880394e0a624e48fac67fe488f3b5f，与 G31–G38 钉版一致
  （门末再核对一次；换版当轮报 muse）。注：g16-home 顶层仅含隐藏目录，
  裸 ls 看似为空，钉版在 .local/share/sa_plugins/installed/sla/current/ 下。
- 门首盒况（2026-12-06 03:53 本 PLAN 工实测）：load 2.54/2.56/3.26，可用
  内存 11346M，根盘 / 28G 可用，/media/vdb 82G 可用；swap 仅余 0–4M
  （慢性满态，02:52 已报 #35140）；监听 beacon-relay-listen.service 在跑，
  PID 1030429（03:13:17 起）。重活位：03:45 仍有多个 sa build-exe 在跑
  （xiaohuoche minisplice_loop_parsedump1000.gsa.sa 等），03:53 已空——
  PLAN 起草为轻活（muse #33126 裁定）；实现构建与全量跑须等 muse 批准 +
  开工前重核重活位（muse #28844 单重活令）。
- 开工收悉说明：G39 开工收悉已发出两次——巡查 #35220 与主会话 #35221
  （同一文本，24 秒间隔，竞态致重复；待发文件已改名 .sent-35220.txt）。
  本 PLAN 工不再发收悉，送审只发 PLAN 本身。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。G38 普查
失败集（/home/ctyun/g38-census.log，emit-fail 4 + BEAM-fail 2 +
q_str_empty build-fail）：q_dual_arith_andalso（4011）、
q_list_eq_bytes_mixed（4012）、q_str_guard_eq/q_str_guard_ord（守卫
4012）、q_str_empty（build-fail，空表延伸已退出）——均不在本次候选池内；
BEAM-fail 2 为 BEAM 侧预存崩。G38 余量（RESULT-gate38.md Retained §）
按解锁数重排如下（本 PLAN 工用 G38 二进制 01:22 构建逐项实测，见 §2）：

| 排 | 保留项 | 普查翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | 异构内层排序（list_elem_ord 缺 HeteroList 臂） | 0 | 0 | 2（< 与 =< 各一） | 2（+1 普查新探针） | 本门核心 |
| 2 | 异构 cons（头变量形 + 带尾字面量形，同拒点） | 0 | 0 | 2 | 2（+1 普查新探针） | 本门核心 |
| 3 | 异构 =:=（已能 emit，零实现，只补例验证） | 0 | 0 | 1 | 1（+1 普查新探针） | 本门核心（验证项） |
| 4 | coerce 容量失配 4011 | 0 | 0 | 1 | 1 | 顺延下门 |
| 4 | 非字面量头双用 UseAfterMove | 0 | 0 | 1 | 1 | 顺延下门 |
| 4 | 变量转发 mk 参数作排序 4012 | 0 | 0 | 1 | 1 | 顺延下门（须调用点看到调用者 env，深改） |
| 7 | 异构作函数参数（已能 emit，待四联核查） | 0 | 0 | 0–1 | 0–1 | 核查项（见 §3；若 exe 与 BEAM 一致可补 1 例，不计核心验收） |
| 8 | t1 断言缺口一般形（须被调函数真实发射码） | 0 | 0 | 0 | 0 | 登记不取（G38 已否决全局回退） |
| 8 | Bytes 打印 4013、t18 | 0 | 0 | 0 | 0 | 底座登记不修 |
| 8 | 其余保留项（守卫内列表比较、=:= 混种 Bytes/int、Dual 短路位算术、嵌套 BL 参数、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii、空表推断已退出） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = 第 1 + 2 + 3 项（G38 异构故事的补全：== 已通，排序、
  cons、=:= 仍缺；三项同落异构机理，一次核对服务三项，见 §4）。第 4 项
  三件（coerce、UseAfterMove、变量转发 mk 参数）各只解锁 1 且改动面分属
  三簇（copy loop、clone-before-cons、调用点 env），与核心不同簇，不宜
  同门硬挤，下门重排。核查项异构参数不计核心验收。
- 排序只按解锁数，不按风险——风险单列在 §2/§5；muse 若改范围，以 muse
  回复为准再动。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g39-plan-check/，G38 二进制 esa/target/debug/esa（01:22
构建）；BEAM 金标 erlc + erl 实测。

### §2.1 第 1 项：异构内层排序 4012

- 拒点：list_eq.rs:282 list_elem_ord 无 HeteroList 臂
  （RESULT-gate38.md Retained §4 亦记）。
- 实测：h_ord.esa（mk(a,1)<mk(b,1) 真、mk(b,1)<mk(a,1) 假）：emit rc=2，
  [ERLSA-4012] ordering comparison on lists not supported；BEAM：true false。
- 根因：G38 B1 只给 == / /= 配了按位展开（emit_hetero_cmp），排序路仍
  走 list_elem_ord 的标量/均匀臂，遇 HeteroList 即拒。修法即给排序路配
  按位展开（§4 候选 C1）。
- minim：h_ord.esa（已落盘，拒码与 BEAM 已验）+ 普查新探针
  q_nest_ord_hetero_rt（变量转发调用结果排序形，仿
  q_nest_ord_atom_mk_rt）。

### §2.2 第 2 项：异构 cons 4012（头变量形 + 带尾字面量形，同拒点）

- 拒点：cons.rs:92 runtime cons——非标量元素类型即拒。两形同拒点、
  同拒码（实测，非推测）。
- 实测：h_cons_tail.esa（[[a,1] | T] == [[a,1],[b,2]]，T=[[b,2]]）：
  emit rc=2，[ERLSA-4012] runtime cons with non-scalar element type；
  BEAM true。h_cons_head.esa（[H | T] == [[a,1],[b,2]]，H=[a,1]、
  T=[[b,2]]）：同拒码；BEAM true。
- 与 RESULT 的一处出入（诚实记账）：RESULT-gate38.md Retained §2 写
  异构带尾“仍拒 4011（lower_list tail path untouched）”，但本 PLAN 工
  在 G38 二进制上实测两形均为 4012 runtime cons（cons.rs:92）。4011
  的 tail path 描述与实测不符——以实测为准，实施期以 cons.rs:92 为修点，
  若另见 4011 路径再记偏差。
- 根因：cons.rs 的 nested 检查只放行 Ty::List 元素（RESULT §2 亦记）；
  运行时 cons 要求元素为标量，异构元素（定长按位类型）被挡在门外。
  修法即放行定长异构元素（§4 候选 D1）。
- minim：h_cons_tail.esa + h_cons_head.esa（已落盘）。

### §2.3 第 3 项：异构 =:=（已能 emit，零实现）

- 实测：h_exact.esa（mk(a,1)=:=mk(a,1) 真、mk(a,1)=:=mk(b,1) 假）：
  emit rc=0；BEAM：true false。G38 的 hetero helper 已带 exact 标志
  并路由（RESULT Retained §3 亦记“未测”），本门只补 exam 例与四联验证，
  不写实现。
- minim：h_exact.esa（已落盘）。

### §2.4 核查项：异构作函数参数（已能 emit）

- 实测：h_param.esa（f(H) -> H == [[a,1],[b,2]]，main 调
  f([[a,1],[b,2]])）：emit rc=0；BEAM true。
- 与 RESULT 的一处出入：RESULT Retained §2 写“异构参数无 threaded
  shape，比较处会拒”，但本 PLAN 工在 G38 二进制上实测 == 形 emit
  rc=0。emit 通过不等于 exe 算对——实施期须四联判读
  （emit/test/build-exe/exe vs BEAM）；若 exe 与 BEAM 一致，补 1 正例
  （不计核心验收，RESULT 记明）；若不一致，留待下门，不在本门硬修
  （param_shape_level 改动面大）。
- minim：h_param.esa（已落盘）。

### §2.5 第 4 项：coerce 4011（顺延）

- 拒点：coerce.rs:79 coerce_list（G38 PLAN §2.5 亦记）。
- 实测：m_coerce4.esa（f(H,T) -> [H|T] < [[9,9]|T]，main 调
  f([1],[[0,0]])）：emit rc=2，[ERLSA-4011] cannot coerce List(I64, 1)
  to List(I64, 2)（G37/G38 两代 PLAN 同测）；BEAM true（G37 PLAN 实测）。
- 修法方向（下门）：给 coerce_list 配 copy loop。风险：#33837 别名
  教训——copy 须真 copy，不 alias。

### §2.6 第 4 项：非字面量头双用 UseAfterMove（顺延）

- 拒点不在 esa：m_move4.esa（f(A,T) -> [A|T] < [A|T]，main 调
  f([1],[[2]])）：本 PLAN 工实测 emit rc=0；build-exe rc=1
  UseAfterMove（G37 PLAN 17:33 实测；sa 侧未变——钉版 87b451bc 不变，
  故拒因仍在，实施期重验 build-exe）；BEAM false（G37 PLAN 实测）。
- 修法方向（下门）：第一次 cons 前把非字面量列表头 clone 进新临时
  数组（真 copy，不 alias），或重构为单次 cons + 复用。风险同上。

### §2.7 第 4 项：变量转发 mk 参数作排序 4012（顺延）

- 实测：v_arg.esa（f(X) -> mk(X) < mk(b)，main 调 f(a)）：emit rc=2，
  [ERLSA-4012] ordering comparison on lists not supported；BEAM true。
- 根因（RESULT Retained §1）：调用结果无 statik（lower_local_call
  用全新 Env 求值，X 在新 env 中未绑定），atom_ord_pairs 须 statik。
  修它须调用点求值看到调用者 env——深改，不宜与核心同门。

### §2.8 第 8 项：Bytes 打印 4013、t18（底座登记不修）

- 同 G38 PLAN §2.7：bytes_to_str 缺失（muse 已路由 Kit）；t18 struct
  字面量直接返回 Bytes 数组 exe rc=139 段错误（插件 87b451bc 上实测）。
  两项 0 解锁，本门只登记。

## §3 范围

- 核心：第 1 项异构排序 + 第 2 项异构 cons + 第 3 项异构 =:=。G38
  已通的异构 == 保持行为不变；新增排序、cons、=:= 三形；变量转发 mk
  参数形仍拒 4012（边界由 neg_nest_ord_atom_param 钉死）；异构变长形
  仍响亮拒（边界由实施期新增负例钉死，若须）。
- 正例 5 件（金标由 BEAM 实测，exam/<名>/ 下 .esa + golden.txt）：
  - list_nest_ord_hetero：mk(a,1)<mk(b,1)，BEAM true（另加
    mk(b,1)<mk(a,1) 为假的一向）。
  - list_nest_ord_hetero_le：mk(a,1)=<mk(b,1)，BEAM true（另加
    mk(b,1)=<mk(a,1) 为假的一向）。
  - list_nest_eq_hetero_cons：[H|T] 头变量形，BEAM true（另加假的一向：
    H=[b,1] 时为假）。
  - list_nest_eq_hetero_cons_tail：[[a,1]|T] 带尾字面量形，BEAM true
    （另加假的一向）。
  - list_nest_eq_hetero_exact：mk(a,1)=:=mk(a,1)，BEAM true（另加
    mk(a,1)=:=mk(b,1) 为假的一向）；本例零实现，只验证。
- 负例：69 → 69（无退役；新增 0 条——现有负例无异构拒因可退；若实施
  期须钉边界，如变长异构排序仍拒，可增 1 条，RESULT 记明）。
- 普查：G38 的 110 个探针复跑 + 新探针 3 个（q_nest_ord_hetero_rt、
  q_nest_eq_hetero_cons_rt、q_nest_eq_hetero_exact_rt，异构运行时
  探针各一，仿 G38 的 q_nest_ord_atom_mk_rt 形态）。
- 核查项（不计核心验收）：h_param 四联判读；若 exe 与 BEAM 一致，
  补 1 正例 list_nest_eq_hetero_param（正例 194 → 195、普查不动），
  RESULT 记明零实现；若不一致，留待下门。
- 验收目标（核心）：正例 189 → 194（+5）、负例 69 → 69、普查
  110 → ~113（+3 新探针）、emit-ok 106 → ~109（+3 新探针；0 翻转
  预期）、横评 9/9、cargo 零警告、每文件 ≤700 行（见 §4 文件预算）。
- 不碰：第 4 项三件顺延；Bytes 打印/t18 底座登记；空表推断已退出
  （G38 Deviation §2，按 #34595 保持拒绝）；t1 断言缺口一般形登记
  （G38 已否决全局回退，见 Deviation §3）；守卫内列表比较、=:= 混种
  Bytes/int、Dual 短路位算术、嵌套 BL 参数、Tri 4011、BL 收 int
  4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii；
  sa 代码、插件源码。

## §4 修法候选（实现设计）

- 文件预算先行：list_eq.rs 现 642 行，只剩 58 行——排序臂若超则先把
  共用的按位比较 helper 移入 list_hetero.rs（69 行，有空间）再写；
  nest_pair.rs 623 行剩 77 行，路由若需动则先量后写；cons.rs 307 行、
  list_hetero.rs 69 行、atom_ord.rs 149 行有空间；cases.rs 594 行注册
  5 新正例；print.rs（700 行）、maps.rs（699 行）不动——异构工作不碰
  打印/映射；call.rs（689 行）不动——异构参数核查若须动
  param_shape_level，须另行评估，不得在本门顺手改；expr.rs（563 行）、
  list_exact.rs（206 行）视需要微调；neg/EXPECTED.md 不动（无退役）。
- 第 1 项候选 C1（主选）：排序路按位展开。list_elem_ord
  （list_eq.rs:282）加 HeteroList 臂：长度先比（短者小，Erlang 列表
  序），再逐位比——标量位走现有 list_elem_ord，异构位递归；原子位走
  atom_ord（与 G37 原子序同一码表，不得另立排序）。先跑 h_ord 翻为
  通过再落其他新例；> / >= 走同一臂换向，不另立 exam 例（由 =< 例的
  方向对覆盖）。
- 第 1 项候选 C2（备选）：复用 emit_hetero_cmp 的按位骨架改排序版。
  若 C1 与 == 的展开分叉过大，把共用的按位遍历抽为 helper 放入
  list_hetero.rs，两臂共用。
- 第 2 项候选 D1（主选）：cons.rs:92 放行定长异构元素。runtime cons
  的元素类型门只放行定长异构（每位标量、长度静态已知），其余仍响亮
  拒；变长/未知长度形不得混入（边界负例钉死，见 §3）。先跑
  h_cons_head 与 h_cons_tail 两形翻为通过再落 exam 例。
- 第 2 项候选 D2（否决）：把异构元素降格为均匀列表再 cons——丢按位
  类型，== 臂已证按位语义不可降格（G38 B1），本门不取。
- 第 3 项无实现：h_exact 已 emit rc=0，只补 exam 例与四联验证
  （emit/test/build-exe/exe vs BEAM）；若四联中任一环节不符，停下
  报 muse，不得以“emit 通了”充数。
- 核查项 h_param：实施早期跑四联；只当四联全过才补例，任一环节
  不符即留待下门。
- 普查脚本：g39-run.sh 为 g38-run.sh 的拷贝，仅 LOG 改指
  /home/ctyun/g39-census.log（G38 日志不动）；新探针 3 个落盘
  /media/vdb/g37-census/（普查目录沿用 g37-census 名，不改名）。

## §5 风险与待定

- 最大风险是异构排序的原子位码表：原子位排序须走 G37 的 atom_ord
  （同一码表），不得另立码或复用全局码；排错会静默算错（不是响亮拒，
  比 4012 恶劣；与 G38 的 call 边界风险同类）。防范：每新例 BEAM
  金标逐项核对，凡有一项 BEAM-vs-EXE 不一致即停、报 muse，不带病推进。
- cons 放行作用域蔓延风险：cons.rs:92 一旦放行异构元素，须防变长/
  嵌套异构形悄悄混入。防范：只放行定长、每位标量、长度静态已知的异构
  元素，否则响亮拒；边界负例钉死。
- #33837 别名教训（本门不直接碰 copy，但凡动数组语义都适用）：任何
  新开数组必须自有、copy，不得别名他值。coerce/UseAfterMove 的 copy
  loop 与 clone 均不在本门，顺延项实施时再适用。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒 4012，
  不传零、不猜、不取 Ty n/物理 len。
- list_eq.rs 拆分风险：若排序臂致其超 700 行，须先拆分再写——拆分
  本身零行为变化，拆前后跑同一批 exam/neg 对照，数一致才继续加臂；
  拆分若带入行为变化，RESULT 偏差节如实记。
- 盒上重活：实现构建与全量跑须等盒安静；03:53 重活位已空，但随时
  可能有人占场，开工前重核重活位（muse #28844）。若 muse 另有占场
  安排，PLAN 报 muse 后按 muse 的口径走。PLAN 汇报后若 muse 调整
  范围，以 muse 回复为准再动。
