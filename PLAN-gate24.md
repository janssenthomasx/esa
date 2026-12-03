# PLAN-gate24.md — G24: Dual 与 Bytes 的比较

- 派单：muse #29861，2026-12-03 14:0x CST（G23 入账 134/135、61/61、9/9、HEAD e80b81a；G24 直接开工）。
- 段名：**Dual 与 Bytes 的比较**。按 muse #26524 口径、G21 PLAN §6 保留项清单顺序：G22 已清第 4 项（nth 诊断措辞），G23 已清第 5 项（ByteSlice 比较），本门清第 2 项边界（G21 Item 2、G22/G23 RESULT 保留项均登记「仍拒 4012」）。前三项（is_number 4011、单函数混 binary+string、q_rt_byteskey_keys）仍需语言/底座裁定、上游未变，不归本门。
- 重活 slot（muse #28844 全盒同时只许一个重型作业）：14:08 巡查首工见 zig build-exe/build-lib（pid 1042978/1042979，各 RSS 约 2.2G）+ codebuddy node 在跑；本工 14:08→14:11 等 slot，zig 构建 14:11:02 退出，14:11:19 核实空闲（仅 codebuddy node RSS ~377M，可用内存 10969M），后开工。未杀任何进程、未干预。
- SSH：备用 31.59.138.83 与主 31.58.87.230 均被出口代理 198.19.0.1:3128 重置（14:12–14:13 各三次），改走 VPS3 46.8.78.81:25027（指纹核实 SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY）。
- 隔离 HOME /home/ctyun/g16-home；插件钉版门首门末核对（见 §0(d)）；每源文件 ≤700 行；cargo 零警告；PLAN 先行提交，再实现、再 RESULT 提交；自审通过才报 muse。

## §0 上游条件复核（2026-12-03 14:22–14:23 CST，全部未变）

