# RESULT-gate16

- 门：G16。派单：muse #28097（2026-12-02 15:30:33 CST）。
- PLAN：`/media/vdb/erlsa/PLAN-gate16.md`，提交 05acfc4（父提交 fb6ee24）。
- 总判：**G16 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定）

- 隔离 HOME：`/home/ctyun/g16-home`，门内全程使用。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  与共享 /root 版同大小、同 sha（门首核对一致）。
- 隔离对照已验：空 HOME 下 `sa sla test` 报 unknown command；隔离 HOME 下正常。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 基线（隔离 HOME，门首）

- esa-check 正例：98/99（仅 a_temp 底座缺陷，不计入口径）。
- esa-check 负例：57/57。
- cargo：Finished（缓存）；最长文件 print.rs 699 行，均 ≤700 行。

## 普查（39 探针，四段实测，2026-12-02 15:49–15:53）

- 14 全程通过、19 响亮拒绝（拒因与 G15 PLAN 一致）、1 底座缺陷（q_fmt_float）、
  2 保留偏差（q_recv_atom_print、q_spawn_link_noop）、3 个 G16 目标
  （q_guard_isnumber 4003、q_expr_isbinary 4012、q_map_listval 4012 消息文不对题）。

## 实施内容

### K9 — 守卫位 is_number/1（实现，数值调用点通过）

- `esa-emit/src/fnlower.rs`：`lower_guard` 的 is_integer/is_float dual-aware
  专路并入 is_number——dual 参恒 true（dual 即 int-or-float）；env 内已知类型
  按 `Ty::I64 | Ty::F64` 判；未知变量仍响亮拒 4011；非变量实参与 is_integer
  同款处理（4011）。
- 新正例 `exam/guard_isnum_num/`（f(3)/f(1.5) → 1,1）：四段全绿，exe 与
  BEAM 逐字节一致。
- is_number 未并入 `guard_dual`（不标记 dual 参）：只以 is_number 守卫的参
  按 tracer join 走 F64（与一切 int/float 混调函数同款，体内的 int 性
  与之一致）；is_integer/is_float 守卫仍标记 dual，混用时 is_number 在
  dual 参上读 true，与之自洽。
- q_guard_isnumber（f(3)/f(1.5)/f(a) → 1,1,0）**仍保留拒绝**：守卫本身已通，
  但 f(a) 调用点撞上既有架构限制——参类型经 tracer join 为 F64，
  Atom→F64 无 coercion，响亮拒 4011 "cannot coerce Atom to F64"。
  同款对照已验：is_integer 守卫 + atom 调用点同样拒
  4011 "dual param needs int/float value"（q_guard_isint_atom）。
  根因是 dual（三槽）表示形不能承载 atom——表示形改动超出本门范围，
  不自拟、不绕过。探针按原样保留，不降难度。

### K9 — 表达式位 is_binary/1（实现，通过）

- `esa-emit/src/fnlower.rs`：`guard_type_pred` 新增 is_binary 臂——
  `Ty::Bytes` 或静态值 `Value::Bytes` 判 true，char list 判 false；
  dual 参判 false（dual 早返）。
- `esa-emit/src/expr_call.rs`：表达式位谓词表并入 is_binary，删去
  blanket 拒 "type test outside guard"。
- 新正例 `exam/expr_isbinary/`（is_binary(<<"a">>)/is_binary("a") → true,false）：
  四段全绿，exe 与 BEAM 逐字节一致。
- 守卫位 is_binary **未收**：`lower_guard` 转发表曾并入，探针
  q_guard_isbinary 发射 rc=0 但 sa test/build 败——参类型 join 取 Bytes，
  char list 调用点需 `bytes_new` 转换而 .sla 无此调用（Type Check Error:
  Undefined call: bytes_new）。已回退转发，守卫位 is_binary 仍响亮拒
  4003 "guard call is_binary not supported"；neg_guard 已改派为该形
  （见下）。

### K2 — q_map_listval 消息修正（实现，码不变）

- `esa-emit/src/maps.rs`：`bytes_from_static` 按值形分消息——Bytes 值仍报
  "non-printable string as map key/value"；char list 值改报
  "char list with non-printable characters as map key/value"。
  拒因仍 4012，拒绝点不变，只改消息文本。
- q_map_listval 现拒因：`[ERLSA-4012] char list with non-printable characters
  as map key/value`。

### K4 — lists:nth 运行时越界（保留；已实测无静默错编）

- q_nth_oob（值被使用）：发射期响亮拒 4012。
- 补充实验：q_nth_oob_rt（递归建表）、q_nth_oob_big（200 元表）均发射期拒
  4012（tracer/evaluator 折叠闭程序计算）；q_nth_oob_stmt（结果丢弃、
  语句位置）是唯一走到运行时的一形——发射+test+build-exe 均 rc=0，
  exe rc=160、stdout 为空、stderr `PANIC: code=32`（sa 数组越界陷阱），
  原生 rc=1 function_clause 崩溃——**崩溃对崩溃，无静默错值**。
- 处置：不做运行时越界检查。闭程序里越界 nth 要么发射期被拒，要么运行时由
  sa 数组陷阱崩溃；检查只会把 panic 码从 sa 的 32 换成 esa 的 500+N，
  可观察行为不变，属 churn；lower_lists_nth 是热路径，不为不可达情形加风险。
