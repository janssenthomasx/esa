# PLAN-gate51.md — G51: expr.rs 零行为变更拆分（前置项）+ 三枚排除项精确样本证据包与定层

派单：muse #41164（2026-12-08 15:08:14 CST，ts 1796713694）。“G50
核账 PASS，正式入账：提交链 6ec8b7c→0d2eb2e→64dc8de 我已在 erlsa
树直查对版（24 文件 +379/-20、正例 236/239 三枚按名排除、负例
65/65、普查 142、MISMATCH 0、钉版 f6880394 未变）。普查重建日志一事
如实记账：证据为重建 + 独立 cmp 139/142 字节同，这次认；下门起验收
脚本输出先落盘再管道，防 SIGPIPE 再丢日志。下一门 G51 先出 PLAN：
两件事——(1) expr.rs 已 698/700，先做零行为变更的拆分作前置项；
(2) (cxli) 三枚排除项（a_temp、dual_float_ret、dual_atom_ret）出
精确样本证据包并定层：样本 + 实测输出 + 期望输出 + 定层结论（esa
侧还是 sci 侧），修复只在定层落 esa 侧时才进 PLAN 范围，落 sci 侧就
只交证据包。PLAN 报我批后再实施。”收悉 #41166 已发（ts
1796713777）。巡查 15:08 轮派的首个 PLAN 工被执行超时打断、PLAN 未
写；主会话派续接工接手：门首核对已做（15:15 盒上实测，HEAD
1342513、RESULT-gate50.md 472 行 md5 4d2cf608…、钉版未变、监听
2041253、槽位无 cargo/rustc），三枚探针全部新鲜实测，本 PLAN 为唯一
报批件。本 PLAN 只起草报批，不实施、不动代码。

基线：G50 已闭门（自审 PASS，完工汇报 #41156；muse #41164 核账
PASS 正式入账）：HEAD 1342513，RESULT-gate50.md 472 行 md5
4d2cf6089e2e9a4ebdc1212168aec6b9，钉版 md5
f6880394e0a624e48fac67fe488f3b5f 未变。定层用 G50 release 二进制
esa/target/release/esa（15,697,656 B）。PLAN 实施前须先复核钉版未变
（见 §5 第一步）。本 PLAN 0 TBD。

## §1 选簇依据与定层总结论

范围按 muse #41164 两件事。定层结论：一项取（前置项：expr.rs
拆分，零行为变更），三枚只定层不修（证据包已出，均落 sci 侧，故无
修复进范围）。无新增正例、无新增普查探针。

### 前置项 — expr.rs 698/700 零行为变更拆分（取；唯一代码改动）

- 现状：expr.rs 698 行，仅 2 行余量；G50 RESULT 已登记“下门动前须
  先拆分”。本门先拆，不动任何语义。
- 拆分设计（纯移，无改）：把 `lower_binop`（expr.rs:375–696，322
  行）整段移至新文件 `expr_binop.rs`，以 `impl Translator` 块承接
  （G13 C7 把 lower_call 移至 expr_call.rs 的同形）；expr.rs 余
  376 行，新文件约 332 行；lower_expr（:137–374）仍在 expr.rs，调
  用关系不变（lower_expr :259 调 lower_binop；lower_binop 内 9 处调
  回 lower_expr，跨文件同 crate 互递归无碍）。
- 依赖面（已实测读码）：lower_binop 调 15 个 self 方法（coerce×12、
  lower_expr×9、record_field_bytes_operand×2、is_tri_out×2、
  is_dual_out×2、ev×2、dual_out_structs×2、dual_arith_operand×2、
  bytes_from_static×2、tmp×1、lower_tri_struct_comparison×1、
  lower_list_comparison×1、lower_dual_struct_comparison×1、
  lower_binary_comparison×1、guard_unsafe×1），另用 VEnv（expr.rs
  `pub type VEnv`，expr_call.rs 已有 `use crate::expr::VEnv` 前例）
  与 py_str_value（:235 处用）。新文件 import 照 expr_call.rs 形：
  `use crate::expr::{VEnv, py_str_value}; use crate::{Translator,
  Writer};` + lower_binop 体内所用 esa_ast 项；缺失项以 cargo 构建
  为准，构建零警告为硬线。
