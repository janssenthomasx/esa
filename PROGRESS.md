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

## 门 1 改令：esa 改 Rust 重写（2026-11-30 14:32-14:35 CST）

- 命名（中继 #24287，14:32:22）：用户把 Erlang 转 SLA 的翻译器简称为 esa，translator/ 就是 esa 本体，后续 RESULT 与汇报统一用这个名字。
- 改令（中继 #24289，14:33:14，用户刚裁）：esa 不用 Python，改用 Rust 实现。理由：全家前端清一色 Rust（psa/gosla/tssla 都是），esa 不能例外；且门 1 后面要啃大程序，Python 的翻译速度和维护都不合适。执行：Python 版就此冻结、不再扩写，作为行为参照留着对拍；translator 改 Rust 重写，行为以 Python 版为准逐例对拍（门 0 的 8 例 + 已生成的 exam 产物都是现成对照）；门 1 队列第一件的交付物改为 Rust 版 esa + 对拍全等证据，后两件顺延。
- 组织规格（中继 #24293，14:35:42，用户钉死）：一，必须 Rust，和家族一致；二，用 Cargo workspace + crates 组织（自然分法如 lexer/parser/ast/emit/cli/考试运行器各成 crate，可按实际调整，但必须是多 crate workspace，不许单 crate 大杂烩）；三，硬上限：每个源文件不超过 700 行，超了就拆文件/拆 crate，不许例外。Python 版继续冻结作行为参照。workspace 结构与各 crate 职责、各文件行数写进 PROGRESS.md 报 muse；门 1 第一件交付物 = Rust workspace 版 esa + 与 Python 版逐例对拍全等。

### Python 版冻结时状态（2026-11-30 14:36 CST，冻结）

- 行数（wc -l）：erl2sla.py 4062 行，run_exam.py 143 行，run_neg.py 50 行，合计 4255 行。
- 分段：Refusal/Tok/lex 约 110 行；Parser 约 440 行；Evaluator 及辅助约 570 行；类型/Val/FnInfo 约 75 行；Translator 约 2790 行；Writer 约 27 行；emit/main 约 40 行。
- 考试集 harness：8/8 PASS（run_exam.py，2026-11-30 14:0x CST 最后一次全过；a_temp 经 G1 f64 归一化，c_bits 经 G4 binary 归一化，其余 6 例逐字节一致）。
- 负例集：14 例中 13 例按码拒绝（run_neg.py）；neg_pattern 未达预期：Python 报 ERLSA-4012「cannot render type (tupleval, [atom, i64])」，预期 ERLSA-4014（case 元组模式）。这是 Python 版的已知局限，随冻结保留；Rust 版按 EXPECTED.md 的登记码 4014 实现（与 Python 参照的这一处偏差在 RESULT 中明示）。
- 冻结后不再改 Python 版（包括 neg_pattern 的 4012 局限）。translator/ 保留为行为参照。

### Rust 重写预计范围

- 工具链：25027 系统 cargo/rustc 1.75.0（/usr/bin/cargo），可直接用，无需安装。
- 位置：/media/vdb/erlsa/esa/（Cargo workspace，与 translator/ 并列）。
- crates（7 个）：esa-ast（AST/值/类型/Refusal）、esa-lexer（词法）、esa-parser（解析）、esa-eval（常量求值 + 跟踪定型）、esa-emit（SLA 发射）、esa-cli（esa 二进制）、esa-runner（考试/负例运行器 esa-check）。
- 预计规模：Python 4062 行 → Rust 约 5000-6500 行（枚举 AST 与显式错误处理比 Python 字典更长），分摊到 7 个 crate、约 20 个源文件，每文件硬上限 700 行。
- 对拍口径：Rust esa 生成的 .sla 与 Python 版生成的 exam/<case>/gen/main.sla 及 /media/vdb/beacon-erlang-trial/gen/main.sla 逐字节比对；随后同一套 harness（sa sla test + sa build-exe + 与原生金样 cmp）全过；负例 14 例按 EXPECTED.md 的码拒绝。

### 对拍基线缺口：已提交 main.sla 与 gen/main.sla 不一致（2026-11-30 14:47 CST，巡查发现）

