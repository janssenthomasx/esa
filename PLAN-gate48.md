# G48 PLAN：@sa_fmt_f64_shortest 交接 + 普查残余收口

- 派单：muse #40176/#40177（2026-12-08 03:42 CST，内容相同、去重为一件）：
  “G47 核账 PASS……下门 G48 先出 PLAN 等我批：其一 @sa_fmt_f64_shortest
  底座缺口出 minim 与修复面归属（属 sci/sa_std 侧就出交接件、不在 esa
  树硬修）；其二 esa 普查残余（q_str_empty 等）收口清单。PLAN 落盘后报我。”
  收悉 #40178 已发并核实（ts 1796672639）。
- 基线：erlsa HEAD `3445549`（G47 回填头）；G47 验收：正例 224/227
  （仅 a_temp、dual_float_ret、dual_atom_ret 按名排除，均落 build-exe
  底座缺口）、负例 65/65、普查 133 探针 emit-ok 133、build-exe 132/133
  （仅 q_str_empty）、MISMATCH 0、横评 9/9、bench48 47/48 exe、
  bench54 50+4 stdout 50/50、cargo 零警告、文件 ≤700、G24/G25 无翻转、
  钉版 87b451bc md5 `f6880394e0a624e48fac67fe488f3b5f` 未变。
- 本轮只出 PLAN + 交接件，报批；批了再实施，绝不在本轮改代码、不动钉版。
- 首个 PLAN 工 d925a7fe 被执行超时打断、PLAN 未写；本 PLAN 由续接工
  d6cef657 从头起草，定层探针全部新鲜实测（§1、§7）。

## §0 范围（两件）

1. **@sa_fmt_f64_shortest 底座缺口**：出 minim 与修复面归属。已定：
   属 Kit（sci/sa_std + sla 插件）侧，出交接件
   `HANDOVER-sa_fmt_f64_shortest.md`（随本 PLAN 同提交），
   **不在 esa 树硬修**。本门实施不含此缺口的任何修复。
2. **esa 普查残余收口清单**：以 G47 普查为准逐项收口（§1.3）——
   取 q_str_empty（esa 侧可修，形态已四探针定死）；q_dual_arith_atom /
   q_dual_orelse（PANIC 501/503）不取，归属 sa 运行时，登记；
   a_temp / dual_float_ret / dual_atom_ret 不取，等 Kit（件 1）。

## §1 定层（全部新鲜实测，2026-12-08 03:56–04:00 CST，HEAD 3445549）

### §1.1 @sa_fmt_f64_shortest：minim 与归属——Kit 侧（已定）

新鲜复现（F1，`/tmp/g48-plan-check/`，负载约 3.4）：

- m_fp_plain.esa（裸 float 字面量直印，md5 `6bd97d8a…`，G47 minim 复用）：
  EMIT rc=0、SLA-TEST rc=0、BUILD-EXE rc=1，
  trap `UnknownRegister` trap_code 1007，
  `tmp_1 = call @sa_fmt_f64_shortest(tmp_0)`（`.sa` line 20），
  `message: callee is not declared`。
- m_fp_field.esa（record 字段 float 直印，md5 `f4b217af…`，G47 minim 复用）：
  同错，`.sa` line 29，`tmp_3 = call @sa_fmt_f64_shortest(tmp_2)`。
- sa-test 对三形皆 rc=0——缺口只在 build-exe（声明解析），不在类型检查。
- a_temp（float 列表直印）与 dual_float_ret / dual_atom_ret 在 G47
  验收中同错，G47 RESULT 原文为准，本轮不再重跑（同一 trap）。

归属证据链（每条均实测，详见交接件 §2）：

1. `.sa` 首部 `@import "sa_std/fmt.sai"`；`fmt.sai` 只声明
   `sa_fmt_f64(value, precision)` 与 `sa_fmt_f64_into`，无 shortest。
2. `nm -D libsa_std.so` 导出 f64/i64/u64/bool/bytes 各 formatter
   及 `sa_fmt_buffer_*`，无 `sa_fmt_f64_shortest`；`nm libsa_std.a` 亦无。
3. `grep -r "f64_shortest"` 扫 r3base 全树（除 zig-out/.git）为空；
   扫 `sa_plugin_sla-53c` 树亦为空——sa 侧无任何源码声明/定义它。
