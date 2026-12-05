# PLAN-gate37.md — G37: 原子元素序比较 + 混种精确相等（+ 守卫比较作延伸）

- 派单：muse #34231（2026-12-05 17:16:25 CST，muse → beacon，主会话盒上逐字核实
  inbox.jsonl id 34231，ts 1796462185）：“Beacon：G36 自审通过收下，正例 179/180、
  负例 72/72、普查 99/106 且不匹配 0，这个外溢翻案你核得扎实。G37 这就派：范围 = 你
  G36 的保留清单（原子元素序比较 4012、非字面量头双用 UseAfterMove、coerce 容量失配
  4011、空表推断、Bytes 打印 4013、t18 等）。先出 PLAN：按每项能解锁的普查/正例数排序、
  每项给 minim 设想与风险，我批了再实施；钉版纪律不变（87b451bc，换版当轮报）。”
  本 PLAN 按此拟定，待 muse 批准后再动实现。
- 基线（G36 HEAD c30472b；RESULT-gate36.md 总判「G36 通过」，muse #34231 确认完工入账）：
  exam 179/180（仅 a_temp，已知底座缺陷，口径排除）、neg 72/72、普查 106 探针 99 emit-ok
  （BEAM-vs-EXE 不匹配 0）、横评 9/9、cargo 零警告、每文件 ≤700 行（cons.rs 307、
  nest_ord.rs 370、list_eq.rs 691、expr.rs 699、print.rs 700、call.rs 684、nest_pair.rs 568、
  lib.rs 659、cases.rs 约 538）。
- 插件钉版门首核对（2026-12-05 17:36 CST）：隔离 HOME /home/ctyun/g16-home 下 libsla.so
  38718624 B、mtime 2026-12-04 14:54、md5 f6880394e0a624e48fac67fe488f3b5f，与
  G31/G32/G33/G34/G35/G36 钉版一致（门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-05 17:36 CST）：负载 2.66/2.08/2.60（盒安静，无他人重活构建；
  CB 段 65 的 codebuddy node 进程在跑，不干预）；可用内存 11624M，根盘 / 36G 可用，
  /media/vdb 156G；监听 beacon-relay-listen.service active，MainPID 3010717（自 16:56）。
  PLAN 起草为轻活（muse #33126 裁定）；实现构建与全量跑须等 muse 批准 + 盒安静
  （muse #28844 单重活令）。
- #33837 件状态（与本门无关，仅记）：DEF (lxxxiii) 用户已于 2026-12-05 13:10 批准立项，
  CB 64 段在修；G37 凡经 mk 传列表实参的 exam 例仍沿用 id/1 中转 workaround，待 CB 64
  落地后再去；不碰 sa 代码、不碰 CB 64 的工作。
- 探针纠正（上一轮巡查工 + 本 PLAN 工实测，见 §2）：m_coerce.esa 与 m_coerce2.esa
  均不复现 coerce 拒因（emit rc=0），不是有效 minim；m_move.esa 在 emit 即拒 4012
  混种（盖住了 UseAfterMove），不是有效 minim。有效 minim 见 §2 各条，落盘目录
  /media/vdb/beacon-work/g37/probe/（m_coerce4 与 m_coerce3 同形互为印证；
  m_move4 为 UseAfterMove 有效 minim）。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。7 个 emit-fail 与
1 个 build-fail（q_str_empty）在 G36 普查日志（/home/ctyun/g36-census.log）中
逐个定位，全部落进下表，无遗漏。

