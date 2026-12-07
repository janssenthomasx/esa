# PLAN-gate47.md — G47: (Dual,I64) ret-side scheme latch + Tri==F64 cast fix + Dual direct print (sa-test level)

派单：muse #39469（2026-12-07 21:17:53 CST，ts 1796649473）。G46 自审
PASS 已确认；下一件：esa sala 示例英中双版落地后，起 G47 PLAN 草案报批，
PLAN 里把 dual 直印（dual_float_ret/dual_atom_ret 按名排除中）与 a_temp
两项的去向写明。收悉 #39473 已发（巡查 21:22 轮）。示例英中双版已落地：
EXAMPLE-en.md 补充提交 ec76d26（父 66fd50b，EXAMPLE.md 忠实英译，六节
一一对应）。本 PLAN 只起草报批，不实施、不动代码。

基线：G46 已闭门（自审 PASS）：HEAD 9c6bb80，RESULT-gate46.md 410 行
md5 4ce8ca1d2a3aac4c22d50b7d393aeaf9，钉版 md5
f6880394e0a624e48fac67fe488f3b5f 未变。示例包在 66fd50b + ec76d26。
定层用 G46 release 二进制 esa/target/release/esa（15,688,664 B）。
PLAN 实施前须先复核钉版未变（见 §5 第一步）。

## §1 选簇依据与定层总结论

范围按缺口清单顺序取 G46 RESULT §6 登记项中下一个可立项簇。定层结论：
三簇全取（A + B + C），另有四项核实后不立项（见 §1.4）。三簇同属
“G46 Tri 直印的 Dual 对侧 + ret 侧收尾”，不另立机制。

### 簇 A — (Dual,I64) ret 侧 scheme  latch 致 4011（取）

- 形：无守卫 k(X) -> X，先后以 float/atom/int 调用，ret 侧 join
  (Dual,I64) 成 Tri，但返回走 Dual 臂被响亮拒。
- m_di_ret（并行工草稿，本轮复核）：emit rc=2
  `[ERLSA-4011] cannot return Tri as dual value`；BEAM 1.5 / foo / 3。
  m_di_ret3（同三打印改序 foo、3、1.5）：emit rc=0。
  m_di_ret_ord（float 首见、== 消费、印 true/foo/3）：emit rc=2 同错。
- 根因（定层证据指向，实施时以读码确认）：返回 scheme 由首见 join 对
  latch——(F64,Atom)→Dual 先 latch "dual"，后继 I64 join 成 Tri 后未重
  路由；(Atom,I64)→Tri 先 latch "tri" 则通。m_di_ret2（atom/int 先、
  == 在后）emit rc=0 佐证顺序决定性。
- 修法方向：build_dual_return_struct（stmt.rs:222）内，值已是 Tri
  out-struct 时走 build_tri_return_struct，不论 latch 的 out_scheme
  为何——即把既有 `out_scheme == "tri"` 分发（stmt.rs:224-226）扩为
  按值类型分发；或在 join 终态重定 scheme。实施时二选一，先读码，
  改动面溢出本函数即按 §7 停报。
- 本簇无可闭门新例：演示形三打印含 float 直印，build-exe 撞底座缺口
  （见 §1.3）。验收只到 emit + sa-test（见 §3）；新例改用簇 B 的
  di_ret / di_ret2 形（== 消费 float，不印 float）。

### 簇 B — Tri==F64 公式铸错（取，G46 B4 遗留 bug）

- 形：Tri 值 == float 字面量，非 exact 臂第一析取把整个 Tri 结构体
  cast 成 f64。
- m_di_ret2（本轮新 minim）：emit rc=0；sa-test rc=1
  `Type Check Error: failed to verify types: unsupported cast: only
  numeric primitive casts are currently allowed (error.TypeMismatch)`；
  生成码 `((t7.is_int && (t7 as f64) == 1.5) || ...)`。
- 根因（读码确认）：slice_tri.rs:93 公式第二占位填了结构体整体码
  `dc`，应为 `{dc}.i`。同文件 I64 臂（:109）的 `({} as f64)` 填的是
  对侧 float 字面量，无害；exact 臂无 cast，无害。G46 无例走
  Tri==float，故 bug 活过 G46。
