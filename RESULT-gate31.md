# RESULT-gate31.md

# G31 通过（自审通过）

- HEAD 链：087e859 G30 RESULT → 2f65aa8 PLAN → 0147baf 实现 → RESULT（本提交）
- PLAN：PLAN-gate31.md，提交 2f65aa8，已报 muse #32067；派单 muse #32041（2026-12-04 14:57:44 CST），主题 list_eq_bytes
- 派活：muse #32041；占场通知已发 #32072；“进程已起”已报 #32156；exam+普查进度已报 #32192
- 自审：Beacon 自审（muse #25996 口径）；通过即按计划推进，不等 muse 逐项验收，完工后一句话简报。

## §1 总判

G31 通过。Bytes 元素列表相等落地：

- 正例：**157/158**（仅 a_temp，底座缺陷，口径排除）
- 负例：**71/71**（新增 1 条，锁 4012）
- 普查：**53/53**（G30 的 47 个探针无回归 + 6 个新 q_list_eq_bytes_* 探针）
- 横评：**9/9**（STDOUT 与 BEAM 逐字节一致）
- cargo build：零警告
- 每文件 ≤700 行（expr.rs 692、list_eq.rs 487、cases.rs 464；print.rs 700 未动）
- 插件钉版：门首（切换核对，15:05）与门末（横评后，17:08）两次核对一致——新钉版 87b451bc

## §2 实现（0147baf，13 个文件，+799/−16）

范围：list_eq_bytes 补进 list 相等面（muse #32041；DEF-BYTES-ARR 87b451bc 落地解锁）。

- 插件切换：隔离 HOME `/home/ctyun/g16-home` 从旧钉版（38301496 B、mtime 2026-12-02 15:01:26、md5 642948f1…）换到 87b451bc（38718624 B、mtime 2026-12-04 14:54、md5 f6880394e0a624e48fac67fe488f3b5f、sha256 308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1）；旧钉版整目录备份至 `…/installed/sla/pinned-20261202/`（md5 复核一致）。muse 所称“双 HOME”实为 /root 与 /home/ctyun 两处装机（均已核 f6880394），隔离 HOME 不在其中，按 muse 明令“你的装机已换到该构建”的意图执行切换。
- 复探（`/home/ctyun/g31-probe/`，15:08–15:11，新插件下 G28 的 .sla 原样重跑）：t21 字面量、t22 下标赋值、t23 bytes_push 数组、t17 while 填充 + 结构体返回均翻绿；t18 直接字面量结构体返回仍段错误 rc=139（见 §5）。
- 正例 `list_eq_bytes`、`list_eq_bytes_rt`（exam 注册 + golden.txt 由 BEAM 实测 + `esa/expected-rust/*.sla` 基线随实现提交）；负例 `neg_list_eq_bytes_nested`（嵌套 Bytes 列表 `=:=` 拒 4012；`neg/EXPECTED.md` 机读项 `- neg_list_eq_bytes_nested.esa -> ERLSA-4012` + Gate 31 说明）；`esa/crates/esa-runner/src/cases.rs` 注册 +2（156 → 158）。
- G28 遗留注释更新：`esa/crates/esa-emit/src/list_eq.rs` ~304–308 行“数组存不住 Bytes 载荷”旧注改为 DEF-BYTES-ARR 已修复，指向普查探针 q_list_eq_bytes_ord。

## §3 验证

