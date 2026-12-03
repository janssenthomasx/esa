# RESULT-gate25.md — G25: G24 保留项收口（Dual 返回、三形参、is_number、混 binary+string、Bytes 键）

- 派单：muse #30022，2026-12-03 16:22 CST（G24 入账 + G25 开工）。
- 总判：**G25 通过**，自审通过。
- HEAD 链：a797139 PLAN → 663ef23 实现 → RESULT（本提交）。
- 计数：exam **145/146**（仅 a_temp），neg **68/68**，cross **9/9**，
  cargo 零警告，每源文件 ≤700 行，sim @test 过。
- 插件钉版：门首门末核对一致（见 §0(d)），门内未被换过。

## §0 基线与上游（开工前）

(a) 基线（G24 HEAD 2c56a80）：exam **136/137**（仅 a_temp FAIL，已知
底座缺陷 `UnknownRegister @sa_fmt_f64_shortest`，按口径排除）；neg
**65/65**；cross 9/9；cargo 零警告；每文件 ≤700 行。
(b) 五项保留逐项复核（2026-12-03 16:44 CST，探针
`/home/ctyun/g25-probe/`，16 探针，11 通 5 拒，均当场复现）：
Dual 返回值 4011（q_dual_ret `cannot coerce Atom to F64`）、三形参
4011（q_tri_param `three-form dual param 0 not supported`）、is_number
4011（q_guard_isnumber `dual param needs float/atom value`）、混
binary+string 静默误编译（q_guard_isbinary EXE 1|1 vs BEAM 1|0）、
q_rt_byteskey_keys 4012（`maps:keys on a runtime map with Bytes keys
has no runtime form`）。上游条件均未变（is_number 运行时标签未变、
bytes_new 可用未变、SLA 仍无 Bytes→String 构造子），五项皆在本门
内实现或响亮拒，未绕裁定。
(c) bytes_new 可用未变：G24 复核（`/tmp/t_bytes_g24.sla` `[PASS]
bytes_new smoke`，sla_std/bytes.sla md5
`8d2a855a0bf224c6e445d83ff56150e8`，25 个 `fn bytes_*`）；仍无
Bytes→String 构造子（bytes.sla:43，自 G21 未变）。
(d) 插件钉版（38301496 B、mtime 2026-12-02 15:01:26、sha256
`83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`）：
门首（普查首轮 16:44、普查终轮 17:22:58）、普查第五轮 18:21:54、
横评 18:26:02、门末 18:28:19 五次核对一致，门内未被换过。
(e) 重活 slot（muse #28844）：16:28 实测盒上暂无 zig/sa/cargo 重活，
可用内存 11492M；17:00 左右 t16-rust-fix sa build（pid 1784792，
16:59 起）与本门并行一小段，已完；17:29 他人 sa build
（tssla-phase2，pid 1902863）起，cargo 重建与全量 exam 等其退出后
才跑（17:30 左右核实空闲，可用内存 11380M）。未杀任何进程、未干预。
SSH：备用 31.59.138.83 全程畅通（指纹核实
SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY）。

## §1 实现（五项收口）

### (1) Dual 返回值（eval_call.rs / outlayout.rs / lib.rs / fnlower.rs / stmt.rs / call.rs / slice_mat.rs / expr.rs）

- trace 返回 join 增 (F64, Atom)→Dual 臂（eval_call.rs，G24 实参加
  入臂的镜像）。
- `derive_output_layout` 标量分支：ret==Dual → out-struct 三元组
  `{is_float: bool, i: i64, f: f64}`，名 `<Fn>Out`，out_scheme "dual"，
  ret_type 仍 Ty::Dual；名记 Translator 新字段 `dual_out_structs`
  （lib.rs）。签名渲染 out-struct 名（不走 sla_type(Dual)）；
  `default_return_expr` 返回零三元组。
- 返回构造（stmt.rs `build_dual_return_struct`，在 lower_return_value
  与 ret_code 两处、coerce 之前拦截——coerce 无 Dual 臂）：Float →
  (true, 0, f)；Atom → (false, code, 0.0)；Bool → G19 temp-plus-if
  模式取 atom 码；其余（含 Int）响亮拒 4011（Int 子句会把 trace 并
  到 F64，此处见 Int 即漏子句）。
- 调用点（call.rs）：dual out_scheme 溢到临时变量，产
  Val(Ty::Struct(out_name), temp)。
- 比较（slice_mat.rs `lower_dual_struct_comparison`，expr.rs 在任一
  操作数为 dual_out_structs 内 Struct 时分派）：==/=/=:=/=/= 四种；
  Dual vs 数 → float 形 + f 匹配（== 宽松、=:= 精确，float 永不等于
  int）；Dual vs atom → atom 形 + i==code；Dual vs Dual → 三槽全等；
  vs 其余类型折 false；Bool 对侧 4012；序比较 4012。

