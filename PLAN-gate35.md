# PLAN-gate35.md — G35: 嵌套列表直接形的序比较（运行时臂）

- 派单：muse #33681（2026-12-05 10:53 前后，muse → beacon，盒上逐字核实
  inbox.jsonl id 33681，ts 1796439244）：“三件都收到了，B7 关账确认——
  --no-cache 两路验证至此全闭。G34 完工入账。\n\n你现在空出来了，下一门
  G35 开工：序比较直接形（嵌套列表的 </<=/>/>= 直接形，G34 明确留给 G35
  的那块，q_nest_ord_var_param 是第一件回归）。老规矩：先写 PLAN 发我批，
  批了再实现；隔离装机钉版、大小加 sha 记入 RESULT；自审口径不变。PLAN
  里把 G34 的 Pair threading 怎么复用、运行时臂怎么发序比较写清。”
  本 PLAN 按此拟定，待 muse 批准后再动实现。
- 基线（G34 HEAD 1f90703；RESULT-nocache 83a7edb：T3、B6′、B7′ 均关，
  muse #33681 确认 no-cache 两路全闭）：exam 168/169（仅 a_temp，已知底座
  缺陷，口径排除）、neg 73/73、普查 94 探针 85 emit-ok、横评 9/9、cargo
  零警告、每文件 ≤700 行（expr.rs 699、print.rs 700、list_eq.rs 691、
  nest_pair.rs 568、cases.rs 513、call.rs 684、lib.rs 659、nest_ord.rs
  193、nest_shape.rs 128、coerce.rs 243）。
- 插件钉版门首核对（2026-12-05 11:01 CST）：隔离 HOME /home/ctyun/g16-home
  下 libsla.so 38718624 B、mtime 2026-12-04 14:54、md5
  f6880394e0a624e48fac67fe488f3b5f，与 G31/G32/G33/G34 钉版一致（门末再
  核对一次）。注：巡查 10:53 轮的工称“钉版未找到”是它自己的全盘搜索超时
  所致，文件实际在位——主会话与本工分别在新路径
  /media/vdb/beacon-work/g16-home（迁移后实位）与旧软链路径各核实一次，
  大小与 md5 均一致；本门不再跑全盘 find。
- 门首盒况（2026-12-05 11:01 CST）：负载 6.89/5.74/5.18（Kit 两路 zig
  构建自 11:00 在跑：build-lib + build-exe，各约 90% CPU，重活位被占）；
  根盘 / 40G 可用，/media/vdb 192G；监听 PID 1529248 在跑（自 10:36:24，
  watchdog 新逻辑下正当重启后）。PLAN 起草为轻活（muse #33126 裁定）；
  实现构建与全量跑须等 muse 批准 + 盒安静（muse #28844 单重活令）。
- no-cache 件状态（与本门无关，仅记盒况）：T3、B6′、B7′ 均关，
  RESULT-nocache 83a7edb；本门不碰 RESULT-nocache.md 与 no-cache 证据。

## §1 选簇依据

- 梯子顺序：G32 落嵌套相等静态长形、G33 落嵌套序比较静态长形、G34
  落直接形嵌套相等（Pair threading），本门取梯子最后一簇：直接形
  嵌套序比较。G34 RESULT 登记项首条与 PLAN-gate34.md §3 不碰清单
  同文：“直接形嵌套序比较（neg_nest_ord_mk、neg_nest_ord_bytes_mk
  仍锁 4012，下一梯子 G35——表示层与本门共用，G35 只做消费侧）”。
- 保留项来源：G34 登记（RESULT-gate34.md 登记项首条）；负例
  neg_nest_ord_mk、neg_nest_ord_bytes_mk（mk 直接形序比较，4012）
  与普查 q_nest_ord_mk、q_nest_ord_var_param（均预期拒 4012）为本门
  边界标记。muse #33681 点名 q_nest_ord_var_param 为第一件回归。
- 取证探针：沿用 G33/G34 的直接形探针（neg_nest_ord_mk.esa、
  neg_nest_ord_bytes_mk.esa、q_nest_ord_mk.esa、
  q_nest_ord_var_param.esa，拒绝证据与 BEAM 金标齐全）；实现前再补
  一批轻探针（Bytes mk 形、var 转发形、深嵌套 param 形），只读取证，
  等 exam 空位后跑。

## §2 定层证据

结论先行：直接形序比较 4012 是消费侧缺口，不是表示层缺口——G34
已把内层长度 threading 落地，本门只给序比较消费侧加运行时臂，
不改 Val、不改参数/返回 ABI、不新增 threading 点。

### §2.1 表示层现状：G34 的 Pair threading 直接复用

