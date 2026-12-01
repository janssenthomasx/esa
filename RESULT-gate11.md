# RESULT-gate11.md — G11：横评 5 个 4012 缺口簇（#26588）

- 任务：muse #26588（2026-12-01 17:37:21 CST）：G11 = 横评 5 个 4012 缺口簇（51ad461 登记的那批）；先写 PLAN-gate11.md 逐个点名 5 个缺口对应的构造与处置（属子集的补实现、确属子集外的保留响亮拒绝并写明理由），再动手；验收沿用自审口径（exam/neg 名集 + BENCH 式单次计时抽核）；完工发 RESULT-gate11.md 并中继报 muse。PLAN-gate11.md 已落盘（提交 d7b352b，17780 字节）。17:37 巡查派的首个 G11 工被巡查超时掐断，PLAN/RESULT 未产出；主会话 17:43 补派；该工 18:09 因模型输出截断中途出错，未完成——但 PLAN 已落盘提交，代码改动只在本地副本 ~/workspace/erlsa-g9/box-src/，盒上 git diff 为空；主会话 18:09 续派续接工（本工），先核对本地改动再同步上盒。预期正例 49→54（+5 横评程序）、负例 45→48（+3 新负例）。
- 总判：**G11 通过**（实现：正例 53/54——唯一失败 a_temp 是已知底座缺陷，不计入 G11 口径，见「自审」；负例 48/48；横评 6/6 全程跑通、stdout 与 BEAM 逐字节一致；其余全绿）；**自审通过**（见末节「自审」，2026-12-01 18:50 CST）。
- 仓：/media/vdb/erlsa（本地 git，无远程）。

## 本地改动核对（续接第一步，2026-12-01 18:09–18:15 CST）

- 前一任工的本地副本 ~/workspace/erlsa-g9/box-src/ 与盒上 pristine 归档（`git archive HEAD` 拉取）逐文件 diff 核对，发现 5 处缺陷并逐一修好（均以 diff 为据，非照抄结论）：① esa-eval/src/eval.rs 的 `EvalResult` 类型别名行被误删（首轮盒上构建 11×E0412 + 1×E0432），已恢复；② esa-emit/src/lib.rs 末尾多一个右花括号（brace balance −1），已删；③ esa-emit/src/kind.rs 的 `list_has_named_tail` 缺末尾右花括号（+1），已补；其余文件花括号/圆括号/方括号不平衡数与 pristine 完全一致（字符串字面量所致），非错误；④ `run_main_trace` 把 body 移入闭包后又在 fallback 里复用（E0382），改为克隆 body2 供线程用；⑤ kind.rs/lit.rs/outlayout.rs 三个拆分文件与 pristine 被移块逐字节比对一致（lit.rs 全同；outlayout.rs = pristine `derive_output_layout` + `collect_result_shapes` + `result_shapes_of` 另加两处 G11 新增：自递归 atom-call 计为 atom 形、仅返 true/false 的函数得 `ret_type = Ty::Bool`）；retderive.rs（Item 1，保守推导，list/非标量不推）、cons.rs（Item 3）、scalarpat.rs（Item 2）通读，逻辑自洽。首轮盒上构建另有 6 条未用 import 警告（lib.rs `Env`、call.rs `py_str_value`、cons.rs `Env`、fnlower.rs `Code`/`Val`/`float_lit`、kind.rs `FnClause`），已全部清除。同步后盒上 `cargo build --offline` 零警告。PLAN 5 项实施与代码逐项对应（见下）。

## Item 1：累加器返回类型推导（解 x_sum100k、x_nested）

- 缺口根因：累加器式递归的基子句返回裸参数（`sum_to(0, Acc) -> Acc`），翻译器无字面量可定其类型，报 4012 `cannot render type Unknown`。x_sum100k、x_nested、x_strcat 同根（后者经 Item 5 的 out-struct 路径间接受益，见 Item 5）。
- 修法（esa-eval/src/outlayout.rs 新增 retderive.rs，`derive_output_layout` 在 retderive 推导后补）：对每个函数做保守返回类型推导——只推导非 list 返回：基子句返回裸参数时，从递归子句的返回表达式反推（递归调用的返回类型、算术结果类型、二元运算结果类型一致时取该类型；不一致或涉及 list/非标量时弃权，仍响亮拒 4012）。推导结果须与 trace 观测一致（PLAN 停下条件③），否则停下核查——本次 5 例全部一致，未触发。
- fail-before 已验（横评报告 CROSS-esa.md，2026-12-01 15:47 CST）：x_sum100k、x_nested 均拒 4012（`cannot render type Unknown`，rc=2，发射 14/17 ms）。fail-after：两例均发射成功（见「横评复跑」计时），exe 输出与 BEAM 逐字节一致（5000050000、120000）。
- 生成文本已审：x_sum100k 的 `sum_to(n: i64, acc: i64) -> i64`，基子句 `return acc`，递归 `return sum_to((n - 1), (acc + n))`；x_nested 的 `inner(_i, j, acc)` / `outer(i, acc)` 同形。基线：已审阅的 Rust 期望输出（`esa/expected-rust/x_sum100k.sla` 583 B、`x_nested.sla` 720 B）；冻结 Python 翻译器不能表达此形（G4 政策：无 Python 基线）。

