# PLAN-gate32.md — G32: 嵌套列表相等（nested list equality）

- 派单：muse #32315，2026-12-04 18:54:16 CST（重发——17:15 首发被中继吞了，
  muse 致歉；主题嵌套列表相等，PLAN 先行：把现行 4012 拒绝定层——检查器口径
  还是 lowering 缺口；普通元素嵌套与 Bytes 元素嵌套分别取证、分别给修法候选；
  第二步按 PLAN 实现；验收四数照旧；插件钉版 87b451bc 门首门末各验一次；
  t18 残留只登记不归你）。
- 基线（G31 HEAD b812430）：exam 157/158（仅 a_temp，已知底座缺陷，口径排除）、
  neg 71/71、普查 53/53、横评 9/9、cargo 零警告、每文件 ≤700 行（expr.rs 692、
  print.rs 700、list_eq.rs 487、cases.rs 464）。
- 插件钉版门首核对（19:02 CST）：隔离 HOME /home/ctyun/g16-home 下 libsla.so
  38718624 B、mtime 2026-12-04 14:54、md5 f6880394e0a624e48fac67fe488f3b5f、
  sha256 308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1，
  与 G31 新钉版一致（门末再核对一次）。
- 巡查首工（18:53 轮）被超时掐断，仅发确认回执 #32316（已落地）、做前期调查，
  未写 PLAN；本 PLAN 由主会话续接工写。
- 门首盒况（19:00–19:02 CST）：minisplice sa build-exe（PID 2684968，RSS 约 9G）
  19:00 在跑、可用内存仅 3567M；19:02 已退出，盒静（负载 2.87/4.93/4.12，
  可用内存 12791M，无重活）。PLAN 取证探针为轻活（emit 约 10ms/个 + 2 个手写
  .sla 各 1 次 build-exe），盒静后跑；实现构建与全量跑须等盒安静
  （muse #28844 单重活令），跑前发占场通知、跑前回 muse 进程已起。

## §1 选簇依据

- 派单即范围：muse #32315 点名嵌套列表相等。
- 保留项来源：G28 偏差登记（RESULT-gate28.md §3.1）与 G31 §5——嵌套列表元素
  比较仍拒 4012；G31 新负例 neg_list_eq_bytes_nested 把嵌套 Bytes 列表 ==
  锁为 4012；列表 =:= 嵌套/原子/混元仍拒 4012（G30 RESULT §5）。
- 取证探针（/home/ctyun/g32-probe/，2026-12-04 19:11–19:15，插件 87b451bc；
  日志 /home/ctyun/g32-probe.log）：20 个 .esa 探针 + 2 个手写 .sla 底座探针。
  全部 BEAM 金标已取（见 §2）。

## §2 定层证据

结论先行：现行 4012 是 lowering 缺口，不是检查器口径——解析/类型/求值三层
均接受嵌套列表，拒绝只发生在 esa-emit 的 lowering 内（list_eq.rs 的元素臂
缺 List 分支）。另有一处 4011 在字面量构造层（coerce 缺 List 臂），属同门
第二缺口，见 §2.3。

### §2.1 拒绝发生在 lowering（证据）

- 20 个 .esa 探针全部 EMIT rc=2：17 个
  `[ERLSA-4012] equality comparison on lists not supported`
  （list_eq.rs list_refusal() 原文），2 个序比较探针
  `[ERLSA-4012] ordering comparison on lists not supported`
  （list_ord_refusal() 原文），1 个 4011（q_nest_two，见 §2.3）。
  BEAM 侧全部正常出值（true/false 如预期）。
  拒绝点：expr.rs:515–520 把 Pair/Slice 操作数分派进
  lower_list_comparison（list_eq.rs:49）；lower_list_eq:122 调
  list_elem_cmp:434、lower_list_exact:339 调 list_elem_exact:397、
  lower_list_ord:172 的元素门调 list_elem_ord:258——四处元素臂均只有
  数/原子/Bool/Bytes 分支，元素类型为 Ty::List 时无臂可走，落入
  Err(list_refusal())。
- 解析/类型层接受嵌套列表：G19 正例 list_nested（`[[1, 2], [3, 4]]` 字面量）
  正常发射为 SLA 嵌套数组字面量 `let t1 = [[1, 2], [3, 4]];`；
  类型层 Ty::List(Ty::List(I64)) 可表示（type_of_value 递归 join，
  join_types 的 List 臂取元素 join + n 取 max）。
