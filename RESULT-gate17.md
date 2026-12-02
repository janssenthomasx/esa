# RESULT-gate17

- 门：G17。派单：muse #28199（2026-12-02 16:56:39 CST）。
- PLAN：`/media/vdb/erlsa/PLAN-gate17.md`，提交 099335a（补记专家咨询
  #28260：5628b12，父提交 099335a）。
- 总判：**G17 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  与共享 /root 版同大小、同 sha（门首核对一致，门内未被换过）。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 基线（隔离 HOME，门首，首工运行器单例跑完）

- esa-check 正例：100/101（仅 a_temp 底座缺陷，不计入口径）。
- esa-check 负例：57/57。
- 基线日志：盒上 `/home/ctyun/g17-baseline-exam.log`、
  `/home/ctyun/g17-baseline-neg.log`。

## 实施内容

### (1) K4 nth 越界值丢弃路 —— 实现：动态路运行时越界检查（优先关）

- `esa/crates/esa-emit/src/lists.rs`：`lower_lists_nth` 动态索引分支加检查
  （静态索引分支不动：静态越界已拒 4012，静态界内无需检查）：
  ```
  if idx0 < 0 { panic(500); };
  if idx0 >= ln { panic(500); };
  ```
  `idx0` 为既有 `idx - 1` 临时量，`ln` 为 `as_list_pair` 给出的长度码
  （字面量、长度变量或 listrec 的 `t.n`，均为纯值）；`panic` 码取
  `self.panic()` 的 500+N 序列（与 case.rs 非穷尽回退、actor_mb 3001
  同款“响亮的运行时诊断”模式）。
- 效果（四段实测，盒上 `/home/ctyun/g17-census.log`，2026-12-02 17:21–17:22，
  隔离 HOME，插件 38301496 B sha 83f37a7e…）：
  - q_nth_oob_stmt：发射/测试/构建均 rc=0；exe 由 **rc=160、
    stderr `PANIC: code=32`**（sa 数组原始陷阱）变为 **rc=116、
    stderr `PANIC: code=500`**（esa 归因诊断）。仍是崩溃（与原生崩溃
    对崩溃），但不再是无归因的原始陷阱。
  - 对照 q_nth_stmt_ok（界内丢弃 nth）：exe rc=0，印 `done`——检查不误伤。
  - 其余 nth 形不变：q_nth_oob / q_nth_oob_rt / q_nth_oob_big 仍发射期
    响亮拒 4012 `cannot render type Unknown`；nth_literal、nth_param、
    str_tokens_idx 仍全程通过（exe 与 BEAM 逐字节一致）。
- 残留差距（登记为底座依赖）：exe rc=116 对原生 rc=1，stderr 无
  function_clause 文本。要完全对齐须底座给 Erlang 异常原语——.sla 只有
  `panic(N)`，无 `error(function_clause)` 之类机制；不用魔法码去凑 rc=1，
  那是伪装不是对齐。
- panic 码—退出码映射（G17 实测，盒上 `/home/ctyun/g17-probe/panic*.sla`）：
  `panic(500)` → rc=116；`panic(3001)` → rc=57（与 G16 K6 一致）；
  数组陷阱 code=32 → rc=160。
- 基线更新（reviewed）：仅 `esa/expected-rust/nth_param.sla` 一处，
  diff 恰为新增的两行检查（`git diff` 已核）；str_tokens_idx 的 .sla
  未变（静态索引分支未动）。

### (2) q_guard_isnumber 4011 —— 限制登记 + 钉负例（不实现）

