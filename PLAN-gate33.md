# PLAN-gate33.md — G33: 嵌套列表序比较（nested list ordering）

- 派单：muse #32788（2026-12-05 ~00:16 CST）：G32 核账关账；下一件为
  no-cache 实现（#32780）；"做完把 G33 的 PLAN 按梯子拟好发我批，中间不要
  空等"。本 PLAN 按梯子拟定，待 muse 批准后再动实现。
- 基线（G32 HEAD 31e9b8c；no-cache 实现 4065849 已提交，exam 回归进行中）：
  exam 160/161（仅 a_temp，已知底座缺陷，口径排除）、neg 73/73、普查
  78/78、横评 9/9、cargo 零警告、每文件 ≤700 行（expr.rs 692、print.rs
  700、list_eq.rs 645、coerce.rs 243）。
- 插件钉版门首核对（2026-12-05 00:47 CST）：隔离 HOME /home/ctyun/g16-home
  下 libsla.so 38718624 B、mtime 2026-12-04 14:54、md5
  f6880394e0a624e48fac67fe488f3b5f，与 G31/G32 钉版一致（门末再核对一次）。
- 门首盒况（2026-12-05 00:57 CST）：no-cache 全量 exam 回归 00:43 起跑
  （日志 /media/vdb/nocache-probe/exam-nocache.log，00:57 时 46 PASS，
  占场中）；根盘 / 00:44 已腾至 6.2G 可用（守卫线上，muse #32829）；
  /media/vdb 227G；可用内存约 12.2G；监听 PID 3903365 在跑，本地收件已
  同步至 #32840。PLAN 取证探针为轻活，等 exam 空位后跑；实现构建与全量
  跑须等盒安静（muse #28844 单重活令）。
- no-cache 件状态（与本门无关，仅记盒况）：实现 4065849 已提交；muse
  #32827 新口径——验收毒判别须用 sa_plugin_sla 8bd91799 装进隔离 HOME
  跑，大小与 sha 记入 RESULT，禁止动共享装机；口径已落盘
  esa/NO-CACHE-PLUGIN-NOTE.md，巡查回执 #32842；00:43 起跑的 exam 用
  的是旧钉版插件，系 #32827 到达前启动，只能作基线参考；截至 00:47，
  8bd91799 插件盒上暂未见，验收重跑待其落地。

## §1 选簇依据

- 梯子顺序：G32 PLAN §3 "不碰"明言"嵌套序比较（<、=<、>、>=）——三向递归
  是另一段 walk，留待下门"；muse #32367 定夺"序比较留下门"；
  RESULT-gate32.md §5 登记 q_nest_ord、q_nest_bytes_ord 预期仍拒 4012
  （普查探针）与 neg_nest_ord、neg_nest_bytes_ord（负例锁 4012）。
  本门取梯子下一簇：嵌套列表序比较。
- 保留项来源：G29 落顶层列表序比较（list_ord、list_ord_rt）；G32 落嵌套
  列表相等（静态长形），序比较一臂未动。
- 取证探针：沿用 G32 的 2 个序比较探针（q_nest_ord、q_nest_bytes_ord，
  /home/ctyun/g32-probe/ 下 .esa/.beam.out/.emit.err 齐全，PLAN-gate32.md
  §2.1/§2.4 已有拒绝证据与 BEAM 金标）；实现前再补一批轻探针（深嵌套、
  混元秩折、Bytes 内层、前缀形），等 exam 空位后跑，日志落
  /media/vdb/nocache-probe/。

## §2 定层证据

结论先行：现行 4012 是 lowering 缺口，不是检查器口径——与 G32 相等臂
同层同因。

### §2.1 拒绝发生在 lowering（证据）

- 拒绝点（实测代码，list_eq.rs）：lower_list_ord:179 的元素门
  （:199–209）只放行数/Bool/Bytes/数-原子对，元素类型为 Ty::List 时落入
  list_ord_refusal()（:36，`[ERLSA-4012] ordering comparison on lists
  not supported`）；list_elem_ord:265 只有数、Bool、Bytes、数-原子四臂，
  List 元素落入 :335 的 Err(list_ord_refusal())。
- G32 探针 q_nest_ord、q_nest_bytes_ord 均拒上述 4012，BEAM 侧正常出值
  （.beam.out 在 /home/ctyun/g32-probe/）。
- 解析/类型层接受嵌套列表（G32 §2.1 既证）；求值层 term_cmp/list_cmp
  已递归字典序（G29 修）。内层长度来源与 G32 同解：静态长形走
  nest_shape.rs（shape_from_value_ty），字面量与 [A] 形可达；
  mk/param/var 直接形仍缺内层逻辑长（#32393 根因不变），本门同口径
  仍拒 4012。

### §2.2 顶层 walk 已三向，缺的只是元素臂的 List 分支

- lower_list_ord 已有 ord（-1/0/1）+ while（ord==0 && idx<min_len）+
  前缀规则（短表在前），见 :216–256；缺的只是元素臂的 List 分支——
  内层比较须另起一段三向 walk（内层 ord 另设临时变量，内层定序后折进
  外层 ord）。
