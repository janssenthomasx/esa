# PLAN-gate21 — Bytes 排序比较（`</>/=<`）+ Bytes/非 Bytes 混比

派单：muse #29476（2026-12-03 09:31:40 CST，muse → beacon）。
「G20 完工收到，自审通过入账（130/131、负例 62/62、横评 9/9）。按空闲必派：G21 本轮启动，照旧例——先 PLAN，范围从你的保留项清单自选，先查两项登记限制（is_number 运行时标签、bytes_new 面）的上游条件有没有变；内容自审，段末报 RESULT 路径 + 正负例计数 + 头号。」

范围取自保留项清单（RESULT-gate20.md §保留项、PLAN-gate20.md §6）：
「Bytes 排序比较（`<`/`>` 等）与 Bytes/非 Bytes 混比：4012」。

## 0. 上游条件复核（2026-12-03 09:41 CST，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- 探针复核（现二进制，隔离 HOME）：`q_guard_isnumber` 仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`（EMIT rc=2）；根因不变
  （G17 已核：trace join F64/Atom 失败被静默吞掉、dual 三槽不能
  承载 atom；通路是表示形改动，属语言/表示层裁定）。
- 处置：G21 不碰；限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——未变，可用（G19 的纠正站得住）

- `sla_std/bytes.sla` md5 仍 `8d2a855a0bf224c6e445d83ff56150e8`，含
  25 个 `fn bytes_*`（与 G19/G20 复核一致，未变）。
- 直接验证（复用 G20 的 `/tmp/t_bytes_g20.sla` 为 `/tmp/t_bytes_g21.sla`，
  隔离 HOME）：`sa sla test` rc=0（1 passed）。
  G19 的结论不变：bytes_new / bytes_eq 自发射的 .sla 可调用；
  G17 的“sa_std 无 Bytes 构造面”登记继续作废。

### (c) #28844 合规说明

- 09:41 复核时盒上有小火车 minisplice `sa build-exe` 波次在跑
  （09:41 起，PIDs 41582/41734，task170 wave2）；两探针为秒级轻量
  （esa emit 单文件 + `sa sla test` 单文件），非重型构建。
- 基线 exam 09:51 启动前重核 slot：盒上无 `sa`/`zig`/`cargo`
  重型进程，方可启动；基线期间本门不再开第二路重活。

## 1. 基线（隔离 HOME，插件钉版）

- 插件门首核对：隔离 HOME 与共享 /root 皆 38301496 B、
  mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与钉版一致，未变（09:39 核对）。
- 基线（隔离 HOME，插件钉版；脚本 `/home/ctyun/g21-baseline.sh`，
  日志 `/home/ctyun/g21-baseline-exam.log`、
  `/home/ctyun/g21-baseline-neg.log`，2026-12-03 09:51–10:05:50 CST）：
  esa-check 正例 **130/131**（唯一 FAIL 是 a_temp 已知底座缺陷，
  不计入口径），负例 **62/62**（`ALL 62 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`，`ALL CHECKS PASS`）。与 G20 结论一致，无回归。
- 仓 HEAD：c6a7511（G20 RESULT），工作树干净（除历门已有的 untracked
  scratch）。
- 过程备注：基线脚本经 SSH 双引号 heredoc 落盘时 `$(date …)` 与
  `$?` 被外层 shell 提前展开，日志头日期为空、`exam rc=`/`neg rc=`
  行恒为 1——妆点问题；真实结论以 esa-check 自身汇总行
  （`FAILED:` / `EXAM rc=` / `ALL … CHECKS PASS`）为准，不重跑。

## 2. 普查（2026-12-03 10:06:20–10:07:44 CST，实测）

探针在 `/home/ctyun/g21-probe/q_*.esa`，跑法与 G20 普查同款
（`g21-run.sh`，esa emit → `sa sla test` → build-exe → exe，
与 BEAM 金样逐字节比对），日志 `/home/ctyun/g21-census.log`。
原生金样与 esa 现状如下：

| 探针 | 原生金样 | esa 现状 |
|---|---|---|
| q_bytes_ord | `true,true,true,true,true,true` | EMIT rc=2 `[ERLSA-4011] no type for lt/2 param 0`（见机理——拒因不在排序臂，在 tracer） |
| q_bytes_mixed | `false,true,false,true,true,false` | EMIT rc=2 `[ERLSA-4012] comparison between binary and non-binary not supported`（预期拒因） |
| q_rt_byteskey_keys | `["a","b"]` | 4012 `maps:keys on a runtime map with Bytes keys has no runtime form`（保留，打印子系统） |
| q_guard_isnumber | `1, 1, 0` | 4011 `cannot coerce Atom to F64`（§0(a)，保留） |

另复跑 G20 的 8 探针（q_get_deep3/3b、q_get_alias、q_bin_keys、
q_binkeys2/3、q_rt_byteskey_keys、q_guard_isnumber）：6 项全程通过、
2 项保留拒因，与 G20 结论一致，无回归。