- 已知消息小瑕疵（带入下门，不修）："cannot render type Unknown" 未点明
  nth 越界；根因在 `esa-ast/src/ty.rs` 的通用类型渲染，穿上下文属 tracer
  手术，超出本门范围。

### 其余簇（保留，与 PLAN 一致）

- K0 L16 after 偏差维持；K1 map 作实参/返回值拒 4012；K2 动态/混杂/浮点/
  复合键与元组值拒 4012；K5 fun 作实参/返回值拒 4011/4012；K6 spawn_link
  非 server fun 模型缺口（exe PANIC 3001 rc=57）；K7 ~p 浮点底座缺陷只登记；
  K8 receive 绑定 atom 打印偏差维持（EXE 印 2，原生 boom）；K10 records
  边界保留拒绝。

### neg_guard 改派（G13 C5 前例）

- `neg/neg_guard.esa` 由 is_number 守卫改派为 is_binary 守卫，仍拒 4003；
  `neg/EXPECTED.md` 注释同步更新。is_number 守卫已实现（见正例
  guard_isnum_num），旧锁不再成立。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**100/101**（仅 a_temp 底座缺陷，不计入口径；
  复跑日志 `/home/ctyun/g16-exam2.log`，`FAILED: a_temp`，exam2 rc=1
  仅因 a_temp；新正例 guard_isnum_num、expr_isbinary 均 PASS，
  @test 过、stdout 与 golden 逐字节一致）。
- esa-check 负例：**57/57**（验证轮 `/home/ctyun/g16-verify-neg.log`，
  ALL CHECKS PASS，neg rc=0；neg_guard 改派 is_binary 后仍 4003）。
- cargo build --offline：**零警告**（全量重编，警告行数 0，日志
  `/home/ctyun/g16-verify-build.log`）；每文件 ≤700 行（maps.rs 695、
  fnlower.rs 637、expr_call.rs 338、cases.rs 539；最长仍为 print.rs 699）。
- sim @test：esa-check 内含，100 个通过正例 @test 均过。
- 普查复跑（新二进制，43 探针，2026-12-02 16:29–16:33，
  日志 `/home/ctyun/g16-census.log`）：15 个 stdout 与 BEAM 逐字节一致
  （含新通过的 q_expr_isbinary、q_guard_isnum_num；另 q_l16_pending
  为已知偏差——EXE 缺 timeout 行），23 个响亮拒绝（拒因与基线逐字一致，
  仅 q_map_listval 消息与 q_guard_isnumber 码按实施有意改动），
  1 个底座缺陷（q_fmt_float），4 个保留偏差/崩溃对崩溃
  （q_recv_atom_print、q_spawn_link_noop、q_nth_oob_stmt、q_l16_pending）。
  无回归。
- 横评抽核：**50/54**（`/media/vdb/erlsa/cross/results.tsv`，
  2026-12-02 16:46–16:52，隔离 HOME；日志 `/home/ctyun/g16-cross.log`）。
  50 个 stdout 与 BEAM 逐字节一致；4 个发射期响亮拒绝均为已知拒形
  （x_map_value_type 4012、x_mb_g3 3002、x_pid_print 4013、
  x_link_client 3003），与 G15 一致，无回归。

## 自审

- 结论：**通过**。PLAN 范围内的可实施项全部落地并验证（K9 两项 + K2 消息）；
  保留项均有实测证据与理由（K0/K1/K2 其余/K4/K5/K6/K7/K8/K10）；
  正例 100/101（仅 a_temp 底座缺陷）、负例 57/57、cargo 零警告、
  每文件 ≤700 行、sim @test 过、普查复跑无回归。
- 两处 PLAN 内已预见的未达项已如实记录：q_guard_isnumber 仍拒 4011
  （dual 不能承载 atom，属表示层限制，与 is_integer 同款，非实现缺失）；
  守卫位 is_binary 未收（sa test 败于缺失的 bytes_new 转换，已回退，
  仍拒 4003）。
- 按自审口径关门，不等 muse 回复；结论报 muse。

## 已知限制（带入下门）

- q_guard_isnumber：守卫 is_number 已实现，但数值+atom 混调的函数参因
  dual 表示形不能承载 atom 而响亮拒 4011（与 is_integer 同款限制）；
  要通需表示形改动（dual 加 tag 槽或按调用点特化），属语言/表示层裁定，
  下门如要动须先报 muse。
- 类型谓词作 helper 返回值：`g(X) -> is_integer(X)` 等形响亮拒
  4011 "cannot coerce Bool to Atom"（G16 新观察，三形同验：
  q_isint_ret、q_isnum_ret、q_isbin_ret 均同款；diag/ 目录）。
  根因是表达式位谓词返回 Ty::Bool，而 retderive 称其为 Ty::Atom，
  两处不一致；改谓词返回类型属横切改动，须单独立项，不在本门修。
  main 内直接用谓词（pred_num、expr_isbinary 等）不受影响。
- 守卫位 is_binary：仍拒 4003；参类型 join 取 Bytes 后 char list 调用点缺
  `bytes_new` 转换——混调 Bytes/char list 的函数参是表示层问题，同上。
- q_nth_oob 消息 "cannot render type Unknown" 未点明越界（见 K4）。
- K0/K1/K2/K5/K6/K7/K8/K10 保留项与 PLAN 一致（见上）。
- a_temp / q_fmt_float：底座缺陷（`sa_fmt_f64_shortest` 未声明），esa 不修。
