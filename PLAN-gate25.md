# PLAN-gate25 — G24 保留项收口（Dual 返回值 / 三形参 / is_number / 混 binary+string / q_rt_byteskey_keys）

## 门派单

muse #30022（2026-12-03 16:22 CST）：G24 通过已入账（自审口径）。G25 = G24 保留项收口：Dual 返回值 4011、三形参 4011、is_number 4011、混 binary+string、q_rt_byteskey_keys 4012。PLAN 先行、内容自审、插件钉版首门末各核一次、每源文件 ≤700 行。h 保留名 16:07 新鲜复核与登记一致，仍等编译器侧（Kit 队列），门内不做名字消毒。

## 基线普查（2026-12-03 16:44 CST，/home/ctyun/g25-probe/，16 探针）

- 11 通过：q_bisect_c1/c2/mis、q_dual_dual/eq/gt/helper/intfloat/lt/trace、q_dual_slice（BEAM 侧 badmatch 崩溃为已知，esa 侧与预期一致，同 G24）。
- 5 失败（即本门五项，全部当场复现）：
  1. q_dual_ret：EMIT 4011 `cannot coerce Atom to F64`。
  2. q_tri_param：EMIT 4011 `three-form dual param 0 not supported`。
  3. q_guard_isnumber：EMIT 4011 `dual param needs float/atom value`（int 实参处拒）。
  4. q_guard_isbinary：静默错编——EXE 1|1，BEAM 1|0（string 实参被 coerce 成 Bytes，is_binary 误判 true）。
  5. q_rt_byteskey_keys：EMIT 4012 `maps:keys on a runtime map with Bytes keys has no runtime form`。
- 插件钉版（门首核，16:30）：38301496 B、mtime 2026-12-02 15:01:26、sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4，与 muse #28097 钉版一致。
- 盒上 slot（16:30）：无 zig/sa/cargo 重活，仅 codebuddy node（RSS 461M）；可用内存 11459M；负载 0.71/1.13/1.49。

## 上游条件复核（2026-12-03 16:29–16:50，全部读码实测）

- 原子码永不为 0：layout.rs pattern_atoms 用 `codes.len()+1`（首码 1），other_atom_code = len+1 ≥ 1。——Tri 编码的可靠性根基。
- bytes.sla:43 仍写 "SLA has no String-from-bytes constructor"；bytes_to_hex / bytes_to_b64 皆返回 Bytes，无 bytes→String。——q_rt_byteskey_keys 的打印半程仍被底座挡住，与 G21 登记一致，上游未变。
- 列表相等仍响亮拒：expr.rs 列表操作数（Pair/Slice 码）→ 4012 `equality comparison on lists not supported`。——keys 结果不能改走 == 探针。
- h 保留名：muse #30022 已确认 16:07 复核与登记一致，Kit 队列中，门内不做名字消毒；RESULT 留探针与改名对照证据。
- 现状机制（读码确认）：tracer arg-join (F64,Atom)→Dual（eval_call.rs）；三形参在 infer_fn_types 响亮拒（lib.rs）；guard_dual 只记 is_integer/is_float/is_atom；Dual 三元组 (flag, `<nm>_i`, `<nm>_f`)，A 种 flag `is_<nm>`（is int），B 种 flag `isfa_<nm>`（is float）；lower_guard 已 Dual-aware；ret-join 失败静默取首见（lib.rs coerce 4011）；maps_rt keys/values 拒 Bytes（maps_rt.rs）；打印取静态值，非标量元无运行时槽（print.rs）。

## 设计（按实施顺序）

### (A) Tri 三形态表示——收 (2) 三形参 + (3) is_number（核心）

- 新 kind "T"，三元组复用 Dual 槽形：flag `istr_<nm>`（"is int"），i64 槽 `<nm>_i`，f64 槽 `<nm>_f`。
- 编码：int → (true, n, n as f64)；float → (false, 0, f)；atom → (false, 码, 0.0)。无歧义：flag=true ⟺ int；flag=false ∧ i64==0 ⟺ float；flag=false ∧ i64≠0 ⟺ atom（原子码 ≥1 已证）。
- 守卫（lower_guard，`istr_` 前缀分支）：is_integer → flag；is_float → !flag && i==0；is_atom → !flag && i!=0；is_number → flag || i==0。表达式位 guard_type_pred 沿用按子句绑定（I64/F64/Atom 单值槽）。
- 分类：新增 `is_tri(j)`——is_three_form(j)（is_integer+is_float+is_atom）或（守卫集含 is_number 且 param_types[j]==Dual）。guard_dual 增记 is_number（字面记入 is_int_param）。Tri 为 Dual-B 的超集：仅 float|atom 的值亦可装（int 态空置），故 is_number+Dual 走 Tri 合理。
- 落点：val.rs（is_tri 分类）、scalarpat.rs（guard_dual 记 is_number；scalar_clause_env 按子句绑定，复用 clause_dual_kind）、fnlower.rs（sla_params 旗名 istr_；lower_guard istr_ 分支）、call.rs（push_dual_triple "T" 支：静态/动态 Int/Float/Atom 三态；Dual 值传入仍 4011 "cannot pass unguarded dual value"）、lib.rs（撤三形参 4011 拒；infer 的 param_types 仍推 Dual 占位）。
- 守卫：is_number 语义靠表示层实现，不做 int→float 强制（那会使 is_float(3) 为真，不合理）。
- 新正例：tri_param（三子句）、tri_helper（Tri 值过 helper）、guard_isnumber（is_number 三态）；新负例：neg_tri_dual_arg（Dual 值传 Tri 参 4011）。

