# RESULT-gate33.md — G33 嵌套列表序比较（静态长形）

- 总判：**G33 通过**（自审通过）
- 派活：muse #32855（2026-12-05 01:02:14 CST）
- PLAN 批准：muse #32855（同条消息批准 PLAN eaf027b；范围只做嵌套序比较，mk/param/var 与原子元素序比较不碰；list_eq.rs 现 645 行、离 700 上限近，序比较实现放不下就拆新模块）
- 范围定层：muse #32393（G32 时定夺）——只落静态长形（字面量与 [A] 形）；mk/param/var 直接形继续响亮拒 4012，登记为后续项（通解改 Pair 表示，独立一门）
- HEAD 链：31e9b8c（G32 RESULT）→ 4065849（no-cache 实现）→ eaf027b（G33 PLAN）→ 3af16ee（RESULT-nocache）→ a989bd6（RESULT-nocache §4 更正）→ 8120ae8（G33 实现，2026-12-05 02:03:31 CST）→ （本文件提交）
- 自审：Beacon 自审（用户令，muse #25996）；通过后按计划推进，不等 muse 逐项验收

## 验收四数

| 项 | 结果 | 证据 |
|---|---|---|
| 正例 exam | **163/164**（仅 a_temp FAIL） | /home/ctyun/g33-exam-full.log（2026-12-05 02:07–03:10 CST） |
| 负例 | **72/72** 均按预期码拒绝 | 同上，"ALL 72 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| 普查 census | **89/89** | /home/ctyun/g33-census.log（2026-12-05 03:13:56–03:47:55 CST） |
| 横评 cross | **9/9** 与 BEAM 逐字节一致 | /home/ctyun/g33-cross.log（做完 2026-12-05 03:58:58 CST） |
| cargo | 零警告 | 构建 34.06s（esa-emit + esa-runner + esa-cli，全 0 警告 0 错误） |
| 文件行数 | 每源文件 ≤700 行 | list_eq.rs 651、lib.rs 658、nest_ord.rs 193、cases.rs 493、expr.rs 692、print.rs 700（后两者未动） |

a_temp 按已知底座缺陷（UnknownRegister @sa_fmt_f64_shortest）排除在正例口径外（Kit 同代 sci 构建下两次转绿；muse #26301 已关闭该登记）。

## 落地范围（按 #32855 / #32393）