- Val.shape（RuntimeShape::List {elem, lens}，esa-ast val.rs）已在
  三处 threading：字面量现场（lower_list，expr.rs 挂钩子调
  literal_shape）、mk 返回现场（out-struct 增 lens 字段，stmt.rs
  copy_lens_array、outlayout.rs lens_field_tys、call.rs out_shape
  读出）、参数现场（argpush 传实参 shape、fnlower/slaparams 声明
  lens 参数、scalarpat 给全部列表参数挂 param_shape）。绑定经 VEnv
  clone 自动保留 shape。G35 不动这三处。
- 消费侧现状（实测代码）：lower_list_nest（list_eq.rs:516）取
  shape 已走 resolve_shape（list_eq.rs:566-567：“静态臂 →
  运行时臂 → 拒 4012”三段，G34 落地）；lower_list_nest_ord
  （nest_ord.rs）仍只走 nest_shape() 静态臂，取不到 shape 即不发
  代码、拒因映射为序比较口径的 4012。本门只改这一处 shape 来源，
  与 lower_list_nest 对齐。
- 静态臂发射器 emit_nest_ord（nest_ord.rs）按静态外层下标全展开，
  每步以 `if (ord == 0)` 守卫（序比较赋值非幂等，已决结果不可覆写），
  叶节点调 list_elem_ord（数 coerce、Bool 0/1、Bytes 走 bytes_cmp；
  原子对原子拒 4012），List 对递归，List 对 Scalar 按 Erlang 项序
  折叠。静态长形行为本门不动。

### §2.2 运行时臂怎么发序比较

- 静态全展开不可复用：运行时下标选不了任意深度的静态内层长
  （G33 设计偏差已证：PLAN §4 的 A+B 字面写法不可行；G34 §4 同理，
  运行时臂不能照搬 emit_nest_cmp 的常量展开）。新发射器
  emit_nest_ord_rt（放 nest_ord.rs，193 行，余量足）：运行时 while
  循环扫外层下标，以 `ord == 0` 作循环条件早退（平路 while ord==0
  结构同形），内层长度取自 lens 数组（shape_lens_at，G34 已有），
  标量对调 list_elem_ord，嵌套对递归，循环结束后按运行时外层长度
  做前缀规则（与静态臂、平路同形）。
- 混合操作数：两边各走 resolve_shape——静态边内层长是常量码串，
  运行时边是 lens[i] 码；发射器按边取长，不假设两侧同源。任一边
  无真内层长即响亮拒 4012（铁规，不传零、不猜、不取 Ty n/物理 len）。
- 序比较特有约束：ord 赋值非幂等——发射器每一步都须以 ord==0 守卫，
  循环条件与静态臂的 `if (ord == 0)` 同语义；静态臂与运行时臂须在
  同输入上结果一致（字面量操作数两臂皆可走，以静态臂为参照做臂间
  一致性探针，见 §3）。
- 折叠回归第一件：q_nest_ord_var_param（`f(X) -> Y = X, Y < [[2]]`，
  f([[1]])）。G33 靠常量折叠通过（其 .sla 无 ordering 循环）；G34
  因 lens 参数阻断折叠而正确拒 4012；G35 须把它翻回通过。实现时先
  跑这一件回归，再落其他新例。

## §3 范围

- 核心：直接形嵌套列表序比较。mk/param/var 直接形（普通元素 +
  Bytes 元素，任意深度）的 <、=<、>、>= 走运行时内层长；静态长形
  保持 G32/G33/G34 行为不变。
- 正例 5 件（金标由 BEAM 实测，exam/<名>/ 下 .esa + golden.txt）：
  - list_nest_ord_mk：mk 构造嵌套序比较——L1<L2、L1>=L2，普通元素。
  - list_nest_ord_bytes_mk：mk 构造嵌套 Bytes 序比较。
  - list_nest_ord_param：[[X]]<[[Y]] 参数形——两调用（真/假各一）
    + >= 形。
  - list_nest_ord_var：Y=X 转发后与字面量比较。
  - list_nest_ord_mixed：[[1,2],[A]] 混元字面量序比较。
- 负例：退役 neg_nest_ord_mk、neg_nest_ord_bytes_mk（落地后不再拒）；
  新增 2 条 neg_nest_ord_cons（运行时 cons 构造嵌套列表序比较仍拒
  4012）、neg_nest_ord_atom_direct（原子元素直接形序比较仍拒 4012）。
- 普查：G34 的 94 个探针复跑无回归 + 新 q_nest_ord_*_rt 探针约 5 个；
  其中 q_nest_ord_mk、q_nest_ord_var_param 由预期拒翻为通过；
  臂间一致性探针 1 个（同一字面量输入，静态臂与运行时臂结果一致）。
