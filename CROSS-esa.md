# CROSS-esa.md — 四端横评 esa 侧

任务：muse 中继 #26483（2026-12-01 15:38 CST，用户令），排在 G10 前面。
测量：2026-12-01 15:47:00–15:47:13 CST，25027（0bjhddea-RWzdJRUy7S）。
口径与 BENCH-esa（#26428）同：逐文件单进程、单次计时、无预热；量三段（esa 发射、build-exe、exe 运行）+ 原生两段（erlc 编译、BEAM 运行）。编译与运行分开列表，不混成一个数。

## 方法与环境

- esa：`/media/vdb/erlsa/esa/target/debug/esa`（24,416,552 B，2026-12-01 14:47 编，G9 提交 ee400a9）；发射命令：`esa <src> -o cross/gen/<name>.sla`。
- sa：`/media/vdb/r3base-008e66ff/zig-out/bin/sa`（11-28）；build-exe 在 `/content/lxxii-fix/sa_plugin_sla` 内跑。
- 原生：erlc/erl（Erlang/OTP，BEAM emulator 13.2.2.5，`/usr/bin/erlc`）；`erlc -o cross/beam`，`erl -noshell -pa cross/beam -s <mod> main -s init stop`。
- 跑前负载（15:47:00）：4.37/5.59/5.98（8 核），内存可用 11416/15992 MB，swap 3795/4095 MB；跑后（15:47:13）：3.85/5.44/5.93，可用 11375 MB。单次口径，未复测。
- 脚本：`cross/cross-bench.sh`；原始数：`cross/results.tsv`；逐段日志：`cross/logs/`。
- 语料：6 个程序在 `cross/x_*.esa`（前工 15:41 写，我复核算法与期望输出无误；期望值另经独立 Python 验算一致）。

## 程序清单

| # | 程序 | 源码 | 期望 stdout |
|---|---|---|---|
| 1 | x_fib20：递归 fib(20) | 10 行，188 B | `6765` |
| 2 | x_sum100k：循环求和 1..100000 | 9 行，215 B | `5000050000` |
| 3 | x_nested：200x200 嵌套循环累加 (i+j)%7 | 12 行，309 B | `120000` |
| 4 | x_bubble：数组 a[i]=(i*37)%251 共 200 个，冒泡排序后 sum(a[i]*i) mod 1000000007 | 25 行，610 B | `3299003` |
| 5 | x_strcat：字符串循环拼接 ab 共 1000 次 | 12 行，320 B | `2000` / `95000`（长度；字节和 mod 100000） |
| 6 | x_wordfreq：句子 the quick brown fox jumps over the lazy dog 重复 10 次 | 35 行，923 B | `8` / `20`（distinct 词数；the 的次数） |

## 逐程序测量（毫秒；-1/skip = 上游未过未跑）

| 程序 | esa 发射 | erlc 编译 | build-exe | exe 运行 | BEAM 运行 |
|---|---|---|---|---|---|
| x_fib20 | **1054 / rc 0** | 312 / 0 | 3051 / 0 | **9 / 0** | 1184 / 0 |
| x_sum100k | 14 / rc 2（拒） | 298 / 0 | skip | skip | 1179 / 0 |
| x_nested | 17 / rc 2（拒） | 307 / 0 | skip | skip | 1197 / 0 |
| x_bubble | 56 / rc 2（拒） | 301 / 0 | skip | skip | 1191 / 0 |
| x_strcat | 61 / rc 2（拒） | 314 / 0 | skip | skip | 1184 / 0 |
| x_wordfreq | 32 / rc 2（拒） | 296 / 0 | skip | skip | 1183 / 0 |

## stdout 对照

| 程序 | esa exe stdout | BEAM stdout | 结论 |
|---|---|---|---|
| x_fib20 | `6765` | `6765` | 一致 |
| x_sum100k | —（无 exe） | `5000050000` | 不可比（esa 未覆盖） |
| x_nested | — | `120000` | 不可比（esa 未覆盖） |
| x_bubble | — | `3299003` | 不可比（esa 未覆盖） |
| x_strcat | — | `2000` / `95000` | 不可比（esa 未覆盖） |
| x_wordfreq | — | `8` / `20` | 不可比（esa 未覆盖） |

