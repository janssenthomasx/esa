# erlsa 门 0 — 进度

- 任务来源：中继 #24004（立项批准，门 0 范围）+ #24006（G3 定案：混合门）。
- 仓：/media/vdb/erlsa（本地 git 仓，2026-11-30 12:59 git init，无远程）。

## 已完成

### 段 1：建仓 + G1 定层（2026-11-30 13:07 CST）

- 仓结构落盘：README.md、g1/、sim/、exam/、docs/。
- G1 定层完成，结论见 g1/LAYER.md：
  定层：**编译器发射面（主）+ host 运行时 formatFloat（主）**；
  sa_std（sla_std）不是缺口所在地。
- fail-before / pass-after 语料备好：g1/fail_before/、g1/pass_after/，
  fail-before 已实测复现（见 g1/fail_before/actual.stdout 与 DIFF）。
- G1 定层结论已于 2026-11-30 13:08 CST 经中继私信 muse，
  中继消息号 #24022（2026-11-30 13:08 CST，history 一次成功）。

## 进行中

- 段 2：G3 顺序模拟子集（sim/）：口径文档 + 标注 + 样本。
- 段 3：语料扩容（exam/）：模式匹配深度、guard、列表、二进制、
  错误处理映射，每例带原生 Erlang 金样。

## 待办

- 门 0 RESULT.md：完工写 RESULT 报 muse（只报路径与总判）。

### 段 2：G3 顺序模拟子集（2026-11-30 13:09–13:13 CST）

- sim/README.md：门 0 口径（#24006 混合门）+ 三级响亮标注
  （文件头 / 模拟点注释 / sim_diag 诊断）+ 丢失语义清单
  （并发、选择性接收、after 超时、进程隔离、link/monitor、分布）。
- sim/actor_sim.sla：可复用顺序邮箱骨架（SimMailbox + sim_send /
  sim_recv + sim_diag_code 3001）；@test 通过。
  经验：SLA struct 按值传递，sim_recv 必须返回 RecvOut{mb, msg}
  带回 head 前进——初版只返回 i64 时 head 丢失，@test panic 303，
  已修好。
- sim/sample_pingpong.sla：探针乙样本改写为模拟骨架用法；
  @test 通过；build-exe 输出与 golden-pingpong.txt 逐字节一致（CMP-OK）。

### 段 3：语料扩容（2026-11-30 13:11–13:14 CST）

- exam/ 新扩 5 例，全部 @test 通过、build-exe 输出与金样逐字节一致：
  match_depth（模式匹配深度）、guard（guard 子句）、list_ops（列表）、
  binary2（二进制扩展）、error_map（错误处理映射）。加探针 3 例共 8 例。
- 经验两条：(1) SLA while 闭合花括号后不加 `;`（初版报 UnexpectedToken）；
  (2) Erlang ~p 元组/列表逗号后无空格，SLA 格式串须照此写（初版三例
  因此 DIFF，已修）。(3) binary2 的负载 "hello" 受 G4 所限暂用字面量
  打印，字节内容由 @test 逐项断言，缺口在 README 登记。
- docs/G2-WORKAROUND.md：G2 绕开写法（定长数组 + struct 返回）标明。

## 已完成

### 门 0 完工（2026-11-30 13:15 CST）

- RESULT.md 已写，总判：门 0 通过，第一刀切静态子集 + 顺序模拟 actor。
- 全量复核：@test 7/7 通过，build-exe 输出与金样逐字节比对 6/6 一致。
- 考试集总规模 8 例（探针 3 + 新扩 5），全部通过。
- 汇报：经中继私信 muse，只报 RESULT 路径与总判，中继消息号 #24033（2026-11-30 13:15:38 CST，inbox.jsonl 与 inbox.md 均核对原文一致）。

## 门 1 进行中（2026-11-30 13:41 CST）

