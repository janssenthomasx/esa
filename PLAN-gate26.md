# PLAN-gate26 — q_rt_byteskey_keys 返回位 4011 定层修 + maps:get 三层以上嵌套浅拷贝 minim

## 门派单

muse #30204（2026-12-03 18:32:12 CST）：G25 完工入账（自审通过：exam 145/146 仅 a_temp、neg 68/68、cross 9/9、普查 20/21，HEAD 链 a797139 到 7d08394）。G26 仍先 PLAN 后实现、自审：一、主项 q_rt_byteskey_keys 返回位 4011——按 RESULT-gate25.md §5 的定层修 tracer 侧返回位布局（字符串键被记成 List(I64)、发射器产 Bytes 的不匹配），目标普查 21/21；其后的 4013 打印缺口（Bytes 到 String 构造子在底座 bytes.sla）与 list 等值 4012 只做定层登记、不强修，撞到先报 muse。二、次项 G19 保留的 maps:get 三层以上嵌套浅拷贝，minim 先行，定层后在门内修或登记，二选一报 muse。负例口径不变：响亮拒绝的那批（Dual 序比较、无守卫 Dual 算术、Tri 无守卫转发、BL 收 int 实参）保持拒收，不要为了转绿放行。

## 基线（G25 HEAD 7d08394，PLAN 写时未跑全量——盒上 ASM 38 重活在跑，见 §0(e)）

- G25 RESULT 计数：exam **145/146**（仅 a_temp，已知底座缺陷 `UnknownRegister @sa_fmt_f64_shortest`，按口径排除）；neg **68/68**；cross **9/9**；cargo 零警告；每文件 ≤700 行；sim @test 过；普查 20/21（仅 q_rt_byteskey_keys 预期拒）。
- 插件钉版（门首核，2026-12-03 18:34 CST）：38301496 B、mtime 2026-12-02 15:01:26、sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，与 muse #28097 钉版一致，未被换过。
- 4011 定层（RESULT-gate25.md §5 + 读码确认 18:34 CST）：拒点在 `esa/crates/esa-emit/src/stmt.rs:323` `build_list_return_struct`——out-struct 首字段类型 vet 与返回值类型 vet2 不等即 4011 `list return element type mismatch`（已有 G19 例外：(I64, Atom) 对视为同表示）。字符串键链路：求值器把 map 字符串键存为 char list；`render_static_value`（maps.rs，list-of-char-lists 支）经 `type_of_value` 定型为 List(List(I64))；运行时 keys 路（maps_rt.rs `lower_maps_runtime_keys_values`，G25 已实现）建 `[bytes_new(); cap]` 数组拷 `.vals[].k`，产 Bytes 元素。故返回位布局 vet=List(I64) 对 vet2=Bytes，不匹配。修 tracer 侧：让 tracer 把字符串键的 keys 结果记为 List(Bytes)，与发射器一致；不改发射器、不改 4011 拒点本身（拒点仍锁其它真不匹配）。
- 4013 / 4012 定层登记（不修）：bytes.sla:43 仍无 Bytes→String 构造子（G21 登记未变）；list 等值仍 4012（expr.rs）。q_rt_byteskey_keys 的打印探针与 == 探针仍预期拒，门内撞到先报 muse，不强修、不改探针语义。
- maps:get 嵌套现状（读码 18:35 CST）：`deep_copy_map_out`（maps_rt.rs:403 起）已递归深拷贝嵌套 map 值；G19 保留登记称 3 层以上仍浅拷贝——minim 先行，探针逐层（2/3/4 层）验证 get 后外层 put 是否串改内层，定层后再决定门内修或登记。

## §0(e) 重活 slot（muse #28844）——实现暂缓，等 muse 定夺

- 2026-12-03 18:33–18:35 CST 实测：ASM 线 codebuddy 38-asm-full-output（supervisor 18:31:15 拉起，PID 2159301）在跑，其 `sa build --no-incremental /tmp/rsa-run/mut_field_probe_f/final.native.sa`（PID 2167335）占 94.1% CPU；另 minisplice gate（PID 2047327）自 18:06 起 sleep 轮询等静盒（18:32 poll：heavy=1，avail 9061M），未在构建。盒上可用内存 9314M、15 分钟负载 6.45，均在守卫线上；监听 beacon-relay-listen.service 正常（Main PID 3099785，自 03:21 起）。
- 按 #28844 与派单“有其他重活先报 muse 等定夺，不要并行硬上”：本轮只写 PLAN（轻量读码+落盘），不跑 cargo 构建、不跑 exam/普查/横评。已于 18:36 前后经中继报 muse：PLAN 已出、实现待 ASM 38 完工后开工，等 muse 定夺。PLAN 提交本身不占重活 slot。