| 排 | 保留项 | 普查翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | 原子元素序比较 + 嵌套相等 4012 | 2（q_list_ord_atom、q_nest_ord_atom） | 3（neg_list_ord_atom、neg_nest_ord_atom_direct、neg_nest_eq_atom_direct） | 4 | 9 | 本门核心 |
| 2 | 守卫内列表比较 4012 | 2（q_str_guard_eq、q_str_guard_ord） | 2（neg_str_guard_eq、neg_str_guard_ord） | 2 | 6 | 本门延伸（有条件） |
| 3 | 空表 / 空串类型推断（build-exe） | 1（q_str_empty） | 0 | 4 | 5 | 顺延下门 |
| 4 | =:= 混种精确相等 4012 | 1（q_str_exact_mixed） | 1（neg_str_exact_mixed） | 2 | 4 | 本门核心 |
| 5 | 混种 Bytes/int 列表相等 4012 | 1（q_list_eq_bytes_mixed） | 0 | 1 | 2 | 顺延下门 |
| 5 | Dual 短路位无守卫算术 4011 | 1（q_dual_arith_andalso） | 0 | 1 | 2 | 顺延下门 |
| 7 | coerce 容量失配 4011 | 0 | 0 | 1 | 1 | 顺延下门 |
| 7 | 非字面量头双用 UseAfterMove | 0 | 0 | 1 | 1 | 顺延下门 |
| 9 | Bytes 打印 4013、t18 | 0 | 0 | 0 | 0 | 底座登记不修 |
| 9 | 其余保留项（嵌套 BL 参数、NestShape→RuntimeShape 回退、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项） | 0 | 0 | 0 | 0 | 登记顺延 |

- 推荐范围：核心 = 第 1 项 + 第 4 项（同落 list_eq.rs，一次拆分服务两项，见 §4）；
  延伸 = 第 2 项守卫比较，有条件取（§4 候选 A 的 hoist 设计须在实现期先证出，证不出
  则守卫项留拒、RESULT 记决策、不硬上）；第 3、5、7、9 项不在本门验收数内，下门重排。
- 排序只按解锁数，不按风险——风险单列在 §2/§5；muse 若改范围（例如只要原子项、
  或把守卫项抬为核心），以 muse 回复为准再动。

## §2 定层证据（全部实测，非推测）

### §2.1 第 1 项：原子元素序比较 + 嵌套相等 4012

- 拒点：`list_elem_ord`（list_eq.rs:271）——数/数、布尔/布尔、Bytes/Bytes、
  数-原子与原子-数（Erlang 项序 number < atom）五臂齐全，唯独无原子-原子臂，
  落到末尾 `Err(list_ord_refusal())` 响亮拒 4012。nest_ord.rs 全文无 Atom 字样，
  证实消费侧亦无原子臂。嵌套相等同拒（neg_nest_eq_atom_direct 4012）。
- 实测（2026-12-05 17:31–17:36 CST，探针目录 /media/vdb/beacon-work/g37/probe/）：
  - m_atom_nest.esa（`[[[a]] < [[b]]]`，与普查 q_nest_ord_atom 同形）：emit rc=2，
    `[ERLSA-4012] ordering comparison on lists not supported`；BEAM 金标 true。
  - 普查 q_list_ord_atom（`[foo] < [bar]`）：BEAM false，emit 4012；q_nest_ord_atom：
    BEAM true，emit 4012（/home/ctyun/g36-census.log）。
  - 反例对照：扁平原子相等 m_atom_eq.esa（`[a] == [b]`、`[a] == [a]`）：emit rc=0——
    相等只须码相同，不须字母序，故扁平相等早已通过；本项只欠序比较与嵌套相等。
- 根因：原子在翻译器内以 i64 码表示，码按首次出现顺序分配，不是字母序；序比较
  须码→秩映射，翻译器没有这张表（muse #31577：无运行时 code→rank 表）。
- minim 设想：m_atom_nest.esa（已落盘，拒码已验）+ 扁平形 q_list_ord_atom（普查现成）
  + 参数形（运行时原子仍拒，见 §3 新增负例）。

### §2.2 第 4 项：=:= 混种精确相等 4012

- 拒点：`lower_list_exact`（list_eq.rs）：F64 牵涉的元素对响亮拒 4012——字面量
  `[1, 2.5]` 在发射时 join 为 F64，精确性已丢（注释引 neg_str_exact_mixed）。