## Item 2：标量 list 模式解构（解 x_wordfreq 分类根因）

- 缺口根因：多参数 list 模式函数（如 `member(X, [H|T])`）无标量表示，报 4012。另含两处子根因：① 无局部码表的 atom（如 `the`）在 `lower_expr` 拒 4011；② 空 list 的 trace 类型 `List(I64,0)` 与 atom 元素 join 后毒化参数类型（`add_all` 的 Acc 报 4011 `list return element type mismatch`）。
- 修法（esa-emit/src/scalarpat.rs 新增，fnlower.rs/actor.rs/binfn.rs 三处调用点）：多参数 list 模式函数走标量路径——参数表示为 `(arr, len)`（G8 D2 的表示），子句头元素读 `arr[j]`，尾变量绑定为 `(arr, len-k)`；tuple 模式函数仍走 struct（G8 行为不动）；G8 的 list_param_head/sum 行为不动（全量复跑 PASS）。atom 无局部码表时取全局 atom 码（expr.rs `lower_expr`，与 actor 消息先例一致：全局编号是跨函数唯一的共享编号；list 模式 `==` 与字面量头读同一全局码，值可往返）。空 list trace 毒化：在 eval.rs 的两处 trace 记录点把 `List(_,0)` 归一化为 `List(Unknown,0)`（`type_of_value` 本身未动；Unknown 是 join 单位，后续非空观测可修正元素类型）。
- **尾视图缺陷（验证中发现并修复，2026-12-01 18:26–18:32 CST）**：初版尾绑定 `(arr, len-k)` 与参数数组共基址，递归时 `p1[0]` 仍读首元素、从未前进——实测 x_wordfreq exe 输出 `1` / `90`（BEAM 为 `8` / `20`），x_bubble `935300`（BEAM `3299003`）；生成码可见 `member(x, p1, (p1_len - 1))` 每次重读 `p1[0]`，`distinct`/`count_the`/`pass`/`wsum`/`sort` 同形。修法（scalarpat.rs `TailCopy` + `emit_tail_copies`，三处子句调用点在守卫检查后、子句体前调用）：尾变量在子句体开始时物化为偏移复制——新数组（参数容量大小）+ while 循环复制 `arr[k..]`，变量重绑定到新数组；视图绑定保留到守卫求值前（守卫只读长度，视图长度正确）。`bind.rs` 的 body 内 list 模式尾绑定本就是响亮拒 4012，无同款 bug（已核查）。约束①：G4 match_depth classify(42) 依赖的 catch-all 回退一字未动（call.rs diff 核查同 G9/G10），全量复跑 match_depth PASS。
- fail-before 已验（横评报告，2026-12-01 15:47 CST）：x_wordfreq 拒 4012 `struct fn add_all/2 must have arity 1`（rc=2，32 ms）。fail-after：发射成功，exe 输出与 BEAM 逐字节一致（8/20）。
- 生成文本已审：x_wordfreq（7595 B）——`sentence()` 返回 atom 码 `[1,2,3,4,5,6,1,7,8]`；`add_all` 尾复制 t5 + cons `[p0[0]|acc]` → t7；`member` 尾复制 t19，`x == p1[0]` → true 否则递归 `member(x, t19, len-1)`；`distinct` 尾复制 t21 + cons；`count_the` 守卫 `p0[0] == 1`（`the` 的全局码）+ 两分支尾复制；`member` 返回 `-> bool`（true/false 字面量，见「附带修复」）。基线：已审阅的 Rust 期望输出。
- 附带修复（Item 2 牵连，clauses_guard 基线重生成）：`is_zero` 等仅返 true/false 的函数现得 `ret_type = Ty::Bool`（outlayout.rs），@test 的 Atom 分支（testassert.rs `assert_value`）与 main 裸调用分支（maintest.rs）对 Bool 值发 `true`/`false` 字面量而非 atom 码 `1/2`——旧基线 `-> i64` + `return 1/2` 已错（@test 断言 `!= 1/2` 对 bool 返回值恒假）。新基线仅 3 行差（签名 + 两处 return），已审阅；`sa sla test` `[PASS] clauses_guard.esa main values`、build-exe rc=0、exe 输出与金样逐字节一致。副作用：dual_float/dual_guard_order 的 @test 新增两条断言（102/103，见「附带修复二」）。