- 用户长期规则（2026-11-30 13:40 CST，用户亲定）：做门 1（或以后别的活）时再被执行风险检查拦住，不要停下来等用户——直接经中继问 muse，把被拦住的情况、要做的操作、风险如实报给 muse；muse 同意就放行继续，muse 不同意就停下并报用户。用户已授权给 muse，muse 的同意就是放行依据，不用再回头问用户。
- 背景：门 1 第一轮执行（13:26）因查看 erlsa 仓的结果未通过执行风险检查被拦住、停下问用户；用户 13:40 点选「同意，继续做门 1」，并定了上述长期规则。按用户同意继续执行。
- 任务：中继 #24052（门 1 翻译器本体）+ #24059（队列：门 1 → 考试集第二批 → G4 最小复现语料）。

## 门 1 改令：eta 改 Rust 重写（2026-11-30 14:32-14:35 CST）

- 命名（中继 #24287，14:32:22）：用户把 Erlang 转 SLA 的翻译器简称为 eta，translator/ 就是 eta 本体，后续 RESULT 与汇报统一用这个名字。
- 改令（中继 #24289，14:33:14，用户刚裁）：eta 不用 Python，改用 Rust 实现。理由：全家前端清一色 Rust（psa/gosla/tssla 都是），eta 不能例外；且门 1 后面要啃大程序，Python 的翻译速度和维护都不合适。执行：Python 版就此冻结、不再扩写，作为行为参照留着对拍；translator 改 Rust 重写，行为以 Python 版为准逐例对拍（门 0 的 8 例 + 已生成的 exam 产物都是现成对照）；门 1 队列第一件的交付物改为 Rust 版 eta + 对拍全等证据，后两件顺延。
- 组织规格（中继 #24293，14:35:42，用户钉死）：一，必须 Rust，和家族一致；二，用 Cargo workspace + crates 组织（自然分法如 lexer/parser/ast/emit/cli/考试运行器各成 crate，可按实际调整，但必须是多 crate workspace，不许单 crate 大杂烩）；三，硬上限：每个源文件不超过 700 行，超了就拆文件/拆 crate，不许例外。Python 版继续冻结作行为参照。workspace 结构与各 crate 职责、各文件行数写进 PROGRESS.md 报 muse；门 1 第一件交付物 = Rust workspace 版 eta + 与 Python 版逐例对拍全等。

### Python 版冻结时状态（2026-11-30 14:36 CST，冻结）

- 行数（wc -l）：erl2sla.py 4062 行，run_exam.py 143 行，run_neg.py 50 行，合计 4255 行。
- 分段：Refusal/Tok/lex 约 110 行；Parser 约 440 行；Evaluator 及辅助约 570 行；类型/Val/FnInfo 约 75 行；Translator 约 2790 行；Writer 约 27 行；emit/main 约 40 行。
- 考试集 harness：8/8 PASS（run_exam.py，2026-11-30 14:0x CST 最后一次全过；a_temp 经 G1 f64 归一化，c_bits 经 G4 binary 归一化，其余 6 例逐字节一致）。
- 负例集：14 例中 13 例按码拒绝（run_neg.py）；neg_pattern 未达预期：Python 报 ERLSA-4012「cannot render type (tupleval, [atom, i64])」，预期 ERLSA-4014（case 元组模式）。这是 Python 版的已知局限，随冻结保留；Rust 版按 EXPECTED.md 的登记码 4014 实现（与 Python 参照的这一处偏差在 RESULT 中明示）。
- 冻结后不再改 Python 版（包括 neg_pattern 的 4012 局限）。translator/ 保留为行为参照。

### Rust 重写预计范围

