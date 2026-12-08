# PLAN-gate49.md — G49: 空列表字面量 `[]` 三形 + 布尔模式分派塌缩

派单：muse #40770（2026-12-08 10:24:12 CST，ts 1796696652）。G48 结账
PASS 已确认（RESULT ce74929 md5 210f91a1 与所报一致）；“G49 你拟个计划
发我批，范围你先定。”收悉 #40772 已发（巡查 10:24 轮）。首个 PLAN 工
03e0f5ac 被执行超时打断、PLAN 未写；主会话派续接工 3db50e47 接手：门首
核对与首工探针已复核，补 F4'/F6/F7/F8/P1–P3/I64 七组探针后重定范围，
本 PLAN 为唯一报批件。本 PLAN 只起草报批，不实施、不动代码。

基线：G48 已闭门（自审 PASS，完工汇报 #40758；muse #40770 核账 PASS）：
HEAD a57bd24，RESULT-gate48.md 261 行 md5 a38db7a3…，钉版 md5
f6880394e0a624e48fac67fe488f3b5f 未变。定层用 G48 release 二进制
esa/target/release/esa（15,688,656 B）。PLAN 实施前须先复核钉版未变
（见 §5 第一步）。

## §1 选簇依据与定层总结论

范围由 muse #40770 授权自定。定层结论：三簇全取（A + B + C），另有
四项核实后不立项（见 §1.4）。三簇同属“空字面量 `[]` 的三条发射路径
+ 一处静默错编译”，不另立机制。

### 簇 A — 空列表字面量发 `[]`（取；G48 RESULT §6 登记项）

- 形：空列表字面量 `[]` 在 F64/Atom/I64 元上下文作比较操作数（经函数
  返回或直接比较），sa 类型检查拒收。
- F3 m_f64_empty（首工，md5 `9618cb25`）：f(true)->[1.0]、f(false)->[]；
  main 印 f(false)==[]、f(true)==[1.0]。emit rc=0；sa-test rc=1 /
  build-exe rc=1 `Type Check Error: failed to verify types: Cannot
  infer empty array literal type (error.TypeMismatch)`。
- F4 m_f64_empty_rep（首工手改对照，[] → [0.0; 0]）：build-exe rc=0
  但 exe PANIC 500、sa-test panic 101——**本轮证实该结论是误归因，
  证据作废**：.sla 中 fn f 两子句守卫皆 `p0 == 1`（布尔分派 bug，见簇
  C），f(2) 落空到 panic(500)，第一比较亦因错分派而 panic 101；
  [0.0; 0] 本身未被检验。F4 不引用为修复形状证据。
- F4' m_f64_empty_i（本轮新 minim，md5 `53837bd7`，整数子句避开布尔
  分派）：f(0)->[]、f(1)->[1.0]。基线同错（emit rc=0、sa-test rc=1 /
  build-exe rc=1 同上）；手改对照 m_f64_empty_i_rep.sla（md5
  `74feb416`，仅两处 [] → [0.0; 0]）：sa-test rc=0、build-exe rc=0、
  exe rc=0，输出 true/true 与 BEAM 金标逐字节一致。**[0.0; 0] 修复
  形状已验证。**
- F7 m_atom_empty_i（本轮新 minim，md5 `cd96d195`）：f(0)->[]、
  f(1)->[a]。基线同错；手改对照 m_atom_empty_i_rep.sla（md5
  `e7061f6d`，仅两处 [] → [0; 0]）：sa-test rc=0、build-exe rc=0、
  exe rc=0，true/true 与 BEAM 一致。**[0; 0] 修复形状已验证（原子元）。**
- I64 m_i64_empty_i（本轮新 minim，md5 `2c325d08`）：f(0)->[]、
  f(1)->[1]。基线同错（emit rc=0、sa-test rc=1 同上）；BEAM true/true。
  [0; 0] 形由 F7-rep 与 G48 Q4 双重验证。
