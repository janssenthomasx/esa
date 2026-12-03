# RESULT-gate22

- 门：G22。派单：muse #29572（2026-12-03 10:54:11 CST）。
  muse #29667（2026-12-03 12:01:20 CST）续令：G22 自审入账后直接起
  G23，不空等逐段派单。
- PLAN：`/media/vdb/erlsa/PLAN-gate22.md`，提交 2f16435。
- 总判：**G22 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  门首 11:00、普查 11:37、门末 12:06 三次核对一致，门内未被换过。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 0. 上游条件复核（PLAN §0，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- `q_guard_isnumber` 现二进制复核仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`（esa rc=2，11:08 实测）。
  根因不变（G17 已核：trace join F64/Atom 失败被静默吞掉、dual 三槽
  不能承载 atom；通路是表示形改动，属语言/表示层裁定）。G22 不碰；
  限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——未变，可用（G19 的纠正站得住）

- `sla_std/bytes.sla` md5 仍 `8d2a855a0bf224c6e445d83ff56150e8`，含
  25 个 `fn bytes_*`（与 G19/G20/G21 复核一致，未变）。
- 直接验证（复用 G21 的 `/tmp/t_bytes_g21.sla` 为 `/tmp/t_bytes_g22.sla`，
  隔离 HOME，cwd=`/content/lxxii-fix/sa_plugin_sla`，
  `SA_PLUGIN_DEV=1`）：`sa sla test` rc=0（1 passed）。
  G19 的结论不变：bytes_new / bytes_eq 自发射的 .sla 可调用；
  G17 的“sa_std 无 Bytes 构造面”登记继续作废。

## 基线（隔离 HOME，门首）

- esa-check 正例：**132/133**（唯一 FAIL 是 a_temp 已知底座缺陷，
  不计入口径）。esa-check 负例：**62/62**（`ALL 62 NEGATIVE CASES
  REFUSED WITH EXPECTED CODES`，`ALL CHECKS PASS`）。
- 基线日志：盒上 `/home/ctyun/g22-baseline-exam.log`（11:15–11:30:28）、
  `/home/ctyun/g22-baseline-neg.log`。与 G21 结论一致，无回归。

## 实施内容

### (1) Item 1 — `derive_expr_type` 加 `lists:nth` 臂（retderive.rs）

- 与 `lists:sum` 臂并列（`esa/crates/esa-emit/src/retderive.rs`，
  277 → 309 行）：下标须已证为 I64（字面量或 trace 来的 I64 参数），
  列表参数须已证为 `Ty::List(e, _)`，返回元素类型 `e`；任一条件
  不满足即返回 Unknown、整门派生 abstain（与今日一致）。
- 下标须证为 I64 的原因：nth 只在整数下标上有定义；非整数下标
  （atom 等）须保持今日的拒路，不得流入 lowering。三个目标探针的
  下标皆为 I64（字面量 2/5/201，或 trace 来的 I64 参数），不受限。
- 该臂只在 trace 返回 Unknown 时才被问到（`lib.rs:488`），故只在
  “今日误拒、且类型可证”的形上生效，不拓宽任何别的拒路；全量
  正负例跑是守卫（见验证）。

### (2) Item 2 — 退役负例 neg_nth_static_rt_use（负例 62 → 61）

- 该负例钉的是 G18 的残留行为：「值使用形到不了运行时检查，只能
  发射期 4012」。G22 修的正是这一残留——钉住的行为本身被消除，
  负例随之退役，不是回归。
- 操作：`neg/neg_nth_static_rt_use.esa` 删除（与
  g18-probe/q_nth_static_rt_use.esa 同源同文，普查继续覆盖该形）；
  `neg/EXPECTED.md` 入口行与 G18 说明段删除，末尾补 “Gate 22 notes”
  退役说明。目标负例 62 → **61 例，目标 61/61**。

## 诊断措辞改进（本门交付的实质）

- 之前：值使用形（`get(L, I) -> lists:nth(I, L)`、`f(T) ->
  lists:nth(2, T)`）在发射期报通用 4012 `cannot render type Unknown`
  ——与 nth 无关的渲染层兜底，未点明越界，也未点明是 nth。
- 之后：四形（q_nth_oob、q_nth_oob_rt、q_nth_oob_big、
  q_nth_static_rt_use）均发射成功，越界在运行时以 esa 归因
  panic(500)、exe rc=116 呈现，与值丢弃形 q_nth_oob_stmt /
  q_nth_static_rt 两形已立的口径一致。原生四形皆崩溃
  function_clause、rc=1（普查 BEAM 金样实测），崩溃对崩溃。
- 残留差距：退出码 116 对原生 1、无 function_clause 文本（与
  G17/G18 同款底座依赖）；静态下标 + 长度的具名诊断（下标与长度
  同框点明）仍须跨函数常量传播，G17 已否决该量级手术，不在本门做。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**132/133**（`g22-exam.log`，11:51–12:06:09 CST，
  132 行 PASS；唯一 FAIL 是 a_temp 已知底座缺陷，不计入口径）。
- esa-check 负例：**61/61**（`g22-neg.log`，12:06:20 CST，
  `ALL 61 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  `ALL CHECKS PASS`，NEG-RC=0）。