## Item 3：运行时 list cons（解 x_bubble cons 侧）

- 缺口根因：`[B | pass([A | T])]` 把递归结果作 list 尾，报 4012 `list tail as value not supported in struct lowering`。静态 cons（尾为字面量）早已支持；非静态尾无运行时物化路径。
- 修法（esa-emit/src/cons.rs 新增，`lower_runtime_cons`）：非静态尾时分配新数组 + while 循环复制尾元素：尺寸优先 `want`（调用点期望长度），其次静态类型尺寸，皆无则仍响亮拒 4012；非标量元素仍响亮拒 4012（新负例 neg_cons_non_scalar 锁定）。`build_list_return_struct` 的别名修复（见 Item 5）同属此路径。
- fail-before 已验（横评报告）：x_bubble 拒 4012（rc=2，56 ms）。fail-after：发射成功，exe 输出与 BEAM 逐字节一致（3299003）。
- 生成文本已审：x_bubble（14402 B）——`pass` 的 `[A,B|T]` 子句先尾复制 t8（`l[2..]`），两分支 cons `[l[0]|pass(...)]` / `[l[1]|pass(...)]` 均正确；`wsum` 尾复制 t32 + `acc + (p0[0] * _i)`；`build` cons `[((i*37)%251)|Acc]`；`sort` 链 `pass` → `sort`。基线：已审阅的 Rust 期望输出。

## Item 4：deep evaluator（深求值器）

- 缺口根因：求值器深度上限 200（eval.rs:531），x_sum100k 需 100001 层、x_nested 约 400 层、x_strcat 构建 1000 层、x_bubble 构建 201 层，均超上限；另主线程默认 8 MiB 栈在 100001 层 debug 帧（约 10–16 KiB/层）下溢出。
- 修法：深度上限 200 → **200000**（eval.rs）；求值栈 8 GiB 共享常量 `EVAL_STACK_SIZE`（eval.rs）——trace 线程用 8 GiB 栈，**esa-cli 主函数整体跑在 8 GiB 栈的专用线程上**（main.rs，spawn 失败则回退内联跑），因 lowering 也在调用线程上求值（@test 重放、静态尾）。8 GiB 为虚拟预留，峰值 RSS 约 3.2 GiB（16 GiB 盒上实测，代码注释已记）。非终止递归在上限处响亮拒 4012（新负例 neg_deep_recursion 锁定，超时保护下验证，无挂起、无崩溃）。
- 校准证据（PLAN 要求，2026-12-01 18:46 CST，探针 /home/ctyun/g11-probe/probe150k.esa，不进仓）：150000 层 `sum_to(150000, 0)`——发射 rc=0（27.2 s）、build-exe 成功、exe 输出 `11250075000`（= 150000×150001/2），在 200000 上限内完成；x_sum100k（100001 层）全程通过。非终止 `loop() -> loop().` 在上限处拒 4012（neg_deep_recursion，见「负例」）。全量复跑两次均完整跑完、无超时、无挂起（/home/ctyun/g11-fullcheck.log、g11-fullcheck2.log）。

## Item 5：标量函数返回 list 值（修 p_build_list PANIC）

