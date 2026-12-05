# PLAN-gate38.md — G38: 调用边界原子塌缩 + 异构内层列表定型（+ 空表推断作有条件延伸）

- 派单：muse #34559（2026-12-05 20:10:58 CST，muse → beacon，盒上逐字核实
  inbox.jsonl id 34559，ts 1796472658）：“G37 自审 PASS 已核（RESULT-gate37.md
  19:35，exam 185/186，与裁定后的收窄口径一致）。你现在空闲，按家规派下一件：
  请交 G38 的 PLAN 先行（同 G37 形态）。候选池按保留名单：call 边界 atom 塌缩
  （含标量形与 t1 断言覆盖缺口，G37 登记）、异构内层列表元素 join 到 Unknown
  被拒 4012、atomic 元素序 4012、coerce 容量 4011、空列表推断、Bytes 打印 4013、
  t18、非字面 head 双用 UseAfterMove。PLAN 里标明本门取哪几件、预期正/负例与
  census 读数变化、钉版口径；我批后你再开工。”
  本 PLAN 按此拟定，待 muse 批准后再动实现。
- 基线（G37 RESULT-gate37.md 19:35，muse #34559 确认完工入账）：exam 185/186
  （仅 a_temp，已知底座缺陷，口径排除；本 PLAN 工复核 /home/ctyun/g37-exam-full.log：
  185 行 PASS，末尾 ALL 71 NEGATIVE CASES REFUSED WITH EXPECTED CODES）、
  neg 71/71；普查与横评在 G37 未跑（无 /home/ctyun/g37-census.log、
  /home/ctyun/g37-cross.log），故普查基线沿用 G36 实测（106 探针 99 emit-ok，
  BEAM-vs-EXE 不匹配 0，/home/ctyun/g36-census.log）+ G37 预期翻转 3 个
  （q_list_ord_atom、q_nest_ord_atom、q_str_exact_mixed，未验证）+ 新探针 2 个
  （q_nest_eq_atom_rt、q_list_exact_mixed_rt，已落盘 /media/vdb/g37-census/ 未跑）。
  HEAD 仍为 c4411db（G37 PLAN 提交）；G37 实现与 RESULT 尚未提交（工作树未提交，
  见“排序说明”）。
- 插件钉版门首核对（2026-12-05 20:2x CST，本 PLAN 工实测）：隔离 HOME
  /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38718624 B、mtime 2026-12-04 14:54、md5 f6880394e0a624e48fac67fe488f3b5f，与
  G31–G37 钉版一致（门末再核对一次；换版当轮报 muse）。注：g16-home 顶层仅含
  隐藏目录（.cache、.cargo、.local），裸 ls 看似为空，钉版在
  .local/share/sa_plugins/installed/sla/current/ 下——上一工（6982e483）的
  “ls 为空”即由此而起，非钉版丢失。另有 pinned-20261202/libsla.so
  （38301496 B，md5 642948f1ce9b5e9cd8bad1207e8e8451）为旧钉版备份，非当前钉版。
- 门首盒况（2026-12-05 20:14 巡查轮读数；本 PLAN 工 20:2x ps 复核）：负载
  8.56/8.25/8.43，可用内存 10339M，根盘 / 33G 可用，/media/vdb 130G 可用，
  swap 4084/4095M 满（已知常态）；监听 beacon-relay-listen.service 在跑，
  PID 3470553（19:06:23 起）。盒上有他人 zig test 在跑（19:26 起多路并行，
  20:2x 仍见 test 进程 93%/81%/69% + CB 70 段 codebuddy node，已报 muse
  #34489/#34541）。PLAN 起草为轻活（muse #33126 裁定）；实现构建与全量跑须等
  muse 批准 + 盒安静（muse #28844 单重活令），开工前重核重活位。
