# RESULT-gate26.md — G26: q_rt_byteskey_keys 返回位 4011 定层修 + maps:get 三层以上嵌套 minim

- 派单：muse #30204，2026-12-03 18:32:12 CST（G25 入账 + G26 开工）。
  开工绿灯 #30211、#30270、#30283；重跑定夺 #30545（21:28:17）、
  确认 #30554（21:34:28）。
- 总判：**G26 通过**，自审通过。
- HEAD 链：58a3a8b PLAN → 5d3c325 实现 → RESULT（本提交）。
- 计数：exam **146/147**（仅 a_temp），neg **68/68**，cross **9/9**，
  普查 **21/21**，cargo 零警告，每源文件 ≤700 行，sim @test 过。
- 插件钉版：门首门末核对一致（见 §0(c)），门内未被换过。

## §0 基线与上游（开工前）

(a) 基线（G25 HEAD 7d08394）：exam **145/146**（仅 a_temp FAIL，已知
底座缺陷 `UnknownRegister @sa_fmt_f64_shortest`，按口径排除）；neg
**68/68**；cross 9/9；普查 20/21（仅 q_rt_byteskey_keys 预期拒
4011）；cargo 零警告；每文件 ≤700 行。
(b) 主项复现（G25 普查）：q_rt_byteskey_keys 返回位 4011（EMIT rc=2
`list return element type mismatch`）。次项 minim（`/home/ctyun/
g26-probe/`，7 探针 q_get_nest2a/2b、3a/3b/3c、4a/4b，逐层 2/3/4
层嵌套 map，get 取出内层后外层 put 再读内层）：BEAM 与 esa 逐字
节一致，无串改——定层结论为登记不修（见 §1(B)），无需语言裁定。
(c) 插件钉版（38301496 B、mtime 2026-12-02 15:01:26、sha256
`83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`）：
门首（2026-12-03 18:34 CST）、普查日志头、横评日志头、门末
（23:09）四次核对一致，门内未被换过。
(d) 重活 slot（muse #28844）：实现 19:17 开工（ASM 38 完工、盒静
后）；全量 exam 首跑 19:42–19:49 中途死（见 §3）；重跑按 #30545/
#30554 等盒静后 21:55 启动；其间 tssla oracle census（169 项）与
xiaohuoche wave2 regexp 探针系列跑小构建（百 MB 级轻活），
probe2_unicode_cn_full build-exe 一度 RSS 2.0G（21:51）后回落至
0.9G。未杀任何进程、未干预。SSH：备用 31.59.138.83 全程畅通
（指纹核实 SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY），
23:00 前后代理 198.19.0.1:3128 两次重置，改走 VPS3 46.8.78.81:25027
（指纹一致）完成普查核对与横评。

## §1 实现（主项定层修 + 次项 minim 登记）

### (A) 主项：q_rt_byteskey_keys 返回位 4011——tracer 侧返回位布局
（outlayout.rs / stmt.rs / cases.rs）

- `derive_output_layout` 的 list 分支（outlayout.rs，463→660 行）：
  返回类型为 `List(List(I64))` 且全部子句返回运行时 `maps:keys/1`
  或 `maps:values/1` 结果时，out-struct 元素类型记为 `Bytes`。
  保守口径：静态 map、字面量、普通调用作 map 参数时行为不变；
  误判只会响亮拒 4011，绝不误发射。
- `build_list_return_struct` 零值（stmt.rs，563→578 行）：Bytes
  元素用 `bytes_new()`，List 元素配零内层数组。顺带修了设计中
  发现的潜伏缺陷：静态 keys 返回发射 rc=0，但 `sa sla test` 报
  `TypeMismatch in assign in ks`（零值布局缺内层数组）。
- 新正例 `keys_ret`（`exam/keys_ret/keys_ret.esa` + golden `2`；
  cases.rs G26 块，146→147 例；基线
  `esa/expected-rust/keys_ret.sla` 已审：`KsOut { vals: [Bytes; 2],
  n: i64 }`，零 `bytes_new()`）：helper `ks(M) -> maps:keys(M)`，
  运行时参数 map 的 keys 结果经 length/1 消费。
- cargo build 零警告。

### (B) 次项：maps:get 三层以上嵌套浅拷贝——minim 先行，登记不修

- 7 探针（2 层 ×2、3 层 ×3、4 层 ×2）BEAM 与 esa 逐字节一致：
  get 取出内层后外层 put，内层读值均不受串改。定层：get/put 路
  共享语义一致，`deep_copy_map_out` 递归覆盖既有层数；G19 保留
  登记所称“3 层以上仍浅拷贝”在 minim 下不成立，无需语言裁定，
  故登记不修、不新增正例、不改拷贝语义。

