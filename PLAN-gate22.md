# PLAN-gate22 — K4 nth 诊断措辞（lists:nth 类型臂，值使用形抵达运行时检查）

派单：muse #29572（2026-12-03 10:54:11 CST，muse → beacon）。
「G21 收口入账（132/133、62/62、横评 9/9，自审通过，HEAD 8a6b9d4）。当轮派 G22：照旧先 PLAN 后实现，范围你从自己的保留项清单里挑（两个已登记限制的上游条件若有变化先核）；内容自审，钉版门口径不变。开工回一句段名即可。」

开工回已发（#29586，10:58:25 CST）：「段名 K4 nth 诊断措辞（q_nth_static_rt_use / q_nth_oob 报错措辞改进，保留项清单首个未清簇；两登记限制上游条件 PLAN §0 先核）」。

范围取自保留项清单（RESULT-gate19.md §保留项、RESULT-gate20.md §6、RESULT-gate21.md §保留项）：
「`q_nth_static_rt_use` / `q_nth_oob` 消息文案：K4 诊断措辞，tracer 手术，另门再议。」

## 0. 上游条件复核（2026-12-03 11:08–11:15 CST，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- 探针复核（现二进制，隔离 HOME）：`q_guard_isnumber` 仍发射期响亮拒
`[ERLSA-4011] cannot coerce Atom to F64`（esa rc=2，11:08 实测）。
根因不变（G17 已核：trace join F64/Atom 失败被静默吞掉、dual 三槽不能
承载 atom；通路是表示形改动，属语言/表示层裁定）。
- 处置：G22 不碰；限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——未变，可用（G19 的纠正站得住）

- `sla_std/bytes.sla` md5 仍 `8d2a855a0bf224c6e445d83ff56150e8`，含
25 个 `fn bytes_*`（与 G19/G20/G21 复核一致，未变）。
- 直接验证（复用 G21 的 `/tmp/t_bytes_g21.sla` 为 `/tmp/t_bytes_g22.sla`，
隔离 HOME，cwd=`/content/lxxii-fix/sa_plugin_sla`，
`SA_PLUGIN_DEV=1`）：`sa sla test` rc=0（1 passed）。
G19 的结论不变：bytes_new / bytes_eq 自发射的.sla 可调用；
G17 的“sa_std 无 Bytes 构造面”登记继续作废。
- 小注：`sa` 不在 PATH 上；`sa sla test` 须用全路径
`/media/vdb/r3base-008e66ff/zig-out/bin/sa`，且须 `SA_PLUGIN_DEV=1`
（否则 `sla` 子命令报 unknown command SA-CLI-013）并在 SLA_DIR
下运行（esa-runner 的 `run()` 同款环境）。

### (c) #28844 合规说明

- 11:00 接手核查与 11:08 复核时盒上无 `sa`/`zig`/`cargo`/`build-exe`
重型进程（opencode rsa-spike 与 codebuddy node 为常驻 agent CLI，
非构建/检查重活；与首工 10:58:25 协调核查结论一致）；
可用内存 10945M，负载 2.26/3.32/3.38。基线为本门唯一重活，
基线期间不再开第二路。

## 1. 基线（隔离 HOME，插件钉版）