- 基线缺口（诚实记账）：G37 的普查与横评在 muse 验收前未跑——
  /home/ctyun/g37-census.log 与 /home/ctyun/g37-cross.log 不存在，
  /media/vdb/g37-census/ 只有 108 个探针文件与 g37-run.sh，未见运行日志；
  G37 实现工 e113f599 仍在跑（agent 列表 running，但 20:2x 盒上无
  cargo/rustc/sa/esa-check 进程，最后产物为 RESULT 19:35 与 exam 日志 19:33）；
  beacon 的 G37 完工汇报在 inbox 中未见（19:30–20:11 窗口内 beacon 只发了
  巡查负载告警 #34541），muse #34559 为 muse 自行核 RESULT 后验收。本门实现
  第一步须先跑通 G37 的普查（108 探针）确认 emit-ok 基线（预期 ~104），再跑
  G38 的普查；若基线对不上预期，停下报 muse，不带病推进。
- 排序说明：G37 的实现提交与 RESULT 提交尚未落地（HEAD 仍 c4411db），G38 实现
  须等 G37 提交落地后再开工，不得在未提交的工作树上叠加实现。本 PLAN 只起草、
  不实现、不动 G37 的改动。

## §1 选簇依据：按解锁数排序

解锁数 = 能翻为通过的普查探针 + 能退役的负例 + 可新增正例。G36 普查失败集
（/home/ctyun/g36-census.log，8 行：7 个 emit-fail + 1 个 build-fail）已在
G37 PLAN §1 全部定位；G37 预期翻转 3 个后，剩余失败集为 q_dual_arith_andalso
（4011）、q_list_eq_bytes_mixed（4012）、q_str_guard_eq/q_str_guard_ord
（守卫 4012）、q_str_empty（build-fail）——其中守卫项与 Dual 项不在本次候选池内，
其余落进下表，无遗漏。mk 原子形未进旧普查失败集（普查里的 mk 探针
q_nest_ord_mk、q_nest_ord_mk_rt、q_nest_eq_mk_rt 均为数值形，早已 emit-ok；
原子 mk 形只在负例与 minim 里），故 call 塌缩项的普查翻为 0——它是静默错答的
修复，不是拒因的翻转，解锁数里不虚算。

| 排 | 保留项 | 普查翻 | 负例退 | 新正例 | 解锁合计 | 去向 |
|---|---|---|---|---|---|---|
| 1 | 空表 / 空串类型推断（build-exe） | 1（q_str_empty 由 build-fail 翻为通过；emit-ok 计数不变，因其 emit 本已通过） | 0 | 4 | 5 | 有条件延伸（须 muse 先裁 `[] == []` 默认类型语义） |
| 2 | call 边界 atom 塌缩（含标量形与 t1 断言覆盖缺口） | 0 | 1（neg_nest_ord_atom_direct） | 3 | 4 | 本门核心 |
| 3 | 异构内层列表元素 join 到 Unknown 被拒 4012 | 0 | 1（neg_nest_eq_atom_direct） | 1（+1 与第 2 项联动） | 2（+1） | 本门核心 |
| 4 | coerce 容量失配 4011 | 0 | 0 | 1 | 1 | 顺延下门 |
| 4 | 非字面量头双用 UseAfterMove | 0 | 0 | 1 | 1 | 顺延下门 |
| 6 | atomic 元素序 4012（余部） | — | — | — | — | 拆解：mk/调用形 = 第 2 项；参数形须运行时原子名原语（底座缺口），登记不取 |
| 7 | Bytes 打印 4013、t18 | 0 | 0 | 0 | 0 | 底座登记不修 |
| 7 | 其余保留项（守卫内列表比较、=:= 混种 Bytes/int、Dual 短路位算术、嵌套 BL 参数、Tri 4011、BL 收 int 4011、rank、trace、h、maps:get、K 项、两 DEF lxxxii/lxxxiii） | 0 | 0 | 0 | 0 | 登记顺延（守卫项不在本次候选池内，仍按 G37 偏差节登记） |

- 推荐范围：核心 = 第 2 项 + 第 3 项（G37 留下的两条 mk 形负例，muse #34344
  点名后续门处理；同落原子语义，一次核对服务两项，见 §4）；延伸 = 第 1 项
  空表推断，有条件取（§4 候选 E 的语义裁定须 muse 在批复中先给，裁了才取；
  不裁则空表项留拒、RESULT 记决策、不硬上）；第 4、7 项不在本门验收数内，
  下门重排。