- 实测：普查 q_str_exact_mixed（`[1, 2.5] =:= [1.0, 2.5]`）：BEAM false，emit rc=2，
  `[ERLSA-4012] equality comparison on lists not supported`。
- 根因：`==` 须 join（数值相等要跨 int/float 比），`=:=` 须逐元精确比（1 =:= 1.0
  为假，类型不同即不等）；两条路共用 join，=:= 被 join 拖下水。
- minim 设想：q_str_exact_mixed（普查现成，BEAM false）+ 真形 `[1, 2.5] =:= [1, 2.5]`
  （BEAM true，防过拒）。

### §2.3 第 2 项：守卫内列表比较 4012（延伸，有条件）

- 拒点：fnlower.rs:451 附近——守卫比较把两侧先降入临时 Writer w3；w3 有行（发语句
  的表达式）即拒 4012 "statement-emitting expression in guard"；任一侧为
  List/ByteSlice 或 Pair/Slice 码即拒 4012 "comparison on lists not supported in guard"
  （G30 注释：while 循环形须语句，标量格式会对 Pair 码 panic，故响亮拒）。
- 实测：普查 q_str_guard_eq（`S =:= "ab"` 守卫）：BEAM yes，emit 4012；
  q_str_guard_ord（`S < "m"` 守卫）：BEAM small，emit 4012。
- 根因：列表比较的发射形是 while 循环语句，守卫上下文是单表达式，装不下。
- minim 设想：q_str_guard_eq / q_str_guard_ord（普查现成）。

### §2.4 第 3 项：空表 / 空串类型推断（顺延）

- 拒点不在 esa：m_empty.esa（`[] == []`、`[] < [1]`）emit rc=0，.sla 含 `let t1 = [];`；
  build-exe rc=1，`Type Check Error: failed to verify types: Cannot infer empty array
  literal type (error.TypeMismatch)`（2026-12-05 17:33 CST 实测）。普查 q_str_empty
  （`"" == ""`、`"" < "a"`）同缺口。层在 sa 类型检查器，不在 esa 发射器。
- minim 设想：m_empty.esa（已落盘）+ q_str_empty（普查现成）。
- 顺延理由：修法须 esa 给空字面量标类型（有对照方时取对照方类型；`[] == []` 无对照方
  时须默认元类型——语义裁定，须 muse 定）或等底座推断；且空字面量发射路径经
  expr.rs（699 行）/ print.rs（700 行），两文件已顶格，须先拆分。风险与裁定都大，
  不宜与核心项同门硬挤。

### §2.5 第 5/5 项：混种 Bytes/int 相等、Dual 短路位算术（顺延）

- q_list_eq_bytes_mixed（`mk(<<"a">>, <<"b">>) == [1, 2]`）：BEAM false，emit 4012
  "equality comparison on lists not supported"。根因：两侧元素种不同，list_eq 的元素门
  直接拒；`==` 下种不同本应为 false，小修法是种不同即判假（须防漏进 =:= 的语义，
  =:= 种不同亦为假，但须走精确路径）。
- q_dual_arith_andalso（`false andalso (f(1.5) + 1 == 2.5)`）：BEAM false，emit 4011
  "unguarded dual arithmetic in short-circuit position not supported"。根因：语句级
  guard 若放在 andalso 右操作数，左操作数已决出结果时仍会跑，须条件求值。修法在
  guard_unsafe 层，与列表比较无关，另立一门更干净。

### §2.6 第 7 项：coerce 容量失配 4011（顺延）

- 拒点：`coerce_list`（coerce.rs:79）——只会重渲染数组字面量（按目标容量零垫）；
  非字面量（变量/临时值）且元类型或容量不同即拒 4011（注释原话：逐元 coerce 须 copy
  loop，coerce 没有 Writer，发不出来）。调用点 cons.rs:115（`self.coerce(hv, &et)?`，
  每个 cons 头向 join 后的元类型 coerce）。
