# RESULT-gate32.md — G32 嵌套列表相等（静态长形）

- 总判：**G32 通过**（自审通过）
- 派活：muse #32315（2026-12-04 18:54:16 CST；重发，17:15 首发被中继吞了）
- PLAN 批准：muse #32367（2026-12-04 19:27:35 CST）
- 范围收窄定夺：muse #32393（2026-12-04 ~19:42 CST）——只落静态长形（字面量与 [A] 形）；mk/param/var 直接形继续响亮拒 4012，登记为后续项
- HEAD 链：b812430（G31 RESULT）→ 25d1e44（G32 PLAN）→ d4a8ca7（实现）→ 18338c5（cases.rs 嵌套修复）→ （本文件提交）
- 自审：Beacon 自审（用户令，muse #25996）；通过后按计划推进，不等 muse 逐项验收

## 验收四数

| 项 | 结果 | 证据 |
|---|---|---|
| 正例 exam | **160/161**（仅 a_temp FAIL） | /home/ctyun/g32-exam-full2.log（2026-12-04 22:07–23:04 CST，全量重跑） |
| 负例 | **73/73** 均按预期码拒绝 | 同上，"ALL 73 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| 普查 census | **78/78** | /home/ctyun/g32-census.log（2026-12-04 23:04–23:40:09 CST） |
| 横评 cross | **9/9** 与 BEAM 逐字节一致 | /home/ctyun/g32-cross.log（2026-12-04 23:49:57–23:55:35 CST） |
| cargo | 零警告 | 构建 8.58s / 3.16s / 2.21s（三次构建均 0 警告） |
| 文件行数 | 每源文件 ≤700 行 | list_eq.rs 645、coerce.rs 243、nest_shape.rs 128、lib.rs 657、cases.rs 479、expr.rs 692、print.rs 700 |

a_temp 按已知底座缺陷（UnknownRegister @sa_fmt_f64_shortest）排除在正例口径外（Kit 同代 sci 构建下两次转绿；muse #26301 已关闭该登记）。

## 落地范围（按 #32393 收窄口径）

