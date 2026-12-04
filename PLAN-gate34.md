# PLAN-gate34.md — G34: 嵌套列表直接形的 Pair 表示 threading（相等臂）

- 派单：muse #33120（2026-12-05 04:11:54 CST）：G33 验收通过（自审 PASS 入账）；"T3/B6/B7 补跑完后你若空出，先拟 G34 的 PLAN 给我批（范围从 esa 剩余面里挑，口径同 G33）"。muse #33126（04:16）/#33127（04:17）裁定：T3 关账、B6/B7 等 Kit 的 sci 宿主修复（D4 之后）；"G34 PLAN 是轻活，现在就拟，不必等重活空出；实现开跑才受单重活令约束"。本 PLAN 按此拟定，待 muse 批准后再动实现。
- 基线（G33 HEAD 577c0ae；RESULT-nocache e7cc99f：T3 已关，B6/B7 留证等 Kit）：
  exam 163/164（仅 a_temp，已知底座缺陷，口径排除）、neg 72/72、普查
  89/89、横评 9/9、cargo 零警告、每文件 ≤700 行（expr.rs 692、print.rs
  700、list_eq.rs 651、lib.rs 658、nest_shape.rs 128、nest_ord.rs 193、
  coerce.rs 243、cases.rs 493）。
- 插件钉版门首核对（2026-12-05 04:26 CST）：隔离 HOME /home/ctyun/g16-home
  下 libsla.so 38718624 B、mtime 2026-12-04 14:54、md5
  f6880394e0a624e48fac67fe488f3b5f，与 G31/G32/G33 钉版一致（门末再核对一次）。
- 门首盒况（2026-12-05 04:26 CST）：负载 10.15/6.15/4.05（他路重活在跑：
  ctyun sci-jsonbench zig build、sa_plugin_sla-53c 构建），可用内存 8804M；
  根盘 / 4.0G 可用（守卫线上）；/media/vdb 218G；监听 PID 300247 在跑
  （自 04:01:39）。PLAN 起草为轻活；实现构建与全量跑须等盒安静
  （muse #28844 单重活令；muse #33126：实现开跑才受约束）。
- no-cache 件状态（与本门无关，仅记盒况）：T3 已关（daf2dbf9 重建插件，
  证据 t3-daf2dbf9.txt）；B6/B7 留失败证据，等 Kit 的 sci route.zig
  修复（D4 之后、F/G 之前），muse #33127 已通知修好再补跑；RESULT-nocache
  e7cc99f；本门不碰 RESULT-nocache.md、隔离 HOME /home/ctyun/nocache-plhome-esa
  与 no-cache 证据。

## §1 选簇依据

- 梯子顺序：G32 落嵌套相等静态长形、G33 落嵌套序比较静态长形，两门
  RESULT 的登记项首位均为"一般运行时嵌套列表（mk/param/var 直接形）
  仍拒 4012，通解改 Pair 表示 threading 内层长度，独立一门"
  （muse #32393 定夺；G32 反例 f(X,Y) -> [[X]] == [[Y]] 锁定）。
  本门取梯子下一簇：直接形的 Pair threading。
- 保留项来源：G32 登记（RESULT-gate32.md §90）与 G33 登记
  （RESULT-gate33.md 登记项首条）同文；负例 neg_nest_param（相等
  param 形，4012）与普查 q_nest_mk、q_nest_var_param、
  q_nest_mixed_static_runtime（均预期拒 4012）为本门边界标记。
- 取证探针：沿用 G32/G33 的直接形探针（neg_nest_param.esa、
  q_nest_mk.esa、q_nest_var_param.esa、q_nest_mixed_static_runtime.esa，
  拒绝证据与 BEAM 金标齐全）；实现前再补一批轻探针（Bytes mk 形、
  var 转发形、深嵌套 param 形），只读取证，等 exam 空位后跑。

## §2 定层证据

结论先行：直接形 4012 是表示层缺口（Pair 不带内层长度），不是
检查器口径——与 G32/G33 静态长形同根（内层逻辑长不可达），但
可达性缺在表示层而非 lowering。

### §2.1 拒绝点与根因（实测代码）

- 拒绝点：nest_shape.rs 的 nest_shape() 只认直接数组字面量
  （strip_array_literal 成功且 len_s 能解析为数）；param/var/mk
  操作数是路径/临时量代码，纵有 statik 也不认（注释明言
  "muse #32393: those forms stay refused"）。lower_list_nest
  （list_eq.rs:512）取不到 shape 即拒 4012（`let sl = nest_shape(l)?`）。
- 根因（G32 §90 反例）：Ty n 与物理 len 均非内层逻辑长。
  f(X,Y) -> [[X]] == [[Y]]，f([1],[1,0]) 与 f([1,2],[1,2])：
  trace join 取 max n，X 的 Ty n 变 2；以内层 Ty n 作长度则首
  调用得 2==2、元素 1==1、占位 0==0 → true，BEAM 为 false。
  物理 len 是外层数组的分配长（coerce 零填充），同样不是
  内层逻辑长。宁拒勿错。
