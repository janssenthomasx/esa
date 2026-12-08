# PLAN-gate50.md — G50: 空 map `#{}` + 打印 `{}` 折叠字面量 + record 字段比较 @test 失配 + q_dual 定层

派单：muse #40961（2026-12-08 12:50:56 CST，ts 1796705456）。“G50
这样开：你先出 PLAN 再实施，照 G49 的格式。范围从 G49 收尾后的 esa
现状盘点：① 普查 136 之后还有哪些未覆盖面；② q_dual 两枚 PANIC
501/503 的定层（是 esa 发射问题还是 SA 运行时语义缺口，给 minim 与
证据，定层即可、先不修）；③ (cxli) 三枚（a_temp、dual_float_ret、
dual_atom_ret）仍按名排除、等主会话的精确样本复验，不进 G50。PLAN 里
按簇列范围、验收数与风险，落盘后报我批。”收悉 #40965 已发（ts
1796705605）。首个 PLAN 工（巡查 12:51 轮派，c25b60f1）被执行超时打
断、PLAN 未写；主会话派续接工 2bd1e69c 接手：门首核对已做（12:58 盒
上实测，HEAD 6ce6079、钉版未变），D/M/L/N 四组定层探针全部新鲜实测，
本 PLAN 为唯一报批件。本 PLAN 只起草报批，不实施、不动代码。

基线：G49 已闭门（自审 PASS，完工汇报 #40943；muse #40945 核账 PASS）：
HEAD 6ce6079，RESULT-gate49.md 379 行 md5 4b5bb31e…，钉版 md5
f6880394e0a624e48fac67fe488f3b5f 未变。定层用 G49 release 二进制
esa/target/release/esa（15,688,672 B）。PLAN 实施前须先复核钉版未变
（见 §5 第一步）。

## §1 选簇依据与定层总结论

范围按 muse #40961 三点。定层结论：三簇取（A + A2 + B），一簇只定层
不修（C：q_dual），另有三项核实后不立项（见 §1.4）。A/A2/B 同属“空
字面量与静态折叠的发射路径缺口”，C 为定层结论。

### 簇 A — 空 map `#{}` 发 `vals: []`（取；G49 PLAN §1.4 登记项，现验证为真缺口）

- 形：空 map `#{}` 作变量、maps:put 底座、比较/打印操作数，sa 类型
  检查拒收（与 G48/G49 的 `[]` 同型错）。
- M1 m_map_empty（md5 `594e8202`）：`M = #{}`，印 M、印
  maps:size(M)==0。emit rc=0；.sla 含
  `MapOut_MapPair_I64_I64_0 { vals: [], n: 0}`（@test 第 27 行）；
  sa-test rc=1 / build-exe rc=1 `Type Check Error: failed to verify
  types: Cannot infer empty array literal type`。BEAM：`#{}` / true。
  **真实缺口。**
- M2 m_map_empty_put（md5 `eb605dd8`）：`maps:put(a, 1, #{})` 后
  get/size。emit rc=0；sa-test/build-exe rc=1，同型错。BEAM：
  true/true。**同根因。**
- M3 m_map_empty_put_bad（md5 `00b2e0c3`，对照）：`maps:put(a, 1.5,
  #{})`。emit rc=2 `[ERLSA-4012] maps:put key/value type does not
  match the map's key/value type`。**G14 注释所述行为已验证：错对型
  put 响亮拒收，非缺口。**
- 根因（读码确认）：maps_ops.rs:90（G14 C9），空 map 发
  `format!("{} {{ vals: [], n: 0}}", mapout)`；pair struct 恒为
  (I64, I64)（maps.rs:137 map_pair_struct，字段恒为 `k`/`v`）。
- 修复形已验证：手改 .sla 的 `vals: []` →
  `vals: [MapPair_I64_I64 { k: 0, v: 0}; 0]`（M1-rep2，md5
  `6ec1f5c2`；M2-rep2，md5 `b21f3432`）：sa-test rc=0、build-exe
  rc=0、exe rc=0。注意第一版手改 `[MapPair_I64_I64; 0]`（类型名作值）
  是错的：`UndefinedVariable: identifier MapPair_I64_I64 is not defined
  in this scope`——repeat 形须用结构体值字面量，不是类型名。
