# BENCH-esa.md — esa 编译/运行性能考试

- 任务：muse #26428（2026-12-01 15:04 CST），与 psa 当初的 bench 同口径。muse #26426 已纠正：十大难题考试作废，本报告不含该题内容。
- 测量时间：2026-12-01 15:16:41–15:20:43 CST，机器 25027（0bjhddea-RWzdJRUy7S）。
- 工具链：esa `/media/vdb/erlsa/esa/target/debug/esa`（24416552 B，2026-12-01 14:47 编译，G9 提交 ee400a9）；sa `/media/vdb/r3base-008e66ff/zig-out/bin/sa`（11-28 版）；erlc/erl `/usr/bin/erlc`、`/usr/bin/erl`，BEAM emulator 13.2.2.5。
- 语料：48 个正例。注：题面说“48 个正例 .esa”，实为 exam/ 下 45 个 `.esa` + 探针 3 个 `.erl`（a_temp、b_actor、c_bits，esa 同样接受 .erl 输入，esa-check 即如此跑）；其余 45 例源文件均为 `.esa`。guard 例源文件名为 guard_case.esa（模块 guard_case）。

## 方法

1. 编译侧：48 例逐文件单独进程跑 `.esa/.erl` 到 `.sla` 的发射步，命令 `esa <src> -o bench/gen/<name>.sla`，单次计时、无预热；`date +%s%N` 墙钟，毫秒。
2. 原生对照：同一批源码复制为同模块名的临时 `.erl`（bench/native/），`erlc -o bench/beam` 单进程同口径计时；BEAM 运行 `erl -noshell -pa bench/beam -s <mod> main -s init stop`，timeout 30。
3. 运行侧：`sa build-exe <sla> -o bench/exe/<name>`（cwd `/content/lxxii-fix/sa_plugin_sla`，PATH 前置 /tools/zig，SA_PLUGIN_DEV=1，即 esa-check 同款环境）后逐个计时运行 exe（timeout 30）。build-exe 耗时只列附录，不计入编译/运行合计。
4. 编译与运行分开列表，不许混成一个数。计时均为单次（用户定规就一次），无预热、无隔离。
5. 正确性抽查：exe 输出与 golden 对照 46/47 一致（1 例为已知 G4 形式差，见下）；BEAM 输出与 golden 对照 47/48 一致（1 例为 kill_boom 已知偏差，见下）。

## 结果

### 编译侧：esa 发射（.esa/.erl → .sla）

- 48/48 成功。合计 **302 ms**，中位数 **6.0 ms**，最小 4 ms，最大 14 ms。
- 最慢 5 个：a_temp 14 ms、dual_guard_order 10 ms、mon_down 9 ms、b_actor 9 ms、match_depth 8 ms。

### 原生对照：erlc 编译

- 48/48 成功。合计 **15572 ms**，中位数 **319.0 ms**，最小 294 ms，最大 391 ms。
- 最慢 5 个：a_temp 391 ms、b_actor 389 ms、main_after_inf 362 ms、list_ops 356 ms、trap_exit 350 ms。
- 对比：中位数 319.0 / 6.0 ≈ **53 倍**；合计 15572 / 302 ≈ **51.6 倍**。两者都含进程启动开销；erlc 有约 294 ms 的地板（Erlang VM 启动），esa 原生二进制约 4 ms 地板。就这些几百字节的小程序而言，测的主要是工具链启动而非程序本身。

### 运行侧：build-exe 产物运行

- 47/48 成功（a_temp 无 exe，见下）。合计 **397 ms**，中位数 **8 ms**，最小 6 ms，最大 15 ms。
- 最慢 5 个：link_normal 15 ms、after_inf_wait 11 ms、after_inf_end 11 ms、tag_chain 10 ms、main_after_inf 10 ms。

### 原生对照：BEAM 运行