- 表示层现状（实测代码）：
  - Val = {code, ty, statik}（esa-ast val.rs:44）；Code::Pair(arr, len)
    只带外层数组与外层长（val.rs:10-16）；Ty::List(elem, n) 的 n
    是 join 后的容量/最大值（ty.rs join_types 取 max）。Val 除
    val.rs 内无直接结构体字面量构造（grep 全仓），加字段不涟漪。
  - 字面量构造（expr.rs lower_list:293）：Code::Pair(arr, n)，
    内层长度无处可记——[[X]] 的内层长就是 X 的 Pair len 码，
    构造现场有，Val 上无。
  - 参数传递（argpush.rs:120-134）：列表参数以 (arr, len) 两
    个 SLA 实参传递；被调方声明 `<nm>: [T; N], <nm>_len: i64`
    （fnlower.rs:124）。嵌套列表参数的内层长无对应的实参。
  - 返回（outlayout.rs:243-297）：列表返回走 out-struct {vals, n}
    （out_scheme "list"）；as_list_pair（lists.rs:20）只读出
    (vals, n)。嵌套列表返回的内层长无对应的结构字段。
  - 绑定：VEnv 存 Val（clone），Val 上有的东西绑定自动保留
    ——var 形不需额外工作，只要 Val 携长。

### §2.2 通解形状：Pair 表示内 threading 内层长度

- 在嵌套列表构造处随附内层长度（G32 PLAN §2 既定方向）：
  字面量现场取各 List 元素的 len 码；mk 返回现场取返回值的
  内层长；参数现场取实参的内层长；三处均以运行时码（临时量/
  参数/结构字段）承载，不取 Ty n、不取物理 len。
- 消费侧：nest_shape 增运行时臂——操作数 Val 自带内层长时
  直接取用（静态臂不动，优先静态）；lower_list_nest 与
  lower_list_nest_ord 共用同一运行时 shape 源（本门只接相等臂，
  序比较臂下一梯子）。

## §3 范围

- 核心：Pair 表示 threading 落地 + 直接形嵌套列表相等。
  mk/param/var 直接形（普通元素 + Bytes 元素，任意深度）的
  ==、/=、=:=、=/= 走运行时内层长；静态长形保持 G32/G33 行为不变。
- 修法候选（见 §4）：（A）Val 增 shape 字段（主选）；（B）Code::Pair
  扩三元组（否决）；（C）Translator 侧并行表（否决）。
- 正例 5 件（金标由 BEAM 实测）：
  - list_nest_eq_mk：mk 构造嵌套相等——L1==L2、L1/=L2，普通元素。
  - list_nest_eq_bytes_mk：mk 构造嵌套 Bytes 相等。
  - list_nest_eq_param：[[X]]==[[Y]] 参数形——G32 反例两调用
    （f([1],[1,0]) false、f([1,2],[1,2]) true）+ =:= 形。
  - list_nest_eq_var：Y=X 转发后与字面量比较。
  - list_nest_eq_mixed：[[1,2],[A]] 混元字面量相等。
- 负例：退役 neg_nest_param（落地后不再拒）；新增 2 条
  neg_nest_eq_cons（运行时 cons 构造嵌套列表仍拒 4012）、
  neg_nest_eq_atom_direct（原子元素直接形仍拒 4012）。
- 普查：G33 的 89 个探针复跑无回归 + 新 q_nest_eq_* 探针约 5 个；
  其中 q_nest_mk、q_nest_var_param、q_nest_mixed_static_runtime
  由预期拒翻为通过。
- 验收目标：正例 163 → 168（+5）、负例 72 → 73（−1 退役 +2 新增）、
  普查 89 → ~94、横评 9/9、cargo 零警告、每文件 ≤700 行
  （expr.rs 现 692 行——lower_list 动前须先拆或只挂钩子，见 §4；
  list_eq.rs 651 行，余 49 行；print.rs 700 不动）。
- 不碰：直接形嵌套序比较（neg_nest_ord_mk、neg_nest_ord_bytes_mk
  仍锁 4012，下一梯子 G35——表示层与本门共用，G35 只做消费侧）；
  原子元素序比较；=:= 嵌套/原子/混元除本门落地外仍拒 4012；
  t18 底座残留（只登记）；Bytes 打印 4013 与 List(Bytes) 打印 4013
  （底座）；空列表字面量/空串类型推断；Tri 4011、BL 4011、单函数
  混 binary+string、rank 保守拒收、trace、cons 带尾、h 保留名
  （编译器侧）；maps:get 三层以上嵌套浅拷贝（muse #30671 结案）；
  K8/K6/K7/K0/L16/K5/K10 维持；no-cache 线（T3 已关，B6/B7 等 Kit）。