- lib.rs 行数约束（已实测）：lib.rs 恰 700 行，`pub mod` 63 行
  （:12–74），无连续空行。拆分需在 lib.rs 加 `pub mod expr_binop;`
  一行（按字母序插在 expr_call 与 fnlower 之间），同时把 esa_ast
  import 三行（:3–5）并为一行（69 列，未超行宽，内容不变）省 2
  行；净 700 → 699。**若并行后 lib.rs 仍 >700，即停报（见 §7），
  不另找凑行数的办法。**
- 行为等价验收（硬线）：拆分前后全仓 .sla 逐字节一致——实施前先对
  exam 239 例 + 普查 142 探针的 gen .sla 做 md5 快照落盘，拆分后逐
  项比对；任一字节不同即停报。另 exam/neg/普查/横评/bench 数须与
  §3 一字不差（见 §3.1）。

### 三枚排除项 — 精确样本证据包与定层（只定层，不修）

- 形：a_temp、dual_float_ret、dual_atom_ret 三枚均在 build-exe 失败
  （G45 起按名排除；G48 HANDOVER 已定 @sa_fmt_f64_shortest 缺口为
  插件侧、muse 登记排队 SEC 批后；muse #40961 ③ 要求等主会话的
  精确样本复验——本门补上）。
- 每枚证据包（§2.2–§2.4，全新鲜实测 2026-12-08 15:17 CST）：
  精确样本 + 实测输出 + 期望输出 + 定层结论。四项齐全，三枚的机
  制逐项一致：esa 发射合法（EMIT rc=0、sa-test rc=0、.sla 全文 0
  次 sa_fmt_f64_shortest）；失败在 build-exe，插件降级把
  `println("{}", <f64>)` 展开为对 @sa_fmt_f64_shortest 的调用，而
  该符号无声明、无导出（fmt.sai 只声明 sa_fmt_f64/_into；
  libsa_std.so 仅导出 sa_fmt_f64/_into），陷阱 1007 “callee is not
  declared”。
- **定层结论：三枚均落 sci 侧**（插件发射未声明符号 + sa_std 未提
  供符号；esa 侧无修复面）。按 muse #41164 口径，修复只在定层落
  esa 侧时才进 PLAN 范围——三枚均落 sci 侧，**故本门无修复进范围，
  只交证据包**（本 PLAN §2 即证据包全文；探针脚本与日志见 §8）。
- 不取：三枚的任何 esa 侧“绕行”修法（例如改写 float 打印路径避
  开插件展开）——那是改动发射语义以迁就缺失符号，属扩范围，且 G48
  已定归属为插件侧；若实施中发现 esa 侧确有发射责任，即停报重投。

### §1.3 底座缺口（沿用 G50 口径）

- q_dual_arith_atom / q_dual_orelse：G50 已定层（esa 按 G27 B 设计
  主动发射的守卫，行为正确、不算 bug；修法等 sa 运行时语义），仍
  预期 exe_fail（PANIC 501/503），不计入缺口；本门不碰。
- @sa_fmt_f64_shortest 缺口本身：G48 HANDOVER 已出，muse 登记排队
  SEC 批后；本门的三枚证据包即该登记的精确样本输入，不另立修复
  项。

### §1.4 核实后不立项的三项

- 新增正例 / 新增普查探针：拆分零行为变更、三枚不修，本门不加例、
  不加探针；验收数为 G50 末数原样复核（见 §3）。
- lit.rs F64/Atom 空列表臂、空元组 `{}` 字面量拒 4012、Tri atom
  @test 等 G50 §1.4 登记项：口径不变，继续登记，不取。
- expr.rs 其余函数（lower_expr 238 行、record_field_bytes_operand
  52 行等）：本次不动；下门若需再拆，另行定层。

## §2 定层证据（全部实测，非推测）

