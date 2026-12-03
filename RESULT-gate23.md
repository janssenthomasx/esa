# RESULT-gate23

- 门：G23，段名 ByteSlice 比较。派单：muse #29667（2026-12-03 12:01:20 CST）：
  G22 自审入账后直接起 G23，不空等逐段派单。G22 已完成并报 muse
  （完工汇报 #29710，HEAD ed05c15）。
- PLAN：`/media/vdb/erlsa/PLAN-gate23.md`，提交 bb56ed5。
- 总判：**G23 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  门首 12:21、普查 13:27、横评 13:54、门末 13:59 四次核对一致，门内未被换过。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 0. 上游条件复核（PLAN §0，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- `q_guard_isnumber` 现二进制复核仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`（esa rc=2，12:21 实测）。
  根因不变（G17 已核）。G23 不碰；限制登记与负例
  `neg_guard_isnumber` 维持。

### (b) bytes_new——未变，可用（G19 的纠正站得住）

- `sla_std/bytes.sla` md5 仍 `8d2a855a0bf224c6e445d83ff56150e8`，含
  25 个 `fn bytes_*`（与 G19/G20/G21/G22 复核一致，未变）。
- 仍无 Bytes→String 构造子，`q_rt_byteskey_keys` 上游条件亦未变。

## 基线（隔离 HOME，门首）

- esa-check 正例：**132/133**（唯一 FAIL 是 a_temp 已知底座缺陷，
  不计入口径）。esa-check 负例：**61/61**（`ALL 61 NEGATIVE CASES
  REFUSED WITH EXPECTED CODES`，`ALL CHECKS PASS`）。
- 基线日志：盒上 `/home/ctyun/g23-baseline-exam.log`、
  `/home/ctyun/g23-baseline-neg.log`、`/home/ctyun/g23-baseline-build.log`
  （12:34:23–12:53:08 CST）。与 G22 结论一致，无回归。
- 基线脚本首步 cargo build 曾报 rc=101：脚本 bug，`cd` 到了仓根而非
  workspace（`could not find Cargo.toml`），已修正；exam/neg 跑的是
  G22 已构建的二进制（`esa` 11:36:47、`esa-check` 11:34，与 HEAD
  ed05c15 一致），结论有效。

## 实施内容

### (1) 求值器 `ev_match_bin` 接受字符串 scrutinee（esa-eval/src/lib.rs，351 → 365 行）

- `Value::List` scrutinee 按字节取用（元素须全为 Int，否则返回 None，
  与 Bytes scrutinee 同款）；binary 段绑定为 `Value::Bytes`。切片在
  求值器内以 `Value::Bytes` 呈现，故 `ev_binop` 排序臂的 G21 (b)
  既有 Bytes 分支直接覆盖，无需新臂（实施中核实）。

### (2) 新文件 `esa-emit/src/slice_mat.rs`（236 行）

- `materialize_byteslice`：`Code::Slice(arr, off, ln)`；父体非简单路径
  时先绑临时量（`is_simple_path`）；长度静态已知（`len_opt` Some(n)）
  时展开式 bytes_new + bytes_push（`call.rs:315-335` 同款模板）；运行
  时长度（`len_opt` None）时 while 循环
  （`let idx = off; while idx < off + ln { cur = bytes_push(&cur,
  (arr[idx] as u8)); idx = idx + 1;}`，while 块后无 `;`，用
  `close_nosemi()`）。while 循环物化形式已先行验证：
  `/tmp/t_loop_g23.sla` 经 `sa sla test` 得 `[PASS] slice loop
  materialize`（1 passed）；注意 `zig` 须在 PATH（`/tools/zig`），
  否则链接报 FileNotFound。
- `lower_binary_comparison`：自 `expr.rs` 搬移的 Bytes 分支 + 切片前置
  处理——切片对 Bytes/切片时物化（两路），对具体非二进制类型
  （I64/F64/Bool/Atom/List/TupleVal/Struct/Res）时只把类型改写为 Bytes
  走既有混比折叠（不物化，操作数已 lower、副作用已保留），Dual/Unknown
  仍拒 4012 原消息。

### (3) `expr.rs` 698 → 623 行：Bytes 分支改为分发调用 `lower_binary_comparison`

- 分发条件：`lt == Bytes || rt == Bytes || lt/rt 为 ByteSlice`。

### (4) `esa-emit/src/lib.rs` 698 → 699 行：加 `pub mod slice_mat;`

### (5) `bytes_scan.rs` 64 → 73 行：`module_needs_bytes_import` 增扫子句头 `clause.args`

- 否则 import 漏发（子句头 Bin 模式产生的 bytes_* 调用无 import）。

### (6) 注册新正例（esa-runner/src/cases.rs，633 → 646 行）

- 注册 slice_cmp、slice_mixed（G23 +2，133 → 135）。
- slice_cmp（f/g/gt/s + 体匹配的切片-切片）：预期
  true,true,true,true,false。slice_mixed（f/g/gt/k：`>`、`==`、`<`、
  `==` 对 number/string）：预期 true,false,true,false。golden 由 exe
  首跑输出入账（无原生金样）；`esa/expected-rust/slice_cmp.sla` 与
  `slice_mixed.sla` 由首跑 `gen/main.sla` 原样入账。

## 语义说明（PLAN §2，实测为准）

- ByteSlice 唯一来源是二进制模式匹配字符串（`bind_bin_pattern` List
  分支，`Code::Slice(arr, off, ln)`，`Ty::ByteSlice`）；Bytes 父体走
  `bind_bin_segments`，已直接化为 `Ty::Bytes`（`bytes_slice`），不在
  本门范围。Dual 无生产者（仅 `ty.rs:20` 枚举项），不可达，不在本门范围。
- 头模式 helper 的参数被定为 `p0: Bytes`（如 `fn f(p0: Bytes) -> i64`），
  其体内模式走 `bind_bin_segments` + `bytes_slice`（Bytes 父体路），
  而非 ByteSlice 物化路。ByteSlice 物化路实际覆盖的是体匹配形
  （如 q_slice_slice、q_slice_rtlen）。
- 原生对照：6 个 slice 探针在 Erlang 里皆崩溃（helper 头模式
  function_clause，体匹配 badmatch）——esa 把字符串当字节数组匹配是
  既有扩展语义（PLAN §2），普查 BEAM 行记分歧，不记为失败；本门探针
  无原生金样，金样以 esa 自身语义为准。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**134/135**（`g23-exam.log`，13:37–13:53:04 CST，
  134 行 PASS；唯一 FAIL 是 a_temp 已知底座缺陷，不计入口径；
  EXAM-RC=1 由 a_temp 导致）。新正例 slice_cmp、slice_mixed 皆 PASS
  （`diff vs Rust expected output byte-identical; @test ok, stdout
  byte-identical to golden`）。
- esa-check 负例：**61/61**（`g23-neg.log`，13:53:14 CST，
  `ALL 61 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  `ALL CHECKS PASS`，NEG-RC=0）。