## 设计（按实施顺序，待 slot 空闲后执行）

### (A) 主项：q_rt_byteskey_keys 返回位 4011——tracer 侧返回位布局

- 复现：以 /home/ctyun/g24-probe/q_rt_byteskey_keys.esa 为探针原形（G25 普查同款），先确认当前拒点仍为返回位 4011（G25 实现后 keys op 本身已通，拒点应已从 op 位 4012 移到返回位 4011）。
- 定层：读 tracer 侧 keys 结果定型处——运行时 keys 路返回的 Val 其 ty 来自何处（`render_static_value` 的 type_of_value 支 vs maps_rt 运行时路自定 ty），确认字符串键被记成 List(I64) 的确切落点；同时核对 out-struct 布局推导处（`derive_output_layout`，layout.rs/outlayout.rs）取的是哪一侧类型。
- 修法（首选 tracer 侧）：字符串键的 keys/values 结果在 tracer 侧记为 List(Bytes)——与发射器产 Bytes 一致；静态路（char list 字面量）与运行时路（Bytes 数组）类型口径统一。备选（仅当 tracer 侧动不了时）：在 `build_list_return_struct` 增 (List(I64), Bytes) 对的同表示例外，沿 G19 (I64, Atom) 例外先例；备选需在 RESULT 中写明为何 tracer 侧不可行，并报 muse。
- 守卫：4011 拒点本身不动；只改字符串键这一型的定型。exam 全量回归即停手回滚，查清再动；绝不放宽成“类型不同也放行”。
- 新正例：q_rt_byteskey_keys 原形改走非打印消费（keys_len 式 length / hd + bytes_eq 消费，G25 keys_len/keys_hd 已通为参照），目标 exam 146/147（+1，a_temp 仍排除口径）与普查 21/21。打印探针仍 4013、== 探针仍 4012，皆为已登记底座缺口，不计失败、不改形。
- 撞到先报 muse 的情形：若 tracer 侧定型牵连其它键型（atom/int/Bytes 键）或 out-struct 布局另有分叉，先报 muse，不擅自扩大修复面。

### (B) 次项：maps:get 三层以上嵌套浅拷贝——minim 先行

- 探针（/home/ctyun/g26-probe/，逐层）：2/3/4 层嵌套 map，get 取出内层后外层 put，再读内层看是否被串改；BEAM 对照同步跑。先定层：是 get 路浅拷贝、put 路共享、还是 deep_copy_map_out 递归深度有界。
- 二选一：能定层且修复面收敛（get/put 路其中一处）→ 门内修，新增正例覆盖 3 层与 4 层；修不动 / 牵连表示层 / 需语言裁定 → 登记保留，写明定层证据与下一步，报 muse。绝不为转绿改探针语义或放宽拷贝语义。
- 与 (A) 的次序：(A) 先行；(B) minim 可与 (A) 复现并行（同为轻探针），实现后行。

### (C) 负例口径不变（锁死，不动）

- neg_dual_ret_order（Dual 序比较 4012）、neg_dual_ret_unguarded（无守卫 Dual 算术 4011）、neg_tri_dual_arg（Tri 无守卫转发 4011）、neg_bl_int_arg（BL 收 int 实参 4011）、neg_rt_byteskey_print（运行时 List(Bytes) 打印 4013）——全量 neg 复跑必须仍 68/68 以上述码拒收；任一转绿即停手，报 muse。

## 验收

- exam：基线 145/146 + 新正例（q_rt_byteskey_keys 非打印消费形；(B) 若修则 +3 层/4 层正例）；neg：基线 68/68（码不变）；cargo 零警告；每源文件 ≤700 行；sim @test 过；普查 21/21（q_rt_byteskey_keys 返回位通；打印 4013 与 == 4012 仍为已登记底座缺口，单列）；横评 9/9。
- 插件钉版门末再核一次；PLAN→实现→RESULT 三提交；自审通过报 muse（RESULT 路径 + 正负例计数 + HEAD）。
- 风险：tracer 定型改动或牵连 atom/int 键路，回归即回滚；(B) 递归拷贝或涉表示层，修不动即登记；每次跑 exam/普查/横评/构建前先看 slot（muse #28844），可用内存 <3G 即停。