- 修法：maps_ops.rs:90 空 map 时发 repeat 形
  `[MapPair_I64_I64 { k: 0, v: 0 }; 0]`（pair struct 取现行 mapout
  对应的 struct 名，不硬编码 I64/I64 之外）；非空 map 不动。

### 簇 A2 — 打印折叠字面量含 `{}` 被 println 吃掉（取；新发现，M1-rep2 暴露）

- 形：静态折叠出的打印字面量含 `{}` 精确序列时，sa println 把它当
  格式占位符吃掉（连同其后字符），exe 输出与 BEAM 金标不符——静默
  错印，非响亮拒。
- M1-rep2（vals 修复已验形，见簇 A）：sa-test rc=0、build-exe rc=0、
  exe rc=0 但第一行印 `#` 而非 BEAM 的 `#{}`。M1.sla 的 main 为
  `println("#{}")`——折叠出的字面量 `"#{}"` 被 sa 的 println 当格式
  串处理，`{}` 被当占位符吃掉。
- m_print_braces.sla（手写 .sla 直测，md5 `4f5e207b`，PATH 已补
  `/tools/zig`）：`println("#{}")` → `#`；`println("{{}}")` → `{`；
  `println("#{a => []}")` → `#{a => []}`（无 `{}` 精确序列，不受影
  响）；`println("{}")` → 空行。**`{}` 精确序列即被吃，`{a => []}`
  不受影响。**
- m_braces2.sla：`a{{b}}c` → `a{{b}}c`、`}}` → `}}`、`{{` → `{{`、
  `x}}y` → `x}}y`、`x{{y` → `x{{y`（均原样）；唯 `{{}}` → `{`。
- m_braces3.sla：`"#{{}}"` → `#{`；`"#{{}", 1` → `#{1`；`"x{{}}y"`
  → `x{`（`y` 亦被吃）。**`{{`/`}}` 转义不往返：`#{{}}` 应得
  `#{}`，实得 `#{`；故“转义花括号”不是修法。**
- E2 m_fmt_literal_braces（md5 `ec3fc6f9`，esa 层）：
  `io:format("x{}y~n", [])`。emit rc=0；.sla 第 10 行
  `println("x{}y")`；sa-test rc=0、build-exe rc=0、exe rc=0 印 `x`
  （`{}y` 全被吃）；BEAM 印 `x{}y`。**格式串字面 `{}` 同病。**
- E3 m_str_braces_s（md5 `b44413f2`，esa 层）：
  `io:format("~s~n", ["a{}b"])`。emit rc=0；.sla 第 10 行
  `println("a{}b")`；exe 印 `a`（`{}b` 全被吃）；BEAM 印 `a{}b`。
  **~s 折叠串同病。**
- E4 m_map_nonempty_print（md5 `78d8ad56`，对照）：`#{a => 1}` 打印
  全链 rc=0，exe `#{a => 1}`/true 与 BEAM 一致——缺口只在含 `{}`
  精确序列的折叠字面量。
- 修复形已验证（m_braces4.sla，md5 `0de70e0e`）：`println("{}",
  "#{}")` → `#{}`；`println("X{}Y", "ab")` → `XabY`；`println("{}",
  42)` → `42`。**占位符代入的实参原样印出、不再二次解析——占位符
  路由是可行修法。**
- 根因（读码确认）：print.rs lower_print_stmt（:183）：格式串字面
  `{`/`}` 原样透传（`'{' => out_fmt.push("{")`）；render_print_arg
  的静态值经 render_static 原样拼进 fmt（map `#{}`、tuple
  `{…}`、~s esc 串只转 `\` 与 `"`）；动态标量（I64/F64/Bool）才走
  `{}` 占位符 + code。最终 `println("<fmt>", codes…)` 把字面 `{}` 当
  占位符。
- 修法：print.rs 内，字面文本含 `{`/`}` 时不直拼进 fmt，改走 `{}`
  占位符 + 该字面量作字符串实参（m_braces4 已验形）；覆盖三处：
  （a）render_static 的折叠值（map `#{}`、含 `{}` 的 tuple/串）；
  （b）lower_print_stmt 格式串字面 `{`/`}`；
  （c）~s 静态串 esc 路径。动态 `{}` 占位符（I64/F64/Bool 实参）不
  动。**不碰 sa 侧 println；若实施中发现需 sa 侧改动或新运行时
  helper，即停报（见 §7）。**