- 48/48 完成（rc=0 计）。合计 **59485 ms**，中位数 **1223.5 ms**，最小 1186 ms，最大 1712 ms。
- 最慢 5 个：after_wait_timeout 1712 ms、a_temp 1368 ms、b_actor 1310 ms、sel_after 1296 ms、main_after_inf 1273 ms。
- 对比：中位数 1223.5 / 8 ≈ **153 倍**；合计 59485 / 397 ≈ **149.8 倍**。BEAM 运行有约 1186 ms 的地板（VM 启动+停机），exe 原生二进制约 6 ms 地板；同样是启动开销主导。after_wait_timeout 高出地板约 526 ms，与原生 after 100 ms 真等待及调度一致。

### 附录：sa build-exe（.sla → exe，仅参考，不计入编译/运行合计）

- 47/48 成功。合计 **162670 ms**，中位数 **3195 ms**，最小 2457 ms，最大 6716 ms。
- 最慢 5 个：c_bits 6716 ms、after_wait_timeout 5375 ms、fan_sum 5292 ms、sel_skip 4173 ms、client_two 4137 ms。
- build-exe 耗时与 .sla 大小无明显关系（c_bits 的 .sla 仅 2544 B 却最慢），主要由底座编译固定开销与测量期共享负载决定。

## 逐文件数（毫秒）

| 例 | 源码字节 | esa 发射 | erlc 编译 | build-exe | exe 运行 | BEAM 运行 |
|---|---|---|---|---|---|---|
| a_temp | 376 | 14 | 391 | 2021（失败 rc=1） | —（无 exe） | 1368 |
| b_actor | 551 | 9 | 389 | 2945 | 8 | 1310 |
| c_bits | 451 | 6 | 346 | 6716 | 10 | 1219 |
| actor_msg | 704 | 5 | 344 | 2457 | 8 | 1208 |
| actor_two | 700 | 5 | 306 | 2527 | 9 | 1246 |
| binary2 | 353 | 6 | 314 | 3795 | 8 | 1258 |
| error_map | 545 | 6 | 326 | 3049 | 9 | 1228 |
| exc_mixed | 527 | 6 | 314 | 2961 | 9 | 1206 |
| guard | 568 | 6 | 304 | 3086 | 10 | 1209 |
| list_ops | 359 | 8 | 356 | 3115 | 8 | 1215 |
| list_bif | 705 | 7 | 320 | 3205 | 10 | 1250 |
| match_depth | 569 | 8 | 302 | 3167 | 7 | 1186 |
| str_bif | 261 | 5 | 294 | 2940 | 7 | 1211 |
| try2 | 297 | 4 | 301 | 3009 | 7 | 1188 |
| tag_nested | 435 | 4 | 301 | 3057 | 7 | 1246 |
| tag_two | 489 | 6 | 314 | 2999 | 7 | 1233 |
| clauses_guard | 880 | 7 | 314 | 3088 | 8 | 1231 |
| case_deep | 817 | 7 | 325 | 3082 | 6 | 1204 |
| fun_lists | 377 | 6 | 310 | 3057 | 8 | 1202 |
| fun_capture | 424 | 5 | 312 | 3195 | 8 | 1206 |
| comp_basic | 227 | 5 | 295 | 3051 | 7 | 1205 |
| comp_sum | 289 | 6 | 330 | 3056 | 8 | 1231 |
| sel_multi | 586 | 5 | 314 | 3861 | 9 | 1210 |
| sel_guard | 604 | 6 | 298 | 3950 | 9 | 1194 |
| sel_skip | 607 | 5 | 317 | 4173 | 7 | 1222 |
| sel_after | 732 | 6 | 334 | 3847 | 9 | 1296 |
| sel_after_inf | 558 | 7 | 327 | 3745 | 7 | 1209 |
| trap_exit | 716 | 5 | 350 | 3635 | 8 | 1251 |
| mon_down | 523 | 9 | 336 | 3670 | 8 | 1220 |
| unlink_demo | 785 | 6 | 304 | 3485 | 7 | 1204 |
| after_wait_hit | 888 | 6 | 332 | 3665 | 8 | 1215 |
| after_wait_timeout | 758 | 8 | 339 | 5375 | 8 | 1712 |
| after_inf_wait | 614 | 5 | 312 | 3743 | 11 | 1200 |
| after_inf_end | 495 | 5 | 312 | 3411 | 11 | 1225 |
| fan_sum | 909 | 6 | 321 | 5292 | 7 | 1230 |
| main_after_wait | 695 | 6 | 334 | 3884 | 8 | 1229 |
| main_after_inf | 796 | 5 | 362 | 3738 | 10 | 1273 |
| client_recv | 1248 | 6 | 343 | 3737 | 9 | 1244 |
| client_two | 1064 | 8 | 346 | 4137 | 8 | 1261 |
| kill_boom | 532 | 5 | 328 | 3487 | 10 | 1245 |
| trap_boom | 522 | 5 | 318 | 3588 | 7 | 1201 |
| link_normal | 410 | 5 | 311 | 3517 | 15 | 1206 |
| tuple_param | 362 | 6 | 311 | 3080 | 8 | 1256 |
| list_param_head | 312 | 7 | 345 | 2949 | 8 | 1226 |
| list_param_sum | 245 | 6 | 308 | 2974 | 8 | 1216 |
| tag_chain | 447 | 6 | 309 | 3108 | 10 | 1240 |
| dual_float | 530 | 7 | 327 | 2559 | 9 | 1204 |
| dual_guard_order | 462 | 10 | 326 | 2503 | 9 | 1236 |

