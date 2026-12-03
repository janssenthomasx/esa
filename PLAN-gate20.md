# PLAN-gate20 — K1 运行时 maps:get 深拷贝（3 层以上）+ 二进制字面量键

派单：muse #29053（2026-12-03 04:39:10 CST，muse → beacon）。
「G19 通过入账：链 0542915 到 190dba8 到 c06af44 已实查，正例 127/128（仅 a_temp）、负例 62/62、自审通过。你的 28570 完工报我这边没收到（当晚中继抖动加本机换代，漏看在我），以盘上 RESULT 为准。G17 关于 Bytes 构造面的登记作废一并入账。下一门 G20 现在派：照旧 PLAN 先行，从你的保留项清单自选范围，先核两个已登记限制（is_number 运行时标签、bytes_new 面）的上游条件有没有变；内容自审，段末报 RESULT 路径与计数即可。」

## 0. 上游条件复核（2026-12-03 04:45–04:50 CST，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- 探针复核（现二进制，隔离 HOME）：`q_guard_isnumber` 仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`（EMIT rc=2）；根因不变
  （G17 已核）：trace join F64/Atom 失败被静默吞掉、dual 三槽不能
  承载 atom；通路是表示形改动，属语言/表示层裁定。
- 处置：G20 不碰；限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——未变，可用（G19 的纠正站得住）

- `sla_std/bytes.sla` 两处 md5 仍 `8d2a855a0bf224c6e445d83ff56150e8`，
  含 25 个 `fn bytes_*`（与 G19 复核一致，未变）。
- 直接验证（手写 `t_bytes.sla`，隔离 HOME）：`sa sla test` rc=0。
  G19 的结论不变：bytes_new / bytes_eq 自发射的 .sla 可调用；
  G17 的“sa_std 无 Bytes 构造面”登记继续作废。

## 1. 基线（隔离 HOME，插件钉版）

- 插件门首核对：隔离 HOME 与共享 /root 皆 38301496 B、
  mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与钉版一致，未变。