### 簇 B — record 字段比较 @test 失配（取；新发现）

- 形：record 字段比较在 @test 断言里恒折叠为字面量 `false`，sa-test
  PANIC 101；exe 打印正确——@test 与 main 折叠不一致。
- N3 m_rec_str_cmp（md5 `83b77168`）：`-record(person, {name =
  "Ann", age = 0})`，`P = #person{}`，比较 `P#person.name == "Ann"`
  / `== "Bob"`。emit rc=0；.sla @test 第 29–30 行
  `if false != true { panic(101); };` / `if false != false
  { panic(102); };`；sa-test rc=1 PANIC 101；build-exe rc=0；exe
  true/false == BEAM。**record 字段比较在 @test 里恒为 false，连
  字符串字段亦然。**
- L1' m_lit_f64_rec2（md5 `8dfcfdc9`）：显式 `#r{fs = []}`，
  `-record(r, {fs = []})`，比较 `R#r.fs == []` / `== [1.0]`。emit
  rc=0；.sla 中 record 字段存为 `Rec_r { f0: 1, f1: Bytes}`（`[]` 经
  records.rs lower_record_field 作空 char list 真空地转 Bytes("")，
  从未进 sla_literal 的 List 臂）；sa-test rc=1 PANIC 101（同形
  @test 失配）；exe rc=0，true/false == BEAM。
- 对照（皆绿）：N1 m_var_empty（md5 `c489f718`）：纯变量 `Xs = []`
  比较 `== []` / `== [1.0]`，@test 为 `if t17 != true` /
  `if t23 != false`（lowered 比较式，非字面量），sa-test rc=0，
  exe true/false == BEAM。N2 m_str_empty_cmp（md5 `5c1bebd8`）：
  变量 `S = ""` 比较 `== []` / `== ""`，sa-test rc=0，exe
  true/true == BEAM。**纯变量与字符串变量无问题，缺口只在 record
  字段访问。**
- 根因（已定位到路径，未完全钉死机制）：@test 断言生成
  （testassert.rs:58 test_print_arg：`self.ev.ev(node, …)` 求静态值，
  再 `lower_expr` 求 lowered 码，`assert_value` 发
  `if <码> != <静态值> { panic }`）与 main 的静态折叠不一致：main
  的 println 正确折叠为 true/false，@test 的 lower_expr 把
  `R#rec.field == <字面量>` 恒折叠为字面量 `false`。record 经 parser
  脱糖为 tuple + element/2 调用（records.rs:1-6 注释），字段存为
  `Rec_<name>` 结构（f0 = tag，f1.. 按定义序）；
  `lower_record_field`（records.rs:153）把 char list 字段存为 Bytes。
- 修法：record 字段访问的 lowering（records.rs element/2 结构臂 +
  testassert.rs 断言路径复核），使 @test 的 lowered 码与静态值一致；
  **tripwire：若修复需动 Rec_* 结构方案或 trace，即停报（见 §7）。**

### 簇 C — q_dual 两枚 PANIC 501/503 定层（只定层，不修；muse #40961 ②）

- 形：q_dual_arith_atom（exe 117 PANIC 501）、q_dual_orelse（exe
  119 PANIC 503），G49 普查口径沿用至今。本门给 minim 与证据，定层
  即可、先不修。
- D1 m_dual_atom_min（md5 `aaedf551`，新鲜）：f(X) when
  is_float/is_atom；main 印 f(1.5)==1.5、f(foo)==foo、f(foo)+1==2.5。
  emit rc=0；.sla 第 32 行 `if!t3.is_float { panic(501);};`；sa-test
  rc=0；build-exe rc=0；exe rc=117、输出 true/true、err
  `PANIC: code=501`。BEAM：rc=1，第三行 badarith
  （`{erlang,'+',[foo,1]...}`），前两行 true/true。**与
  q_dual_arith_atom 逐项一致。**
- D2 m_dual_float_min（首版对照，形状有误）：只调 f(1.5) 未调
  f(foo)，trace 未把 f 定为 Dual，emit rc=2 `[ERLSA-4011] cannot
  coerce Atom to F64`，无 .sla；BEAM true。**证据作废，勿引用。**
