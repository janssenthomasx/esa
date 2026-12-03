# PLAN-gate27.md — G27: Dual 返回值运行时序比较 + 无守卫算术

- 派单：muse #30671，2026-12-03 23:14:50 CST（G26 入账 + G27 开工）。
- 前置：cases.rs 698 行，加正例前先拆分；maps:get 三层嵌套按登记不修结案。
- 范围：Dual 返回值（FOut 三元组）的两类运行时使用——(A) 序比较 `<, >, =<, >=`
  （退 neg_dual_ret_order 4012）；(B) 无守卫算术 `+, -, *, /`
  （退 neg_dual_ret_unguarded 4011）。各加正例。
- 基线（G26 HEAD 5f31906）：exam 146/147（仅 a_temp），neg 68/68，
  cross 9/9，普查 21/21，cargo 零警告，每文件 ≤700 行。
- 插件钉版门首核对：38301496 B、mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与 muse #28097 一致（2026-12-03 23:25 CST 核）。

## §1 选簇依据

- 保留清单顺序：RESULT-gate26.md §5。q_rt_byteskey_keys 后续 4013 打印
  与 list 等值 4012 只登记、不强修（底座缺 Bytes→String 构造子）；
  h 保留名属编译器侧（muse #30022），不归 esa。下一可修簇即 Dual
  返回值两项——G25 已实现 Dual 返回本身（ret-join + FOut 三元组 +
  ==/= 比较），本门补齐它的两类运行时使用，同一簇、同一表示
  （FOut {is_float, i, f}），是 G25 的直接延续。
- 不碰：neg_tri_dual_arg（Tri 无守卫转发 4011）、neg_bl_int_arg
  （BL 收 int 4011）、neg_rt_byteskey_print（4013）——口径锁定，另门
  再议；case 判别 Dual 变量未显式拒（sa 编译期兜底）维持登记；
  K8/K6/K7/K0/L16/K5/K10 既有登记维持；单函数混 binary+string
  调用点需语言层裁定，维持。

## §2 前置：cases.rs 拆分

- 现状 698 行，单函数 `cases()` 返回 Vec<Case>，按门分块注释（G4…G26）。
- 方案：新建 `esa/crates/esa-runner/src/cases_early.rs`，移入 G4–G13 的
  连续 Case 条目为 `pub fn cases_early() -> Vec<Case>`；main.rs 加
  `mod cases_early;`；`cases()` 先 `extend(cases_early())` 再续后块。
  顺序不变、内容不变。
- 验证：拆完先全量 exam 一次，必须仍读 146/147（仅 a_temp）才算拆分
  无行为变化；再加本门正例。

## §3 设计

### (A) 序比较（slice_mat.rs `lower_dual_struct_comparison`）

- 现状：仅 ==/=（=:=、=/=）走三元组字段比较；`<, >, =<, >=` 响亮拒
  4012（"ordering comparison on dual return value not supported"）。
- Erlang 项序：number < atom。Dual 只有 float / 原子两形：
  - Dual vs 数（F64；I64 先作 `(x as f64)`，与等值臂一致）：
    `d < n` ⟺ is_float && f < n；`d =< n` ⟺ is_float && f <= n；
    `d > n` ⟺ !is_float || f > n；`d >= n` ⟺ !is_float || f >= n
    （原子形大于任何数）。
  - Dual vs 原子 a：`d < a` ⟺ is_float || i < code；
    `d =< a` ⟺ is_float || i <= code；`d > a` ⟺ !is_float && i > code；
    `d >= a` ⟺ !is_float && i >= code。
  - Dual vs Dual：三路项序组合：`<` =（同 float 且 f<f）||（左 float
    右原子）||（同原子且 i<i）；其余三算子对称。等值臂（==/=）不动。
- 仅 Struct(FOut) 调用结果形走新臂；纯 trace 的 Ty::Dual 操作数仍
  响亮拒 4012（expr.rs:520 臂不动），登记在 RESULT。
- 正例 `dual_ret_order`：f(1.5) < 2.0、f(foo) 与原子序比较、Dual 间
  序比较；golden 以 BEAM 实测为准。退 neg_dual_ret_order，删文件与
  EXPECTED.md 行（按 G24/G25 退役口径）。

### (B) 无守卫算术（expr.rs 算术臂）

- 现状：`+, -, *, /` 先 coerce 两操作数到同一数值型；Struct(FOut)
  无 coerce 臂 → 4011 "cannot coerce Struct(\"FOut\") to I64"。
- 方案：算术臂在 coerce 前判 Dual out-struct 操作数：以 nth 越界
  同款语句级守卫（lists.rs:215–238 先例）发
  `if !d.is_float { panic(<码>); };`，再取 `d.f` 作 F64 操作数；
  另一操作数为 I64 时按既有规则升 F64；结果型 F64。调用结果已物化
  为 `let tN` 临时变量（dual_ret/gen/main.sla:27 实测），守卫与取值
  复用同一临时变量，无重复求值。
- 原子路语义：Erlang 对原子算术报 badarith；esa 对运行时类型失败的
  既定惯例是响亮 panic（nth 越界 panic(500)、非穷尽 case
  panic(500)），故原子路 panic，不静默。panic 码实施时按 lowering
  位置的 `self.panic()` 惯例定，普查探针锁定实测码。
- 守卫发射位置注意：守卫是语句级写入 w；算术嵌在短路 / 条件表达式
  内时守卫若被提前执行会误 panic——实施时核查 lowering 点的语句
  上下文，位置不安全时宁可响亮拒，不误发射（与 G26 outlayout
  保守口径同理）。
- 正例 `dual_ret_arith`：f(1.5)+1 → 2.5 等 float 路（neg 文件原形，
  golden "true, 2.5"）；退 neg_dual_ret_unguarded。原子路 panic 由
  普查探针锁定（期望运行时 panic rc=116，G22 q_nth_oob 先例），不进
  exam（exam 只收有确定 stdout 的正例）。

## §4 验证口径

- exam：拆分后 146/147 → 加 2 正例后 **148/149**（仅 a_temp）；
  neg：退 2 项后 **66/66**
  （`ALL 66 NEGATIVE CASES REFUSED WITH EXPECTED CODES`）；
  sim @test 148 ok。
- 普查：新建 `/home/ctyun/g27-census/`（g27-run.sh），G26 21 探针全过
  + 新探针（Dual vs 数 / 原子 / Dual 序比较各形、Dual 算术 float 路、
  原子路 panic 锁定）；目标全部通过。
- 横评：复用 `/home/ctyun/g25-cross.sh`，日志改名 g27，目标 9/9。
- cargo build 零警告；每文件 ≤700 行（cases.rs 拆后留足余量、
  cases_early.rs 同）；插件钉版门末再核。
- 占场：启动前经中继报一声（#30545 定夺的延续口径）；board 窗口
  关闭时文本存待发、并入 RESULT，不谎称已发。

## §5 风险

- 盒上重活（#28844）：23:25 实测 zig build sa-cli-compile
  （PID 3135787，RSS 812M）在跑；PLAN 是轻活先写，实现与验证等盒静
  （无其他重活、可用内存 >3G、15 分钟负载 <24）再跑。中途内存再跌破
  3G 或负载超 24 即停自己的活、保现场、报 muse。
- 守卫发射位置风险见 §3(B)；兜底为响亮拒。
- 占场报与完工报可能遇 board 窗口关闭，文本存待发、巡查续重试。

## §6 节点

- PLAN 提交后按 #30671 直接开工（不用等批复），但须先等盒静；
  大节点（实现完、验证完）再报 muse。