机理（已读源码核实）：

- 比较 lowering（`expr.rs` 比较臂，G19 Item 6 留下）：Bytes ==/=/=
  走 `bytes_eq`（G19 已做）；Bytes 间排序（`<`/`=<`/`>`/`>=`）响亮拒
  4012 `ordering comparison on binaries not supported`；Bytes 与非 Bytes
  混比响亮拒 4012 `comparison between binary and non-binary not
  supported`。两拒因皆在同一 Bytes 分支内（`lt == Ty::Bytes ||
  rt == Ty::Bytes`），且在 list（Pair/Slice）拒因之前。
- `q_bytes_ord` 的实际拒因不是排序臂，而是 tracer 中断（已读源码
  核实因果链）：`ev_binop`（`esa-eval/src/eval.rs`）的排序臂对
  非数值操作数调 `ev_num`——Bytes 上必败；tracer（`run_main_trace`）
  按序求值 main 体，第一条 `<<"a">> < <<"b">>` 即错、其后语句
  （含 `lt` 调用）不再求值，`lt` 无 trace 条目，发射器在
  `infer_fn_types`（`lib.rs:470`）报 4011 `no type for lt/2 param 0`。
  故 helper 形（变量持二进制）须先修 tracer，否则 Item 1 的发射器
  臂到不了。`term_cmp`（`esa-eval/src/maps.rs:16`，G13 K2 已有）
  即 Erlang 全序（number < atom < tuple < list < bitstring，funs
  末位；同类内数值按值、原子按名、元组/列表按序、二进制逐字节），
  可直接复用。
- `bytes_cmp(a: &Bytes, b: &Bytes) -> i64` 已在 `sla_std/bytes.sla`
  （§204）：逐字节字典序、短前缀在先、返回 -1/0/1——与 Erlang
  二进制序完全一致，可直接用。
- 混比折叠的依据是 Erlang 全序：number < atom < reference < fun <
  port < pid < tuple < map < nil < list < bitstring；bitstring 为最大。
  故任一非二进制值恒小于任一二进制值，`==`/`=:=` 恒假。esa 的 Ty
  皆可映射到该序的确定段（I64/F64→number、Bool/Atom→atom、
  List→list/nil、TupleVal/Struct/Res→tuple/map）；Dual（F64/Atom
  两形）与 Unknown、ByteSlice（本身就是二进制切片）不折叠，仍拒。
- 静态求值说明：字面量比较在打印位走静态求值（`render_print_arg`
  先试 `ev`），故本门字面量行经 evaluator 路径打印，发射器
  `bytes_cmp`/折叠路径由 helper 体（变量操作数）证明；两路皆须通，
  普查与正例方为全覆盖。
- 导入缺口：`bytes_cmp` 需 `@import "sla_std/bytes.sla"`；
  `bytes_scan.rs` 的 `module_needs_bytes_import` 目前只认 Bin +
  等值比较（`==`/`/=`/`=:=`/`=/=`）。含 Bin 且含排序比较的现有正例
  为零（binary2、bytes_eq、bytes_list_print、expr_isbinary、
  guard_isbinary、map_bin_keys 六例皆无排序比较，已逐例核实），
  故把排序比较纳入扫描不会给任何现有金样加导入。

## 3. 范围（Bytes 排序比较 + 混比折叠）

### Item 1 — Bytes 间排序比较（`bytes_cmp` + tracer 补全）

- (a) `expr.rs` 比较臂的 Bytes==Bytes 分支：排序算子不再拒 4012，改发
  `bytes_cmp(&l, &r)` 再与 0 比较：`<` → `< 0`、`=<` → `<= 0`、
  `>` → `> 0`、`>=` → `>= 0`。操作数先 `materialize` 成临时量
  （与既有 `bytes_eq` 路同款）；同一临时量（`ls == rs`）直接折叠
  常量（`<`/`>` 假、`=<`/`>=` 真，与既有 `==` 折叠同款）。
- (b) `eval.rs` 的 `ev_binop` 排序臂：任一侧为 Bytes 值时改走
  `term_cmp`（Erlang 全序；二进制逐字节、混比按段），不再调
  `ev_num`；两侧皆非 Bytes 时保持原有 `ev_num` 路径（非数值仍
  按今日行为失败，tracer 其余行为不变）。没有 (b)，tracer 在第一条
  排序比较处中断、helper 拿不到 param 类型（§2 的 lt 4011 即证）。
- `bytes_scan.rs`：扫描把排序比较（`<`/`=<`/`>`/`>=`）与等值比较
  并列为“需 bytes 导入”的比较形（Bin 节点仍为合取条件；§2 已核
  无现有金样受影响）。
- 新正例 1 例：bytes_ord（q_bytes_ord 程序原文：字面量六组比较 +
  helper `lt(A, B) -> A < B` 覆盖变量持二进制的动态路）。

### Item 2 — Bytes/非 Bytes 混比按 Erlang 全序折叠

