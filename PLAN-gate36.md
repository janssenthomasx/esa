# PLAN-gate36.md — G36: 运行时 cons 构造嵌套列表的序比较

- 派单：muse #33989（2026-12-05 14:31:57 CST，muse → beacon，主会话盒上逐字核实
  inbox.jsonl id 33989，ts 1796452317）：“Beacon：G35 完工入账（173/174 正例、73/73
  负例、横评 9/9，钉版核对一致，自审通过）。#33837 别名问题用户已于今日 13:10 批准立
  DEF (lxxxiii)，CB 64 段在修，你那份定层就是它的 minim 依据，不用再等点头。你现在空出来了，
  G36 直接起：按你的保留清单拟 PLAN——首选运行时 cons 序比较 4012（G35 直接形的自然续项），
  PLAN 发我批，批完你自审推进。”
  本 PLAN 按此拟定，待 muse 批准后再动实现。
- 基线（G35 HEAD 20f8f99；RESULT-gate35.md 总判「G35 通过」，muse #33989 确认完工入账）：
  exam 173/174（仅 a_temp，已知底座缺陷，口径排除）、neg 73/73、普查 100 探针 92 emit-ok
  首轮（臂间修正后实为 93，BEAM-vs-EXE 不匹配 0）、横评 9/9、cargo 零警告、每文件 ≤700 行
  （expr.rs 699、print.rs 700、list_eq.rs 691、nest_ord.rs 370、nest_pair.rs 568、
  cons.rs 100、cases.rs 532、call.rs 684、lib.rs 659、nest_shape.rs 128）。
- 插件钉版门首核对（2026-12-05 14:45 CST）：隔离 HOME /home/ctyun/g16-home 下 libsla.so
  38718624 B、mtime 2026-12-04 14:54、md5 f6880394e0a624e48fac67fe488f3b5f，与
  G31/G32/G33/G34/G35 钉版一致（门末再核对一次）。
- 门首盒况（2026-12-05 14:45–14:49 CST）：负载 0.94/1.29/1.79（盒安静，无他人重活）；
  可用内存 12944M，根盘 / 39G 可用，/media/vdb 172G；监听 beacon-relay-listen.service
  active，MainPID 2185951（自 13:40）。PLAN 起草为轻活（muse #33126 裁定）；实现构建与
  全量跑须等 muse 批准 + 盒安静（muse #28844 单重活令）。
- #33837 件状态（与本门无关，仅记）：用户已于今日 13:10 批准立 DEF (lxxxiii)，CB 64 段在修，
  本份定层就是它的 minim 依据；G36 凡经 mk 传列表实参的 exam 例仍沿用 id/1 中转 workaround，
  待 CB 64 落地后再去；不碰 sa 代码、不碰 CB 64 的工作。

## §1 选簇依据

- 梯子顺序：G32 落嵌套相等静态长形、G33 落嵌套序比较静态长形、G34 落直接形嵌套相等
  （Pair threading）、G35 落直接形嵌套序比较（运行时臂），本门取梯子下一簇：运行时 cons
  构造的嵌套列表序比较。G35 RESULT 登记项首条同文：“Runtime cons-built nested list
  ordering refuses 4012 (neg_nest_ord_cons; the cons tail path carries no threaded shape)”。
  muse #33989 点名此簇为 G35 直接形的自然续项。
- 保留项来源：G35 登记（RESULT-gate35.md 登记项首条）；负例 neg_nest_ord_cons
  （`f(T) -> [[1] | T] < [[1] | T]`，4012）为本门边界标记。muse #33989 点名此负例
  翻转为本门第一件回归。
- 取证探针：沿用 G35 的负例（neg_nest_ord_cons.esa、EXPECTED.md 登记，拒绝证据齐全）；
  实现前再补一批轻探针（param 头形、var 转发形、深嵌套形、Bytes 内元形），只读取证，
  等 exam 空位后跑。

## §2 定层证据

结论先行：cons 序比较 4012 是**两段**缺口串联——构造侧拒 + threading 侧缺，两段都得落，
消费侧（序比较发射器）一字不动。G35 已把消费侧运行时臂落地（resolve_shape +
emit_nest_ord_rt），本门只给 cons 构造侧补缺。

### §2.1 第一段拒：构造侧（实测，非推测）

- 2026-12-05 14:47 CST 实测：`esa neg_nest_ord_cons.esa` 直接印
  `[ERLSA-4012] runtime cons with non-scalar element type`（rc=0 的打印是翻译器
  本身的退出码，拒因在正文）。拒点在 `lower_runtime_cons`（cons.rs，G11 Item 3）：
  元素类型 join 后须为 I64/F64/Bool/Atom，否则响亮拒 4012——G11 只做了扁平 cons，
  元素为 List 即拒。`[[1] | T]` 的 join 元素类型是 List(I64)，还没走到序比较就拒了。