- D2' m_dual_float_min2（md5 `3531eebf`，修正形，新鲜）：同时调
  f(1.5) 与 f(foo)，算术走 float 路。emit rc=0；.sla 第 32 行同形守卫
  `panic(501)`；sa-test rc=0；build-exe rc=0；exe rc=0，true/true/true
  == BEAM。**对照全绿。**
- D3 m_dual_orelse_min（md5 `1270a74b`，新鲜）：false orelse
  (f(foo)+1==2.5)。emit rc=0；.sla 守卫 501/502/503（@test 504/505）；
  sa-test rc=0；build-exe rc=0；exe rc=119、输出 true/true/true、err
  `PANIC: code=503`。BEAM：rc=1，第四行 badarith，前三行
  true/true/true。**与 q_dual_orelse 逐项一致。**
- 发射点：`esa/crates/esa-emit/src/slice_mat.rs:651`，函数
  `dual_arith_operand`（G27 B），注释原文明示设计：Dual 返回三元组
  作算术操作数时发语句级 float 形守卫
  `if!t.is_float { panic(p);};`，panic 码按 `self.panic()` 惯例取；
  随后取 `.f` 槽作 F64。panic 码为逐站计数器（`lib.rs:202` 起始
  `panic_n: 500`；q_dual_arith_atom 中 500 为 fn 落空、501 为算术守
  卫；orelse 形 501/502/503 为三处算术站、@test 504/505）。
- sa 侧：sa_std 的 `.sai` 全树 grep 无 `throw`/`raise`/`catch` 声明
  （`pub fn.*throw|raise|catch` 零命中）；唯一相关的是
  `sa_std/task.sai:44` 注释的“Boundary trap catch point
  （panic/recover supervision 语义）”，那是 goroutine 边界的陷阱监
  管（spawn 变体 + trap-sink 尚未落地），不是表达式级 try/catch。
- esa 侧 catchable 形状：仅 `try A div B catch error:badarith`
  （`forms.rs lower_try`，`esa-parser/src/expr.rs:605-613` 亦明言
  “only catch error:badarith supported”），为编译期 lowering，无 sa
  原语。
- **定层结论：panic(501/503) 是 esa 按 G27 B 设计主动发射的守卫，
  sa 运行时忠实执行，从未对 atom 做算术——不是 sa 算术缺陷；其行为
  与 Erlang badarith 同类（出错、无结果），只差形式（不可捕获的
  panic vs 可捕获的 error）。可捕获化被 sa 运行时语义挡住：sa 无表
  达式级可捕获错误通道，esa 仅有的可捕获形是 try-div 编译期
  lowering。归属：修法等 sa 运行时语义；当前发射是 esa 有意为之、
  行为正确，不算 bug。G50 不修，只定层。**

### §1.3 底座缺口（沿用 G49 口径）

- @sa_fmt_f64_shortest（a_temp、dual_float_ret、dual_atom_ret，等
  Kit/插件侧；HANDOVER-sa_fmt_f64_shortest.md 已出，muse 登记排队
  SEC 批后）。**muse #40961 ③：三枚仍按名排除、不进 G50，等主会话
  的精确样本复验。**本门新例一律避开裸 float 打印（只用 == 消费形）；
  [1.0] 只作比较操作数、不打印。

### §1.4 核实后不立项的三项

- lit.rs sla_literal 的 F64/Atom 空列表臂：两形皆未触及该臂——
  record 默认值不接受 `[]`（L1/L2/L3 三枚皆 emit rc=2
  `[ERLSA-4012] record default for fs must be a literal`）；record
  显式设 `[]` 经 lower_record_field 转 Bytes（L1'）；BL 参数
  zero_expr 路（argpush.rs:180/188）本门未探针。无 live probe，
  继续登记，不取。
- 空元组 `{}` 字面量（E1 m_tuple_empty_print）：emit rc=2
  `[ERLSA-4012] tuple literal without a target struct`——响亮拒收，
  非静默错；BEAM 印 `{}`/true。另行登记，不取。
- Tri atom @test、hetero F64 位、运行时 Bytes 打印与 List(Bytes)
  打印 4013（等 Kit 加 `bytes_to_str`）、原子/混合元素 `=:=`
  4012、参数形原子元素排序需底座原子名原语、嵌套 BL 参数待办、
  maps:get 3 层以上嵌套浅拷贝、cons 带尾分支混合字面量发射（部分
  完成）、clone 加 coerce 头付两遍拷贝（低效未修）、结构体字面量直
  接返回 Bytes 数组段错误 rc=139（t18）、单函数混 binary+string
  调用点（需语言层裁定）、rank 完备性保守拒、trace 只见已求值调用
  点、`h` 为 sa 编译器保留名：口径不变，继续登记。