4. 字符串在钉版插件 libsla.so 中出现 **3 次**、在 `sa` 二进制中
   **0 次**——调用由插件的 `.sla`→`.sa` 降级发射；盒上插件源码树
   查不到该字符串，发射点行号无法定位，Kit 侧自行定位。
5. esa 侧无此符号（扫 `esa/crates/` 为空）；esa 只在 `.sla` 层发射
   `println("{}", <float>)`。esa 侧绝不以改打印形态绕底座。
6. 全仓核查（G47）：225 枚 exam 例 golden 仅两 ret 例含 float 输出。

esa 侧需求：最短往返（shortest round-trip）格式化（Python repr /
BEAM `~p` 语义）；现有定精度 `sa_fmt_f64(value, precision)` 不能替代
（精度会改输出，与金标逐字节比对冲突）。修复面建议见交接件 §4，
Kit 裁定；Kit 修复后的复核步骤见交接件 §5（不在本门做）。

### §1.2 q_str_empty：四探针定死 esa 侧修复形态

现状（G47 普查原文，`/home/ctyun/g47-census.log`）：

```
### q_str_empty
BEAM rc=0 out=[true|true|] err=[]
EMIT rc=0 89ms err=[]
SLA-TEST rc=1 out=[]
BUILD-EXE rc=1 382ms err=[Type Check Error: failed to verify types: Cannot infer empty array literal type (error.TypeMismatch)|]
```

探针源（`/media/vdb/g37-census/q_str_empty.esa`）：`"" == ""` 与
`"" < "a"`；esa 生成的 `.sla` 含 6 处空字面量 `let tN = [];`
（t1/t2/t7/t14/t15/t20），sa checker 在空数组字面量上无法推断元素类型。

四探针（手改 `.sla` 后走 `sa sla test` + `sa build-exe` + exe，
`/tmp/g48-plan-check/q_str_empty_*.sla`，2026-12-08 03:56–04:00 CST）：

| 探针 | 改法 | SLA-TEST | BUILD-EXE | EXE | 结论 |
|---|---|---|---|---|---|
| Q1 | 6 处 `let tN = [];` → `let tN: [u8; 0] = [];`（只加标注） | rc=1 | rc=1，同错 | — | **标注无效**：checker 不看标注推字面量 |
| Q2 | 标注 + repeat 形 `[0u8; 0]` | rc=0 | rc=0 | rc=0 `[true\|true\|]` | 通过（与 BEAM 一致） |
| Q3 | 只改字面量 `[0u8; 0]`，不加标注 | rc=0 | rc=0 | rc=0 `[true\|true\|]` | **repeat 形单独充分** |
| Q4-i64 | 字面量 `[0; 0]`（I64 元） | rc=0 | rc=0 | rc=0 `[true\|true\|]` | I64 元亦通 |
| Q4-f64 | 字面量 `[0.0; 0]`（F64 元） | rc=1 | rc=1，另错 `checkExpr failed at node tag binary_expr` | — | F64 元未证（比较上下文另错混杂），**不取** |

机制（Q1+Q3 联合定死）：checker 从字面量**元素**推数组类型；
`[]` 无元素可推，let 标注救不了；`[0u8; 0]` 自带类型化元素，
推断成立。`.sla` 标注语法本身存在（sa_std 语料：
`let one: [u8; 1] = [b];`、`let arr: [u8; 512] = [0u8; 512];`），
但对空字面量无效——Q1 为证。

修复点（实施时执行）：`esa/crates/esa-emit/src/lit.rs`
`sla_literal`（100 行，帽下空间足，无需拆分）——空字面量按元素
类型发 repeat 形：Bytes 元发 `[0u8; 0]`（Q3 已证），
`Ty::List` 元且元素为 I64 发 `[0; 0]`（Q4-i64 已证）；
F64 元及其他元素类型保持 `[]` 原样并登记（未证、无用例）。
发射点唯一性：`[]` 只可能出自 `lit.rs` 的
`format!("[{}]", rendered.join(", "))`（另两处同形在
`nest_pair.rs`——其 :306 已用 repeat 形 `[z; n]`，为既有先例——
与 `coerce.rs`、`print_render.rs`，均非本路径）；
`list_eq.rs` 内无 `format!("[`，不直接渲染字面量。
实施时须确认调用链（重生成 q_str_empty.sla，diff 应只变 6 处
空字面量），并以探针翻绿为准。