- 排序只按解锁数，不按风险——风险单列在 §2/§5；muse 若改范围（例如只要
  call 塌缩一项、或把空表项抬为核心、或把顺延项提前），以 muse 回复为准再动。

## §2 定层证据（全部实测，非推测）

### §2.1 第 2 项：call 边界 atom 塌缩（含标量形与 t1 断言缺口）

- 拒点/错点：call.rs 的 Atom 实参分支用被调函数的 input_atom_code；mk
  无模式原子，凡原子实参一律落到 other_atom_code=1。G37 的原子臂已就位，
  但调用结果无 statik，仍经 statik 门响亮拒 4012（neg_nest_ord_atom_direct
  现状）；相等路更恶劣：不拒而是静默算错（见下）。
- 实测（本 PLAN 工，G37 树二进制 /media/vdb/erlsa/esa/target/debug/esa，
  2026-12-05 19:11 构建，探针复核于 /tmp/g38-plan-check，不动证据原文件）：
  - e_mk_eq.esa（`mk(a) == mk(a)` 真、`mk(a) == mk(b)` 假；BEAM：真/假）：
    emit rc=0，.sla 33/34 行与 52/53 行均为 `mk(1)`——mk(a) 与 mk(b) 均塌缩
    成 mk(1)；`sa sla test` panic 102 算成 true（BEAM false，G37 实施工
    17:55 实测）。静默错答，非响亮拒。
  - t1.esa（标量形 `f(A) -> A == a`，main 印 f(a)、f(b)；BEAM：真/假）：
    emit rc=0，.sla 18/20 行均为 `f(1)`——f(a) 与 f(b) 均塌缩成 f(1)。
  - t1 断言缺口：现行 @test 对标量塌缩零覆盖（`sa sla test`：0 passed /
    0 failed / 0 skipped；exe 打印值静态折叠）。本门修塌缩时须一并补断言，
    否则修了也验不住。
- 根因：input 码与全局码共用小整数空间，other 兜底是 case 分派的 catch-all
  锚点；无模式原子的被调函数没有自己的码表，调用点只能给 1。
- minim 设想：e_mk_eq.esa（已落盘，塌缩已验）+ t1.esa（已落盘，标量形 +
  断言缺口）+ 普查新探针 q_nest_ord_atom_mk_rt / q_nest_eq_atom_mk_rt
  （mk 原子形运行时探针各一）。

### §2.2 第 3 项：异构内层列表元素 join 到 Unknown 被拒 4012

- 拒点：retderive.rs:99——内层 `[A, B]`（原子 + 整数）join 为 Unknown，
  返回 struct 无法渲染，emit 响亮拒 4012。
- 实测：t4.esa（neg_nest_eq_atom_direct 同形 `mk(a, 1) == mk(a, 1)`）：
  emit rc=2，`[ERLSA-4012] cannot render type Unknown`（本 PLAN 工用 G37
  树二进制复验）。BEAM：真。
- 根因：join 是按位取最小公共类型；原子与整数无公共类型可 join，只能
  Unknown；渲染器遇到 Unknown 即拒。修它等于给异构列表定型——本门只取
  定长按位渲染的最小 scope（§4 候选 B1），通用异构定型明确不取。
- minim 设想：t4.esa（已落盘，拒码已验）+ 真形与假形各一（假形须与第 2 项
  联动：`mk(a, 1) == mk(b, 1)` 为假，须 call 边界先修好才算得对）。

### §2.3 第 6 项：atomic 元素序 4012（余部）——拆解，非独立项

- G37 已取字面量/变量形（6 新正例全过）；余部只剩两形：
  - mk/调用形 = 第 2 项（call 塌缩修好即通，无独立工作）。
  - 参数形（neg_nest_ord_atom_param，G37 新增负例，`f(A) -> [[A]] < [[b]]`
    仍拒 4012）：运行时原子无秩可查，须底座提供原子名物化原语
    （G37 候选 C 已否决：sa 侧无此原语，不是 esa 一家的事）。本门不取，
    负例继续钉死边界。