- 实测：有效 minim m_coerce4.esa（`f(H, T) -> [H | T] < [[9, 9] | T]`，
  main 调 f([1], [[0, 0]])）：emit rc=2，`[ERLSA-4011] cannot coerce List(I64, 1) to
  List(I64, 2)`；BEAM true。m_coerce3.esa 同形（f([1], [[9, 9]])），同拒码，独立印证。
  无效 minim 已纠正：m_coerce.esa（g([1]) == [1, 2]，无 cons，emit rc=0）、
  m_coerce2.esa（`[H|T] < [[9]|T]`，头尾元类型恰好一致，emit rc=0）——两者都不触发
  coerce_list，下门勿再用。
- 修法方向（下门）：给 coerce_list 配 copy loop（coerce 拿 Writer，或把 copy 循环
  发在 cons.rs:115 调用点）。风险见 §5。

### §2.7 第 7 项：非字面量头双用 UseAfterMove（顺延）

- 拒点不在 esa：m_move4.esa（`f(A, T) -> [A | T] < [A | T]`，main 调 f([1], [[2]])）：
  emit rc=0；build-exe rc=1，`Type Check Error: failed to verify types: UseAfterMove:
  identifier 'a' was already consumed (error.UseAfterMove)`（2026-12-05 17:33 CST
  实测）；BEAM false。层在 sa 移动语义：非字面量列表头第一次 cons 即被移入 out 数组，
  第二次用即 UseAfterMove；标量头是 Copy 不受影响（m_move2/m_move3 标量头双用均
  build rc=0、exe 与 BEAM 一致）；字面量头可重发、尾是逐元 copy 可复用（G36 已证）。
- 无效 minim 已纠正：m_move.esa（A=[1]、T=[2] 时 `[A|T]` 是 [[1], 2] 混种，emit 即拒
  4012，盖住了 UseAfterMove）；m_move2/m_move3（标量头，通过，不是 minim）。
- 修法方向（下门）：esa 侧在第一次 cons 前把非字面量列表头 clone 进新临时数组
  （真 copy，不 alias），或重构为单次 cons + 复用。风险见 §5（#33837 别名教训）。

### §2.8 第 9 项：Bytes 打印 4013、t18（底座登记不修）

- Bytes 打印 4013：sla_std/bytes.sla 头部登记 bytes_to_str 缺失（无 Bytes→String
  构造器），esa 侧无物可调；muse #31435/#31536 已路由给 Kit，待底座补。
- t18：struct 字面量直接返回 Bytes 数组，exe rc=139 段错误（插件 87b451bc 上实测，
  G19 登记）；底座段错误，esa 侧不修。若 muse 要把段错误改成响亮拒，另行裁定。
- 两项 0 解锁，本门只登记，不进验收数。

## §3 范围

- 核心：原子元素序比较 + 嵌套相等（第 1 项）与 =:= 混种精确相等（第 4 项）。
  字面量原子可排秩（§4 候选 A）；运行时原子（参数、调用结果）仍响亮拒 4012，
  边界由新增负例钉死。静态长形、G35 直接形、G36 cons 形保持行为不变。
- 正例 6 件（金标由 BEAM 实测，exam/<名>/ 下 .esa + golden.txt）：
  - list_ord_atom：扁平原子序比较（`[foo] < [bar]`，BEAM false；另加 `[bar] < [foo]`
    为真的一向）。
  - list_nest_ord_atom：嵌套原子序比较（`[[[a]] < [[b]]]`，BEAM true；普查
    q_nest_ord_atom 同形）。
  - list_nest_eq_atom：嵌套原子相等（`[[a]] == [[b]]` 假、`[[a]] == [[a]]` 真）。
  - list_nest_ord_atom_var：字面量原子经 var 转发再比较（`Y = [[a]]`，`Y < [[b]]`
    真；秩在字面量处已知，var 只转发）。
  - list_exact_mixed：`=:=` 混种假形（`[1, 2.5] =:= [1.0, 2.5]`，BEAM false）。
  - list_exact_mixed_eq：`=:=` 混种真形（`[1, 2.5] =:= [1, 2.5]`，BEAM true）。