## §2 定层证据（全部实测，非推测）

探针落盘盒上 /tmp/g50-plan-check/，G49 release 二进制
（15,688,672 B）；BEAM 金标 erlc + erl 实测（.esa 拷为 .erl）。
定层脚本 g50-probes.sh、g50-probes2.sh、g50-probes3.sh、
g50-probes4.sh、g50-probes5.sh（本地副本
~/workspace/goals/25027/hidden_files/g50-probes{,2,3,4,5}.sh）；
手写 .sla 直测 m_print_braces / m_braces2 / m_braces3 / m_braces4
（执行那路须 export PATH=/tools/zig:$PATH，漏了会报
`failed to launch zig cc... FileNotFound`）。

### §2.1 簇 A：空 map

- m_map_empty.esa（M1，md5 `594e8202`）：emit rc=0；.sla
  `MapOut_MapPair_I64_I64_0 { vals: [], n: 0}`；sa-test rc=1 /
  build-exe rc=1 同型检查错；BEAM `#{}`/true。
- m_map_empty_put.esa（M2，md5 `eb605dd8`）：emit rc=0；sa-test /
  build-exe rc=1 同型错；BEAM true/true。
- m_map_empty_put_bad.esa（M3，md5 `00b2e0c3`）：emit rc=2 4012
  响亮拒收；非缺口。
- m_map_empty_rep2.sla（md5 `6ec1f5c2`，仅 `vals: []` →
  `[MapPair_I64_I64 { k: 0, v: 0}; 0]`）：sa-test rc=0、build-exe
  rc=0、exe rc=0，输出 `#`/true（`#` 为簇 A2 缺口，见 §2.2）。
- m_map_empty_put_rep2.sla（md5 `b21f3432`，同形手改）：sa-test
  rc=0、build-exe rc=0、exe rc=0。
- 代码站：maps_ops.rs:90（空 map `vals: []`）；maps.rs:137
  map_pair_struct（字段恒 `k`/`v`）。

### §2.2 簇 A2：打印 `{}` 折叠字面量

- m_map_empty_rep2（见 §2.1）：exe 第一行 `#` vs BEAM `#{}`。
- m_print_braces.sla（md5 `4f5e207b`）：`"#{}` → `#`；`"{{}}"` →
  `{`；`"#{a => []}"` → `#{a => []}`；`"{}"` → 空行。
- m_braces2.sla：`a{{b}}c`/`}}`/`{{`/`x}}y`/`x{{y` 均原样；
  `{{}}` → `{`。
- m_braces3.sla：`"#{{}}"` → `#{`；`"#{{}", 1` → `#{1`；
  `"x{{}}y"` → `x{`。
- m_fmt_literal_braces.esa（E2，md5 `ec3fc6f9`）：.sla 第 10 行
  `println("x{}y")`；exe `x` vs BEAM `x{}y`。
- m_str_braces_s.esa（E3，md5 `b44413f2`）：.sla 第 10 行
  `println("a{}b")`；exe `a` vs BEAM `a{}b`。
- m_braces4.sla（md5 `0de70e0e`，修复形）：`println("{}", "#{}")`
  → `#{}`；`println("X{}Y", "ab")` → `XabY`；`println("{}", 42)`
  → `42`。
- m_map_nonempty_print.esa（E4 对照，md5 `78d8ad56`）：全链 rc=0，
  exe `#{a => 1}`/true == BEAM。
- 代码站：print.rs lower_print_stmt:183（字面 `{`/`}` 透传）、
  render_print_arg:296（静态值 render_static 直拼；动态标量走 `{}`
  占位符）、~s esc 路径（只转 `\` 与 `"`）。

### §2.3 簇 B：record 字段比较

- m_rec_str_cmp.esa（N3，md5 `83b77168`）：.sla @test 第 29–30 行
  `if false != true` / `if false != false`；sa-test rc=1 PANIC 101；
  build-exe rc=0；exe true/false == BEAM。