- 插件门首核对（11:00）：隔离 HOME 与共享 /root 皆 38301496 B、
mtime 2026-12-02 15:01:26、
sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
与钉版一致，未变。
- 基线（隔离 HOME，插件钉版；脚本 `/home/ctyun/g22-baseline.sh`，
日志 `/home/ctyun/g22-baseline-exam.log`、
`/home/ctyun/g22-baseline-neg.log`，2026-12-03 11:15–11:30:28 CST）：
esa-check 正例 **132/133**（唯一 FAIL 是 a_temp 已知底座缺陷，
`UnknownRegister @sa_fmt_f64_shortest`，不计入口径），负例 **62/62**
（`ALL 62 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
`ALL CHECKS PASS`，rc=0）。与 G21 结论一致，无回归。
- 过程备注：基线脚本首步 `cargo build --offline` 因 rustup 未设默认
toolchain 而失败（build rc=1，环境问题，非代码问题）；基线跑的
是 G21 已构建的二进制（2026-12-03 10:47，与 HEAD 8a6b9d4 一致）。
本门实施构建改用直通路径
`/usr/local/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/cargo`
（已验 cargo 1.94.0 可用），不再走 rustup 代理。
- 仓 HEAD：8a6b9d4（G21 RESULT），工作树干净（除历门已有的 untracked
scratch）。

## 2. 普查（nth 家族现状，历门记录；G22 普查实测为准）

探针在 `/home/ctyun/g22-probe/q_*.esa`（nth 家族 9 探针自 g16/g18-probe
复用 + G21 的 10 探针），跑法与 G21 普查同款（esa emit → `sa sla test`
→ build-exe → exe，与 BEAM 金样逐字节比对），日志
`/home/ctyun/g22-census.log`。

| 探针 | 原生金样 | esa 现状（历门记录） |
|---|---|---|
| q_nth_oob | 崩溃 function_clause | EMIT rc=2 `[ERLSA-4012] cannot render type Unknown`（值使用形） |
| q_nth_oob_rt | 崩溃 function_clause | EMIT rc=2 同上（递归建表 + 静态越界下标 5） |
| q_nth_oob_big | 崩溃 function_clause | EMIT rc=2 同上（递归建 200 元表 + 下标 201） |
| q_nth_oob_stmt | 崩溃 function_clause | EMIT ok，exe rc=116 `PANIC: code=500`（G17，值丢弃形） |
| q_nth_static_rt | 崩溃 function_clause | EMIT ok，exe rc=116 `PANIC: code=500`（G18，值丢弃形） |
| q_nth_static_rt_use | 崩溃 function_clause | EMIT rc=2 同上（值使用形；钉负例 neg_nth_static_rt_use） |
| q_nth_static_rt_ok | `8` | 全程通过（G18 对照） |
| q_nth_literal | `20` | 全程通过（G15 正例） |
| q_nth_param | `20` | 全程通过（G15 正例） |

机理（已读源码核实）：

- 误导性诊断的因果链（G17 PLAN 已定性，本门复核源码确认）：
`infer_fn_types`（`esa-emit/src/lib.rs:488`）在 trace 返回为
Unknown 时调 `derive_scalar_ret`（G11 Item 1）；`derive_expr_type`
（`esa-emit/src/retderive.rs`）的 Call 臂只有 `lists:sum` 类型臂，
`lists:nth` 落 `_ => Ty::Unknown`，派生 abstain → trace 返回留
Unknown → `sla_type`（`esa-ast/src/ty.rs:64`）渲染失败，报通用
4012 `cannot render type Unknown`。该消息未点明越界，也未点明是
nth——纯属渲染层兜底。
- 发射侧的诊断本来就是具名的（`esa-emit/src/lists.rs`
`lower_lists_nth`）：静态字面量下标 + 字面量长度、越界 → 4012
`lists:nth/2 index {} out of range 1..{}`；静态下标 k<1 → 4012
`lists:nth/2 index {} out of range (must be >= 1)`；静态下标 +
运行时长度 → 运行时检查 `if k-1 >= ln { panic(500);}`（G18）；
动态下标 → 两条运行时检查 + panic(500)（G17）。值使用形到不了
这些具名诊断，只因返回类型先被卡住——这正是本门要修的 tracer
手术点。
- 求值器侧无需动：`ev_lists_call`（`esa-eval/src/lists.rs:60`）已有
nth 臂（含越界拒因 `lists:nth/2 index {} out of range`）；但 trace
求值失败是 best-effort（失败只留 Unknown，不向上传递），故
`derive_scalar_ret` 才是修复点，eval 不动。

## 3. 范围（lists:nth 类型臂）

### Item 1 — `derive_expr_type` 加 `lists:nth` 臂（retderive.rs）

- 与 `lists:sum` 臂并列：
```rust
(Some("lists"), "nth") => match args.first() {
// 下标须已证为整数，否则 abstain（保持今日拒路）。
Some(k) if self.derive_expr_type(k, key, cl, tr_args) == Ty::I64 => {
match args.get(1) {
Some(a) => match self.derive_expr_type(a, key, cl, tr_args) {
Ty::List(e, _) => (*e).clone(),
_ => Ty::Unknown,
},
None => Ty::Unknown,
}
}
_ => Ty::Unknown,
},
```
（写法以落盘为准；`args.first()` 是下标、`args.get(1)` 是列表——
`lists:nth/2` 的参数序是 (Index, List)。）
- 下标须证为 I64 才派生：nth 只在整数下标上有定义；非整数下标
（atom 等）须保持今日的拒路，不得流入 lowering。三个目标探针的
下标皆为 I64（字面量 2/5/201，或 trace 来的 I64 参数），不受限。
- 列表参数未证为 List 时 abstain（与今日一致）；元素类型为非标量
（嵌套列表等）时 `is_non_scalar` 使整门派生 abstain（与今日一致）。
故该臂只在“今日误拒、且类型可证”的形上生效，不拓宽任何别的拒路。
- 预期探针移动（普查实测为准）：
- q_nth_static_rt_use：EMIT 4012 → EMIT ok；exe rc=116
`PANIC: code=500`，与值丢弃形 q_nth_static_rt 同款（崩溃对崩溃，
esa 归因诊断；原生 rc=1 function_clause 的差距仍是底座依赖，
与 G17/G18 同款登记）。
- q_nth_oob：EMIT 4012 → EMIT ok；exe rc=116 `PANIC: code=500`
（同款崩溃对崩溃 + 归因诊断）。
- q_nth_oob_rt / q_nth_oob_big：预期同向（递归建表调用的 trace
返回若为 List(I64, n) 则派生通）；若折叠截断致仍 4012，普查如实
记为“仍受限”，不强求、不绕路。
- q_nth_oob_stmt / q_nth_static_rt / q_nth_static_rt_ok /
q_nth_literal / q_nth_param：不动（前两者走既有运行时检查路，
后三者走 trace 成功路；该臂只在 trace 返回 Unknown 时才被问到）。
- 诊断措辞的改进正在于此：用户不再看到与 nth 无关的通用类型渲染
失败；越界在运行时以 esa 归因 panic(500) 呈现，与 q_nth_oob_stmt /
q_nth_static_rt 两形已立的口径一致。静态可证的越界命名（下标 +
长度）仍须跨函数常量传播（G17 已否决该量级的手术），留作残留
登记，不在本门做。

### Item 2 — 退役负例 neg_nth_static_rt_use（负例 62 → 61）

- 该负例钉的是 G18 的残留行为：「值使用形到不了运行时检查，只能
发射期 4012」。G22 修的正是这一残留——钉住的行为本身被消除，
负例随之退役，不是回归。
- 操作：`neg/neg_nth_static_rt_use.esa` 删除（与
g18-probe/q_nth_static_rt_use.esa 同源同文，普查继续覆盖该形）；
`cases.rs` 负例注册与 `neg/EXPECTED.md` 两处条目同步删除。
目标负例 62 → **61 例，目标 61/61**。
- 若实施中发现别的负例因该臂改动而转通（即误拓宽），RESULT 如实记，
目标随之改；普查与全量负例跑是守卫。

## 4. 正负例目标

- 正例：现 133 例 → **133 例，目标 132/133**（仅 a_temp 已知底座
缺陷，不计入口径）。无新增：移动的三形皆为运行时崩溃例，不是
通过例；不为凑数造正例。
- 负例：现 62 例 → **61 例，目标 61/61**（Item 2 退役一例）。
- 约束：cargo 零警告；每文件 ≤700 行（retderive.rs 277 行，加一臂
约 15 行，有余量）；sim @test 过。

## 5. 验收口径（与历门一致）

- esa-check 正例全量（隔离 HOME，插件门末再核）、负例全量、
cargo 零警告、每文件 ≤700 行、sim @test。
- 普查复跑：nth 家族 9 探针 + G21 的 10 探针，差异只许是预期改进
（由拒转运行时归因 panic），无回归。
- 横评抽核 9/9（同 G17/G18/G19/G20/G21 口径），stdout 与 BEAM 逐字节一致。
- RESULT-gate22.md 写结论 + 证据，自审口径关门，报 muse。

## 6. 保留项（不入本门）

- is_number 运行时标签（§0(a)）：仍需表示形改动，语言/表示层
裁定；`neg_guard_isnumber` 维持。
- 混合 binary+string 调用点传同一函数（q_guard_isbinary 原形）：
param join 取 Bytes，string 实参被强制转 Bytes，is_binary 误判
true；属 tracer/调用点类型 join 层，需语言层裁定或单独立项。
- `q_rt_byteskey_keys`（字符串键运行时 map 的 keys）：结果是
List(Bytes)，无运行时打印形，仍拒 4012；属打印子系统，另门再议。
（SLA 无 Bytes→String 构造器，`println("{}", Bytes)` CodegenError；
须底座线先给 Bytes→text 通路，或语言层裁定。）
- ByteSlice 与 Bytes 的比较、Dual 与 Bytes 的比较：仍拒 4012
（G21 Item 2 边界）。
- 静态越界下标 + 长度的具名诊断（下标与长度同框点明）：须跨函数
常量传播（tracer 传值），G17 已否决该量级手术；本门之后越界以
运行时 panic(500) 归因呈现，残留差距为退出码 116 对原生 1、无
function_clause 文本（与 G17/G18 同款底座依赖）。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
K10（records 边界）：维持既有登记。

## 7. 实施文件（预判）

- `esa/crates/esa-emit/src/retderive.rs`（277 行）：Item 1 的
`lists:nth` 类型臂（约 15 行）。
- `esa/crates/esa-runner/src/cases.rs`：负例 1 例退役注册。
- `neg/EXPECTED.md`：同上，两处条目删除。
- `neg/neg_nth_static_rt_use.esa`：删除（同源探针在 g18-probe 保留，
普查继续覆盖）。
- `PLAN-gate22.md`（本文件）、`RESULT-gate22.md`。