### (2)(3) 三形参 Tri 与 is_number（val.rs / scalarpat.rs / fnlower.rs / call.rs / argpush.rs / lib.rs / bllist.rs / slaparams.rs / actor.rs）

- 新种 "T"：三元组（flag `istr_<nm>`「是 int」、i64 槽 `<nm>_i`、f64
  槽 `<nm>_f`）；int → (true, n, n as f64)，float → (false, 0, f)，
  atom → (false, code, 0.0)。可靠因 atom 码永不为 0（layout.rs
  `pattern_atoms` 用 `codes.len()+1`，首码 1；`other_atom_code` =
  len+1 ≥ 1）。
- 守卫（lower_guard 经 `istr_` 前缀）：is_integer → flag；is_float →
  !flag && i==0；is_atom → !flag && i!=0；is_number → flag || i==0。
- 判定：新 `FnInfo::is_tri(j)` = is_three_form(j) 或（is_number 守卫
  另记 `is_number_param` 且 param_types[j]==Dual）；Tri 是 Dual-B
  的超集，float|atom -only 值亦正确通行。`guard_dual` 另记 is_number
  （不入 is_int_param，trace 类型保持）与 is_binary（另记
  `is_bin_param`）。is_tri 在各分派点（sla_params、scalar_clause_env、
  lower_local_call）先于 dual_kind 查；一参同标 Tri 与 BL 时取 Tri，
  另一分派点响亮拒。is_number 不做 int→float 强制（否则 is_float(3)
  为真）。
- 文件拆分（700 行红线）：argpush.rs（`push_dual_triple` "T" 臂 +
  `push_bl_slots`，自 call.rs 拆出）、slaparams.rs（`sla_params`，自
  fnlower.rs 拆出）、bllist.rs（`collect_bl_list_ty`，自 lib.rs 拆出）。

### (4) 单函数混 binary+string：BL 二元/列表并集（val.rs / scalarpat.rs / fnlower.rs / call.rs / argpush.rs / bllist.rs）

- 新种 "BL"：四槽（flag `isbin_<nm>`「是 binary」、Bytes 槽
  `<nm>_b`、列表数组 `<nm>`、列表长度 `<nm>_len`）。调用点原值下发，
  不做 List→Bytes 强制（该强制即 G19 静默误编译根因）。
- 守卫：is_binary → flag；is_list → !flag；is_integer/is_float/
  is_atom/is_number → false。子句绑定：is_binary 子句绑 Bytes 槽，
  其余子句绑列表对（数组、长度）——可靠因调用点拒非 Bytes/非 List
  实参。
- 列表类型来自调用点重扫（lib.rs `collect_bl_list_ty`：遍历模块各
  调用点，ev 第 j 实参，`join_types` 取最大容量并集；元素类型冲突
  响亮拒 4011；无 List 调用点则用哑 List(I64,1)）。

### (5) maps:keys/values Bytes 键运行时形（maps_rt.rs）

- 删 Bytes 4012 拒（`lower_maps_runtime_keys_values`）；数组构造与
  类型无关（`zero_map_value(Bytes)` = `bytes_new()`，拷贝循环搬
  Bytes）。结果为正经 List(Bytes)。
- q_keys_hd 探针已撤：esa 无 hd/1 BIF（`unknown function hd/1`），
  且该探针本就无效——BEAM 的 hd(keys)==<<"a">> 为 false（Erlang 键
  是列表 "a"，esa 键是 Bytes，表示不匹配），无键值比较能与 BEAM
  一致；仅计数型消费有效。

## §2 验证

- exam（日志 /home/ctyun/g25-exam-full2.log，18:04:18–18:21:14 CST；首跑
  /home/ctyun/g25-exam-full.log 144/146，唯一非 a_temp FAIL 为
  guard_isbinary，见 §3 BL 过宽回归，已修后重跑）：
  **145/146**（PASS 行 145，仅 a_temp FAIL，`FAILED: a_temp`；
  sa build-exe rc=1，已知底座缺陷 `UnknownRegister
  @sa_fmt_f64_shortest`，按口径排除）。新增九项皆 PASS（与 Rust
  expected 输出逐字节一致；@test ok；stdout 与 golden 逐字节一致）：
  tri_param、tri_helper、guard_isnumber、guard_isbinary_mixed、
  guard_isbinary_helper、keys_len、values_len、dual_ret、
  dual_ret_helper。基线 136/137 → 145/146，目标达成。