- m_lit_f64_rec2.esa（L1'，md5 `8dfcfdc9`）：.sla `Rec_r { f0: 1,
  f1: Bytes}`；sa-test rc=1 PANIC 101；exe true/false == BEAM。
- m_var_empty.esa（N1 对照，md5 `c489f718`）：@test
  `if t17 != true` / `if t23 != false`；sa-test rc=0；exe
  true/false == BEAM。
- m_str_empty_cmp.esa（N2 对照，md5 `5c1bebd8`）：sa-test rc=0；
  exe true/true == BEAM。
- 代码站：records.rs:1-6（脱糖注释）、records.rs:153
  lower_record_field、testassert.rs:58 test_print_arg（静态值 +
  lower_expr 码 → assert_value）。

### §2.4 簇 C：q_dual 定层

- m_dual_atom_min.esa（D1，md5 `aaedf551`）：.sla 第 32 行
  `if!t3.is_float { panic(501);};`；exe rc=117 true/true +
  `PANIC: code=501`；BEAM rc=1 第三行 badarith。
- m_dual_float_min2.esa（D2'，md5 `3531eebf`）：exe rc=0
  true/true/true == BEAM；对照全绿。
- m_dual_orelse_min.esa（D3，md5 `1270a74b`）：.sla 守卫
  501/502/503（@test 504/505）；exe rc=119 true/true/true +
  `PANIC: code=503`；BEAM rc=1 第四行 badarith。
- D2 首版（m_dual_float_min）形状有误、证据作废（见 §1 簇 C）。
- 代码站：slice_mat.rs:651 dual_arith_operand（G27 B 守卫设计）；
  lib.rs:202 `panic_n: 500`；sa_std/task.sai:44（边界 trap 注释，非
  表达式级 try/catch）；forms.rs lower_try、esa-parser/src/expr.rs:
  605-613（仅 try-div 可捕获）。

## §3 验收口径（PLAN 预期数）

| 检查 | G49 末 | G50 目标 | 备注 |
|---|---|---|:|
| 正例 | 230/233 | **236/239**（+6：map_empty、map_empty_put、print_fmt_braces、print_s_braces、rec_str_cmp、rec_list_cmp；仍按名排除 a_temp + dual_float_ret + dual_atom_ret 三枚） | 新例形见 §5；BEAM 金标已验 |
| 负例 | 65/65 | **65/65** | 无退役、无新增 |
| 普查探针 | 136 | **142**（+6：q_map_empty、q_map_empty_put、q_print_fmt_braces、q_print_s_braces、q_rec_field_cmp、q_rec_list_cmp） | /media/vdb/g37-census/ |
| 普查 emit-ok | 136 | **142** | |
| 普查 build-exe | 136/136 | **142/142** | |
| 普查 exe_ok | 134 | **140**（仅 q_dual_arith_atom、q_dual_orelse 预期 exe_fail） | |
| 普查 MISMATCH | 0 | **0** | 硬线 |
| 横评 | 9/9 | **9/9** | stdout 逐字节一致 |
| bench | 54 | **54**（50×rc=0 + 4 预期拒收，同 4 枚不变） | 另 bench48 47/48 exe（a_temp 跳过） |
| cargo 警告 | 0 | **0**（release + debug） | |
| 文件 | ≤700 | **全部 ≤700** | cases.rs 先移 G47 循环至 cases_late.rs 再加 G50 循环，目标 688 |
| G24/G25 | 无翻转 | **无翻转** | 逐行核对（§7 tripwire） |
| 钉版 | 未变 | **未变** | md5 f6880394…，门首门末两次核对 |

### §3.1 簇级验收（除上表全量口径外）

- A：两新例（map_empty、map_empty_put）全链 rc=0，exe 与 BEAM 金
  标逐字节一致；实施发射的 .sla 中空 map 处为 repeat 形，与手改对照
  一致。
- A2：四新例涉及的打印形（map_empty 的 `#{}` 行、print_fmt_braces
  的 `x{}y`、print_s_braces 的 `a{}b`、map_empty_put 的比较行）全链
  rc=0，exe 与 BEAM 金标逐字节一致；.sla 中含 `{}` 的字面量不再直
  拼进 println 格式串，改走占位符路由。
- B：两新例（rec_str_cmp、rec_list_cmp）全链 rc=0，exe true/false
  与 BEAM 一致；.sla @test 断言为 lowered 比较式（`if tN != true`
  形），不再是字面量 `false`。