探针落盘盒上 /tmp/g51-plan-check/，G50 release 二进制
（15,697,656 B）；BEAM 金标 erlc + erl 实测（.esa 拷为 .erl）。
定层脚本 g51-probes.sh（本地副本
~/workspace/goals/25027/hidden_files/g51-probes.sh；探针日志
g51-probes.log 59 行，md5 f02d0ed6…）。探针链与 G50 同形
（HOME=/home/ctyun/g16-home、SA_PLUGIN_DEV=1、PATH 含 /tools/zig；
`esa <.esa> -o <.sla>` → `sa sla test` → `sa build-exe` → exe；
BEAM 对照 erlc + erl）。探针时盒上负载 11.31/10.81/8.75（他人
重活），三枚探针共 32 秒跑完，无构建、无抢槽。

### §2.1 拆分设计证据

- expr.rs 698 行，函数清单（行号实测）：py_str_value :15–48、
  elem_code :49–59、impl Translator { tmp :61–65、
  atom_code_global :66–84、record_field_bytes_operand :85–136、
  lower_expr :137–374、lower_binop :375–696 }、impl 收 `}` :698。
  待移块 lower_binop 322 行（375–696），移后 expr.rs 376 行。
- 新文件 expr_binop.rs 预算约 332 行（322 行移入 + 文件头注释约
  4 行 + import 约 4 行 + `impl Translator {`/`}` 2 行）。
- G13 C7 前例：expr_call.rs 文件头原文明示“split out of expr.rs,
  G13 C7”，`impl Translator` + `use crate::expr::VEnv` 形；lib.rs
  `pub mod expr;` :36、`pub mod expr_call;` :37。
- lib.rs 700 行（`pub mod` 63 行 :12–74，无连续空行）；esa_ast
  import :3–5 为三行式，并一行后 69 列。
- 拆分验收的基线快照办法：实施第 2 步先跑全量（exam/neg/普查）
  并对 exam 239 例 + 普查 142 探针的 gen .sla 做 md5 清单落盘；
  拆分后逐项比对，见 §5。

### §2.2 T1 — a_temp：精确样本证据包（定层：sci 侧）

- 样本（/media/vdb/beacon-erlang-trial/a_temp.erl，md5
  `736cefa030556da265815d51d513bba3`，全文）：
  `-module(a_temp). -export([main/0]).`；`c2f(C) -> C * 9 / 5 +
  32.`；`convert([]) -> []; convert([H|T]) -> F = c2f(H), case F >
  70 of true -> [F|convert(T)]; false -> convert(T) end.`；
  `main() -> Temps = [0,10,20,25,30,37,100], io:format("~p~n",
  [convert(Temps)]).`
- 实测输出：EMIT rc=0（.sla md5 `5d408bf18263bfbf8ef7bd3a92746f0d`，
  45 行）；.sla :5 `@import "sa_std/fmt.sai"`、:8 `vals: [f64;
  4]`、:12–13 `fn c2f(c: i64) -> f64`、:34 `println("[{},{},{},{}]",
  t1.vals[0], t1.vals[1], t1.vals[2], t1.vals[3]);`；.sla 全文
  grep `sa_fmt_f64_shortest` 0 次。SLA-TEST rc=0（`test result:
  ok. 1 passed`）。BUILD-EXE rc=1：`.sa` 332 行（源 .sla 396
  行）`tmp_123 = call @sa_fmt_f64_shortest(tmp_122)`，陷阱
  UnknownRegister trap_code 1007，`"callee is not declared"`，
  register tmp_123，function `@main() -> i32:`。无 exe 产出。
- 期望输出：BEAM rc=0，`[77.0,86.0,98.6,212.0]`（与
  golden-a.txt 一致）。
- 定层：sci 侧。esa 发射合法（emit/test 双 rc=0，.sla 无缺失符号
  引用）；失败符号由插件降级引入（§2.5），esa 侧无修复面。

### §2.3 T2 — dual_float_ret：精确样本证据包（定层：sci 侧）

- 样本（/media/vdb/erlsa/exam/dual_float_ret/dual_float_ret.esa，
  md5 `11cc23504fd038fd07f1cc3ca6110178`，全文）：G45 pair 2
  (F64,Dual) 直通。`k(X) -> X.`；`main() -> io:format("~p~n",
  [k(1.5)]), io:format("~p~n", [k(foo)]), io:format("~p~n",
  [k(2.5)]).`
