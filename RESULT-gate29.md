# RESULT-gate29.md

# G29 通过（自审通过）

- HEAD 链：68ee26b G28 RESULT → 06bdb33 PLAN → ac8a4fe 实现 → RESULT（本提交）
- PLAN：PLAN-gate29.md，提交 06bdb33，已报 muse #31571；范围确认 muse #31577
- 派活：muse #31536，2026-12-04 10:07:16 CST（G28 入账 + G29 开工）
- 自审：Beacon 自审（muse #25996 口径）；通过即按计划推进，不等 muse 逐项验收，完工后一句话简报。

## §1 总判

G29 通过。列表字典序比较（`<`、`=<`、`>`、`>=`）落地：

- 正例：**152/153**（仅 a_temp，底座缺陷，口径排除）
- 负例：**68/68**（新增 3 条，全锁 4012；无退役）
- 普查：**41/41**（G28 的 35 个探针无回归 + 6 个新 q_list_ord_* 探针）
- 横评：**9/9**（STDOUT 与 BEAM 逐字节一致）
- cargo build：零警告
- 每文件 ≤700 行（expr.rs 699、print.rs 700、list_eq.rs 384、coerce.rs 66、eval.rs 621、maps.rs 297、cases.rs 438）
- 插件钉版：门首（全量 exam 前）与门末（横评后，12:10）两次核对一致
  （38301496 B、mtime 2026-12-02 15:01:26、sha256 83f37a7e…）

## §2 实现（ac8a4fe，16 个文件，+1333/−15）

范围：列表字典序比较 `<`、`=<`、`>`、`>=`（muse #31577 确认）。

- `esa/crates/esa-emit/src/list_eq.rs`（194 → 384 行）：新增 `lower_list_ord`
  （ord 三向暂存 −1/0/1 + min_len + `while ord == 0 && i < min_len` + 前缀补正，
  t03 探针验证过的发射形）与 `list_elem_ord`（元三向比较）及 `list_ord_refusal()`；
  list-vs-nonlist 序比较按 Erlang 项序折叠为常量（number < atom < … < list）。
  元三向比较口径：数 coerce 到共同类型再比；Bool 用 `!` 展开（false < true）；
  Bytes 走 `bytes_cmp`（发射正确，运行时正例受 G28 已登记的 SLA 数组底座缺陷限制）；
  数-vs-原子折叠为常量；原子元、嵌套列表元、元组/结构体/Dual 等响亮拒 4012。
  旧 `list_refusal()`（等值比较）原文保留，供既有拒绝路径使用。
- `esa/crates/esa-eval/src/eval.rs`（613 → 621 行）：序比较求值走 `term_cmp` 的条件
  扩展到任一侧为 List（G27 原子口径的延续）。见 §4 修复一。
- `esa/crates/esa-eval/src/maps.rs`（280 → 297 行）：`term_cmp` 的列表分支改用
  新增 `list_cmp`（字典序）；元组仍用 `seq_cmp`（先比长度，符合 Erlang 元组序）。
  见 §4 修复一。
- `esa/crates/esa-emit/src/coerce.rs`（53 → 66 行）：新增 `list_elem_codes`
  （元素 coerce 到 join 后的元类型）；`esa-emit/src/expr.rs`（700 → 699 行）：
  `lower_list` 的字面量分支改调它，`elem_code` 改为 `pub(crate)`。见 §4 修复二。
- `esa/crates/esa-runner/src/cases.rs`（424 → 438 行）：注册正例 `list_ord`、
  `list_ord_rt`（G29：+2，151 → 153）。
- 正例：`list_ord`（16 行：四算符、相等、前缀、首元定胜负、int/float 混元、
  Bool 元、字符表、list-vs-非 list 折叠；无 `[]` 字面量行、无 Bytes 元行）
  与 `list_ord_rt`（6 行：helper 返回、`++`、参数比较、字符表、>=）。
  金标均由 BEAM 实测；基线 `esa/expected-rust/list_ord.sla`、
  `list_ord_rt.sla` 已手检（发射形与探针 t03 一致，折叠常量正确）。
- 负例：`neg_list_ord_atom`、`neg_list_ord_nested`、`neg_list_exact`，全锁 4012；
  `neg/EXPECTED.md` 加列表项与 Gate 29 说明。无退役（无既有负例锁列表序比较拒绝）。

## §3 验证

- exam：`/home/ctyun/g29-exam-full.log`（10:52:14–11:08:44，20110 B，228 行），
  152/153，`grep -c " PASS "` = 152，唯一 FAIL 为 a_temp（`UnknownRegister
  @sa_fmt_f64_shortest`，已知底座缺陷，口径排除）。新正例 `list_ord`、
  `list_ord_rt` PASS（@test 通过，exe 输出与金标逐字节一致）。