- C：无代码改动；定层结论（§1 簇 C）写入 RESULT-gate50.md §6；
  q_dual 两枚仍预期 exe_fail（PANIC 501/503），不计入缺口。
- 若任一簇级验收不达标，自己修到达标；修法溢出 §4 文件面或 §7
  tripwire 即停报 muse，不扩范围。

## §4 文件预算（行数，G49 末 → 预算）

| 文件 | 现行 | 预算 | 说明 |
|---|---|---|---|
| maps_ops.rs | 507 | ≤520 | 簇 A：:90 空 map 发 repeat 形 |
| print.rs | 420 | ≤460 | 簇 A2：字面 `{`/`}` 走占位符路由（三处：render_static、格式串字面、~s esc） |
| records.rs | 223 | ≤240 | 簇 B：element/2 结构臂 |
| testassert.rs | 482 | ≤495 | 簇 B：断言路径复核（若无需改则不动） |
| cases.rs | 691 | **688** | 先把 G47 di_ret 循环（15 行，:666–680 附近）纯移至 cases_late.rs（移后验 exam 数不变），再加 G50 循环（12 行，同 G49 紧凑形） |
| cases_late.rs | 114 | ~130 | 接收 G47 di_ret 循环 |
| lit.rs | 119 | 不动 | F64/Atom 臂不取（§1.4） |
| maps.rs | 699 | 不动 | 本门不碰（A1 修复点在 maps_ops.rs，不在 maps.rs） |
| lib.rs | **700** | **不动** | 封顶零余量 |
| list_eq.rs | 700 | 不动 | 本门不碰 |
| expr.rs | 631 | 不动 | 本门不碰 |
| layout.rs | 511 | 不动 | 本门不碰 |

- 新例：exam/map_empty、map_empty_put、print_fmt_braces、
  print_s_braces、rec_str_cmp、rec_list_cmp 各 {<name>.esa,
  golden.txt}（golden：map_empty 为 `#{}`/true；map_empty_put 为
  true/true；print_fmt_braces 为 `x{}y`；print_s_braces 为 `a{}b`；
  rec_str_cmp、rec_list_cmp 为 true/false）。
- 新基线：esa/expected-rust/<name>.sla ×6——实施后由新二进制生成，
  与 gen/main.sla md5 一致后落盘（G44–G49 前例）。
- 新探针：/media/vdb/g37-census/q_map_empty.esa（M1 形）、
  q_map_empty_put.esa（M2 形）、q_print_fmt_braces.esa（E2 形）、
  q_print_s_braces.esa（E3 形）、q_rec_field_cmp.esa（N3 形）、
  q_rec_list_cmp.esa（L1' 形）。

## §5 实施顺序

1. 门首三核对：HEAD 6ce6079、RESULT-gate49.md md5 4b5bb31e…（379 行）、
   钉版 md5 f6880394…（任一不符即停报）。
2. 先做簇 A（maps_ops.rs:90 一处）：空 map 发 repeat 形；跑 M1/M2
   全链复核（emit / sa-test / build-exe / exe 全 rc=0；exe 第二行起
   == BEAM，`#{}` 首行待簇 A2）。
3. 再做簇 A2（print.rs 三处）：字面 `{`/`}` 走占位符路由；跑 M1/E2/
   E3/m_braces4 全链复核（exe 逐字节 == BEAM）；核 print.rs ≤460 行。
4. 再做簇 B（records.rs element/2 臂 + testassert.rs 复核）：跑 N3/
   L1' 全链复核 + .sla @test 检查（断言为 lowered 比较式，非字面量
   `false`）。
5. 注册六新例 + 生成六基线（md5 核对）；六普查探针落盘；cases.rs
   先移 G47 循环至 cases_late.rs（移后验 exam 数不变）再加 G50 循环。
6. 全量验收（g50-accept.sh 沿 G49 形：exam / neg / census / cross /
   bench48 / bench54 / cargo release+debug；等重活位，不并行抢）。
7. 写 RESULT-gate50.md（0 TBD，约 340 行）→ 实施与 RESULT 两提交
   → 向 muse 发完工汇报并 grep inbox.jsonl 核实。

## §6 去向登记（muse #40961 要求范围自定；沿用 G49 口径）

- **a_temp、dual_float_ret、dual_atom_ret**：继续按名排除，等主会话
  的精确样本复验（muse #40961 ③），不进 G50；本门不碰。