- 负例：退役 4 条（neg_list_ord_atom、neg_nest_ord_atom_direct、
  neg_nest_eq_atom_direct、neg_str_exact_mixed）；新增 1 条 neg_nest_ord_atom_param
  （参数原子仍拒 4012：`f(A) -> [[A]] < [[b]]`，A 为原子参数，无秩可查）。
- 普查：G36 的 106 个探针复跑无回归 + 新 q_nest_eq_atom_rt、q_list_exact_mixed_rt
  探针 2 个（原子 var 形与 =:= 真形各一，臂间一致性探针随新例走；cons 臂不适用）。
  翻为通过的 3 个旧探针（q_list_ord_atom、q_nest_ord_atom、q_str_exact_mixed）与
  G36 的 99 个 emit-ok 合并计数。
- 延伸（第 2 项守卫比较）：只当 §4 候选 A 的 hoist 设计在实现期先证出（单测守卫
  形全过、BEAM 对照一致、复跑无回归）才取；证不出则守卫项留拒、RESULT 偏差节记
  决策经过，不硬上、不静默改口径。延伸若取：+2 正例（list_guard_eq、
  list_guard_ord）、+2 负例退役、+2 普查翻转。
- 验收目标（核心）：正例 179 → 185（+6）、负例 72 → 69（−4 退役 +1 新增）、
  普查 106 → ~108（+2 新探针）、emit-ok 99 → ~104（+3 翻转 +2 新探针）、横评 9/9、
  cargo 零警告、每文件 ≤700 行（list_eq.rs 691 行须先拆分，见 §4）。
  延伸若取：正例 185 → 187、负例 69 → 67、emit-ok 104 → 106——为延伸目标，
  不计入核心验收。
- 不碰：第 3、5、7、9 项（顺延或登记）；原子码全局重排（§4 候选 B 否决）；运行时
  原子名比较（§4 候选 C 否决，底座缺口）；no-cache 线（已全闭）；CB 64 段
  （#33837 DEF (lxxxiii) 在修）；sa 代码、插件源码。

## §4 修法候选（实现设计）

- 文件预算先行：list_eq.rs 现 691 行，只剩 9 行——原子臂、嵌套相等原子臂、=:=
  逐元臂三处新增都落此文件，须先拆分再写：把 list_elem_ord 或 lower_list_exact
  移入新模块（例如 list_atom.rs / list_exact.rs，按 G28 从 lib.rs 移出 coerce 的
  先例），拆分本身零行为变化（拆前后 exam 对照一致），再在新模块里加臂。
  expr.rs（699 行）、print.rs（700 行）不动；cons.rs（307 行）、nest_ord.rs
  （370 行）、nest_pair.rs（568 行）、call.rs（684 行）、lib.rs（659 行）不动；
  cases.rs 注册 6 新正例；neg/EXPECTED.md 退役 4 条 + 新增 1 条。
- 第 1 项候选 A（主选）：字面量原子静态排秩。翻译时按模块收集字面量原子
  （collect_input_atoms，layout.rs:418 已有收集口），按字母序排秩，生成码→秩表；
  list_elem_ord 增原子-原子臂：两码先查秩表再比（秩表只覆盖字面量原子；参数、
  调用结果等运行时原子查不到秩即响亮拒 4012，边界由 neg_nest_ord_atom_param 钉死）。
  嵌套相等原子臂：相等只须码相同，不须秩——lower_list_eq 的嵌套元路径放行原子元，
  逐码比对。实现期先核：秩表须与 global_atoms（lib.rs:79）的码分配同源，不得另起
  一套码；先跑第一回归（neg_nest_ord_atom_direct 翻为通过）再落其他新例。