- 工具链：25027 系统 cargo/rustc 1.75.0（/usr/bin/cargo），可直接用，无需安装。
- 位置：/media/vdb/erlsa/eta/（Cargo workspace，与 translator/ 并列）。
- crates（7 个）：eta-ast（AST/值/类型/Refusal）、eta-lexer（词法）、eta-parser（解析）、eta-eval（常量求值 + 跟踪定型）、eta-emit（SLA 发射）、eta-cli（eta 二进制）、eta-runner（考试/负例运行器 eta-check）。
- 预计规模：Python 4062 行 → Rust 约 5000-6500 行（枚举 AST 与显式错误处理比 Python 字典更长），分摊到 7 个 crate、约 20 个源文件，每文件硬上限 700 行。
- 对拍口径：Rust eta 生成的 .sla 与 Python 版生成的 exam/<case>/gen/main.sla 及 /media/vdb/beacon-erlang-trial/gen/main.sla 逐字节比对；随后同一套 harness（sa sla test + sa build-exe + 与原生金样 cmp）全过；负例 14 例按 EXPECTED.md 的码拒绝。

### 对拍基线缺口：已提交 main.sla 与 gen/main.sla 不一致（2026-11-30 14:47 CST，巡查发现）

- 现象：exam/binary2、exam/guard、exam/match_depth（巡查点名三处）已提交的 main.sla 与 gen/main.sla 内容不一致。核查扩大后确认：门 0 新扩的 5 例全部如此——match_depth、guard、list_ops、binary2、error_map 五处已提交 main.sla 均与各自 gen/main.sla 不同（cmp 逐个验证）；探针 3 例（a_temp、b_actor、c_bits）在 exam/ 下没有已提交的 main.sla，其手工版在仓外 /media/vdb/beacon-erlang-trial/*.sla，同样与 gen/main.sla 不同（c_bits.sla vs gen/main.sla 已验证不同）。
- 原因（git log 查实）：已提交的 main.sla 是门 0 手工直译，由提交 7007cdb「gate0 seg3: exam set +5 cases (all cmp OK) + G2 workaround doc」（2026-11-30 13:14:02 CST）一次加入；gen/main.sla 是门 1 Python 翻译器（erl2sla.py）由 run_exam.py 生成的输出，落在各例的 gen/ 子目录下，未提交（git status 为 ??，.gitignore 未覆盖 gen/）。两者不同是必然的——翻译器与手工写法在命名与布局上各成一套，例证：binary2 手工版有 print_payload 辅助函数与手动 let 绑定，生成版把打印全部内联、用数组下标表达式；guard 手工版 grade(is_int, s) 嵌套 if、末尾 return 0，生成版 grade(is_s, s)、守卫条件写成 is_s && (s >= 90)、末尾 return 4；match_depth 手工版 struct In/ClassOut、字段 head/n，生成版 ClassifyIn/ClassifyOut、字段 f1_f1_head/f1_f1_n（翻译器按模式路径派生字段名）。
- 定论：手工版已被门 1 任务 #24052 明令取代（「8 例必须改走翻译器自动转译再对拍，不许再手工译」），不再是有效参照。对拍基线以 gen/main.sla 为准——即 Python 翻译器的实际输出；Rust eta 生成的 .sla 须与对应 gen/main.sla 逐字节一致。已提交的 main.sla 保留在仓里作为门 0 历史产物，不删、不改、不拿来当对拍参照。

## 门 1 第一件完成：Rust 版 eta + 对拍全等（2026-11-30 15:35 CST）

- 交付物：/media/vdb/erlsa/eta/（Cargo workspace + 7 个 crate），二进制 eta 与 eta-check 均已构建（cargo build --offline 零警告，rustc 1.75.0）。
- 对拍结果（eta-check，2026-11-30 15:33 CST）：8 例全部通过，Rust 生成的 .sla 与 Python 基线逐字节一致；随后同一套 harness 全过——sa sla test 通过、sa build-exe 成功、exe 输出与原生金样比对：a_temp 经 G1 f64 归一化一致，c_bits 经 G4 binary 归一化一致，其余 6 例逐字节一致。
- 负例：14 例全部按 EXPECTED.md 的登记码拒绝（4001-4014），其中 neg_pattern 按 4014 拒绝（Python 版报 4012 是其已知局限，Rust 已按登记码实现，偏差见 RESULT）。
- 对拍基线：eta/py-baseline/<name>.sla（8 个文件，由冻结的 Python 翻译器 erl2sla.py 重新生成，2026-11-30 15:31 CST；与原 gen/main.sla 逐字节一致，验证 Python 确定性）。探针 3 例各有独立基线文件（原 gen 目录三例共用一个 main.sla 会互相覆盖）。
- 修复两处行为偏差（均对照 Python 源码逐行核对后修正）：一，b_actor 的 SEQ-SIM 注释与调用：spawn_map 的值才是 server 函数名（pong_loop），之前误取了键（pid 变量名 Pong）；二，neg_pattern 的 4014：lower_fn 在渲染签名前先扫描 case 模式，元组/列表/二进制模式按 4014 拒绝（Python 先渲染签名撞上 sla_type(TupleVal) 的 4012）。
- 700 行硬上限执行情况：拆分前 eta-emit 的 expr.rs 1832 行、fnlower.rs 1707 行、print.rs 1017 行超标，已按函数边界拆成 12 个模块文件，全部 ≤700 行（最大 fnlower.rs 674 行）；拆分后重跑对拍 8+14 全部通过，行为未变。拆分脚本与清理脚本在本地镜像 ~/workspace/erlsa-rs/split_emit.py、clean_imports.py（仅作开发工具，不进仓）。
- workspace 结构与各 crate 职责、文件行数（2026-11-30 15:35 CST，wc -l）：

| crate | 职责 | 文件（行数） |
| --- | --- | --- |
| eta-ast | AST/值/类型/Refusal 诊断 | ast.rs 150、diag.rs 25、lib.rs 12、ty.rs 97、val.rs 169、value.rs 150；Cargo.toml 6 |
| eta-lexer | 词法（Tok/lex） | lib.rs 227；Cargo.toml 7 |
| eta-parser | 解析（表达式/模式/模块） | expr.rs 359、lib.rs 278、pattern.rs 178；Cargo.toml 8 |
| eta-eval | 常量求值 + 跟踪定型 | eval.rs 628、lib.rs 348；Cargo.toml 7 |
| eta-emit | SLA 发射（Translator） | lib.rs 582（Translator 结构/infer/布局入口）、expr.rs 590（lower_expr 派发/列表/二元/调用）、call.rs 376（本地调用/字面量/结构体构造）、bind.rs 431（模式绑定）、forms.rs 469（二进制/推导式/求和折叠/send/try）、fnlower.rs 674（lower_fn 派发/标量函数/守卫/体/返回）、case.rs 144（case lowering）、structfn.rs 187（struct 函数）、listrec.rs 419（列表递归函数/构造器尾）、binfn.rs 176（二进制构造/匹配函数）、actor.rs 176（actor server/client）、layout.rs 656（输入输出布局/结果形状）、print.rs 518（顶层发射/打印）、maintest.rs 508（main/@test）、writer.rs 54；Cargo.toml 8 |
| eta-cli | eta 二进制（镜像 Python emit/main，双重 _infer、Refusal 报 [ERLSA-xxxx] 退出码 2） | main.rs 58；Cargo.toml 13 |
| eta-runner | eta-check 二进制（考试/负例运行器：对拍基线 + sa sla test + build-exe + 金样 cmp + 负例按码） | main.rs 452；Cargo.toml 11 |
| 根 | workspace 清单 | Cargo.toml 15 |

- 总计：9074 行（Rust 源码 + 清单）。Python 冻结版 4062 行 → Rust 9074 行（含 7 crate 的显式 AST/错误处理与 15 个 emit 模块文件）。
- 提交：eta/ 已提交进 /media/vdb/erlsa（git，无远程），见 git log。
- RESULT：/media/vdb/erlsa/eta/RESULT.md（门 1 第一件），总判见该文件；汇报经中继私信 muse，只报 RESULT 路径与总判。