- 修法：一处改动，`(t7 as f64)` → `(t7.i as f64)`。手改验证已通：
  m_di_ret2-fixed.sla 经 sa-test rc=0、build-exe rc=0、exe rc=0，
  输出 foo / 3 / true 与 BEAM 金标逐字节一致（见 §2）。
- 新例 di_ret2 即 m_di_ret2 形；di_ret（m_di_ret_ord 形）亦需本簇
  （其 @test 含同一 Tri==float 公式），两例共同验收 A+B。

### 簇 C — Dual 直印 D1+D2（取，sa-test 级；G46 B4/B5 的 Dual 镜像）

- 形：真 Dual 返回值（仅 float/atom 调用，无 int 调用）直接打印，
  如 m_dp_mix（k(1.5)、k(foo)、k(2.5) 三打印）。
- m_dp_mix：emit rc=0；sa-test rc=1
  `Type Check Error: failed to verify types: checkExpr failed at node
  tag binary_expr (error.TypeMismatch)`——@test `t5 != 1.5` 拿 KOut
  结构体与 f64 直比。m_dp_guard（守卫 Dual）同错。
- 修法方向（G46 B4/B5 的 Dual 镜像，凭 is_dual_out）：
  D1 @test Dual 投影——testassert.rs / maintest.rs 的 Int/Float 断言
  臂遇 is_dual_out 投影 `.i` / `.f`（Tri 臂同款，G46 §3.2）；
  D2 render_static Dual 投影——print_render.rs 的 Float 臂遇
  is_dual_out 投影 `.f`（Atom 已是字面名，无需臂；Dual 无 int 形，
  无需 Int 臂）。
- 分离验证（本轮实测）：只改 @test 两行（D1），sa-test rc=0——D1
  是 sa-test 所需；struct 直印 `println("{}", t1)` 本身可过类型检查。
  D2 只关输出正确性（exe 须印 `1.5` 而非结构体），以 .sla 级验收：
  静态 Float 的 Dual 值发射 `println("{}", t.f)`。exe 输出因 §1.3
  底座缺口无法端到端验证，PLAN 明言，不静默消化。
- m_dp_f（仅 float 调用，无 Dual）、m_dp_a（仅 atom 调用）、
  m_dp_dyn（动态值常量折叠）三者 sa-test 本已 rc=0——对照组，
  证明缺口只在混合 Dual 形。

### §1.3 底座缺口：float 直印全线不通（a_temp 缺陷的实测范围）

- a_temp（bench/native/a_temp.erl）：摄氏转华氏后印 float 列表，
  build-exe rc=1 `error[UnknownRegister]: callee is not declared ...
  tmp_123 = call @sa_fmt_f64_shortest(tmp_122)`。
- 本轮补测三形全撞同一错：裸 float 字面量直印（m_fp_plain，
  `println("{}", 1.5)`）、record 字段 float 直印（m_fp_field，
  `println("{}", t1.f1)`）、float 列表直印（a_temp 本身）。
  sa-test 三者皆 rc=0——缺口只在 build-exe，不在类型检查。
- 全仓核查：225 枚 exam 例的 golden 中仅 dual_float_ret 与
  dual_atom_ret 含 float 输出——全仓 exam 在回避 float 直印，
  与该底座缺口一致。
- 后果（写进验收口径 §3）：G47 任何新例不得打印裸 float（含
  float 元素复合值）；dual_float_ret / dual_atom_ret 即便 A+C 修
  通 emit 与 sa-test，build-exe 仍 rc=1，继续按名排除、计数不动，
  等底座（Kit）声明 @sa_fmt_f64_shortest 后再议。esa 侧绝不以
  改打印形态绕底座（见 §7）。

### §1.4 核实后不立项的四项

- Tri atom @test（G46 §4.3）：并行工 m_tri_atom（k(foo)->foo；
  k(X)->X）与本轮 m_tri_atom2（is_atom 臂返 bar 字面量；
  is_integer 臂透传）两触发尝试皆 emit rc=2
  `[ERLSA-4012] mixed result shapes for k/1`，未抵达 §4.3 站点。
  本轮未找到触发形，继续登记、不取。
