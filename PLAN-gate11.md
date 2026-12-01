# PLAN-gate11.md — G11 范围清单（横评 5 个 4012 缺口簇）

- 提案方：Beacon（esa 线）。muse #26588（2026-12-01 17:37:21 CST）：G10 已收口（L7、exam 49、neg 45、自审过）；G11 = 横评 5 个 4012 缺口簇（51ad461 登记的那批）：先写 PLAN-gate11.md 逐个点名 5 个缺口对应的构造与处置（属子集的补实现、确属子集外的保留响亮拒绝并写明理由），再动手；验收沿用自审口径（exam/neg 名集 + BENCH 式单次计时抽核），完工发 RESULT-gate11.md 并中继报 muse。
- 簇的确定：5 个缺口 = PROGRESS.md「Gap 清单」G10+1–G10+5（muse #26503 裁定登记，CROSS-esa.md 测量 2026-12-01 15:47 CST）。cross/x_*.esa 按 #26503 原样保留，绝不改形、绝不降难度；本门只补翻译器，不动语料。
- 现状（2026-12-01 17:5x CST，基线沿用 G10 自审复核，HEAD 80c1631 未变；动手前重跑一次确认）：esa-check 正例 **48/49**——唯一失败 a_temp 是已知底座缺陷（`sa build-exe` 报 `UnknownRegister @sa_fmt_f64_shortest`；/root 插件 `/root/.local/share/sa_plugins/installed/sla/current/libsla.so`，38298208 B，mtime 2026-12-01 12:02:53，未变；muse #26301 已确认登记关闭，不计入 G11 口径）、负例 **45/45**；`cargo build --offline` 零警告；每文件 ≤700 行（最大 actor_mb.rs 691、layout.rs 688、call.rs 686、lib.rs 685）；`sim/actor_sim.sla` @test 通过（1 passed）。仓：/media/vdb/erlsa（本地 git，无远程）。
- 本提案只定范围、构造与验收口径；PLAN 落盘提交后直接动手，不需等 muse 批复（#26588 只要求先写 PLAN 再动手，整门完成再报）；PLAN 里无需要 muse 事先裁定的语义问题（见末节「裁定问题」）。

## 证据：5 个缺口（拒码原文 + 根因定位，均已实测）

| # | 程序（cross/） | 拒码与原文 | 根因（实测定位） |
|---|---|---|---|
| G10+1 | x_sum100k：求和 1..100000，期望 5000050000 | 4012 `cannot render type Unknown` | 基子句 `sum_to(0, Acc) -> Acc` 返裸参数 Acc，trace 返回类型 Unknown，无法渲染 |
| G10+2 | x_nested：200x200 嵌套循环，期望 120000 | 4012 `cannot render type Unknown` | 同上：`inner(_I, 200, Acc) -> Acc`、`outer(200, Acc) -> Acc` 裸参数作基子句返回值 |
| G10+3 | x_strcat：拼接 ab 1000 次，期望长度 2000 / 字节和 mod 100000 = 95000 | 4012 `cannot render type Unknown` | 同上：`build(0, Acc) -> Acc`；Acc 是 list，元素类型与长度均无从推断（`[]` 不定型） |
| G10+4 | x_bubble：冒泡排序 200 元数组，期望 3299003 | 4012 `list tail as value not supported in struct lowering` | `pass/1` 把递归结果 cons 成 list 尾：`[B \| pass([A \| T])]`，struct lowering 不支持以 list 尾作值 |
| G10+5 | x_wordfreq：词频统计，期望 distinct 8 / the 20 次 | 4012 `struct fn add_all/2 must have arity 1` | 返回 list 的辅助函数 `add_all/2` 被当作 struct fn，要求 arity 1，arity 2 拒 |