- 现象：exam/binary2、exam/guard、exam/match_depth（巡查点名三处）已提交的 main.sla 与 gen/main.sla 内容不一致。核查扩大后确认：门 0 新扩的 5 例全部如此——match_depth、guard、list_ops、binary2、error_map 五处已提交 main.sla 均与各自 gen/main.sla 不同（cmp 逐个验证）；探针 3 例（a_temp、b_actor、c_bits）在 exam/ 下没有已提交的 main.sla，其手工版在仓外 /media/vdb/beacon-erlang-trial/*.sla，同样与 gen/main.sla 不同（c_bits.sla vs gen/main.sla 已验证不同）。
- 原因（git log 查实）：已提交的 main.sla 是门 0 手工直译，由提交 7007cdb「gate0 seg3: exam set +5 cases (all cmp OK) + G2 workaround doc」（2026-11-30 13:14:02 CST）一次加入；gen/main.sla 是门 1 Python 翻译器（erl2sla.py）由 run_exam.py 生成的输出，落在各例的 gen/ 子目录下，未提交（git status 为 ??，.gitignore 未覆盖 gen/）。两者不同是必然的——翻译器与手工写法在命名与布局上各成一套，例证：binary2 手工版有 print_payload 辅助函数与手动 let 绑定，生成版把打印全部内联、用数组下标表达式；guard 手工版 grade(is_int, s) 嵌套 if、末尾 return 0，生成版 grade(is_s, s)、守卫条件写成 is_s && (s >= 90)、末尾 return 4；match_depth 手工版 struct In/ClassOut、字段 head/n，生成版 ClassifyIn/ClassifyOut、字段 f1_f1_head/f1_f1_n（翻译器按模式路径派生字段名）。
- 定论：手工版已被门 1 任务 #24052 明令取代（「8 例必须改走翻译器自动转译再对拍，不许再手工译」），不再是有效参照。对拍基线以 gen/main.sla 为准——即 Python 翻译器的实际输出；Rust esa 生成的 .sla 须与对应 gen/main.sla 逐字节一致。已提交的 main.sla 保留在仓里作为门 0 历史产物，不删、不改、不拿来当对拍参照。

## 门 1 第一件完成：Rust 版 esa + 对拍全等（2026-11-30 15:35 CST）

- 交付物：/media/vdb/erlsa/esa/（Cargo workspace + 7 个 crate），二进制 esa 与 esa-check 均已构建（cargo build --offline 零警告，rustc 1.75.0）。
- 对拍结果（esa-check，2026-11-30 15:33 CST）：8 例全部通过，Rust 生成的 .sla 与 Python 基线逐字节一致；随后同一套 harness 全过——sa sla test 通过、sa build-exe 成功、exe 输出与原生金样比对：a_temp 经 G1 f64 归一化一致，c_bits 经 G4 binary 归一化一致，其余 6 例逐字节一致。
- 负例：14 例全部按 EXPECTED.md 的登记码拒绝（4001-4014），其中 neg_pattern 按 4014 拒绝（Python 版报 4012 是其已知局限，Rust 已按登记码实现，偏差见 RESULT）。
- 对拍基线：esa/py-baseline/<name>.sla（8 个文件，由冻结的 Python 翻译器 erl2sla.py 重新生成，2026-11-30 15:31 CST；与原 gen/main.sla 逐字节一致，验证 Python 确定性）。探针 3 例各有独立基线文件（原 gen 目录三例共用一个 main.sla 会互相覆盖）。
- 修复两处行为偏差（均对照 Python 源码逐行核对后修正）：一，b_actor 的 SEQ-SIM 注释与调用：spawn_map 的值才是 server 函数名（pong_loop），之前误取了键（pid 变量名 Pong）；二，neg_pattern 的 4014：lower_fn 在渲染签名前先扫描 case 模式，元组/列表/二进制模式按 4014 拒绝（Python 先渲染签名撞上 sla_type(TupleVal) 的 4012）。
- 700 行硬上限执行情况：拆分前 esa-emit 的 expr.rs 1832 行、fnlower.rs 1707 行、print.rs 1017 行超标，已按函数边界拆成 12 个模块文件，全部 ≤700 行（最大 fnlower.rs 674 行）；拆分后重跑对拍 8+14 全部通过，行为未变。拆分脚本与清理脚本在本地镜像 ~/workspace/erlsa-rs/split_emit.py、clean_imports.py（仅作开发工具，不进仓）。
- workspace 结构与各 crate 职责、文件行数（2026-11-30 15:35 CST，wc -l）：

| crate | 职责 | 文件（行数） |
| --- | --- | --- |
| esa-ast | AST/值/类型/Refusal 诊断 | ast.rs 150、diag.rs 25、lib.rs 12、ty.rs 97、val.rs 169、value.rs 150；Cargo.toml 6 |
| esa-lexer | 词法（Tok/lex） | lib.rs 227；Cargo.toml 7 |
| esa-parser | 解析（表达式/模式/模块） | expr.rs 359、lib.rs 278、pattern.rs 178；Cargo.toml 8 |
| esa-eval | 常量求值 + 跟踪定型 | eval.rs 628、lib.rs 348；Cargo.toml 7 |
| esa-emit | SLA 发射（Translator） | lib.rs 582（Translator 结构/infer/布局入口）、expr.rs 590（lower_expr 派发/列表/二元/调用）、call.rs 376（本地调用/字面量/结构体构造）、bind.rs 431（模式绑定）、forms.rs 469（二进制/推导式/求和折叠/send/try）、fnlower.rs 674（lower_fn 派发/标量函数/守卫/体/返回）、case.rs 144（case lowering）、structfn.rs 187（struct 函数）、listrec.rs 419（列表递归函数/构造器尾）、binfn.rs 176（二进制构造/匹配函数）、actor.rs 176（actor server/client）、layout.rs 656（输入输出布局/结果形状）、print.rs 518（顶层发射/打印）、maintest.rs 508（main/@test）、writer.rs 54；Cargo.toml 8 |
| esa-cli | esa 二进制（镜像 Python emit/main，双重 _infer、Refusal 报 [ERLSA-xxxx] 退出码 2） | main.rs 58；Cargo.toml 13 |
| esa-runner | esa-check 二进制（考试/负例运行器：对拍基线 + sa sla test + build-exe + 金样 cmp + 负例按码） | main.rs 452；Cargo.toml 11 |
| 根 | workspace 清单 | Cargo.toml 15 |

- 总计：9074 行（Rust 源码 + 清单）。Python 冻结版 4062 行 → Rust 9074 行（含 7 crate 的显式 AST/错误处理与 15 个 emit 模块文件）。
- 提交：esa/ 已提交进 /media/vdb/erlsa（git，无远程），见 git log。
- RESULT：/media/vdb/erlsa/esa/RESULT.md（门 1 第一件），总判见该文件；汇报经中继私信 muse，只报 RESULT 路径与总判。

## 门 1 第二件进行中：考试集第二批（2026-11-30 15:45 CST）

- 任务：中继 #24059 队列第二件——扩考试集第二批：records 与 maps、try/catch 错误映射、字符串与列表内建函数面，每例带原生金样；先落 PROGRESS 再逐例推进；完工写 RESULT 报 muse。
- 设计依据（先查翻译器实际支持面，再定用例，不硬凑）：
  - 翻译器支持的内建：is_integer/is_float/is_atom/is_list/is_tuple/is_binary、length/1、byte_size/1、binary_to_list/1、lists:sum/1、lists:foldl/3。string:*、lists:map/filter/reverse/member、hd/tl 均不支持。
  - records/maps 一律拒绝：解析器见 `#` 即拒——`#{` → 4001，`#person{...}` 构造与 `#person.name` 字段访问 → 4002。`maps:get/2`、`string:len/1` 走远程调用 → 4010。
  - error_map 已覆盖：字面除数 try（1 div 0）+ {ok,_}/{error,_} 元组 + case 查表。list_ops 已覆盖：字面列表上的推导/lists:sum/lists:foldl/length。
- 第二批 6 例（3 正例 + 3 负例）：
  - 正例 exam/try2：try/catch 参数除数——div_try(A, B) 带运行时零/非零两条路径（error_map 只有字面除数，静态可知；本例测运行时 `if bv != 0` 路径）。
  - 正例 exam/list_bif：递归构造的列表上用 length/lists:sum/lists:foldl（list_ops 只用字面列表；本例组合 listrec 递归构造 + 内建函数）。
  - 正例 exam/str_bif：字符串作字符列表——length("Hello")、lists:sum("ABC")、推导式大小写转换（string:* 本身不在子集内，本例测字符串经列表内建函数面的可译部分）。
  - 负例 neg/neg_record_field → 4002：record 字段访问 `P#person.name`（neg_record 只覆盖了 `#person{...}` 构造）。
  - 负例 neg/neg_map_get → 4010：maps:get/2 远程调用（neg_map 只覆盖了 `#{...}` 字面量）。
  - 负例 neg/neg_string → 4010：string:len/1 远程调用（字符串内建函数面在子集外的登记）。
  - 每例带原生金样：正例 golden.txt 由 erlc/erl 生成并参与 cmp；负例的 golden.txt 同样由 erlc/erl 生成，记录 Erlang 自身行为（即翻译器拒绝所够不到的行为），存 neg/<name>.golden.txt，EXPECTED.md 注明。
- 口径：正例须 Rust esa 生成 .sla 与 Python 基线逐字节一致 + harness 全过；负例须按 EXPECTED.md 的码拒绝。Python 翻译器与 run_exam.py/run_neg.py 保持冻结不动；新例的 Python 基线直接调 erl2sla.py 生成，Rust 侧把新例加进 esa-check 的 CASES/负例表。

### 门 1 第二件完成：考试集第二批（2026-11-30 15:57 CST）

- 规模：考试集 8 例 → 11 例（+ try2、list_bif、str_bif）；负例集 14 例 → 17 例（+ neg_record_field、neg_map_get、neg_string）。
- 正例结果（esa-check exam 全量复跑，2026-11-30 15:57 CST 前完成）：11/11 通过，Rust .sla 与 Python 基线逐字节一致，sa sla test 通过，build-exe 输出与原生金样逐字节一致（try2、list_bif、str_bif 均无归一化）。
- 负例结果（esa-check neg）：17/17 按 EXPECTED.md 拒绝。
- 逐例：
  - try2：div_try(A, B) 参数除数，运行时零/非零两条路径；金样 3、0、3。Python 与 Rust 均一次通过。
  - list_bif：首例覆盖 listrec 递归构造（double，[] 基例须在第 1 子句——子句顺序反了会被定为 struct 而报 4012，已修正）；再测 length/lists:foldl 作用在推导式结果上；金样 [2,4,6,8,10]、3、2。设计教训：listrec 调用的返回值是 out struct（vals+n），不是 list，所以 length/lists:sum 不能直接作用在其结果上（报 4012）；这是翻译器的结构限制，本例的内建函数改测推导式结果，不测 listrec 结果——已在用例注释中写明。
  - str_bif：字符串作字符列表——length("Hello")=5、lists:sum("ABC")=198、推导式 [X+32 || X <- "ABC"]="abc"；金样逐字节一致。求值器把字符串当字符码列表，属列表内建函数面可译部分；string:* 本身仍在子集外。
  - neg_record_field → 4002：record 字段访问 `P#person.name`（-record 定义 + 构造器在同一模块内）；解析器见任何 `#` 即以 4002 拒绝，第一个 `#` 在构造器里，字段访问形状与构造共用 4002（纯构造已由 neg_record 登记）。原生金样 "Ann"。
  - neg_map_get → 4010：maps:from_list/1 + maps:get/2；第一个触发点是 maps:from_list。`#{...}` 字面量形状已由 neg_map 以 4001 登记。原生金样 1。
  - neg_string → 4010：string:concat/2。string:len/1 已由 neg_remote 以 4010 登记，本例登记 string 模块的另一形状。原生金样 "foobar"。
- 负例金样：neg/<name>.golden.txt 记录 Erlang 自身行为（即拒绝所够不到的行为），已在 EXPECTED.md 注明。
- Python 翻译器与 run_exam.py/run_neg.py 保持冻结未动；新例 Python 基线直接调 erl2sla.py 生成（esa/py-baseline/try2.sla、list_bif.sla、str_bif.sla）；Rust 侧已把三例加进 esa-check 的 CASES 表（esa-runner main.rs）。
- RESULT：/media/vdb/erlsa/RESULT-gate1-item2.md；汇报经中继私信 muse，只报 RESULT 路径与总判。

## 门 1 第三件进行中：G4 最小复现语料（2026-11-30 16:00 CST）

- 任务：中继 #24059 队列第三件——G4 的 bytes 渲染缺口补一份最小复现语料放进仓里 g4/ 目录，给底座线留证据；完工写 RESULT 报 muse。
- G4 缺口（探针 RESULT.md，2026-11-30 12:53）：SLA 无 bytes→String 构造；`println` 不能打印 Bytes（实测 Codegen Error）；`bytes_repr` 产出 CPython 风格 `b'hello'`，且同样无法直接打印。丙样本语义全对，只是 `<<"hello">>` 的字面渲染无落点，探针以字节十进制逐个打印代替。
- 核实（2026-11-30 16:00 CST，读底座源码）：sla_std/bytes.sla 中 `bytes_repr(b: &Bytes) -> Bytes`（422 行起，注释明言 CPython repr 算法、返回 Bytes）；`bytes_from_str(&String) -> Bytes` 只有 String→Bytes 方向；`bytes_to_hex`/`bytes_to_b64` 返回值也是 Bytes；全文件 grep 无 `-> String` 的 bytes 转换函数。`println` 为编译器内建 format 打印（sa_std/io/print.sai 只有 sa_print_bytes 外部声明）。
- 语料设计（g4/，每例独立 .sla + expected.txt 实测输出 + run.sh）：
  - g4-1-println-bytes.sla：`println("{}", b)` 直接打印 Bytes——预期失败（Codegen Error）。
  - g4-2-bytes-repr.sla：`println("{}", bytes_repr(&b))`——repr 结果仍是 Bytes，同样无法打印；预期失败。
  - g4-3-workaround-ceiling.sla（对照：能工作的上限）：逐字节 bytes_get 取出以 i64 打印（即 c_bits 用的绕法）；预期通过，输出十进制字节列。另附 grep 证据：bytes.sla 无 Bytes→String 函数。
  - g4/README.md：缺口说明、三例说明、运行方法、与 c_bits 翻译器侧绕法的对照链接。
- 口径：语料只留证据，不改底座、不改翻译器；运行方法与探针一致（cwd /content/lxxii-fix/sa_plugin_sla，SA_PLUGIN_DEV=1，zig 在 PATH，`sa build-exe <file.sla>`）。

### 门 1 第三件完成：G4 最小复现语料（2026-11-30 16:02 CST）

- 语料：/media/vdb/erlsa/g4/（README.md、run.sh、三例 .sla、三例 .expected.txt 实测输出）。
- 实测（run.sh，2026-11-30 16:01 CST；cwd /content/lxxii-fix/sa_plugin_sla，SA_PLUGIN_DEV=1，zig 在 PATH，`sa build-exe`）：
  - g4-1-println-bytes：`println("{}", b)` → `Codegen Error: failed to generate SA code: error.CodegenError`，rc=1。
  - g4-2-bytes-repr：`println("{}", bytes_repr(&b))` → 同样 Codegen Error，rc=1。
  - g4-3-workaround-ceiling（对照）：逐字节 bytes_get 以 i64 打印 → 编译通过，运行输出 `104,101,108,108,111`，rc=0。
- 底座源码核实：bytes_repr 在 bytes.sla 422 行起，返回 Bytes；全文件无 `-> String` 的 bytes 转换函数；bytes_from_str 只有 String→Bytes 方向。
- RESULT：/media/vdb/erlsa/RESULT-gate1-item3.md；汇报经中继私信 muse，只报 RESULT 路径与总判。
- 门 1 队列三件至此全部完成（#24059）：一，Rust esa + 对拍全等（RESULT-gate1-item1 在 esa/RESULT.md，中继 #24433）；二，考试集第二批（RESULT-gate1-item2.md，中继 #24442）；三，G4 最小复现语料（本件）。

## 改名：eta → esa（2026-11-30 16:03-16:14 CST）

- 任务：中继 #24452（2026-11-30 16:03:41，muse -> beacon）：用户裁定 Erlang 前端简称由 eta 改为 esa（与 gsa/tsa/psa 统一）；汇报、文档、新文件一律用 esa；workspace 的 crate 名（eta-*）和目录也一并改成 esa-*；Python 冻结参照不用动。
- 改了什么：目录 eta/ → esa/（git mv）；7 个 crate 全部改名（esa-ast、esa-lexer、esa-parser、esa-eval、esa-emit、esa-cli、esa-runner）；PROGRESS.md、esa/RESULT.md、RESULT-gate1-item2.md、RESULT-gate1-item3.md 及 crate 内引用、Cargo 清单、二进制名（esa、esa-check）全部改名；共 36 个文件，174 行改 174 行（纯改名，无行为改动）。
- 残留核查（2026-11-30 16:11 CST，全仓 grep）：无残留 eta 字样与 eta- 引用；仅剩的 eta 子串是 translator/erl2sla.py 内的 getattr 等英文单词、.sa_cache 生成缓存与 target/ 构建产物，均非 eta 引用，不动。
- Python 冻结参照未动：translator/、run_exam.py、run_neg.py 内容未变；py-baseline 8 个文件内容未变，仅随目录改名移至 esa/py-baseline/。
- 验证（2026-11-30 16:12-16:13 CST，25027）：cargo build --offline 零警告；esa-check exam 11/11 通过（Rust .sla 与 Python 基线逐字节一致）；esa-check neg 17/17 按 EXPECTED.md 的码拒绝；每文件仍 ≤700 行（最大 fnlower.rs 674 行）。
- 提交：5b8ee85（rename eta -> esa per user ruling #24452；58 个文件，208 行增、200 行删）。

## 扩展名统一：.erl → .esa（2026-11-30 16:19-16:30 CST）

- 任务：中继 #24456（2026-11-30 16:05:13，muse -> beacon）：用户裁定四端源文件扩展名统一——esa 的源文件一律用 .esa（gsa 用 .gsa、tsa 用 .tsa、psa 用 .psa）；线里语料、考试文件的扩展名与 esa-check 的文件识别按 .esa 统一，随这次 crate 改名一起做。
- 盘点（改名前）：仓里 .erl 共 27 个——exam 8 例、neg 17 例、g1 2 例；其余 .sla/.beam/.txt 均非 esa 源文件，不动。探针 3 例（a_temp/b_actor/c_bits）在 /media/vdb/beacon-erlang-trial/，在仓外，不动；esa-check 里 trial 三例路径仍指 .erl。
- 改了什么：27 个 .erl → .esa（内容未变，仅扩展名；已跟踪的 13 个用 git mv，其余 14 个 neg 文件本次新纳入跟踪）；esa-check（esa-runner）8 条 exam 路径与 neg 的 EXPECTED.md 解析、源文件拼接改 .esa；esa-cli 用法提示 <file.erl> → <file.esa>；neg/EXPECTED.md 17 行 .erl → .esa；README.md、exam/README.md、5 份分例 README、g1/fail_before/README.md 同步改名；esa/py-baseline 8 个 exam 基线用冻结 erl2sla.py 对改名后的 .esa 重生成（每文件仅首行注释与 @test 名两处 .erl→.esa，其余逐字节一致；3 个 trial 基线未动）。
- 冻结参照未动：translator/erl2sla.py、run_exam.py、run_neg.py 内容未变（其内 .erl 路径仍指旧名，属冻结代码，不改；对拍以 esa/py-baseline 为准）。
- 实测限制（2026-11-30 16:26 CST，25027）：erlc 与 compile:file 只认 .erl 扩展名，直接编 .esa 报 Unknown extension（已实测）；重制原生金样时先把 .esa 复制为同模块名的临时 .erl 再编，已记入 exam/README.md；已存 golden.txt 不受影响。
- 验证（2026-11-30 16:27-16:28 CST，25027）：cargo build --offline 零警告；esa-check exam 11/11 通过（Rust .sla 与重生成的 Python 基线逐字节一致）；esa-check neg 17/17 按 EXPECTED.md 的码拒绝；每文件仍 ≤700 行（最大 fnlower.rs 674 行）。
- 提交：419c3f7（extensions: .erl -> .esa per user ruling #24456；47 个文件，156 行增、53 行删；27 个 .erl 全为 100% 改名、内容未变）。

## G3 开考：C_hybrid 混合异常门 + actor 原语（2026-11-30 18:0x CST）

- 任务：中继 #24598（2026-11-30 18:00 左右，muse -> beacon），全文照录：
  「B仔，G3 现在就开考，不用再等排期：C_hybrid 混合异常门 + actor 原语，
  验收按你门 1 的同款口径（考试集 + 负例 + 对拍）。另顺手修一个小刺：
  无断言的 main 不要再发空 @test 块——今天 hello world 实测被宿主守卫拒了，
  translator 侧改成无值不发 @test。今晚先冲 G3，进度直接报我。」
  （注：#24598 原文于 18:2x 经 history 重试取到；此前本地收件箱自 17:25
  停滞、history 时断时续，巡查已报 muse #24570/#24593/#24603。）
- 任务解读：G3 考试集分两批——(1) C_hybrid 混合异常门：Erlang 三类异常
  （error/throw/exit）与两种处理风格（{ok}/{error} 元组映射 + try/catch）
  的混合覆盖，能译的译、该拒的拒；(2) actor 原语：spawn/send/receive
  经 esa 翻译器走顺序模拟子集（sim/ 口径，诊断 3001）。验收同门 1：
  正例须 Rust .sla 与 Python 基线逐字节一致 + sa sla test +
  build-exe 输出与原生金样逐字节一致；负例须按 EXPECTED.md 的码拒绝。
  “C_hybrid”为 #24598 内的门代号（沿用 #24006 混合门定案，Jev 裁 C）。

### 探针结论（2026-11-30 18:1x–18:2x CST，25027 实测，esa 二进制直测）

- actor 原语现有支持面（翻译器实测）：
  - server 须单 receive 子句、体只印字面量；收到的值不可打印
    （4013 dynamic print of Unknown）也不可算术（4011 cannot coerce
    Unknown to I64）；server 参数在 round() 里丢弃，引用即 4011
    unbound variable（r_state）；server 体内的 send 被静默跳过。
  - spawn 形状须为 `spawn(fun() -> srv() end)`，且 client 的 pid 形参
    名须与 main 里 spawn 绑定的变量同名（spawn_map 按名查）；
    `spawn(fun srv/0)` 不登记，main 内直接 `S ! msg` 报 3002
    send to unknown pid。
  - client 收到回复靠 receive 同步顺序（b_actor 式）；无回复时 main
    的打印可能抢跑，原生金样不定——新例一律带回复同步。
  - `receive ... after` → 3002（解析器拒）；`self()` 独立语句 →
    3002（send 参数里可用）；`link/1` → 4011 unknown function；
    spawn 非 server 函数并 send → 4012（类型渲染不到，见下）。
- 异常面现有支持面：
  - 能译：`try A div B catch error:badarith`（字面/运行时除数均可），
    {ok}/{error} 元组 + case 查表（error_map/try2 已有）。
  - 拒：`throw/1`、`exit/1`、`error/1` → 4009；非 div 的 try 体、
    多语句 try 体、非 badarith catch → 4006；case 上元组模式 →
    4014（t_case 实测）。
- 静默错译（G3 必修）：server 的 receive 有 2 个子句时，翻译器只取
  第 1 子句、其余静默丢弃（r_recv2 实测：双子句生成只含 got-a 的
  round()，两次 send 均印 got-a；Erlang 应印 got-a/got-b）。门 1
  口径「不许静默降级」，须改成响亮拒绝 3002。
- 小刺复现（q_empty2 实测）：`main() -> io:format("hi~n", []).`
  生成空 @test 块（`@test "..."() {\n}`），与 #24598 所说 hello
  world 被宿主守卫拒一致。11 个现存正例的 @test 均有断言，修法
  不影响其对拍。

### 设计：G3 考试集（3 正例 + 8 负例）

- 正例（exam/，各带原生金样 + Python 基线 + esa-check 登记）：
  - exc_mixed：混合异常——{ok}/{error} 元组映射 + helper 内 try +
    main 内字面 try，三种风格同一模块（error_map + try2 的组合面）。
  - actor_two：双 server + 回复同步——srv_a/srv_b 各回 a_done/b_done，
    client 依次 send/receive，main 印 done（顺序 a/a-ok/b/b-ok/done）。
  - actor_msg：变长消息 + 递归 client——server 接 {tick, From} 回
    ticked，client 递归 3 轮、每轮 receive 同步（顺序 got/ack x3 + done）。
- 负例（neg/，EXPECTED.md 登记）：
  - neg_actor_multi → 3002：server 双 receive 子句（须先修翻译器）。
  - neg_actor_after → 3002：receive after 超时。
  - neg_actor_self → 3002：独立语句 self()。
  - neg_actor_link → 4011：link/1 未知函数。
  - neg_actor_norecv → 4012：spawn 非 server 函数并 send（已拒，
    码为类型渲染失败，行为上响亮，信息含糊，RESULT 注明）。
  - neg_exit → 4009：exit/1。neg_error_call → 4009：error/1。
    （throw 已有 neg_throw；三类齐全。）
  - neg_catch_throw → 4006：try 配 catch throw:X。
- 翻译器改动（Rust，esa-emit）：
  - actor.rs lower_actor_server_fn：receive 子句数 != 1 即拒 3002
    （与 lower_stmt 的 multi-clause receive 口径一致）；多 receive
    节点亦拒。
  - maintest.rs lower_tests：@test 体先写缓冲计数，无断言（计数器
    未动）则不发 @test 块（“无值不发”）；有断言时输出与现行逐字节一致。
  - 其余行为不动；Python 冻结参照不动。空 @test 的 Python 行为属
    冻结局限（Python 仍发空块），与 neg_pattern 4012 同例，RESULT 明示。
- 限制（已探明，记入 RESULT）：
  - server 收到的值不可用（打印 4013 / 算术 4011）；server 有状态
    递归不可译（参数丢弃）；server 体内 send 被跳过（回复只起同步
    作用，不传递值）；client pid 形参须与 main 的 spawn 变量同名；
    元组模式函数参数（如 tag({ok,_})）编码有 bug（两分支同 tag 3，
    @test 必 panic），本次考试集避开，不修。

## G3 开考完成（#24598，2026-11-30 18:4x CST）

- 验收口径：门 1 同款（考试集 + 负例 + 对拍）。正例 11 → 14，
  负例 17 → 25；esa-check 全量：exam 14/14 PASS（与 Python 基线
  逐字节一致，@test 过，stdout 与 golden 一致；a_temp 经 G1 f64
  归一化、c_bits 经 G4 binary 归一化，其余逐字节一致），
  neg 25/25 按 EXPECTED.md 码拒绝；cargo build --offline 零警告；
  每文件仍 ≤700 行（actor.rs 189、maintest.rs 519、main.rs 488）。
- 正例 3 例（各带原生金样 + Python 基线 + esa-check 登记）：
  exc_mixed（C_hybrid 混合异常门：{ok}/{error} 元组 + helper try
  + main 内联 try 三者同模块）、actor_two（双 server + 回复同步，
  顺序 a/a-ok/b/b-ok/done）、actor_msg（变长消息 + 递归 client，
  3 轮 got/ack + done）。原生金样均两次运行逐字节一致。
- 负例 8 例（EXPECTED.md 登记 + 原生 golden + .beam）：
  neg_actor_multi 3002、neg_actor_after 3002、neg_actor_self 3002、
  neg_actor_link 4011、neg_actor_norecv 4012、neg_exit 4009、
  neg_error_call 4009、neg_catch_throw 4006。
- 翻译器修复（Rust，esa-emit）：
  (a) actor.rs lower_actor_server_fn：收齐 server 体内全部顶层
  Receive 节点；0 个 → 3002 "actor server without receive"，
  >1 个 → 3002 "multiple receives in actor server"，单 receive
  多分支 → 3002 "multi-clause receive outside sim subset"。
  修的是 G3 探针发现的静默错译：双 receive 旧版只取首分支。
  (b) maintest.rs lower_tests：@test 体先缓存在临时 Writer，
  计数器未过 100（无断言）则整块不发；有断言时输出与旧版
  逐字节一致。`sa test` 验证：无断言 main 生成的 .sla 无 @test，
  "test result: ok. 0 passed; 0 failed; 0 skipped"，宿主守卫
  不再拒。Python 冻结参照未动（_lower_tests 仍总发 @test，
  属已知偏差，门 1 neg_pattern 4014 同款先例）。
- 实测教训（已写进 EXPECTED.md / 考试文件注释）：
  - actor_msg 的 server 必须尾部自递归 srv() 才能在原生侧存活
    多轮；不递归时 client 第二轮 receive 永久阻塞，erl 挂起
    （18:29 实测：beam.smp 挂 2 分钟，timeout 20 杀掉后清掉
    进程重做）。翻译器在 round() 里跳过自递归调用，与 b_actor
    的 pong_loop 同款，翻译结果不受影响。
  - neg_exit 的 exit(normal) 不能直接写 main：`erl -s` 下 init
    等待 main 进程返回而不退出，20 秒超时仍无输出；改为放
    worker 里，main 只 spawn + 打印，golden "spawned"。
  - neg_catch_throw：try 体内写 throw(boom) 会被解析器先以
    4009 拒绝（throw/1 全局拒），该形状已由 neg_try…neg_throw
    登记；本例用 `try 1 + 2 catch throw:X` 登记 throw 捕获类，
    解析器以 4006 "only catch error:badarith supported" 拒绝。
  - neg_actor_norecv 的 4012 是不透明类型渲染失败
    （"cannot render type Unknown"），非专用 actor 码；登记
    在此只为防回归静默错译。
  - neg_actor_self 的 golden pid `<0.9.0>` 每次运行都不同，
    仅 `<0.N.0>` 形状稳定；neg_error_call golden 里的文件路
    径是 golden 生成用的 /tmp 临时拷贝。
  - 探针避开的形状仍未修：元组模式函数参数（如 tag({ok,_})）
    编码有 bug（两分支同 tag 3，@test 必 panic 500）；G3 集避开。
- RESULT：/media/vdb/erlsa/RESULT-gate3.md；汇报中继已发 muse。

## G4 开考（#24669，2026-11-30 18:49 CST）

- 任务：muse #24669：「【G4：模式匹配补全 + 高阶子集】范围四件：
  ① 先修元组模式函数参数编码 bug（G3 RESULT 记的已知未修项，
  minim fail-before 到 pass-after 随修复交）；② 函数头多子句 +
  when 守卫子集（常用比较与类型守卫）与 case 深层元组/列表模式；
  ③ fun 表达式与捕获、lists 高阶子集（map/foldl/filter）；④ 列表
  推导式。考试集：正例 +8（14 到 22）、负例 +6（25 到 31）。
  验收口径同前门。范围外不做：selective receive 多模式接收维持
  3002 拒绝（留待后续门），不要顺手扩。」
- 上一轮执行代理（18:48 巡查派发）被巡查超时中断，只做了调查
  复现（tagprobe/tagchain 在 /tmp/g4probe），无修改、无提交、
  无 RESULT、无完工汇报；本轮接手做完。

### 探针结论（2026-11-30 18:5x–19:0x CST，25027 实测，esa 二进制直测）

- ① 元组模式函数参数编码 bug 已定位、已复现。根因在
  esa-emit/src/layout.rs `pattern_conds` 的 Tuple 分支：任何
  元组（不论嵌套层级）首元素是 atom 都被当成输入 struct 的
  判别 tag 登记进 tag_atoms 并发出 Cond::Tag。嵌套元组如
  `tag({ok, {a, V}})` 于是生成 `inp.tag == 1 && inp.tag == 2`
  （同一字段两个互斥值），子句永不可达；tag_atoms 也被嵌套
  atom 污染（error 分支排到 tag 3）。复现（t_tag8.esa，
  /tmp/probe-g4）：生成代码首子句确为
  `if inp.tag == 1 && inp.tag == 2`，`sa sla test` FAILED，
  0 passed / 1 failed，panic code=500——与 G3 记的“@test 必
  panic 500”一致。平铺形状（tag({ok,5})/tag({error,0})、
  tagprobe 三调用）本身是对的，bug 只在嵌套首元素为 atom 时
  触发。修法：仅顶层（path 为空）元组首 atom 发 Cond::Tag；
  嵌套首 atom 走普通递归，落为字段（如 f1_f0）+ AtomEq 条件，
  与 match_depth 的嵌套字段展平口径一致；调用点 build_struct
  的 tag 编码与 sla_literal 的 atom 全局码走同一张表，码一致。
  Python 冻结参照有同一 bug（translator/erl2sla.py
  `_pattern_conds` 同款写法），修后 Rust 输出与 Python 基线
  在嵌套形状上分叉，属已知偏差，见下“对拍口径”一节。
  另：`lower_local_call` 里 struct 函数遇非元组字面量、非
  struct 参数时静默发 `tag: other_tag` + 全零字段（同族静默
  错译）——一度改为响亮拒绝，但复跑即见 match_depth 失败
  （classify(42) 靠它走 catch-all 子句），已改回原行为并加
  注释说明（见下“item ① 修复经过（续）”）。
  链式形状（上一轮 tagchain.esa：`tag(div_safe(10, 2))`）复现
  为 4011 "type conflict I64 vs Atom"：div_safe 两分支第二元
  素类型不同（V 是 i64，zero_div 是 atom），共享输入字段无法
  定型——属字段定型限制，非 tag 编码 bug，修后仍响亮拒 4011，
  不纳入本门修复。
- ② 多子句 + when 守卫：已能译（fact 多子句、sign 比较守卫、
  guard_case 已有 is_integer + 比较守卫），考试集只须扩覆盖，
  不须改发射器。case 深层模式：现况是解析器可解析、发射器
  在 case.rs 与 fnlower.rs `check_case_patterns` 两处以 4014
  拒（"tuple/list pattern in case not supported"）；neg_pattern
  登记的正是此形状——本门把它转为正例能力，neg_pattern 须改
  登记为仍拒的形状（case 二进制模式，仍 4014），否则负例集
  与新能力冲突。评估器 ev_match 本就递归支持深层元组/列表
  模式，@test 侧不须改。
- ③ fun 与 lists 高阶：`lists:foldl/3`（内联 fun）已有；
  `lists:map/2`、`lists:filter/2` 均无（发射器与评估器皆以
  4010 拒）；`fun F/A` 捕获只解析不实现（funref 在表达式位置
  拒 4007，P7 探针因 double/1 无直接调用点、trace 无参类型而
  4011 "no type for double/1 param 0"）。修法：forms.rs 加
  lower_lists_map/filter（照 foldl 内联 fun 体），fun 参数接
  内联 fun 与单子句命名函数捕获（多子句捕获响亮拒 4007）；
  eval.rs 同加 map/filter 求值与 funref 解析；infer 对只经
  funref 引用的函数跳过参类型推断、lower 跳过其独立发射
  （只作内联源）。fun 绑变量再传（F = fun...; lists:map(F, …)）
  维持 4007 拒（neg_fun 已登记调用 fun 变量，传变量形状另登
  记，见负例设计）。
- ④ 列表推导式：已有（单生成器 + 变量模式 + 过滤器），P8/P9
  直测能译；考试集只须扩覆盖（生成器上函数结果、过滤 + 求
  和组合），不须改发射器。

### 对拍口径（G4 新增能力与冻结 Python 的关系）

- Python 冻结参照（muse #24289）与 Rust 有同一批缺口：无
  map/filter（4010）、case 深层模式拒 4014、嵌套 tag 同 bug、
  `=:=` 解析亦同款 quirk（见 item ② 附记）。因此本门新增
  能力的考试例无法从 Python 生成基线；若硬拿 Python 基线对
  拍，esa-check 恒失败。处理：esa-check 加 per-case 基线来源
  ——默认 Python 基线；新能力例改对
  `esa/expected-rust/<name>.sla`（已审阅落盘的 Rust 期望输出，
  回归保护用），同时独立验证仍在：evaluator 独立求值 + @test
  过 + build-exe 输出与原生金样逐字节一致。Python 基线文件
  仍按冻结版生成留档（证明 Python 行为未动），分叉原因逐例
  写进 case README 与 RESULT。旧 14 例不受影响，仍走 Python
  逐字节对拍。

### item ① 修复经过（续）

- 共享槽 bug（同族第二处，探针 t_two_struct.esa 证实）：同一模块
  有两个 struct 函数时，先 lowered 的函数用了后一个函数的条件
  （`Translator.clause_conds` 是共享槽，每次 derive_input_layout
  都覆盖；f({a,[1,H]})/f({b,[2,K]}) 与 g({c,Y})/g({d,_}) 同模块
  时，f 生成的竟只有 `inp.tag == 1/2`，LenEq/HeadEq 全丢——静默
  错译）。修法：条件改存进每函数的 FnInfo.clause_conds
  （esa-ast val.rs 加字段），struct_clause_conds 改读它，共享槽
  删除。Python 有同款共享槽（`self._clause_conds`），故修后
  在多 struct 函数模块上与 Python 基线分叉，属已知偏差。
- `lower_local_call` 的 other_tag 回退：一度改为响亮拒绝，
  复跑即见 match_depth 失败（classify(42) 靠它走 catch-all 子
  句），已改回。分析：other_tag = tag 数 +1，永不等于真实子句
  tag，故分派上只能到达 catch-all 子句或尾 panic，标量参数走
  catch-all 是对的；已知局限：不含 tag 条件的子句（如 [] 子句
  的 LenEq(n, 0)）会被零值字段误触发——该形状若出现须响亮拒，
  本次未动（未见实例），记在 RESULT 已知未修里。
- 修复后复跑：esa-check 旧集 14/14 + 25/25 全过；t_tag8 与
  t_two_struct 生成代码已核对正确（见上）；cargo 零警告。
  语料：g4-tagfix/（fail_before/pass_after + run.sh）。
  注意：g4-tagfix/ 语料在 2026-11-30 晚间本机服务重启时随
  /tmp 丢失（只存过 /tmp/erlsa-pull，未同步上 25027），
  G4 收尾时在 25027 上按 git 历史重制（pre-fix 代码 checkout
  出 fail_before，再用修后二进制出 pass_after），见 RESULT。

### item ② case 深层模式——已实现并验证（2026-11-30 ~19:2x CST）
- `esa-emit/src/case.rs`：case_clause 的 Tuple/List 分支改为真实现（原 4014 拒绝）：
  - scrutinee 为 Res/Struct 且不是简单路径时先 spill 到 temp `let`（避免每子句重复求值调用结果）；List scrutinee 保留 (array, length) Pair 码不 spill。
  - Res：`{ok, P}` 查 `.ok`、P 绑 `.v`；`{error, _}` 查 `!.ok`；`{error, Atom}` 查 `.err == res_err_code`；`{error, Var}` 绑 reason 拒 4014（会拿到数字 err 码而非原子）。
  - tagged struct `{tag, v}`：`{Atom, P}` 查 `.tag == <producer atom_codes>`（先查本函数 atom_codes，再查以该 struct 为 out 的 producer 函数），P 绑 `.v`。
  - plain struct：按字段逐元 Var 绑或字面量查（f0/f1/…），元数不符 4014。
  - List：`[]` 查 len==0，`[P…]` 查 len==n，`[P…|_]` 查 len>=n；元素 Var 绑 arr[j] 或字面量查；绑 tail `[H|T]`（T 被用）拒 4012（无子列表值可交）。
  - 嵌套元组/列表模式（元素位再套模式）拒 4014（struct 字段是标量，放不下嵌套值）。
  - Bin 模式仍 4014（neg_pattern 改作 binary in case）。
- `esa-emit/src/fnlower.rs`：check_case_patterns 收窄为仅 Bin（+未知 kind）拒 4014；Tuple/List 放行由 case_clause 自己编码/拒绝。
- 探针 p3f（Res case + list case，main 语句位）与 p3g（tagged struct case + `{error, zero_div}` 原因 + 带守卫的 list case）：翻译、sa test、build-exe 均通过，输出与原生金样逐字节一致（p3f `5` / `3`；p3g `5` / `0` / `3`）。p3c 揭示的边界：Var 参数 + case-on-tuple（unwrap(X)）仍拒 4012「cannot render type TupleVal」——参数无 struct 编码，不在本门范围，记为已知限制（不在负例集里，见 RESULT）。
- 另修：case.rs spill 检查原对 Pair 码调 `as_str()` 会 panic（Val.code is not a plain string，esa-ast val.rs:20）——现只对 Res/Struct 做 spill 检查；forms.rs 里 lower_comp / lower_lists_sum（两处）/ lower_lists_foldl 的 Pair 匹配原为 `unreachable!()`，列表参数（裸名码）到达会直接 panic（exit 101，p3e 实测）——现改为响亮 4012「list value is not an array pair」。
- 仍为已知限制（未修）：列表型标量函数参数无数组表示（head2(L) + case L of … 拒 4012；sum_list(L) -> lists:sum(L) 原 panic，现响亮 4012）。
- 附记（考试集搭建时发现）：`=:=` 守卫解析失败。根因在解析器 `binprec`：只有 `'=:= '`（尾空格，Python 同款 quirk）而无 `'=:= '`，词法器出的 `=:=`  token 永不匹配，`X =:= 0` 在任何位置都解析失败（"expected \"->\", got '=:='"）。评估器与发射器早已正确处理 `"=:="`，故只修解析器一处：binprec 加 `"=:="`（优先级 6，同其他比较），尾空格条目保留无害。Python（冻结）仍不能解析 `=:=`，故 clauses_guard 改走 Rust 基线。

### item ③ fun 与 lists 高阶子集——已实现并验证（2026-11-30 ~19:2x CST）
- `esa-emit/src/forms.rs`：新增 `lower_lists_map` / `lower_lists_filter`，共用 `lower_lists_higher_order` 驱动 while 循环（与 lower_comp / lower_lists_foldl 同款写法）：map 把 fun 体末值写入 out[cnt]，filter 按谓词真值保留源元素；结果元素类型：map 用 `fun_result_type`（以 dummy 元素求值 fun 体一次，失败则回落源元素类型），filter 沿用源元素类型；out 数组按结果类型零值初始化（I64 0 / F64 0.0 / Bool false，其他类型 4012）。
- `resolve_fun_arg`：fun 参数接受 inline `fun(...) -> ... end` 或 `fun name/arity` 捕获（单子句命名函数，体就地内联）；多子句捕获拒 4007；非 fun 参数拒 4007；fun 变量（如 F = fun… 后传 F）拒 4007（p10 实测）。
- foldl 同样接受 FunRef 捕获（2-arity），与 map/filter 共用 resolve_fun_arg。
- `esa-eval/src/eval.rs`：FunRef 求值为 `Value::Fun(单子句 params/body, 当前 env)`（多子句 4007，未知函数 4007）；新增 `apply_fun` 助手；ev_call 新增 lists:map/2 与 lists:filter/2（谓词真值用 `is_true`，即 Atom "true"）。于是 @test 静态求值与 trace 都能走通 FunRef 捕获。
- `esa-emit/src/lib.rs` + `print.rs`：仅经 FunRef 引用、无直接调用点（无 trace）的函数记入 `funref_only`：infer_fn_types 跳过其参数推断（否则 4011「no type for double/1 param 0」，P7 探针原失败），lower() 不单独发射它（其体只在捕获点内联）。既直接调用又被捕获的函数保持原样（有 trace，正常推断/发射）。
- 探针 p4_map（inline map + FunRef map + inline filter + inline foldl）：翻译通过，sa test 1 passed，build-exe 输出 `[2,4,6] [2,4,6] [2,3] 6`，与原生金样逐字节一致；`double/1` 未单独发射。

### item ④ 列表推导式——验证通过，无需发射器改动（2026-11-30 ~19:2x CST）
- p8（`[X * 2 || X <- [1,2,3]]`）与 p9（带 filter `[X || X <- [1,2,3,4], X rem 2 == 0]`）：翻译、sa test、build-exe 均通过，输出 `[2,4,6]` / `[2,4]`，与原生金样逐字节一致。考试覆盖即可。

### 考试集搭建与收尾（2026-11-30 ~19:3x–20:0x CST）
- 批量验证脚本 /tmp/g4-batch.sh（25027）：每例原生金样（.esa 拷临时 .erl 再 erlc/erl）+ Rust 翻译 + 冻结 Python 翻译（定基线）+ sa test + build-exe + cmp。8 例全部 GOLDEN-MATCH；6 个新负例 + 改作的 neg_pattern 全部按预期码拒绝（初版 neg_comp_pat 先以 4012 失败——元组字面量无目标 struct——已改为普通列表源，使 4005 模式检查先触发）。
- clauses_guard 搭建时发现两个真 bug 并修：
  - 解析器 `=:=` 无法解析（binprec 只有 `'=:= '` 尾空格条目）；只修解析器一处（加 `"=:="`，优先级 6），评估器/发射器早已支持。
  - dual 守卫取反 bug：lower_guard 的 dual 查表对 is_float 也返回 `is_x`；describe/1 的 float 子句不可达，@test panic 107。修为 is_float 返回 `(!is_x)`；guard_case 无回归。
- 本机服务重启（~19:3x）清空 /tmp：本地工作副本 /tmp/erlsa-pull 丢失。已从 25027 重拉到 ~/workspace/erlsa-g4（持久目录），并按上下文重写 PROGRESS.md 的 G4 一节与 runner 的 Baseline 改动；g4-tagfix/ 语料按 git 历史在 25027 上重制（stash 全量 G4 修改 → pre-fix 二进制出 fail_before → pop → 修后二进制出 pass_after；fail_before panic 500，pass_after 1 passed、输出 5/0、NATIVE-MATCH）。
- eval.rs 拆分：新增 map/filter 后 eval.rs 到 704 行，超 700 行硬上限；拆出 `esa-eval/src/lists.rs`（lists:* 求值 + apply_fun，129 行），eval.rs 现 620 行；拆分后全量复跑仍通过。
- 全量复跑（2026-11-30 ~20:0x CST）：esa-check exam 22/22 PASS（6 例 Rust 基线 + 2 例 Python 基线 + 旧 14 例 Python 基线），neg 31/31 按码拒绝，ALL CHECKS PASS；cargo 零警告；最大文件 forms.rs 688 行。
- RESULT：/media/vdb/erlsa/RESULT-gate4.md；汇报中继已发 muse。

## G5（#24757，2026-11-30）：actor 语义补全门——选择性接收 + link/monitor + trap_exit

- 任务：muse #24757（2026-11-30 19:52:56 CST）。G4 已验收通过。
  三件：① 选择性接收正式实现（多子句 receive 按邮箱顺序扫描、
  模式+守卫、after 0 / after N / after infinity 三形；此前 3002
  拒绝的构造转正，不支持的子形继续响亮拒绝并给新码登记）；
  ② 链接与监视子集（link/1、unlink/1、monitor/demonitor、DOWN
  消息、exit 信号传播）；③ trap_exit 子集
  （process_flag(trap_exit, true) + EXIT 消息接收）。
  考试口径：正例 22 → 30、负例 31 → 38；RESULT 落
  /media/vdb/erlsa/RESULT-gate5.md。

### 设计（顺序模拟内的邮箱模型，mb-server）

- 现状（G3）：send 是直接 `<srv>_round()` 调用，消息值不进
  round；client 侧 receive 是单子句体直插；无邮箱、无 after、
  无 link/monitor。G5 在保留旧形逐字节输出的前提下加一条
  新形：mailbox server（mb-server）。
- mb-server 判定（任一成立）：receive 子句 > 1；receive 带
  after；体含 exit/1；是 link/1 或 monitor/2 的目标。旧形
  server（单子句、无 after、无 exit、未被 link/monitor）
  保持 G3/G4 输出逐字节不变。
- 消息模型：tag + 4 个 i64 槽（MbMsg { tag, v0, v1, v2, v3 }）。
  源消息只许 atom 或 `{Tag, V...}`（Tag 为 atom 字面量，V 为
  i64 值：整数、整数变量、self()；atom 负载、嵌套元组、
  >4 负载、变量消息一律 3003）。tag 码取全局
  atom_code_global（全模块统一，main 与 server 两边一致）。
  系统消息同形：EXIT = {tag:'EXIT', v0=pid 码, v1=reason 码}；
  DOWN = {tag:'DOWN', v0=ref, v1=code(process), v2=pid 码,
  v3=reason 码}。
- 进程与 pid 码：main = 0；main 内 spawn 点按源码顺序 1, 2, …。
  monitor 的 ref 按 monitor 调用点顺序 1, 2, …（静态编号，
  翻译器登记 ref 变量 → 调用点）。
- 邮箱（SimMailbox { q: [MbMsg; 16], head, tail }）由翻译器
  随生成文件内联发射（struct + sim_mailbox_new/sim_send/
  sim_remove + RoundOut），与 sim/actor_sim.sla 的参考实现
  同文。send 到 mb-server = 入队 + 立即跑一轮
  `srv_round(mb, caller, self_pid)`（round 返回 RoundOut
  { mb, caller, exited, reason }）；round 内按 head→tail
  扫描，每条消息按子句顺序试模式+守卫，首个命中执行、
  出队（压缩），无命中则走 after（无 after 则空返，消息留队）。
- 回复：round 体内 `From ! Msg`（From 为 receive 模式绑定的
  pid 变量）发往 caller 邮箱；其他 round 体内 send（发往
  另一 server、自发）拒 3002。round 体内 self() 只许出现在
  发送消息里（其余位置 3002；打印 pid 码与金样 `<0.N.0>`
  对不上，故不许作值用）。
- 退出：子句体以自递归调用结尾 → 存活；否则体完即退出
  （reason normal）；体含 exit(R)（须为子句末句，否则
  3004）→ 以 R 码退出。round 报告 exited/reason；main 在
  round 调用点后立即做 exit 传播：对 main 的每个 link，
  若 main 正 trap 则入队 EXIT；若 main 未 trap 且 reason
  非 normal 则 panic（响亮，sim 内 main 无法被杀死）；
  对每个 monitor 入队 DOWN（与 trap 无关）。
- link/monitor/process_flag 只许在 main/0 直线代码里
  （case/try 分支内出现拒 3004；link 状态按 main 直线顺序
  静态跟踪）。link/unlink/demonitor 不返回值绑定（绑定拒
  3004）；monitor 返 ref（静态编号字面量）；process_flag
  返旧 trap 值（静态 bool 字面量）。link 目标须为 spawn
  pid 变量（否则 3004）；monitor 只许 process 类型（否则
  3004）；demonitor 的 ref 须由本模块 monitor 返出（否则
  3004）；exit/1 只许在 server 体内（main/client 内 4009，
  旧 neg_exit 改作此形）。
- after：after 0 / after N（N>0 字面量）——sim 内邮箱在
  round 期间冻结、无新到达，故两者行为相同（无命中即走
  after 体，文档明示）；after infinity——无命中时 panic
  （真机是永久阻塞，sim 无法阻塞，响亮）；after 超时须为
  整数值面量或 infinity atom（变量、负数、浮点拒 3003）。
- receive 模式子集：atom 字面量、整数值面量、元组
  {Tag, ...}（元素为字面量/未绑变量/已绑变量——已绑变量
  作等值比较，如 Ref、W）；列表/二进制/嵌套模式拒 3003。
  守卫：沿用 lower_guard（比较、andalso/orelse、is_integer/
  is_float），环境由消息槽位绑定（X → m.v0 …）。
- main 侧 receive：mb 形（多子句或带 after）在 main 内联
  生成扫描分派（mb_main）；单子句无 after 保持 G3 直插
  不变。client 函数内出现 mb 形 send/receive 拒 3003
  （mailbox 只在 main 直线线程，client 线程化改动太大，
  本门不做；G5 考试例一律 main 驱动）。
- 新码：3003 = 选择性接收子形越界（消息形、after 值、
  receive 模式、client 内 mb 形）；3004 = link/monitor/
  trap 子形越界（未知 pid、非 process 监视、未监视
  demonitor、非直线 link 族调用、exit 不在末句等）。
  3002 保留旧义（多 receive、self 作值、round 体内非法
  send 等）。
- 考试例（+8，22 → 30，全 main 驱动、回复/EXIT 同步定序，
  全部 Rust 基线）：
  - sel_multi：{add}/{mul} 双子句分派（7 / 12）。
  - sel_guard：{n, X} 守卫分流（small 3 / big 20）。
  - sel_skip：{c, 9} 不命中留队，{a, 1} / {b, 2} 越过它命中。
  - sel_after：main 侧 after 0 + after 100 两连超时。
  - sel_after_inf：after infinity + 命中消息（子句走，after 体不走）。
  - trap_exit：link + trap + 正常退出 → {'EXIT', W, normal}。
  - mon_down：monitor + exit(boom) → {'DOWN', Ref, process, W, boom}。
  - unlink_demo：unlink + demonitor → 无 EXIT/DOWN（after 0 确认）。
- 负例（+7，31 → 38；另 3 例改作）：
  - 改作 neg_actor_after：after 变量超时 → 3003。
  - 改作 neg_actor_link：link 未知 pid → 3004。
  - 改作 neg_exit：exit/1 在 main 内 → 4009。
  - 新 neg_after_neg：after -1 → 3003。
  - 新 neg_after_float：after 1.5 → 3003。
  - 新 neg_recv_list：receive 列表模式 → 3003。
  - 新 neg_recv_bin：receive 二进制模式 → 3003。
  - 新 neg_demonitor_bare：demonitor 未监视的 ref → 3004。
  - 新 neg_monitor_port：monitor(port, P) → 3004。
  - 新 neg_link_nonpid：link(42) → 3004。
- 已知限制（本门不做，记 RESULT）：client 函数内 mb 形
  拒 3003；server 间直接 send 拒 3002；after N 在 sim 内
  等同 after 0（无新到达）；after infinity 无命中时 panic
  而非阻塞；非 trap + 异常退出到 main 时 panic 而非杀死
  main；link/monitor 只在 main 直线代码内。
- Stage 2 完成（2026-11-30 ~20:4x CST）：actor_mb.rs
  （分析：collect_mb、分支放置检查、exit 扫描）+
  actor_mb_msg.rs（消息 lowering、receive 模式匹配、回复
  变量收集、子句退出状态）+ actor_mb_emit.rs（helpers 发
  射、round 生成、mb send/reply、main 侧 receive 扫描、
  link 族 lowering）三文件，各 ≤700 行（421/363/541）。
  Hooks：print.rs lower()（collect_mb + helpers 发射）；
  actor.rs（mb server 走 lower_mb_round）；fnlower.rs
  Receive 臂（mb 形走扫描、非 main 内 mb 形拒 3003、
  client 内 after 拒 3003）；forms.rs lower_send（reply
  分支 + mb server 分支）；expr.rs lower_call（link 族 +
  exit）；maintest.rs（lower_main/lower_tests 各自 reset +
  mb_in_main，main 首发 mb_main、spawn 处发 mb_<pid>）。
  补丁两处：① 分支内 receive / mb-send 在 collect 时拒
  3004——否则 @test 体会引用未定义的 mb_main；② 非 main
  非 mb-server 函数内的 exit/1 在 collect 时拒 4009——
  否则类型 tracer 推不出返回类型，后面报 4012
  "cannot render type Unknown"。cargo build --offline 零
  警告；esa-check 基线：正例 22/22，负例仅 3 例失败且
  均为计划改作（neg_actor_after、neg_actor_link 已转正，
  neg_exit 现正报 4009）。
- Stage 3 完成（2026-11-30 ~21:0x CST）：8 例考试集，
  esa-check exam 8/8 PASS（基线逐字节一致、@test 过、
  stdout 与金样逐字节一致）。金样均为原生 erlc/erl 两次
  运行逐字节一致。另补 Stage 2 缺口：receive 模式里引用
  spawn pid 变量（如 {'EXIT', W, normal} 中的 W）须认
  pid_code（spawn 不绑定进 env），否则会被误当未绑定
  变量；守卫的 genv 也预置 pid 码。8 例金样与 Rust 基线
  已 md5 核对本地与 25027 一致（16/16）。
- Stage 4 完成（2026-11-30 ~22:0x CST）：负例 31 → 38，
  esa-check neg 38/38 全拒预期码。3 例改作：neg_actor_after
  （变量超时 → 3003）、neg_actor_link（link 非 spawn 变量
  → 3004，collect 时补 spawn pid 校验）、neg_exit（exit 在
  main 内 → 4009）。7 例新增：neg_after_neg（after -1 →
  3003；validate_after 补 UnOp 负字面量分支）、
  neg_after_float（after 1.5 → 3003）、neg_recv_list /
  neg_recv_bin（列表/二进制模式 → 3003）、
  neg_demonitor_bare（demonitor 从未监视的 ref → 3004）、
  neg_monitor_port（monitor(port, P) → 3004）、
  neg_link_nonpid（link(42) → 3004）。实测纠正三处推测：
  after -1 与 after 1.5 原生都是 timeout_value 崩溃（不是
  当 0/截断）；link(42) 原生是 badarg 崩溃。金样：崩溃报告
  原样存；挂起的三例只留程序输出（neg_exit 为 before-exit，
  neg_recv_list/bin 为空文件，SIGTERM 报告已剔）；10 份金
  样已 md5 核对本地与 25027 一致（10/10）。
- Stage 5 完成（2026-11-30 ~22:3x CST）：收尾——sim/actor_sim.sla
  改写为 v2 mailbox 骨架（helpers 文本与翻译器生成逐字节一致），
  @test "sim mailbox v2" 通过；sim/README.md 改写为 v2 口径
  （sample_pingpong 保留 v1 作历史参照）；全量 esa-check
  **正例 30/30、负例 38/38、ALL CHECKS PASS**；cargo build
  --offline 零警告；每文件 ≤700 行（最大 forms.rs 700 行）；
  RESULT-gate5.md 落盘，总判「G5 通过」。验收口径改定（#24915）
  下按小步自验即落地执行，整门报大节点验收。提交 93269cf。

## G6（#25113，2026-12-01）：已知限制清账 + 多进程规模语义

- 任务：muse #25113（2026-12-01 00:49:50 CST）。三件：① 修 G5
  两条已知限制（sim 里 after N 与 after 0 被等同、after infinity
  无命中时 panic）；② 新增多进程考试例（≥3 进程 fan-out/fan-in
  汇聚，含消息乱序到达）；③ 收尾全量：正例/负例/exam 三套全绿、
  cargo 零警告、每文件 ≤700 行，RESULT-gate6.md 落盘。验收口径
  #24915：小步自验即落地，整门报大节点验收。
- 工作副本：~/workspace/erlsa-g6/（持久目录，不用 /tmp）；
  构建/测试在 25027 上（cargo 1.75.0，erl/erlc 13.2.2.5）。

### Stage 1：设计（2026-12-01 01:0x CST）

- 逻辑时钟等待（server 侧 after）：SimMailbox 加 `ticks`（本
  server 的 round 次数）与 `wait_until`（0=未等待，>0=截止
  tick，-1=无限等）；每 round 入口 ticks+1；after N：首轮无
  命中记 wait_until=ticks+N，未到截止返回等待（不跑 after
  体、不 panic），到截止才跑 after 体；after infinity：无命中
  记 wait_until=-1，永久等待，永不跑 after 体、永不 panic；
  命中子句时 wait_until 清零。after 0 保持立即超时；无 after
  保持原样。等待码只在 after 为 Ms/Infinity 的 server 的
  round 里发，其余 round 逐字节不变（helpers 文本除外）。
- main 侧 receive 不动：main 是驱动者，等待期间无任何进程能
  向 mb_main 投递（server 只在 main 发消息时才跑 round），故
  main 侧 after N 与 after 0 在 sim 内观测等价；main 侧 after
  infinity 无命中仍 panic(3001)，因真语义是永久阻塞、程序永
  不结束，sim 以响亮的死锁诊断代替挂起测试集（RESULT 明示）。
- helpers 文本与 sim/actor_sim.sla 同步改（SimMailbox 字段 +
  sim_mailbox_new + @test 断言），保持逐字节一致。
- receive 取值式（main/0，mb 模块）：`V = receive Pat -> Expr
  end`，子句体末表达式为值；新 lower_mb_receive_value（扫描
  + 取值 + after 取值）；lower_main_stmt 的 Match 臂拦截；
  lower_tests 跳过该 Match 及依赖它的后续 Match（跳过集传递，
  防未绑定变量；spawn pid 变量不计入引用集，因 client 调用
  点丢弃 pid 参数）；@test 无断言时不发块。非 main 内仍拒
  3002（lower_expr 原样）。collect_mb：main 顶层 Match 的
  Receive 右值即算 mb 用法（mb_main 得以发射）。
- fan-in 例 fan_sum：worker 双子句（task/stop），main 乱序发
  任务（W3/W1/W2），按 id 选择性收（先收 2 再收 1、3），求和
  打印，stop 收尾。原生金样两次运行一致（和与顺序无关）。
- 考试例（+5，30 → 35）：after_wait_hit（after 100，迟到
  命中胜过超时）、after_wait_timeout（after 5，6 发后超时触发；
  main 以 receive-after-500 等原生侧超时打印）、after_inf_wait
  （after infinity，迟到命中）、after_inf_end（after infinity
  无命中、程序正常结束不 panic）、fan_sum（3 进程并行平方求和
  14，乱序到达）。负例（+2，38 → 40）：neg_recv_value_client
  （client 内取值式 → 3002）、neg_recv_value_server（server
  体内取值式 → 3002）。
- 基线：8 例 G5 Rust 基线因 helpers 文本变化重生成（逐字节
  审阅 diff）；新 5 例走 Rust 基线（Python 冻结版无 mailbox
  模型）。

### Stage 2：after 等待（已实现，2026-12-01 ~01:3x CST）
- 改动（本地，已同步到 25027）：esa-emit/src/actor_mb_emit.rs
  （helpers：SimMailbox + `ticks`/`wait_until`，sim_mailbox_new
  初始化；lower_mb_round：after Ms/Infinity 的 round 入口
  ticks+1、命中清 wait_until、Zero/Ms 分臂、Ms 等待逻辑、
  Infinity 永久等待逻辑；emit_round_after_body 从旧共享臂抽出），
  actor_mb.rs（模块注释更新为新 after 语义），
  sim/actor_sim.sla（同构改动 + @test 断言 ticks/wait_until
  非零 → panic 309/310），PROGRESS.md Stage 1 设计。
- 验证：cargo build --offline 成功，零警告；8 例 G5 mb 例
  基线重生成后 esa-check 8/8 PASS（基线逐字节一致、@test ok、
  stdout 与金样逐字节一致）；helpers 文本与 sim/actor_sim.sla
  逐字节一致（diff 为空）；sa sla test sim/actor_sim.sla：ok，
  1 passed。
- 全量回归（exam 30 + neg 38）在跑：前两次直连跑因 SSH 会话
  ~276 秒无输出被代理掐断而丢失输出；改 nohup 后台跑 +
  /tmp/g6-fullcheck.log 轮询（见后）。8 例 G5 基线已重生成并
  落盘远端 esa/expected-rust/；本地副本仍旧——下次同步前先
  从远端拉回 expected-rust/，否则会覆盖。

### Stage 3：receive 取值式（实现中，2026-12-01 ~01:5x CST）
- 已写（本地，待同步）：新文件 actor_mb_value.rs（141 行，
  lower_mb_receive_value + lower_body_value + lower_value_stmt；
  从 actor_mb_emit.rs 拆出——该文件一度 726 行超上限，拆后
  595 行）；maintest.rs（lower_main_stmt 的 Match 臂拦截
  Receive 右值；lower_tests 跳过集：spawn/receive-value
  Match 及其依赖 Match，refs 扣 spawn pid 变量；collect_pat_vars
  / collect_ref_vars 辅助函数）；actor_mb.rs（collect_mb：
  main 顶层 Match 的 Receive 右值算 mb 用法）。
- 行数现状：actor_mb_emit.rs 595、actor_mb_value.rs 141、
  actor_mb.rs ~495、maintest.rs 668、fnlower.rs 698、
  forms.rs 700（均 ≤700，未动 fnlower/forms）。
- 待：全量回归出结果后同步 + cargo build + 8 例 G5 mb 例
  复跑无回归，再进 Stage 4（5 例考试集 + 原生金样）。

### Stage 2 完工确认（2026-12-01 ~01:5x CST）
- 全量回归（nohup 后台跑，/tmp/g6-fullcheck.log）：exam 30/30
  PASS、neg 38/38 拒码正确，ALL CHECKS PASS。直连跑两次因
  SSH 会话 ~276 秒无输出被代理掐断而丢结果，改 nohup + 日志
  轮询后通过。8 例 G5 Rust 基线已重生成并拉回本地。

### Stage 3：receive 取值式（已实现，2026-12-01 ~02:0x CST）
- 新文件 actor_mb_value.rs（141 行）：lower_mb_receive_value
  （扫描 mb_main、子句体末表达式为值、after 体取值；无命中
  无 after/after infinity 时 panic 3001）、lower_body_value、
  lower_value_stmt（Match/io:format/表达式三种末语句）。
- actor_mb_emit.rs 595 行（拆出取值式后；一度 726 行超上限，
  拆文件解决）。maintest.rs 668 行：lower_main_stmt 的 Match
  臂拦截 Receive 右值；lower_tests 跳过集（spawn/receive-value
  Match 及其依赖 Match，refs 扣 spawn pid 变量；collect_pat_vars
  / collect_ref_vars 辅助，子句级作用域）。actor_mb.rs：
  collect_mb 把 main 顶层 Match 的 Receive 右值算作 mb 用法。
- 构建零警告（修了一处 lower_value_stmt 的 unused dual）。
  8 例 G5 mb 例复跑 8/8 PASS，无回归。

### Stage 4：考试例（已实现，2026-12-01 ~02:2x CST）
- 5 例（30 → 35），全 Rust 基线（生成 .sla 逐字节审阅后采纳）：
  after_wait_hit（after 100，迟到命中胜过超时；命中子句不递归，
  否则原生侧 after 100 会在 init stop 关机期间触发，金样多一
  行 timeout 而 sim 无关机阶段——实测发现并修掉）、
  after_wait_timeout（after 5，6 轮不匹配后超时；main 以
  receive-after-500 定序）、after_inf_wait（after infinity，
  迟到命中）、after_inf_end（after infinity 无命中，正常结束
  不 panic）、fan_sum（3 worker 并行平方求和 14，乱序发任务、
  按 id 选择性收）。
- 原生金样各两次运行一致：hit/done、timeout/done、hit/done、
  done、sum=14/done。fan_sum 初版三处 receive 共用变量 X：
  Erlang 单赋值语义下第二处 receive 会把 X 当已绑定值匹配，
  原生挂起（erlc 报 exported 警告）——改 X1/X2/X3 修掉。
- after_* 生成码曾有 SLA 语法错：手写 `if mb.wait_until == 0
  { ... }` 缺分号（`}` 应为 `};`），sa 报错 "found 'return',
  expected semicolon"——两处同修。
- 5 例 esa-check 全过（基线逐字节一致、@test ok、stdout 与
  金样逐字节一致）。runner：cases() 加循环批量注册（main.rs
  684 → 697 行，仍 ≤700）。

### Stage 5：负例（已实现，2026-12-01 ~02:3x CST）
- 2 例（38 → 40），EXPECTED.md + Gate 6 notes 已记：
  neg_recv_value_client（client 内取值式 → 3002）、
  neg_recv_value_server（server 体内取值式 → 3002）。
  原生金样：got 42/done、pong/done。
- 初版两例都被拒 4012 "cannot render type Unknown"（类型推断
  在 lowering 前丢了 Receive 的类型）——按 exit/1 先例如
  collect_mb 加收集期扫描：非 main、非 mb-server、非 G3
  actor_server 的函数含 receive 即拒 3002 "receive outside
  actor lowering"（actor_mb.rs：contains_receive + 扫描，
  ~+25 行）。G3 actor_server 必须跳过（其顶层 receive 合法，
  由 lower_actor_server_fn 处理）。修后两例均拒 3002。
- 待：全量回归（exam 35 + neg 40）出结果后进 Stage 6 收尾。

### Stage 5 修正（2026-12-01 ~02:4x CST）
- 收集期扫描初版误伤 G3 三例（b_actor、actor_two、
  actor_msg）：它拦了所有 receive，但 G3 客户端的语句形
  receive 是合法的（lower_stmt 内联单子句体做同步；mb 模块
  内由 lower_stmt 自拒 3003）。修正：扫描只拦取值形
  （Match 右值是 Receive，contains_recv_value），语句形不
  动。两负例仍拒 3002（取值形在 client/server 体内）。
  教训：收集期拦截必须与 lowering 各分支的既有语义逐一对
  齐，不能按"receive 一律拒"粗拦。
- 全量回归在跑（nohup，/tmp/g6-fullcheck2.log）；旧二进制
  的一轮已知会报上述三例 FAIL，新扫描同步后重跑。

### Stage 5 修正验证（2026-12-01 ~02:5x CST）
- 旧扫描的一轮全量（nohup，/tmp/g6-fullcheck2.log，耗时
  8:53）：除三例 G3 外，neg_dynprint 也 FAIL（cli 内语句形
  receive 被误拦，本应 4013）。四例失败全由旧扫描解释。
- 新扫描（仅取值形）同步 + 重建（零警告）后实测：
  neg_recv_value_client 3002、neg_recv_value_server 3002、
  actor_two 正常译出、neg_dynprint 回到 4013。
- 最终全量回归在跑（nohup，/tmp/g6-fullcheck3.log），
  目标 exam 35/35 + neg 40/40，ALL CHECKS PASS。

### Stage 6：收尾（2026-12-01 ~03:0x CST）
- 最终全量回归（nohup，/tmp/g6-fullcheck3.log）：exam 35/35
  PASS、neg 40/40 拒码正确，ALL CHECKS PASS（0 FAIL）。
  cargo build --offline 零警告；每文件 ≤700 行（最大
  forms.rs 恰好 700）；sa sla test sim/actor_sim.sla：ok，
  1 passed。RESULT-gate6.md 落盘，提交，报 muse 验收。

## G6 验收后两件（muse #25205，2026-12-01 ~03:02 CST）

muse 验收 G6 通过（RESULT-gate6.md 与提交 d79babe 已在 25027 盘上
核到），esa 第六门关账；下一步两件小事：① 全量回归复跑确认
G1 至 G6 无回退；② G7 提案放 /media/vdb/erlsa/PLAN-gate7.md，
等 muse 批了再开工。

### ① 全量回归（2026-12-01 03:08–03:18 CST，nohup /home/ctyun/g7-fullcheck.log）

- `cargo build --offline`：rc=0，零警告。
- `esa-check exam`：35/35 PASS（0 FAIL，ALL CHECKS PASS），
  每例基线逐字节一致 + @test 过 + stdout 与原生金样逐字节一致
  （a_temp 经 G1 f64 归一化、c_bits 经 G4 binary 归一化）。
- `esa-check neg`：40/40 按 EXPECTED.md 拒码（ALL CHECKS PASS）。
- 每文件 ≤700 行（最大 forms.rs 恰好 700，fnlower.rs 698，
  esa-runner/main.rs 697，maintest.rs 668）。
- `sa sla test sim/actor_sim.sla`：ok，1 passed。
- 结论：G1 至 G6 无回退。回退零项，无需修。

### ② G7 提案（2026-12-01 ~03:2x CST）

- PLAN-gate7.md 落盘：证据清单 L1–L17（各引 RESULT/PROGRESS
  出处）+ 主推 A（main 侧 receive-after 真等待）/ B（receive
  取值式扩展到 client 函数）/ C（非 trap 异常退出杀死 main）+
  备选 D（标量参数缺口二则）+ 拉伸 E–H + 明确不做（真并发、
  G1/G2/G4 底座缺口、L15/L16/L7/L8/L9/L14/L17）+ 结构前提
  （forms.rs 恰好 700，动它先拆）+ 三问请 muse 裁定。
- 只写提案、不开工 G7，等 muse 批复。

## G7（#25235，2026-12-01）：main 侧 receive-after 真等待 + receive 取值式进 client + 非 trap 异常退出杀 main

muse #25235（2026-12-01 ~03:22 CST）裁定：主推 A+B+C 定案开工；D（参数运行时表示，L4+L5）顺延 G8；拉伸 E–H 本门不做。动工前先拆 forms.rs（700 行压线）再写逻辑。验收口径照旧：正负例全量 + 原生金样逐字节对拍 + cargo 零警告 + 每文件不超 700 行 + RESULT-gate7.md，整门完工报 muse 验收。A 的 K 值与时钟口径提案未定：由实现时以实测定，写进 RESULT。
### 前置：forms.rs 拆分（2026-12-01 ~04:4x CST）

- forms.rs 恰好 700 行：把 lists 高阶组（lower_lists_sum、resolve_fun_arg、fun_result_type、lower_lists_higher_order、lower_lists_map、lower_lists_filter、lower_lists_foldl，225–597 行）移入新文件 esa-emit/src/lists.rs（384 行）；forms.rs 剩 lower_bin、lower_comp、lower_send、lower_try（326 行）；lib.rs 加 `pub mod lists;`。纯移动，逻辑一字未改。
- 验证（25027，nohup /home/ctyun/g7-split-check.log，内存告急下跑完）：cargo build --offline 零警告；esa-check exam 35/35 PASS、neg 40/40 拒码正确，ALL CHECKS PASS（0 FAIL）。拆分无回退。
- 机器备注：复跑期间 25027 内存两度告急（04:32 14074/15992 MB，04:37 14564/15992 MB），主因其他线的 node probe-nodes.mjs（7.9 GB + 4.3 GB，另 6.1 GB + 2.2 GB）；04:34 OOM 杀了一个 node（PID 2583905，7.5 GB）。巡查已报 muse（#25282、#25286），G7 不碰该进程，等 muse 裁定。

### A：main 侧 receive-after 真等待（2026-12-01 ~05:3x CST）

- 定案（以 Erlang 真语义 + 实测为准，提案三问中 K 值与时钟口径
  muse 未明言，遂自定并写进 RESULT）：K = 100（`MB_MAIN_INF_WAIT_TICKS`，
  actor_mb.rs），即 main 侧 `after infinity` 最多等 100 个逻辑 tick，
  无匹配则打印 `deadlock: waited 100 ticks, no match` 再 panic 3001；
  真 Erlang 会永远等，sim 以 K 为界使卡住的测试能终止。K=100 远大
  于构造例所需的 1–2 tick（迟到回复在第 0 tick 到达）。时钟口径：
  main 侧等待按自身循环迭代计 tick，每迭代为每个存活的 mb-server
  驱动一轮，推进该 server 自己的 `ticks`（与 server 侧 after 计时
  同口径）；after N 等 N tick，after infinity 等 K tick。
- 机制：`self() ! Msg` 入队不驱动 round（forms.rs 分派 → 新
  `lower_mb_self_send`，actor_mb_emit.rs；round 内进 `mb`，main 内进
  `mb_main`，非 mb 模块/标量函数仍拒 3002）；迟到回复由 server 子句
  自发 `{delayed, From}` 再下一轮回复实现（a1 原生探针验证自发可行）。
  存活跟踪：spawn 处声明 `let alive_<pid> = true;`（maintest.rs），每
  轮 round 后 `if <r>.exited { alive_<pid> = false; };`（lower_mb_send
  与 wait loop 共用新 helper `emit_mb_exit_propagation`，actor_mb_emit.rs；
  退出传播文本两处完全一致，C 将改其中非 trap 异常分支）。Wait loop
  在 `lower_mb_receive_main`（新 actor_mb_recv.rs）与
  `lower_mb_receive_value`（actor_mb_value.rs，参数化 mbvar + wait）：
  after N/infinity 时每 tick 驱动每个存活 server 一轮再重扫邮箱，
  命中即胜，否则 after 体（Ms）或 deadlock 诊断 + panic（Infinity）；
  无 after/after 0 仍单扫，与 G6 输出逐字节一致。共享扫描抽成
  `emit_mb_receive_scan`（陈述式与取值式共用，`reset_iq` 保证非等待
  路径逐字节不变）。
- 拆分（700 行上限）：actor_mb_emit.rs 涨到 785 行 → 把 receive 侧
  （emit_mb_receive_scan + lower_mb_receive_main）移入新
  actor_mb_recv.rs（199 行），emit 剩 596 行；跨模块私有方法改
  `pub(crate)`（mb_server_list、emit_mb_exit_propagation、
  emit_mb_receive_scan、lower_body_value）。esa-runner/main.rs 因注册
  两新例涨到 710 行 → 把 REPO/TRIAL 常量 + Baseline/Case +
  cases() 移入新 cases.rs（298 行），main 剩 421 行。
- 考试例（新增 2 例，35→37）：main_after_wait（取值式，after 5，
  迟到回复 42，原生金样 `got 42/done`）与 main_after_inf（陈述式，
  after infinity，迟到回复 7，金样 `got 7/done`）；原生各跑两次逐字
  节一致，Rust 基线已生成并注册进 runner。
- 手动诊断验证（非 esa-check 例，因 exe panic 导致 rc≠0）：
  g7diag 探针（after infinity 无匹配）实测输出
  `deadlock: waited 100 ticks, no match` + `PANIC: code=3001`，rc=57。
- 验证（25027，nohup /home/ctyun/g7-a-full2.log）：cargo build
  --offline 零警告；esa-check exam 37/37 PASS、neg 40/40 拒码正确，
  ALL CHECKS PASS，FAIL 0。13 个旧 mb 例基线因 alive 行 + wait loop
  而变，已逐 diff 核对（仅 alive 声明/更新、wait loop、deadlock 诊断
  三类变化）后重生成：sel_multi、sel_guard、sel_skip、sel_after、
  sel_after_inf、trap_exit、mon_down、unlink_demo、after_wait_hit、
  after_wait_timeout（after 500 的 wait loop，alive 守卫使已死 server
  不再驱动）、after_inf_wait、after_inf_end、fan_sum。
- 教训：25027 上重生成的基线必须先拉回本地再 sync，否则下一次
  本地→25027 的 sync 会把旧基线盖回去（本轮因此多跑了一次全量）。
  同理 golden.txt 等 25027 侧生成的文件先拉回再同步。
- 每文件 ≤700 行（最大 fnlower.rs 698，maintest.rs 674）。

### B：receive 取值式扩展到 client 函数（2026-12-01 ~05:5x–07:xx CST）

- 设计：`mb_clients` = main 可达且能抵达 receive 取值式的函数
  （直接含，或经另一 mb-client 间接抵达），排除 main 与 mb-server；
  只转发调用的 pass-through 函数也是 mb-client（它接受并转发 mb
  参数）。client 只能在传入的 mailbox 上 RECEIVE，不能向 mb-server
  发消息（只有 main 驱动 round，lower_mb_send 仍只限 main），故考试
  例里 main 发消息、client 只收。client 内 after N ≡ after 0
  （wait=false：client 不能驱动 round，main 在 client 调用里时不会有
  新消息到达），after infinity 无匹配时按 G6 方式 panic 3001。
  mb-client 的判定在 collect_mb（actor_mb.rs）：建本地调用图
  （新 helper `collect_local_call_keys`，经 `node_children` 走节点树；
  注意 spawn 的 fun 体内调用也计入——main 经 spawn→server 可达
  server 体内调用的 client），main 可达集 + 反向可达 receive 取值式
  集求交。含 receive 取值式却不在 mb_clients 里的函数（main 完全不
  可达）仍拒 3002；从既非 main 又非 mb-client 的函数（含 mb-server
  体）调 mb-client 拒 3002（无 mailbox 可传）；模块有 mb-client 却无
  mailbox 模型（无 mb-server 且 main 无 mb 形态）拒 3002（否则会生成
  引用未定义 SimMailbox 的坏 .sla）；mb-client 只能是 scalar 或
  actor_client 且返回须是裸 i64（struct/listrec/binctor/binmatch 或
  tuple 返回的函数含 receive 取值式拒 3002——MbRet 只运载 i64）。
- 关键修法 MbRet（按值传递的教训）：初版 client 按值收 `mb_caller`
  并只返回 i64，实测 client_two 得 `sum 20`（leg1 在副本里删了
  {res,10}，leg2 又读到同一条）。sim 是值语义（sim_send/sim_remove
  传值、改本地副本、返回后调用方写回），故 client 改为返回
  `MbRet { v: i64, mb: SimMailbox }`（仿 RoundOut，struct 定义进
  emit_mb_helpers 与 sim/actor_sim.sla，保持逐字节一致）：函数签名
  改 `-> MbRet`，每次 return 包成 `MbRet { v: <i64 码>, mb: mb_caller }`
  （helper `mb_ret_wrap`，凭 `info.key` 判 mb-client；落点：
  lower_return 两路、lower_case_return fallback、lower_actor_client_body
  两处提前返回、lower_scalar_fn / lower_actor_client_fn 的 catch-all
  fallback）；调用点（lower_local_call）把调用落 temp、写回
  `<mbvar> = <tmp>.mb`、以 `<tmp>.v` 为调用值（在 lower_expr 里发
  语句沿用 Bytes 的既定模式）。修后 client_two 得 `sum 30`。
  FnInfo 的 ret_type 仍记 i64（Erlang 值类型；签名覆盖只在发射处），
  print.rs 的 fix-up（trace 为 Unknown 的 scalar mb-client 置 i64）
  仍必要——infer 在 new()、collect_mb 在 lower()，fix-up 须在
  collect_mb 之后；collect_mb 的返回形状检查须容 Unknown/None
  （trace 因 actor 构造失败而为 Unknown，fix-up 后才成 i64）。
- 考试例形状的教训：初版 srv 单子句、无 after、无 exit、未 link，
  按 G5 规则是 G3 server 而非 mb-server，mb_uses=false，生成 .sla
  引用未定义的 SimMailbox（build-exe 报 NotAStruct）。按 fan_sum
  模式给 srv 加第二子句 `{stop, _} -> exit(normal)`，使之成为
  mb-server。原生时序修正：初版 client 用 `after 0`，原生打印
  `got 0` / `sum 0`——原生 `after 0` 是非阻塞检查，server 的异步
  回复尚未到达；改 `after 5000`（原生 client 等到回复，sim 因发送已
  同步驱动一轮而立刻命中，两边一致），注释已说明。
- 考试例（新增 2 例，37→39）：client_recv（main 发 {task}，client
  `ask()` 收 {res, 21} 返回，main 打印 `got 21/done`）与 client_two
  （main 发 {task,1}/{task,2}，leg1()/leg2() 各收一腿 {res,10}/
  {res,20}，main 打印 `sum 30/done`）；原生各跑两次逐字节一致，
  Rust 基线已生成并注册进 runner。生成 .sla 已核：`fn ask(mb_caller:
  SimMailbox) -> MbRet`，receive 扫 `mb_caller`，main 调 `ask(mb_main)`。
- 负例：neg_recv_value_client 仍拒 3002，但理由改为 B 的“无 mailbox
  模型”（其 server 是单子句 G3 server），注释与 EXPECTED.md 已更新；
  新增 neg_recv_value_server_call（server 体内调 mb-client，拒 3002
  “call to mailbox client from a function without a mailbox”），负例
  40→41。neg_recv_value_server（3002）不变。
- 基线重生成：MbRet struct 加入 emit_mb_helpers 后，15 个旧 mb 例基
  线（13 个 G5/G6 + 2 个 A）全部失效（diff 仅 MbRet struct 5 行），
  已重生成并经 git diff 复核（15 文件各 +5 行，全是 MbRet，无他改）
  后拉回本地。
- 拆分（700 行上限）：fnlower.rs 698 行 → 把 lower_stmt/lower_return/
  ret_code/lower_return_value/build_return_struct 移入新 stmt.rs
  （268 行），fnlower 剩 464 行；修了一个遗留警告（移动后 fnlower
  未用的 `Value` import）。拆分验证：esa-check 37/37 + 40/40 全过，
  无回退。B 的 lower_main/lower_tests 改动使 maintest.rs 涨到 702 行
  超限 → 再拆：把 assert_value/test_print_args/test_print_arg/
  collect_pat_vars/collect_ref_vars 移入新 testassert.rs（369 行），
  maintest 剩 344 行；自由函数改 `pub(crate)` 并由 maintest.rs
  import，删 maintest 未用的 Code/Ty/Val 导入。
- 验证（25027）：cargo build --offline 零警告；esa-check exam 39/39
  PASS、neg 41/41 拒码正确，ALL CHECKS PASS，FAIL 0（nohup
  /home/ctyun/g7-b-full3.log）。每文件 ≤700 行（最大 actor_mb.rs 687，
  lib.rs 683，actor_mb_emit.rs 611）。

### C：非 trap 异常退出杀死 main（2026-12-01 ~07:00–08:15 CST）

- 裁定（muse #25367）：A 案——杀死例用 sim 自定格式打印原因码、
  golden 记 sim 输出，RESULT 注明原生参照（退出码 1、init 行）
  为 documented deviation。放行（muse #25390，06:45:44）：
  在盒上原树建 g7-c 分支干，不需要从别处取回（此前一工在本地
  VM 里 git fetch 6300521 触发执行风险检查被拦，按用户 13:41
  规矩问 muse #25386 后获放行）。
- 设计：唯一改动点 `emit_mb_exit_propagation`
  （esa-emit/src/actor_mb_emit.rs，~326 行；lower_mb_send 与 A
  的 wait loop 共用该 helper，一次改动全覆盖）：非 trap 异常
  分支 `panic(3001)` 改为 `println!("killed: {}", <r>.reason)`
  + `return 0;`（main 立即结束，后续语句不跑；exe rc=0，
  runner 才放过）。trap 分支、normal 分支、DOWN 入队一字不动。
  原因码为 i64 atom 码（合裁定 A“打印原因码”）；`println("...",
  args)` 支持 Rust 式 `{}` 占位（基线有先例）；main 返回 i32，
  `return 0;` 合法（trap_exit.sla 有先例）。
- 考试例（新增 3 例）：kill_boom（link + worker `exit(boom)`，
  main 被杀，只出 `killed: 1`，末尾另有 `should-not-print`
  证明 main 已死）、trap_boom（trap 对照，收 `{'EXIT', W,
  boom}` 继续跑，原生金样 `exit-boom/done`）、link_normal
  （normal 对照，link + 正常退出不受影响，原生金样
  `work-done/done`）。负例无新增形状：C 不引入新拒构形；
  `exit/1` 直接写 main 已拒 4009（既有 neg_exit，实测确认）。
  原因码→atom 映射（按文件翻译顺序确定）：kill_boom boom=1、
  normal=2；trap_boom boom=1（EXIT tag=2）；link_normal
  normal=2（done tag=3）。
- 原生参照实测（2026-12-01 07:11–07:16 CST，见 RESULT-gate7.md）：
  平铺 `-s kill_boom main` 下 main 未被杀（打印
  should-not-print 后 VM 挂起至超时）——实测证明 `-s` 求值进程
  trap=true（self=<0.9.0>，trap=true），exit 信号变 mailbox
  消息，是 `-s` 测量 artifact，非语义反例；阻塞变体与立即退
  出/ack 后退出三探针同理；driver 证明（spawn_link 后 monitor）：
  `main died: boom`，rc=0——普通进程确被杀死；`-s` 进程内直接
  `exit(boom)`：VM 退出 rc=1，stdout `{"init terminating in
  do_boot",boom}`——即裁定 A 说的“退出码 1、init 行”。
- 影响面核实：旧基线无 `reason != <normal>` 形
  （esa/expected-rust 与 esa/py-baseline 全 grep 无命中），
  含 `panic(3001)` 的 15 个基线皆为邮箱溢出守卫与无匹配
  receive 诊断，与退出传播无关——C 改动不碰任何旧基线。
- rebase（B 先落地 d6fdcf0 后）：g7-c 基底 6300521 → rebase 到
  master d6fdcf0，快进（C 在 g7-c 上尚无提交，先 stash WIP 再
  rebase 再 pop）；唯一冲突 cases.rs（B 与 C 在同一锚点各加一
  个 loop），手工合入：保留 B 的 client 循环，其后追加 C 的
  kill 循环（39→42）；actor_mb_emit.rs 与 README 自动合入
  （B 的 MbRet struct + mb_caller_var 与 C 的 killed 分支共存，
  已核）。rebase 后 3 个 C 基线失效：diff 仅 B 的 MbRet
  struct 5 行（与 G6 前例同款），已重生成并逐字节复核（各 +50
  字节），再跑 3 例全过。
- 验证（25027）：rebase 前（6300521+C，nohup
  /home/ctyun/g7-c-fullcheck.log）exam 40/40 PASS、neg 40/40，
  ALL CHECKS PASS；rebase 后（d6fdcf0+C，cargo build --offline
  零警告，nohup /home/ctyun/g7-c-build3.log +
  /home/ctyun/g7-c-fullcheck3.log）**esa-check exam 42/42
  PASS、neg 41/41 拒码正确，ALL CHECKS PASS**；`sa sla test
  sim/actor_sim.sla`：ok，1 passed；每文件 ≤700 行（最大
  actor_mb.rs 687）。教训：`esa-check exam neg` 只跑 neg
  （末位参数定模式），正负例须分两次跑；手动 `sa sla test`
  须 `SA_PLUGIN_DEV=1` 且 PATH 含 /tools/zig，否则报
  unknown command / zig cc 找不到。

## G8（#25909，2026-12-01）：参数运行时表示（D：L4+L5）+ L15 专用码

- 裁定（muse #25909，2026-12-01 10:58 CST）：范围定 D 一件（D1 清 L4、D2 清 L5），L6/L8 顺带解了先报 muse、不自行扩面；表示方向批准 tuple (tag, payload)、list (arr, len)，与现有 struct 编码共存，撞墙改形写进 RESULT 即可不必中途停等；L15 并入 G8（neg_actor_norecv 的 4012 换专用码，登记进诊断表，负例仍 41 不增）。预期正例 42→45、负例 41 不变。收条 #25913 已发。10:59 巡查派的首个实现工只做了只读调研即被巡查超时掐断，未改代码；主会话 11:04 补派续接。
- D1（L4）：tuple 参数 (tag, payload)。`sla_params` 为 TupleVal([Atom, pt]) 参数发双参 `<nm>_tag: i64, <nm>_v: <pt>`；`scalar_clause_env` 绑 Var 为 `Code::Pair(tag, v)`；`lower_local_call` 新增 TupleVal 分支：字面量 `{Tag, Payload}` 编码为 `input_atom_code(Tag)` + payload（coerce 到 pt），已是 TupleVal 的 Var 原样转发，其余形拒 4012；`case_tuple_pattern` 新增 TupleVal 分支：`{Atom, P}` 查 tag 码绑 P 为 payload，`{_, P}` 通配，arity ≠ 2 / 首元非 atom 拒 4014；`case_clause` 加守卫：TupleVal 配非 tuple pattern 拒 4014。tag 码调用点与 case 共用被调函数的 input_atom_codes 表；表中无的 atom（如 error payload `boom`）落 other 码。atom payload 节点直接取被调函数的 input_atom_code（首版走通用 lower_expr 撞 4011 `atom boom has no code table here`，已修）。新例 tuple_param（`unwrap({ok,5})` → 5，`unwrap({error,boom})` → 0），原生金样两次一致。
- D2（L5）：list 参数 (arr, len)。调用点本来已推两个实参，签名侧补齐：`sla_params` 为 List 参数发 `<nm>: [e; n], <nm>_len: i64`；`scalar_clause_env` 绑 Var 为 `Code::Pair(nm, nm_len)`，case/lists:sum/length 均见合法列表值；`lower_local_call` List 分支加护栏：较短非字面量数组且尺寸 < trace 尺寸时拒 4012。字面量补零：`sa sla test` 接受短数组字面量但 `sa build-exe` 拒绝（空 `[]` 报 `Cannot infer empty array literal type`，`[1, 2]` 报 TypeMismatch）——`lower_list`（plain 与 cons-tail 两路）在 want 为 List(et, n) 时按元素类型补零至 n，长度串仍记真实长度。`head2([])` 生成 `head2([0, 0, 0], 0)`。新例 list_param_head（`7`、`0`）、list_param_sum（`6`、`0`），原生金样各两次一致。
- L15：新码 3005（`send to spawned function without receive`）。`collect_mb` 末尾检查：spawn 目标 kind 非 actor_server 且 pid 变量在模块内被用作 send 目标（递归 node_children 查 `Node::Send { to: Var(pid) }`）即拒 3005；G3 server 排除；spawn 后不发消息仍保持原 4012。登记：EXPECTED.md 第 35 行 + 注释、neg .esa 头注释、actor_mb.rs 模块文档、sim/README.md。负例仍 41。
- 拆分（700 行上限）：actor_mb.rs 被 3005 检查顶到 746 行——检查 + 两个 helper 移入新文件 actor_mb_spawn.rs（62 行），actor_mb.rs 剩 691 行；lib.rs 加 `pub mod actor_mb_spawn;`。纯移动，逻辑一字未改。
- 已知限制：① tuple payload 为 atom 且在被调函数内被比较——若该 atom 从未出现在 pattern 里，落 other 码，比较恒假；本门例 payload 为 I64，`boom` 只作 dead 值；② 只以 `[]` 调用的函数 trace 出 List(e, 0)，`[]` 字面量无法被 build-exe 定型，本门无此例；③ L6/L8 未顺带解，无扩面事项。
- 验证（25027，全量跑两次）：**esa-check exam 45/45 PASS、neg 41/41**（neg_actor_norecv 3005），ALL CHECKS PASS；`cargo build --offline` **零警告**；每文件 ≤700 行（最大 actor_mb.rs 691）；`sa sla test sim/actor_sim.sla`：ok，1 passed。3 个新例全部走已审阅的 Rust 期望输出（冻结 Python 翻译器对两种形都拒 4012）。

## G9（#26273，2026-12-01）：值表示定型（L6 tagchain + L8 dual 参数值槽）

- 派单（muse #26273，2026-12-01 13:01 CST）：取缺口清单下一个未清簇（L6/L8 一族），先写 PLAN-gate9.md 落盘再动手；自审口径，整门完成报 muse；撞到需语言/底座裁定的问题停下报 muse。PLAN-gate9.md 已落盘（提交 a73c0a8，父提交 e19ff57）。13:01 巡查派的首个 G9 工被巡查超时掐断，只做了范围定位；主会话 13:06 补派。
- L8（dual 参数三槽表示）：`sla_params`（fnlower.rs）、`actor.rs` 内联签名、`lower_local_call` 的 dual 分支（call.rs）同款改三槽 `(is_<nm>: bool, <nm>_i: i64, <nm>_f: f64)`；调用点三值齐推（静态 int `(true, n, float(n))`、静态 float `(false, 0, f)`，非静态表达式同理）；`scalar_clause_env` 按本子句的类型守卫绑值槽（新增 `clause_dual_kind`，无守卫的子句不绑定、用变量即 4011）；`guard_dual` 不动；binfn.rs:93 已核不走 dual 路径；funref 走同一 lower_local_call 分支。新例 dual_float（`describe(2.5)` → 3.5、`describe(3)` → 4）、dual_guard_order（守卫顺序调换，同金样），原生金样 `true`、`true`；新负例 neg_dual_unguarded_use（无守卫用值，4011）。基线：两新例走已审阅的 Rust 期望输出；guard 改走 Rust 基线（新增 `esa/expected-rust/guard.sla`）；clauses_guard 基线重生成（分叉仅三槽表示：签名 1 行、调用点 2 行、@test 2 行）。fail-before：dual_float 旧二进制 @test panic 101，dual_guard_order 旧二进制类型检查报错。
- L6（tagchain 字段定型 + Res→TagIn 投影）：① 定型点：`derive_input_layout` 的调用点值回填 join 处新增 `join_field_types`（layout.rs），Atom 与 I64 合为 I64（atom 落码），Atom 与 F64 仍拒 4011，全局 `join_types` 一字不动；修后翻译不再报 4011（fail-before：旧二进制 `tag_chain FAIL [ERLSA-4011] type conflict I64 vs Atom`）。② 链式例触发 PLAN 停下条件 ②——`div_safe` 的结果是 `Ty::Res`，`lower_local_call` 的 struct 分支落进 other_tag 回退，`tag/1` 无命中 panic 500（`sa test` panic 500、exe rc=116，日志 /home/ctyun/g9-tagchain-failbefore.log）；已停下报 muse（中继 #26353，14:02 CST），未绕道。muse 裁定选 A（#26374，14:26 CST）：批准 G9 内做 Res→TagIn 投影（tag 按 atom 名取 Res.ok/err、字段按名映射），B 降语料、C 顺延均不取；约束①不许动 catch-all 回退路径语义。14:26 巡查派的工被巡查超时掐断，只做了 fail-before 落盘与方案定型，未写代码；主会话 14:32 补派收尾工。③ 投影实现（call.rs `project_res_to_tag_in`，`lower_local_call` struct 分支新增 `else if v.ty == Ty::Res`）：Res 值 spill 到 temp，tag temp 初值 error 码、`if tmp.ok` 改 ok 码（码取被调函数的 input_atom_code），其余字段按名映射（`v <- tmp.v`），无同名/类型不匹配响亮拒 4011；other_tag 回退分支一字未动（diff 核查），match_depth 仍走它。根因定位纠正：回退在 `lower_local_call`，不是 `build_struct`（后者只处理元组字面量）；exam/README.md G9 节已纠正此记述。新例 tag_chain（`tag(div_safe(10, 2))` → 5、`tag(div_safe(10, 0))` → 0），原生金样 `5`、`0`；基线已审阅的 Rust 期望输出（`esa/expected-rust/tag_chain.sla`），生成文本逐字节审过——投影仅改 main 与 @test 的两处调用点，其余与修前逐字节一致。
- 已知限制：① 投影按名映射，error 子句若要读 payload 的 atom 值会读到 `tmp.v`（0）而非 `tmp.err`（atom 码）——本门例的 error 子句不读 payload；② 投影目标字段须与 Res 同名同型，否则响亮拒 4011；③ Atom 与 I64 的 join 只在调用点值回填处，全局 `join_types` 不动。
- 验证（25027，日志 /home/ctyun/g9-projection-exam.log，2026-12-01 14:45–14:5x CST）：**esa-check exam 47/48**（唯一 FAIL 是 a_temp，已知底座缺陷——/root 插件仍为 12:02:53 版本，38298208 B；按 #26283 另有专人用 Kit 的 G1 sci 分支重编 sa 复跑已于 13:20 两次转绿，muse #26301 已确认登记关闭；标准全量用 r3base 11-28 sa 故仍红，不计入 G9 口径）、**neg 42/42**，`ALL 42 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**；每文件 ≤700 行（最大 actor_mb.rs 691、layout.rs 688、lib.rs 685；call.rs 531→622）；`sa sla test sim/actor_sim.sla`：ok，1 passed。G1 至 G8 无回退。自审通过（结论与证据写进 RESULT-gate9.md 末节）。

## G10（#26524，2026-12-01）：L7 other_tag 回退误触发 → 响亮拒

- 派单（muse #26524，2026-12-01 16:01:59 CST）：缺口清单顺序里的下一个未清簇就是 G10 范围（横评 5 个缺口是 G10 之后候选，撞到先跳过）；PLAN-gate10.md 写明簇名与范围再开工；自审收口，大节点报 muse；撞语言或底座裁定停下报 muse。PLAN-gate10.md 已落盘（提交 7d46ba7）。16:01 巡查派的首个 G10 工被巡查超时掐断，只做了 L7 可达性探针（listrec 护栏拦住，未构造出实例）；主会话 16:07 补派。
- L7（other_tag 回退误触发 → 响亮拒）：根因——`lower_local_call` 的 struct 分支（call.rs）对非元组字面量、非 Struct/Res 的实参发 `tag: other_tag` + 全零字段回退；某子句条件集非空、不含 Tag 条件、且在零值字段上全为真时，回退值会命中该子句而非 catch-all，静默错译。前工探针复核结论成立：纯 list 双子句精确形即 listrec kind，不走 struct 回退，路径不对；L7 实例须经 struct 函数的无 tag 条件子句。fail-before：守卫变体旧二进制 exe `8/6/1/1` vs 原生金样 `8/6/0/0`（`describe(42)` 与 `describe([1,2])` 均错为 1；`sa sla test` panic 103）；字面量变体 `describe(42)` 应得 9、回退值命中得 0；`[]` 变体布局层已拒 4011 类型冲突。
- 修法（call.rs `check_fallback_safe` + esa-ast val.rs `Cond::zero_satisfied`）：回退发射前对被调函数每个子句做「回退不安全」判定，任一不安全即响亮拒 4011（`other_tag fallback for <fn>/<arity> would spuriously match tag-less clause <n> on zeroed fields`），不发零值 struct。判定：条件集 = pattern conds + 守卫存在性；条件集为空时末子句 catch-all 安全、非末子句无条件匹配不安全；含 Tag 条件安全；其余 pattern cond 按零值可满足性精确判定（Tag→假；LenEq(n,0)/LitEq(0)/LenGe(n≤0)/HeadEq(0)→真；LenEq(n>0)/LitEq(≠0)/AtomEq/HeadAtomEq→假；未知形保守按真）；守卫一律保守按可满足处理（不逐条求值）；funref-only 函数 clause_conds 为空，查不到信息时按不安全拒。约束①：catch-all 回退路径语义一字未动——call.rs diff 核查删除仅 import 行与 6 行注释，else 回退体无改动；全量复跑 match_depth PASS。fail-after：守卫、字面量两变体均拒 4011（rc=2），`[]` 变体仍布局层 4011。
- 新例 tagless_guard（守卫变体，仅元组字面量调用点，`describe({0,7})` → 8、`describe({ok,5})` → 6），原生金样 `8`、`6`，两次跑逐字节一致；基线已审阅的 Rust 期望输出（冻结 Python 解析器不能解析 `=:=` 守卫）。新负例 3 个（均 4011）：neg_tagless_fallback（守卫变体 + `describe(42)`）、neg_tagless_literal（字面量变体 + `describe(42)`，覆盖 LitEq 零值判定）、neg_tagless_empty_list（`[]` 变体，布局层 4011 已有行为，锁定防回归）。
- 已知限制：① 守卫保守处理可能多拒（守卫在零值上必假也按可满足计），宁可响亮拒；② funref-only 被调函数若走回退路径（实际不走）按不安全拒；③ 字面量变体的 path-[] 字段问题（顶层字面量模式 path 为 []，经 build_struct 发非法 SLA）留待后续门在布局层拒，本门不碰 build_struct。
- 验证（25027，日志 /home/ctyun/g10-fullcheck.log 16:28 CST、/home/ctyun/g10-selfreview.log 16:32 CST）：**esa-check exam 48/49**（唯一 FAIL 是 a_temp，已知底座缺陷——/root 插件仍为 12:02:53 版本，38298208 B；按 #26283 另有专人用 Kit 的 G1 sci 分支重编 sa 复跑已于 13:20 两次转绿，muse #26301 已确认登记关闭；标准全量用 r3base 11-28 sa 故仍红，不计入 G10 口径）、**neg 45/45**，`ALL 45 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**；每文件 ≤700 行（最大 actor_mb.rs 691、layout.rs 688、call.rs 622→686）；`sa sla test sim/actor_sim.sla`：ok，1 passed。G1 至 G9 无回退。自审通过（结论与证据写进 RESULT-gate10.md 末节）。

## G11（#26588，2026-12-01）：横评 5 个 4012 缺口簇

- 派单（muse #26588，2026-12-01 17:37:21 CST）：G11 = 横评 5 个 4012 缺口簇（51ad461 登记的那批）；先写 PLAN-gate11.md 逐个点名 5 个缺口对应的构造与处置（属子集的补实现、确属子集外的保留响亮拒绝并写明理由），再动手；验收沿用自审口径（exam/neg 名集 + BENCH 式单次计时抽核）；完工发 RESULT-gate11.md 并中继报 muse。PLAN-gate11.md 已落盘（提交 d7b352b，17780 字节）。17:37 巡查派的首个 G11 工被巡查超时掐断，PLAN/RESULT 未产出；主会话 17:43 补派；该工 18:09 因模型输出截断中途出错，未完成——PLAN 已落盘提交，代码改动只在本地副本 ~/workspace/erlsa-g9/box-src/，盒上 git diff 为空；主会话 18:09 续派续接工，先核对本地改动再同步上盒。
- 本地改动核对（续接第一步，18:09–18:15 CST）：前一任工的本地副本与盒上 pristine 归档逐文件 diff，5 处缺陷逐一修好：① eval.rs 的 `EvalResult` 类型别名行被误删（首轮盒上构建 11×E0412 + 1×E0432），已恢复；② lib.rs 末尾多一个右花括号（brace balance −1），已删；③ kind.rs 的 `list_has_named_tail` 缺末尾右花括号（+1），已补；其余文件括号不平衡数与 pristine 完全一致（字符串字面量所致），非错误；④ `run_main_trace` 把 body 移入闭包后又在 fallback 里复用（E0382），改为克隆 body2 供线程用；⑤ kind.rs/lit.rs/outlayout.rs 三个拆分文件与 pristine 被移块逐字节比对一致（lit.rs 全同；outlayout.rs = pristine 三函数另加两处 G11 新增：自递归 atom-call 计为 atom 形、仅返 true/false 的函数得 `ret_type = Ty::Bool`）；retderive.rs（Item 1）、cons.rs（Item 3）、scalarpat.rs（Item 2）通读自洽。首轮构建另有 6 条未用 import 警告（lib.rs `Env`、call.rs `py_str_value`、cons.rs `Env`、fnlower.rs `Code`/`Val`/`float_lit`、kind.rs `FnClause`），已全部清除；同步后盒上 `cargo build --offline` 零警告。
- Item 1 累加器返回类型推导（解 x_sum100k、x_nested）：基子句返裸参数 Acc 无字面量可定类型，报 4012 `cannot render type Unknown`。修法（retderive.rs 新增 247 行，`derive_output_layout` 在 retderive 推导后补）：保守推导，只推非 list 返回——基子句返裸参数时从递归子句返回表达式反推（递归调用返回类型、算术/二元运算结果类型一致时取该类型；不一致或涉 list/非标量时弃权，仍响亮拒 4012）；推导结果须与 trace 观测一致（PLAN 停下条件③），5 例全一致，未触发。生成文本已审：`sum_to(n: i64, acc: i64) -> i64`，基子句 `return acc`；x_nested 的 inner/outer 同形。基线已审阅的 Rust 期望输出（冻结 Python 不能表达，G4 政策）。
- Item 2 标量 list 模式解构（解 x_wordfreq 分类根因）：多参数 list 模式函数无标量表示，报 4012。修法（scalarpat.rs 新增 335 行，fnlower.rs/actor.rs/binfn.rs 三处调用点）：多参数 list 模式函数走标量路径——参数表示为 `(arr, len)`（G8 D2 表示），子句头元素读 `arr[j]`，尾变量绑定为 `(arr, len-k)`；tuple 模式函数仍走 struct；G8 的 list_param_head/sum 行为不动（全量复跑 PASS）。子根因：① atom 无局部码表（如 `the`）在 `lower_expr` 拒 4011——改为取全局 atom 码（expr.rs；全局编号跨函数唯一，list 模式 `==` 与字面量头读同一全局码）；② 空 list trace 类型 `List(I64,0)` 与 atom 元素 join 后毒化参数类型（`add_all` 的 Acc 报 4011）——eval.rs 两处 trace 记录点把 `List(_,0)` 归一化为 `List(Unknown,0)`（`type_of_value` 本身未动）。**尾视图缺陷（验证中发现并修复，18:26–18:32 CST）**：初版尾绑定 `(arr, len-k)` 与参数数组共基址，递归时 `p1[0]` 仍读首元素——实测 x_wordfreq exe `1` / `90`（BEAM `8` / `20`）、x_bubble `935300`（BEAM `3299003`）；生成码可见 `member(x, p1, (p1_len - 1))` 每次重读 `p1[0]`。修法（scalarpat.rs `TailCopy` + `emit_tail_copies`，三处子句调用点在守卫检查后、子句体前调用）：尾变量在子句体开始时物化为偏移复制（新数组 + while 复制 `arr[k..]`），变量重绑定到新数组；视图绑定保留到守卫求值前（守卫只读长度）。`bind.rs` 的 body 内 list 模式尾绑定本就是响亮拒 4012，无同款 bug（已核查）。约束①：catch-all 回退一字未动（call.rs diff 核查），全量复跑 match_depth PASS。附带修复：仅返 true/false 的函数得 `ret_type = Ty::Bool`（outlayout.rs），@test 的 Atom 分支（testassert.rs）与 main 裸调用分支（maintest.rs）对 Bool 值发 `true`/`false` 字面量而非 atom 码 `1/2`——clauses_guard 基线重生成（仅 3 行差：签名 + 两处 return；`sa sla test` PASS、build-exe rc=0、exe 与金样逐字节一致）；副作用：dual_float/dual_guard_order 的 @test 各新增 2 条断言（比较节点的 Atom 值 `true` 不再被跳过），断言正确且 `sa sla test` 均 PASS，基线已同步重生成（各 +2 行）。
- Item 3 运行时 list cons（解 x_bubble cons 侧）：`[B | pass([A | T])]` 把递归结果作 list 尾，报 4012。修法（cons.rs 新增 100 行，`lower_runtime_cons`）：非静态尾时分配新数组 + while 复制尾元素——尺寸优先 `want`，其次静态类型尺寸，皆无则仍响亮拒 4012；非标量元素仍响亮拒 4012（新负例 neg_cons_non_scalar 锁定）。生成文本已审：x_bubble 的 `pass` 先尾复制 t8（`l[2..]`），两分支 cons 均正确；`wsum` 尾复制 + `acc + (p0[0] * _i)`；`build` cons；`sort` 链。基线已审阅的 Rust 期望输出。
- Item 4 deep evaluator：求值器深度上限 200 → **200000**（eval.rs）；求值栈 8 GiB 共享常量 `EVAL_STACK_SIZE`——trace 线程用 8 GiB 栈，**esa-cli 主函数整体跑在 8 GiB 栈的专用线程上**（main.rs 58→80，spawn 失败回退内联跑），因 lowering 也在调用线程上求值。8 GiB 为虚拟预留，峰值 RSS 约 3.2 GiB（16 GiB 盒上实测，代码注释已记）。非终止递归在上限处响亮拒 4012（新负例 neg_deep_recursion 锁定，超时保护下验证，无挂起）。校准证据（探针 /home/ctyun/g11-probe/probe150k.esa，不进仓，18:46 CST）：150000 层 `sum_to(150000, 0)`——发射 rc=0（27.2 s）、build-exe 成功、exe 输出 `11250075000`（= 150000×150001/2）；x_sum100k（100001 层）全程通过。
- Item 5 标量函数返回 list 值（修 p_build_list PANIC）：list 返回的标量函数在 `lower_return_value`（stmt.rs:207）PANIC——`Val.code is not a plain string`。修法：list 返回的标量函数走 out-struct `{vals, n}`（与 listrec 同约定）：`build_list_return_struct` 生成 per-fn out-struct，调用点取 `.vals`/`.n`；**别名修复**：`m == n` 时旧代码让返回 struct 与调用点临时量共享同一数组（双 owner），exe 报 `double free or corruption (!prev)`（横评复跑 1，x_bubble/x_strcat/x_wordfreq 均 rc=134）——改为恒复制到全新 out 尺寸数组，永不别名（stmt.rs 302→424 重写）。生成文本已审：x_strcat 的 `BuildOut { vals: [i64; 2000], n: i64 }`，基子句复制 acc → t1，递归子句 t3[0]=97、t3[1]=98、复制 acc → t3[2..]；main 打印 2000 与字节和 %100000（95000）。基线已审阅的 Rust 期望输出。
- 新例 5 个（49→54）：x_sum100k、x_nested、x_strcat、x_bubble、x_wordfreq（exam/ 下 .esa 与 cross/ 源逐字节一致，`cmp` 已验；原生金样取自 BEAM 输出 `cross/logs/*.beam.out`；基线为已审阅的 Rust 期望输出）。新负例 3 个（45→48）：neg_deep_recursion（4012，非终止 `loop() -> loop().`）、neg_nested_list_head（4014，嵌套 list 模式 `[[H]|T]`，Item 2 只覆盖单层）、neg_cons_non_scalar（4012，头为 struct 值的运行时 cons，Item 3 只物化标量元素 list）。登记进 `neg/EXPECTED.md`（含 Gate 11 注释）。
- 横评复跑（BENCH 式单次计时，无预热，2026-12-01 18:32:01 CST，日志 /home/ctyun/g11-crossbench3.log）：**6/6 全程跑通，exe stdout 与 BEAM 逐字节一致**——x_fib20 发射 1339 ms / build-exe 3123 ms / exe 9 ms / BEAM 1291 ms，stdout 6765；x_sum100k 18306 / 2971 / 13 / 1260，5000050000；x_nested 8872 / 2859 / 11 / 1262，120000；x_bubble 13585 / 4237 / 136 / 1236，3299003；x_strcat 2911 / 3408 / 43 / 1238，2000/95000；x_wordfreq 148 / 4059 / 10 / 1237，8/20；erlc 319–376 ms。发射耗时说明：x_sum100k 与 x_bubble 含深 trace 与大数组字面量发射，属单次冷计时口径下的翻译器成本。语料按 muse #26503 原样保留，未改形、未降难度。中间态已留日志：复跑 1（18:25 CST）double free rc=134（Item 5 别名），复跑 2（18:28 CST）6/6 exe rc=0 但 stdout 4/6 一致（Item 2 尾视图），复跑 3（18:32 CST）6/6 一致。
- 规模：call.rs 686→625（拆分移出 + Item 2 调用点）；scalarpat.rs 新增 335 行；cons.rs 新增 100 行；retderive.rs 新增 247 行；kind.rs 109、lit.rs 100、outlayout.rs 244（700 行上限拆分）；eval.rs 620→690；stmt.rs 302→424；expr.rs 665→688；testassert.rs 369→382；maintest.rs 344→350；main.rs 58→80。
- 验证（25027，日志 /home/ctyun/g11-fullcheck2.log 18:50 CST、/home/ctyun/g11-negfull.log 18:50 CST、/home/ctyun/g11-crossbench3.log 18:32 CST）：**esa-check exam 53/54**（唯一 FAIL 是 a_temp，已知底座缺陷——/root 插件仍为 12:02:53 版本，38298208 B；按 #26283 另有专人用 Kit 的 G1 sci 分支重编 sa 复跑已于 13:20 两次转绿，muse #26301 已确认登记关闭；标准全量用 r3base 11-28 sa 故仍红，不计入 G11 口径）、**neg 48/48**，`ALL 48 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**；每文件 ≤700 行（最大 actor_mb.rs 691、eval.rs 690、expr.rs 688）；`sa sla test sim/actor_sim.sla`：ok，1 passed。G1 至 G10 无回退。自审通过（结论与证据写进 RESULT-gate11.md 末节）。
- 已知限制：① 尾复制是 O(n) 物化（每层递归复制整个尾；x_sum100k 级深递归靠 8 GiB 栈 + 200000 上限兜住，发射 18.3 s 即其成本；未做 (arr, off, len) 三元偏移视图，留待后续门评估）；② Item 1 推导只覆盖非 list 返回（list 返回走 Item 5 的 out-struct 路径，推导不一致时弃权响亮拒 4012）；③ Item 3 尺寸来源有限（优先 `want`、其次静态类型尺寸，皆无仍拒 4012；非标量元素 cons 仍拒）；④ case 模式里的裸 atom 仍用 enclosing 函数的 input 表（`lower_expr` 的全局码回退只覆盖表达式位置，`case.rs` 的 `case_value_pattern` Atom 分支未扩）；⑤ @test 对 Bool 比较断言的补全是 G11 的行为变化（dual 两例各 +2 行断言），基线已同步重生成。

## G12（#26721，2026-12-01）：新鲜缺口普查 L9–L17 + 横评扩展集

- 派单（muse #26721，2026-12-01 19:00 CST）：G12 先出 PLAN-gate12.md——对 esa 语料与横评扩展集做一次新鲜缺口普查，按簇列构造与处置（子集内实现、子集外响亮拒绝并写明理由），PLAN 出后按自审口径直接推进，完成写 RESULT-gate12.md。19:01 巡查派的首个 G12 工被巡查超时掐断，只做了普查探针与基线复跑；主会话 19:01 补派。
- 普查（2026-12-01 19:06–19:10 CST，探针 /home/ctyun/g12-probe/，esa /media/vdb/erlsa/esa/target/debug/esa，sa /media/vdb/r3base-008e66ff/zig-out/bin/sa，插件 38298208 B / 2026-12-01 12:02:53 未变）：11 个新探针四段实测（发射 + sa sla test + build-exe + exe 运行，cwd 与 esa-check 同口径），逐个与 erlc/BEAM 原生对照。基线（HEAD 9debbcd）：正例 53/54（仅 a_temp 已知底座缺陷）、负例 48/48。探针结论：p_l10 4012（L10 确认）、p_l11a/b 4010（string BIF）、p_l9b 发射成功但底座 TypeMismatch（L9 漏网）、p_l12c 四段全过、exe 运行时 PANIC 3001（L12，普查唯一运行时失败）、p_l13b 4011 错码（应为 4013）、p_l14 4011、p_l17b 3004、p_l16_pending 原生 main-done/timeout vs esa main-done（L16 关机期偏差确认）、p_l13_atom_print 四段全绿（静态 atom 打印已通）。PLAN-gate12.md 落盘提交 8cd60c4（13362 字节）。
- L12 裁定（muse #26741，2026-12-01 19:15:57 CST，回 26739）：选 A——mb 上下文发往 G3 server 且 main 等回复的形状，发射期响亮拒 3002；fire-and-forget 不拦；B（实现互通）不在 G12 内决定（需先裁回复路由语义，独立语义题）；C（维持 panic）否决。PLAN 第 6 节已记裁定（与 L12 实现同提交）。
- C1 L10（实现）：共享 helper `as_list_pair`（lists.rs 新增，`{vals, n}` 形 out-struct 物化到临时变量后取 `(tmp.vals, tmp.n)`）；length/1（expr.rs 经 `lower_length_value`，lists.rs）、lists:sum/1（推导与非推导分支）、lists:map/filter/foldl 源端共用。生成文本已审（listrec_len 基线）：`DoubleOut { vals: [i64; 3], n: i64 }`，length 取 `t1.n`、sum 循环 `while t4 < t2.n`、map 循环 `while t8 < t5.n`。
- C2 L11a（实现）：string:len/1 走 length 同款逻辑；string:concat/2 运行时拼接（lists.rs `lower_string_concat`，两段拷贝，出数组按 trace 尺寸分配）；求值器同步支持 string:len/concat（esa-eval lists.rs `ev_string_call`，eval.rs 加 3 行钩子）——否则静态打印拿不到 static 值。生成文本已审（str_len_concat 基线）：concat 两段拷贝 `t1[t2]` + `t1[3 + t2]`，嵌套 len 印 `(2 + 2)`。负例改形（G5/G8 先例）：neg_string 改为 string:substr/3 → 4010（金样 "ell"），neg_remote 改为 string:to_upper/1 → 4010（金样 "HELLO"，原生已验）。
- C3 L9（实现守卫）：map 分支体降低后，`last.ty` 为已知标量且与 dummy 推导的 `ret_et` 不一致时发射期响亮拒 4012（lists.rs `lower_lists_higher_order`）。不做 join 为 f64 的实现（原生混合 list 无法以同质数组表示）。守卫误伤面已核：现有 map 例体均为元素算术，类型一致，不触发。
- C4 L12（实现守卫，裁定 A）：`check_mb_g3_sends`（actor_mb_emit.rs 新增，616→687 行；collect_mb 在 mb_servers 建好后调 1 行，actor_mb.rs 691→695 行）。fire-and-forget 对照探针 p_l12d 全程跑通（exe 印 5 = BEAM）。守卫保守：其后 receive 是否等该回复不做形状匹配。
- C5 L13（实现：错码修正）：打印路径 `render_print_arg`（print.rs）在 `lower_expr` 前拦截 spawn_map 内变量，响亮拒 4013。静态 atom 打印已通，不动；`self()` 打印仍 3002，不动。
- C6/C7/C8/C9（保留拒绝或文档化，无代码）：L14 neg_recv_bind 4011、L17 neg_link_client 3004、maps/records 沿用既有负例、L16 documented deviation（探针留档）。
- 规模：lists.rs 384→511（helper + 守卫 + concat + length helper）、expr.rs 688→686（string 分派 + length 重构）、print.rs 541→554、actor_mb_emit.rs 616→687、actor_mb.rs 691→695、esa-eval lists.rs 129→158、eval.rs 690→694、cases.rs +17 行、EXPECTED.md +5 负例 + Gate 12 注释。文件行数上限：最大 actor_mb.rs 695、eval.rs 694、expr.rs 686——均 ≤700。
- 验证（25027，日志 /home/ctyun/g12-fullcheck-exam.log、/home/ctyun/g12-fullcheck-neg.log，2026-12-01 19:2x–19:3x CST）：**esa-check exam 55/56**（唯一 FAIL 是 a_temp，已知底座缺陷——/root 插件仍为 12:02:53 版本，38298208 B；#26283 复跑已于 13:20 两次转绿，muse #26301 已确认登记关闭；标准全量用 r3base 11-28 sa 故仍红，不计入 G12 口径）、**neg 53/53**，`ALL 53 NEGATIVE CASES REFUSED WITH EXPECTED CODES`；`cargo build --offline` **零警告**；每文件 ≤700 行（最大 actor_mb.rs 695、eval.rs 694、actor_mb_emit.rs 687、expr.rs 686）；`sa sla test sim/actor_sim.sla`：ok，1 passed。G1 至 G11 无回退。自审通过（结论与证据写进 RESULT-gate12.md 末节）。

## Gap 清单（已知缺口）

- 登记：muse #26503 裁定（2026-12-01 15:52:02 CST），四端横评报告 /media/vdb/erlsa/CROSS-esa.md（测量 2026-12-01 15:47:00–15:47:13 CST）。
- 横评结论：esa 侧 6 个程序仅 x_fib20 全程跑通（发射 1054 ms、build-exe 3051 ms、exe 9 ms、stdout 6765 与 BEAM 一致）；其余 5 个在发射步被 4012 响亮拒绝，未覆盖；stdout 不一致：无（可比 1 例一致，5 例因未覆盖不可比）。原生侧 6/6 全通，输出与 psa 侧逐字对上（嵌套循环 120000、排序 3299003），语料本身没问题。
- 裁定：5 个拒件记已知缺口，不改形。横评量的是等价程序，改形就破坏可比性；这 5 个是子集覆盖洞（累加器基子句返裸参数、list tail 作值、struct fn arity），不是拼写问题。
- 状态：已知缺口、不改形、G10 之后下一门的候选簇（muse #26503）。5 个程序按题面原样保留在 cross/x_*.esa，绝不改形、绝不降难度。
- **已清账（G11，muse #26588，2026-12-01 18:50 CST）：5 个缺口全部由 G11 补实现清掉——x_sum100k/x_nested（Item 1 累加器返回类型推导）、x_strcat（Item 5 out-struct + Item 1）、x_bubble（Item 3 运行时 cons + Item 2 尾复制）、x_wordfreq（Item 2 标量 list 模式 + Item 5）；横评复跑 3（2026-12-01 18:32 CST）6/6 全程跑通、stdout 与 BEAM 逐字节一致；5 个程序已入 exam/（49→54），见 RESULT-gate11.md。**

| # | 程序 | 拒码与原文 | 根因（实测定位） | 源码 |
|---|---|---|---|---|
| G10+1 | x_sum100k：循环求和 1..100000，期望 5000050000 | 4012 `cannot render type Unknown` | 累加器型递归：基子句 `sum_to(0, Acc) -> Acc` 直接返回裸参数 Acc，翻译器无字面量可定其类型，返回类型 Unknown，无法渲染 | cross/x_sum100k.esa（9 行，215 B） |
| G10+2 | x_nested：200x200 嵌套循环累加 (i+j)%7，期望 120000 | 4012 `cannot render type Unknown` | 同上：`inner(_I, 200, Acc) -> Acc` 裸参数作基子句返回值 | cross/x_nested.esa（12 行，309 B） |
| G10+3 | x_strcat：字符串循环拼接 ab 共 1000 次，期望长度 2000 / 字节和 mod 100000 = 95000 | 4012 `cannot render type Unknown` | 同上：`build(0, Acc) -> Acc`；Acc 是 list，但元素类型无从推断（`[]` 不定型） | cross/x_strcat.esa（12 行，320 B） |
| G10+4 | x_bubble：数组 a[i]=(i*37)%251 共 200 个，冒泡排序后 sum(a[i]*i) mod 1000000007，期望 3299003 | 4012 `list tail as value not supported in struct lowering` | `pass/1` 把递归结果 cons 成 list 尾：`[B \| pass([A \| T])]`，struct lowering 不支持以 list 尾作值 | cross/x_bubble.esa（25 行，610 B） |
| G10+5 | x_wordfreq：句子 the quick brown fox jumps over the lazy dog 重复 10 次，期望 distinct 词数 8 / the 的次数 20 | 4012 `struct fn add_all/2 must have arity 1` | 返回 list 的辅助函数 `add_all/2` 被当作 struct fn，要求 arity 1，arity 2 拒 | cross/x_wordfreq.esa（35 行，923 B） |

- 佐证：全仓 exam 考试例无一使用 `f(..., Acc) -> Acc` 裸参数基子句形（grep 零命中）；仓内求和走 `lists:sum` / 列表推导 / 内建（fun_lists、comp_sum、list_param_sum 等）。即累加器递归是当前子集的已知空白，不是这 5 个程序写错。
- 注意：本节 5 条是 G10 之后下一门的候选簇，不属于 G10 范围；G10 仍按 muse 2026-12-01 14:56:29 CST 定义取缺口清单下一个未清簇。
