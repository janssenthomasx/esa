# RESULT — 门 1 第一件：Rust 版 eta + 对拍全等

- 时间：2026-11-30 15:35 CST
- 任务：中继 #24052（门 1 翻译器本体）+ #24287（简称 eta）+ #24289（改 Rust 实现）+ #24293（Cargo workspace + 多 crate + 每文件 ≤700 行）
- 场地：/media/vdb/erlsa（git，无远程），Rust workspace 在 eta/

## 总判

**门 1 第一件通过：Rust 版 eta 已完成，8 例对拍与 Python 版逐字节一致，14 负例全按码拒绝。**

## 交付物

- `/media/vdb/erlsa/eta/` — Cargo workspace，7 个 crate：eta-ast、eta-lexer、eta-parser、eta-eval、eta-emit、eta-cli（eta 二进制）、eta-runner（eta-check 二进制）。
- 对拍基线：`/media/vdb/erlsa/eta/py-baseline/<name>.sla`（8 个文件，由冻结的 Python 翻译器重新生成；与原 `exam/<case>/gen/main.sla` 逐字节一致，验证 Python 确定性；探针 3 例各有独立基线文件，原 gen 目录三例共用一个 main.sla 会互相覆盖）。
- 考试运行器：`eta-check exam [case...]`、`eta-check neg [case...]`（对拍 + `sa sla test` + `sa build-exe` + 金样 cmp + 负例按码）。
- workspace 结构、各 crate 职责、各文件行数：见 PROGRESS.md「门 1 第一件完成」一节。总计 9074 行；最大源文件 fnlower.rs 674 行，全部 ≤700 行。

## 对拍证据（2026-11-30 15:33 CST，eta-check，25027）

| 例 | Rust .sla vs Python 基线 | sa sla test | build-exe 输出 vs 原生金样 |
| --- | --- | --- | --- |
| a_temp | 逐字节一致 | 通过 | G1 f64 归一化后一致 |
| b_actor | 逐字节一致 | 通过 | 逐字节一致 |
| c_bits | 逐字节一致 | 通过 | G4 binary 归一化后一致 |
| binary2 | 逐字节一致 | 通过 | 逐字节一致 |
| error_map | 逐字节一致 | 通过 | 逐字节一致 |
| guard | 逐字节一致 | 通过 | 逐字节一致 |
| list_ops | 逐字节一致 | 通过 | 逐字节一致 |
| match_depth | 逐字节一致 | 通过 | 逐字节一致 |

结论：**8/8 通过**。工具链：`sa` 在 /media/vdb/r3base-008e66ff/zig-out/bin/sa，于 /content/lxxii-fix/sa_plugin_sla 下运行，SA_PLUGIN_DEV=1，zig 在 PATH（/tools/zig）；`cargo build --offline` 零警告（rustc 1.75.0）。

## 负例证据（2026-11-30 15:33 CST，eta-check neg）

14 例全部按 `neg/EXPECTED.md` 的登记码拒绝：neg_map 4001、neg_record 4002、neg_guard 4003、neg_binseg 4004、neg_comp2 4005、neg_try 4006、neg_fun 4007、neg_if 4008、neg_throw 4009、neg_remote 4010、neg_untypable 4011、neg_macro 4012、neg_dynprint 4013、**neg_pattern 4014**。结论：**14/14 按码拒绝**。

### 与 Python 参照的一处偏差（已明示）

neg_pattern（case 元组模式 `{a, Y}`）：Python 版报 ERLSA-4012「cannot render type (tupleval, [atom, i64])」——因为 Python 在渲染函数签名时先撞上 `sla_type(TupleVal)`，还没走到 `_case_clause` 的 4014。这是 Python 版冻结时已登记的已知局限（PROGRESS.md 14:36 一节）。Rust 版按 EXPECTED.md 的登记码实现 4014：`lower_fn` 在渲染签名前先扫描全部 case 模式，元组/列表/二进制模式按 4014 拒绝。偏差仅此一处，其余 13 例拒绝码与 Python 完全一致。

## 修复的两处行为偏差（对照 Python 源码逐行核对后修正）

1. b_actor 的 SEQ-SIM 注释与调用：`spawn_map` 的值才是 server 函数名（pong_loop），之前误取了键（pid 变量名 Pong），生成了 `Pong_round()`；已修正为 `pong_loop_round()`，与 Python 一致。
2. neg_pattern 的 4014（见上节）。

## 700 行硬上限执行

拆分前 eta-emit 的 expr.rs 1832 行、fnlower.rs 1707 行、print.rs 1017 行超标，已按函数边界拆成 12 个模块文件（expr/call/bind/forms、fnlower/case/structfn/listrec/binfn/actor、print/maintest，另有 lib/layout/writer），拆分后最大文件 fnlower.rs 674 行，全部 ≤700 行；拆分后重跑对拍 8+14 全部通过，行为未变。

## 对拍基线口径（重申）

已提交的 `exam/<case>/main.sla` 是门 0 手工直译（提交 7007cdb），与翻译器输出不同是必然的，保留作门 0 历史产物，不删、不改、不当参照。对拍基线以 Python 翻译器实际输出为准（`eta/py-baseline/`），见 PROGRESS.md 14:47 一节。

## 下一步

按 #24059 队列，下一件：考试集第二批（records 与 maps、try/catch 错误映射、字符串与列表内建函数面，每例带原生金样）；再下一件：G4 最小复现语料进 g4/。