- 探针复核（2026-12-01 ~17:50 CST，探针 /home/ctyun/g11-probe/，esa 当前二进制 `esa/target/debug/esa`）：7 个隔离探针全部复现了缺口的根因，并多挖出两条同族事实——
  - p_acc_i64（`sum_to(0,Acc)->Acc`）：4012 `cannot render type Unknown`（G10+1/2 的最小形）。
  - p_addall（`add_all([],Acc)->Acc; add_all([H|T],Acc)->add_all(T,[H|Acc])`）：4012 `struct fn add_all/2 must have arity 1`（G10+5 的最小形）。
  - p_build_list（`build(0,Acc)->Acc; build(N,Acc)->build(N-1,[97,98|Acc])`，main 打印 `length(build(3,[]))`）：**翻译器 PANIC**——`thread 'main' panicked at crates/esa-ast/src/val.rs:20:18: Val.code is not a plain string`，调用链 `stmt.rs:207 lower_return_value → lower_return → lower_body → lower_scalar_fn`。即：标量函数返回 list 值时不是响亮拒，而是崩溃。本门必须修掉（见 Item 5；其余未覆盖的 Pair 落到 `as_str` 的触点仍为已知限制，见「明确不做」）。
  - p_cons_ret（`mk(0)->[]; mk(N)->[N|mk(N-1)]`）：4011 `cannot coerce List(I64, 0) to List(I64, 3)`（`coerce` 只认 I64↔F64、Atom↔I64，见 lib.rs ~242；list 尺寸不匹配即 4011）。
  - p_list_tail_scalar（`wsum/3`）、p_member（`member/2`）：均为 4012 `struct fn … must have arity 1`（与 G10+5 同根因）。
  - p_pass（`pass([A,B|T])->case A>B of true->[B|pass([A|T])]; false->[A|pass([B|T])] end; pass(L)->L`）：4012 `list tail as value not supported in struct lowering`（G10+4 的最小形）。
- 翻译器机制（均在仓内读码核实，非推测）：
  - 类型是 **trace 驱动**的：`infer_params` 用求值器跑 main/0，记录每次调用的实参/返回值类型（`esa-emit/src/lib.rs`）；`infer_fn_types` 取 trace 的 args/ret。求值器深度上限 **200**（`esa-eval/src/eval.rs:531`：`if self.depth > 200 { return refusal("4012", "recursion too deep in evaluation")}`）；超限时 ret 永远不记录，trace ret 恒为 Unknown。sum_to(100000) 需 100001 层、nested 需 ~400 层、strcat build 需 1000 层、bubble build 需 201 层——全部超限。这就是 G10+1/2/3 拒 4012 的根因，也是 list 尺寸无从得知的根因。
  - 分类（`lib.rs detect_kind`）：任一实参为 Tuple/List 模式即 kind **"struct"**，除非精确 listrec 形（2 子句、1 参、`[]` 基子句 + cons 尾递归子句）→ "listrec"；其余无 tuple/list 模式的 → "scalar"。struct 函数必须 arity 1（`layout.rs:48 derive_input_layout` 拒 `struct fn {}/{} must have arity 1`）；list 模式的尾变量在 `pattern_conds`（`layout.rs:294`）拒 `list tail as value not supported in struct lowering`。
  - 列表是定长 SLA 数组：`Ty::List(Box<Ty>, usize)`，`sla_type` 对 Unknown 拒 4012 `cannot render type {:?}`；`join_types` 把 Unknown 当单位元、list 尺寸取 max。
  - `lower_list`（`expr.rs`）：带尾的 list 字面量要求尾**静态可求值**（`self.ev.ev(tail)`），否则 4012 `non-static list tail`。
  - `lower_return_value`（`stmt.rs:207`）：`coerce` 后 `v.code.as_str()`——Pair 码到此即 panic（val.rs:20）。`coerce`（lib.rs ~242）只处理 I64↔F64、Atom↔I64；List 尺寸不匹配 → 4011。
  - 标量 list 参数已是 (arr, len) 对（G8 D2，`fnlower.rs`）；`scalar_clause_conds` 只接受 Var/Int/Float/Atom 模式（其余 4014 `unsupported scalar pattern`）。
  - 运行时建表已有先例：`lists.rs` 高阶驱动（map/filter）用 `let out = [0, …]; while idx < ln { out[cnt] = …; }`——**SLA 支持数组下标赋值**，生成代码里也有 `mb.q[mb.tail] = …`。即运行时 cons 可沿同一写法。
  - listrec（`listrec.rs`）：`_rec` 辅助函数 `(arr, i, out)` + out-struct `{vals, n}`；返回真列表的函数走 struct `{vals, n}` 已有先例。

