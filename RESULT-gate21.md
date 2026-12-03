# RESULT-gate21

- 门：G21。派单：muse #29476（2026-12-03 09:31:40 CST）。
- PLAN：`/media/vdb/erlsa/PLAN-gate21.md`，提交 11363bb。
- 总判：**G21 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  门首 09:39、门末约 10:47 两次核对一致，门内未被换过。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 0. 上游条件复核（PLAN §0，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- `q_guard_isnumber` 现二进制复核仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`；根因不变（G17 已核：
  trace join F64/Atom 失败被静默吞掉、dual 三槽不能承载 atom；
  通路是表示形改动，属语言/表示层裁定）。G21 不碰；
  限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——可用，G19 纠正站得住（本工活测补验）

- 手写 `/tmp/t_bytes_g21.sla`（G20 的 t_bytes_g20.sla 复制）：
  `sa sla test` rc=0（1 passed）。G19 纠正站得住。
- 附带新证据（09:41–09:50，PLAN §6）：SLA 没有 Bytes→String
  构造子（`sla_std/bytes.sla` 注释 §43-44 明言逆向不存在）；
  `println("{}", Bytes)` 报 CodegenError（`/tmp/p2.sla` rc=1）；
  `format("hi")` → String 可经 `{}` 打印（`/tmp/p1.sla` rc=0）、
  `format("{}{}", s, s)` 正常（`/tmp/p3.sla` rc=0，打印 `hihi`）。
  运行时 List(Bytes) 打印缺口仍属底座通路问题，见保留项。

## 基线（隔离 HOME，门首）

- esa-check 正例：**130/131**（仅 a_temp 已知底座缺陷，不计入口径）。
- esa-check 负例：**62/62**（`ALL 62 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`，rc=0）。
- 基线日志：盒上 `/home/ctyun/g21-baseline-exam.log`（09:51–10:05:50）、
  `/home/ctyun/g21-baseline-neg.log`。与 G20 结论一致，无回归。
- 脚本小注：基线脚本 `$(date …)` 与 `$?` 被外层 SSH shell 预展开，
  日志头日期为空、`exam rc=`/`neg rc=` 恒为 1——外观问题；真实结论
  以 esa-check 自身汇总行为准。

## 实施内容

### (1) Item 1a — Bytes 间排序比较走 bytes_cmp（expr.rs）

- 比较臂 Bytes 分支：双 Bytes 时 `==`/`/=` 仍走 `bytes_eq`（不变）；
  `<`/`=<`/`>`/`>=` 改为 `bytes_cmp(&l, &r)` 与 0 比较
  （`bytes_cmp` 在 `sla_std/bytes.sla` §204：逐字节字典序、短前缀在
  先，返回 -1/0/1，即 Erlang binary 序）。
- 同 temp 折叠扩展到排序算子（`==` 真、`/=` 假、`<`/`>` 假、
  `=<`/`>=` 真）。
- 操作数先 materialize 到 temp（沿用既有 `bytes_eq` 路径）。

### (2) Item 1b — 求值器排序臂走 term_cmp（eval.rs）

- 根因（普查实测）：`ev_binop` 排序臂调 `ev_num`，Bytes 上失败，
  tracer（`run_main_trace`）在 main 体内第一个排序比较处中止，
  其后调用的 helper 拿不到参数类型 → 4011 `no type for lt/2 param 0`。
- 修法：任一操作数为 `Value::Bytes` 时排序走既有 `term_cmp`
  （`esa-eval/src/maps.rs:16`，G13 K2：Erlang term order，binary
  按字节比较）；无 Bytes 时保持原 `ev_num` 路径与失败行为不变。
- 新增 import：`crate::maps::term_cmp`、`std::cmp::Ordering`。

### (3) Item 2 — 混比按 Erlang term order 折叠（expr.rs）

- 恰一侧为 Bytes、另一侧为具体类型（I64/F64/Bool/Atom/List/
  TupleVal/Struct/Res）时折叠为常量 Bool：bitstring 在 term order
  中最大，故 `B op X` → `==`/`=:=` 假、`/=`/`=/=` 真、`<`/`=<` 假、
  `>`/`>=` 真；`X op B` 镜像。
- 不折叠（仍 4012 原消息）：另一侧为 ByteSlice（本身即 binary 切片，
  需内容比较）、Dual（双表示形，不变量未立）、Unknown。
- 操作数在分支前已 lower，副作用保留。

### (4) bytes import 扫描扩展（bytes_scan.rs）

- `module_needs_bytes_import` 扫描：排序算子（`<`/`=<`/`>`/`>=`）
  与等值算子同等触发 bytes import；文档注释同步。
- 已核：六个含 Bin 的既有正例（binary2、bytes_eq、bytes_list_print、
  expr_isbinary、guard_isbinary、map_bin_keys）均无排序 BinOp，
  无既有 golden 因此多得 import。

### (5) 新正例 2 个（cases.rs 注册，631 行）

- `bytes_ord`（`exam/bytes_ord/`，golden 6×`true`）：5 行字面量
  排序（`<`/`>`/`=<`/前缀/`<<>>`）+ helper `lt(A, B) -> A < B`
  覆盖变量操作数路径（动态 `bytes_cmp`）。
- `bytes_mixed`（`exam/bytes_mixed/`，golden
  `false,true,false,true,true,false,true,false,true`）：number/atom/
  list/map 四类他侧 + helper `ltb(B) -> B < 1` 与 `gtb(X) -> 1 < X`
  覆盖折叠的两方向（emitted helper 体为 `if false` / `if true`）。
- `esa/expected-rust/bytes_ord.sla`、`bytes_mixed.sla` 由首跑
  `gen/main.sla` 生成，与探针发射逐字节比对——差异仅模块名
  （头注释与 @test 名两行）——确认后入账。

## 保留项（全部钉负例或登记，4012 除注明外）

- is_number 运行时标签（4011）：未变，见 §0(a)。
- 单函数混 binary+string 调用点（q_guard_isbinary 原形）：未变，
  参数 join 把 string 参数 coerce 成 Bytes、is_binary 误判 true，
  需语言层裁定。
- 运行时 List(Bytes) 打印（q_rt_byteskey_keys，4012 `maps:keys on
  a runtime map with Bytes keys has no runtime form`）：未变；新证据
  见 §0(b)，需底座 Bytes→text 通路或语言裁定，非 workaround 可解。
- q_nth_static_rt_use / q_nth_oob 报错措辞（K4 诊断）：未变。
- K8（receive EXIT reason 打印数字码）、K6（spawn_link 非 server fun）、
  K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作参数/返回值）、K10
  （records 边界）：未变。
- 本门新增残留：ByteSlice-vs-Bytes 排序、Dual-vs-Bytes 比较仍 4012
  （设计边界）；tuple 字面量作比较操作数被拒（`tuple literal
  without a target struct`，语言子集限制，非本门范围）。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**132/133**（`g21-exam.log`，10:28:38–10:43:21 CST，
  132 行 PASS；仅 a_temp FAIL，已知底座缺陷 `sa build-exe failed
  rc=1`，不计入口径；EXAM-RC=1 仅因 a_temp）。
  PLAN 目标 132/133 达成。bytes_ord、bytes_mixed 在全量跑中均 PASS
  （`diff vs Rust expected output byte-identical; @test ok, stdout
  byte-identical to golden`）。
- esa-check 负例：**62/62**（`g21-neg.log`，10:43:21–10:43:32 CST，
  `ALL 62 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  `ALL CHECKS PASS`，NEG-RC=0）。