- `<`、`=<`、`>`、`>=` 作用于嵌套列表：普通元素 + Bytes 元素，任意深度，字面量与运行时 `[A]` 形。
- 新正例 3 个（各含 .esa + BEAM 金标 golden.txt + 已祝福的 esa/expected-rust/*.sla 基线）：
  - `list_nest_ord`（12 输出）：字面量深嵌套（`[[[1]]] < [[2]]]`）、三重嵌套、内层不等长前缀形（`[[1,2],[3]] < [[1,2],[3,0]]`）、内层 int/float 混元（`[[1]] < [[1.5]]`、`[[2.5]] > [[2]]`）、List 对非 List 项序折叠（`[[1]] > [1]`）。
  - `list_nest_ord_bytes`（9 输出）：Bytes 内层字面量、双内层 Bytes、内层不等长 Bytes 前缀、`[A]` 参数形 `f(A,B) -> [[A]] < [[B]]`。
  - `list_nest_ord_rt`（8 输出）：运行时 `[A]` 参数形 `f(A,B) -> [[A]] < [[B]]` 与 `g(A,B) -> [[A]] >= [[B]]`，含跨调用 int/float 混元（`f(1,1.5)`、`g(1.5,1)`）。
- 负例 73 → 72：退役 `neg_nest_ord`、`neg_nest_bytes_ord`（G32）与 `neg_list_ord_nested`（G29，三者同形，见下）；新增 `neg_nest_ord_mk`、`neg_nest_ord_bytes_mk`（mk 直接形仍拒 4012）。
- 普查 78 → 89：G32 的 78 个基线探针 + 11 个新 `q_nest_ord_*` 探针（深嵌套、前缀形、Bytes 内层、int/float 混元、List 对非 List 折叠、`[A]` 形、双内层、Bool 内层、mk 拒、param-var 拒、atom 拒）。

## 实现（提交 8120ae8）

- 新文件 `esa/crates/esa-emit/src/nest_ord.rs`（193 行）：`lower_list_nest_ord` / `emit_nest_ord` / `emit_nest_ord_elem`。`lower_list_nest_ord`：List 对非 List 元素类型按 Erlang 项序折叠（list 高于一切非 list 元素，低于 bitstring/Bytes）；双 List 先取 shape（失败则不发代码，拒因映射为序比较口径的 4012），再物化，发 `let ord = 0;`，调 `emit_nest_ord`，最后按运行时外层长度做前缀规则（与平路同形）。`emit_nest_ord`：按静态外层下标全展开（跳过 k >= rlen），每层末按静态内层长做前缀规则。`emit_nest_ord_elem`：Scalar 对经 `list_elem_ord`（数 coerce、Bool、Bytes 走 `bytes_cmp`、num-atom 折叠；原子对原子拒 4012）；List 对递归；List 对 Scalar 按项序折叠。每个步骤均由 `if (ord == 0)` 守卫——与 G32 的 `res = false` 不同，序比较赋值非幂等，已决结果不可覆写；全展开，无 while 循环。
- `esa/crates/esa-emit/src/list_eq.rs`（645 → 651 行）：`lower_list_ord` 顶部挂钩（与 `lower_list_eq` 的 G32 挂钩同形）：任一元素类型为 `Ty::List` 即走 `lower_list_nest_ord`，否则走平路三向 walk；`list_elem_ord` 与 `list_ord_refusal` 改为 `pub(crate)` 供新模块调用。`lower_list_eq` / `lower_list_exact` 未动。
- `esa/crates/esa-emit/src/lib.rs`（657 → 658 行）：加 `pub mod nest_ord;`（字母序，在 `nest_shape` 之前）。
- `esa/crates/esa-runner/src/cases.rs`（479 → 493 行）：G33 块注册 3 个新正例（161 → 164），插在 G32 块之后、`v` 之前（避开 G32 的嵌套 bug 前例）。
- `neg/EXPECTED.md`：退役三件（条目删除；Gate 32 备注两件与 Gate 29 备注一件各加 "RETIRED (G33)"）；新增 `neg_nest_ord_mk`、`neg_nest_ord_bytes_mk`（均 4012）及 Gate 33 备注；删除 `neg/neg_nest_ord.esa`、`neg/neg_nest_bytes_ord.esa`、`neg/neg_list_ord_nested.esa`。

## 设计偏差：PLAN §4 的 A+B 字面写法不可行，改用 G32 式递归发射器

- PLAN §4 候选 A（`list_elem_ord` 加 List 臂）+ B（运行时循环 + 静态内层长）按字面写不出：`list_elem_ord` 只收类型与代码串、无 shape；运行时循环下标无法在任意深度选静态内层长（探针含 3 层 `[[[1]] < [[2]]]`）。
- 正确设计（即本门实现）：G32 式 shape 携带递归发射器，按静态下标全展开，`if (ord == 0)` 守卫（与平路 `while ord == 0` 同早退语义），Scalar 对只在叶节点调 `list_elem_ord`；`list_elem_ord` 保持 `&self`、标量专用（不加 List 臂）；`list_ord_refusal` 改为 `pub(crate)` 供新模块复用。`list_eq.rs` 改动仅为 `lower_list_ord` 内路由钩（数行，落在 55 行预算内）。新模块是 muse #32855 明示的拆分要求（list_eq.rs 离 700 上限近）。
- Rank 折叠：List 对标量按 Erlang 项序折叠（list > number/atom/Bool；list < bitstring）；Bytes 对 int 混元内层拒 4012（沿 G32 平路口径，探针 `q_nest_bytes_mixed` 锁定）。

## 门内修的三个实测问题

### 1. 新正例 `list_nest_ord_bytes.esa` 末行少一个 `]`（起草笔误，erlc 发现，发射前修复）

- 现象：BEAM 金标生成时 `list_nest_ord_bytes.erl:14:50: syntax error before: ')'`。末行 `io:format("~p~n", [[[<<"a">>]] >= [[<<"b">>]]).` 少一个 `]`（以 `.` 结尾的行漏了 arg-list 的闭括号；以 `,` 结尾的同形行无此问题）。
- 修复：末行补为 `[[[<<"a">>]] >= [[<<"b">>]]]).`。重跑 erlc rc=0，9 行金标与预期逐行一致（true×7、false×2）。未进入任何提交。

### 2. 负例不是 PLAN 写的 73 而是 72——G29 的 `neg_list_ord_nested` 也随门退役（全量前冒烟发现，补丁内修）

- 现象：单跑 `esa-check neg` 时 `neg_list_ord_nested FAIL: translated successfully, expected refusal ERLSA-4012`；其余 72 件均按预期码拒绝。`neg_list_ord_nested.esa` 是 `[[[1]] < [[2]]]`——与新正例 `list_nest_ord` 首行同形，是 G29 为嵌套序比较立的原始边界标记；G32 立的 `neg_nest_ord` / `neg_nest_bytes_ord` 是同一边界的复写。PLAN 只算了 G32 的两件退役，漏了 G29 这一件。
- 修复：退役 `neg_list_ord_nested`（条目删除，Gate 29 备注加 "RETIRED (G33)"，文件删除）。重跑 `esa-check neg`：**"ALL 72 NEGATIVE CASES REFUSED WITH EXPECTED CODES"**，rc=0。验收负例数以实测 72 为准，PLAN 的 73 在此更正（正例 160→163 不变）。

### 3. 普查探针 `q_nest_ord_var_param` 初版测的不是 param 边界（普查分析时发现，探针修正 + 单探针重跑验证）

- 现象：普查轮内 `q_nest_ord_var_param`（`f(X) -> Y = X, Y < [[2]]`，调用 `f([1])`）PASS，EXE true == BEAM true。根因：`f([1])` 传的是**平列表**，Y 的元素类型为 I64、对方为 List——比较在 `lower_list_nest_ord` 顶层即按项序折叠（非 list < list），根本走不到 `nest_shape`，测不到 param 边界。G32 的 `q_nest_var_param` 同状（其日志亦为 EMIT rc=0 PASS；RESULT-gate32.md 称其"响亮拒 4012"与该门日志不符——此处据日志更正，G32 的该探针在两门均以折叠通过，无回归）。
- 修复：调用改为 `f([[1]])`（传嵌套列表，Y 与对方元素类型均为 List，必须走 `nest_shape`）。单探针重跑（BEAM + esa emit，日志 /home/ctyun/g33-census-q_nest_ord_var_param-rerun.log）：BEAM 打印 true；EMIT rc=2，`[ERLSA-4012] ordering comparison on lists not supported`——param 边界锁定。普查日志内该探针的旧行（折叠通过）作废，以重跑为准；探针文件已修正。折叠行为本身由 `q_nest_ord_flat` 覆盖（`[[1]] > [1]` true、`[[1]] =< [1]` false、`[1] < [[1]]` true）。

## 普查细目（89/89）

- 78 个 G32 基线探针：无回归；其中 `q_nest_ord` 与 `q_nest_bytes_ord` 由 G32 的 EMIT 4012 **翻为通过**（EXE 与 BEAM 一致，true）——为 G33 落地之预期效果。`q_nest_var_param`（G32 探针）在两门均以折叠通过（见上）。
- 11 个新 `q_nest_ord_*` 探针：9 个通过（EXE 与 BEAM 逐字节一致：deep、prefix、bytes、mixed_num、flat、rt、two、bool、ord 本体）；3 个按预期码拒绝（`q_nest_ord_atom`、`q_nest_ord_mk` 4012，及修正后的 `q_nest_ord_var_param` 4012，见上）。
- 10 个预期拒绝探针均按预期码拒绝（普查日志内）：`q_dual_arith_andalso` 4011；`q_list_eq_bytes_mixed`、`q_list_ord_atom`、`q_nest_mixed_static_runtime`、`q_nest_mk`、`q_str_exact_mixed`、`q_str_guard_eq`、`q_str_guard_ord`、`q_nest_ord_atom`、`q_nest_ord_mk` 4012——其中 8 件 G32 旧件已逐件核对 G32 日志，码与行为均不变，无回归。
- 锁定值：`q_dual_arith_atom` EXE rc=117 + PANIC 501（G27 锁定值）；`q_dual_slice` BEAM `badmatch "ab"` 崩溃，EXE true|true| rc=0（G27 前例）；`q_str_empty` BUILD-EXE rc=1 "Cannot infer empty array literal type"（已知空表推断缺口，G32 同状，无回归）；`q_nest_bytes_mixed` 拒 4012（Bytes/int 混元，G32 平路口径）。
- **普查目录改到 /media/vdb**：普查起跑时根盘 `/` 仅 4.2G 可用（exam 轮内由 5.8G 降至 4.2G）；G32 式普查产物约 3.2G，若仍放 /home/ctyun 将跌破 3G 守卫线。普查工作目录改在 /media/vdb/g33-census/（224G 可用），日志仍在 /home/ctyun/g33-census.log。G32 的 78 个探针 .esa 原样复制 + 11 个新探针；g33-run.sh 由 g32-run.sh 改路径而来。根盘门末 4.9G，守卫线上，全程未触发守卫线报告。
- 普查 89 = 77 通过 + 11 预期拒绝（含修正后的 var_param）+ 1 锁定 BUILD-FAIL（q_str_empty）；按 G32 计数口径（每探针行为符合预期即计入）为 89/89。

## 横评（9/9）

- x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq 全部 STDOUT byte-identical，0 DIFFERS。
- 注：cross 脚本首尾行的 "G30 cross sample" 陈旧标签已在本门修正为 "G33 cross sample"（g33-cross.sh）；日志文件为 g33-cross.log（做完 2026-12-05 03:58:58 CST）。

## 插件钉版（门首门末两次核对一致）

- 隔离 HOME /home/ctyun/g16-home 下 `.../installed/sla/current/libsla.so`：
  - 门首（实现前）与门末（2026-12-05 04:05 CST）两次核对一致；
  - 38718624 B、mtime 2026-12-04 14:54:49、md5 `f6880394e0a624e48fac67fe488f3b5f`、sha256 `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`（钉版 87b451bc）。
- 门中普查日志头与横评日志头另各有一次复核一致（sha 相同）。G33 全程未换插件；muse #32827 的 8bd91799 是 no-cache 线的验收口径，与 G33 无关，未混用。

## 登记项（G33 新增 + 承接）

- **一般运行时嵌套列表（mk/param/var 直接形）仍拒 4012**（muse #32393 定夺，登记为后续项）：通解改 Pair 表示，threading 内层长度（独立一门的活）。宁拒勿错。本门新增锁定：`neg_nest_ord_mk`、`neg_nest_ord_bytes_mk`、普查 `q_nest_ord_mk`、修正后的 `q_nest_ord_var_param`。
- **原子元素序比较仍拒 4012**（muse #31577：无运行时 code→rank 表）：普查 `q_nest_ord_atom`（`[[[a]] < [[b]]]`）锁定；平路 `q_list_ord_atom` 同状。
- 嵌套/原子/混元列表 `=:=` 除 G32 落地的静态长形外仍拒 4012；`neg_nest_param`（参数直接形相等）仍拒 4012，未动。
- t18 底座残留：结构体字面量直接返回含 Bytes 数组仍段错误（rc=139，新插件下实测，G31 登记）——只登记。
- Bytes 打印 4013 / List(Bytes) 打印 4013（底座项，muse #31435/#31536 路由 Kit 补 bytes_to_str）。
- 空列表字面量类型推断缺口（`""` 亦撞此缺口，G30 登记；`q_str_empty` BUILD-EXE rc=1 为其表现）。
- 承接既往保留：Tri 无守卫转发 4011；BL 收 int 4011；单函数混 binary+string 调用点（需语言层裁定）；rank 完备检查保守拒收（q_d7 仍 4012）；trace 只见已求值调用点；cons 带尾分支的混合字面量发射；h 保留名（编译器侧，muse #29861）；maps:get 3 层以上嵌套浅拷贝（muse #30671 已关闭为登记不修）；`q_dual_arith_atom` 的 BEAM 侧输出本身不稳定（VM crash 冲刷时序，EXE 侧稳定，G27 已述）。
- **G32 文档一处更正**：RESULT-gate32.md 普查节称 `q_nest_var_param` "响亮拒 4012"，与其门日志不符——该探针在 G32 日志中为 EMIT rc=0、EXE false（折叠通过），G33 日志同状。已据两门日志更正如上；不影响 G32 结论（该探针本就不是负例）。

## 盒况备注（门末）与占场释放

- 门末盒况（2026-12-05 04:05 CST）：负载 1.60/2.43/2.30，可用内存 11202M；根盘 `/` 4.9G 可用（守卫线上，门末由 3.5G 回升）、/media/vdb 219G 可用；监听 `beacon-relay-listen.service` active（Main PID 300247，自 04:01:39 CST）。
- no-cache 线（另一工，与 G33 互不干扰）：其 T2/T3 重跑用的是 4065849 原始二进制（/media/vdb/nocache-probe/esa-4065849，02:29 构建），未用含 G33 的树——G33 提交 8120ae8（02:03:31）未污染其验收；其 RESULT-nocache §4 更正（a989bd6，03:02:07，muse #32995）已在链上。
- G33 重活已全部跑完（exam、普查、横评），盒上无 G33 进程。**占场释放：下一重活可拉起。**门末盒上有他路重活在跑（ctyun 的 sci-jsonbench zig build，03:59 起；sa_plugin_sla-53c 插件构建，04:05 起）——非 G33 的活，不干预，按 #28844 计入盒况。
- 报告：进程已起 #32940；完工汇报随本文件发 muse。