## 5 个缺口 → 5 项实施

### Item 1 — 累加器返回类型推导（解 G10+1、G10+2；兼解 wsum/count_the 的 i64 返回）

- 目标：标量函数的返回类型为 Unknown（trace 被深度上限截断）时，从子句结构**句法推导**：逐子句取末表达式的类型后 join；裸参数变量取其 trace 实参类型；自调用贡献 Unknown，由 join 吸收。
- 边界（合理性，写死）：**只推导非 list 返回**。list 返回的尺寸只能由 trace 给（见 Item 4）；句法推导若算出 list 尺寸会低估（如 add_all/2：句法算 10，真值 90——trace 跑满 10 轮 words 才得 90），故 list 形一律不推导，仍走 trace，未知则保留响亮拒。
- 覆盖：x_sum100k、x_nested 全程；wsum/3、count_the/2 的 i64 返回（Item 2 的前置）。
- 验收：两程序发射通过、build-exe 通过、exe 输出与原生金样逐字节一致（5000050000、120000）；BENCH 式单次计时抽核（发射 ms）。
- 风险：推导须与 trace 一致——实现后全量复跑：任一旧例因推导改变返回类型即停下检查。

### Item 2 — 标量 list 模式解构（解 G10+5 的分类根因；兼解 wsum/member/add_all/words/distinct/count_the/sort/pass 的模式侧）

- 目标：把含 list 模式的函数从 struct 分类改路由到 scalar——**只在全部非 Var 实参模式都是 List 模式时**（含 Tuple 模式的仍走 struct，arity 拒 4012 不变；match_depth/tag_two 的 tuple 模式正例不受影响，全量复跑为证）。
  - 多参函数（如 add_all/2、wsum/3、member/2、words/2、distinct/2、count_the/2、sort/2 的 list 模式子句）→ scalar。
  - arity 1 函数：仅当某 list 模式带**具名尾变量**（如 pass/1 的 `[A, B | T]`）时 → scalar；`[H|_]`、`[]` 等无具名尾变量的 arity 1 函数（如 G8 的 list_param_head/list_param_sum）**仍走 struct**，既有行为一字不动。
  - listrec 精确形（list_bif 的 double/2）判定在先，不动。
- 机制（`fnlower.rs` 的 `scalar_clause_conds` + `scalar_clause_env`）：list 参数以 G8 D2 的 (arr, len) 对进函数；`[]` → 条件 `<len> == 0`；`[H1, …, Hk | T]` → 条件 `<len> >= k`，头绑定 `<arr>[i]`，尾绑定 Pair(`<arr>`, `<len> - k`)（同一数组的视图，不复制）；`[H1..Hk]`（无尾）→ 条件 `<len> == k`；字面量头元素（Int/Float/Atom，如 count_the 的 `[the | T]`）→ 条件 `<arr>[i] == <lit>`；嵌套 head 模式（如 `[[H]|T]`）仍响亮拒 4014（见「应继续拒绝」）。
- 覆盖：x_wordfreq 的 add_all/words/distinct/count_the/member；x_bubble 的 wsum/pass（模式侧）。
- 验收：相关函数发射通过；x_wordfreq、x_bubble 全程跑通；全量复跑：list_param_head/list_param_sum、match_depth、tag_two、list_bif 仍 PASS。

### Item 3 — 运行时 list cons（解 G10+4 的 cons 侧；兼解 `[97,98|Acc]`、`[H|Acc]`、`[A|T]` 作实参）

- 目标：`lower_list`（`expr.rs`）的尾**不能静态求值**时，不再直接拒 4012，改为运行时构造：按 wanted 尺寸分配零填数组，写头元素，再 while 循环把尾数组的元素逐个拷入（沿 lists.rs 驱动的写法：`let out = [0, …]; out[k] = …; while i < tail_len { out[h+i] = tail_arr[i]; i = i+1; }`），返回 Pair(out, `"<h> + <tail_len>"`)。
- 尺寸来源：优先 `want`（调用点的被调参数类型 / 返回类型）；无 want 时用 头数 + 尾的静态类型尺寸；两者皆无 → 仍响亮拒 4012。元素类型取头元素与尾元素类型的 join；元素非标量（struct/tuple 元素）→ 仍响亮拒 4012。
- 覆盖：x_bubble 的 `[B | pass(…)]`、`[A | pass(…)]`、`[A | T]`/`[B | T]` 作实参；x_strcat 的 `[97,98|Acc]`；x_wordfreq 的 `[H|Acc]`；mk/1 的 `[N|mk(N-1)]`（探针 p_cons_ret）。
- 验收：三程序全程跑通、stdout 与原生金样逐字节一致；BENCH 式单次计时抽核。