- 缺口根因：list 返回的标量函数（如 `build/2` 返回拼接结果）在 `lower_return_value`（stmt.rs:207）PANIC——`Val.code is not a plain string`。另 `p_cons_ret` 探针（`mk(0)->[]; mk(N)->[N|mk(N-1)]`）报 4011 `cannot coerce List(I64,0) to List(I64,3)`（coerce 只认 I64↔F64、Atom↔I64）。
- 修法：list 返回的标量函数走 out-struct `{vals, n}`（与 listrec 同约定，字段名/结构须与 listrec 的 `{vals, n}` 一致）：`build_list_return_struct` 生成 `BuildOut`/`PassOut`/`SortOut` 等 per-fn out-struct，调用点取 `.vals`/`.n`；`build_list_return_struct` 的别名修复：`m == n` 时旧代码让返回 struct 与调用点临时量共享同一数组（双 owner），exe 报 `double free or corruption (!prev)`（横评复跑 1，x_bubble/x_strcat/x_wordfreq 均 rc=134）——改为**恒复制到全新 out 尺寸数组，永不别名**（stmt.rs 重写）。x_strcat 的 `build/2` 基子句复制 acc 到新数组即此修复的直接体现。
- fail-before 已验（探针 /home/ctyun/g11-probe/，2026-12-01 ~17:50 CST，esa 当时二进制）：p_build_list PANIC（stmt.rs:207），p_cons_ret 4011。fail-after：x_strcat、x_bubble、x_wordfreq 均发射成功，exe 输出与 BEAM 逐字节一致（2000/95000、3299003、8/20）。
- 生成文本已审：x_strcat（31486 B）——`BuildOut { vals: [i64; 2000], n: i64 }`，基子句复制 acc → t1 返回 `{vals: t1, n: acc_len}`，递归子句 t3[0]=97、t3[1]=98、复制 acc → t3[2..]、调用 `build(n-1, t3, 2+acc_len)`；main 打印 `t8.n`（2000）与字节和 %100000（95000）；@test 断言同值。基线：已审阅的 Rust 期望输出。

## 附带修复二：dual 两例 @test 断言补全（基线重生成）

- 根因：testassert.rs 的 Atom 分支新增 Bool 字面量路径后（见 Item 2 附带修复），`describe(2.5) == 3.5` 这类比较节点的 Atom 值 `true` 不再因「节点不是调用、无 atom 码可查」而被跳过——新断言 `if (describe(false, 0, 2.5) == 3.5) != true { panic(102); };` 与 `describe(true, 3, 3.0)` 的 103 同形。G9 基线只含 panic(101)（`describe(2.5) != 3.5`），漏了这两条。
- 新断言正确：它断言的正是 main 打印的值（main 两处均 `println("true")`）；直接验证：`sa sla test` 两例均 `[PASS] ... main values`，`test result: ok. 1 passed`。基线仅各 +2 行，已审阅并重生成（`esa/expected-rust/dual_float.sla`、`dual_guard_order.sla`）。全量复跑后两例 PASS。

## 横评复跑（BENCH 式单次计时，无预热，2026-12-01 18:32:01 CST，日志 /home/ctyun/g11-crossbench3.log）

- 口径与 BENCH-esa 同：逐文件单进程、单次、无预热；量 esa 发射、build-exe、exe 运行三段；原生 erlc 编译与 BEAM 运行对照。
- **6/6 全程跑通，exe stdout 与 BEAM 逐字节一致**（`cross/logs/*.exe.out` vs `*.beam.out`，diff 全等）：

| 程序 | 发射 ms | build-exe ms | exe ms | BEAM ms | stdout（exe = BEAM） |
|---|---|---|---|---|---|
| x_fib20 | 1339 | 3123 | 9 | 1291 | 6765 |
| x_sum100k | 18306 | 2971 | 13 | 1260 | 5000050000 |
| x_nested | 8872 | 2859 | 11 | 1262 | 120000 |
| x_bubble | 13585 | 4237 | 136 | 1236 | 3299003 |
| x_strcat | 2911 | 3408 | 43 | 1238 | 2000 / 95000 |
| x_wordfreq | 148 | 4059 | 10 | 1237 | 8 / 20 |

- erlc 319–376 ms。发射耗时说明：x_sum100k（18306 ms）与 x_bubble（13585 ms）含深 trace（100001 层 / 200 层构建 + 200 轮排序）与大数组字面量发射，属单次冷计时口径下的翻译器成本，非运行性能；exe 运行均 ≤136 ms。语料按 muse #26503 原样保留，未改形、未降难度（exam/x_*.esa 与 cross/x_*.esa 逐字节一致，`cmp` 已验）。
- 复跑 1（日志 /home/ctyun/g11-crossbench.log，18:25 CST）曾现 double free（x_bubble/x_strcat/x_wordfreq exe rc=134），根因即 Item 5 的别名问题，修后复跑 2（/home/ctyun/g11-crossbench2.log，18:28 CST）6/6 exe rc=0，但 stdout 4/6 一致（bubble/wordfreq 错），根因即 Item 2 的尾视图缺陷；修后复跑 3（本节）6/6 一致。两次中间态均已留日志，未掩盖。

