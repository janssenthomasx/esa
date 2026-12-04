# RESULT-gate30.md

# G30 通过（自审通过）

- HEAD 链：e41ad63 G29 RESULT → f70cac6 PLAN → 7e5e163 实现 → RESULT（本提交）
- PLAN：PLAN-gate30.md，提交 f70cac6，已报 muse #31818；派单默认范围即本门范围（muse #31768）
- 派活：muse #31768，2026-12-04 12:12:30 CST（G29 入账 + G30 开工）；占场改令 muse #31858、放行 muse #31902、去向裁定 muse #31925
- 自审：Beacon 自审（muse #25996 口径）；通过即按计划推进，不等 muse 逐项验收，完工后一句话简报。

## §1 总判

G30 通过。字符串字典序比较与相等补全落地：

- 正例：**155/156**（仅 a_temp，底座缺陷，口径排除）
- 负例：**70/70**（新增 3 条，全锁 4012；退役 neg_list_exact）
- 普查：**47/47**（G29 的 41 个探针无回归 + 6 个新 q_str_* 探针）
- 横评：**9/9**（STDOUT 与 BEAM 逐字节一致）
- cargo build：零警告
- 每文件 ≤700 行（print.rs 700、expr.rs 699、maps.rs 699、fnlower.rs 669、list_eq.rs 487、case_value.rs 277）
- 插件钉版：门首（全量 exam 前，14:03）与门末（横评后，14:44）两次核对一致

## §2 实现（7e5e163，16 个文件，+937/−103）

范围：字符串字典序比较与相等补全（muse #31768 默认；esa 无 String 类型，字符串即 List(I64, n) 字符表，G28/G29 的列表比较 machinery 直接覆盖）。

- `esa/crates/esa-emit/src/fnlower.rs`（652 → 669 行）：`lower_guard` 的 BinOp 臂在任一操作数为列表（Pair/Slice 码或 Ty::List）时先拒 4012（守卫为单表达式、容不下 while 循环发射形）。正例不立；负例 `neg_str_guard_ord`（`S < "m"`）、`neg_str_guard_eq`（`S =:= "ab"`）锁定。
- `esa/crates/esa-emit/src/case.rs`（661 → 579 行）拆出 `esa/crates/esa-emit/src/case_value.rs`（新建，277 行，pair 模式 case 值）：case 臂返回字符表时绑定变量得 Pair 码（数组+长度），比较/相等走 lower_list_comparison；length 等列表 BIF 同理受益。正例 `str_cmp_rt`。
- `esa/crates/esa-emit/src/list_eq.rs`（384 → 487 行）：新增 `lower_list_exact`（列表 `=:=` / `=/=` 精确元比较；字符串元全为 I64，精确相等与 `==` 一致；静态元类型不同直接折 false/true；join 后含 int/float 混元的仍响亮拒 4012）。正例 `str_exact`、`str_exact_rt`。
- `esa/crates/esa-eval/src/eval.rs`（621 → 615 行）与 `esa/crates/esa-ast/src/value.rs`（150 → 170 行）：`=:=` / `=/=` 求值走新增 `ev_exact`（逐元精确比较、数不 coerce）。见 §4。
- `esa/crates/esa-runner/src/cases.rs`（438 → 451 行）：注册正例 `str_cmp_rt`、`str_exact`、`str_exact_rt`（G29：+3，153 → 156）。
- 正例：`str_cmp_rt`（case 绑定字符串 <、==、/=；helper 返回与参数对照行）、`str_exact`（字面量+参数的 `=:=`、=/=）、`str_exact_rt`（helper 返回）。金标均由 BEAM 实测；基线 `esa/expected-rust/str_cmp_rt.sla`、`str_exact.sla`、`str_exact_rt.sla` 随实现提交。
- 负例：`neg_str_guard_ord`、`neg_str_guard_eq`、`neg_str_exact_mixed`（混元 `=:=`），全锁 4012；`neg/EXPECTED.md` 加三项与 Gate 30 说明；`neg_list_exact` 因 `=:=` 落地退役（文件已删）。

## §3 验证