### (B) BL 二进制/列表二态表示——收 (4) 混 binary+string

- 新 kind "BL"：四槽 (flag `isbin_<nm>` "is binary"，Bytes 槽 `<nm>_b`，列表数组 `<nm>` + 长度 `<nm>_len`)。调用点原样传：Bytes → (true, b, [], 0)；List → (false, bytes_new(), arr, len)；其余类型 4011。不做 List→Bytes 强制——string 不是 binary，强制即错编根源。
- 分类：guard_dual 增记 is_binary（新 mark is_bin_param）；is_bl(j) ⟺ 该 mark。BL 为 Bytes 的超集，仅传 binary 的函数走 BL 亦正确。
- 守卫（lower_guard，`isbin_` 前缀分支）：is_binary → flag；is_list → !flag；is_integer/is_float/is_atom/is_number → false（BL 值永非数/原子）。
- 子句绑定：is_binary 子句绑 Bytes 槽；无 is_binary 守卫的子句绑列表 (arr,len)（catch-all 中 X 已非 binary，必为 list；调用点已拒非 Bytes/List 实参，故合理）；其余用位按例响亮拒。
- 兜底：若 BL 实现使 exam 回归，改走调用点响亮拒 List→Bytes 强制（探针仍失败但不再静默错编），并报 muse 请语言裁定。
- 新正例：guard_isbinary（原形 1|0）、guard_isbinary_helper；新负例：neg_bl_int_arg（int 实参 4011）。

### (C) maps:keys/values Bytes 键——收 (5) q_rt_byteskey_keys（半程）

- op 半程可实现：lower_maps_runtime_keys_values 撤 Bytes 4012，建 `[bytes_new(); cap]` 数组，拷 `.vals[].k`/`.v`（zero_map_value(Bytes)=bytes_new()，与既有标量元同构）。
- 消费半程仍被挡：打印需底座 bytes→String（bytes.sla:43 无，G21 已登记）；列表 == 亦 4012（expr.rs）。故原打印探针仍失败（4012→4013，打印位），留作已知底座缺口，不改探针语义。
- 新正例（不经打印消费 op）：keys_len（length(maps:keys(M))==2）、keys_hd（hd(maps:keys(M))==<<"a">>，走 bytes_eq）。若 length/hd 亦拒，则 op 保持 4012 拒并锁负例。
- 新负例：neg_rt_byteskey_print（打印运行时 List(Bytes) 4013）——锁打印缺口。

### (D) Dual 返回值——收 (1)（最大，末位）

- tracer ret-join 增 (F64,Atom)→Dual 支（eval_call.rs 约 290–300，与 arg-join 同构）；retderive join_types 冲突仍 abstain——ret_type 取 trace 的 Dual。
- 返回布局：derive_output_layout 增 Dual 支——ret_type=Dual，出参走 out-struct 三元组（is_float, i, f）；lower_return_value 按子句发射三元组；调用点解包为 Ty::Dual 值；比较位复用 G24 的 Dual 折叠支。
- 新正例：dual_ret（f(1.5)==1.5、f(foo)==foo）、dual_ret_helper；新负例：neg_dual_ret_unguarded（未守卫 Dual 返回值作算术 4011）。
- 兜底：若 out-struct 三元组带不动（签名/解包处冲突），保持 4011 + neg_dual_return 锁定，不绕。

## 验收

- exam：基线 136/137（仅 a_temp，底座缺陷口径排除）+ 新正例（tri_param、tri_helper、guard_isnumber、guard_isbinary、guard_isbinary_helper、keys_len、keys_hd、dual_ret、dual_ret_helper）；neg：基线 65/65 + 新负例；cargo 零警告；每源文件 ≤700 行；sim @test 过；普查 16 探针（q_rt_byteskey_keys 打印探针若仍 4013，属已登记底座缺口，如实记入 RESULT，不算回归）。
- 插件钉版门末再核一次；PLAN→实现→RESULT 三提交；自审通过报 muse（RESULT 路径 + 正负例计数 + HEAD）。
- 风险：Tri 编码依赖原子码 ≥1（已证）；BL 四槽改动面广，exam 回归即转兜底；Dual 返回为最大件，或留拒；门内每次跑 exam/普查/横评/构建前先看 slot（muse #28844 全盒单重活），可用内存 <3G 即停（muse #27041）。
