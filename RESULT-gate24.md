# RESULT-gate24.md — G24: Dual 与 Bytes 的比较

- 派单：muse #29861，2026-12-03 14:0x CST（G23 入账 + G24 开工）。
- 总判：**G24 通过**，自审通过。
- HEAD 链：91cf54e PLAN → 2f30f3f 实现 → 53f9be8 RESULT。
- 计数：exam **136/137**（仅 a_temp），neg **65/65**，cross **9/9**，
  cargo 零警告，每源文件 ≤700 行，sim @test 过。
- 插件钉版：门首门末五次核对一致（见 §0(d)），门内未被换过。

## §0 基线与上游（开工前）

(a) 基线（G23 HEAD e80b81a；脚本 /home/ctyun/g24-baseline.sh，
日志 /home/ctyun/g24-baseline-{exam,neg,build}.log，14:32–14:49 CST）：
exam **134/135**（仅 a_temp FAIL，sa build-exe rc=1，已知底座缺陷
`UnknownRegister @sa_fmt_f64_shortest`，按口径排除）；neg **61/61**
`ALL CHECKS PASS`；cargo build 零警告（9.31s）。注：基线脚本的
`EXAM-RC=0` 等行不可信（本地 shell 展开把 0 烤进脚本），实数以日志内
PASS/FAIL 行与 `ALL CHECKS PASS` / `FAILED:` 行为准。
(b) is_number 运行时标签未变：q_guard_isnumber 仍 4011（14:22–14:23
复核；本门后报错信息由 `cannot coerce Atom to F64` 变为
`dual param needs float/atom value`，码值仍 4011——trace 改产 Dual 后，
拒点从 atom 调用移到 int 调用，见 §3）。
(c) bytes_new 可用未变：`/tmp/t_bytes_g24.sla` `[PASS] bytes_new smoke`
（需 PATH=/tools/zig:$PATH）；sla_std/bytes.sla md5
`8d2a855a0bf224c6e445d83ff56150e8`，25 个 `fn bytes_*`；仍无
Bytes→String 构造子。q_rt_byteskey_keys 仍 4012。
(d) 插件钉版（38301496 B、mtime 2026-12-02 15:01:26、sha256
`83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`）：
14:09、14:23、普查 15:31、横评 16:04、门末 16:07 五次核对一致，
门内未被换过。
(e) 重活 slot（muse #28844）：14:08 巡查首工见 zig build-exe/build-lib
（pid 1042978/1042979，各 RSS 约 2.2G）+ codebuddy node；本工 14:08→
14:11 等 slot，zig 构建 14:11:02 退出，14:11:19 核实空闲（仅 codebuddy
node RSS ~377M，可用内存 10969M），后开工。未杀任何进程、未干预。
SSH：备用 31.59.138.83 与主 31.58.87.230 均被出口代理 198.19.0.1:3128
重置（14:12–14:13 各三次），改走 VPS3 46.8.78.81:25027（指纹核实
SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY）。

## §1 实现（Dual 表示层：float/atom 两形）

- trace arg-join 产 Dual（eval_call.rs，仅实参；返回值 join 不动，
  首见胜出 + 返回位 coerce 4011 兜底，Dual 返回值仍响亮拒）：
  (F64, Atom)/(Atom, F64) → Dual；不动全局 `join_types`。
- Dual 参统一三槽（flag, i64 槽, f64 槽），与 G9 的 int/float 三槽同形。
  A 种（int/float）flag `is_<nm>`（「是 int」）；B 种（float/atom）
  flag `isfa_<nm>`（「是 float」），i64 槽 = atom 码，f64 槽 = float 值。
  种由 flag 名承载，无签名改动。
- `guard_dual` 认 is_atom（FnInfo 新增 `is_fa_param`；is_int_param 的
  字符串值由「末守卫」改为「守卫集」（`+` 连接、先见顺序）——该值只写
  不读，全仓调用点只用 `.is_some()`，已 grep 核实；三形参
  （is_integer+is_float+is_atom）由 infer_fn_types 响亮拒 4011。
- `clause_dual_kind` 认 is_atom；`scalar_clause_env` 逐子句绑定
  （is_float → f 槽 F64，is_atom → i64 槽 Atom）；B 种无守卫子句不绑定
  （4011，G9 前例）；纯 trace Dual 参（全函数无守卫标记，如 helper
  lt/1）dummy 绑定为 flag 码名、类型 Ty::Dual——仅让「仅需类型、不读值」
  的 Bytes 比较折叠可达，需值用处响亮拒（算术经 coerce 4011、非 Bytes
  比较 4012、打印 4013、返回经 coerce 4011、作实参 4011；map 键值与
  record 字段既有 4012 臂）。