- 普查佐证：G36 失败集里无原子余项；q_dual_ord_atom（Dual 与原子序比较）
  与 q_list_atom_mix（`[1] == [foo]` 数-原子混种）、q_nest_atom
  （`[[a]] == [[a]]`）均已 emit-ok。原子序比较的拒因只剩 call 边界与
  参数形两处。

### §2.4 第 1 项：空表 / 空串类型推断（有条件延伸）

- 拒点不在 esa：m_empty.esa（`[] == []`、`[] < [1]`）emit rc=0，.sla 含
  `let t1 = [];`；build-exe rc=1，`Type Check Error: failed to verify
  types: Cannot infer empty array literal type (error.TypeMismatch)`
  （G37 PLAN 17:33 实测；本 PLAN 工用 G37 树二进制复验 emit rc=0 不变）。
  普查 q_str_empty（`"" == ""`、`"" < "a"`）同缺口（G36 普查 line 577
  BUILD-EXE rc=1）。层在 sa 类型检查器，不在 esa 发射器。
- minim 设想：m_empty.esa（已落盘）+ q_str_empty（普查现成）。
- 有条件理由：修法须 esa 给空字面量标类型（有对照方时取对照方类型；
  `[] == []` 无对照方时须默认元类型——语义裁定，须 muse 定）；且空字面量
  发射路径经 expr.rs（699 行）/ print.rs（700 行），两文件已顶格，须先拆分。
  裁定与拆分都大，不宜与核心项同门硬挤；muse 在批复中裁了默认类型语义，
  本门才取，否则顺延。

### §2.5 第 4 项：coerce 容量失配 4011（顺延）

- 拒点：`coerce_list`（coerce.rs:79）——只会重渲染数组字面量（按目标容量
  零垫）；非字面量（变量/临时值）且元类型或容量不同即拒 4011（注释原话：
  逐元 coerce 须 copy loop，coerce 没有 Writer，发不出来）。调用点
  cons.rs:115（`self.coerce(hv, &et)?`，每个 cons 头向 join 后的元类型
  coerce）。
- 实测：有效 minim m_coerce4.esa（`f(H, T) -> [H | T] < [[9, 9] | T]`，
  main 调 f([1], [[0, 0]])）：emit rc=2，`[ERLSA-4011] cannot coerce
  List(I64, 1) to List(I64, 2)`（本 PLAN 工用 G37 树二进制复验）；BEAM
  true。m_coerce3.esa 同形（f([1], [[9, 9]])），同拒码，独立印证。
- 修法方向（下门）：给 coerce_list 配 copy loop（coerce 拿 Writer，或把
  copy 循环发在 cons.rs:115 调用点）。风险见 §5（#33837 别名教训）。

### §2.6 第 4 项：非字面量头双用 UseAfterMove（顺延）

- 拒点不在 esa：m_move4.esa（`f(A, T) -> [A | T] < [A | T]`，main 调
  f([1], [[2]])）：emit rc=0（本 PLAN 工用 G37 树二进制复验）；
  build-exe rc=1，`Type Check Error: failed to verify types: UseAfterMove:
  identifier 'a' was already consumed (error.UseAfterMove)`（G37 PLAN
  17:33 实测）；BEAM false。层在 sa 移动语义：非字面量列表头第一次 cons
  即被移入 out 数组，第二次用即 UseAfterMove；标量头是 Copy 不受影响
  （m_move2/m_move3 标量头双用均 build rc=0、exe 与 BEAM 一致）；字面量头
  可重发、尾是逐元 copy 可复用（G36 已证）。
- 修法方向（下门）：esa 侧在第一次 cons 前把非字面量列表头 clone 进新
  临时数组（真 copy，不 alias），或重构为单次 cons + 复用。风险见 §5。

### §2.7 第 7 项：Bytes 打印 4013、t18（底座登记不修）

- Bytes 打印 4013：sla_std/bytes.sla 头部登记 bytes_to_str 缺失（无
  Bytes→String 构造器），esa 侧无物可调；muse #31435/#31536 已路由给 Kit，
  待底座补。
- t18：struct 字面量直接返回 Bytes 数组，exe rc=139 段错误（插件 87b451bc
  上实测，G19 登记）；底座段错误，esa 侧不修。若 muse 要把段错误改成响亮拒，
  另行裁定。