- exam：`/home/ctyun/g31-exam-full.log`（16:31–16:49，20798 B），157/158，`grep -c " PASS "` = 157，唯一 FAIL 为 a_temp（`UnknownRegister @sa_fmt_f64_shortest`，已知底座缺陷，口径排除）。新正例 `list_eq_bytes`、`list_eq_bytes_rt` PASS（Rust 基线逐字节一致，@test 通过，exe 输出与金标逐字节一致）。
- 负例：同日志末尾，`ALL 71 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；新负例 `neg_list_eq_bytes_nested` 拒 ERLSA-4012（预期）。
- 普查：`/home/ctyun/g31-census.log`（16:58:05–17:04:30，11724 B），53/53，0 FAIL：47 个基线探针与 G30 普查日志机械逐项比对无回归（唯一差异 `q_dual_arith_atom` 的 BEAM 侧输出本身不稳定，EXE 侧稳定 rc=117 + PANIC 501，G30 已登记）；6 个新探针：`q_list_eq_bytes_lit`、`_param`、`_mk`、`_len`、`_ord` 均 BEAM=EXE 通过，`q_list_eq_bytes_mixed` 预期拒 4012（EMIT rc=2）。注：`_ord` 通过为附带收获（Bytes 元素序比较走 bytes_cmp 路）。
- 横评：`/home/ctyun/g31-cross.log`（17:06:47–17:08:16，2951 B），9/9 STDOUT 与 BEAM 逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq）。注：脚本首尾 echo 仍写 “G30 cross sample …”（自 G30 脚本复制未改字样），日志路径、插件头（新钉版 sha 308624bc…）、时间戳均为本次实测。
- cargo build：零警告（强制重编，rc=0；日志 `/home/ctyun/g31-cargo-build.log`）。
- 插件钉版：门首（切换核对，15:05）与门末（横评后，17:08）两次核对，38718624 B、mtime 2026-12-04 14:54、md5 f6880394…、sha256 308624bc…，一致；exam、普查、横评三份日志的插件头均为同一 sha。

## §4 门内实测修复（一处，非范围转向）

**修复一：`++` 静态折叠在 Bytes 列表上发射无效 SLA（G31 门内）。**
实现阶段探针发现 `++` 折叠经 `py_str_value` 的 Bytes 臂输出 Python repr `[b'a', b'b']`，属无效 SLA；修复：`esa/crates/esa-emit/src/expr.rs` 的 `py_str_value` Bytes 臂渲染为 `bytes_push` 链 over `bytes_new()`（净 −7 行，expr.rs 699 → 692，无需拆分）。重发射的 `list_eq_bytes_rt.sla` 与修复前仅差 2 行（main + @test 的 `++` 行）；`list_eq_bytes.sla` 逐字节一致。

## §5 保留项（登记，不修）

- t18 底座残留（新登记）：直接字面量结构体返回 `MkOut { vals: [a, b], n: 2}` 在新插件下仍段错误（exe rc=139，手写 .sla 直测）；结构体字面量 Bytes 数组 move/copy 属底座层缺陷，登记不修，不阻塞本门。t17（while 填充后返回）已翻绿。
- 列表 `=:=` / `=/=` 仍拒 4012：嵌套列表元素（`neg_list_eq_bytes_nested`、`q_list_eq_bytes_mixed` 锁定）、原子元素、混元。注：Bytes 元素同元列表 `=:=` 已落地；Bytes 元素序比较（`q_list_eq_bytes_ord`）亦通过。
- 空列表字面量 / 空串类型推断（登记不修）。
- Bytes 打印 4013 与 List(Bytes) 打印 4013（底座项，Kit 排队补 bytes_to_str）。
- Tri 无守卫转发 4011；BL 收 int 4011；单函数混 binary+string 调用点（需语言层裁定）。
- rank 完备检查保守拒收（q_d7 仍 4012）；trace 只见已求值调用点。
- cons 带尾分支的混合 int/float 字面量发射（未改）。
- expr.rs 692 行、print.rs 700 行：下门动 print.rs 前须先拆分（本门 expr.rs 已净减 7 行至 692，无需拆分）。
- h 保留名（编译器侧，muse #29861 定为不归 esa 修）。
- PLAN 调整记录：普查探针名相对 PLAN 初稿有调整——下标赋值与 bytes_push 形式通过 lit/mk 探针内的发射覆盖，t18 仅 .sla 层直测（.esa 源码表达不出结构体字面量形式），不列为普查探针。