- `cargo build --offline`（全 workspace，`g22-build.log`，BUILD-RC=0）：
  warning/error 计数 0。注意：改翻译器须编 esa-cli（或全 workspace）——
  esa-check 不依赖 esa-emit，只编 `-p esa-runner` 不会重编翻译器
  （见过程事故）。
- 每文件 ≤700 行（retderive.rs 309；全 workspace 最长 print.rs 700、
  maps.rs 699）。
- sim @test：132 行 `@test ok`。
- 普查（`g22-census.log`，11:37:47–11:40:41 CST，19 探针）：nth 家族
  9 探针——4 处预期改进（q_nth_oob、q_nth_oob_rt、q_nth_oob_big、
  q_nth_static_rt_use 由 EMIT 4012 转 EMIT ok、exe rc=116
  `PANIC: code=500`；原生皆 function_clause 崩溃 rc=1），其余 5 项
  不变（q_nth_oob_stmt、q_nth_static_rt 同为 rc=116；
  q_nth_static_rt_ok 印 8、q_nth_literal / q_nth_param 印 20，全程
  通过）；G21 的 10 探针——8 项全程通过（输出与 BEAM 金样一致）、
  2 项保留拒因（q_guard_isnumber 4011、q_rt_byteskey_keys 4012），
  与 G21 结论一致，无回归。
- 横评（`g22-cross.log`，12:10:03 CST 结束）：**9/9** stdout 与 BEAM
  逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、
  x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq；9 行
  `STDOUT byte-identical`，0 行 `STDOUT DIFFERS`，无非零 rc）。
- PLAN 目标（正例 132/133、负例 61/61）已达成。
- 过程事故（已处理，不影响结论）：
  - 首版构建误编 `-p esa-runner`：esa-check 不依赖 esa-emit，翻译器
    未重编，探针仍报旧 4012；改编 `-p esa-cli` 后新臂生效（11:36:47
    二进制）。教训：改翻译器须编 esa-cli 或全 workspace；核对二进制
    mtime 再测。
  - rustup 未设默认 toolchain：代理 cargo/rustc 均报 “no default is
    configured”；改用工具链直通路径
    `/usr/local/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin`
    （cargo 1.94.0 / rustc 1.94.0）。
  - 验证脚本首版经 shell `<` 重定向落盘失败为空文件（0 B），改走
    exec stdin 字段传文件内容后落盘成功（1356 B）。教训：经 SSH 传
    文件内容用 stdin 字段，不用 shell 重定向。
  - 基线脚本首步 cargo build 同 rustup 问题失败（环境问题，非代码
    问题）；基线用 G21 已构建的二进制（10:47，与 HEAD 一致），见
    PLAN §1。

## 保留项（全部钉负例或登记，4012 除注明外）

- is_number 运行时标签（4011）：未变，见 §0(a)；`neg_guard_isnumber` 维持。
- 单函数混 binary+string 调用点（q_guard_isbinary 原形）：未变，
  参数 join 把 string 参数 coerce 成 Bytes、is_binary 误判 true，
  需语言层裁定。
- 运行时 List(Bytes) 打印（q_rt_byteskey_keys，4012 `maps:keys on
  a runtime map with Bytes keys has no runtime form`）：未变；新证据
  见 §0(b)，需底座 Bytes→text 通路或语言裁定，非 workaround 可解。
- ByteSlice 与 Bytes 的排序比较、Dual 与 Bytes 的比较：仍拒 4012
  （G21 Item 2 边界）。
- 静态越界下标 + 长度的具名诊断：须跨函数常量传播，G17 已否决；
  越界以运行时 panic(500) 归因呈现，残留差距见上（底座依赖）。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。

## 自审结论

- 总判：**G22 通过**，自审通过。依据：正例 132/133（仅 a_temp）、
  负例 61/61、cargo 零警告、每文件 ≤700 行、sim @test 132 ok、
  普查 4 处预期改进无回归、横评 9/9、插件钉版门首门末一致。
- 下一步：按 muse #29667 直接起 G23（PLAN 先行），不空等派单。