- 两项 0 解锁，本门只登记，不进验收数。

## §3 范围

- 核心：第 2 项 call 边界 atom 塌缩 + 第 3 项异构内层定型。字面量/变量形
  保持 G37 行为不变；mk/调用形翻为通过；参数形（运行时原子）仍响亮拒
  4012，边界由 neg_nest_ord_atom_param 钉死。
- 正例 4 件（金标由 BEAM 实测，exam/<名>/ 下 .esa + golden.txt）：
  - list_nest_ord_atom_mk：`mk(a) < mk(b)`，BEAM true（另加 `mk(b) < mk(a)`
    为假的一向）。
  - list_nest_eq_atom_mk：`mk(a) == mk(b)`，BEAM false（另加
    `mk(a) == mk(a)` 为真的一向）。
  - list_atom_scalar：t1 标量形 `f(a) == f(b)`，BEAM false（另加 `f(a) ==
    f(a)` 为真的一向）；本例含 @test 断言，补 t1 覆盖缺口。
  - list_nest_eq_atom_hetero：`mk(a, 1) == mk(a, 1)`，BEAM true。
- 负例：退役 2 条（neg_nest_ord_atom_direct、neg_nest_eq_atom_direct）；
  新增 0 条（参数形边界已有 neg_nest_ord_atom_param；若 B1 作用域须钉
  边界，实施期可增 1 条变长异构形负例，RESULT 记明）。
- 普查：G37 的 108 个探针复跑（先确认 G37 基线 emit-ok ~104，见基线缺口）
  + 新探针 2 个（q_nest_ord_atom_mk_rt、q_nest_eq_atom_mk_rt，mk 原子形
  运行时探针各一）。联动验证：`mk(a, 1) == mk(b, 1)` 假形随
  list_nest_eq_atom_hetero 的 exam 例走，不另立探针。
- 延伸（第 1 项空表推断）：只当 muse 在批复中裁定 `[] == []` 的默认类型
  语义（或指定 esa 侧标注方案）才取；裁了则空表项抬为核心，验收数按延伸
  目标计；不裁则空表项留拒、RESULT 偏差节记决策经过，不硬上、不静默改口径。
  延伸若取：+4 正例（list_empty_eq、list_empty_ord、list_str_empty_eq、
  list_str_empty_ord）、q_str_empty 由 build-fail 翻为通过（emit-ok 计数
  不变，因其 emit 本已通过）。
- 验收目标（核心）：正例 185 → 189（+4）、负例 71 → 69（−2 退役 +0 新增）、
  普查 108 → ~110（+2 新探针）、emit-ok ~104（G37 预期，待实现首步实测确认）
  → ~106（+2 新探针；0 翻转预期）、横评 9/9、cargo 零警告、每文件 ≤700 行
  （call.rs 684 行剩 16 行，修法若超则先拆分，见 §4）。
  延伸若取：正例 189 → 193、q_str_empty 翻为通过——为延伸目标，不计入核心验收。
- 不碰：第 4 项（coerce、UseAfterMove）顺延；Bytes 打印/t18 底座登记；
  守卫内列表比较（不在本次候选池，仍按 G37 偏差节登记，fnlower 须先拆分）；
  =:= 混种 Bytes/int、Dual 短路位算术（顺延）；原子码全局重排（G37 已否决）；
  运行时原子名比较（G37 已否决，须底座原语）；no-cache 线（已全闭）；
  CB 64 段（#33837 DEF (lxxxiii) 在修）；sa 代码、插件源码。

## §4 修法候选（实现设计）

- 文件预算先行：call.rs 现 684 行，只剩 16 行——call 边界修法若超则先拆分
  再写（按 G37 拆 list_eq.rs 的先例，拆分本身零行为变化，拆前后 exam 对照
  一致）；retderive.rs 309 行有空间；atom_ord.rs 137 行、list_eq.rs 629 行、
  list_exact.rs 206 行、nest_ord.rs 403 行视需要微调；expr.rs（699 行）、
  print.rs（700 行）不动（除非延伸取了空表项，届时先拆分）；cons.rs（307 行）、
  coerce.rs（243 行）、fnlower.rs（670 行）、lib.rs（661 行）不动；
  cases.rs 注册 4 新正例；neg/EXPECTED.md 退役 2 条。