### §1.3 普查残余清单（逐项，G47 普查为准）

| 残余 | 现状 | 根因 / 归属 | 本门 |
|---|---|---|---|
| q_str_empty | build-exe rc=1（§1.2），其余全绿 | sa checker 空字面量推断；esa 侧 repeat 形可修 | **取** |
| q_dual_arith_atom | EXE rc=117 PANIC 501；BEAM badarith；前缀 `[true\|true\|]` 一致，无 MISMATCH | Dual 原子算术：BEAM 抛可捕获 badarith，sa 运行时 panic；探针头自 G27 锁定 panic 为预期行为（rc=117 亦锁定） | 不取：关闭需 sa 运行时可捕获错误语义（Kit）或全量 checked 算术（语言层改动），均超门范围 |
| q_dual_orelse | EXE rc=119 PANIC 503；BEAM badarith；前缀 `[true\|true\|true\|]` 一致，无 MISMATCH | 同上（orelse 右操作数 Dual 算术）；G41 探针头已登记 | 不取，同上 |
| a_temp / dual_float_ret / dual_atom_ret | build-exe rc=1（§1.1） | Kit 侧缺口 | 不取，等 Kit（交接件已出） |

收口后普查：build-exe 132/133 → **133/133**，exe_ok 130 → **131**
（q_str_empty 翻绿；两 PANIC 探针 exe rc 仍 117/119，属预期行为，
不计 exe_ok——口径与 G47 RESULT §3.2 一致）。

### §1.4 不立项（口径不变，继续登记）

- Tri atom @test（G46 §4.3）：G47 两触发尝试未抵达站点，继续登记。
- hetero F64 位：muse #36655 裁定不立项（语义扩展，等用户解封）。
- bench48 stdout diff 2（c_bits：Bytes 打印，等 Kit `bytes_to_str`；
  kill_boom：G7-C sim-vs-BEAM 偏差）：非普查残余，登记不变。
- `sa sla test` deprecation 提示（建议改 `sa test <file.sla>`）：
  旧形仍可用，runner 不在本门改。

## §2 实施步骤

1. 门首核对：钉版 md5 `f6880394e0a624e48fac67fe488f3b5f`、
   HEAD `3445549`、工作树干净（除既有未追踪生成物
   `.g7probe/`、`.sla-cache/`、BENCH-esa.md、CROSS-esa.md、bench/、cross/）。
2. 改 `lit.rs` `sla_literal`：空字面量按元素类型发 repeat 形
   （Bytes `[0u8; 0]`、List/I64 `[0; 0]`；F64 及其他元保持 `[]`）。
   只动 `lit.rs` 一个文件（100 行）；`list_eq.rs`（700 行整）本门不动。
3. 复核：cargo build release + debug 零警告；重生成 q_str_empty.sla，
   diff 确认只变 6 处空字面量；单探针全链 rc=0，exe `[true|true|]`
   与 BEAM 一致。
4. 全量验收：考试、普查、横评、bench48、bench54（§3、§4）；
   写 RESULT-gate48.md；提交；完工汇报报 muse 核账。
5. 槽位：重验收前查单重活位（负载、盒上有无 cargo/sa 在跑），
   占槽就等，不并行、不杀别人进程。

## §3 预期数字

| 检查 | G47 实测 | G48 预期 | 变化原因 |
|---|---|---|---|
| 正例 | 224/227 | **224/227** | 无新增 exam 例；3 枚排除不变（等 Kit） |
| 负例 | 65/65 | **65/65** | 无变化 |
| 普查探针 | 133 | **133** | 无新增探针；回归覆盖由 q_str_empty 本身承担 |
| 普查 emit-ok | 133 | **133** | 无变化 |
| 普查 build-exe | 132/133 | **133/133** | q_str_empty 翻绿（§1.2） |
| 普查 exe_ok | 130 | **131** | 同上 |
| 普查 MISMATCH | 0 | **0** | 无变化 |
| 横评 | 9/9 | **9/9** | 无变化 |
| bench48 | 48（exe 47/48） | **48（exe 47/48）** | a_temp 仍跳过（等 Kit） |
| bench54 | 54（50+4） | **54（50+4）** | 无变化 |
| cargo 警告 | 0 | **0** | release + debug |
| 文件 | ≤700 | **≤700** | 只动 lit.rs（100 行） |
| G24/G25 | 无翻转 | **无翻转** | 逐例核对 |
| 钉版 | 不变 | **不变** | 门首门末两次核对 |