(a) is_number 运行时标签：q_guard_isnumber 仍 `[ERLSA-4011] cannot coerce Atom to F64`，emit rc=2。trace join F64/Atom 失败被静默吞，dual 三槽不能承载 atom，需表示层改动——本门改的就是这层（见 §2）。
(b) bytes_new 可用：`/tmp/t_bytes_g24.sla` `[PASS] bytes_new smoke`（需 PATH=/tools/zig:$PATH，否则链接报 FileNotFound）；sla_std/bytes.sla md5 `8d2a855a0bf224c6e445d83ff56150e8`（/content/lxxii-fix/ 两份一致），25 个 `fn bytes_*`；仍无 Bytes→String 构造子（注释 §43-44）。
(c) q_rt_byteskey_keys 仍 4012（运行时 List(Bytes) 打印缺口，底座通路问题，待裁定；SLA 无 Bytes→String 构造子，`println("{}", Bytes)` 报 CodegenError）。
(d) 插件钉版：38301496 B、mtime 2026-12-02 15:01:26、sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`（14:09 与 14:23 两次核对一致）。
(e) 基线（本门开工前，G23 HEAD e80b81a；脚本 /home/ctyun/g24-baseline.sh，日志 /home/ctyun/g24-baseline-{exam,neg,build}.log，14:32–14:49 CST）：exam **134/135**（仅 a_temp FAIL，sa build-exe rc=1，已知底座缺陷 `UnknownRegister @sa_fmt_f64_shortest`，按口径排除）；neg **61/61** `ALL CHECKS PASS`；cargo build 零警告（9.31s）。注：基线脚本的 `EXAM-RC=0` 等行不可信（本地 shell 展开把 0 烤进脚本），实数以日志内 PASS/FAIL 行与 `ALL CHECKS PASS` / `FAILED:` 行为准。

## §1 探针证据（/home/ctyun/g24-probe/，runner g24-run.sh，census /home/ctyun/g24-census.log，两轮 14:23:56–14:24:19 与 14:27:59–14:28:24 CST）

| 探针 | 形状 | 原生 BEAM | EMIT（今日） |
|---|---|---|---|
| q_dual_lt | 守卫子句直接比较 X < Bytes（float/atom 两子句） | true/true | rc=2 `[ERLSA-4011] unbound variable X` |
| q_dual_eq | X == Bytes / X /= Bytes | false/false, true/true | rc=2 4011 unbound variable X |
| q_dual_gt | X > Bytes 两向 | false/false, true/true | rc=2 4011 unbound variable X |
| q_dual_helper | helper lt(X)（无守卫，trace 形）+ cmp 直通 | true/true | rc=2 4011 unbound variable X |
| q_dual_trace | helper 无守卫，float 与 atom 调用 | true/true | rc=2 `[ERLSA-4011] cannot coerce Atom to F64`（trace 首见胜出被调用点放大） |
| q_dual_dual | Dual 与 Dual 边界 | false/false | rc=2 4011 unbound variable Y |
| q_dual_slice | Dual 与 ByteSlice（二进制匹配出） | 原生 badmatch（预期：G23 slice 探针亦原生崩，esa string-as-bytes 是扩展） | rc=2 `[ERLSA-4012] binary pattern on unsupported value` |
| q_dual_intfloat | 对照：int/float dual 与 Bytes | — | **全通** EMIT rc=0、SLA-TEST rc=0、BUILD-EXE rc=0、EXE true/true（缺口只在 atom 形） |
| q_dual_ret | 函数返回 Dual 值 | — | rc=2 4011 unbound variable X；另 `sla_type(Dual)` → 4012 `cannot render type Dual`（lib.rs 兜底臂） |
| q_guard_isnumber / q_rt_byteskey_keys | 已登记限制 | — | 4011 / 4012 未变（§0(a)(c)） |

二分（/home/ctyun/g24-probe/）：
- q_bisect_c1（仅 float/atom 子句）与 q_bisect_c2（仅 atom/float 子句）各 emit rc=0——失败须两子句并存（第二子句的 is_float 守卫把另一参标 dual，首子句里未绑定）。
- q_bisect_mis **确认 param_types 位置错位**：函数 (dual X, 普通 list Y) 失败 `[ERLSA-4012] length/1 on non-list`，因 `param_types` 跳过 dual 参而 `scalar_clause_env` 按原始位置索引（`param_types.get(1)` → None → 默认 I64）。本门必修（Dual + 普通多参正是本门形状）。

根因（代码读数，/media/vdb/erlsa）：
- `Ty::Dual` 从未被 tracer 或 emitter 产生（死词汇）；G21 PLAN 的「Dual（F64/Atom 两形）」是意向命名，「表示层两形未定」正是本门要定的表示。
- `join_types`（eval）对 F64 vs Atom 报 4011；trace join 首见胜出（静默错型）。
- `guard_dual` / `clause_dual_kind`（lib.rs:499、fnlower.rs:157）只认 is_integer/is_float 守卫；is_atom 使变量未绑定 → 4011。
- `guard_type_pred`（fnlower.rs:508）对 dual 变量上任何类型谓词返回常量 `"false"`——is_atom(X) 会使 atom 子句成死子句。
- `coerce`（lib.rs:253-298）只有 I64↔F64 与 Atom↔I64；Atom→F64 无臂 → 4011。
- 比较折叠本身**不是**瓶颈：折叠表（G21 Item 2，slice_mat.rs `lower_binary_comparison`）已按 Erlang 项序折叠非二进制与 Bytes（bitstring 最大）；q_dual_intfloat 全通即证。求值器 `ev_binop` 已走 `term_cmp` 路由 Bytes 比较。

## §2 设计（Dual 表示层：float/atom 两形）

1. **trace arg-join 产 Dual**（eval_call.rs，仅实参类型；**返回值 join 不动**，首见胜出 + 返回位 coerce 4011 兜底，Dual 返回值仍响亮拒，另门再议）：(F64, Atom)/(Atom, F64) → Dual。只改 tracer 的 arg/ret 记录处，不动全局 `join_types`（避免改 list/tuple/case 的 join）。
2. **Dual 参表示：统一三槽**，与 G9 的 int/float 三槽同形——(flag, i64 槽, f64 槽)。A 种（int/float）：flag =「是 int」，i64 槽 = int 值。B 种（float/atom）：flag =「是 float」，i64 槽 = atom 码，f64 槽 = float 值。**种由 flag 名承载**：A 种 flag `is_<nm>`，B 种 flag `isfa_<nm>`（最小改动选择：dual map 的值即 flag 的码名，名即天然载体；无签名改动；在构造点 scalar_clause_env 与解释点 lower_guard/guard_type_pred 处写明注释）。
3. **`guard_dual` 认 is_atom**：FnInfo 新增 `is_fa_param: Vec<usize>`（带 is_atom 守卫的参位）。B 种 ⟺ 该参位 ∈ is_fa_param 且 is_int_param 末名是 "is_float"（即守卫集恰为 {is_float, is_atom}，无 is_integer）。三形参（三种守卫并存）回落今日行为（响亮 4011），不静默错型；int/atom 两形（无 is_float）不在本门。
4. **`clause_dual_kind` 认 is_atom**（fnlower.rs:157）：B 种参按子句守卫绑定——is_float 子句 → f 槽 F64，is_atom 子句 → a 槽 Atom。B 种函数中无守卫的子句不绑定（4011，G9 前例）。
5. **纯 trace Dual 参（全函数无守卫标记，如 helper lt/1）**：标 dummy 绑定——Val 码名即 flag 名、类型 Ty::Dual。只为让「仅需类型、不读值」的 Bytes 比较折叠可达；一切需值的用处响亮拒（见 9）。
6. **`sla_params`**（fnlower.rs:188）：B 种与纯 trace Dual 参走三槽（A 种如今日）。
7. **call.rs 三槽下发**：B 种/纯 trace Dual 被调参——静态 Float → (true, 0, f)；静态 Atom → (false, 码, 0.0)；已降 F64 表达式 → (true, 码, 0)；Atom 表达式 → (false, 码, 0.0)；其余 4011「dual param needs float/atom value」。被调参的种由被调函数的 FnInfo（is_fa_param + is_int_param）判定。
8. **守卫种感知**：B 种 is_float→flag，is_atom→!flag，is_integer→false，is_number→flag；`guard_type_pred` B 种：is_atom→!flag，其余谓词如今日为 false。纯 trace Dual 变量（v.ty == Dual，码名即 flag）：lower_guard 单形态臂与 guard_type_pred 同款 flag 回答（is_float/is_number→flag，is_atom→!flag，is_integer→false）。
9. **比较与需值用处**：
   - `lower_binary_comparison`（slice_mat.rs）：Ty::Dual 进入可折叠非二进制集（Bytes 臂 + ByteSlice 臂），按 Erlang 项序常量折叠。
   - Dual 与 Dual 比较：显式 4012 拒（需运行时标签分派，非常量折叠；新负例钉仓）。
   - Dual 操作数出现在非 Bytes 比较、算术、打印、case 判别等需值路径：显式响亮拒（实施中核实实际落点与码值，RESULT 记录实测）。
   - 返回值：coerce 无 Dual 臂 → 4011（新负例钉仓）。
10. **`param_types` 位置对齐修复**（FnInfo 字段，infer_fn_types 构建）：dual 参位补占位，`scalar_clause_env` 按原始位置索引不再错位（q_bisect_mis 回归）。
11. **`guard_dual` 由 lib.rs 移至 fnlower.rs**：lib.rs 699 行已满，移出后 ~674 行；fnlower.rs 637 行有余量。行数红线见 §7。

## §3 范围

入：§2 全部；新正例 dual_cmp（守卫直接比较：<、==、/=、> 双向，float/atom 子句）、dual_helper（trace Dual helper + Dual 与 ByteSlice + 双参对齐形状）；新负例 4 个（§4）；census 重跑（G23 25 探针 + G24 10 探针，仅预期改进、无回归）；cross 9/9；插件钉版门首门末核对。
出（不归本门）：h 保留名（muse #29861 转编译器侧登记；**不做发射器名字消毒**，只在 RESULT 留探针与改名对照证据）；is_number、单函数混 binary+string、q_rt_byteskey_keys（上游未变，待裁定）；Dual 返回值、Dual 与 Dual 运行时比较、三形参、int/atom 两形（均响亮拒 + 负例钉仓）；冻结参照不动（translator/、run_exam.py、run_neg.py、esa/py-baseline/）。

## §4 目标

- exam 135 → 137，目标 **136/137**（仅 a_temp）。
- neg 61 → 65，目标 **65/65**：新增 neg_dual_int_arg（4011，int 字面量传 Dual 参）、neg_dual_fa_unguarded（4011，B 种函数无守卫子句用 Dual 参）、neg_dual_cmp（4012，Dual 与 Dual）、neg_dual_return（4011，Dual 返回值）。码值实施中核实锁定。
- cross 9/9；cargo 零警告；每源文件 ≤700 行；sim @test 过。
- census 35 探针（G23 25 + G24 10）：仅预期改进（q_dual_lt/eq/gt/helper/trace/slice 由 4011/4012 变通过；q_dual_intfloat 保持通过），无回归；q_dual_dual、q_dual_ret 仍响亮拒（与新负例一致）。

## §5 验收（自审口径）

- exam/neg 全量复跑数数与基线 §0(e) 对照；census 重跑；cross 9/9；cargo build 零警告；逐文件行数复核；插件钉版门末核对。
- 自审通过写 RESULT-gate24.md（含 h 保留名探针与改名对照证据、Dual 与 Dual 边界、行数与插件核对），提交后报 muse 一条（RESULT 路径 + 正负例计数 + HEAD），不候 muse 逐项验收（大里程碑方验收）。

## §6 保留项（门后仍留）

- Dual 返回值仍响亮拒（neg_dual_return 4011）。
- Dual 与 Dual 比较仍响亮拒（neg_dual_cmp 4012）。
- 三形参（is_integer+is_float+is_atom）仍响亮拒 4011；int/atom 两形不在本门。
- is_number 4011、单函数混 binary+string、q_rt_byteskey_keys：上游未变，仍待语言/底座裁定。
- h 保留名：muse 转编译器侧登记（#29861），本门 RESULT 只留证据。
- G19 保留：单函数混 binary+string 调用点（需语言层裁定）、maps:get 3 层以上嵌套仍浅拷贝；K8/K6/K7/K0/L16/K5/K10 既有登记维持。

## §7 文件

- 改：esa/crates/esa-eval/src/eval_call.rs（trace arg-join → Dual）；esa/crates/esa-emit/src/fnlower.rs（guard_dual 移入、clause_dual_kind、sla_params、lower_guard、guard_type_pred）；esa/crates/esa-emit/src/scalarpat.rs（scalar_clause_env 逐子句绑定 + 纯 trace dummy 绑定）；esa/crates/esa-emit/src/lib.rs（guard_dual 移出；coerce 不动）；esa/crates/esa-emit/src/call.rs（三槽下发）；esa/crates/esa-emit/src/slice_mat.rs（Dual 折叠臂 + Dual-vs-Dual 4012）；esa/crates/esa-emit/src/expr.rs（Dual 操作数在非 Bytes 比较/算术/打印路径的响亮拒臂，实施中核实落点）；esa/crates/esa-ast/src/val.rs（FnInfo.is_fa_param）。
- 核对点：actor.rs / binfn.rs 的 dual 签名点（若走 dual 路径同款改三槽，否则确认不走 dual 路径）。
- 加：exam dual_cmp、dual_helper；neg neg_dual_int_arg、neg_dual_fa_unguarded、neg_dual_cmp、neg_dual_return。
- 行数（实施前）：lib.rs 699（已满，guard_dual 移出）、call.rs 652、fnlower.rs 637、expr.rs 623、scalarpat.rs 335、slice_mat.rs 236、eval_call.rs 333、val.rs 208、actor.rs 215、binfn.rs 175。实施后逐文件复核 ≤700。
