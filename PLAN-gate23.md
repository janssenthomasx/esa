# PLAN-gate23

- 门：G23。派单：muse #29667（2026-12-03 12:01:20 CST）——G22 自审
  入账后直接起 G23，不空等逐段派单。G22 已收口（HEAD ed05c15，
  132/133、61/61、横评 9/9，完工汇报 #29710）。
- 段名：**ByteSlice 比较**。范围取缺口清单顺序的下一个未清簇
  （G21 PLAN §6 第 5 项；G22 已清第 4 项 nth 诊断措辞）。
- 隔离 HOME：`/home/ctyun/g16-home`（沿用）；插件钉版不变
  （muse #28097）。

## 0. 上游条件复核（2026-12-03 12:21 CST 实测）

### (a) is_number 运行时标签——未变，仍是已登记限制

- `q_guard_isnumber` 现二进制复核仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`（esa rc=2）。
  根因不变（G17 已核）。G23 不碰；限制登记与负例
  `neg_guard_isnumber` 维持。

### (b) bytes_new——未变，可用（G19 的纠正站得住）

- `sla_std/bytes.sla` md5 仍 `8d2a855a0bf224c6e445d83ff56150e8`，含
  25 个 `fn bytes_*`（与 G19/G20/G21/G22 复核一致，未变）。
- 新核：SLA 仍无 Bytes→String 构造子（grep
  `bytes_to_string|bytes_to_str|bytes_to_utf8|to_string` 无匹配），
  故 `q_rt_byteskey_keys` 的上游条件亦未变；G23 不碰该项。

### 机器与重活（G23 开工，12:21 实测）

- 负载 1.12/3.03/4.58，可用内存 10320M，/ 49G，/media/vdb 328G，
  皆在守卫线上。监听 PID 3099785 自 03:21:19 稳定。
- 无 sa/zig/cargo/build-exe 重活（仅 codebuddy node 常驻 agent
  CLI），slot 空闲，符合 #28844。
- 插件门首核对：隔离 HOME 与 /root 皆 38301496 B、
  mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与钉版一致，未变。

## 1. 基线（隔离 HOME，插件钉版；脚本 `/home/ctyun/g23-baseline.sh`，
日志 `/home/ctyun/g23-baseline-exam.log`、
`/home/ctyun/g23-baseline-neg.log`，2026-12-03 12:34:23–12:53:08 CST）：
esa-check 正例 **132/133**（唯一 FAIL 是 a_temp 已知底座缺陷，
`UnknownRegister @sa_fmt_f64_shortest`，不计入口径），负例 **61/61**
（`ALL 61 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
`ALL CHECKS PASS`，rc=0）。与 G22 结论一致，无回归。
- 过程备注：基线脚本首步 `cargo build --offline` 报 rc=101——脚本
bug：`cd` 到了仓根 `/media/vdb/erlsa` 而非 workspace
`/media/vdb/erlsa/esa`（`could not find Cargo.toml`）；已修正脚本，
仓内重编 `cargo build --offline` rc=0、warning 计数 0。exam/neg
跑的是 G22 已构建的二进制（`esa` 11:36:47、`esa-check` 11:34，
与 HEAD ed05c15 一致），基线结论有效。
- 仓 HEAD：ed05c15（G22 RESULT），工作树干净（除历门已有的 untracked
scratch）。

## 2. 普查（ByteSlice 比较现状，实测为准）

- ByteSlice 唯一来源：二进制模式匹配**字符串**（`bind_bin_pattern`
  的 List 分支，`esa-emit/src/bind.rs:112-303`）——
  `Code::Slice(arr, off, ln)`，`Ty::ByteSlice(pos/8, len_opt)`，
  父体 `arr` 为字符串的 Pair 数组。Bytes 父体走
  `bind_bin_segments`，已直接化为 `Ty::Bytes`（`bytes_slice`），
  不在本门范围。Dual 无生产者（仅 `ty.rs:20` 枚举项），不可达，
  不在本门范围。