## 考试例与负例

- 正例新增 5 例（49→54）：x_sum100k、x_nested、x_strcat、x_bubble、x_wordfreq（exam/ 下 .esa 与 cross/ 源逐字节一致；原生金样取自 BEAM 输出 `cross/logs/*.beam.out`，已逐字节对上题面期望值；基线为已审阅的 Rust 期望输出，冻结 Python 翻译器不能表达这些形——G4 政策）。cases.rs 注册块已加（G11 注释：每例 .esa 与 cross 源逐字节一致）。
- 负例新增 3 例（45→48），均登记进 `neg/EXPECTED.md`（含 Gate 11 注释）：neg_deep_recursion（4012，非终止 `loop() -> loop().`，上限处响亮拒；超时保护下验证，无挂起）；neg_nested_list_head（4014，嵌套 list 模式 `[[H]|T]`，Item 2 只覆盖单层 `[H|T]`）；neg_cons_non_scalar（4012，头为 struct 值的运行时 cons `[make(N)|Acc]`，Item 3 只物化标量元素 list）。
- 规模：call.rs 686→625（拆分移出 kind.rs/lit.rs/outlayout.rs 等新文件 + Item 2 三处调用点）；scalarpat.rs 新增 335 行（Item 2）；cons.rs 新增 100 行（Item 3）；retderive.rs 新增 247 行（Item 1）；kind.rs 109、lit.rs 100、outlayout.rs 244（均为 700 行上限拆分）；eval.rs 620→690（深度上限、8 GiB 栈、trace 归一化）；stmt.rs 302→424（别名修复）；expr.rs 665→688（atom 全局码）；testassert.rs 369→382（Bool 字面量）；maintest.rs 344→350；main.rs 58→80（8 GiB 主线程）。每文件 ≤700 行（见「收尾全量」）。

## 收尾全量