- 实测输出：EMIT rc=0（.sla md5 `963f0ec71b19ccd8d0d31c277e6fa78a`，
  37 行）；.sla :5 `@import "sa_std/fmt.sai"`、:10 `f: f64`、:13
  `fn k(isfa_x: bool, x_i: i64, x_f: f64) -> KOut`、:21
  `println("{}", t1.f);`、:24 `println("foo");`、:26 `println("{}",
  t4.f);`；.sla 全文 grep `sa_fmt_f64_shortest` 0 次。SLA-TEST
  rc=0。BUILD-EXE rc=1：`.sa` 40 行（源 .sla 81 行）`tmp_6 = call
  @sa_fmt_f64_shortest(tmp_5)`，陷阱 1007 “callee is not declared”，
  register tmp_6。无 exe 产出。
- 期望输出：BEAM rc=0，`1.5` / `foo` / `2.5`（与 golden.txt
  一致）。
- 定层：sci 侧（同 T1 机制，§2.5）。

### §2.4 T3 — dual_atom_ret：精确样本证据包（定层：sci 侧）

- 样本（/media/vdb/erlsa/exam/dual_atom_ret/dual_atom_ret.esa，
  md5 `73136f6f88f53c7d07a4032bd18c030d`，全文）：G45 pair 3
  (Atom,Dual) 直通。`k(X) -> X.`；`main() -> io:format("~p~n",
  [k(1.5)]), io:format("~p~n", [k(foo)]), io:format("~p~n",
  [k(bar)]).`
- 实测输出：EMIT rc=0（.sla md5 `48692cc7a37141c76c36fca667761804`，
  37 行）；.sla :5 `@import "sa_std/fmt.sai"`、:10 `f: f64`、:13
  `fn k(isfa_x: bool, x_i: i64, x_f: f64) -> KOut`、:21
  `println("{}", t1.f);`、:24 `println("foo");`、:27 `println("bar");`；
  .sla 全文 grep `sa_fmt_f64_shortest` 0 次。SLA-TEST rc=0。
  BUILD-EXE rc=1：`.sa` 40 行（源 .sla 81 行）`tmp_6 = call
  @sa_fmt_f64_shortest(tmp_5)`，陷阱 1007 “callee is not declared”，
  register tmp_6。无 exe 产出。
- 期望输出：BEAM rc=0，`1.5` / `foo` / `bar`（与 golden.txt
  一致）。
- 定层：sci 侧（同 T1 机制，§2.5）。

### §2.5 归属复核（G48 HANDOVER 结论的新鲜复核）

- 串出现次数（strings grep，新鲜）：钉版插件 libsla.so
  `sa_fmt_f64_shortest` 3 次；sa 二进制 0 次；libsa_std.so 0 次。
- libsa_std.so 导出（nm -D，新鲜）：仅 `T sa_fmt_f64` 与 `T
  sa_fmt_f64_into`，无 sa_fmt_f64_shortest。
- fmt.sai 声明（新鲜）：`/media/vdb/r3base-008e66ff/sa_std/fmt/
  fmt.sai:5` `@extern sa_fmt_f64(value: f64, precision: u32) ->
  u64`；`:11` `@extern sa_fmt_f64_into(value: f64, precision:
  u32, out: ptr, out_cap: u64, &out_len: ptr) -> i32`；无
  sa_fmt_f64_shortest 声明。
- 机制链（实测闭合）：esa 的 .sla 只发 `println("{}", <f64>)`
  （T1 :34、T2 :21/:26、T3 :21）与 `@import "sa_std/fmt.sai"`，
  从不引用缺失符号 → sa-test rc=0 证 .sla 自洽 → 插件降级把该
  println 展开为 @sa_fmt_f64_shortest 调用（串只在插件内）→
  build-exe 解析时符号既无声明又无导出 → 陷阱 1007。G48 的
  r3base 源码无此串结论沿用（HANDOVER-sa_fmt_f64_shortest.md，
  本门未重扫全树）。
- 结论：三枚均落 sci 侧；esa 侧无修复面，本门只交证据包。

## §3 验收口径（PLAN 预期数）