- 求值层已递归：esa-ast/value.rs ev_eq:56、ev_exact:78 对 List 递归逐元比较；
  esa-eval/maps.rs term_cmp:16、list_cmp:72 对嵌套列表递归字典序（G29 已修
  为字典序）。trace/求值侧无缺口。

### §2.2 底座可表达递归比较形（证据）

手写 .sla 直测（新插件 87b451bc，隔离 HOME）：
- s_nest_idx：嵌套下标 `a[0][1]`、嵌套 while 循环逐元比较 `a[i][j] == b[i][j]`——
  SLA-TEST rc=0、BUILD-EXE rc=0、EXE rc=0 输出 idx-ok / true。
- s_nest_bytes：`bytes_eq(&a[0][0], &c[0][0])`（Bytes 嵌套元取址比较）——
  SLA-TEST rc=0、BUILD-EXE rc=0、EXE rc=0 输出 eq0-ok / eq1-ok。
- 结论：递归 lowering 需要的 SLA 形（嵌套下标、嵌套 while、Bytes 嵌套元
  bytes_eq）底座均支持，无需底座改动。（初版两次失败均为我方手写失误：
  if 语句缺 `;`、SLA 不许 let 重绑定、漏 SA_PLUGIN_DEV=1；与底座无关。）

### §2.3 第二缺口：不等长内层字面量构造拒 4011（证据）

- q_nest_two（`[[1,2],[3]] == [[1,2],[3]]`）与裸字面量探针 q_bare_lit
  （`[[1,2],[3]]` 无比较）均拒 `[ERLSA-4011] cannot coerce List(I64, 1) to
  List(I64, 2)`——拒绝在比较之前，发生在字面量构造层。
- 根因：ty.rs join_types:69 的 List 臂对内层取 n=max（List(I64,1) 与
  List(I64,2) join 得 List(I64,2)，成功）；随后 expr.rs:390–391
  list_elem_codes 把每个外层元素 coerce 到 join 后的元素类型
  List(I64,2)，而 coerce.rs coerce:8–55 除数/原子臂外要求类型全等，
  List(I64,1) → List(I64,2) 无臂可走，报 4011。
- 等长内层字面量不受影响（G19 list_nested `[[1,2],[3,4]]` 正常）。
  运行时形（参数构造的嵌套列表）不受影响——q_nest_rt（`[[A]] == [[B]]`）
  拒在比较层 4012，不在构造层。

### §2.4 分别取证：普通元素嵌套 vs Bytes 元素嵌套

- 普通元素嵌套（==）：q_nest_lit_eq/ne/len、q_nest_two（4011，见 §2.3）、
  q_nest_rt、q_nest_deep、q_nest_mixed_num（`[[1]] == [[1.0]]`，BEAM true）、
  q_nest_flat（`[[1]] == [1]`，BEAM false）、q_nest_atom、q_nest_bool——
  除 q_nest_two 外全部 4012（lowering）；BEAM 金标如预期。
- Bytes 元素嵌套（==）：q_nest_bytes_lit/ne/rt/two/flat/mixed——
  全部 4012（lowering）；BEAM 金标如预期。
- =:=：q_nest_exact、q_nest_bytes_exact——4012（list_elem_exact 缺 List 臂）。
- 序比较：q_nest_ord、q_nest_bytes_ord——4012 ordering（lower_list_ord 元素门）。

## §3 范围

- 核心：嵌套列表相等落地。== 与 /=（普通元素嵌套 + Bytes 元素嵌套，
  任意深度，字面量与运行时形）；=:= 与 =/= 同理（与 == 共用递归形，
  经 list_elem_exact 走精确元比较）。