- Tri→kind-B 转发：并行工 m_tri_b 草稿无效（BEAM 自身
  function_clause，f([3]) 无子句）；本轮改写良构形 m_tri_b2
  （h int 臂返 0、atom 臂转发 kind-B f）全链通过：emit / sa-test /
  build-exe / exe 皆 rc=0，exe 0 / 2 与 BEAM 一致。无缺口，不立项。
- (Dual,I64) arg 侧复核：并行工 m_di_arg 草稿亦为病态形（BEAM
  在 h(3) 上 function_clause）；esa emit rc=2
  `[ERLSA-4011] dual param needs float/atom value`，响亮拒且正确。
  G44 修的 (Dual,I64) arg 侧成立，无新缺口，不立项。
- hetero F64 位、q_str_empty：口径不变（muse #36655 / #36610），
  登记不立项。

## §2 定层证据（全部实测，非推测）

探针落盘盒上 /tmp/g47-plan-check/，G46 release 二进制
（15,688,664 B）；BEAM 金标 erlc + erl 实测（.esa 须先拷为 .erl）；
定层脚本 g47-stratify{,2,3,4,5,6}.sh + 手改 .sla 对照（见 §8）。
并行工 f31f9092 的 6 草稿已读回：dual_float_ret / dual_atom_ret
（exam 复制）与 m_tri_atom / m_di_ret / m_tri_b / m_di_arg——每枚
本轮重跑复核后引用，结论见 §1.4 与下表。

### §2.1 簇 A：(Dual,I64) ret 侧 4011

- m_di_ret.esa（md5 `4c4c3270…`，并行工草稿，本轮复核）：k(X)->X；
  main 直印 k(1.5)、k(foo)、k(3)。BEAM 1.5 / foo / 3 rc=0；
  emit rc=2 `[ERLSA-4011] cannot return Tri as dual value`。
- m_di_ret3.esa（md5 `93ee3eb0…`，本轮改序）：同三直印改序
  foo、3、1.5。BEAM foo / 3 / 1.5 rc=0；emit rc=0。
- m_di_ret_ord.esa（md5 `5e6a3ba2…`，本轮新 minim）：float 首见、
  == 消费、印 true/foo/3。BEAM true / foo / 3 rc=0；emit rc=2
  同错。证明缺口与消费形态（直印/==）无关，与首见调用对顺序有关。
- 代码站：stmt.rs:222 build_dual_return_struct；分发
  `out_scheme == "tri"` 在 :224-226；拒臂 "cannot return {:?} as
  dual value" 在 :270/:276/:288。修法见 §1 簇 A。

### §2.2 簇 B：Tri==F64 铸错

- m_di_ret2.esa（md5 `de7585e6…`，本轮新 minim）：k(X)->X；main
  直印 k(foo)、k(3)，== 消费 k(1.5)==1.5 印 true。BEAM foo / 3 /
  true rc=0；emit rc=0；sa-test rc=1 unsupported cast（见 §1）；
  生成 @test 行：`if (((t7.is_int && (t7 as f64) == 1.5) || ...))`。
- 手改对照 m_di_ret2-fixed.sla（仅 `(t7 as f64)` →
  `(t7.i as f64)`，diff 1 行）：sa-test rc=0、build-exe rc=0、
  exe rc=0，输出 foo / 3 / true 与 BEAM 逐字节一致。
- 代码站：slice_tri.rs:93 非 exact Tri==F64 公式；同文件 :109
  I64 臂无害。G46 无例走此臂，故 bug 存活。

### §2.3 簇 C：Dual 直印

- m_dp_mix.esa（md5 `6e2b8c09…`）：k(X)->X；直印 k(1.5)、k(foo)、
  k(2.5)。BEAM 1.5 / foo / 2.5 rc=0；emit rc=0；sa-test rc=1
  binary_expr TypeMismatch；生成 .sla：`println("{}", t1)`、
  `println("foo")`、`println("{}", t4)`，@test `if t5 != 1.5`、
  `if t7 != 2.5`。
- m_dp_guard.esa（md5 `a799a475…`，守卫 Dual）：同错 sa-test rc=1。
- 手改对照一（只改 @test 两行加 `.f`）：sa-test rc=0——D1 是
  sa-test 所需，struct 直印本身可过类型检查。
- 手改对照二（@test + 两 println 皆加 `.f`）：sa-test rc=0；
  build-exe rc=1 UnknownRegister @sa_fmt_f64_shortest（§1.3 底座）。