## §4 修法候选（实现设计）

- 候选 A（主选）：Val 增 shape 字段——esa-ast val.rs 的 Val 加
  `shape: Option<RuntimeShape>`（RuntimeShape 与 NestShape 同形，
  List 节点的 len 为运行时码 String 而非 usize；常量以十进制码
  串表示，静态臂可复用）；Val::new 置 None，现有调用点不动
  （全仓 198 处 Val::new 均不改）；构造现场置值，绑定 clone 保留，
  比较现场读取。RuntimeShape 类型放 esa-ast（Val 所在 crate），
  nest_shape.rs 的静态 NestShape 不动。
- 候选 B（否决）：Code::Pair 扩为三元组（arr, len, lens）——Code
  在各处被穷举匹配（pair()/as_str() 及数十处 match），新变体
  涟漪过大；且内层长是按嵌套层递归的树，不是一维数组。
- 候选 C（否决）：Translator 侧并行表（Val 身份 → 内层长）——
  Val 经 VEnv clone、跨调用/返回传递，身份追踪脆弱，宁拒勿错
  的口径下不可接受。
- 三处 threading（均以运行时码承载，不取 Ty n、不取物理 len）：
  - 字面量（lower_list，expr.rs:293）：元素 Ty 为 List 时取其
    Pair len 码为内层长；标量元素记 Scalar；深层嵌套取元素的
    shape 递归。expr.rs 现 692 行——只在 lower_list 内挂一行
    钩子调新模块（新模块 nest_pair.rs，仿 G33 nest_ord.rs 的
    拆分先例），不动 lower_list 本体；若钩子放不下，先把
    lower_list 移出 expr.rs 再写。
  - 返回（mk 形）：out-struct {vals, n} 增内层长字段（由返回 Ty
    的嵌套深度导出）；返回现场写入，as_list_pair 读出并挂到
    调用方 Val 的 shape 上。先探针确认 out-struct 的构造点
    （返回现场、零值、as_list_pair 三处是否同构）再写码。
  - 参数（var 形）：嵌套列表参数增内层长实参（由参数 Ty 的嵌套
    深度导出，如 `<nm>_lens: [i64; K]`）；argpush 传递实参 Val
    的 shape，无 shape 的实参响亮拒 4012（不传零占位）；被调方
    fnlower 声明并挂到参数 Val 的 shape 上。
  - 绑定：VEnv clone Val，shape 自动保留，无额外工作。
  - cons：lower_runtime_cons 仍拒非标量元素类型（嵌套 cons
    仍拒 4012，负例锁定）；不碰。
- 消费侧：nest_shape 增运行时臂——Val.shape 有值时直接取用
  （静态臂优先，行为不变）；lower_list_nest（list_eq.rs:512）
  的 shape 来源改走"静态臂 → 运行时臂 → 拒 4012"三段。注意
  emit_nest_cmp 是按静态 shape 全展开的（`跳过 k >= rlen`），
  运行时臂不能照搬：内层长度比较与下标守卫须发运行时码比较
  （外层已是运行时码比较 `let res = (len_l == len_r)`，内层
  同理），下标越界用运行时守卫（仿平路 while ord==0 的早退
  结构），不以常量展开。
- 行数：新模块 nest_pair.rs（表示 + 三处 threading 助手）；
  nest_shape.rs（128 行）增运行时臂；list_eq.rs（651 行，余 49
  行）只改 shape 来源与运行时发射臂，不够就拆；expr.rs（692 行）
  只挂钩子；lib.rs（658 行）加 mod 行；cases.rs（493 行）注册
  5 新正例；coerce.rs（243 行）不动；print.rs（700 行）不动。

## §5 风险与待定

- 表示层改动是 esa 线至今最大的一次（Val 结构 + 参数/返回 ABI）：
  若实现中发现参数/返回的 threading 需 tracer 改动（目前判断
  不需——内外均由 Ty 嵌套深度导出），或 out-struct 字段改动
  涟漪出 emit crate，立即停下报 muse 裁定，不擅自扩范围。
- 长度口径铁规：任何构造现场拿不到精确真内层长时响亮拒 4012，
  不传零、不猜、不取 Ty n/物理 len（G32 反例为戒）。
- D2 填充交互：传给列表参数的字面量按 want 填充零槽——threading
  记的是真长（元素 len 码/字面量计数），不是填充后的容量；
  实现时以 G32 反例探针（f([1],[1,0])）为第一回归。
- 盒上重活：实现构建与全量跑须等盒安静；若 muse 另有占场安排，
  PLAN 报 muse 后按 muse 的口径走。PLAN 汇报后若 muse 调整范围
  （例如序比较并入门内、或某直接形暂缓），以 muse 回复为准再动。