- 修法候选（见 §4）：（A）list_eq.rs 元素臂递归；（B）coerce.rs 补 List 臂。
- 正例 3 件（金标由 BEAM 实测，esa/expected-rust/*.sla 基线随实现提交）：
  - list_nest_eq：普通元素嵌套 ==、/=——字面量等长/不等长内层、双内层、
    运行时 param 形、三重嵌套、int/float 内层混元（== 归一）。
  - list_nest_eq_bytes：Bytes 元素嵌套 ==、/=——字面量、运行时 param 形、
    双内层 Bytes。
  - list_nest_exact：=:=、=/= 嵌套——普通元素与 Bytes 元素各一形。
- 负例：退役 neg_list_eq_bytes_nested（其形 `[[[<<"a">>]] == [[<<"a">>]]`
  落地后不再拒——内层 List vs Bytes 按项序折 false，见 §4；不再锁 4012）；
  新增 2 条 neg_nest_ord、neg_nest_bytes_ord（嵌套序比较仍拒 4012，见下）。
- 普查：G31 的 53 个探针复跑无回归 + 20 个新 q_nest_* 探针（§2.4 全数；
  其中 q_nest_ord、q_nest_bytes_ord 预期仍拒 4012，q_nest_bytes_mixed
  预期仍拒 4012——内层 Bytes vs int 混元，沿用 q_list_eq_bytes_mixed 口径）。
- 验收目标：正例 158 → 161（+3）、负例 71 → 72（−1 退役 +2 新增）、
  普查 53 → 73（53 基线 + 20 新探针）、横评 9/9、cargo 零警告、每文件 ≤700 行。
- 不碰：嵌套序比较（<、=<、>、>=）——三向递归是另一段 walk，留待下门；
  t18 底座残留（只登记，muse #32315）；Bytes 打印 4013 与 List(Bytes) 打印
  4013（底座）；空列表字面量/空串类型推断；Tri 4011、BL 4011、单函数混
  binary+string、rank 保守拒收、trace、cons 带尾、h 保留名（编译器侧）；
  maps:get 三层以上嵌套浅拷贝（muse #30671 结案）；K8/K6/K7/K0/L16/K5/K10 维持。

## §4 修法候选（实现设计）

- 候选 A（主选，普通 + Bytes 嵌套 ==、/=、=:=、=/=）：list_eq.rs 三处元素臂
  补 List 分支，递归比较内层列表——外层长度检查 + while 循环内对
  `arr[i]` 内层列表递归走同一比较（内层再套 while；s_nest_idx/s_nest_bytes
  已证底座支持该形）。内层元素对仍走现有元臂（数归一、原子比码、Bool、
  Bytes 走 bytes_eq 的精确形），故任意深度与两类元素共用一套递归。
  元素对 List vs 非 List（q_nest_flat、q_nest_bytes_flat 形）按项序折叠
  （列表恒大于数/原子/…，== 为 false、/= 为 true），与 lower_list_comparison
  的列表对非列表臂一致；同秩混元内层（Bytes vs int，如 q_nest_bytes_mixed）
  沿用 flat 口径响亮拒 4012。
- 候选 B（主选，§2.3 的 4011）：coerce.rs coerce 补 List 臂——
  List(ea,_) → List(eb,_) 当元素类型可 coerce 时接受（递归），忽略容量 n；
  与已确立的语义一致（Ty 的 n 是静态容量/max，运行时长度另由 len 表达式承载，
  见 list_eq.rs 首注）。list_elem_codes 不动。
- 候选 C（待实现时探明）：内层运行时长度的来源——递归比较需内层列表的
  len 表达式。字面量与 [A] 形内层长度静态已知；一般运行时形（mk 返嵌套列表）
  的内层 len 须在 lowering 内可得。实现时先探：SLA 有无数组长度原语；
  若无，则在嵌套列表构造处随附内层长度（Pair 表示内 threading）。
  若（A）+（B）+（C）证实一般运行时形不可达，则只先落字面量/静态长形，
  运行时形仍拒 4012——该转向须先报 muse 定夺，不擅自缩范围。
- 行数：改动集中在 list_eq.rs（487 行）与 coerce.rs（66 行）；
  expr.rs（692）、print.rs（700）不动——动 print.rs 前须先拆分是硬规，
  本门不碰。

## §5 风险与待定

- 内层运行时长度（§4 候选 C）是本门最大实现风险；PLAN 阶段只定方向，
  实现探针若证伪则按 §4 末段报 muse。
- q_nest_two 的 4011 与比较 4012 是两处独立拒绝，修法各走一处（B 修构造、
  A 修比较）；验收时两者须同时翻绿，缺一不可。
- 盒上重活未停：实现构建与全量跑须等盒安静；若 muse 另有占场安排，PLAN 报
  muse 后按 muse 的口径走。PLAN 汇报后若 muse 调整范围（例如 =:= 暂缓、
  或序比较并入门内），以 muse 回复为准再动。