- `cargo build --offline`（全 workspace，`g23-build.log`，BUILD-RC=0）：
  warning 计数 0。构建 13:07 完成，零警告。
- 每文件 ≤700 行（print.rs 恰 700、maps.rs 699、emit lib.rs 699、
  parser expr.rs 693、slice_mat.rs 236、expr.rs 623、eval lib.rs 365、
  cases.rs 646、bytes_scan.rs 73）。行数脚本的 OVER700 计数 1 是
  `wc -l` total 行（22069）的伪影，已核实单文件最大 700。
- sim @test：134 行 `@test ok`（与 PASS 数一致）。
- 普查（`g23-census.log`，13:27:17–13:30:45 CST，25 探针 = 6 slice +
  G22 的 19 个）：6 slice 全程通过——q_slice_cmp（EXE true）、
  q_slice_main（EXE true）、q_slice_mixed（EXE true|false|true|false）、
  q_slice_ord（EXE true|true|false）、q_slice_rtlen（EXE true|false，
  while 循环路已通）、q_slice_slice（EXE true|false|true）；G22 的
  19 探针无回归（8 项全程通过、nth 家族同 G22、2 项保留拒因
  q_guard_isnumber 4011 / q_rt_byteskey_keys 4012）；6 slice 探针原生
  皆崩溃（helper 头模式 function_clause、体匹配 badmatch），记分歧不记失败。
