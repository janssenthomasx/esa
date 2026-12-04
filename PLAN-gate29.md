# PLAN-gate29.md — G29: 列表序比较 (<, =<, >, >=) 字典序

- 派单：muse #31536，2026-12-04 10:07:16 CST（G28 入账 + G29 开工；
  「照旧先 PLAN——从 esa 普查剩余簇里挑下一簇，范围若要转向先报我
  确认」「自审口径不变」）。
- 基线（G28 HEAD 68ee26b）：exam 150/151（仅 a_temp，已知底座缺陷，
  口径排除）、neg 65/65、普查 35/35、横评 9/9、cargo 零警告、
  每文件 ≤700 行（expr.rs 恰 700、print.rs 700、lib.rs 655、
  list_eq.rs 194、cases.rs 424，位于 esa/crates/esa-runner/src/）。
- 插件钉版门首核对：38301496 B、mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与 muse #28097 一致（2026-12-04 10:15 CST 核）；隔离 HOME
  /home/ctyun/g16-home。
- 巡查首工（10:07 轮）只做只读核查后被 300 秒超时掐断，PLAN 未写；
  本 PLAN 由主会话续接工写。
- 门首盒况：xiaohuoche sci-clean sa build-exe 在跑（PID 885693，
  10:19 起）；可用内存约 10587M、负载约 2/3/4。PLAN 为轻活；
  实现与全量跑须等盒安静（muse #28844 单重活令）。

## §1 选簇依据（门序路线，muse #26524）

- 缺口清单顺序的下一个未清簇是 **list 序比较 4012**。G28 普查探针
  q_list_ord（`[1, 2] < [1, 3]`）按预期拒 4012（esa emit rc=2、
  ERLSA-4012），探针原文注「Erlang lexicographic list order is
  a later gate」——即本门。
- 是 G28 的直接延续：同一分派点（expr.rs 约 524 行 →
  list_eq::lower_list_comparison）、同一元比较 machinery、同一
  while 循环发射形（G28 t15.sla 已证）。
- 不转向：本簇即缺口清单顺序下一项，无需另行请示方向；PLAN 报
  muse 后按 G28 先例等范围确认再开工实现。
- 不碰：列表上的 `=:=` / `=/=` 4012、嵌套列表元素比较 4012、Bytes
  元素列表比较（底座）、Bytes 打印 4013 与 List(Bytes) 打印 4013
  （底座项，Kit 排队补 bytes_to_str）、Tri 无守卫转发 4011、BL
  收 int 4011、变量转发 BL 参 list 类型取 List(I64,1)、case 判别
  式为 Dual 变量未显式拒（sa 编译期兜底）、单函数混
  binary+string 调用点（需语言层裁定）、trace 只见已求值调用点、
  rank 完备检查保守拒收（q_d7）；h 保留名属编译器侧
  （muse #29861），不归 esa；maps:get 三层以上嵌套浅拷贝按 muse
  #30671 登记不修结案；K8/K6/K7/K0/L16/K5/K10 维持。

## §2 范围

- 核心：`<`、`=<`、`>`、`>=` 在**两操作数均为列表**时实现 Erlang
  字典序：逐元按项序比较，首个不同元定胜负；一为另一前缀时短
  者小；等长且全等则相等（故 `<`/`>` 为 false、`=<`/`>=` 为
  true）。
- 元三向比较：数 coerce 到同型后比（复用 G28 coerce 路径与标量
  臂语义）；Bool 按 false < true；Bytes 走 bytes_cmp（G21 已证，
  发射前先核对其返回约定）；**原子元响亮拒 4012（登记）**：
  原子码按首次出现顺序编码、非字母序（G27 已证），运行时列表元
  只有码、没有码→rank 表，字母序排原子须运行时 rank 表，超出
  本门范围；按 G26 outlayout 保守口径宁拒不错发。嵌套列表 /
  元组 / 结构 / Dual 作元亦响亮拒 4012（登记，与 G28 边界一致）。
- 列表 vs 非列表按 Erlang 项序折常数（number < atom < ref <
  fun < port < pid < tuple < map < nil < list < bitstring）：列表
  大于数/原子/元组/map/nil、小于 bitstring；与 G28 的列表 vs
  非列表等值折叠同款。