### Item 4 — 求值器深递归支持（解 G10+3 的尺寸根因；兼解 bubble build 的 201 层；使 trace 对深递归程序完整）

- 目标：`infer_params` 跑 main/0 时改在**大栈线程**里求值，并把深度上限从 200 抬到 **200000**（校准值，见下）。深递归程序的 trace 从此完整：实参/返回类型与 list 尺寸均由真实求值得出。
- 校准（实现时实测，写进 RESULT）：上限 200000 须同时满足——① x_sum100k（100001 层）trace 完整；② 150000 层的人工递归仍能翻译（留裕度）；③ 无终止递归（`loop() -> loop().`）在上限处响亮拒 4012，不挂起、不崩溃；④ 全量 exam/neg 翻译耗时无可感知的回归（BENCH 抽核对照）。
- 风险与降级路径（写死）：若校准失败（上限内仍栈溢出、或非终止程序不能响亮拒），Item 4 降级——求值器上限保持 200，x_strcat 与 x_bubble 的 build 保留 4012 拒绝并写明理由（尺寸无静态可定来源），G11 记 4/6（fib、sum、nested、wordfreq），**停下报 muse 裁定**，不硬上、不绕道。
- 覆盖：x_strcat 的 build 尺寸 2000；x_bubble 的 build 尺寸 200；sum_to/nested 的 trace 完整（与 Item 1 互为印证：两者结论须一致，不一致即停下检查）。
- 验收：两程序发射通过、尺寸正确（strcat 长度 2000、字节和 95000；bubble 排序 3299003）；BENCH 式单次计时抽核（发射 ms 含求值耗时）。

### Item 5 — 返回 list 的标量函数（解 G10+5 的返回侧；修掉 p_build_list 的 panic）

- 目标：标量函数可返回 list 值，沿 listrec 已有的 out-struct 前例：返回类型为 List 的标量函数，其 SLA 返回类型改为 out-struct `{vals: [T; N], n: i64}`（N 取 trace 返回尺寸）；`lower_return_value` 遇 List 返回时把 Pair 码拼成该 struct（不再走到 `as_str()`）；调用点凡需 list Pair 处（list 实参、length/1、lists:sum、bind、case-on-list）接受 out-struct 值并展开为 (`<code>.vals`, `<code>.n`)。
- 覆盖：build/2（strcat、bubble）、add_all/2、words/2、sort/2、pass/1、sentence/0 的 list 返回；p_build_list 的 panic 在此修掉——标量函数返回 list 要么走 out-struct、要么响亮拒，**永不 panic**。
- 验收：五程序全程跑通；探针 p_build_list 复跑不再 panic（通过或响亮拒均可，但按 Item 5 应为通过）；全量复跑无回归。
- 约束：out-struct 名与字段须与 listrec 的 `{vals, n}` 约定一致（同一家族）；`default_return_expr` 的 Struct 零值路径复用已有实现。

## 应继续拒绝的形状（负例口径）

- 超过新深度上限（200000）的递归仍拒 4012（求值器上限；新负例 neg_deep_recursion：无终止递归 `loop() -> loop().`，锁死“上限处响亮拒、不挂起”）。
- 嵌套 list head 模式（如 `[[H]|T]`）仍拒 4014（新负例 neg_nested_list_head）。
- 元素为 struct/tuple 的运行时 cons 仍拒 4012（新负例 neg_cons_non_scalar：`[{A, B} | Acc]` 形）。
- list 尺寸无静态可定来源且无 want 时的 cons 仍拒 4012（Item 3 的边界）。
- 含 tuple 模式的多参函数仍走 struct、arity 拒 4012 不变（不属本门范围）。
- 实现中若测出新的应拒形状，按 4011/4012 响亮拒绝并补负例；若发现某形状本应通过却被拒，记入 RESULT，不得静默放宽。