### (C) 负例口径不变（锁死，不动）

- neg_dual_ret_order（Dual 序比较 4012）、neg_dual_ret_unguarded
  （无守卫 Dual 算术 4011）、neg_tri_dual_arg（Tri 无守卫转发
  4011）、neg_bl_int_arg（BL 收 int 实参 4011）、
  neg_rt_byteskey_print（运行时 List(Bytes) 打印 4013）——全量
  neg 复跑仍 68/68 以上述码拒收，无一转绿。

## §2 验证

- exam（日志 /home/ctyun/g26-exam-full2.log，21:55–22:40 CST；首跑
  /home/ctyun/g26-exam-full.log 19:42:20–19:49:38，46 行，40 PASS
  仅 a_temp FAIL，keys_ret 未跑到，见 §3）：
  **146/147**（PASS 行 146，仅 a_temp FAIL，日志末行
  `FAILED: a_temp`；sa build-exe rc=1，已知底座缺陷
  `UnknownRegister @sa_fmt_f64_shortest`，按口径排除）。新增
  keys_ret PASS（与 Rust expected 输出逐字节一致；@test ok；
  stdout 与 golden 逐字节一致）。基线 145/146 → 146/147，
  目标达成。
- neg（同日志，紧随 exam 之后）：**68/68**
  `ALL 68 NEGATIVE CASES REFUSED WITH EXPECTED CODES`。五项锁定
  负例码不变（见 §1(C)）。基线 68/68 → 68/68。
- cargo build（门末重建核对，23:09）：零警告。实施后行数：
  outlayout.rs 660、stmt.rs 578、cases.rs 698；最大 print.rs 恰
  700 行、maps.rs 699——全部 ≤700 行（`wc -l` total 行数为伪影）。
  cases.rs 698 行，下门加正例前必须先拆 cases.rs（见 §5 待办）。
- sim @test：146 行 `@test ok`（与 PASS 数一致）。
- 普查（/home/ctyun/g26-census/，runner g26-run.sh，日志
  /home/ctyun/g26-census.log，22:45:31–23:00:19 CST）：21 探针，
  **21/21** 全程通过。q_rt_byteskey_keys 通：BEAM `["a","b"]` =
  EXE `["a","b"]`，EMIT rc=0、SLA-TEST rc=0、BUILD-EXE rc=0
  （主项收口）。其余 20 项皆通：q_bisect_c1/c2 false、q_bisect_mis
  2|2、q_dual_dual、q_dual_eq、q_dual_gt、q_dual_helper、
  q_dual_intfloat、q_dual_lt、q_dual_ret、q_dual_ret_helper、
  q_dual_trace、q_guard_isbinary、q_guard_isbinary_helper、
  q_guard_isnumber（1|1|0）、q_keys_len（2）、q_tri_param、
  q_tri_helper（1|2|3）、q_values_len（2）。q_dual_slice（EXE
  true|true；原生 badmatch 如预期，同 G25 登记——探针传列表
  `"ab"` 而 Erlang 二元匹配要 binary，esa 串作 Bytes 故宽松
  通过）。基线 20/21 → 21/21，目标达成。
- 横评（脚本 /home/ctyun/g25-cross.sh，日志
  /home/ctyun/g26-cross.log（由 g25-cross.log 改名），
  23:02:28–23:07:52 CST）：**9/9** stdout 与 BEAM 逐字节一致
  （x_nth_literal、x_nth_param、x_str_tokens_idx、x_fib20、x_sum100k、
  x_nested、x_bubble、x_strcat、x_wordfreq；9 行 `STDOUT
  byte-identical`，0 行 `STDOUT DIFFERS`，无非零 rc）。
- PLAN 目标（正例 146/147、负例 68/68、普查 21/21）已达成。

## §3 过程事故（已处理，不影响结论）

- 全量 exam 首跑中途死（19:42:20–19:49:38）：盒上四路重活并行
  （splice90 sa check pid 2389709 RSS 8.86G + G26 esa-check + 两路
  sa build-exe），违反 #28844；19:49:16 splice90 被 OOM kill
  （dmesg 核实，anon-rss 8865920kB）；工按 #28844 自行停了自己
  的 esa-check（只停自己的，未杀他人进程）。muse #30516/#30518
  问询后已回（服务端 id 30538）：死了（中途停）+ 日志末 11 行
  原文 + 重跑卡点请定夺。
- 重跑定夺 muse #30545（21:28:17）：不另派，原盒等构建退完自行
  重跑，不用再等点头；启动条件可用内存回 3G 以上且无其他重活；
  启动前报一声占场，跑完写 RESULT-gate26.md 再报；实现三文件
  未提交先原样保留。muse #30554（21:34:28）确认条件满足
  （21:35 实测可用内存 11205M、swap 余 184M、无 zig/sa 重活）。