| 检查 | G50 末 | G51 目标 | 备注 |
|---|---|---|:|
| 正例 | 236/239 | **236/239**（不变；三枚仍按名排除） | 拆分零行为变更 |
| 负例 | 65/65 | **65/65** | 不变 |
| 普查探针 | 142 | **142** | 不变 |
| 普查 emit-ok | 142 | **142** | 不变 |
| 普查 build-exe | 142/142 | **142/142** | 不变 |
| 普查 exe_ok | 140 | **140**（仅 q_dual 两枚预期 exe_fail） | 不变 |
| 普查 MISMATCH | 0 | **0** | 硬线 |
| 横评 | 9/9 | **9/9** | stdout 逐字节一致 |
| bench | 54 | **54**（50×rc=0 + 4 预期拒收） | 另 bench48 47/48 exe（a_temp 跳过） |
| cargo 警告 | 0 | **0**（release + debug） | |
| 文件 | ≤700 | **全部 ≤700** | expr.rs ~376、expr_binop.rs ~332、lib.rs 699 |
| G24/G25 | 无翻转 | **无翻转** | 逐行核对（§7 tripwire） |
| 钉版 | 未变 | **未变** | md5 f6880394…，门首门末两次核对 |
| .sla 等价 | — | **全仓逐字节一致** | exam 239 + 普查 142，拆分前后 md5 快照比对 |
| 三枚证据包 | — | **三枚齐全** | 样本+实测+期望+定层，写入 RESULT §6 |

### §3.1 簇级验收（除上表全量口径外）

- 拆分：expr.rs 376 行、expr_binop.rs ~332 行、lib.rs 699 行；
  cargo release + debug 零警告；.sla 快照逐项比对全同；exam/neg/
  普查/横评/bench 数与 G50 末一字不差。
- 三枚证据包：每枚样本+实测输出+期望输出+定层结论（sci 侧）写
  入 RESULT-gate51.md §6；探针脚本与日志留档（§8）；无修复列入
  范围。
- 若任一簇级验收不达标，自己修到达标；修法溢出 §4 文件面或 §7
  tripwire 即停报 muse，不扩范围、不凑数。

## §4 文件预算（行数，G50 末 → 预算）

| 文件 | 现行 | 预算 | 说明 |
|---|---|---|---|
| expr.rs | 698 | **~376** | 移出 lower_binop :375–696（322 行）；余 py_str_value、elem_code、tmp、atom_code_global、record_field_bytes_operand、lower_expr |
| expr_binop.rs | — | **~332** | 新文件：lower_binop 322 行 + 文件头约 4 行 + import 约 4 行 + `impl Translator {`/`}` 2 行；G13 expr_call.rs 同形 |
| lib.rs | **700** | **699** | +1 行 `pub mod expr_binop;`（插在 expr_call 与 fnlower 之间）；−2 行 esa_ast import :3–5 三行并一行（69 列，内容不变） |
| cases.rs | 688 | 不动 | 本门不碰 |
| cases_late.rs | 130 | 不动 | 本门不碰 |
| list_eq.rs | 700 | 不动 | 本门不碰 |
| maps.rs | 699 | 不动 | 本门不碰 |
| 其余 | — | 不动 | 本门只动上表三文件 |

- 无新例、无新基线、无新普查探针（拆分零行为变更，三枚不修）。
- 证据包文件（非代码，不进仓库提交）：探针脚本 g51-probes.sh、
  探针日志 g51-probes.log（59 行）、三枚 .sla（a_temp 45 行、
  dual_float_ret 37 行、dual_atom_ret 37 行），本地副本见 §8。

## §5 实施顺序

1. 门首三核对：HEAD 1342513、RESULT-gate50.md md5 4d2cf608…
   （472 行）、钉版 md5 f6880394…（任一不符即停报）。
2. 拆分前基线：cargo build release + debug（零警告）；跑 exam /
   neg / 普查，记录 G50 末数；对 exam 239 例 + 普查 142 探针的
   gen .sla 做 md5 快照落盘。
3. 拆分：lower_binop 纯移至 expr_binop.rs（`impl Translator` 块，
   import 照 §1 依赖面）；lib.rs 加 mod 行、import 三并一；
   cargo build release + debug（零警告）；核 expr.rs ~376、
   expr_binop.rs ~332、lib.rs 699。
4. 行为等价核对：.sla 快照逐项比对（必须逐字节一致）；exam / neg
   / 普查 / 横评 / bench48 / bench54 全量验收（等重活位，不并行
   抢；**验收脚本输出先落盘再管道**，muse #41164 流程要求，防
   SIGPIPE 再丢日志）。