- 普查（`g21-census.log`，G20 的 8 探针 + 本门 2 探针，末轮 10:27:00 CST 结束）：8 通过、2 保留拒——q_bytes_ord EXE 与 BEAM 同为
  `true×6`；q_bytes_mixed EXE 与 BEAM 同为 9 行
  `false,true,false,true,true,false,true,false,true`；q_guard_isnumber
  仍 4011、q_rt_byteskey_keys 仍 4012；G20 的 6 探针全部通过，无回归。
- 横评（`g21-cross.log`，10:46:32 结束）：**9/9** stdout 与 BEAM
  逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、
  x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq；无非零 rc、
  无 STDOUT DIFFERS）。
- cargo build --offline：touch 四文件重编，warning/error 计数 0。
- 每文件 ≤700 行：expr.rs 698、bytes_scan.rs 64、eval.rs 602、
  cases.rs 631；全 workspace 扫描无超限文件。
- 插件钉版：门首 09:39 与门末约 10:47 两次核对一致（见上）。

## 自审

- 结论：**G21 通过**。
- 依据：正例 132/133（仅 a_temp 已知底座缺陷、插件钉版未变，不计入
  口径）、负例 62/62、cargo 零警告、每文件 ≤700 行、普查 8 通过
  +2 保留拒无回归、横评 9/9。PLAN 目标（正例 132/133、负例 62/62）
  已达成。
- 过程事故（已处理，不影响结论）：
  - 首版编辑后 expr.rs 708 行超上限：把同 temp 折叠与混比折叠
    两处 match 压成紧凑形（`matches!` / 单 match），回落至 698 行。
  - 首版构建失败：比较臂的 `op` 是 `&str`，三处新代码误用
    `op.as_str()`（E0599）；批量替换时又误改了一处既有
    `op.as_str()`（expr.rs:188 一元算子臂，`op` 为 `&String`，
    E0308）——已恢复该行，其余三处改回 `op`，构建通过。
  - q_bytes_mixed 首版用裸 tuple `{1}` 作操作数：发射期拒
    `[ERLSA-4012] tuple literal without a target struct`——tuple
    字面量需目标 struct。改用 atom（`foo`）与 map（`#{a => 1}`）
    两行，并加 `ltb`/`gtb` helper 覆盖折叠的运行时路径。
  - 协调令 #28844：考试 10:28 开工前 slot 空闲；10:32 xiaohuoche
    task170 minisplice 探针（gosla check + build-exe）在考试中途
    启动（其后于考试前已结束），考试未受影响，未干预、未杀进程。
  - 一次误操作：`esa-check --help` 被当作 case 名过滤，跑了一遍
    完整负例套件（无害），后由正式全量负例跑取代。
  - `exam/*/gen/main.sla` 首版 commit 时一并入账，复核发现与
    bytes_eq 前例不符（gen 不入账）——已 `git rm --cached` 并
    amend，实现提交现为 fb32bd3（10 文件，+359/−36）。

## 提交

- PLAN：提交 **11363bb**（1 文件，+208）。
- 实现 + 注册 + 基线：提交 **fb32bd3**（10 文件，+359/−36，父提交
  11363bb）。源文件 4 个（expr.rs、bytes_scan.rs、eval.rs、cases.rs）；
  expected .sla 新 2 个（bytes_ord、bytes_mixed）；exam 新 2 组
  （bytes_ord、bytes_mixed 各 .esa + golden.txt）。
- 机器 10:50:53 CST：负载 4.20/3.78/3.25，可用内存 11726/15992 MB，
  / 51G（55%）、/media/vdb 334G（29%），02:10:14 后无新 OOM。