## 失败与偏差说明

- **a_temp build-exe 失败（已知底座缺陷，不计入 esa 运行性能）**：`error[UnknownRegister]: callee is not declared ... tmp_123 = call @sa_fmt_f64_shortest(tmp_122)`，trap 1007，与 G8 自审同一签名（r3base 11-28 sa + 12:02:53 插件）。G1 双侧修复复跑已于 13:20 两次转绿，muse #26301 已确认登记关闭；标准全量仍用 r3base sa，故本次运行侧 a_temp 无 exe、无运行数。发射步本身成功（14 ms）。
- **c_bits exe 输出与 golden 形式差（已知 G4 偏差，计时有效）**：exe 输出 `payload=104,101,108,108,111`，golden 为 `payload=<<"hello">>`；esa-check 对此例做 G4 二进制归一化后判过。
- **kill_boom 原生运行（已知偏差，计时有效）**：BEAM 输出为 `should-not-print`（竞态：main 在 worker 的退出信号到达前已打印），golden 记 sim 输出 `killed: 1`（G7-C 裁定 A，documented deviation）。原生 rc=0 是因为 `-s init stop` 在 -s 求值进程被杀死后继续执行所致，不代表原生 main 存活。

## 噪声说明

- 共享负载：测量开始 15:16:41 负载 8.02/4.90/3.07，结束 15:20:43 负载 6.57/5.74/3.83（8 核机）；内存可用约 10–11 GB，swap 约 3810/4095 MB。巡查定时任务与 G9 收尾工同期在盒上有活动，但未在测量窗口内跑大构建。
- 单次计时、无预热、无隔离：各数含一次进程启动与当时负载波动；build-exe 与 BEAM 运行的波动主要来自负载。中位数比合计更稳；如需更稳的数，应在空闲时复测或多次取中位数——但用户定规单次，本次严格按单次口径，未复测。
- 首次运行曾因 `erl` 读走循环管道的 stdin 而只跑完 1 例即结束；已在各子命令加 `< /dev/null` 后全量重跑，本报告数为重跑结果（15:16:41–15:20:43）。

## 原始数据

- 测量脚本：`/media/vdb/erlsa/bench/bench.sh`，汇总脚本：`/media/vdb/erlsa/bench/bench-summary.py`
- 原始表：`/media/vdb/erlsa/bench/results.tsv`，汇总：`/media/vdb/erlsa/bench/summary.txt`
- 逐例日志：`/media/vdb/erlsa/bench/logs/`（emit/erlc/buildexe 日志与 exe/beam 输出）；测量前后环境：`/media/vdb/erlsa/bench/env-before.txt`、`/media/vdb/erlsa/bench/env-after.txt`
- 生成物：`/media/vdb/erlsa/bench/gen/`（.sla）、`/media/vdb/erlsa/bench/beam/`（.beam）、`/media/vdb/erlsa/bench/exe/`（可执行文件）、`/media/vdb/erlsa/bench/native/`（临时 .erl 副本）