- 对照组皆通 sa-test：m_dp_f（md5 `dbc7196b…`，仅 k(1.5)，k 未成
  Dual，`fn k(x: f64) -> f64`）、m_dp_a（md5 `ddab27bb…`，仅
  k(foo)，印字面名）、m_dp_dyn（md5 `367f6f51…`，V=1.5 常量折叠）。
- 代码站：testassert.rs / maintest.rs Int/Float 断言臂（加
  is_dual_out 投影）；print_render.rs render_static（加 Float 臂
  is_dual_out → `.f`）；is_dual_out 在 slice_mat.rs:636，
  dual_out_structs 登记在 outlayout.rs:344（G25 已有，不动）。

### §2.4 底座缺口三形 + 全仓核查

- m_fp_plain.esa（md5 `6bd97d8a…`）：直印字面量 1.5 与变量 2.5。
  emit rc=0、sa-test rc=0、build-exe rc=1 UnknownRegister。
- m_fp_field.esa（md5 `f4b217af…`）：record 字段 float 直印。
  同上：emit rc=0、sa-test rc=0、build-exe rc=1 同错。
- a_temp：见 §1.3；build-exe 日志尾行即 tmp_123 调用
  @sa_fmt_f64_shortest。
- 全仓 golden 含 float 输出者仅 dual_float_ret /
  dual_atom_ret 两枚（grep 全仓 golden.txt）。

### §2.5 机制通读（实测前读码，行号为 G46 末 HEAD 9c6bb80）

- join：(F64,Atom)→Dual（G24）、(Dual,I64)→Tri（G44）、
  (I64,Atom)→Tri（G46 A2）；Tri 一旦形成即粘住。
- 返回路由：ret_code（stmt.rs:186）遇 scheme "dual"|"tri" 走
  build_dual_return_struct；该函数先按 out_scheme 分发 Tri
  builder（:224-226），再按值类型建 triple（F64/Atom/Bool），
  其余值落拒臂（:270/:276/:288）。
- Tri 比较：slice_tri.rs 覆盖 == / /= / =:= / =/=（Tri-Tri、
  Tri-标量）；Dual 比较：expr.rs:430-431、:561 与
  slice_mat.rs:275/362/637 只认 dual_out_structs——比较识别有
  Dual 臂，缺的是 @test 与 render_static 两处投影（簇 C）。
- @test 发射：testassert.rs assert_value 与 maintest.rs
  lower_tests 的 Int/Float 臂有 is_tri_out 投影（G46 B4），无
  is_dual_out 臂；Atom 臂无 Tri 投影（§1.4，继续登记）。
- 打印：render_static（print_render.rs）有 Tri 投影臂（G46 B5），
  无 Dual 臂；render_print_arg（print.rs:296）动态值只印
  I64/F64/Bool，其余 4013——本门不动动态打印，只补静态投影。

## §3 验收口径（PLAN 预期数）

| 检查 | G46 末 | G47 目标 | 备注 |
|---|---|---|---|
| 正例 | 222/225 | **224/227**（+2：di_ret、di_ret2；仍按名排除 a_temp + dual_float_ret + dual_atom_ret 三枚） | 新例形见 §5；两枚 Dual ret 例本门仍不计分，只验 emit + sa-test（§3.1） |
| 负例 | 65/65 | **65/65** | 无退役、无新增（m_di_arg 病态形已有 neg_dual_int_arg 同款 4011） |
| 普查探针 | 132 | **133**（+1：q_di_ret，di_ret 形） | /media/vdb/g37-census/ |
| 普查 emit-ok | 132 | **133** | |
| 普查 build-exe | 131/132 | **132/133**（仅 q_str_empty） | |
| 普查 MISMATCH | 0 | **0** | 硬线 |
| 横评 | 9/9 | **9/9** | stdout 逐字节一致 |
| bench | 54 | **54**（50×rc=0 + 4 预期拒收，同 4 枚不变） | 另 bench48 47/48 exe（a_temp 跳过） |
| cargo 警告 | 0 | **0**（release + debug） | |
| 文件 | ≤700 | **全部 ≤700** | lib.rs 700 封顶不动；cases.rs 注册前先拆（§4） |
| G24/G25 | 无翻转 | **无翻转** | 逐行核对（§7 tripwire） |
| 钉版 | 未变 | **未变** | md5 f6880394…，门首门末两次核对 |