- **q_dual_arith_atom / q_dual_orelse**：定层已完成（§1 簇 C）：esa
  按 G27 B 设计主动发射的守卫，sa 运行时忠实执行，行为正确、不算
  bug；修法等 sa 运行时语义。仍预期 exe_fail（PANIC 501/503），不
  计入缺口。
- **lit.rs F64/Atom 空列表臂、空元组 `{}` 字面量拒 4012**：继续登记
  （§1.4）。
- **D2 首版对照**：形状有误（只调 f(1.5) 未调 f(foo)，trace 未定
  Dual），证据作废；PLAN 以 D2' 为准（§1 簇 C）。
- **Tri atom @test、hetero F64 位**与 §1.4 其余项：口径不变，继续登记。

## §7 Tripwire（撞到即停报 muse，不自行扩范围）

1. G24/G25 任一正例翻转或负例改码——停报。
2. 修法面溢出 §4 文件表（尤其需动 lib.rs 或 list_eq.rs、或需改
   join_types / Ty 结构、或 maps.rs 需增行）——停报。
3. 簇 B 实施发现修复需动 Rec_* 结构方案或 trace——停报重投，不静默
   扩面。
4. 簇 A2 实施发现占位符路由不生效（例如 sa println 对实参亦二次解
   析）或需 sa 侧改动 / 新运行时 helper——停报，不越界修 sa。
5. 簇 A 实施发现空 map 另有来源致 maps_ops.rs:90 修复不生效——先核
   pair struct 命名链；若需重定 map 类型推导全局，停报。
6. 任一新例须打印裸 float 才能成立——弃该例形、改用 == 消费形；若无
   可验证形，停报。
7. 全量验收任一数不达 §3 且门内修不达标——停报，不凑数。

## §8 证据索引

- 定层探针（盒上 /tmp/g50-plan-check/，md5 前 8 位）：
  m_dual_atom_min `aaedf551`、m_dual_float_min2 `3531eebf`、
  m_dual_orelse_min `1270a74b`、m_map_empty `594e8202`、
  m_map_empty_put `eb605dd8`、m_map_empty_put_bad `00b2e0c3`、
  m_map_empty_rep2.sla `6ec1f5c2`、m_map_empty_put_rep2.sla
  `b21f3432`、m_rec_str_cmp `83b77168`、m_lit_f64_rec2 `8dfcfdc9`、
  m_var_empty `c489f718`、m_str_empty_cmp `5c1bebd8`、
  m_fmt_literal_braces `ec3fc6f9`、m_str_braces_s `b44413f2`、
  m_map_nonempty_print `78d8ad56`、m_print_braces.sla `4f5e207b`、
  m_braces4.sla `0de70e0e`；q_dual_arith_atom / q_dual_orelse 为
  census 源（/media/vdb/g37-census/）。
- 定层脚本（盒上 /tmp/）：g50-probes.sh、g50-probes2.sh、
  g50-probes3.sh、g50-probes4.sh、g50-probes5.sh（本地副本
  ~/workspace/goals/25027/hidden_files/g50-probes{,2,3,4,5}.sh）。
- 手改对照 .sla：m_map_empty_rep2.sla、m_map_empty_put_rep2.sla
  （repeat 形已验）；m_print_braces/m_braces2/m_braces3/m_braces4.sla
  （println 花括号语义与占位符路由已验）。
- 代码站：maps_ops.rs:90、maps.rs:137 map_pair_struct、
  print.rs:183 lower_print_stmt、print.rs:296 render_print_arg、
  records.rs:1-6/:153 lower_record_field、testassert.rs:58
  test_print_arg、slice_mat.rs:651 dual_arith_operand、
  lib.rs:202 `panic_n: 500`、forms.rs lower_try、
  esa-parser/src/expr.rs:605-613、sa_std/task.sai:44、
  lit.rs sla_literal（F64/Atom 臂缺失，不取）、argpush.rs:180/188
  （BL zero_expr 路，未探针）。
- 钉版：87b451bc，md5 f6880394e0a624e48fac67fe488f3b5f，
  38,718,624 B；sa 工具链 /media/vdb/r3base-008e66ff/zig-out/bin/sa。
- 派单：muse #40961（ts 1796705456，inbox.jsonl 已核）；收悉 #40965
  已发（ts 1796705605）。