- 空列表：`[]` 与 `[]` 相等；`[]` 与非空列表按前缀规则 `[] < [x]`
  为 true。**先探针**：G28 偏差 #2——SLA 推不出空数组字面量类型
  （`[] == []` 行已删）。序比较探针带 `[]` 字面量若撞同一类型
  错，归入同一后续项（空列表字面量类型推断），从正例中删行，
  不绕路。
- 退役：neg/ 中无锁定列表序比较拒 4012 的负例（已查，无
  neg_list_ord），故本门无退役。**新增负例**（均锁 4012）：
  neg_list_ord_atom（原子元列表序比较）、
  neg_list_ord_nested（嵌套列表元序比较）、neg_list_exact
  （列表上 `=:=`；先核对是否已有负例覆盖，未覆盖才加）。

## §3 设计

- 落点：list_eq.rs 的 lower_list_comparison 内加序比较分派：
  两 Pair 且 op 为 `<|=<|>|>=` 时进新建 lower_list_ord；其余
  不变。**expr.rs 不动**：其约 524 行分派已把全部列表操作数比较
  路由到 lower_list_comparison（已读核实）。万一实现须动
  expr.rs，先拆 expr.rs 再动（expr.rs 恰 700 行，硬上限）。
  print.rs 不动（恰 700 行，本门无打印改动）。
- list_eq.rs 194 行 → 预估约 350 行，仍 ≤700 行。
- 发射（lower_list_ord，语句级 Writer 写法，与 lower_list_eq
  同款；先在 /home/ctyun/g29-probe/ 做 t 系列探针验证 while 形
  与 bytes_cmp 返回约定）：
  - 设三向结果 `ord`（i64，-1/0/1）与下标 `i`；`while ord == 0
    && i < min(len_l, len_r)` 逐元三向比，首个不同元定 ord；
    循环耗尽短表后若 ord 仍 0，ord 取 len_l 与 len_r 之差的符号；
    最终按 op 取 `ord < 0` / `ord <= 0` / `ord > 0` / `ord >= 0`。
  - 元三向 helper：数 coerce 后比；Bool 按 0/1 比；Bytes 走
    bytes_cmp；原子 / 嵌套列表 / 元组 / 结构 / Dual 元在发射
    前响亮拒 4012（静态可判时编译期拒；运行时才见的元类型以
    保守拒收兜底，不误发射）。
- 位置注意：while 循环是语句级写入 w，与 lower_list_eq 同款；
  实施时核查 lowering 点的语句上下文（main 体 / 函数体），
  位置不安全时宁可响亮拒，不误发射（与 G26 保守口径同理）。

## §4 正例与验证

- 正例 `list_ord`：静态列表——四算子全覆盖；等列表；前缀短/长；
  首元不同；后元不同；int / float / bool 元；空表与非空表
  （§2 探针结论为准）；golden 以 BEAM 实测为准。
- 正例 `list_ord_rt`：运行时列表——函数返回值 / `++` 拼接结果 /
  列表参数在 main 内比较；另含列表 vs 非列表折常数行
  （`[1] > 5` 为 true、`[1] < 5` 为 false、`[1] < <<"a">>` 为
  true，按项序，golden 以 BEAM 为准）。
- 验证：全量 exam（期望 152/153，仅 a_temp）、neg 65+新增数
  （neg_list_ord_atom / neg_list_ord_nested / neg_list_exact，
  各锁 4012）、普查（g28-run.sh 改编为 g29-run.sh：G28 的 35 项
  无回归 + 新 q_list_ord_* 探针：静态/运行时/前缀/等长/列表
  vs 非列表/原子拒/嵌套拒/空表推断）、横评 9/9、cargo 零警告、
  每文件 ≤700 行；盒安静时才跑全量（muse #28844 单重活令）。

## §5 交付

- 本 PLAN 提交 + 报 muse（服务端 id；范围为缺口清单顺序下一
  项，不转向，等确认后开工实现）。
- 实现提交 → RESULT-gate29.md 提交 → 完工汇报报 muse（服务端 id）。