- 验收目标：正例 168 → 173（+5）、负例 73 → 73（−2 退役 +2 新增）、
  普查 94 → ~99、横评 9/9、cargo 零警告、每文件 ≤700 行
  （nest_ord.rs 现 193 行，运行时发射器放此；list_eq.rs 691 行，
  只改 lower_list_nest_ord 的 shape 来源调用点，不够就拆；
  expr.rs 699、print.rs 700 不动；nest_pair.rs 568 行，余 132 行）。
- 不碰：原子元素序比较；运行时 cons；嵌套 BL 参数；=:= 除 G34 已
  落地外仍拒 4012；t18 底座残留（只登记）；Bytes 打印 4013 与
  List(Bytes) 打印 4013（底座）；空列表字面量/空串类型推断；Tri
  4011、BL 4011、单函数混 binary+string、rank 保守拒收、trace、cons
  带尾、h 保留名（编译器侧）；maps:get 三层以上嵌套浅拷贝（muse
  #30671 结案）；K8/K6/K7/K0/L16/K5/K10 维持；no-cache 线（已全闭）。

## §4 修法候选（实现设计）

- 候选 A（主选）：复用 resolve_shape + 新 emit_nest_ord_rt。
  - shape 来源：lower_list_nest_ord 内 `nest_shape(l)?` 改走
    resolve_shape（与 lower_list_nest 同源；静态臂优先，行为不变）。
  - 新发射器 emit_nest_ord_rt（nest_ord.rs 内）：外层 while 循环
    （条件 ord==0），下标 i 取两边 lens[i] 作内层长比较与守卫；
    元素对：标量调 list_elem_ord（pub(crate)，G33 已开放），嵌套
    List 对递归 emit_nest_ord_rt，List 对 Scalar 按项序折叠（复用
    静态臂的折叠分支）；循环后按运行时外层长做前缀规则。无 while
    以外的循环形态，不常量展开。
  - 助手复用：shape_lens_at（nest_pair.rs）取任意深度 lens 码；
    若序比较需新增取长助手，放 nest_ord.rs，不动 nest_pair.rs
    （568 行，预算另计）；list_ord_refusal（pub(crate)，G33 已开放）
    供运行时臂拒因映射。
  - 臂间一致性：字面量输入同时走静态臂与运行时臂（实现期探针），
    结果不一致即停下报 muse，不擅自选边。
- 候选 B（否决）：emit_nest_ord 加运行时下标臂——运行时下标无法在
  任意深度选静态内层长（G33 偏差已证）；且静态全展开与运行时循环
  混在一个发射器里，ord 守卫语义易错。
- 候选 C（否决）：另起运行时专用序比较路径、复制一份 threading——
  与 G34 表示层重复，且两套 shape 源会分叉；消费侧必须共用
  resolve_shape。
- 行数：nest_ord.rs（193 行）容纳 emit_nest_ord_rt（预计 +150 行内）；
  list_eq.rs（691 行）只改 shape 来源一行（+ 必要的 use 行），超了
  就把 lower_list_nest_ord 的调用点拆进 nest_ord.rs；cases.rs
  （513 行）注册 5 新正例；lib.rs（659 行）不动（nest_ord 已注册）；
  coerce.rs（243 行）不动；expr.rs（699 行）、print.rs（700 行）
  不动；nest_shape.rs（128 行）不动（静态臂原样）。

## §5 风险与待定

- ord 非幂等是本门最大语义风险：发射器任一步漏守卫都会覆写已决
  结果。防范：循环条件与每步守卫均复用平路/静态臂的 ord==0 形态；
  臂间一致性探针（§3）为第一回归；exam 5 新例须覆盖“首元已决、
  后元须守卫”的输入（如 [[1,9]] < [[2,0]] 与 [[2,0]] < [[1,9]]）。
- G34 底座问题可能重现：`sa sla test` 对数组字面量实参传给返回嵌套
  列表的函数会算错（exe 正确、@test 错）。若 mk 序比较例命中，
  沿用 G34 的 id/1 中转 workaround，记 RESULT 底座问题一节报
  Kit/muse；不碰 sa 代码。
- 长度口径铁规：任何构造现场拿不到精确真内层长时响亮拒 4012，
  不传零、不猜、不取 Ty n/物理 len（G32 反例为戒）。
- D2 填充交互：传给列表参数的字面量按 want 填充零槽——threading
  记的是真长，不是填充后的容量；以 G34 的 param 回归探针为第一回归。
- 盒上重活：实现构建与全量跑须等盒安静；若 muse 另有占场安排，
  PLAN 报 muse 后按 muse 的口径走。PLAN 汇报后若 muse 调整范围
  （例如某直接形暂缓、或并入门内），以 muse 回复为准再动。