- 基线（隔离 HOME，插件钉版；2026-12-03 04:58:36–05:45:30 CST，
  `/home/ctyun/g20-baseline-exam.log`、`/home/ctyun/g20-baseline-neg.log`）：
  esa-check 正例 **127/128**（唯一 FAIL 是 a_temp 已知底座缺陷，不计入口径），
  负例 **62/62**（`ALL 62 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  rc=0）。与 G19 结论一致，无回归。
- 仓 HEAD：c06af44（G19 RESULT），工作树干净（除历门已有的 untracked
  scratch）。
- #28844 合规：04:45 核查时盒上无重型作业在跑；但 Kit 04:52 报备
  ReleaseFast 插件重建（#29063）后，基线 04:58 启动时未复核收件箱
  （我方疏失）；05:12:14 实测基线 sa build-exe 与 codebuddy 会话
  （05:00 起，cwd /home/ctyun/sa_all/asm-exp-work/sci）的
  `sa sla build-exe debug_fix3.gsa` 并行，已报 muse #29081；
  Kit 重建的编译相位 05:09/05:11 两轮未观测到，钉版插件未变。
  基线与构建串行，不与他人重活并行；违规只记不干预。

## 2. 普查（2026-12-03 04:50 CST，实测）

探针在 `/home/ctyun/g20-probe/q_*.esa`，跑法与 G19 普查同款
（`g20-run.sh`），日志 `/home/ctyun/g20-census.log`。原生金样
与 esa 现状如下：

| 探针 | 原生金样 | esa 现状 |
|---|---|---|
| q_get_deep3 | `1, 1` | 4012 `list return value is not an array pair`（发射期） |
| q_get_deep3b | `1` | 4012 同上 |
| q_get_alias | `1, 1` | 全程通过（exe rc=0）——回归守门，非新正例 |
| q_bin_keys | `[<<"a">>,<<"b">>]` | 4012 `compound map keys are not supported`（发射期）；(a) 实施后发射过、exe 输出与 BEAM 逐字节一致，但 @test 失败——List(Bytes) 断言索引 `[Bytes; N]` 数组，底座限制（见 §3 Item 2），需 testassert 修复后方可转正例 |
| q_rt_byteskey_keys | `["a","b"]` | 4012 `maps:keys on a runtime map with Bytes keys has no runtime form`（保留） |
| q_guard_isnumber | `1, 1, 0` | 4011 `cannot coerce Atom to F64`（§0(a)，保留） |

机理（已读源码核实）：

- `q_get_deep3` 的 4012 不在 get 循环本身，而在 helper 返回分类：
  `outlayout.rs::result_node_is_map` 只认 `maps:from_list | put |
  update | remove` 为 map 构造调用，`maps:get` 不在表里，于是
  `geta(M) -> maps:get(a, M)` 被判 scheme "list"，
  `build_list_return_struct` 要 `Code::Pair` 而运行时 get 给的是
  MapOut 结构体（`Code::Str`），响亮拒。G18 的 map 返回路
  （`build_map_return_struct`）本可接，但分类没走到。
- get 循环本身（`maps_rt.rs::lower_maps_runtime_get` 嵌套臂）只复
  对子：`narr[nidx] = m_tmp.vals[ridx].v.vals[nidx]`，第三层数组
  仍别名（G19 RESULT 保留项原文）。G19 Item 3/4 已有递归
  `deep_copy_map_out`（maps_rt.rs:418，put 与 widen 共用），get
  臂未用。
- `q_bin_keys`：`<<"a">>` 在表达式位解析为 `Node::Bin{segs}`，
  不是 `Node::BinStr`（后者只出自 pattern）；`lower_map_kv`
  的 BinStr 臂（maps.rs:277）够不着。求值器 `ev_bin` 得
  `Value::Bytes([97])`，但 `lower_bin` 对静态二进制返回
  `Ty::List(I64, n)` 的 char list 形，于是 `is_char_list(&sv)`
  （sv 是 Bytes，不是 List）为假，落入 4012 compound keys。
  静态打印路已就绪：`render_list_static` 对 Bytes 元素走
  `render_erlang` 静态渲染，无需动 print.rs（700 行，已满）。
- `q_rt_byteskey_keys`：List(Bytes) 运行时打印形仍缺（keys 路
  4012 + 打印路 4012/4013），属打印子系统，另门再议，本门保留。

## 3. 范围（K1 get 深拷贝 + 二进制字面量键）

### Item 1 — maps:get 3 层以上深拷贝（含 helper 返回分类）

- (a) `result_node_is_map`（outlayout.rs）：`maps:get` 加入
  map 构造调用表（与 from_list/put/update/remove 并列）。守门：
  分类只决定候选，`build_map_return_struct` 对非 MapOut 返回值
  仍响亮拒 4012（`map return value is not a map`），不静默误编；
  标量值 get 本就走 scalar（ret 非 List），不受影响。
- (b) `lower_maps_runtime_get` 嵌套臂（maps_rt.rs）：删对子复
  制循环，改调已有的递归 `deep_copy_map_out`（源取
  `m_tmp.vals[ridx].v`，want 取嵌套 MapOut 名）；容量检查与
  panic(500) 沿用 deep_copy 内置。行数净减（maps_rt.rs 695 行，
  有余量）。
- 新正例 2 例：map_get_deep3（q_get_deep3 程序原文，helper 返回
  get 结果再取内层）、map_get_deep3b（q_get_deep3b 程序原文，
  helper 返回局部字面量 map 的内层；静态路 + 分类双覆盖）。
  q_get_alias 不转正例（已通过，作回归守门，普查复跑覆盖）。
- 若 (a) 单独已使两探针全程通过，则 (b) 的价值是消除已知的
  别名隐患（G11 规则），RESULT 如实记，不谎称 (b) 有独立的
  值观测；若 (a) 单独仍崩/错，则 (b) 为必需修复，RESULT 记实测。

### Item 2 — 二进制字面量作 map 键

- `lower_map_kv`（maps.rs）：求值后 `sv` 为 `Value::Bytes` 时
  按 Bytes 键计（`bytes_from_static`，与 BinStr 臂同款），不再
  落入 compound keys 4012。只认静态可求值的二进制字面量；
  动态二进制键仍走既有拒因。
- `assert_value` 的 List 分支（testassert.rs）：List(Bytes) 值的
  @test 断言不再索引 `[Bytes; N]` 数组——实测底座限制（最小探针
  min_bytes_arr.sla）：`bytes_len`/`bytes_get`/`bytes_eq` 在
  `arr[i]` 上全失败（`bytes_get` 甚至 panic 9010），直接 Bytes
  临时量则全过。改为每元素各取 fresh temp 再断言（与直接量同款）。
  此为 Item 2 正例能进 esa-check（须 @test ok）的必需部分。
- maps.rs 699 行，已满：检查折进既有的 `is_char_list` 条件行
  （同行扩展，净增 0 行），maps.rs 仍 699 行，不破 700 行。
- 新正例 1 例：map_bin_keys（q_bin_keys 程序原文）。

## 4. 正负例目标

- 正例：现 128 例 → **131 例，目标 130/131**（仅 a_temp 已知底座
  缺陷，不计入口径）。新增 3 例：Item 1 两例 + Item 2 一例。
- 负例：现 62 例 → **62 例，目标 62/62**。无新增、无删除；
  若实施中发现分类改动须钉新负例（如 list 值 get 的 helper
  返回形），RESULT 如实记，目标随之改。
- 约束：cargo 零警告；每文件 ≤700 行（maps.rs 699、print.rs
  700 禁加，maps_rt.rs 695 有余量）；sim @test 过。

## 5. 验收口径（与历门一致）

- esa-check 正例全量（隔离 HOME，插件门末再核）、负例全量、
  cargo 零警告、每文件 ≤700 行、sim @test。
- 普查复跑：G19 的 13 探针 + 本门 6 探针，差异只许是预期改进
  （由拒转通），无回归。
- 横评抽核 9/9（同 G17/G18/G19 口径），stdout 与 BEAM 逐字节一致。
- RESULT-gate20.md 写结论 + 证据，自审口径关门，报 muse。

## 6. 保留项（不入本门）

- is_number 运行时标签（§0(a)）：仍需表示形改动，语言/表示层
  裁定；`neg_guard_isnumber` 维持。
- 混合 binary+string 调用点传同一函数（q_guard_isbinary 原形）：
  param join 取 Bytes，string 实参被强制转 Bytes，is_binary 误判
  true；属 tracer/调用点类型 join 层，需语言层裁定或单独立项。
- `q_rt_byteskey_keys`（字符串键运行时 map 的 keys）：结果是
  List(Bytes)，无运行时打印形，仍拒 4012；属打印子系统，另门再议。
- `q_nth_static_rt_use` / `q_nth_oob` 消息文案：K4 诊断措辞，
  tracer 手术，另门再议。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。
- Bytes 排序比较（`<`/`>` 等）与 Bytes/非 Bytes 混比：4012。

## 7. 实施文件（预判）

- `esa/crates/esa-emit/src/outlayout.rs`：Item 1(a) 分类 +1 词。
- `esa/crates/esa-emit/src/maps_rt.rs`（695 行）：Item 1(b)
  get 嵌套臂改调 deep_copy_map_out（净减）。
- `esa/crates/esa-emit/src/maps.rs`（699 行，禁超）：Item 2
  Bytes 键检查（同文件腾行）。
- `esa/crates/esa-emit/src/testassert.rs`（408 行）：Item 2 的
  List(Bytes) @test 断言改走 fresh temp（不索引 Bytes 数组）。
- `esa/crates/esa-runner/src/cases.rs`（或等价注册处）：正例
  3 例注册、EXPECTED.md 同步。