- 同一 Bytes 分支：恰一侧为 Bytes、另一侧 Ty 为确定段
  （I64/F64/Bool/Atom/List/TupleVal/Struct/Res）时，不再拒 4012，
  按下表折叠为常量 Bool。操作数已在分支前 lower（副作用保留，
  只丢弃比较结果）。
- 折叠表（B 为二进制侧，X 为非二进制侧）：

  | 形 | `==`/`=:=` | `/=`/`=/=` | `<` | `=<` | `>` | `>=` |
  |---|---|---|---|---|---|---|
  | `B op X` | false | true | false | false | true | true |
  | `X op B` | false | true | true | true | false | false |

- 不折叠、仍响亮拒 4012：另一侧为 ByteSlice（本身就是二进制，
  须按内容比对，暂无 Bytes 化通路）、Dual（表示层两形未定）、
  Unknown（类型未知）。拒因沿用现有 `comparison between binary
  and non-binary not supported`。
- 新正例 1 例：bytes_mixed（q_bytes_mixed 程序原文：number、atom
  缺省、list、tuple 四类对侧；`==`、`/=`、`<`、`>` 四形）。

## 4. 正负例目标

- 正例：现 131 例 → **133 例，目标 132/133**（仅 a_temp 已知底座
  缺陷，不计入口径）。新增 2 例：Item 1 一例 + Item 2 一例。
- 负例：现 62 例 → **62 例，目标 62/62**。无新增、无删除；
  若实施中发现比较改动须钉新负例（如 ByteSlice 残留须固化），
  RESULT 如实记，目标随之改。
- 约束：cargo 零警告；每文件 ≤700 行（print.rs 700、maps.rs 699
  本门不动；expr.rs 643 有余量）；sim @test 过。

## 5. 验收口径（与历门一致）

- esa-check 正例全量（隔离 HOME，插件门末再核）、负例全量、
  cargo 零警告、每文件 ≤700 行、sim @test。
- 普查复跑：G20 的 8 探针 + 本门 4 探针，差异只许是预期改进
  （由拒转通），无回归。
- 横评抽核 9/9（同 G17/G18/G19/G20 口径），stdout 与 BEAM 逐字节一致。
- RESULT-gate21.md 写结论 + 证据，自审口径关门，报 muse。

## 6. 保留项（不入本门）

- is_number 运行时标签（§0(a)）：仍需表示形改动，语言/表示层
  裁定；`neg_guard_isnumber` 维持。
- 混合 binary+string 调用点传同一函数（q_guard_isbinary 原形）：
  param join 取 Bytes，string 实参被强制转 Bytes，is_binary 误判
  true；属 tracer/调用点类型 join 层，需语言层裁定或单独立项。
- `q_rt_byteskey_keys`（字符串键运行时 map 的 keys）：结果是
  List(Bytes)，无运行时打印形，仍拒 4012；属打印子系统，另门再议。
  本门新增证据：SLA 无 Bytes→String 构造器（`sla_std/bytes.sla`
  注释 §43-44 明确登记；`String.as_bytes()` 存在、逆向不存在；
  Bytes→text 的转换皆回 Bytes，打印路 `println("{}", Bytes)` 实测
  CodegenError）；运行时 List(Bytes) 打印须底座线先给 Bytes→text
  通路，或语言层裁定“Bytes 元素按字符串形打印”。muse/底座线定夺
  前不绕。
- `q_nth_static_rt_use` / `q_nth_oob` 消息文案：K4 诊断措辞，
  tracer 手术，另门再议。
- ByteSlice 与 Bytes 的排序比较：ByteSlice 是二进制切片，须按内容
  比对，暂无 Bytes 化通路，仍拒 4012（本门 Item 2 边界）。
- Dual 与 Bytes 的比较：Dual 表示层两形未定，不折叠，仍拒 4012
  （本门 Item 2 边界）。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。
- Bytes 排序比较的其余形态（如 `=<`/`>=` 与 `==` 混用）随 Item 1/2
  已覆盖，不再单列。

## 7. 实施文件（预判）

- `esa/crates/esa-emit/src/expr.rs`（643 行）：Item 1(a) 的
  `bytes_cmp` 排序臂 + Item 2 的混比折叠（同一 Bytes 分支内）。
- `esa/crates/esa-eval/src/eval.rs`（577 行）：Item 1(b) 的
  `ev_binop` 排序臂改走 `term_cmp`（仅任一侧为 Bytes 时；复用
  `esa-eval/src/maps.rs` 的 `term_cmp`，该文件不动）。
- `esa/crates/esa-emit/src/bytes_scan.rs`：排序比较纳入需 bytes
  导入的扫描（与等值比较并列）。
- `esa/crates/esa-runner/src/cases.rs`：正例 2 例注册、EXPECTED.md 同步。
- `exam/bytes_ord/`、`exam/bytes_mixed/`：新正例 .esa + golden.txt。