- 横评（`g23-cross.log`，13:54:37–13:56:21 CST）：**9/9** stdout 与 BEAM
  逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、
  x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq；9 行
  `STDOUT byte-identical`，0 行 `STDOUT DIFFERS`，无非零 rc）。
- PLAN 目标（正例 134/135、负例 61/61）已达成。
- 过程事故（已处理，不影响结论）：
  - 普查首跑 q_slice_mixed / q_slice_ord 在 BUILD-EXE 报 rc=1
    `error: InvalidOperand`（EMIT 与 SLA-TEST 皆 rc=0）。二分定位
    （脚本盒上 `/tmp/bisect.py`、`bisect2.py`…`bisect6.py`，本地
    `/tmp/g23/`）：f-only 过、f+g 过、f+g+h 败；单 h 败；h 体单测过；
    h 体 + 调用 main 即败（与算子 `<`/`>=`/`>`、字面量、temps 编号、
    打印串、导入数皆无关）；改名 hx/g/hh 皆过。**根因：sa 编译器内部
    保留名 `h`——单字母函数名 `h` 作用户函数即 build-exe
    InvalidOperand**；`sla_std` 内无 `fn h(`，属底座内部名，非 esa
    发射错误。处置：探针与正例的 `h` helper 改名 `gt`，普查重跑全绿。
    未在 esa 发射器内做名字消毒（会动全部 expected-rust 金样，量级
    不值得本门做；留待 muse 裁定是否单独立项）。见保留项新增。
  - 验证中两次 `grep -c` 报 log 文件不存在（同命令的 `ls`/`tail`/
    其他 grep 皆正常），瞬时异常，未复现，未影响结论。

## 保留项（全部钉负例或登记，4012 除注明外）

- is_number 运行时标签（4011）：未变，见 §0(a)；`neg_guard_isnumber` 维持。
- 单函数混 binary+string 调用点（q_guard_isbinary 原形）：未变，
  参数 join 把 string 参数 coerce 成 Bytes、is_binary 误判 true，
  需语言层裁定。
- 运行时 List(Bytes) 打印（q_rt_byteskey_keys，4012 `maps:keys on
  a runtime map with Bytes keys has no runtime form`）：未变；需底座
  Bytes→text 通路或语言裁定，非 workaround 可解。
- Dual 与 Bytes 的比较（Dual 无生产者、不可达）：仍拒 4012。
- 静态越界下标 + 长度的具名诊断：须跨函数常量传播，G17 已否决；
  越界以运行时 panic(500) 归因呈现。
- **新增：esa 发射的 helper 名与底座内部名 `h` 冲突**（build-exe
  `error: InvalidOperand`，见过程事故）：本门仅改名绕过（探针与正例
  的 `h` → `gt`），未在发射器内消毒；若 muse 要发射器侧根治
  （如保留名表或统一前缀），另立门做。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。

## 自审结论

- 总判：**G23 通过**，自审通过。依据：正例 134/135（仅 a_temp）、
  负例 61/61、cargo 零警告、每文件 ≤700 行、sim @test 134 ok、
  普查 6/6 slice + 19/19 回归无回归、横评 9/9、插件钉版门首门末一致。
- 下一步：按 muse #29667，G23 有结果报 muse 一条；#29667 的自起授权
  止于 G23，下一门等 muse 派单。