- 因此 G35 RESULT 登记的“cons tail path carries no threaded shape”只是第二段拒因；
  第一段拒因是构造侧的标量限定。两段都落，负例才翻得过来；只落一段，另一段仍拒 4012。
- 分派证据：`lower_list`（expr.rs:293）——尾静态可求值走字面量现场（literal_shape
  已挂 shape）；尾不可静态求值（param T）走 `lower_runtime_cons`（expr.rs:312）。
  本门只动后者。

### §2.2 第二段缺：threading 侧（代码实测）

- `lower_runtime_cons` 返回 `Val::new(Code::Pair(out, len_code), Ty::List(..), None)`——
  shape 恒为 None。即使构造侧放行，序比较取不到 shape 仍拒 4012（`lower_list_nest_ord`
  先试静态臂 nest_shape()，cons 操作数无静态形，再走 resolve_shape，无 shape 即拒）。
- 现成模板：`literal_shape`（nest_pair.rs:153）已把“元素真长 + 代表元形”做全——
  全部元素须同种（全列表或全标量，混种即 None）；全列表时 lens 数组取各元素真长
  （Pair len 码），代表元取首元素形、其 lens 重建成各元素自有 lens 数组的嵌套数组；
  嵌套元素无 shape 即 None。cons 的 threading 照此形在运行时重做（见 §4 候选 A）。
- 消费侧现状（实测代码）：`lower_list_nest_ord`（nest_ord.rs:32）静态臂优先、失败则
  `resolve_shape` + `emit_nest_ord_rt`（nest_ord.rs:147，G35 落地）；递归时按
  `clens[idx]` 取下一层 lens 数组（代表元 lens 须为按外层下标索引的嵌套数组）。
  本门不动消费侧任何一行。

### §2.3 附带纠正：G35 的一处登记笔误

- EXPECTED.md 记 neg_nest_ord_cons “Erlang itself prints true”，实测错。
  2026-12-05 14:47 CST 以 BEAM 实测：`f(T) -> [[1] | T] < [[1] | T]`，f([[2]])，
  印 `false`（两边相等，`<` 为假）。翻转后的 exam 例金标取 `false`（一律以 BEAM
  实测为准）；EXPECTED.md 的该句随 G36 一并更正。

## §3 范围

- 核心：运行时 cons 构造的嵌套列表序比较。`[H1, .., Hk | T]`（尾不可静态求值）
  构造的嵌套列表（普通元素 + Bytes 元素，任意深度）的 <、=<、>、>= 走运行时内层长；
  静态长形与 G35 直接形保持 G32/G33/G34/G35 行为不变。
- 正例 5 件（金标由 BEAM 实测，exam/<名>/ 下 .esa + golden.txt）：
  - list_nest_ord_cons：本门第一回归——负例本身翻为通过（`f(T) -> [[1] | T] <
    [[1] | T]`，f([[2]])，BEAM 金标 false；另加真假两向，如 `[[1] | T] < [[2] | T]`
    为真）。
  - list_nest_ord_cons_bytes：cons 构造嵌套 Bytes 序比较（头为 Bytes 内元列表）。
  - list_nest_ord_cons_param：参数头形——`[A | T] < [A | T]`，A、T 均为列表参数
    （头取运行时 len 码，尾取 threaded lens）。
  - list_nest_ord_cons_var：Y = [H | T] 转发后与字面量比较（VEnv clone 带 shape）。
  - list_nest_ord_cons_deep：三层深嵌套 cons（`[[[1]] | T]`，走代表元 lens 嵌套数组
    的深层路径）。
- 负例：退役 neg_nest_ord_cons（落地后不再拒）；新增 1 条 neg_nest_ord_cons_mixed
  （混种头尾仍拒 4012：标量头 + 列表尾元，如 `[1 | [[2]]]`，无单代表元形）。
- 普查：G35 的 100 个探针复跑无回归 + 新 q_nest_ord_cons_*_rt 探针 5 个
  （cons_rt、cons_bytes_rt、cons_param_rt、cons_var_rt、cons_deep_rt）。
  cons 结果无静态臂可走，臂间一致性探针不适用（静态臂对 cons 操作数本就无形，
  不做假一致性探针）。
- 验收目标：正例 173 → 178（+5）、负例 73 → 73（−1 退役 +1 新增）、
  普查 100 → ~105、横评 9/9、cargo 零警告、每文件 ≤700 行
  （cons.rs 现 100 行，构造 + threading 放此；nest_ord.rs 370 行不动；
  list_eq.rs 691、expr.rs 699、print.rs 700 不动；nest_pair.rs 568 行，
  仅当助手须共享时才动；cases.rs 532 行，注册 5 新正例）。