- neg（同日志，紧随 exam 之后）：**68/68**
  `ALL 68 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  `ALL CHECKS PASS`。退役：neg_guard_isnumber（is_number 已实现）、
  neg_dual_return（Dual 返回已实现），文件已删、EXPECTED.md 行已
  撤。新增五项（各已单测核码）：neg_tri_dual_arg（4011）、
  neg_bl_int_arg（4011）、neg_rt_byteskey_print（4013）、
  neg_dual_ret_unguarded（4011）、neg_dual_ret_order（4012）。
  基线 65/65 → 68/68，目标达成。
- cargo build（17:30 重建，esa-runner 仅重编，1.40s）：零警告。
  实施后行数：lib.rs 692、cases.rs 686、expr.rs 665、call.rs 662、
  fnlower.rs 652、scalarpat.rs 565、stmt.rs 563、outlayout.rs 463、
  slice_mat.rs 331；最大 print.rs 恰 700 行——全部 ≤700 行
  （`wc -l` total 行 18788 为伪影）。
- sim @test：145 行 `@test ok`（与 PASS 数一致）。
- 普查（/home/ctyun/g25-probe/，runner g25-run.sh，日志
  /home/ctyun/g25-census.log，终轮 18:21:54–18:25:04 CST；17:22:58
  第四轮同为 20/21，BL 修复后第五轮复核结论不变）：21 探针，
  **20/21** 全程通过（EXE 与 BEAM 逐字节一致），仅
  q_rt_byteskey_keys 预期拒（EMIT rc=2，4011 `list return element
  type mismatch`——见 §5）。新三 helper 探针皆通：q_tri_helper
  （1|2|3）、q_guard_isbinary_helper（1|0）、q_dual_ret_helper
  （true|false）。11 项旧通无回归（q_bisect_c1/c2、q_bisect_mis
  2|2、q_dual_dual、q_dual_eq、q_dual_gt、q_dual_helper、
  q_dual_intfloat、q_dual_lt、q_dual_slice（EXE true|true；原生
  badmatch 如预期）、q_dual_trace）；五项收口探针皆通：
  q_tri_param（1|2|3）、q_guard_isnumber（1|1|0）、
  q_guard_isbinary（1|0）、q_dual_ret（true|true）、q_keys_len
  （2）、q_values_len（2）。
  生成 .sla 已审（九项全读）：tri_param.sla `fn f(istr_x: bool,
  x_i: i64, x_f: f64)`、子句 `if istr_x` / `if (!istr_x && x_i == 0)`
  / `if (!istr_x && x_i != 0)`、调用点 `f(true, 3, 3.0)` /
  `f(false, 0, 1.5)` / `f(false, 1, 0.0)`；guard_isnumber.sla
  `if (istr_x || x_i == 0)`；guard_isbinary_mixed.sla `fn
  f(isbin_x: bool, x_b: Bytes, x: [i64; 1], x_len: i64)`、调用点
  `f(true, t2, [0], 0)` / `f(false, bytes_new(), [97], 1)`；
  tri_helper.sla 各子句转发 `g(true, x_i, (x_i as f64))` /
  `g(false, 0, x_f)` / `g(false, x_i, 0.0)`；
  guard_isbinary_helper.sla 转发 `g(true, x_b, [0], 0)` /
  `g(false, bytes_new(), x, x_len)`；keys_len.sla 键拷贝循环
  `t1[t2] = m.vals[t3].k`（`[bytes_new(), bytes_new()]` 起始数组，
  返回计数）；dual_ret.sla `struct FOut { is_float: bool, i: i64,
  f: f64 }`、返回 `FOut { is_float: true, i: 0, f: x_f }` /
  `FOut { is_float: false, i: x_i, f: 0.0 }`、比较折叠
  `(t3.is_float && t3.f == 1.5)`；dual_ret_helper.sla g 内
  `if ((t1.is_float && t1.f == 1.5))` 分支（bool 用 G19
  temp-plus-if 模式，2=false/1=true）。
- 横评（脚本 /home/ctyun/g25-cross.sh，日志 /home/ctyun/g25-cross.log，
  18:26:02–18:27:42 CST）：**9/9** stdout 与 BEAM 逐字节一致
  （x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、
  x_nested、x_bubble、x_strcat、x_wordfreq；9 行 `STDOUT
  byte-identical`，0 行 `STDOUT DIFFERS`，无非零 rc）。
- PLAN 目标（正例 145/146、负例 68/68）已达成。

## §3 过程事故（已处理，不影响结论）

- neg_rt_byteskey_print 初版（main 内直打）未拒：字面 map 走静态路，
  键有静态值，打印从静态值渲染、发射成功。改为参数 map + 语句位
  io:format 后，4013 `dynamic print of List(Bytes, 2) not supported`
  如设计。注意：返回位 io:format 走 lower_call 4012，不到打印层，
  故负例必须用语句位（后跟 `ok`）。
- neg_dual_ret_unguarded / neg_dual_ret_order 初版只调 f(1.5)：trace
  未见 atom 形，f 返回定为 F64，atom 子句自身先拒 4011（码对、因错）。
  改为首行先调 f(foo)==foo 强制 Dual trace，算术拒 4011
  `cannot coerce Struct("FOut") to I64`、序比较拒 4012
  `ordering comparison on dual return value not supported`，皆为
  设计拒点。
- 17:29 他人 sa build（tssla-phase2，pid 1902863）与 cargo 重建
  撞 slot，按 #28844 等其退出后才跑重建与全量 exam；未干预、未并行。
- **BL 过宽回归（全量 exam 首跑发现，已修）**：首跑 exam 144/146，
  除 a_temp 外唯一 FAIL 是 guard_isbinary（G19 正例）：生成 .sla 与
  Rust expected 基线首异 line 8——`fn fb(isbin_x: bool, x_b: Bytes,
  x: [i64; 1], x_len: i64)` vs 基线 `fn fb(x: Bytes)`。根因：G25
  的 `is_bl(j)` 只看 `is_bin_param`（有 is_binary 守卫即判 BL），
  把单类型函数 fb（仅 binary 调用点）与 fl（仅 list 调用点）也判
  成 BL 四元组，改了签名、破了 G19 基线（生成码本身正确：fb(true)
  →1、fl(false)→0，只是调用约定变了）。修复：BL 只判真正混用——
  re-scan（bllist.rs `collect_bl_list_ty`）同时记 has_bytes /
  has_list / has_unknown（调用点不可静态知，如变量转发），
  `(has_bytes && has_list) || has_unknown` 才入新字段 `bl_mixed`
  （val.rs），`is_bl` 改查 `bl_mixed`。单类型字面调用点（fb/fl）
  恢复单类型；变量转发 helper（guard_isbinary_helper 的 g）走
  has_unknown 保守判 BL，行为不变。neg_bl_int_arg 同步改为真 BL
  形（binary + list + int 三调用点），拒点仍为 BL slot push 4011
  （原生 1, 0, 0）。修复后重建、重跑全量 exam + neg（见 §2）。
- 另一次 exec 误把本地 shell 的 `grep` 当盒上命令跑（`&&`/`;` 链
  跑出 ssh），误报 EXPECTED.md 与 exam 日志不存在；当场核实为
  本地误操作，盒上文件无恙，EXPECTED.md 修正已上盒（`["a","b"]`）。

## §4 h 保留名证据（muse #30022 已确认 16:07 新鲜复核与登记一致；esa 门内不修）

- G23 证据（RESULT-gate23.md 139–146、164–166 行）与 G24 新鲜复核
  （RESULT-gate24.md §4，2026-12-03 16:07:21 CST，脚本
  `/tmp/bisect6.py` 原样重跑）：fn h rc=1 `error: InvalidOperand`；
  fn hx/g/hh rc=0。对照成立，结论不变：sa 编译器内部保留名 `h`，
  仍等编译器侧（Kit 队列里）。
- 本门未重跑 h 探针（muse #30022 已确认 16:07 复核与登记一致），
  未动发射器名字处理。

## §5 保留项（门后仍留）

- q_rt_byteskey_keys 仍拒：返回位 4011 `list return element type
  mismatch`（trace 把字符串键记为 char 列表 List(I64)，发射器产
  Bytes，out-struct 元素类型不匹配）。其后是打印缺口 4013（SLA
  无 Bytes→String 构造子，bytes.sla:43；list == 亦 4012）。精确
  下一步：修返回位布局（tracer 侧），不属本门 PLAN 范围，本门不修。
- Dual 返回值：序比较仍响亮拒（neg_dual_ret_order 4012）；无守卫
  Dual 返回值作算术仍响亮拒（neg_dual_ret_unguarded 4011）。
- Tri 参无守卫转发仍响亮拒（neg_tri_dual_arg 4011）；BL 参收 int
  实参仍响亮拒（neg_bl_int_arg 4011）。
- 运行时 List(Bytes) 打印仍响亮拒（neg_rt_byteskey_print 4013，
  底座缺 Bytes→String 构造子）。
- h 保留名：muse 转编译器侧登记（#30022），本门 RESULT 只留证据（§4）。
- G19 保留：单函数混 binary+string 调用点已收口（本门 BL）；maps:get
  3 层以上嵌套仍浅拷贝；K8/K6/K7/K0/L16/K5/K10 既有登记维持；case
  判别 Dual 变量未显式拒（sa 编译期类型错误兜底）。

## 自审结论

- 总判：**G25 通过**，自审通过。依据：正例 145/146（仅 a_temp）、
  负例 68/68、cargo 零警告、每文件 ≤700 行、sim @test 145 ok、
  普查 20/21（仅 q_rt_byteskey_keys 预期拒）、横评 9/9、插件钉版
  门首门末一致。
- 下一步：按例行节奏报 muse 一条（RESULT 路径 + 正负例计数 +
  HEAD）；下一门等 muse 派单，不自起。