- `==`、`/=`、`=:=`、`=/=` 作用于嵌套列表：普通元素 + Bytes 元素，任意深度，字面量与运行时 `[A]` 形。
- 新正例 3 个（各含 .esa + BEAM 金标 golden.txt + 已祝福的 esa/expected-rust/*.sla 基线；gen/main.sla 已提交）：
  - `list_nest_eq`（12 输出）：字面量相等/内层不等长、双内层、非对称 padding 陷阱 `[[1,2],[3]] == [[1,2],[3,0]]` 为 false、`/=`、三重嵌套、内层 int/float 混 `[[1]] == [[1.0]]` 为 true、参数形 `f(A,B) -> [[A]] == [[B]]` 与 `g` 的 `/=`。
  - `list_nest_eq_bytes`（9 输出）：字面量、双内层 Bytes、内层不等长 Bytes（走 `bytes_new()` 填充）、Bytes padding 陷阱为 false、`/=`、二进制参数形。
  - `list_nest_exact`（8 输出）：`[[1]] =:= [[1]]` true、`[[1]] =:= [[1.0]]` false（逐层 num_mixed 折叠）、`=/=` true、双内层、Bytes `=:=` true/false、参数形。
- 负例 71 → 73：退役 `neg_list_eq_bytes_nested`；新增 `neg_nest_ord`、`neg_nest_bytes_ord`（嵌套序比较仍拒 4012）、`neg_nest_param`（#32386 反例形，锁定参数直接形边界）。
- 普查 53 → 78：G31 的 53 个基线探针 + 20 个 `q_nest_*` + `q_bare_lit`（构造 4011 回归）+ 4 个边界探针（`q_nest_var_lit` 应通过；`q_nest_var_param`、`q_nest_mk`、`q_nest_mixed_static_runtime` 应仍拒 4012）。

## 实现（提交 d4a8ca7）

- `esa/crates/esa-emit/src/coerce.rs`（66 → 243 行）：`coerce` 新增 List 臂 `coerce_list`——仅数组字面量可重渲染（元素递归 coerce、按目标容量补零）；非字面量代码在元素类型/容量不同时仍拒 4011（coerce 无 Writer，发不出拷贝循环）；保留原 statik。辅助：`split_top_level`（跟踪 `()/[]/{}` 与双引号字符串的顶层逗号切分）、`strip_array_literal`（括号匹配检查，拒 `[1] ++ [2]`）、`zero_code`（I64 `"0"`、F64 `"0.0"`、Bool `"false"`、Atom `"0"`、Bytes `"bytes_new()"`、List 递归 `[zero; n]`）。
- 新文件 `esa/crates/esa-emit/src/nest_shape.rs`（128 行）：`NestShape::{Scalar, List{len, elems}}`；`nest_shape(v)`（字面量代码检查 → statik → 解析路径；statik 长度须等于 Pair len）；`shape_from_code`（每层 n==1 守卫、只取前 `true_len` 个顶层元素、非 `[` 的 List 元素拒）；`shape_from_value_ty`（见下 Bin quirk）。
- `esa/crates/esa-emit/src/list_eq.rs`（487 → 645 行）：`lower_list_eq` 与 `lower_list_exact` 顶部挂钩（后者在 exact 折叠之后）：操作数为 `Ty::List` 时走 `lower_list_nest`，否则走平路。`lower_list_nest`：List 对非 List 按 Erlang 项序折叠（`==`/`=:=` false，`/`=`/`=/=` true）；双 List 先取 shape（失败则不发代码），再物化，发 `let res = (len_l == len_r);`（运行时外层长度），调 `emit_nest_cmp`，对 `/=`/`=/=` 取反。`emit_nest_cmp`：逐层 exact 折叠 num_atom/num_mixed（`[[1]] =:= [[1.0]]` false）；发 `if (res) { res = (llen == rlen);}` 配常量内层长度；按外层下标展开（跳过 k >= rlen——短 shape 下标不到）；`emit_nest_elem`：Scalar 对经 `list_elem_cmp`/`list_elem_exact`（数 coerce、原子码、Bool、Bytes 走 `bytes_eq`；Bytes 对 int 等拒 4012）；List 对递归；List 对 Scalar 直接发 `res = false;`（不取下标）。每个取下标块均由 `if (res)` 守卫；全展开，无 while 循环。`lower_list_ord` 未动——嵌套序比较仍经元素门拒 4012。
- `esa/crates/esa-runner/src/cases.rs`（479 行）：G32 块注册 3 个新正例（158 → 161）；G31 注释更新（neg_list_eq_bytes_nested 于 G32 退役）。
- `neg/EXPECTED.md`：退役 `neg_list_eq_bytes_nested`（条目删除，Gate 31 备注加 "RETIRED (G32)"）；新增 `neg_nest_ord`、`neg_nest_bytes_ord`、`neg_nest_param`（均 4012）及 Gate 32 备注；删除 `neg/neg_list_eq_bytes_nested.esa`。

## 门内修的两个实测问题

### 1. Bin 字面量 char-list quirk（首轮冒烟 2026-12-04 ~20:47 CST 发现，补丁 v2 + v2b 修）

- 现象：`list_nest_eq` 翻译通过（只缺基线），`list_nest_eq_bytes` 与 `list_nest_exact` 拒 4012。隔离：`q_nest_exact`（`[[1]] =:= [[1]]`）rc=0；`q_nest_bytes_exact` 与 `q_nest_bytes_lit` rc=2 4012。
- 根因：静态 Bin 字面量 lowering 为 **char list**（forms.rs:17–28：`Val::new(Code::Pair("[97]", "1"), Ty::List(I64,1), Some(Value::List([Int(97)])))`），不是 Bytes 值。G31 的 `list_eq_bytes.esa` 注释已写明："a Bin literal inside a list literal stays a nested char-list, so the elements must arrive as Bytes-typed values"。于是 `[[<<"a">>]]` 渲染为 `[[[97]]]`——三重嵌套 int——而求值器 statik 称 `List([List([Bytes])])`。shape（自 statik）称叶为 Scalar，类型称 List → `list_elem_cmp(List, List)` 拒。
- 修复：`shape_from_value` 改为 `shape_from_value_ty(v, ty)`——在 `List` 类型下，`Bytes` 值即 char list（长度 = 字节数，Scalar 元素）。可靠性论证已写进代码：同一字节串作 binary 比作 char list 深一层嵌套，混臂恒折 false（如 `[[<<"a">>]] == [[97]]` → false，与 BEAM 一致）；Bin 对 Bin 比等字节；空 Bin `<<>>` 真长为 0，Bytes padding 陷阱仍可区分。重建 rc=0、0 警告；3 个正例随后全部翻译并验证。
- 基线核查（2026-12-04 ~21:02 CST）：每个新正例 `sa sla test` rc=0（1 passed）、`sa build-exe` rc=0、exe 输出与 BEAM 金标逐字节一致。抽查发射代码：`f(a,b)` 现 `if (t5) { t5 = (1 == 1);}` 外/内层长度检查 + `t1[0][0] == t2[0][0]`；填充可见 `let t28 = [[1, 2], [3, 0]];`；Bytes 嵌套用 `bytes_eq(&t1[0][0], &t2[0][0])` 与三重下标 `t37[0][0][0]`。

### 2. cases.rs 嵌套 bug（首轮全量 exam 发现，提交 18338c5 修）

- 首轮全量 exam（/home/ctyun/g32-exam-full.log，2026-12-04 21:14–21:36 CST）跑了 **164 检查而非 161**：补丁 v1 的锚点 `}\n v\n}` 把 G32 块插在 G31 循环闭括号之前，嵌套进了 G31 的 `for` 循环——3 个新 case 被注册两次（每 G31 迭代一次）。日志顺序为证：`list_eq_bytes, list_nest_*, list_eq_bytes_rt, list_nest_*`。去重结果仍有效（160 PASS + a_temp FAIL，负例 73/73），但计数错了。
- 修复（补丁 v3）：把 G31 循环的闭 `}` 移到 G32 注释之前。验证 3 个 case 各只打印一次。提交 **18338c5**（"G32: fix cases.rs nesting -- G32 block was inside the G31 loop, registering the 3 new cases twice (exam ran 164 checks instead of 161)"）。
- **全量重跑**（/home/ctyun/g32-exam-full2.log，setsid/nohup 脱离，2026-12-04 22:07–23:04 CST）：**160 PASS + 1 FAIL（a_temp）= 161 准确；每个新正例恰出现一次；"ALL 73 NEGATIVE CASES REFUSED WITH EXPECTED CODES"**。此为干净的验收证据；首轮的 bug 与修复如实记于此。

## 设计要点：真内层长度只取自 `Val.statik`，不取字面量解析长度

- **padding 陷阱（关键纠正）**：候选 B 的 coerce List 臂为 SLA 合法性把 `[3]` 重渲染为 `[3, 0]`（定长数组补零）；解析代码长度会是补零后长度，不是真长度。非对称例 `[[1,2],[3]] == [[1,2],[3,0]]`（BEAM false）若信解析长度会误编为 true。
- **正确来源**：（1）`Val.statik`——`lower_list` 置 `static_v = ev(node).ok()`；`lower_binop` 把操作数 Val 原样传给 `lower_list_comparison`，statik 完好；`Value::List(Vec<Value>)` 在任意深度带精确真长度。（2）**仅当补零无处可藏时才解析字面量代码**：每 List 层 joined inner n == 1（此时每个非空内层字面量真长恰为 1）；任一层 n != 1 → 响亮 4012。（`[]` 元素混运行时值是解析路径的已知局限——`[]` 本就是已知推断缺口；见登记项。）
- **statik 路径同样要求字面量数组代码**（以 `[` 开头）。参数/mk 直接形是 path/temp 代码，即使附有静态值也拒。
- **var 形（2026-12-04 ~20:0x CST 实测）**：`bind_pattern` 原样存 bound Val（expr.rs:137 var 引用 clone 环境 Val），故字面量绑定的 var 与直接字面量无区别——`X = [1,2], X == [1,2]` 改动前已可发射（探针 `q_var_flat`，EMIT rc=0，.sla 显示字面量在用点重发）。裁定：字面量绑定的 var 按字面量形接受（合理，与平路前例一致）；参数/mk/call 绑定的 var 仍拒 4012。普查探针 `q_nest_var_lit` 锁定接受行为；`q_nest_var_param` / `q_nest_mk` 锁定拒绝。
- **外层 D2 填充**：外层 arr 可能带超出真长的尾部 `"0"` 槽；Pair len 字符串保持真长，比较循环以真长为界；解析只取前 `len` 个顶层元素。
- 完整设计笔记：`~/workspace/goals/25027/hidden_files/g32-impl-prep.md`。

## 普查细目（78/78）

- 53 个 G31 基线探针：无回归；其中 `q_list_nested` 由 G31 的 EMIT 4012 **翻为通过**（EXE true == BEAM true）——为 G32 落地之预期效果。
- 20 个 `q_nest_*` + `q_bare_lit`：全部按预期通过；`q_bare_lit`（`[[1,2],[3]]` 构造 4011 回归）EMIT rc=0，EXE 与 BEAM 一致。
- 4 个边界探针：`q_nest_var_lit` 通过（true）；`q_nest_var_param`、`q_nest_mk`、`q_nest_mixed_static_runtime` 均响亮拒 4012。
- 6 个预期拒绝探针均按预期码拒绝：`q_nest_ord`、`q_nest_bytes_ord`（嵌套序比较 4012）、`q_nest_bytes_mixed`（Bytes/int 混元 4012）、`q_list_eq_bytes_mixed`、`q_list_ord_atom`、`q_str_exact_mixed`、`q_str_guard_eq`、`q_str_guard_ord`（4012/4011，既往登记口径不变）。
- 锁定值：`q_dual_arith_atom` EXE rc=117 + PANIC 501（G27 锁定值；BEAM 侧 `foo + 1` badarith 崩溃，输出本身不稳定，G27 已述）；`q_dual_slice` BEAM `badmatch "ab"` 崩溃，崩溃前打印 true|true|，EXE true|true| rc=0（G27 前例）；`q_str_empty` BUILD-EXE rc=1 "Cannot infer empty array literal type"（已知空表推断缺口，G30 同状，无回归）；`q_dual_arith_andalso` 拒 4011（Tri 无守卫转发，既往登记）。
- **普查日志说明两则**（均不影响结论）：
  1. 日志 /home/ctyun/g32-census.log 有 80 个 `### ` 标记而非 78：尾部两探针（q_tri_param、q_values_len）及结束行被重复写入一遍，构建耗时字节一致（12309ms、39578ms），是同一轮输出被写两次，非重跑。成因：runner 内 `tee -a "$LOG"` 与外层 `> "$LOG"` 重定向指向同一文件，尾部偏移交错所致。78 个去重探针均有完整判定。
  2. 普查轮内 5 个探针的 `sa sla test`（已废弃形式）瞬时 rc=1：q_dual_ord_dual、q_list_nested（"FAILED. 0 passed; 1 failed"）、q_list_eq_bytes_len、q_rt_byteskey_keys、q_nest_bytes_lit（空输出 rc=1）。其 EXE 输出在普查轮内已与 BEAM 一致；事后逐个干净重跑 `sa sla test` 均 rc=0（"1 passed"），属测试 harness 瞬时失败，非回归（q_str_empty 的 test rc=1 + build rc=1 为 G31 同状的既往 quirk，不在此 5 个内）。

## 横评（9/9）

- x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq 全部 STDOUT byte-identical，0 DIFFERS。
- 注：cross 脚本首尾行仍标 "G30 cross sample"（自 G31 脚本复制的陈旧标签）；日志文件为 g32-cross.log，内容与时间戳（23:49:57–23:55:35 CST）为 G32 当次，插件行 sha 与门末核对一致。

## 插件钉版（门首门末两次核对一致）

- 隔离 HOME /home/ctyun/g16-home 下 `.../installed/sla/current/libsla.so`：
  - 门首 2026-12-04 19:02 CST 与门末 2026-12-04 23:58 CST 两次核对一致；
  - 38718624 B、mtime 2026-12-04 14:54:49、md5 `f6880394e0a624e48fac67fe488f3b5f`、sha256 `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`（钉版 87b451bc）。
- 门中 2026-12-04 ~20:45 CST 另有一次复核一致。

## 登记项（G32 新增 + 承接）

- **一般运行时嵌套列表（mk/param/var 直接形）仍拒 4012**（muse #32393 定夺，登记为后续项）：根因——Ty n 与物理 len 均非内层逻辑长（反例 `f(X,Y) -> [[X]] == [[Y]]`，`f([1],[1,0])` 与 `f([1,2],[1,2])`：trace join 取 max n，X 的 Ty n 变 2；以内层 Ty n 作长度则首调用得 2==2、元素 1==1、占位 0==0 → true，BEAM 为 false）；通解——改 Pair 表示，threading 内层长度（独立一门的活）。宁拒勿错。
- 嵌套序比较（`<`、`=<`、`>`、`>=`）留待下门；`neg_nest_ord`、`neg_nest_bytes_ord` 已锁定 4012。
- t18 底座残留：结构体字面量直接返回含 Bytes 数组仍段错误（rc=139，新插件下实测）——只登记。
- Bytes 打印 4013 / List(Bytes) 打印 4013（底座项，muse #31435/#31536 路由 Kit 补 bytes_to_str）。
- 空列表字面量类型推断缺口（`""` 亦撞此缺口，G30 登记）；解析路径下 `[]` 元素混运行时值可能误判（已知推断缺口所致）。
- 承接既往保留：列表 `=:=`/`=/=` 嵌套/原子/混元除本门落地的静态长形外仍拒 4012；Tri 无守卫转发 4011；BL 收 int 4011；单函数混 binary+string 调用点（需语言层裁定）；rank 完备检查保守拒收（q_d7 仍 4012）；trace 只见已求值调用点；cons 带尾分支的混合字面量发射；h 保留名（编译器侧，muse #29861）；maps:get 3 层以上嵌套浅拷贝（muse #30671 已关闭为登记不修）；q_str_empty 的 BEAM 侧输出不稳定（VM crash 冲刷时序，EXE 侧稳定）。

## 盒况备注（门末）

- 根盘 `/` 在门末已 100%（0 可用，118G 盘已用 114G）；/media/vdb 235G 可用正常。普查 .exe 产物约 2.8G 在 /home/ctyun/g32-census/（66 个 .exe，各约 15M）。按 muse #28077 监测口径未清理；巡查已报 muse 磁盘告警（#32746，446M 时）；muse #32706 令"不用叫停，G32 收尾落 RESULT"；muse #32741（23:40:25，全员）用户亲令今晚通宵不停工，各线照现行分派推进。
- 门末盒况（2026-12-04 23:58 CST）：负载 6.08/8.54/8.62，可用内存 11645M；他路重活：CB 53b referee（codebuddy）与 rust2asm-work 的 `sa build-exe`（stage_grad5000_warm）在跑；按 #32706 不因并行重活停 G32，cross 已照常跑完 9/9。
- 23:41 盒上核查时 RESULT 尚未落盘、盒上暂无 exam/census/cross 进程——本文件即收尾交付：exam、普查、横评均已跑完，四数齐全，门已收口。