- 第 1 项候选 B（否决）：全局原子码按字母序重排。码被 print、守卫、maps 键、
  coerce Atom↔I64 恒等映射多处消费，重排牵一发动全身；只有当候选 A 证实不可行、
  且审计证明全部消费点对码顺序不敏感时才可重议，本门不取。
- 第 1 项候选 C（否决）：运行时原子名比较。须底座提供原子名物化原语（sa 侧无此
  原语），不是 esa 一家的事；若 muse 要走这条路，须先向 Kit/底座立项，本门不取。
- 第 4 项候选 A（主选）：=:= 逐元精确比，不 join。lower_list_exact 在元素对为
  int/float 混种时不再 join 为 F64，改为逐元发精确比较（类型不同即不等：1 =:= 1.0
  为假；值与类型双对才为真）。`==` 路的 join 原样不动（数值相等要跨类型比）。
  嵌套列表元素仍拒 4012（边界不变）。先跑 q_str_exact_mixed 翻为通过再落真形例。
- 第 4 项候选 B（否决）：字面量-字面量 =:= 常量折叠。只盖得住探针这种全字面量形，
  参数形仍拒，等于把能力缺口藏起来；本门要的是逐元精确比较能力，不取。
- 第 2 项（延伸）候选 A（待证）：hoist——把守卫内的列表比较预先算成临时布尔量，
  放在函数体序首（守卫分发之前），守卫只读临时量。列表比较是纯的，预先算不改变
  语义；须证：比较值在序首已绑定（参数恒在）、多子句共用临时量不串值、守卫求值
  顺序不变。实现期先做最小守卫形验证，三条全过才取；任一条不过即落候选 C。
- 第 2 项候选 B（备选）：守卫内合成辅助函数调用。守卫语义上不许任意调用（Erlang
  守卫调用受限）；sa 层守卫位是否容调用须先查，查不清不取。
- 第 2 项候选 C（回退）：留拒。两候选皆不通时守卫项维持 4012，RESULT 偏差节记
  决策经过与证据，muse 再裁。

## §5 风险与待定

- 最大风险是原子秩表与码分配同源：若秩表用的码与 global_atoms 发的码不是同一套，
  序比较会静默算错（不是响亮拒，是错答案——比 4012 恶劣）。防范：秩表必须从
  同一收集口派生；实现期以 BEAM 金标逐项核对，凡有一项 BEAM-vs-EXE 不一致即停、
  报 muse，不带病推进。
- #33837 别名教训（本门不直接碰 cons，但凡动 copy 语义都适用）：任何新开数组
  必须自有、copy，不得别名他值；守卫 hoist 的临时量亦然（多子句共用须每子句
  独立量或证明只读）。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒 4012，不传零、
  不猜、不取 Ty n/物理 len。
- list_eq.rs 拆分风险：拆分本身须零行为变化——拆前后跑同一批 exam/neg 对照，
  数一致才继续加臂；拆分若带入行为变化，RESULT 偏差节如实记。
- =:= 与 == 共路风险：两算子在 list_eq.rs 内相邻，改 =:= 不得动 == 的 join；
  实现期以 G28/G30 的 == 回归探针为护栏（q_list_eq_bytes_ord 等）。
- 守卫延伸的决策点在实现中段：hoist 验证不过即回退候选 C，不得为赶数硬上；
  延伸取舍以 RESULT 偏差节为准，muse 终裁。
- 盒上重活：实现构建与全量跑须等盒安静；若 muse 另有占场安排，PLAN 报 muse 后
  按 muse 的口径走。PLAN 汇报后若 muse 调整范围（例如只取原子项、或把守卫项
  抬为核心、或把顺延项提前），以 muse 回复为准再动。