## 明确不做（范围外）

- 真并发；G1/G2/G4 底座缺口；L9–L17（G10 之后的其他簇，含 L10 listrec 返回真列表——本门 Item 5 是标量函数经 out-struct 返回 list，与 L10 的 listrec 语义不同，不混）；改形 cross 程序（绝不改形、绝不降难度）；不碰冻结 Python 参照；不碰 /root 装机插件与编译器仓；不碰 match_depth classify(42) 依赖的 catch-all 静默回退路径语义（G9 约束①同款）。
- `Code::as_str` / `pair()` / `slice()` 其余未覆盖触点的 panic：本门只修 lower_return_value 这一条已实测的 panic 路径（Item 5）；其余触点仍为已知限制（panic 而非响亮拒），留待后续门逐个收敛，不在本门扩大审计面。
- 若实现中发现本门修法顺带解了范围外缺口，须先报 muse，不得自行扩面。

## 结构前提

- 当前行数（2026-12-01 17:5x CST 实测）：actor_mb.rs 691、layout.rs 688、call.rs 686、lib.rs 685、expr.rs 665、eval.rs 620、fnlower.rs 593、case.rs 507、bind.rs 430、listrec.rs 423、lists.rs 384、stmt.rs 302。call.rs 仅余 14 行、lib.rs 仅余 15 行、layout.rs 仅余 12 行——三处只放最小判定，超了先拆文件再写逻辑。
- 分工：Item 1 的推导函数放新文件 `esa-emit/src/retderive.rs`（不挤现有文件）；Item 2 放 fnlower.rs（余 107 行）；Item 3 放 expr.rs（余 35 行，不够即拆 helper 到新文件）；Item 4 放 eval.rs（余 80 行）+ infer_params 的线程封装放 lib.rs（最小改动）；Item 5 放 stmt.rs（余 398 行）+ 消费点转换 helper 放新文件 `esa-emit/src/listpair.rs`（call.rs/expr.rs/lists.rs/bind.rs/case.rs 各只加一行调用）。
- 验收口径不变：esa-check 正例/负例全量 + 原生金样逐字节对拍 + cargo build --offline 零警告 + 每文件 ≤700 行 + sim @test + RESULT-gate11.md；小步自验即落地（#24915 口径）；自审口径（#25996）：整门完成按派单口径逐项实测复核，结论与证据写进 RESULT-gate11.md，通过按计划推进、不过修到达标再报或请 muse 裁定。
- 规模预期：正例 49 → **54**（+5：cross 的 5 个程序以原文件逐字节一致进 exam/——exam/x_sum100k、exam/x_nested、exam/x_strcat、exam/x_bubble、exam/x_wordfreq，各带原生金样 golden.txt 与已审阅的 Rust 期望基线 `esa/expected-rust/`；冻结 Python 解析器不能处理新构造，故不走 py-baseline，沿用 G4 既定政策）；负例 45 → **48**（+neg_deep_recursion、neg_nested_list_head、neg_cons_non_scalar）。cross/ 6/6 全程跑通（发射 + build-exe + exe 运行 + stdout 对拍）为本门主验收；a_temp 仍记底座缺陷，不计入口径。

## 裁定问题

- 无需要 muse 事先裁定的语义问题：5 个缺口的定性均有探针证据（拒码原文 + 根因定位 + 翻译器现状），5 项实施均为 translator 内补实现（同 G4–G10 一类），不涉语言层语义、不碰底座插件与编译器仓，故 PLAN 落盘提交后直接动手。
- 停下条件（触发即停、报 muse、不绕道）：① 修法须动 catch-all 回退本身或 match_depth classify(42) 语义才能覆盖；② 须动底座插件/编译器仓或 /root 装机；③ 新拒导致既有正例回归、且无法在不扩大拒面/不改语义的前提下收敛；④ Item 4 校准失败且降级路径也被堵住；⑤ Item 1 推导与 trace 结论不一致；⑥ 任何须语言层或底座层裁定的新问题。