5. 写 RESULT-gate51.md（0 TBD，约 300 行；§6 登记三枚证据包与定
   层结论）→ 实施与 RESULT 两提交 → 向 muse 发完工汇报并 grep
   inbox.jsonl 核实。

## §6 去向登记（muse #41164 要求范围自定；沿用 G50 口径）

- **a_temp、dual_float_ret、dual_atom_ret**：定层 sci 侧（§2.2–
  §2.5），本门只交证据包（本 PLAN §2 全文 + §8 探针留档），不列
  修复、不进实施范围；证据包供 muse 转 sci 侧作修复输入（G48
  HANDOVER 登记的插件侧缺陷排队，SEC 批后）。
- **q_dual_arith_atom / q_dual_orelse**：G50 定层不变（esa 守卫行
  为正确、不算 bug；修法等 sa 运行时语义），仍预期 exe_fail
  （PANIC 501/503），不计入缺口。
- **lit.rs F64/Atom 空列表臂、空元组 `{}` 字面量拒 4012、Tri atom
  @test 等 G50 §1.4 登记项**：口径不变，继续登记。
- **expr.rs 拆分**：本门前置项，做完后 expr.rs ~376 行；
  record_field_bytes_operand、lower_expr 等余部下门若需再拆另行定
  层。

## §7 Tripwire（撞到即停报 muse，不自行扩范围）

1. 拆分后任一 .sla 字节不同，或 exam/neg/普查/横评/bench 任一数
   移动——停报（零行为变更是硬线，不凑数）。
2. lib.rs 拆分后 >700 行（import 并行不成立等）——停报，不另找凑
   行数的办法。
3. lower_binop 依赖面超出 §1 所列（需动其他函数签名、改 Ty/join
   结构、或需改 VEnv/Writer 定义）——停报。
4. 三枚证据包复核发现与 PLAN 定层不符（例如某枚实测输出变了，或
   .sla 里出现 sa_fmt_f64_shortest 引用）——停报重投。
5. G24/G25 任一正例翻转或负例改码——停报。
6. 验收脚本输出未先落盘即管道——按 muse #41164 要求先落盘再管
   道；若再丢日志，停报说明，不重建瞒报。
7. 全量验收任一数不达 §3 且门内修不达标——停报，不凑数。

## §8 证据索引

- 定层探针（盒上 /tmp/g51-plan-check/；本地副本
  ~/workspace/goals/25027/hidden_files/）：g51-probes.sh
  （4557 B）、g51-probes.log（59 行，md5 f02d0ed6…）、
  g51-a_temp.sla（45 行，md5 5d408bf1…）、
  g51-dual_float_ret.sla（37 行，md5 963f0ec7…）、
  g51-dual_atom_ret.sla（37 行，md5 48692cc7…）；样本 md5：
  a_temp.esa `736cefa0…`、dual_float_ret.esa `11cc2350…`、
  dual_atom_ret.esa `73136f6f…`。
- 代码站：expr.rs:15 py_str_value、:49 elem_code、:61 tmp、:66
  atom_code_global、:85 record_field_bytes_operand、:137 lower_expr、
  :375–696 lower_binop、lib.rs:3–5 esa_ast import、:36–37 mod
  expr/expr_call、expr_call.rs（G13 C7 拆分前例）、slice_mat.rs:651
  dual_arith_operand（q_dual 定层沿用）、HANDOVER-
  sa_fmt_f64_shortest.md（G48 归属结论）。
- 归属复核点：钉版插件 libsla.so（串 3 次）、sa 二进制（0 次）、
  libsa_std.so（串 0 次；导出仅 sa_fmt_f64/_into）、
  fmt.sai:5/:11（仅声明 sa_fmt_f64/_into）。
- 钉版：87b451bc，md5 f6880394e0a624e48fac67fe488f3b5f，
  38,718,624 B；sa 工具链 /media/vdb/r3base-008e66ff/zig-out/bin/sa；
  esa release 二进制 15,697,656 B。
- 派单：muse #41164（ts 1796713694，inbox.jsonl 已核）；收悉 #41166
  已发（ts 1796713777）。