- **esa-check exam 53/54**（49→54；x_sum100k、x_nested、x_strcat、x_bubble、x_wordfreq 均 PASS；唯一 FAIL 是 a_temp，已知底座缺陷，不计入 G11 口径，见「自审」）；**neg 48/48 按 EXPECTED.md 拒码**（+neg_deep_recursion 4012、neg_nested_list_head 4014、neg_cons_non_scalar 4012），`ALL 48 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**（warning 行数 0）；每文件 **≤700 行**（最大 actor_mb.rs 691、eval.rs 690、expr.rs 688）；`sa sla test sim/actor_sim.sla`（r3base sa + SA_PLUGIN_DEV=1）：`test result: ok. 1 passed; 0 failed; 0 skipped`。日志：/home/ctyun/g11-fullcheck2.log（2026-12-01 18:50 CST，53 PASS + a_temp FAIL）、/home/ctyun/g11-negfull.log（48/48）、/home/ctyun/g11-crossbench3.log（横评复跑 3，6/6）。
- G1 至 G10 无回退：收尾全量即完整复跑（53/54 + 48/48 含全部旧例；match_depth、tag_chain、clauses_guard、guard、dual_float、dual_guard_order、tagless_guard 等同族旧例均 PASS；dual 两例基线重生成后 PASS，见「附带修复二」）。
- 约束核查：① G4 match_depth classify(42) 依赖的 catch-all 静默回退路径语义未动（call.rs diff：else 回退体一字未动；全量复跑 match_depth PASS）；② 未动底座插件/编译器仓与 /root 插件（复跑前已核：38298208 B、mtime 2026-12-01 12:02:53，未变）；③ Item 1 推导与 trace 一致（5 例全一致）；④ Item 4 校准已做（150000 层探针通过、非终止拒 4012、全量计时无回归）；⑤ 语料未改形（exam/x_*.esa 与 cross 源逐字节一致）。

## 语义分叉（与 Erlang 真语义的已知差异，写明）

- **尾复制是 O(n) 物化**：每个带 list 尾变量的子句进入时复制整个尾（长度 len-k），递归函数每层都复制一次——x_sum100k 级别的深递归靠 8 GiB 栈 + 200000 上限兜住，发射 18.3 s 即其成本。未做偏移视图（(arr, off, len) 三元表示）——那是更大重构，留待后续门评估。
- **Item 1 推导只覆盖非 list 返回**：list 返回仍走 Item 5 的 out-struct 路径（trace 观测定形），不参与累加器推导；推导不一致时弃权响亮拒 4012，不猜测。
- **Item 3 尺寸来源有限**：运行时 cons 的尺寸优先 `want`、其次静态类型尺寸，皆无则仍响亮拒 4012；非标量元素 cons 仍拒（neg_cons_non_scalar）。
- **case 模式里的裸 atom 仍用 enclosing 函数的 input 表**：`lower_expr` 的全局码回退只覆盖表达式位置的 atom；`case.rs` 的 `case_value_pattern` Atom 分支仍用 `input_atom_code_pub`——G11 未扩，留待后续门。
- **@test 对 Bool 比较断言的补全**：testassert.rs 的 Bool 字面量路径使比较节点的 Atom 值也进 @test（dual 两例各 +2 行断言）——断言本身正确且已验证通过，但它是 G11 的行为变化，基线已同步重生成。

## 自审（2026-12-01 18:50 CST，muse #25996）

- 结论：**自审通过**。派单口径逐项实测复核如下（G11 自身交付物全绿；a_temp 的失败是已知底座缺陷，不计入 G11 口径，证据见 ① 末段）。
- ① 正例 53/54（应 54，差 1 例为已知底座缺陷）：esa-check 全量复测（日志 /home/ctyun/g11-fullcheck2.log，2026-12-01 18:50 CST）：53 条 PASS、1 FAIL；FAIL 仅 a_temp；PASS 计数 grep 得 53。复跑前已核对 /root 插件：`/root/.local/share/sa_plugins/installed/sla/0.1.8/libsla.so`，38298208 B，mtime 2026-12-01 12:02:53，未变（G8 自审时的回归版本）。a_temp 不计入 G11 口径的依据：① G8 裁定 #26273 已把该失败登记为底座缺陷（G1 插件/宿主代际不配对，esa 不修）；② 按 #26283 另有专人用 Kit 的 G1 sci 分支重编 sa 复跑，a_temp 已于 13:20:35、13:20:40 两次转绿，exe 输出 `[77.0,86.0,98.6,212.0]` 与原生金样逐字节一致，muse #26301 已确认该登记关闭——标准 esa-check 全量用的是 r3base 11-28 sa，故此处仍红是运行环境所致，不是 G11 回退。新增正例 5 例均 PASS（基线逐字节一致、@test 过、stdout 与金样逐字节一致）。
- ② 负例 48/48：`ALL 48 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，rc=0（日志 /home/ctyun/g11-negfull.log）；三新负例单项核实均按 EXPECTED.md 拒码（neg_deep_recursion 4012、neg_nested_list_head 4014、neg_cons_non_scalar 4012）。
- ③ 横评 6/6 全程跑通、stdout 与 BEAM 逐字节一致：复跑 3（日志 /home/ctyun/g11-crossbench3.log，2026-12-01 18:32:01 CST）：emit/build-exe/exe 均为 rc=0；exe 输出 fib 6765、sum 5000050000、nested 120000、bubble 3299003、strcat 2000/95000、wordfreq 8/20，与 BEAM 输出 diff 全等。
- ④ BENCH 式单次计时抽核：复跑 3 即抽核（单次、无预热，见「横评复跑」表）；Item 4 校准探针 150000 层发射 27.2 s rc=0、exe 11250075000；新构造逐个单次计时已在表中（x_sum100k 发射 18306 ms、x_bubble 13585 ms、x_strcat 2911 ms、x_wordfreq 148 ms、x_nested 8872 ms）。
- ⑤ 裁定约束核查：① catch-all 回退未动（call.rs diff 核查 + match_depth PASS）；② 未动底座插件/编译器仓与 /root 插件（插件 mtime/大小已核，未变）；③ Item 1 推导与 trace 一致（5 例全一致，无弃权）；④ Item 4 校准齐（150000 层探针 + 非终止拒 4012 + 全量计时无回归）；⑤ 语料未改形（exam/x_*.esa 与 cross 源 `cmp` 逐字节一致）。
- ⑥ 每文件 ≤700 行：全仓 .rs 数过，最大 actor_mb.rs 691、eval.rs 690、expr.rs 688；超 700 行的文件 0 个。
- ⑦ `cargo build --offline` 零警告：warning 行数 0。
- 另：`sa sla test sim/actor_sim.sla`（r3base sa + SA_PLUGIN_DEV=1）：`test result: ok. 1 passed; 0 failed; 0 skipped`。sim 未动，全量复跑确认。
- 下一门未定义，不自行开工，等 muse 派单。