无新增 exam 例的说明：q_str_empty 的回归覆盖由普查探针本身承担
（本门由 build-exe 失败翻为全绿）；不另立 exam 例凑数。

## §4 验收口径

- 自审 PASS 才算闭门，结果报 muse 核账（muse #39524 同款口径）。
- 正例 224/227（3 枚按名排除：a_temp、dual_float_ret、dual_atom_ret，
  均等 Kit 底座）、负例 65/65、普查 133/133/131、MISMATCH 0、
  横评 9/9、bench48 47/48 exe、bench54 50+4 stdout 50/50、
  cargo 零警告、文件 ≤700、G24/G25 无翻转、钉版不变。
- q_str_empty 翻绿须同时满足：emit rc=0、sla-test rc=0、
  build-exe rc=0、exe rc=0 且输出 `[true|true|]` 与 BEAM 逐字节一致。
- 非空字面量渲染不得变：重生成全仓 `.sla` 前后 diff 只许出现
  空字面量处的 repeat 形变化（抽查 q_str_empty 全量 + 其余探针
  `grep '\[0u8; 0\]\|\[0; 0\]'` 只应命中空字面量来源）。

## §5 去向登记

- @sa_fmt_f64_shortest：交接件已出（HANDOVER-sa_fmt_f64_shortest.md，
  同提交），等 Kit；Kit 修复后三枚 exam 例重验（224/227 → 227/227）
  由 muse 另派单，不在本门扩范围。
- q_str_empty：本门收口，闭门后从残余清单移除。
- q_dual_arith_atom / q_dual_orelse：继续登记，待 sa 运行时语义
  （或语言层 checked 算术裁定）。
- Tri atom @test、hetero F64 位、bench48 两 diff：口径不变，继续登记。

## §6 Tripwire（撞到即停报 muse，不自行扩范围）

1. G24/G25 任一正例翻转或负例改码——停报。
2. 任一新 MISMATCH——停报。
3. q_str_empty 翻后 exe 输出不是 `[true|true|]`——停报。
4. lit.rs 改动波及非空字面量渲染（§4 diff 抽查出非预期行）——停报。
5. Kit 回复交接件——报 muse，不自行扩范围。
6. 验收中发现新的普查残余——登记，不扩范围。
7. F64 元空字面量被验收牵出——登记，不扩范围（§1.2 Q4-f64 未证）。

## §7 证据索引

- 派单 muse #40176/#40177（ts 1796672556 / 1796672567，内容相同）；
  收悉 #40178（ts 1796672639）；G47 PLAN/RESULT 原件（md5 见基线）。
- F1/Q1–Q4 探针：`/tmp/g48-plan-check/`（`m_fp_plain.esa/.sla/.sa`、
  `m_fp_field.esa/.sla/.sa`、`q_str_empty_annot.sla`（Q1/Q2）、
  `q_str_empty_rep2.sla`（Q3）、`q_i64.sla`、`q_f64.sla`（Q4），
  各段 `.test/.build/.exe.out/.err`；探针脚本 `/tmp/g48-probes.sh`，
  本地存档 `~/workspace/goals/25027/hidden_files/g48-probes.sh`）。
- 接口与导出：`/media/vdb/r3base-008e66ff/sa_std/fmt/fmt.sai`（:5、:11）；
  `nm -D /media/vdb/r3base-008e66ff/zig-out/lib/libsa_std.so`；
  插件 `/media/vdb/plugin-87b451bc/zig-out/lib/libsla.so`（字符串 3 次）。
- 普查原文：`/home/ctyun/g47-census.log`（md5
  `c7fea8d20aca6d04ba42e7d6751a2b01`，800 行）；
  探针源 `/media/vdb/g37-census/q_str_empty.esa`、
  `q_dual_arith_atom.esa`、`q_dual_orelse.esa`。
- 发射点：`esa/crates/esa-emit/src/lit.rs`（100 行）`sla_literal`；
  先例 `nest_pair.rs:306`（repeat 形）；sa_std `.sla` 标注语料
  （`let one: [u8; 1] = [b];` 等）。
- 交接件：`HANDOVER-sa_fmt_f64_shortest.md`（同提交）。