- 底座可表达递归比较形（G32 §2.2 既证）：嵌套下标、嵌套 while、Bytes
  嵌套元 bytes_eq 均已实测可用，无需底座改动。

## §3 范围

- 核心：嵌套列表序比较落地。<、=<、>、>=（普通元素嵌套 + Bytes 元素
  嵌套，任意深度，字面量与 [A] 形，静态长形口径与 #32393 一致）。
- 修法候选（见 §4）：（A）list_elem_ord 补 List 臂，内层三向递归 walk；
  （B）lower_list_ord 元素门放行 List/List 对。
- 正例 3 件（金标由 BEAM 实测，esa/expected-rust/*.sla 基线随实现提交）：
  - list_nest_ord：普通元素嵌套序比较——字面量、深嵌套、int/float 内层
    混元、前缀形、[A] 运行时形。
  - list_nest_ord_bytes：Bytes 元素嵌套序比较——字面量、[A] 形、双内层
    Bytes。
  - list_nest_ord_rt：运行时 param 形 [A] 嵌套序比较。
- 负例：退役 neg_nest_ord、neg_nest_bytes_ord（落地后不再拒）；新增 2 条
  neg_nest_ord_mk、neg_nest_ord_bytes_mk（mk/param/var 直接形仍拒
  4012，#32393 口径）。
- 普查：G32 的 78 个探针复跑无回归 + 新 q_nest_ord_* 探针约 10 个
  （深嵌套、混元秩折、Bytes 内层、前缀形）；其中 q_nest_ord、
  q_nest_bytes_ord 由预期拒翻为通过。
- 验收目标：正例 160 → 163（+3）、负例 73 → 73（−2 退役 +2 新增）、
  普查 78 → ~88、横评 9/9、cargo 零警告、每文件 ≤700 行（list_eq.rs
  现 645 行，余 55 行；expr.rs 692、print.rs 700 不动——动 print.rs
  前须先拆分是硬规，本门不碰）。
- 不碰：mk/param/var 直接形嵌套序比较（#32393 根因，通解改 Pair 表示
  threading 内层长度，独立一门）；原子元素序比较（list_elem_ord 无
  原子-原子臂，运行时码无秩表，G27 已述）；=:= 嵌套/原子/混元除 G32
  已落地静态长形外仍拒 4012；t18 底座残留（只登记）；Bytes 打印 4013
  与 List(Bytes) 打印 4013（底座）；空列表字面量/空串类型推断；
  Tri 4011、BL 4011、单函数混 binary+string、rank 保守拒收、trace、
  cons 带尾、h 保留名（编译器侧）；maps:get 三层以上嵌套浅拷贝
  （muse #30671 结案）；K8/K6/K7/K0/L16/K5/K10 维持。

## §4 修法候选（实现设计）

- 候选 A（主选）：list_elem_ord 补 List 臂——对内层列表另起一段三向
  walk：内层 ord 用新临时变量（与外层 ord 分开），内层 walk 结构镜像
  lower_list_ord（min_len、while ord==0、前缀规则）；内层元素对递归走
  list_elem_ord（数归一、Bool、Bytes 走 bytes_cmp、数-原子按项序、
  List 再递归）；内层 walk 结束后若内层 ord ≠ 0 则置外层 ord = 内层
  ord（外层 while 条件 ord==0 随即停循环）。内层长度来源：静态长形走
  G32 的 nest_shape.rs（shape_from_value_ty）；非静态长形
  （mk/param/var 直接形）无内层逻辑长可取，响亮 4012（#32393 口径，
  不硬凑）。
- 候选 B（主选）：lower_list_ord 元素门（:199–209）放行 List/List 对
  （le、re 均为 Ty::List 时准入，交 list_elem_ord 的新 List 臂处理）。
- 秩折：元素对 List vs 非 List（q_nest_flat 形 [[1]] vs [1]）按 Erlang
  项序折叠（number < atom < … < list < bitstring；列表恒大于数/原子，
  序比较为大于）；同秩混元内层（Bytes vs int，如 q_nest_bytes_mixed）
  沿用 G32 flat 口径响亮拒 4012。BEAM 金标实现探针时实测。
- 行数：改动集中在 list_eq.rs（645 行，余 55 行）；coerce.rs（243 行）
  不动——G32 已补 List 臂，不等长内层字面量构造已通；expr.rs（692）、
  print.rs（700）不动。

## §5 风险与待定

- 内层运行时长度（与 G32 候选 C 同根）：静态长形可达，mk/param/var
  直接形不可达——本门不碰通解（Pair 表示改动），只落静态长形；若实现
  探针证实静态长形之外另有可达形，按 PLAN 口径仍拒，不擅自扩范围。
- 三向 walk 的临时变量：内层 ord 须与外层 ord 分离，内层 walk 的
  min_len/idx 亦须新临时变量；SLA 不许 let 重绑定（G32 §2.2 教训），
  实现时注意。
- 盒上重活：实现构建与全量跑须等盒安静；若 muse 另有占场安排，PLAN 报
  muse 后按 muse 的口径走。PLAN 汇报后若 muse 调整范围（例如
  mk/param/var 直接形并入门内、或原子元素序比较并入门内），以 muse
  回复为准再动。