- 第 2 项候选 A1（主选）：调用点直通 caller 码。被调函数无模式原子时，
  调用点对原子实参传 caller 的全局码而非 other_atom_code=1；有 case 分派
  的被调函数保持 input 码表不动（分派键仍走 input_atom_code）。实现期先核：
  caller 码与 callee 输入表的映射关系、mk 类转发函数的识别（无模式原子 +
  无 case 分派）；先跑第一回归（neg_nest_ord_atom_direct 翻为通过 +
  e_mk_eq 两形算对）再落其他新例。
- 第 2 项候选 A2（备选）：返回 statik 贯通。被调函数返回携带原子 statik，
  list_elem_ord 的 statik 门据此放行。须 retderive/调用点配合，改动面比
  A1 大；A1 不通时再议。
- 第 2 项候选 A3（否决）：全局原子码按字母序重排（G37 候选 B 已否决，码被
  print、守卫、maps 键、coerce Atom↔I64 恒等映射多处消费，重排牵一发动全身）；
  运行时原子名比较（G37 候选 C 已否决，须底座原语）。
- 第 3 项候选 B1（主选）：定长异构内层按位渲染。内层列表长度固定且每位
  类型已知时，按位渲染返回 struct（tuple 式），不走 join；长度/类型未知
  时仍响亮拒 4012。先跑 t4 翻为通过再落真形例；边界由新增负例钉死
  （变长异构形仍拒，实施期定）。
- 第 3 项候选 B2（否决）：通用异构列表定型。语言级改动，超出本门范围；
  只有当 B1 证实不可行、且 muse 另裁时才可重议，本门不取。
- 第 1 项（延伸）候选 E（待裁）：esa 给空字面量标类型（有对照方取对照方
  类型；`[] == []` 无对照方时取 muse 裁定的默认类型）；或等底座推断。
  须 muse 先裁默认类型语义；expr.rs/print.rs 须先拆分（699/700 顶格）。
- 第 4 项修法方向（顺延，实施期再定）：coerce 给 coerce_list 配 copy loop；
  UseAfterMove 在第一次 cons 前把非字面量列表头 clone 进新临时数组
  （真 copy，不 alias）。

## §5 风险与待定

- 最大风险是 call 边界改动牵连 case 分派码表约定：input 码与全局码共用
  小整数空间，other 兜底是分派 catch-all 锚点；改错会静默算错（不是响亮拒，
  比 4012 恶劣）。防范：只动无模式原子 + 无 case 分派的被调函数路径；分派键
  路径原样不动；实现期以 BEAM 金标逐项核对，凡有一项 BEAM-vs-EXE 不一致即停、
  报 muse，不带病推进。
- 异构定型作用域蔓延风险：B1 一旦放开按位渲染，须防变长/嵌套异构形悄悄混入。
  防范：长度与每位类型须静态已知，否则响亮拒 4012；边界负例钉死。
- #33837 别名教训（本门不直接碰 cons，但凡动 copy 语义都适用）：任何新开数组
  必须自有、copy，不得别名他值。
- 长度口径铁规（G32 反例为戒）：秩表查不到、形推不出时响亮拒 4012，不传零、
  不猜、不取 Ty n/物理 len。
- call.rs 拆分风险：拆分本身须零行为变化——拆前后跑同一批 exam/neg 对照，
  数一致才继续加臂；拆分若带入行为变化，RESULT 偏差节如实记。
- 基线风险：G37 普查/横评未跑，emit-ok 基线（~104）为预期非实测；实现首步
  跑通 G37 普查确认基线，对不上即停、报 muse。G37 提交未落地，G38 实现须等
  G37 提交落地后再开工，不得在未提交工作树上叠加。
- 盒上重活：实现构建与全量跑须等盒安静；若 muse 另有占场安排，PLAN 报 muse
  后按 muse 的口径走。PLAN 汇报后若 muse 调整范围（例如只要 call 塌缩一项、
  或把空表项抬为核心、或把顺延项提前），以 muse 回复为准再动。