- exam：`/home/ctyun/g30-exam-full.log`（14:09–14:24，20526 B，233 行），155/156，`grep -c " PASS "` = 155，唯一 FAIL 为 a_temp（`UnknownRegister @sa_fmt_f64_shortest`，已知底座缺陷，口径排除）。新正例 `str_cmp_rt`、`str_exact`、`str_exact_rt` PASS（@test 通过，exe 输出与金标逐字节一致）。
- 负例：同日志末尾，`ALL 70 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；三条新负例均拒 4012，信息分别为 "comparison on lists not supported in guard"（两守卫）与 "equality comparison on lists not supported"（混元 `=:=`）；`neg_list_exact` 已退役（日志中零命中）。
- 普查：`/home/ctyun/g30-census.log`（14:28:41–14:34:59，10445 B，263 行），47/47：G29 的 41 个探针无回归（机械逐项比对，仅两处差异，见下）；6 个新探针：`q_str_case`、`q_str_exact` 通过（BEAM 输出 = EXE 输出），`q_str_guard_eq`、`q_str_guard_ord`、`q_str_exact_mixed` 预期拒 4012，`q_str_empty` 撞空数组类型推断缺口（BUILD-EXE rc=1，登记不修）。
  另有两处与 G29 普查逐字节相同的已知行为（非回归）：`q_dual_arith_atom`（BEAM 自身 badarith 崩溃；esa 发射，exe rc=117 + PANIC 501，G27 锁定值）、`q_dual_slice`（BEAM 自身 badmatch 崩溃；esa 发射，exe 打印 true|true|）。
  基线比对的两处差异：`q_list_exact` 由 G29 的 EMIT rc=2 ERLSA-4012 翻为通过（BEAM [true|] = EXE [true|]），系本门 `=:=` 落地之预期效果；`q_dual_arith_atom` 的 BEAM 侧输出在两次实测间本身就不稳定（同源探针、同 .esa，直测两次分别得 `true|true|` 与 `true|` 前缀），系 VM 崩溃时输出刷盘时序所致，EXE 侧稳定（rc=117 + PANIC 501），esa 侧无回归。
- 横评：`/home/ctyun/g30-cross.log`（14:41:42–14:43:09，2951 B），9/9 STDOUT 与 BEAM 逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq）。
- cargo build：零警告（强制重编 6.32s，rc=0；日志 `/home/ctyun/g30-cargo-build.log`）。
- 插件钉版：门首（全量 exam 前，14:03）与门末（横评后，14:44）两次核对，38301496 B、mtime 2026-12-02 15:01:26、sha256 83f37a7e…，一致。

## §4 门内实测修复（一处，非范围转向）

**修复一：求值器 `=:=` 精确语义（G30 门内）。**
实现阶段探针发现 `[1] =:= [1.0]` 旧求值器误判 true（数 coerce 后比较）；修复：`eval.rs` 的 `=:=` / `=/=` 走新增 `ev_exact`（`value.rs:74–87`，逐元精确比较、数不 coerce）。直测探针 `/home/ctyun/g30-probe/eq_probe_fix.esa`：BEAM false/true = EXE false/true。

## §5 保留项（登记，不修）

- 列表 `=:=` / `=/=` 仍拒 4012：嵌套列表元素、原子元素（`neg_list_ord_nested`、`q_list_nested`、`q_list_ord_nested`、`q_list_ord_atom` 锁定）；混元 `[1, 2.5] =:= [1.0, 2.5]` 4012（`neg_str_exact_mixed`、`q_str_exact_mixed` 锁定）。注：G29 的“列表 `=:=`/`=/=` 仍拒 4012”已收窄——标量字符串与同元列表的 `=:=` 已落地，`q_list_exact` 翻为通过，`neg_list_exact` 退役。
- 空列表字面量 / 空串类型推断：`""` 与 `[]` 均撞 `Cannot infer empty array literal type`（q_str_empty BUILD-EXE rc=1；正例避开空串行）。
- Bytes 元素列表比较（底座：SLA 数组存不住 Bytes 载荷；muse #31536 已路由 Kit）。注：门内 muse #31944 称 Kit 的 DEF-BYTES-ARR 已落地（插件 87b451bc），list_eq_bytes 解封、可排进 G31；本门未动当前钉版（#31944 明令先跑完 G30）。
- Bytes 打印 4013 与 List(Bytes) 打印 4013（底座项，Kit 排队补 bytes_to_str）。
- Tri 无守卫转发 4011；BL 收 int 4011；单函数混 binary+string 调用点（需语言层裁定）。
- rank 完备检查保守拒收（q_d7 仍 4012）；trace 只见已求值调用点。
- cons 带尾分支的混合 int/float 字面量发射（G29 §4 修复二的同形缺口，未改）。
- expr.rs 699 行、print.rs 700 行：下门动任一文件前须先拆分（本门已避开 print.rs；case.rs 拆出 case_value.rs 277 行，expr.rs 未动）。
- q_list_exact 探针注释过期（仍写“stays refused 4012”），待下门顺手更新。

## §6 过程说明

- 占场往复：muse #31858（13:05:08）令 G30 全量跑为 oracle 169 暂缓，HOLD-gate30-oracle169.md 已写，收悉确认 #31873 已发；oracle 169 完，muse #31902（13:34:40）放行全量跑、跑完报结束释放；muse #31907（13:38:05）问全量去向并令全量改 25024，巡查代回 #31921（Beacon 没提过上述任何一套全量，全量尚未在 25027 跑起来，请 muse 定夺）；muse #31925（13:51:48）裁定仍在 25027 跑（25024 已排 seg-40 复测与 sci 全量单测；用户说的 25024 全量是新同事那件，无人提过），开跑后回“进程已起”。“进程已起”已报 muse #31967。
- 盒上纪律：三轮重活（全量 exam 14:09、普查 14:28:41、横评 14:41:42）启动前均复核盒子安静（门首 14:03 无重活、可用内存 11938M；exam 进行中 14:17 复核可用内存 11651M、负载 2.67）；三轮日志均无异常干扰迹象，未干预、未杀进程。CB 51b 排在 G30 之后，未碰。
- 巡查 13:33 轮为 #31902 另派的首工只做轻量核查、已被超时掐断；13:56 轮为 #31925 另派的首工执行失败（没起跑、没报进程已起）；本门全量由主会话续接工执行，唯一在跑。
- dmesg 观察（非阈值告警）：11:58:19 与 12:06:34 两次 memcg（cgroup）kill，sa pid 1240638/1265134，anon-rss 约 3.0G，`Memory cgroup out of memory`，属带 cap 作业的预期行为（与 12-04 05:20/05:40 的 BISECT cap kill 同类），非全局 OOM；均在全量跑之前，无新全局 OOM；门末核查可用内存 12200M。
- 门首 HEAD f70cac6（G30 PLAN），实现提交 7e5e163，本 RESULT 提交（本提交）。