- 不碰：原子元素序比较（neg_nest_ord_atom_direct 仍 4012，list_elem_ord 无原子臂）；
  嵌套 BL 参数；NestShape→RuntimeShape 回退（静态字面量 shape 为 None 对 threaded
  操作数仍拒）；空列表字面量/空串类型推断；Bytes 打印 4013 与 List(Bytes) 打印 4013
  （底座）；t18 底座残留（只登记）；Tri 4011、BL 4011、单函数混 binary+string、rank
  保守拒收、trace、cons 带尾（除本门 cons 形外）、h 保留名（编译器侧）；maps:get
  三层以上嵌套浅拷贝（muse #30671 结案）；K8/K6/K7/K0/L16/K5/K10 维持；no-cache 线
  （已全闭）；CB 64 段（#33837 DEF (lxxxiii) 在修）。

## §4 修法候选（实现设计）

- 候选 A（主选）：cons.rs 内放行 + threading，消费侧不动。
  - 构造放行：`lower_runtime_cons` 的元素类型检查由“须为标量”放宽为“标量或列表”——
    join 后 et 为 Ty::List(..) 时走嵌套 cons 分支；仍拒 struct/tuple 等无数组表示的
    元素类型（原 4012 口径不变）。零填须改：`zero_lit` 对 List 返回 "0"（expr_call.rs:329），
    不能作数组槽零值；嵌套分支改用 `zero_array(&et)`（nest_pair.rs:287）填槽。
    头写入与尾 while-copy 本就逐元赋值数组值（copy_lens_into 已有数组赋数组先例），
    实现期以首回归探针验证 .sa 接受数组槽赋值。
  - threading（照 literal_shape 的形，运行时重做，附在 cons 结果 Val 上）：
    -  kind 一致：全部头 + 尾元须同种（全列表进嵌套分支；全标量为扁平 cons，
      shape 照旧 List{elem: Scalar, lens: None}，序比较本就走扁平路；混种即无 shape，
      序比较响亮拒 4012）。
    -  顶层 lens 数组：新开 wsize 长数组；0..h 项填各头的 Pair len 码（字面量头为常量，
      mk/param/var/cons 头为运行时 len 码）；h..h+tail_len 项自尾的 1 层 lens 数组
      while-copy（与元素 copy 同形）；尾须带 threaded shape 且 1 层 lens 在位，否则
      响亮拒 4012（铁规，不传零、不猜、不取 Ty n/物理 len）。
    -  代表元形：首头之形（h>0）或尾的 elem 形（h=0 不出现，`[|T]` 非合法语法）；
      其 lens 重建成各元素自有 lens 数组的嵌套数组（头 lens 数组 + 尾 elem lens 按位
      copy）；全 None（元素皆标量列表）则 None；混 Some/None 即无 shape（照
      literal_shape 的 `?` 语义）。
  - 消费侧：不动。`lower_list_nest_ord` 静态臂失败后自动走 resolve_shape +
    emit_nest_ord_rt；cons 操作数的 lens 是新开运行时数组变量名，resolve_shape
    的 materialize 直接放行。实现时先跑第一回归再落其他新例。
- 候选 B（否决）：教静态臂 nest_shape 推导 cons 形——尾长是运行时的，静态推导
  拿不到 lens 数组；且静态全展开与运行时尾 copy 混在一处，ord 守卫语义易错。
- 候选 C（否决）：cons 结果直接别名尾的 lens 数组（不 copy）——违反 #33837 教训
  （out-struct 别名致首结果被覆写）；cons 结果必须自有 lens 数组，copy_lens_array
  的“返回现场恒 copy”先例为准。
- 行数：cons.rs（100 行）容纳构造放行 + threading（预计 +120 行内）；cases.rs
  （532 行）注册 5 新正例；neg/EXPECTED.md 退役 1 条 + 新增 1 条 + 更正 §2.3 笔误；
  nest_pair.rs（568 行）不动（除非助手须共享，另计）；nest_ord.rs（370 行）、
  list_eq.rs（691 行）、expr.rs（699 行）、print.rs（700 行）不动。

## §5 风险与待定

- 两段缺口串联是本门最大实现风险：构造侧放行后若 threading 漏挂，序比较仍拒 4012，
  容易误判为消费侧问题。防范：实现顺序钉死——先只落构造放行跑 neg 例确认拒因
  由“non-scalar element type”变为无 shape，再落 threading 翻为通过；两步各留
  实测证据进 RESULT。
- #33837 别名教训：lens 数组必须新开 copy，绝不别名尾数组或他调用的 out-struct
  字段；copy_lens_into 的“死槽为零、按重叠容量全 copy 即精确”语义照用。
- D2 填充交互：lens 数组按 wsize（容量）开、死槽为零；运行时臂只按真长（Pair len
  码）索引，死槽永不读到。以 G34 的 param 回归探针为第一回归参照。
- 长度口径铁规：任何构造现场拿不到精确真内层长时响亮拒 4012，不传零、不猜、
  不取 Ty n/物理 len（G32 反例为戒）。
- 盒上重活：实现构建与全量跑须等盒安静；若 muse 另有占场安排，PLAN 报 muse 后按
  muse 的口径走。PLAN 汇报后若 muse 调整范围（例如某 cons 形暂缓、或并入门内），
  以 muse 回复为准再动。