- 探针（`/home/ctyun/g23-probe/`，现二进制 11:36:47 构建复核）：
  - q_slice_main（main 体内绑定后比较，
    `<<A:8, Rest/binary>> = "abc"`，`Rest == <<"bc">>`）：
    `[ERLSA-4012] comparison between binary and non-binary not
    supported`（esa rc=2）。绑定本身已通，只卡在比较。
  - q_slice_cmp（helper 形，
    `f(<<A:8, Rest/binary>>) -> Rest == <<"bc">>.`，`f("abc")`）：
    `[ERLSA-4012] cannot render type Unknown`（esa rc=2）——tracer
    跟不上：`ev_match_bin` 只认 `Value::Bytes` scrutinee，字符串
    scrutinee 返回 None，helper 参数类型拿不到，派生亦无从下手。
- 原生对照：两形在 Erlang 里皆 badmatch（`<<A:8, Rest/binary>> =
  "abc"`；erlc 警告 `no clause will ever match`；erl rc=1
  badmatch）。esa 把字符串当字节数组匹配是既有扩展语义
  （`bind_bin_pattern` List 分支刻意支持，分段处理完整；
  `byte_size`/`binary_to_list` 在切片上已有支持），不是本门新立的
  语义。本门探针无原生金样，金样以 esa 自身语义为准（exe 输出与
  Rust expected 输出比对）；普查 BEAM 行记 badmatch，不记为失败。
- 其余 ByteSlice 现状：`byte_size(P)` 与 `binary_to_list(P)` 在切片
  上已支持（`expr_call.rs:95-130`）；binary2 正例（Bytes 父体）
  不受影响。

## 3. 范围（ByteSlice 比较）

### Item 1 — ByteSlice 与 Bytes / ByteSlice 间比较：物化后走 bytes_cmp / bytes_eq

- 发射器比较臂（`esa-emit/src/expr.rs`，约 480-580 行）：任一
  操作数为 `Ty::ByteSlice` 时，先物化为 Bytes 再走既有 Bytes 分支：
  - (a) 长度静态已知（`BinSize::Lit` 或 `len_opt` 为 `Some(n)`）：
    展开式 `bytes_new` + `bytes_push`（`call.rs:315-335` 同款模板，
    元素为 `arr[off+i] as u8`）。
  - (b) 长度为运行时表达式（开放式 rest，长度代码为 `(ln - off)`）：
    while 循环逐字节 push（Writer 已有 while 发射先例
    `actor_mb_emit.rs:77`，`out.open("while ...")`；SLA 支持
    `i = i + 1` 式重绑定，`bytes_push` 返回新 Bytes）。实施中验证；
    若 while 发射不可行，运行时长度形保留 4012 并钉负例，
    RESULT 如实记。
  - 排序（`<`、`=<`、`>`、`>=`）走 `bytes_cmp`（`sla_std/bytes.sla`
    §204，Erlang 二进制序）；等值（`==`、`/=`、`=:=`、`=/=`）走
    `bytes_eq`。同一临时量直接折叠常量（与 G21 Bytes 分支同款）。
- 求值器侧：`ev_binop` 排序臂任一操作数为切片值时走 `term_cmp`——
  切片在求值器内以 `Value::Bytes` 呈现（见 Item 3），故 G21 (b) 的
  既有 Bytes 分支直接覆盖，无需新臂；实施中核实。

### Item 2 — ByteSlice 与非 Bytes 混比：按 Erlang term order 折叠

- 与 G21 Item 2 同表：切片即 bitstring 侧，恒大于
  number/atom/list/tuple/map；`==`/`=:=` 假、`/=`/`=/=` 真、
  `<`/`=<` 与 `>`/`>=` 按方向折叠。另一侧为 Unknown 时仍拒 4012
  （不猜测）。操作数在分支前已 lower，副作用保留。

### Item 3 — 求值器 `ev_match_bin` 接受字符串 scrutinee

- `esa-eval/src/lib.rs` 的 `ev_match_bin`：scrutinee 为
  `Value::List`（字符串）时，按字节取用（与 `ev_bin` 的 binary 段
  处理同款：List 元素 `as u8`）；binary 段绑定为 `Value::Bytes`
  （与 Bytes scrutinee 同款）。使 tracer 能跟上 `f("abc")` 这类
  调用，helper 参数/返回类型正常派生。只影响 trace 求值，不改变
  发射语义；长度不足等匹配失败仍返回 None。