- `sla_params`：B 种与纯 trace Dual 参走三槽；`call.rs` 三槽下发抽为
  `push_dual_triple`（A 种原行为不变；B 种：静态 Float → (true, 0, f)，
  静态 Atom → (false, 被调函数 input_atom_code, 0.0)，已降 F64/Atom
  表达式同款；其余 4011）。
- 守卫种感知：B 种 is_float→flag，is_atom→!flag，is_integer→false，
  is_number→flag；`guard_type_pred` B 种 is_atom→!flag，其余 false。
  纯 trace Dual 变量在 lower_guard 单形态臂与 guard_type_pred 同款
  flag 回答（码名即 flag）。
- `lower_binary_comparison`（slice_mat.rs）：Ty::Dual 进入可折叠非二进制
  集（Bytes 臂 + ByteSlice 臂），按 Erlang 项序常量折叠。Dual 与 Dual
  （操作数确为 Dual 类型时）显式 4012 拒。
- `param_types` 位置对齐修复：dual 参位补 Ty::Dual 占位（旧 `continue`
  跳过 push，致 dual 参后索引错位；q_bisect_mis：`length/1 on non-list`）。
- `guard_dual` 由 lib.rs 移至 scalarpat.rs、`clause_dual_kind` 由
  fnlower.rs 移至 scalarpat.rs（两文件皆近 700 行红线）；actor.rs 的
  dual 签名点同款改 flag 名；binfn.rs 无 dual 参（仅 Bytes 单参），不动。
- 实施中追加修复（比较臂同主题，见 §3）：number 与 atom 比较按 Erlang
  项序常量折叠（number < atom、永不等），替代旧的双双 coerce 到 i64。

## §2 验证

- exam（脚本 /home/ctyun/g24-verify.sh，日志
  /home/ctyun/g24-verify-exam.log，15:39:19–15:55:31 CST）：
  **136/137**（PASS 行 136，仅 a_temp FAIL，`FAILED: a_temp`）。
  新增 dual_cmp、dual_helper 皆 PASS（与 Rust expected 输出逐字节一致；
  @test ok；stdout 与 golden 逐字节一致）。基线 134/135 → 136/137，
  目标达成。