**stdout 不一致：无。**唯一两边都跑出的 x_fib20 输出一致（6765）；其余 5 个因 esa 侧未覆盖没有可比输出——不是不一致，是缺口，见下节。原生 6 个输出全部与题面期望值一致（另经独立验算：bubble 3299003、nested 120000、strcat 2000/95000 均复核无误）。

## esa 侧未覆盖：5/6（拒码与根因）

发射 1/6 通过。5 个拒因全部是翻译器 4012（loud refusal，非静默错译），均已逐个复现：

| 程序 | 拒码与原文 | 根因（实测定位） |
|---|---|---|
| x_sum100k | 4012 `cannot render type Unknown` | 累加器型递归：基子句 `sum_to(0, Acc) -> Acc` 直接返回裸参数 Acc，翻译器无字面量可定其类型，返回类型 Unknown，无法渲染。 |
| x_nested | 4012 `cannot render type Unknown` | 同上：`inner(_I, 200, Acc) -> Acc` 裸参数作基子句返回值。 |
| x_strcat | 4012 `cannot render type Unknown` | 同上：`build(0, Acc) -> Acc`；Acc 是 list，但元素类型无从推断（`[]` 不定型）。 |
| x_bubble | 4012 `list tail as value not supported in struct lowering` | `pass/1` 把递归结果 cons 成 list 尾：`[B \| pass([A \| T])]`，struct lowering 不支持以 list 尾作值。 |
| x_wordfreq | 4012 `struct fn add_all/2 must have arity 1` | 返回 list 的辅助函数 `add_all/2` 被当作 struct fn，要求 arity 1，arity 2 拒。 |

佐证：全仓 exam 考试例无一使用 `f(..., Acc) -> Acc` 裸参数基子句形（grep 零命中）；仓内求和走 `lists:sum` / 列表推导 / 内建（fun_lists、comp_sum、list_param_sum 等）。即累加器递归是当前子集的已知空白，不是这 6 个程序写错。**程序按题面原样保留，未降难度改形；是否改形等 muse 裁定。**

## 计时解读（只就测到的说）

- x_fib20 发射 1054 ms：本次会话首次发射，冷启动 + 机器有载（跑前负载 4.37/5.59/5.98），单次口径如实记，不复测；其余 5 个发射毫秒是**拒出时间**（lowering 阶段退出），不是发射耗时，不可与通过项比。
- erlc 每例约 300 ms（296–314），与 BENCH-esa 一致，约 294 ms 是 Erlang VM 启动地板。
- BEAM 每例约 1180–1197 ms，与 BENCH-esa 一致，约 1186 ms 是 VM 启动+停机地板。
- exe 9 ms（x_fib20），原生二进制约 6 ms 地板；build-exe 3051 ms（与 BENCH-esa 中位数 3195 ms 同量级）。
- 跨端倍数：5/6 未覆盖，**倍数无从算**；仅 x_fib20 一例可比（exe 9 ms vs BEAM 1184 ms，约 132 倍，启动开销主导），不推广为整组结论。BENCH-esa 48 例口径的中位数对比（编译 53 倍、运行 153 倍）仍为准。

## 噪声说明

- 单次计时、无预热；测量窗口仅 13 秒，负载 4.37→3.85，swap 3795/4095 MB 未满但偏高；结果为该窗口实测，不宜外推为稳定均值。
- 首次全量曾因 `erl` 读走循环管道 stdin 只跑完 1 例即结束的坑在 BENCH-esa 已修（各子命令加 `< /dev/null`），本次脚本沿用该修法，全量 6 例一次跑完。
- a_temp 的 build-exe 已知底座缺陷与本任务无关（本任务无 a_temp；x_fib20 的 build-exe 一次通过）。

## 结论

- esa 侧：6 个程序仅 x_fib20 全程跑通（发射 1054 ms、build-exe 3051 ms、exe 9 ms、stdout 6765 与 BEAM 一致）；其余 5 个在发射步被 4012  loud 拒，未覆盖。
- 原生侧：6/6 全程跑通，输出全部符合题面期望。
- **stdout 不一致：无**（可比的 1 例一致；5 例因未覆盖不可比）。
- 待 muse 裁定：5 个程序是改形进子集（如累加器改 `lists:sum` / 推导式，需 muse 定改形口径），还是记为已知缺口留待后续 gate；裁定后回 G10。