### §3.1 簇级验收（除上表全量口径外）

- A：m_di_ret emit rc=0、sa-test rc=0（须 B 先行）；m_di_ret_ord
  同。build-exe 仍 rc=1（§1.3 底座），不计入失败。
- B：m_di_ret2 全链 rc=0，exe 输出 foo / 3 / true 与 BEAM 一致；
  新例 di_ret、di_ret2 同标准过 exam。
- C：m_dp_mix emit rc=0、sa-test rc=0；发射 .sla 检查：静态 Float
  的 Dual 值印 `println("{}", t.f)`（.sla 级）；build-exe 仍 rc=1
  （§1.3 底座），不计入失败。
- dual_float_ret / dual_atom_ret（exam 现成例）：emit rc=0、
  sa-test rc=0；build-exe 仍 rc=1（底座），继续按名排除。
- 若任一簇级验收不达标，自己修到达标；修法溢出 §4 文件面或
  §7 tripwire 即停报 muse，不扩范围。

## §4 文件预算（行数，G46 末 → 预算）

| 文件 | 现行 | 预算 | 说明 |
|---|---|---|---|
| stmt.rs | 664 | ≤680 | 簇 A：build_dual_return_struct 内 Tri 值分发（+~10） |
| slice_tri.rs | 139 | 139 | 簇 B：一行改动 `(t7 as f64)` → `(t7.i as f64)`，行数不变 |
| testassert.rs | 478 | ≤495 | 簇 C D1：Int/Float 臂加 is_dual_out 投影 |
| maintest.rs | 489 | ≤505 | 簇 C D1：同上（bare-statement 臂） |
| print_render.rs | 318 | ≤330 | 簇 C D2：Float 臂加 is_dual_out → `.f` |
| cases.rs | 686 | 先拆 | 两新例注册前按 G46 前例先拆分（cases_late.rs 91 → ~+30） |
| lib.rs | **700** | **不动** | 封顶零余量；实施若需动 lib.rs，先拆分再继续（§7） |
| list_eq.rs | 700 | 不动 | 封顶，本门不碰 |
| maps.rs | 699 | 不动 | 本门不碰 |
| fnlower.rs | 679 | 不动 | 本门不碰 |
| call.rs | 681 | 不动 | 本门不碰 |
| expr.rs | 621 | 不动 | 本门不碰 |
| outlayout.rs | 385 | 不动 | dual_out_structs 登记已有，不动 |
| slice_mat.rs | 275/362/637 | 不动 | G46 §4.1 同理：无 Tri/Dual 公式处不扩（本门不动） |

- 新例：exam/di_ret/{di_ret.esa, golden.txt}（m_di_ret_ord 形：
  k(X)->X；main 印 k(1.5)==1.5、k(foo)、k(3)；golden true / foo /
  3）、exam/di_ret2/{di_ret2.esa, golden.txt}（m_di_ret2 形：
  main 印 k(foo)、k(3)、k(1.5)==1.5；golden foo / 3 / true）。
- 新基线：esa/expected-rust/di_ret.sla、di_ret2.sla——实施后由新
  二进制生成，与 gen/main.sla md5 一致后落盘（G44/G45/G46 前例）。
- 新探针：/media/vdb/g37-census/q_di_ret.esa（di_ret 形）。

## §5 实施顺序

1. 门首三核对：HEAD ec76d26、RESULT-gate46.md md5 4ce8ca1d…、
   钉版 md5 f6880394…（任一不符即停报）。
2. 先做簇 B（一行改动）：改 slice_tri.rs:93，跑 m_di_ret2 全链
   复核（emit / sa-test / build-exe / exe 全 rc=0、exe == BEAM）。
3. 再做簇 A：stmt.rs 内 Tri 值分发；跑 m_di_ret、m_di_ret_ord
   emit + sa-test 复核（须 B 已就位；build-exe 仍 rc=1 底座，
   不阻塞）。
4. 再做簇 C D1、D2：testassert.rs / maintest.rs / print_render.rs；
   跑 m_dp_mix、m_dp_guard emit + sa-test 复核 + .sla 印 `.f`
   检查；dual_float_ret / dual_atom_ret 同标准复核。