- 根因（读码确认）：listlit.rs lower_list 空 items 时
  `arr = format!("[{}]", parts.join(", "))` = `[]`（et 经 want 取
  F64/Atom/I64 或默认 I64）；list_eq.rs 直接取 Code::Pair 的 arr 字符串
  materialize 成 `let tN = [];`，sa checker 无法推断空数组元类型。
  修法：lower_list 空 items 时按 et 发 repeat 形（F64→[0.0; 0]、
  Atom/I64→[0; 0]、Bytes→[0u8; 0]，G48 Q3/Q4 形）；非空字面量不动。
- 注意：lit.rs sla_literal 的 F64/Atom 臂同样缺失（注释自承），但那是
  静态值路径（struct 初始化），本门形状不走该路径——不取，继续登记
  （见 §1.4）。

### 簇 B — maps:get 空串值发 `[]`（取；G48 RESULT §6 登记项的实测推翻）

- 形：maps:get(a, #{a => ""}) 作打印/比较操作数，build-exe rc=1
  同型检查错。
- F5 m_str_empty_rec（首工，md5 `bf2a329d`）：main 印 #{a => ""}、
  maps:get(a, #{a => ""}) == ""。emit rc=0；.sla 含 `let t8 = [];`
  （比较操作数）与静态印 `println("#{a => []}")`；sa-test rc=1 /
  build-exe rc=1 同上错。G48 §6“map 值路径发不出 []”的只读结论被
  推翻：map 构造本身确实经 bytes_from_str 无 []，但取值结果作操作数
  时另有 []。
- P1 m_str_cmp_empty（本轮，md5 `91188296`，"" == "" / "" == "x"）：
  全链 rc=0，exe true/false——"" 字面量在比较位已是 [0; 0]（G48 修复
  生效），排除字面量侧。
- P2 m_map_get_x（本轮，md5 `ee88f274`，maps:get(a, #{a => "x"}) ==
  "x"）：全链 rc=0，exe true——非空取值无缺口，缺口只在空值。
- P3 m_map_get_empty（本轮，md5 `2f59fdab`，只打印取值）：sa-test
  rc=0（@test 静态折叠为 `0 != 0`，未触 []）；build-exe rc=1 同错；
  .sla `let t4 = [];` + `println("[]")`。**根因定位到取值结果渲染，
  与比较无关。**（注：静态印 "[]" 本身是正确 Erlang 输出——"" 即
  []，~p 印 []；缺口只在 `let t4 = [];` 的类型检查。）
- 根因（读码确认）：maps_ops.rs lower_maps_get（:349）对标量结果调
  maps.rs render_static_value（:359）；其 char-list 臂（Value::List +
  is_char_list，maps.rs:85，空列表 vacuously 为 char list）直接
  `format!("[{}]", parts.join(", "))` = `[]`，成 Code::Pair("[]", "0")。
  修法：该臂空 items 时发 `[0; 0]`（G48 Q4-i64 已验形；该臂类型即
  Ty::List(I64, n)）。maps.rs 现 699 行，须零净增行（行内条件表达式），
  否则先拆分再继续（§4/§7）。

### 簇 C — 布尔模式分派塌缩（取；新发现，静默错编译）

- 形：函数子句 true/false 模式与 case true/false 模式分派错：false
  子句永不可达，false 调用落空 panic(500)；true 调用亦可能误入
  false 子句（取决于子句顺序与首匹配）——静默错编译，非响亮拒。
- F6 m_bool_disp（本轮新 minim，md5 `cb70fb67`）：g(true)->1、
  g(false)->2。emit rc=0；.sla `fn g` 两守卫皆 `if p0 == 1`（true 臂
  应为 1、false 臂应为 2）；调用点 g(1)/g(2)（true→1、false→2，全局
  码）；sa-test rc=1 PANIC 500；build-exe rc=0；exe rc=116，印 "1"
  后 PANIC 500。
- F8 m_case_bool（本轮新 minim，md5 `e18d1fb9`）：h(X) case X of
  true->1; false->2。emit rc=0；.sla `if x == 1` / `else if x == 1`；
  sa-test rc=1 PANIC 500；exe rc=116，印 "1" 后 PANIC 500。case 表达
  式同病。
- 根因（读码确认）：layout.rs pattern_atoms 排除 true/false 入
  input_atom_codes 表（`a != "true" && a != "false"`）；val.rs
  input_atom_code 缺省回落 other_atom_code（= 表长+1；g/h 表空 → 1）；
  scalarpat.rs scalar_clause_conds 的 Node::Atom 臂与 case.rs Atom 臂
  （Atom 型 scrutinee）皆取 input_atom_code_pub，布尔模式一律得 1。
  调用点则走全局码（expr.rs atom_code_global：先见顺序，true=1、
  false=2）。修法：两守卫点遇布尔原子改取 atom_code_global（G14 C2
  与 G38 的既定先例：编码须与值来源的表一致）；**不动 layout.rs 的
  表构造**（改表会重排全部 input 码，面溢出，见 §7）。非布尔原子保持
  input 码。
- 对照：case.rs:201-208 已有 I64 scrutinee 走全局码的分支（G14 C2）；
  本簇补的是 Atom 型 scrutinee 的布尔分支与函数子句臂。exam 全仓无
  布尔模式子句例（grep 无命中），故 bug 活过 G14–G48。

### §1.3 底座缺口（沿用 G48 口径）

- @sa_fmt_f64_shortest（a_temp、dual_float_ret、dual_atom_ret，等
  Kit/插件侧；HANDOVER-sa_fmt_f64_shortest.md 已出，muse 登记排队
  SEC 批后）。本门新例一律避开裸 float 打印（只用 == 消费形）；
  f64_empty 的 [1.0] 只作比较操作数、不打印（F4' 已验：exe true/true
  全链通）。

### §1.4 核实后不立项的四项

- q_dual_arith_atom / q_dual_orelse：新鲜复核（D1/D2，首工 10:29）：
  emit rc=0、sa-test PASS（[PASS] main values）、build-exe rc=0、exe
  PANIC 501/503 不变；等 sa 运行时语义，不取（G48 口径不变）。
- lit.rs sla_literal 的 F64/Atom 空列表臂：静态值路径（struct 初始化），
  本门形状不走该路径；无 live probe，继续登记，不取。
- maps_ops.rs:90 空 map `vals: []`（#{}）：G14 C9 既定形态（零容量
  MapOut），非本门形状；未探针验证，不取。
- Tri atom @test、hetero F64 位：口径不变，继续登记。

## §2 定层证据（全部实测，非推测）

探针落盘盒上 /tmp/g49-plan-check/，G48 release 二进制
（15,688,656 B）；BEAM 金标 erlc + erl 实测（.esa 拷为 .erl）。
定层脚本 g49-probes.sh（首工）+ g49-probes2/3/4.sh（续接工；本地副本
~/workspace/goals/25027/hidden_files/g49-probes{2,3,4}.sh）。

### §2.1 簇 A：空列表字面量

- m_f64_cmp.esa（首工对照组，md5 `520e59a1`，[1.0]==[1.0] /
  [1.0]<[2.0]）：全链 rc=0，exe true/true——非空 F64 列表比较无缺口，
  缺口只在空字面量。
- m_f64_empty.esa（F3，md5 `9618cb25`）：emit rc=0；sa-test rc=1 /
  build-exe rc=1 同上错；.sla `let t6 = [];`（比较 RHS）与
  `let t16 = [];`（@test）。
- m_f64_empty_i.esa（F4'，md5 `53837bd7`）：基线同错；手改对照
  m_f64_empty_i_rep.sla（md5 `74feb416`，仅两处 [] → [0.0; 0]）：
  sa-test rc=0、build-exe rc=0、exe rc=0，true/true 与 BEAM 一致。
- m_atom_empty_i.esa（F7，md5 `cd96d195`）：基线同错；手改对照
  m_atom_empty_i_rep.sla（md5 `e7061f6d`，仅两处 [] → [0; 0]）：
  全链 rc=0，true/true 与 BEAM 一致。
- m_i64_empty_i.esa（I64，md5 `2c325d08`）：基线同错；BEAM true/true。
- 代码站：listlit.rs lower_list（空 items `format!("[{}]", …)`）；
  list_eq.rs:143/147/224/228/545（取 Code::Pair arr 原样 materialize）；
  print.rs:411 materialize。

### §2.2 簇 B：maps:get 空串值

- m_str_empty_rec.esa（F5，md5 `bf2a329d`）：emit rc=0；.sla
  `let t8 = [];` / `let t20 = [];`；sa-test rc=1 / build-exe rc=1 同上错。
- m_str_cmp_empty.esa（P1，md5 `91188296`）：.sla 全为 [0; 0]，无 []；
  全链 rc=0，exe true/false。
- m_map_get_x.esa（P2，md5 `ee88f274`）：.sla 无 []；全链 rc=0，exe true。
- m_map_get_empty.esa（P3，md5 `2f59fdab`）：sa-test rc=0；build-exe
  rc=1 同上错；.sla `let t4 = [];` + `println("[]")`。
- 代码站：maps_ops.rs lower_maps_get:349（标量结果 → render_static_value）；
  maps.rs render_static_value:359（char-list 臂）+ is_char_list:85
  （空列表 vacuously 为真）；G48 Q4-i64 [0; 0] 形已验。

### §2.3 簇 C：布尔模式分派

- m_bool_disp.esa（F6，md5 `cb70fb67`）：emit rc=0；.sla `fn g` 两守卫
  皆 `if p0 == 1`；main `println("{}", g(1))` / `println("{}", g(2))`；
  @test `g(1) != 1 → panic(101)` / `g(2) != 2 → panic(102)`；sa-test
  rc=1 PANIC 500；exe rc=116，印 "1" 后 PANIC 500。
- m_case_bool.esa（F8，md5 `e18d1fb9`）：emit rc=0；.sla
  `if x == 1` / `else if x == 1`；sa-test rc=1 PANIC 500；exe rc=116，
  印 "1" 后 PANIC 500。
- BEAM 金标（五新例形状 + I64 形皆 rc=0）：f64_empty_i true/true、
  atom_empty_i true/true、i64_empty_i true/true、str_empty_rec
  `#{a => []}`/true、bool_disp 1/2、case_bool 1/2。
- 代码站：layout.rs pattern_atoms（排除 true/false）+
  collect_input_atoms:432（other_atom_code = 表长+1）；val.rs
  input_atom_code:365（缺省回落）；scalarpat.rs scalar_clause_conds
  Node::Atom 臂；case.rs:192-208 Atom 臂；expr.rs atom_code_global:66；
  atomcode.rs caller_atom_code（G38 先例）。

### §2.4 D1/D2 复核

- q_dual_arith_atom / q_dual_orelse（census 源，全链，不跑 BEAM）：
  emit rc=0、sa-test PASS、build-exe rc=0、exe PANIC 501/503 不变。
  与 G48 普查口径一致，不取。

## §3 验收口径（PLAN 预期数）

| 检查 | G48 末 | G49 目标 | 备注 |
|---|---|---|---:|
| 正例 | 224/227 | **230/233**（+6：f64_empty、atom_empty、i64_empty、map_get_empty、bool_disp、case_bool；仍按名排除 a_temp + dual_float_ret + dual_atom_ret 三枚） | 新例形见 §5；BEAM 金标已验 |
| 负例 | 65/65 | **65/65** | 无退役、无新增 |
| 普查探针 | 133 | **136**（+3：q_f64_empty、q_map_get_empty、q_bool_disp） | /media/vdb/g37-census/ |
| 普查 emit-ok | 133 | **136** | |
| 普查 build-exe | 133/133 | **136/136** | |
| 普查 exe_ok | 131 | **134**（仅 q_dual_arith_atom、q_dual_orelse 预期 exe_fail） | |
| 普查 MISMATCH | 0 | **0** | 硬线 |
| 横评 | 9/9 | **9/9** | stdout 逐字节一致 |
| bench | 54 | **54**（50×rc=0 + 4 预期拒收，同 4 枚不变） | 另 bench48 47/48 exe（a_temp 跳过） |
| cargo 警告 | 0 | **0**（release + debug） | |
| 文件 | ≤700 | **全部 ≤700** | maps.rs 699 零净增；lib.rs/list_eq.rs 700 封顶不动 |
| G24/G25 | 无翻转 | **无翻转** | 逐行核对（§7 tripwire） |
| 钉版 | 未变 | **未变** | md5 f6880394…，门首门末两次核对 |

### §3.1 簇级验收（除上表全量口径外）

- A：三新例（f64_empty、atom_empty、i64_empty）全链 rc=0，exe 与
  BEAM 金标逐字节一致；实施发射的 .sla 中空字面量处为 repeat 形，
  与手改对照一致。
- B：map_get_empty 全链 rc=0，exe `#{a => []}`/true 与 BEAM 一致；
  P3 形（只打印取值）build-exe rc=0。
- C：bool_disp、case_bool 全链 rc=0，exe 1/2 与 BEAM 一致；.sla 守卫
  分别为 p0==1/p0==2（函数子句）与 x==1/x==2（case）。
- 若任一簇级验收不达标，自己修到达标；修法溢出 §4 文件面或 §7
  tripwire 即停报 muse，不扩范围。

## §4 文件预算（行数，G48 末 → 预算）

| 文件 | 现行 | 预算 | 说明 |
|---|---|---|---|
| listlit.rs | 177 | ≤190 | 簇 A：lower_list 空 items 按 et 发 repeat 形 |
| maps.rs | 699 | **699（零净增）** | 簇 B：render_static_value char-list 臂空 items 发 [0; 0]，行内条件，不增行；若需增行先拆分 |
| scalarpat.rs | 594 | ≤605 | 簇 C：scalar_clause_conds Atom 臂布尔取全局码 |
| case.rs | 579 | ≤590 | 簇 C：Atom 臂布尔 scrutinee 取全局码 |
| cases.rs | 679 | ≤692 | 六新例注册（G49 循环，沿 di_ret 形） |
| lit.rs | 119 | 不动 | F64/Atom 臂不取（§1.4） |
| layout.rs | 511 | 不动 | 禁改 pattern_atoms 表构造（重排 input 码） |
| lib.rs | **700** | **不动** | 封顶零余量 |
| list_eq.rs | 700 | 不动 | 本门不碰 |
| expr.rs | 631 | 不动 | 本门不碰 |

- 新例：exam/f64_empty、atom_empty、i64_empty、map_get_empty、
  bool_disp、case_bool 各 {<name>.esa, golden.txt}（golden 见 §2.3；
  f64_empty/atom_empty/i64_empty 为 true/true；map_get_empty 为
  `#{a => []}`/true；bool_disp/case_bool 为 1/2）。
- 新基线：esa/expected-rust/<name>.sla ×6——实施后由新二进制生成，
  与 gen/main.sla md5 一致后落盘（G44–G47 前例）。
- 新探针：/media/vdb/g37-census/q_f64_empty.esa（F4' 形）、
  q_map_get_empty.esa（F5 形）、q_bool_disp.esa（F6 形）。

## §5 实施顺序

1. 门首三核对：HEAD a57bd24、RESULT-gate48.md md5 a38db7a3…（261 行）、
   钉版 md5 f6880394…（任一不符即停报）。
2. 先做簇 A（listlit.rs 一处）：改 lower_list 空 items 臂；跑 F4'/
   F7/I64 三 minim 全链复核（emit / sa-test / build-exe / exe 全 rc=0、
   exe == BEAM）。
3. 再做簇 B（maps.rs 零净增一行）：改 render_static_value char-list 臂；
   跑 F5/P3 全链复核；核 maps.rs 仍 699 行。
4. 再做簇 C（scalarpat.rs + case.rs 两臂）：改两守卫点；跑 F6/F8 全链
   复核 + .sla 守卫检查（函数子句 p0==1/p0==2、case x==1/x==2）。
5. 注册六新例 + 生成六基线（md5 核对）；三普查探针落盘。
6. 全量验收（g49-accept.sh 沿 G48 形：exam / neg / census / cross /
   bench48 / bench54 / cargo release+debug；等重活位，不并行抢）。
7. 写 RESULT-gate49.md（0 TBD，约 320 行）→ 实施与 RESULT 两提交
   → 向 muse 发完工汇报并 grep inbox.jsonl 核实。

## §6 去向登记（muse #40770 要求范围自定；沿用 G48 口径）

- **a_temp、dual_float_ret、dual_atom_ret**：继续按名排除，等 Kit/
  插件侧（HANDOVER 已出，muse 登记排队 SEC 批后）；本门不碰。
- **q_dual_arith_atom / q_dual_orelse**：新鲜复核仍 PANIC 501/503，
  等 sa 运行时语义；不取。
- **lit.rs F64/Atom 空列表臂、maps_ops.rs:90 空 map vals:[]**：
  继续登记（§1.4）。
- **F4 首工手改对照**：证据误归因，作废；PLAN 以 F4' 为准（§1 簇 A）。
- **Tri atom @test、hetero F64 位**：口径不变，继续登记。

## §7 Tripwire（撞到即停报 muse，不自行扩范围）

1. G24/G25 任一正例翻转或负例改码——停报。
2. 修法面溢出 §4 文件表（尤其 maps.rs 需增行而未先拆分、需动 lib.rs
   或 list_eq.rs、或需改 join_types / Ty 结构）——停报。
3. 簇 C 实施发现布尔分派另有编码表（全局码先见顺序与调用点不一致）
   或需改 layout.rs 表构造——停报重投，不静默扩面。
4. 簇 A 实施发现 [] 另有来源致 lower_list 修复不生效——先核 list_eq
   物化链；若确需并改 lit.rs 同形臂，属本簇、不扩机制；若需重定类型
   推导全局，停报。
5. 任一新例须打印裸 float 才能成立——弃该例形、改用 == 消费形；若无
   可验证形，停报。
6. 全量验收任一数不达 §3 且门内修不达标——停报，不凑数。

## §8 证据索引

- 定层探针（盒上 /tmp/g49-plan-check/，md5 前 8 位）：
  m_f64_cmp `520e59a1`、m_f64_empty `9618cb25`、m_f64_empty_i
  `53837bd7`、m_f64_empty_i_rep.sla `74feb416`、m_atom_empty_i
  `cd96d195`、m_atom_empty_i_rep.sla `e7061f6d`、m_i64_empty_i
  `2c325d08`、m_str_empty_rec `bf2a329d`、m_bool_disp `cb70fb67`、
  m_case_bool `e18d1fb9`、m_str_cmp_empty `91188296`、m_map_get_x
  `ee88f274`、m_map_get_empty `2f59fdab`；q_dual_arith_atom /
  q_dual_orelse 为 census 源（/media/vdb/g37-census/）。
- 定层脚本（盒上 /tmp/）：g49-probes.sh（首工）、g49-probes2.sh、
  g49-probes3.sh、g49-probes4.sh（续接工；本地副本
  ~/workspace/goals/25027/hidden_files/g49-probes{2,3,4}.sh）。
- 手改对照 .sla：m_f64_empty_rep.sla（作废，误归因）、
  m_f64_empty_i_rep.sla、m_atom_empty_i_rep.sla（[0.0; 0]/[0; 0] 已验）。
- 代码站：listlit.rs lower_list、list_eq.rs:143/147/224/228/545、
  print.rs:411 materialize、maps_ops.rs lower_maps_get:349、
  maps.rs render_static_value:359 + is_char_list:85、lit.rs sla_literal
  （F64/Atom 臂缺失，不取）、scalarpat.rs scalar_clause_conds、
  case.rs:192-208/:296、layout.rs pattern_atoms/collect_input_atoms:432、
  val.rs input_atom_code:365、atomcode.rs caller_atom_code、
  expr.rs atom_code_global:66。
- 钉版：87b451bc，md5 f6880394e0a624e48fac67fe488f3b5f，
  38,718,624 B；sa 工具链 /media/vdb/r3base-008e66ff/zig-out/bin/sa。
- 派单：muse #40770（ts 1796696652，inbox.jsonl 已核）；收悉 #40772 已发。