- neg（日志 /home/ctyun/g24-verify-neg.log，15:55:31–15:55:43 CST）：
  **65/65** `ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  `ALL CHECKS PASS`。新增：neg_dual_int_arg（4011）、
  neg_dual_fa_unguarded（4011）、neg_dual_cmp（4012）、
  neg_dual_return（4011）。基线 61/61 → 65/65，目标达成。
- cargo build（日志 /home/ctyun/g24-verify-build.log）：零警告。
  实施后行数：fnlower.rs 643、lib.rs 688、call.rs 696、scalarpat.rs
  465、expr.rs 657、slice_mat.rs 239、actor.rs 221、eval_call.rs 342、
  val.rs 248——全部 ≤700 行。
- 普查（/home/ctyun/g24-probe/，runner g24-run.sh，census
  /home/ctyun/g24-census.log，终轮 15:31:09–15:33:22 CST）：14 探针，
  11 项全程通过（EXE 与 BEAM 一致：q_bisect_c1/c2、q_bisect_mis
  （2|2，对齐修复证）、q_dual_dual（false|false）、q_dual_eq
  （false|false|true|true）、q_dual_gt、q_dual_helper、q_dual_intfloat
  （对照全通）、q_dual_lt、q_dual_slice（EXE true|true；原生 badmatch
  如预期，esa 扩展）、q_dual_trace），3 项预期拒（q_dual_ret 4011
  `cannot coerce Atom to F64`、q_guard_isnumber 4011、
  q_rt_byteskey_keys 4012）。无回归；仅预期改进。
  生成 .sla 已审：q_dual_lt.sla `fn cmp(isfa_x: bool, x_i: i64,
  x_f: f64)`、子句守卫 `if isfa_x` / `if (!isfa_x)`、比较折叠常量、
  调用点 `cmp(true, 0, 1.5)` / `cmp(false, 1, 0.0)`；dual_helper.sla
  的 lt 为纯 trace 三槽、cmp 直通 `lt(true, 0, x_f)` /
  `lt(false, x_i, 0.0)`、cmp2 签名 `(isfa_x, x_i, x_f, s: [i64; 2],
  s_len: i64)` 位置正确。
- 横评（脚本 /home/ctyun/g24-cross.sh，日志 /home/ctyun/g24-cross.log，
  16:04:44–16:06:09 CST）：**9/9** stdout 与 BEAM 逐字节一致
  （x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、
  x_nested、x_bubble、x_strcat、x_wordfreq；9 行 `STDOUT
  byte-identical`，0 行 `STDOUT DIFFERS`，无非零 rc）。
- PLAN 目标（正例 136/137、负例 65/65）已达成。

## §3 过程事故（已处理，不影响结论）

- 普查第二轮发现 `dual_kind` 误判：`{is_float, is_integer}`（无 atom
  的正常 A 种，如 describe/1）被判 None，致 q_bisect_mis 与对照
  q_dual_intfloat 误报 4011 `dual param needs float/atom value`。
  根因：三形判定少了 `is_fa` 条件。已修（`has_float && has_int &&
  is_fa` 才判 None），重建后普查第三轮两项皆通、对照全通。
- 自审发现既有 F64-vs-Atom 比较路径不严：q_dual_dual 的守卫形发射出
  `(x_f as i64) == y_i`，此实例下 1==1（截断 + 码比较）会得 true，
  与 BEAM（false）不符；当时 EXE 的 false|false 来自静态求值折叠，
  运行时路径未被执行。已在 expr.rs 比较臂追加 number-vs-atom 项序
  常量折叠（number < atom、永不等；Atom-vs-Atom 仍走 coerce，码相等
  正确），重发射 q_dual_dual.sla 已核：两子句皆为 `if false`。
  守卫形 Dual-vs-Dual 的运行时比较自此正确；纯 trace 形仍由
  neg_dual_cmp（4012）锁定。
- q_guard_isnumber 报错信息变化：trace 改产 Dual 后，拒点从 atom
  调用（`cannot coerce Atom to F64`）移到 int 调用（`dual param needs
  float/atom value`），码值仍 4011；neg_guard_isnumber 仍按码值通过。
  该限制本身未变，仍待语言/底座裁定。
- 横评前 slot 等待：15:57 左右盒上起他人重活 rsa-e2e（ctyun 的
  sa_all/sarust，PASS=34 FAIL=0，约 16:04 结束），按 #28844 等其退
  出后才跑横评（16:04:44 起）；未干预、未并行。另有一次 14:08→14:11
  等 zig 构建（见 §0(e)）。
- /tmp 下 g24 hostkey 临时文件被清过一次（ssh-keyscan 重建，三路指纹
  均核对一致后才继续）。

## §4 h 保留名证据（muse #29861 转编译器侧登记；esa 门内不修）

- G23 证据（RESULT-gate23.md 139–146、164–166 行）：普查首跑
  q_slice_mixed / q_slice_ord 在 BUILD-EXE 报 rc=1
  `error: InvalidOperand`（EMIT 与 SLA-TEST 皆 rc=0）；二分定位
  （脚本盒上 `/tmp/bisect.py`、`bisect2.py`…`bisect6.py`，本地
  `/tmp/g23/`）：f-only 过、f+g 过、f+g+h 败；单 h 败；h 体单测过；
  h 体 + 调用 main 即败（与算子、字面量、temps 编号、打印串、导入数皆
  无关）；改名 hx/g/hh 皆过。根因：sa 编译器内部保留名 `h`——单字母
  函数名 `h` 作用户函数即 build-exe InvalidOperand；`sla_std` 内无
  `fn h(`，属底座内部名，非 esa 发射错误。处置：探针与正例的 `h`
  helper 改名 `gt`，普查重跑全绿；未在 esa 发射器内做名字消毒。
- G24 新鲜复核（2026-12-03 16:07:21 CST，脚本 `/tmp/bisect6.py`
  原样重跑，同一构造、同一插件）：fn h rc=1 `error:
  InvalidOperand`；fn hx rc=0；fn g rc=0；fn hh rc=0。对照成立，
  结论不变，仍等 muse 编译器侧登记。本门未动发射器名字处理。

## §5 保留项（门后仍留）

- Dual 返回值仍响亮拒（neg_dual_return 4011；返回 join 首见胜出不动）。
- Dual 与 Dual 比较：纯 trace 形仍响亮拒（neg_dual_cmp 4012）；守卫形
  自本门起走 number-vs-atom 项序折叠（§3），运行时比较正确，但仍无
  通用的 Dual 运行时比较（需标签分派），另门再议。
- 三形参（is_integer+is_float+is_atom）仍响亮拒 4011（infer 兜底）；
  int/atom 两形（无 is_float）不在本门。
- is_number 4011、单函数混 binary+string、q_rt_byteskey_keys 4012：
  上游未变，仍待语言/底座裁定。
- h 保留名：muse 转编译器侧登记（#29861），本门 RESULT 只留证据（§4）。
- case 判别 Dual 变量：未显式拒，sa 编译期类型错误兜底（flag 码名与
  字面量子句类型不匹配）；另门若支持 case-on-Dual 再加分派。
- G19 保留：单函数混 binary+string 调用点（需语言层裁定）、maps:get
  3 层以上嵌套仍浅拷贝；K8/K6/K7/K0/L16/K5/K10 既有登记维持。