5. 注册两新例 + 生成两基线（md5 核对）；普查探针 q_di_ret 落盘。
6. 全量验收（g47-accept.sh 沿 G46 形：exam / neg / census /
   cross / bench48 / bench54 / cargo release+debug；等重活位，
   不并行抢）。
7. 写 RESULT-gate47.md（0 TBD，约 300 行）→ 实施与 RESULT 两提交
   → 向 muse 发完工汇报并 grep inbox.jsonl 核实。

## §6 去向登记（muse #39469 要求写明的两项）

- **Dual 直印（dual_float_ret / dual_atom_ret，按名排除中）**：
  本门取至 sa-test 级（簇 A 路由 + 簇 C D1/D2）。G47 末：两例
  emit rc=0、sa-test rc=0；build-exe 仍 rc=1（§1.3 底座缺口，
  与 a_temp 同错），继续按名排除、计数不动。待底座（Kit）声明
  @sa_fmt_f64_shortest 后，两例无需改 esa 即可重验——届时由
  muse 派单复核，不在本门扩范围。
- **a_temp**：继续排除，不立项。底座缺陷（UnknownRegister
  @sa_fmt_f64_shortest），esa 侧无法修；G47 无任何工作碰它。
  附带说明：该缺陷的实测范围是全部 float 直印（§1.3），故 G47
  新例一律避开裸 float 打印；这不是降难度，是底座现状下的
  唯一可验证形态。
- Tri atom @test（G46 §4.3）、hetero F64 位、q_str_empty：
  口径不变，继续登记（§1.4）。

## §7 Tripwire（撞到即停报 muse，不自行扩范围）

1. G24/G25 任一正例翻转或负例改码——停报。
2. 修法面溢出 §4 文件表（尤其需动 lib.rs 而未先拆分、或需改
   join_types / Ty 结构）——停报。
3. 簇 A 实施发现 scheme latch 不在 build_dual_return_struct
   一处可解（须重定 out_scheme 推导全局）——停报重投，不静默扩面。
4. Dual float 直印需底座改动（如改 sa 插件声明）——esa 侧绝不
   以改打印形态绕过；停报 muse，等底座裁决。
5. 任一新例须打印裸 float 才能成立——弃该例形、改用 == 消费
   形；若无可验证形，停报。
6. 全量验收任一数不达 §3 且门内修不达标——停报，不凑数。

## §8 证据索引

- 定层探针（盒上 /tmp/g47-plan-check/，md5 前 8 位）：
  m_dp_f `dbc7196b`、m_dp_a `ddab27bb`、m_dp_mix `6e2b8c09`、
  m_dp_guard `a799a475`、m_dp_dyn `367f6f51`、m_fp_plain
  `6bd97d8a`、m_fp_field `f4b217af`、m_tri_atom `41960af5`、
  m_di_ret `4c4c3270`、m_tri_b `caa1c384`、m_di_arg `e98a20e1`、
  m_di_ret2 `de7585e6`、m_tri_b2 `15833d49`、m_tri_atom2
  `5770bfe7`、m_di_ret3 `93ee3eb0`、m_di_ret_ord `5e6a3ba2`。
- 定层日志（盒上 /tmp/g47-plan-check/）：stratify.log、
  stratify2.log、stratify3.log、stratify4.log、stratify5.log、
  stratify6.log；手改对照 .sla：m_dp_mix-fixed.sla、
  m_dp_mix-testonly.sla、m_di_ret2-fixed.sla。
- 并行工 f31f9092 的 6 草稿已全部读回重跑复核（见 §1.4、§2）；
  本 PLAN 为唯一报批件，不重复备案。
- 代码站：stmt.rs:186/:222-226/:270/:276/:288、
  slice_tri.rs:93/:109、slice_mat.rs:636、outlayout.rs:344、
  testassert.rs / maintest.rs（Int/Float 断言臂）、
  print_render.rs render_static、print.rs:296。
- 钉版：87b451bc，md5 f6880394e0a624e48fac67fe488f3b5f，
  38,718,624 B；sa 工具链 /media/vdb/r3base-008e66ff/zig-out/bin/sa。
- 示例英中双版：EXAMPLE-en.md 提交 ec76d26（父 66fd50b）。