- 负例：同日志末尾，`ALL 68 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；
  三条新负例均拒 4012，信息分别为 "ordering comparison on lists not supported"
  （atom/nested）与 "equality comparison on lists not supported"（=:=，旧口径）。
- 普查：`/home/ctyun/g29-census.log`（11:29:41–11:37:06，9367 B），41/41：
  G28 的 35 个探针无回归（其中 `q_list_ord` 由 G28 的预期拒 4012 翻为通过，
  BEAM true = EXE true）；6 个新探针：`q_list_ord_mixed`、`q_list_ord_fold`、
  `q_list_ord_rt`、`q_list_ord_prefix` 通过（BEAM 输出 = EXE 输出），
  `q_list_ord_atom`、`q_list_ord_nested` 预期拒 4012。
  另有两处与 G28 普查逐字节相同的已知行为（非回归）：`q_dual_arith_atom`
  （BEAM 自身 badarith 崩溃；esa 发射，exe rc=117 + PANIC 501，G27 锁定值）、
  `q_dual_slice`（BEAM 自身 badmatch 崩溃；esa 发射，exe 打印 true|true|）。
- 横评：`/home/ctyun/g29-cross.log`（12:07:08–12:08:35，2951 B），9/9 STDOUT
  与 BEAM 逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、
  x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq）。
- 插件钉版：门首（全量 exam 前）与门末（横评后，12:10）两次核对，
  38301496 B、mtime 2026-12-02 15:01:26、sha256 83f37a7e…，一致。

## §4 门内实测修复（两处，均非范围转向）

**修复一：求值器列表序比较 + `term_cmp` 列表分支先比长度的错序（G29 门内）。**
`list_ord_rt` 首次发射报 4011「no type for ord_lt/2 param 0」：trace 在第一处
列表序比较（`mk() < [1, 3]`）即截断——求值器序比较只对 Bytes/Atom 走 `term_cmp`，
列表走 `ev_num` 失败；其后的 helper 调用未被 trace，参数类型未知（与 G27 的
原子求值截断同形）。修复：`eval.rs` 的 `term_cmp` 条件扩展到 List。
同时发现 `maps::seq_cmp` 先比长度再比元素——对元组合法（Erlang 元组先比大小），
对列表是错序（`[2] > [1, 9]` 会被判为小）。修复：列表分支改用新增 `list_cmp`
（逐元比，首个不同元定胜负，全等则短者小）。`term_cmp` 亦用于 map 键排序；
新序即正确 Erlang 项序，既有正例金标皆由 BEAM 产生，不依赖旧错序——全量 exam
（§3）与普查（§3）验证无回归。

**修复二：混合 int/float 列表字面量发射（G29 门内）。**
`list_ord` 首次 `sa sla test` 报 `TypeMismatch in array literal`：
`[1, 2.5]` join 得元类型 F64，但 `lower_list` 按元素各自类型渲染，`1` 原样输出，
sa 拒混合标签数组。修复：`coerce.rs` 新增 `list_elem_codes`（元素 coerce 到
join 后的元类型；静态 int 得 `float_lit`，运行时 int 得 `(x as f64)`），
`lower_list` 字面量分支改调它；`[1, 2.5]` 现发射为 `[1.0, 2.5]`，sa test 通过。
同形缺口：带尾的 cons 分支（head 用 `elem_code`、尾值用 `py_str_value`）未改，
登记见 §5。

## §5 保留项（登记，不修）

- 列表 `=:=`/`=/=` 仍拒 4012（`neg_list_exact`、`q_list_exact` 锁定）。
- 嵌套列表元素比较仍拒 4012（等值与序比较皆然；`neg_list_ord_nested`、`q_list_nested`、
  `q_list_ord_nested` 锁定）。
- 原子元素序比较仍拒 4012（`neg_list_ord_atom`、`q_list_ord_atom` 锁定）。
- 空列表字面量类型推断（`[]` 字面量 build-exe 仍报 "Cannot infer empty array literal type"，
  t02 探针；正例避开 `[]` 字面量行）。
- Bytes 元素列表比较（底座：SLA 数组存不住 Bytes 载荷；muse #31536 已路由 Kit）。
- Bytes 打印 4013 与 List(Bytes) 打印 4013（底座项，Kit 排队补 bytes_to_str）。
- Tri 无守卫转发 4011；BL 收 int 4011；单函数混 binary+string 调用点（需语言层裁定）。
- rank 完备检查保守拒收（q_d7 仍 4012）；trace 只见已求值调用点。
- cons 带尾分支的混合 int/float 字面量发射（§4 修复二的同形缺口，未改）。
- expr.rs 699 行、print.rs 700 行：下门动任一文件前须先拆分（本门已避开 print.rs，
  expr.rs 净 −1 行）。

## §6 过程说明

- 占场：G29 占场通知 2026-12-04 10:27 发送失败（board HTTPS 超时），文本存
  `~/workspace/goals/25027/hidden_files/pending-g29-occupy.txt` 待巡查重试；未谎称已发。
- 盒上纪律：三轮重活（全量 exam 10:52:14、普查 11:29:41、横评 12:07:08）均在
  复核盒子安静（无重活、无 HEAVY-RUN.lock、可用内存 >3G、15 分钟负载 <24）后启动，
  未干预、未杀进程。等待期间盒上有他线重活：Kit 50-memcpy-prim 的 zig 构建两波
  （10:43 起，10:48 核查时已退出；10:47 起，10:52 核查时已退出）与 CB 队列
  51-mem-ext 段（11:11 起，zig/sa 构建波次不断）；
  普查进行中 11:32 另有两路 zig build-exe 起跑（对方后起，#28844 重叠，普查结果不受影响，
  41/41 均符合预期）；横评前等空窗至 12:07。
- 巡查 10:26 轮为 #31577 另派的实现工只做只读核查、已被超时掐断；本门唯一在跑的工为本工。
- dmesg 观察（非阈值告警）：10:23:50 一次 memcg（cgroup）kill，sa pid 900229，
  anon-rss 约 3.0G，`constraint=CONSTRAINT_MEMCG`，属带 cap 作业的预期行为
  （与 12-04 05:20/05:40 的 BISECT cap kill 同类），非全局 OOM；其后内存已恢复，
  12:06 核查可用内存 10858M，dmesg 无新全局 OOM。
- 门首 HEAD 06bdb33（G29 PLAN），实现提交 ac8a4fe，本 RESULT 提交（本提交）。