- 不碰 Dual（无生产者，不可达，继续登记）。

### Item 4 — `bytes_scan`：子句头 Bin 模式计入二进制源

- `module_needs_bytes_import` 目前只扫子句体；切片来自子句头的
  Bin 模式（`f(<<A:8, Rest/binary>>) -> ...`），体里无 Bin 节点时
  import 漏发，发射的 .sla 调 `bytes_*` 会报未导入。扫描扩展到
  子句头模式（或等价地：比较操作数含 ByteSlice 即触发）。实施中
  逐例核：六个含 Bin 的既有正例不受影响（G21 已核），新正例
  golden 由首跑入账。

### 新正例 2 例

- `slice_cmp`（切片与 Bytes 的等值 + 排序，helper 形 + main 体形；
  含切片-切片比较一形）。
- `slice_mixed`（切片与 number/atom/list 的混比折叠）。
- golden 由 exe 首跑输出入账（无原生金样，见 §2）。

## 4. 正负例目标

- 正例：现 133 例 → **135 例，目标 134/135**（仅 a_temp 已知底座
  缺陷，不计入口径）。新增 2 例：Item 1/2 各一例。
- 负例：现 61 例 → **61 例，目标 61/61**。无新增、无删除；
  若 Item 1(b) 失败须钉新负例，RESULT 如实记，目标随之改。
- 约束：cargo 零警告；每文件 ≤700 行；sim @test 过。
- 行数红线：`expr.rs` 现 698 行，只剩 2 行余量——Item 1/2 的比较臂
改动不得在 expr.rs 内展开；物化 helper 另立新文件（见 §5），
expr.rs 只加分发调用。`esa-eval/src/lib.rs` 351 行、`eval.rs`
602 行，Item 3 有余量。

## 5. 实施文件（预判）

- `esa/crates/esa-emit/src/expr.rs`（698 行）：比较臂只加分发
  （调 helper），本体不动，不得超 700 行。
- `esa/crates/esa-emit/src/slice_mat.rs`（新建）：物化 helper
  `materialize_byteslice`（展开式 + while 循环两路）与切片比较
  折叠（或折叠留在 expr.rs 分发内，实施时定）。
- `esa/crates/esa-emit/src/bytes_scan.rs`（64 行）：子句头 Bin 模式
  扫描。
- `esa/crates/esa-eval/src/lib.rs`：`ev_match_bin` 接受 List
  scrutinee。
- `esa/crates/esa-runner/src/cases.rs`：正例 2 例注册；
  `exam/slice_cmp/`、`exam/slice_mixed/`：新正例 .esa + golden.txt。
- 探针：`/home/ctyun/g23-probe/`（q_slice_cmp、q_slice_main 已有；
  补 q_slice_ord、q_slice_slice、q_slice_mixed、q_slice_rtlen）
  + G22 的 19 探针回归。

## 6. 保留项（不入本门）

- is_number 运行时标签（4011）：未变，见 §0(a)；`neg_guard_isnumber` 维持。
- 单函数混 binary+string 调用点（q_guard_isbinary 原形）：未变，
  需语言层裁定。
- 运行时 List(Bytes) 打印（q_rt_byteskey_keys，4012）：未变；
  仍无 Bytes→String 构造子，见 §0(b)。
- Dual 与 Bytes 的比较：Dual 无生产者、不可达，继续登记
  （表示层两形未定）。
- 静态越界下标 + 长度的具名诊断：须跨函数常量传播，G17 已否决；
  越界以运行时 panic(500) 归因呈现，维持。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。
- 本门探针的原生 badmatch 分歧：esa 扩展语义，见 §2，不记为失败。

## 7. 过程备注

- 构建用直通工具链路径（rustup 无默认 toolchain）；改翻译器须编
  esa-cli 或全 workspace（esa-check 不依赖 esa-emit，G22 教训）。
- 经 SSH 传文件内容用 exec stdin 字段，不用 shell `<` 重定向
  （G22 教训：重定向落盘为空文件；G23 基线脚本转录时亦因此多过
  一行坏行，已删）。
