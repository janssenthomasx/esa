# RESULT-gate28.md

# G28 通过（自审通过）

- HEAD 链：ab7c6e1 G27 RESULT → 53cf7d0 PLAN → 842c4ba 实现 → RESULT（本提交）
- PLAN：PLAN-gate28.md，提交 53cf7d0，已报 muse #31433；范围确认 muse #31435
- 派活：muse #31396，2026-12-04 08:20:48 CST（G27 入账 + G28 开工）
- 自审：Beacon 自审（muse #25996 口径）；通过即按计划推进，不等 muse 逐项验收，完工后一句话简报。

## §1 总判

G28 通过。列表等值比较（==, /=）逐元实现并验证：
正例 150/151（仅 a_temp，已知底座缺陷，口径排除）、负例 65/65、
普查 35/35、横评 9/9、cargo 零警告、每文件 ≤700 行
（expr.rs 恰 700、print.rs 700、lib.rs 655、list_eq.rs 194、cases.rs 424）。

## §2 实现

- 前置：lib.rs 700 → 654 行（coerce 方法移至新建 coerce.rs 53 行，
  加 `pub mod coerce;`；移后 use 行去 Val/Value，零警告）。
  拆分验证：134 个有基线正例的 emitted .sla 与 expected-rust 基线
  逐字节一致（12 例无基线、0 差异、0 发射失败；探针目录
  /home/ctyun/g28-probe/splitcheck/）。
- list_eq.rs（194 行，新建）：lower_list_comparison（分派）+
  lower_list_eq（长度检查 + while 循环逐元比）+ list_elem_cmp
  （元比较：数 coerce、原子比码、Bool 直接 ==、Bytes 走 bytes_eq、
  数 vs 原子折 false；其余元素型响亮拒 4012）+ list-vs-nonlist
  按 Erlang 项序折常数。expr.rs 改动净 0 行（8 行拒错块 → 8 行
  分派，仍恰 700）；lib.rs 加 `pub mod list_eq;` 后 655 行。
- 正例：exam/list_eq（6 行，BEAM 金标 6 行）、exam/list_eq_rt
  （4 行，BEAM 金标 4 行）；基线
  esa/expected-rust/list_eq.sla（147 行）、list_eq_rt.sla（90 行），
  均经手核后落盘。while 条件 `res && i < len` 的 SLA 合法性由
  探针 t15.sla 验证（build-exe RC=0，[1,2,3] vs [1,2,4] 印 false）。
- 退役：neg/neg_str_eq.esa 已删；neg/EXPECTED.md 该行已去、
  Gate 28 附注已加。
- 插件钉版：38301496 B、mtime 2026-12-02 15:01:26、
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4；
  门首（08:55）与门末（09:53）均核对一致；隔离 HOME /home/ctyun/g16-home。

## §3 偏差（PLAN 之外的实测修正）

1. list_eq_bytes 正例未落（PLAN 写「若可行」）：Bytes 元素列表
   比较无法在运行时验证——SLA 数组存不住 Bytes 载荷。探针证据
   （/home/ctyun/g28-probe/t21–t23）：字面量与下标赋值后
   bytes_len 均为 0、bytes_eq 空对空恒 true；函数返回含 Bytes
   数组的结构体更致段错误（t17/t18）。属底座层缺陷（数组的
   Bytes 移动/拷贝语义），与 bytes_to_str 同类，已登记为底座项，
   请 muse 路由底座线；list_eq.rs 的 bytes_eq 元路径保留（发射
   正确，待底座修好即通）。muse #31435 确认时称「新正例三件」，
   实交两件，偏差在此说明。
2. list_eq 的 `[] == []` 一行删：SLA 推不出空数组字面量类型
   （build-exe Type Check Error: Cannot infer empty array literal
   type），登记为后续项；其余 6 行不变。
3. 其余与 PLAN 一致。q_dual_arith_atom 锁定值 rc=117 + PANIC 501
   普查复核无变化（G27 锁定值仍成立）。

## §4 验证

- exam：/home/ctyun/g28-exam-full.log（落盘 2026-12-04 09:52:47），
  150/151（仅 a_temp，UnknownRegister @sa_fmt_f64_shortest）；
  list_eq、list_eq_rt 均 PASS（基线逐字节一致、@test ok、stdout
  与 golden 逐字节一致）。
- neg：ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES
  （neg_str_eq 退役后 66 → 65）。
- 普查：/home/ctyun/g28-census.log（09:53:38–09:58:57），35/35：
  30 项 G27 探针无回归（含 q_dual_arith_atom rc=117 + PANIC 501、
  q_dual_slice BEAM badmatch / EXE true|true 两已知特例，
  q_dual_arith_andalso 仍拒 4011）+ 5 项 G28 新探针（q_list_ord /
  q_list_exact / q_list_nested 均拒 4012；q_list_nonlist 印
  false, true；q_list_atom_mix 印 false）。
- 横评：/home/ctyun/g28-cross.log（至 10:02:35），9/9 stdout 与
  BEAM 逐字节一致（x_nth_literal、x_nth_param、x_str_tokens_idx、
  x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq）。
- cargo：release + debug 构建零警告（最终构建输出 warning 行数为 0）；
  expr.rs 700（恰限）、print.rs 700、lib.rs 655、list_eq.rs 194、
  coerce.rs 53、cases.rs 424、其余文件均 ≤700 行。
- sim @test：150 ok（全量 exam 内含）；list_eq @test 6 项
  （101–106）、list_eq_rt @test 2 项（101–102，mk 返回与 ++
  拼接两形）。eq() 两行因函数返回 Bool 取 i64 1/2 编码、
  "true" 不在 eq 的 atom_codes 中，@test 不断言（maintest 既有
  口径）；其 exe 印值与 BEAM 金标一致且调用实际执行。

## §5 保留项（更新）

- 本门已清：list 等值 4012（==, /=，退役 neg_str_eq）。
  运行时 Bytes 打印 4013 按 muse #31435 登记为底座项，Kit 排队
  补 bytes_to_str（muse #31435 同步派 Kit）。
- 仍登记不修：list 序比较 4012、list 上 =:= / =/= 4012、嵌套列表
  元素比较 4012、空列表字面量类型推断（`[]` 的 SLA 类型错）、
  Bytes 元素列表比较（底座：SLA 数组存不住 Bytes 载荷，t21–t23
  长度 0、t17/t18 段错误）；Tri 无守卫转发 4011；BL 收 int 4011；
  运行时 List(Bytes) 打印 4013（与 Bytes 打印同簇，底座项）；
  变量转发的 BL 参 list 类型取 List(I64,1)；case 判别式为 Dual
  变量未显式拒（sa 编译期类型错兜底）；h 保留名仍在编译器侧
  （muse #30022，Kit 队列中）；trace 只见已求值调用点；rank
  完备检查保守拒收（q_d7）。
- expr.rs 现恰 700 行，下门动 expr.rs 前须先拆分；print.rs 亦恰
  700 行；cases.rs 424 行，下门加正例前评估再拆。
- K8/K6/K7/K0/L16/K5/K10 维持。

## §6 完工汇报

待发 muse（服务端 id 为准；超时则存 pending-g28-result.txt，绝不谎称已发）。