- 探针复核（新二进制，见上日志）：仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`；原生期望 `1,1,0`。
  变体 q_guard_isfloat_atom（G17 新探针）：is_float 守卫 + atom 调用点
  同样拒 4011（`dual param needs int/float value`）——同根因跨三谓词。
- 根因（已读源码核实）：
  1. trace 按调用点 join 参数类型；`join_types(F64, Atom)` 本身是错
     （`esa-ast/src/ty.rs`：报 4011 `type conflict F64 vs Atom`），
     但 `ev_call.rs` 的 trace 记录处用 `if let Ok(joined)` 把 join 失败
     静默吞掉，trace 保留先到的 F64，Atom 观测无声丢失。
  2. 下降 `f(a)` 时参已定型 F64，Atom 实参无 coercion → 4011。
  3. 要通须参在运行时同时承载数值与 atom：dual（三槽 int/float）不能
     承载 atom；出路是表示形改动（dual 加 tag 槽）或按调用点特化
     ——皆属语言/表示层裁定。
- 专家咨询（muse #28260，gpt-6.2-sol，只作输入）：is_number 守卫要成立，
  承载值必须保留可判别的运行时 tag 信息、按 Erlang 语义查整数与浮点，
  不要只放宽检查器——与本处置一致（不放宽 join、不强转 Atom，
  通路是表示形改动）。
- 处置：登记为限制；新增负例 `neg/neg_guard_isnumber.esa`（即
  q_guard_isnumber 程序原文），`neg/EXPECTED.md` 登记 `-> ERLSA-4011`，
  `cases.rs` G16 注释同步。数值调用点本身仍是正例（guard_isnum_num）。

### (3) 守卫 is_binary 4003（缺 bytes_new）—— 底座依赖 + 限制登记（负例已钉）

- 探针复核（新二进制，见上日志）：`q_guard_isbinary` 发射期响亮拒
  `[ERLSA-4003] guard call is_binary not supported`（G16 已回退转发表，
  当前行为即发射期 4003；G16 探针期的 `sa test` 败 `bytes_new`
  是回退前一版的生成物）。
- 依赖对象（已核实，底座线）：
  - 装机 sa_std（r3base-008e66ff，即 `sa` 二进制所用标准库）**没有任何
    Bytes 构造面**：`/media/vdb/r3base-008e66ff/sa_std` 下无 `*byte*` 文件，
    全树 grep `bytes_new` 零命中。
  - sla 插件源码树 `/content/lxxii-fix/sa_plugin_sla/sla_std/bytes.sla`
    第 66/118 行定义了 `bytes_new()` / `bytes_push()`（纯 SLA，
    `Bytes { data: Vec<u8> }`，CPython `bytes` 语义），但该文件不在
    装机 sa_std 内。
  - esa 侧已穷尽（G17 实测，盒上 `/home/ctyun/g17-probe/bytes_lit.sla`）：
    结构体字面量 `Bytes { data: v }` 走 build-exe 败
    `NotAStruct: unknown struct 'Bytes'`——装机 sa 里 `Bytes` 只是内建
    类型名，不是结构体，无法内联构造；无其他构造面可用。
    （反向亦死：若参定型 char list，`<<"a">>` 调用点需 Bytes→char list
    转换，同样不存在。）
  - 表达式位 is_binary 能过只因常量折叠（无 Bytes 物化）；守卫位是
    运行时参，折叠不了。
- 专家咨询（muse #28260，gpt-6.2-sol，只作输入）：bytes_new 的归属判据——
  若是跨前端共享的字节构造与运行时 ABI 就放 sa_std，若语义仅属 Erlang
  就放 esa 运行时并写明依赖。`bytes_new` / `bytes_push` 是通用字节构造
  （CPython `bytes` 语义，服务 plistlib/hmac 等多家消费者，属跨前端
  共享）→ 归属 **sa_std**，装机 sa_std 须装入 bytes.sla 或等价构造面。
  待底座装入后，守卫 is_binary 可直接收（转发表 G16 已写过一版、仅因
  缺调用而回退）。
- 处置：登记为限制；负例已钉（`neg_guard` 在 G16 已改派为 is_binary
  守卫形，终轮 neg 仍为 4003），G17 不新增负例。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**100/101**（仅 a_temp 底座缺陷，不计入口径；
  复验日志 `/home/ctyun/g17-verify-exam.log`，17:37–17:47）。
- esa-check 负例：**58/58**（`ALL 58 NEGATIVE CASES REFUSED WITH EXPECTED
  CODES`；复验日志 `/home/ctyun/g17-verify-neg.log`，17:48）。
- cargo build --offline：**零警告**（复验日志 `/home/ctyun/g17-verify-build.log`，
  17:37:25；`Compiling esa-runner`，`Finished dev` rc=0，warnings=0）；
  每文件 ≤700 行（lists.rs 581；最长 print.rs 699、maps.rs 695、
  expr.rs 693、lib.rs 693）。
- sim @test：esa-check 内含，通过正例 @test 均过。
- 探针复跑（新二进制，12 探针，见上）：3 个 G17 目标按处置验证，
  其余 9 个与 G16 基线一致，无回归。
- 普查复跑（G16 43 探针，新二进制，隔离 HOME，盒上
  `/home/ctyun/g17-census2.log`，17:52–17:56）：与 G16 普查
  `/home/ctyun/g16-census.log` 逐探针对照（EMIT/SLA-TEST/BUILD-EXE/EXE
  行，毫秒已归一化），**仅 1 行差异**——`q_nth_oob_stmt` 的 EXE 由
  rc=160 `PANIC: code=32` 变为 rc=116 `PANIC: code=500`，即本门 (1)
  的预期改动；其余 42 探针逐行一致，无回归。
- 横评抽核（9 程序，隔离 HOME，盒上 `/home/ctyun/g17-cross.log`，
  17:56–17:57）：x_nth_literal、x_nth_param、x_str_tokens_idx（nth
  相关 3 个）+ 原 6 个（x_fib20、x_sum100k、x_nested、x_bubble、
  x_strcat、x_wordfreq），**9/9 stdout 与 BEAM 逐字节一致**
  （fib 6765、sum 5000050000、nested 120000、bubble 3299003、
  strcat 2000/95000、wordfreq 8/20 等均与 BEAM 一致）。

## 自审

- 结论：**G17 通过，自审通过**。
- (1) 已按 muse #28199“优先关”落地：丢弃路不再撞原始陷阱，改为 esa
  归因诊断；残留的 rc/文本差距已登记为底座依赖（需 Erlang 异常原语）。
- (2)(3) 均按 muse #28199 口径处置：依赖对象 + 实测证据写清，登记为
  限制，负例已钉（(2) 新增 neg_guard_isnumber；(3) 沿用 neg_guard），
  未硬绕；专家咨询 #28260 的两条判据均与处置一致。
- 按自审口径关门，不等 muse 回复；结论报 muse。

## 已知限制（带入下门）

- K4：静态索引 + 运行时长度的 nth 越界仍走原始陷阱（静态分支只在长度
  为字面量时拒；`lists:nth(2, T)` 形若 T 运行时短于 2，仍是 sa 数组陷阱
  rc=160）。与 (1) 同族不同形，下门可顺带收。
- q_guard_isnumber：数值+atom 混调的函数参因 dual 不能承载 atom 而拒
  4011；要通需表示形改动（dual 加 tag 槽或按调用点特化），属语言/表示层
  裁定；专家判据（#28260）同样要求运行时 tag。
- 守卫 is_binary：仍拒 4003；依赖装机 sa_std 装入 bytes_new/bytes_push
  （或等价 Bytes 构造面）；归属 sa_std（专家判据 #28260）。
- 类型谓词作 helper 返回值响亮拒 4011 `cannot coerce Bool to Atom`
  （G16 新观察，三形同验；改谓词返回类型属横切改动，须单独立项，
  不在本门范围）。
- q_nth_oob 消息 `cannot render type Unknown` 未点明越界（ty.rs 通用渲染，
  穿上下文属 tracer 手术）。
- K0/K1/K2/K5/K6/K7/K8/K10 保留项与 G16 PLAN 一致。
- a_temp / q_fmt_float：底座缺陷（`sa_fmt_f64_shortest` 未声明），esa 不修。