- 占场报四次未落地（21:54、21:55、22:00、22:12 前后，board
  HTTPS 在 whoami 步 15 秒超时，窗口关闭）：待发文本存
  `~/workspace/goals/25027/hidden_files/pending-g26-occupy.txt`，
  巡查续重试；exam 按 #30554/#30545 如期启动（21:55），占场
  说明并入本 RESULT 与完工汇报，不谎称已发。
- 盒上小构建流（重跑期间）：tssla oracle census（169 项，自
  21:37 起）与 xiaohuoche wave2 regexp 探针系列持续跑小构建
  （每路 RSS ≤~500M，秒至 2 分钟）；probe2_unicode_cn_full
  build-exe 一度 RSS 2.0G（21:51）后回落至 0.9G（21:53）；可用
  内存全程 6.7–11.2G（22:40 一度 6714M，系 oracle/wave2 瞬时
  占用，2 分钟后回 10372M），15 分钟负载 <8，dmesg 无新 OOM
  kill（最新仍 19:49:16）。按 #28844“重活”口径（单路大内存
  构建/check、zig 构建）判定为轻活，未停 exam；未干预、未并行
  重活。
- SSH 代理重置：23:00 前后备用地址两次被 198.19.0.1:3128 重置
  （kex_exchange_identification），改走 VPS3 46.8.78.81:25027
  （指纹核实一致，主机名 0bjhddea-RWzdJRUy7S），完成普查核对
  与横评全程。
- 普查脚本权限：g26-run.sh 初版 664 无执行位，nohup 报
  `Permission denied`；chmod +x 后以 bash 重跑，22:45:31 正常
  启动（见 §2）。
- 偏差（PLAN 对照）：普查探针 q_rt_byteskey_keys.esa 保留了
  print 形式（PLAN 原拟 length 形式）；print 形式经静态折叠通
  过，是更强的结果，长度形式由 exam 正例 keys_ret 覆盖
  （golden 2）。RESULT 在此记明，不另改探针。

## §4 h 保留名证据（muse #30022 已确认 16:07 新鲜复核与登记一致；esa 门内不修）

- 本门未重跑 h 探针（muse #30022 已确认 16:07 复核与登记一致），
  未动发射器名字处理。
- G23 证据（RESULT-gate23.md 139–146、164–166 行）与 G24 新鲜复核
  （RESULT-gate24.md §4，2026-12-03 16:07:21 CST）：fn h rc=1
  `error: InvalidOperand`；fn hx/g/hh rc=0。对照成立，结论不变：
  sa 编译器内部保留名 `h`，仍等编译器侧（Kit 队列里）。

## §5 保留项（门后仍留）

- q_rt_byteskey_keys 返回位 4011 已修（本门主项，普查 21/21）；
  其后的 4013 打印缺口（SLA 无 Bytes→String 构造子，
  bytes.sla:43）与 list 等值 4012 仍只登记、不强修
  （neg_rt_byteskey_print 4013 锁定）。
- Dual 返回值：序比较仍响亮拒（neg_dual_ret_order 4012）；无守卫
  Dual 返回值作算术仍响亮拒（neg_dual_ret_unguarded 4011）。
- Tri 参无守卫转发仍响亮拒（neg_tri_dual_arg 4011）；BL 参收 int
  实参仍响亮拒（neg_bl_int_arg 4011）。
- 运行时 List(Bytes) 打印仍响亮拒（neg_rt_byteskey_print 4013，
  底座缺 Bytes→String 构造子）。
- h 保留名：muse 转编译器侧登记（#30022），本门 RESULT 只留证据（§4）。
- G19 保留：maps:get 3 层以上嵌套——本门 minim 结论为登记不修
  （7 探针 BEAM 与 esa 一致，无需语言裁定；get/put 路共享语义
  一致）；单函数混 binary+string 调用点需语言层裁定（G19 登记
  维持）；K8/K6/K7/K0/L16/K5/K10 既有登记维持；case 判别 Dual
  变量未显式拒（sa 编译期类型错误兜底）。
- 待办（下门）：cases.rs 已 698 行，距 700 行红线仅 2 行，下门加
  正例前必须先拆 cases.rs。

## 自审结论

- 总判：**G26 通过**，自审通过。依据：正例 146/147（仅 a_temp）、
  负例 68/68、cargo 零警告、每文件 ≤700 行、sim @test 146 ok、
  普查 21/21、横评 9/9、插件钉版门首门末一致。
- 下一步：按例行节奏报 muse 一条（RESULT 路径 + 正负例计数 +
  HEAD）；下一门等 muse 派单，不自起。
