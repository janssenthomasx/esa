# 门 0 考试集

- 方法（借 psa / gosla / frontend-bench）：每例一个目录，
  `*.esa`（源）+ `golden.txt`（原生 erlc/erl 金样）+ `main.sla`（直译）
  + `expected.stdout`（= golden.txt）+ `README.md`（直译决策与改动登记）。
- 验收：`sa sla test` 的 @test 通过；build-exe 输出与 expected.stdout
  逐字节 cmp；不一致记 DIFF，不改规格迁就前端；表达不出记
  FAIL-TO-COMPILE + 精确缺口。
- 种子（探针三样本）：a_temp（模式匹配+递归）、b_actor（actor，
  见 sim/）、c_bits（位语法），在 /media/vdb/beacon-erlang-trial/。

| 例 | 覆盖 | 状态 |
|---|---|---|
| match_depth | 模式匹配深度（三层嵌套 + guard） | @test 过，CMP-OK |
| guard | guard 子句（is_integer + 比较 + 优先级） | @test 过，CMP-OK |
| list_ops | 列表（推导、求和、折叠、长度） | @test 过，CMP-OK |
| binary2 | 二进制（变长负载 + 半字节字段） | @test 过，CMP-OK |
| error_map | 错误处理映射（{ok, V} / {error, R} + try/catch） | @test 过，CMP-OK |

- 规模：新扩 5 例，全部通过；加探针 3 例共 8 例。
- 已知渲染口径：Erlang ~p 元组/列表逗号后无空格，SLA 格式串须照此写；
  f64 打印仍受 G1 所限（本集 stdout 一律避开 f64，f64 值走 @test 断言）。

- 扩展名（#24456，用户裁定）：esa 源文件一律用 `.esa`（与 gsa
  `.gsa`、tsa `.tsa`、psa `.psa` 统一）。2026-11-30 盘点：exam 8
  例、neg 17 例、g1 2 例共 27 个 `.erl` 已改 `.esa`；内容未变，
  仅扩展名变。注意：erlc / compile:file 只认 `.erl` 扩展名，
  直接编 `.esa` 会报 Unknown extension；重制原生金样时先把
  `.esa` 复制为同模块名的临时 `.erl` 再编，`golden.txt` 本身不动。

## G3（#24598，2026-11-30）

- 新增 3 例，考试集 11 → 14：exc_mixed（C_hybrid 混合异常门）、
  actor_two（双 server + 回复同步）、actor_msg（变长消息 + 递归
  client，3 轮）。每例 `*.esa` + `golden.txt`（原生 erlc/erl，
  两次运行逐字节一致）+ Python 基线 `esa/py-baseline/<例>.sla`。
  验收与门 1 同款：esa-check exam 14/14 PASS（与基线逐字节一致，
  @test 过，stdout 与 golden 一致）。
- actor 例的顺序由回复同步保证：server 回复后 client 才打印
  下一步；无回复的打印可能跑在 server 之前，不用。
  actor_msg 的 server 尾部自递归 srv()（原生侧多轮存活必需；
  翻译器在 round() 里跳过自递归调用，每轮仍为一次顺序往返）。
- 负例 17 → 25，见 neg/EXPECTED.md「Gate 3 notes」。

## G4（#24669，2026-11-30）

- 新增 8 例，考试集 14 → 22：tag_nested（嵌套元组模式参数）、
  tag_two（同模块双 struct 函数）、clauses_guard（多子句 + when
  守卫子集）、case_deep（case 深层元组/列表模式）、fun_lists
  （map/filter/foldl 内联 fun）、fun_capture（`fun name/arity`
  捕获）、comp_basic（推导式 + 过滤）、comp_sum（推导式 +
  lists:sum）。每例 `*.esa` + `golden.txt`（原生 erlc/erl）+
  基线（见下）。验收与前门同款：esa-check exam 22/22 PASS
  （基线逐字节一致，@test 过，stdout 与 golden 一致）。
- 基线来源（esa-check per-case）：comp_basic、comp_sum 走冻结
  Python 基线（`esa/py-baseline/<例>.sla`，与 Rust 输出逐字节
  一致）；其余 6 例走已审阅的 Rust 期望输出
  （`esa/expected-rust/<例>.sla`），分叉原因：
  - tag_nested：Python 有同一嵌套 tag bug，出
    `inp.tag == 1 && inp.tag == 2`（tag 3）；Rust 已修。
  - tag_two：Python 有同一共享 clause_conds 槽 bug，f 的
    LenEq/HeadEq 条件丢失；Rust 已修。
  - clauses_guard：含 `=:=` 守卫；Python 解析器不能解析
    `=:=`（尾空格 quirk，Rust 本门已修），且 is_float 首子句
    的 dual 取反也是 Rust 本门所修。
  - case_deep：Python 对 case 深层模式拒 4014；Rust 已实现。
  - fun_lists：Python 对 lists:map/filter 拒 4010；Rust 已实现。
  - fun_capture：Python 对捕获拒 4007（且 double/1 无 trace
    而 4011）；Rust 已实现。
- 负例 25 → 31，见 neg/EXPECTED.md「Gate 4 notes」；neg_pattern
  改作 case 二进制模式（仍 4014），旧形状转为正例 case_deep。
- 已知未修（记 RESULT-gate4.md）：Var 参数 + case-on-tuple
  （unwrap(X)）拒 4012（参数无 struct 编码）；列表型标量函数
  参数无数组表示（head2(L) 的 case / sum_list(L) 的 lists:sum
  均拒 4012，原为 translator panic，现已响亮拒绝）；dual 参数
  的值槽类型由最后出现的类型守卫决定，float 值在 i64 槽里以 0
  传入（函数体不用该值时无害，见 describe/1）。

## G5（#24757，2026-11-30）

- 新增 8 例，考试集 22 → 30：sel_multi（多子句分派）、
  sel_guard（守卫分流）、sel_skip（不命中留队、越过命中）、
  sel_after（main 侧 after 0 + after 100 两连超时）、
  sel_after_inf（after infinity + 命中消息）、trap_exit
  （link + trap + 正常退出）、mon_down（monitor + DOWN）、
  unlink_demo（unlink + demonitor，无信号）。每例 `*.esa` +
  `golden.txt`（原生 erlc/erl，两次运行逐字节一致）+ Rust
  基线（见下）。验收与前门同款：esa-check exam 30/30 PASS
  （基线逐字节一致，@test 过，stdout 与 golden 一致）。
- 基线来源（esa-check per-case）：8 例全部走已审阅的 Rust
  期望输出（`esa/expected-rust/<例>.sla`），分叉原因：冻结
  Python 翻译器没有邮箱模型，多子句 receive、after、
  link/monitor/trap_exit 在它那里一律被拒，无法表达。
- 顺序保证：全部 main 驱动、回复/EXIT 同步定序；只打印固定
  字面量与整数（动态 atom / pid 在 SLA 里是数字，与原生
  金样无法逐字节对上，故只做模式匹配、不打印）。
- 已知限制（记 RESULT-gate5.md）：client 函数内 mb 形拒
  3003；server 间直接 send 拒 3002；after N 在 sim 内等同
  after 0；after infinity 无命中时 panic 而非阻塞；非 trap +
  异常退出到 main 时 panic 而非杀死 main；link/monitor 只在
  main 直线代码内；receive 子句内绑定不外泄（与 case 同款）。
- 负例 31 → 38，见 neg/EXPECTED.md「Gate 5 notes」。

## G6（#25113，2026-12-01）

- 新增 5 例，考试集 30 → 35：after_wait_hit（server 侧
  after 100，迟到命中胜过超时；命中子句不递归——否则原生
  侧 after 100 会在 init stop 关机期间触发，金样多一行
  timeout 而 sim 无关机阶段）、after_wait_timeout（server
  侧 after 5，6 轮不匹配后超时；main 以 receive-after-500
  定序）、after_inf_wait（server 侧 after infinity，迟到命
  中）、after_inf_end（server 侧 after infinity 无命中，
  程序正常结束不 panic）、fan_sum（3 worker 并行平方求和
  14，乱序发任务、按 id 选择性收；三处 receive 取值用不同
  变量 X1/X2/X3——Erlang 单赋值，共用 X 会让后一处 receive
  把 X 当已绑定值匹配而挂起）。每例 `*.esa` + `golden.txt`
  （原生 erlc/erl，两次运行逐字节一致）+ Rust 基线（见下）。
  验收与前门同款：esa-check exam 35/35 PASS（基线逐字节一
  致，@test 过，stdout 与 golden 一致）。
- 基线来源（esa-check per-case）：5 例全部走已审阅的 Rust
  期望输出（`esa/expected-rust/<例>.sla`），分叉原因：冻结
  Python 翻译器没有邮箱模型，after 等待逻辑与 receive 取值
  式在它那里一律被拒，无法表达。
- 语义说明：server 侧 after 用逻辑时钟（每 round 一 tick）；
  main 侧 after 不动（main 是驱动者，等待期间无进程能向
  mb_main 投递，故 main 侧 after N 与 after 0 在 sim 内观测
  等价；main 侧 after infinity 无命中仍 panic 3001 作响亮
  死锁诊断）。receive 取值式只在 main/0 支持（`V = receive
  ... end`，子句体末表达式为值）。
- 已知限制（记 RESULT-gate6.md）：receive 取值式在 client
  函数与 server 体内仍拒 3002；server 间直接 send 仍拒
  3002；非 trap + 异常退出到 main 时 panic 而非杀死 main；
  link/monitor 只在 main 直线代码内；receive 子句内绑定不
  外泄（与 case 同款）。
- 负例 38 → 40，见 neg/EXPECTED.md「Gate 6 notes」。

## G7（#25235，2026-12-01）

### A：main 侧 receive-after 真等待（已落地，提交 6300521）

- 详见 PROGRESS.md「G7」A 节：main 侧 after 真等待（K=100），考试集
  35 → 37（+main_after_wait、main_after_inf）。

### B：receive 取值式进 client 函数（已落地，提交 d6fdcf0）

- 详见 PROGRESS.md「G7」B 节：receive 取值式进 client 函数
  （MbRet 值语义），考试集 37 → 39（+client_recv、client_two），
  负例 40 → 41。

### C：非 trap 异常退出杀死 main（#25367 裁定 A，#25390 放行）

- 新增 3 例，考试集 39 → 42：kill_boom（link + worker
  exit(boom)，main 不 trap，main 被同原因杀死；sim 打印
  `killed: 1` 后结束 main，send 后的语句不跑）、trap_boom（trap
  对照，收 `{'EXIT', W, boom}` 继续跑，原生金样
  exit-boom/done）、link_normal（normal 对照，link + 正常退出
  不受影响，原生金样 work-done/done）。每例 `*.esa` +
  `golden.txt`（trap_boom、link_normal 为原生 erl 金样，两次运行
  逐字节一致）+ Rust 基线（见下）。
- golden 口径（muse #25367 裁定 A）：kill_boom 的 golden 记 sim
  输出（`killed: 1`），不是原生金样；RESULT-gate7.md 注明原生参照
  为 documented deviation。
- 原因码映射（按各文件翻译时序确定）：kill_boom：boom=1，
  normal=2；trap_boom：boom=1（EXIT tag=2）；link_normal：
  normal=2（done tag=3）。
- 原生参照实测（2026-12-01 07:1x CST，25027）：普通进程
  （spawn_link + monitor 驱动）下 link 的 worker exit(boom) 会
  杀死 main，原因 boom（kill_driver：`main died: boom`）；直接
  `-s` 运行的进程 trap=true（probe5：self=<0.9.0>
  trap=true），故 plain `-s` 下 kill_boom 会活下来
  （should-not-print / survived），这是 `-s` 测量的 artifact，
  不是语义反例；`-s` 进程自身 exit(boom) 则虚拟机退出码 1，
  stdout `{"init terminating in do_boot",boom}`、stderr
  `init terminating in do_boot (boom)`。sim 是同步模型：send 时
  round 即返回 exited，杀死在 send 点观测，无竞态。
- 语义说明：改动点唯一——`emit_mb_exit_propagation` 非 trap 异常
  分支：`panic(3001)` 改为打印 `killed: <原因码>` 后 `return 0`；
  trap 分支、normal 分支、DOWN 入队一字不动；两个调用点
  （`lower_mb_send` 与 A 的 wait loop）共用该 helper，一次改动全
  覆盖。`exit/1` 直接写 main 仍拒 4009（neg_exit 已有），C 不引入
  新拒构形，负例 41 不变。
- 基线来源（esa-check per-case）：3 例全部走已审阅的 Rust
  期望输出（`esa/expected-rust/<例>.sla`），分叉原因：冻结
  Python 翻译器没有邮箱模型，link/monitor/trap_exit 在它那里
  一律被拒，无法表达。
- 已知限制（记 RESULT-gate7.md）：main 被杀后 sim 打印原因码并
  正常返回（exe rc=0），原生普通进程是被杀死（原因 boom）、`-s`
  直跑进程则因 trap=true 活下来；三者口径差异为 documented
  deviation，见上。

## G8（#25909，2026-12-01）

### D1：tuple 参数 (tag, payload)（清 L4）

- 新例 tuple_param：`unwrap(X)`，X 是调用方传入的 tuple；
  `{ok, V} -> V`、`{error, _} -> 0` 两路，原生金样 `5`、`0`。
- 表示：调用点把字面量 `{Tag, Payload}` 编码为
  `input_atom_code(Tag)` + payload（按 trace 的 payload 类型
  coerce）；已是 TupleVal 的 Var 原样转发；其余形拒 4012。
  函数签名 `unwrap(x_tag: i64, x_v: i64)`；case 按 tag 分派，
  `{Atom, P}` 查 tag 码、绑定 P 为 payload，`{_, P}` 通配；
  非 tuple pattern 守卫拒 4014。
- tag 码表：调用点与 case 共用被调函数的
  `input_atom_codes`（collect_input_atoms 自子句参数 + case
  pattern 收集）；表中无的 atom（如 error 的 payload `boom`）
  落 `other_atom_code`，与任何字面 tag 均不相等。

### D2：list 参数 (arr, len)（清 L5）

- 新例 list_param_head：`head2(L)`，`[] -> 0`、`[H|_] -> H`
  两路，原生金样 `7`、`0`；list_param_sum：`sum_list(L)` 即
  `lists:sum(L)`，原生金样 `6`、`0`。
- 表示：签名 `head2(l: [i64; 3], l_len: i64)`；case 按 `l_len`
  分派；`lists:sum` / `length` 沿用 (arr, len) 对。
- 字面量补零：`sa build-exe` 要求数组实参恰好等于声明尺寸，
  故调用点把较短的字面量按 trace 尺寸补零（`[]` -> `[0, 0, 0]`，
  长度串仍记真实长度）；非字面量短数组拒 4012。
- 已知限制：只以 `[]` 调用的函数 trace 出 List(e, 0)，`[]`
  字面量无法被 build-exe 定型——本门无此例，记 RESULT。

### L15：neg_actor_norecv 4012 -> 3005

- 向无 receive 的 spawn 函数发消息，专用码 3005；G3 server
  不受影响（actor_server 排除）；spawn 后不发消息仍保持原
  4012（另一构形，不在本门）。

- 基线来源（esa-check per-case）：3 例全部走已审阅的 Rust
  期望输出（`esa/expected-rust/<例>.sla`），分叉原因：冻结
  Python 翻译器对两种形都拒 4012（TupleVal 无渲染；列表参数
  无数组对），无法表达。

## G9（#26273，2026-12-01；通过——L6/L8 一族收干净，见 RESULT-gate9.md）

### L8：dual 参数三槽表示（已完成并验证）

- 新例 dual_float：`describe(X)`，`is_float` 分支返回
  `X + 1.0`、`is_integer` 分支返回 `X + 1`，另有通配分支；
  原生金样 `true`、`true`（两路 `==` 断言）。
  dual_guard_order：同一函数、守卫顺序调换（`is_integer`
  在前、`is_float` 在后），同金样。两例的 float 值均由
  @test 裸调用断言（`describe(2.5) != 3.5` 即 panic）——
  main 的 `==` 打印在翻译时被静态折叠为常量串，不携带
  值判读，只做逐字节对拍。
- 表示：签名 `(is_<nm>: bool, <nm>_i: i64, <nm>_f: f64)`；
  调用点三值齐推（int：`(true, n, float(n))`；float：
  `(false, 0, f)`，int 槽死值；非静态 int/float 表达式同
  理，`(code as f64)` / 原值直传；其余类型拒 4011）；
  子句环境按**本子句**的类型守卫绑定值槽（`is_float` 读
  `_f`、`is_integer` 读 `_i`）；无类型守卫的子句不绑定，
  体内用该变量即由既有「unbound variable」4011 拒。
  旧形：签名单槽取最后出现的守卫定型、调用点静态 float
  值丢为 0——dual_float 修复前 @test panic 101，
  dual_guard_order 修复前类型检查报错。
- 负例 neg_dual_unguarded_use：第三子句 `describe(X) -> X.`
  无守卫却用 X，拒 4011。
- 基线来源：两新例走已审阅的 Rust 期望输出；guard 由
  Python 基线改走 Rust 基线（冻结 Python 仍发旧单槽形，
  与 Rust 输出的分叉仅为三槽表示，已逐字节审阅）；
  clauses_guard 的 Rust 基线重生成（分叉仅为三槽表示：
  签名 1 行、调用点 2 行、@test 2 行）。

### L6：tagchain 字段定型（定型点已修；链式调用点经裁定 A 做 Res→TagIn 投影，已通）

- 新例 tag_chain：`tag(div_safe(10, 2))` 与
  `tag(div_safe(10, 0))`，原生金样 `5`、`0`。
- 定型点修法（已落地）：`derive_input_layout` 的调用点
  值回填 join 处，Atom 与 I64 合为 I64（atom 落码）；
  Atom 与 F64 仍拒 4011；全局 `join_types` 一字不动。
  修后翻译不再报 4011（fail-before 已验：旧二进制
  `tag_chain FAIL [ERLSA-4011] type conflict I64 vs Atom`）。
- **链式调用点**：`div_safe` 的结果是 Res 结构体值
  （`Ty::Res`，不是 `Ty::Struct`），`lower_local_call`
  的 struct 分支里 `matches!(v.ty, Ty::Struct(_))` 为假，
  落进 other_tag 回退分支，发 `tag: other_tag`（3）+
  全零字段，`tag/1` 无子句命中而 panic 500；直测已验
  （`sa test` panic 500、exe rc=116，日志
  /home/ctyun/g9-tagchain-failbefore.log）。此处曾误记为
  `build_struct` 的回退，实测定位后纠正：`build_struct`
  只处理元组字面量，调用点回退在 `lower_local_call`。
  链式例触发 PLAN-gate9.md 停下条件 ②，已停下报 muse
  （中继 #26353），muse 裁定选 A（#26374）：批准 G9 内做
  Res → TagIn 投影转换（tag 按 atom 名取 Res.ok/err、字段
  按名映射）；B 降语料、C 顺延均不取；约束①不许动 G4
  match_depth classify(42) 依赖的 catch-all 静默回退路径
  语义。投影落点 `lower_local_call` 的 struct 分支
  （call.rs `project_res_to_tag_in`）：Res 值先 spill 到
  temp，tag temp 初值取 error 码、`if tmp.ok` 时改 ok 码，
  其余字段按名映射（`v <- tmp.v`）；目标字段无同名 Res
  字段或类型不匹配响亮拒 4011。other_tag 回退分支一字
  未动，match_depth 的 classify(42) 仍走它（全量复跑
  match_depth PASS）。fail-after 已验：`tag_chain PASS`
  （基线逐字节一致、@test 过、stdout 与金样逐字节一致）。
- 基线来源：已审阅的 Rust 期望输出
  （`esa/expected-rust/tag_chain.sla`），分叉原因：冻结
  Python 翻译器对 tagchain 形拒 4011，无法表达。生成文本
  已逐字节审过：投影仅改 main 与 @test 的两处调用点
  （各 1 个 spill temp + 1 个 tag temp + 1 条 if），其余
  （Res/TagIn 结构、div_safe、tag 体）与修前逐字节一致。

## G10（#26524，2026-12-01；通过——L7 一族收干净，见 RESULT-gate10.md）

### L7：other_tag 回退误触发 → 响亮拒（已完成并验证）

- 根因：`lower_local_call` 的 struct 分支（call.rs）对非元组
  字面量、非 Struct/Res 的实参发 `tag: other_tag` + 全零字段
  回退；某子句条件集非空、不含 Tag 条件、且在零值字段上全为
  真时，回退值会命中该子句而非 catch-all，静默错译。
  fail-before 已验：守卫变体旧二进制 exe 输出 `8/6/1/1`，
  原生金样 `8/6/0/0`（`describe(42)` 与 `describe([1,2])`
  均错为 1；`sa sla test` panic 103）；字面量变体
  `describe(42)` 应得 9、回退值命中得 0。
- 修法：回退发射前调 `check_fallback_safe`（call.rs，
  `Cond::zero_satisfied` 在 esa-ast val.rs）：任一子句
  「回退不安全」即响亮拒 4011（`other_tag fallback for
  <fn>/<arity> would spuriously match tag-less clause <n> on
  zeroed fields`），不发零值 struct。判定：条件集 = pattern
  conds + 守卫存在性；条件集为空时末子句为 catch-all（安全）、
  非末子句为无条件匹配（不安全）；含 Tag 条件安全
  （tag=other_tag 永不等于真实 tag）；其余 pattern cond 按零值
  可满足性精确判定——Tag→假；LenEq(n,0)/LitEq(0)/LenGe(n≤0)/
  HeadEq(0)→真；LenEq(n>0)/LitEq(≠0)/AtomEq/HeadAtomEq→假；
  未知形保守按真；全部为真即不安全，任一为假即安全；守卫一律
  保守按可满足处理（`=:=` 混合 int/float 的 SLA 语义与
  Erlang 求值语义有分歧，逐条求值可能漏判）。funref-only 函数
  跳过 infer（clause_conds 为空）：查不到子句信息时按不安全
  拒 4011——响亮拒，不是静默错译；实际中 funref-only 函数在
  捕获点内联、不经过 `lower_local_call` 回退。约束①：catch-all
  静默回退路径语义一字未动——call.rs diff 核查：删除仅 import
  行与 6 行注释，else 回退体无改动；全量复跑 match_depth PASS
  （classify(42) 仍走 catch-all）。
- 考试例（新增 1 例）：tagless_guard——守卫变体，仅元组字面量
  调用点，`describe({0,7})` → 8、`describe({ok,5})` → 6；
  原生金样 `8`、`6`，两次跑逐字节一致。fail-after 已验：
  `tagless_guard PASS`（基线逐字节一致、@test 过、stdout 与
  金样逐字节一致）。负例（新增 3 例，均 4011）：
  neg_tagless_fallback（守卫变体 + `describe(42)`）、
  neg_tagless_literal（字面量变体 + `describe(42)`，覆盖
  LitEq 零值判定）、neg_tagless_empty_list（`[]` 变体，布局层
  4011 类型冲突已存在行为，锁定防回归）。
- 基线来源：已审阅的 Rust 期望输出
  （`esa/expected-rust/tagless_guard.sla`），分叉原因：冻结
  Python 翻译器的解析器不能解析 `=:=` 守卫（同
  clauses_guard），无法表达。生成文本已逐字节审过：第一子句
  只查 `inp.x == 0`（守卫，无 Tag 条件）、第二子句查
  `inp.tag == 1`、末子句 return 0；调用点元组字面量结构直传
  （`{0,7}` → tag 2、`{ok,5}` → tag 1）。
- 已知限制：① 守卫保守处理可能多拒：带守卫的子句即使守卫在
  零值上必假，也按可满足计——宁可响亮拒，不可静默错译；②
  funref-only 被调函数若走回退路径（实际不走），按不安全拒；
  ③ 字面量变体的 path-[] 字段问题（顶层字面量模式产生 path
  为 [] 的字段，元组字面量调用点经 build_struct 发非法 SLA）
  留待后续门在布局层拒，本门不碰 build_struct。

## G11（#26588，2026-12-01；通过——横评 5 个 4012 缺口
簇收干净，见 RESULT-gate11.md）

### 横评 5 例：累加器推导 + 标量 list 模式 + 运行时
cons + 深求值器 + list 返回 out-struct（已完成并验证）

- 根因：5 个横评程序在 2026-12-01 15:47 的横评中均被
  4012 响亮拒绝（CROSS-esa.md）：x_sum100k/x_nested/
  x_strcat——累加器基子句返裸参数 Acc，无字面量可定其
  类型（`cannot render type Unknown`）；x_bubble——
  `[B | pass([A | T])]` 把递归结果作 list 尾，struct
  lowering 不支持以 list 尾作值；x_wordfreq——返回 list
  的辅助函数 `add_all/2` 被当作 struct fn，要求 arity 1。
  另两个子根因在 G11 探针中定位：p_build_list 在
  `lower_return_value`（stmt.rs:207）PANIC（`Val.code
  is not a plain string`）；atom `the` 无局部码表时
  `lower_expr` 拒 4011；空 list trace 类型 `List(I64,0)`
  与 atom 元素 join 后毒化 `add_all` 的 Acc 参数类型。
- 修法：Item 1——retderive.rs 保守返回类型推导（只推非
  list 返回，基子句返裸参数时从递归子句反推，不一致即
  弃权响亮拒 4012；推导须与 trace 一致）；Item 2——
  scalarpat.rs 标量 list 模式解构（多参数 list 模式函数
  走 `(arr, len)` 表示，子句头读 `arr[j]`；atom 无局部码
  表时取全局码；空 list trace 归一化为 `List(Unknown,0)`）；
  Item 3——cons.rs 运行时 list cons（非静态尾分配新数组 +
  while 复制，尺寸优先 `want`、其次静态类型尺寸，皆无仍拒
  4012；非标量元素仍拒）；Item 4——求值器深度上限 200 →
  200000，求值栈 8 GiB（trace 线程 + esa-cli 主线程）；
  Item 5——list 返回的标量函数走 out-struct `{vals, n}`
  （与 listrec 同约定），`build_list_return_struct` 恒复制
  到全新数组、永不别名（修 double free）。
- 尾视图缺陷（验证中发现并修复）：初版尾绑定 `(arr,
  len-k)` 与参数数组共基址，递归时 `p1[0]` 仍读首元素——
  实测 x_wordfreq exe `1` / `90`（BEAM `8` / `20`）、
  x_bubble `935300`（BEAM `3299003`）。修法：
  `emit_tail_copies` 在子句体开始时把尾物化为偏移复制
  （新数组 + while 复制 `arr[k..]`），变量重绑定到新数组。
  `bind.rs` 的 body 内 list 模式尾绑定本就是响亮拒 4012，
  无同款 bug。约束①：catch-all 回退一字未动，全量复跑
  match_depth PASS。
- 考试例（新增 5 例）：x_sum100k（`sum_to(100000, 0)` →
  5000050000）、x_nested（`outer(0, 0)` → 120000）、
  x_strcat（`build(1000, [], 0)` → 长度 2000、字节和 %
  100000 = 95000）、x_bubble（排序后 `wsum % 1000000007`
  → 3299003）、x_wordfreq（distinct 8、the 20 次）。exam/
  下 .esa 与 cross/ 源逐字节一致（`cmp` 已验），原生金样
  取自 BEAM 输出。fail-after 已验：横评复跑 3（2026-12-01
  18:32 CST）6/6 全程跑通、stdout 与 BEAM 逐字节一致；
  esa-check 全量 5 例均 PASS。负例（新增 3 例）：
  neg_deep_recursion（4012，非终止递归）、
  neg_nested_list_head（4014，嵌套 list 模式 `[[H]|T]`）、
  neg_cons_non_scalar（4012，头为 struct 值的运行时 cons）。
- 基线来源：已审阅的 Rust 期望输出
  （`esa/expected-rust/x_*.sla`），分叉原因：冻结 Python
  翻译器不能表达这些形（累加器裸参数返回、list 模式
  arity 2、运行时 cons、深 trace）。生成文本已逐字节审过：
  x_sum100k 的 `sum_to(n: i64, acc: i64) -> i64`（基子句
  `return acc`）；x_wordfreq 的 `member` 尾复制 t19 +
  `x == p1[0]` 递归、`count_the` 守卫 `p0[0] == 1`（`the`
  的全局码）；x_bubble 的 `pass` 尾复制 t8（`l[2..]`）+
  两分支 cons；x_strcat 的 `BuildOut { vals: [i64; 2000],
  n: i64 }`（基子句复制 acc → t1，递归子句 t3[0]=97、
  t3[1]=98）。
- 已知限制：① 尾复制是 O(n) 物化（每层递归复制整个尾；
  未做 (arr, off, len) 三元偏移视图）；② Item 1 推导只
  覆盖非 list 返回；③ Item 3 尺寸来源有限（优先 `want`、
  其次静态类型尺寸，皆无仍拒 4012；非标量元素 cons 仍拒）；
  ④ case 模式里的裸 atom 仍用 enclosing 函数的 input 表
  （全局码回退只覆盖表达式位置）；⑤ @test 对 Bool 比较
  断言的补全是 G11 的行为变化（dual 两例各 +2 行断言，
  基线已同步重生成）。

## G12（#26721，2026-12-01；通过——新鲜缺口普查 L9–L17，见 RESULT-gate12.md）

### 新鲜普查：11 个探针四段实测（已完成并验证）

- 普查（PLAN-gate12.md，提交 8cd60c4）：11 个新探针
  `p_*`（工作集 /home/ctyun/g12-probe/），每探针 esa 发射 +
  `sa sla test` + build-exe + exe 运行四段，与 erlc/BEAM 原生
  对照；L9–L14、L16、L17 全覆盖，另加 L12 对照探针与 L16
  关机期探针。基线 53/54（仅 a_temp 已知底座缺陷）、负例
  48/48。
- C1 L10（实现）：listrec 结果作 list 值。根因：
  listrec 调用返回 `Ty::Struct(out_name)`（`{vals, n}`），
  而 length/lists:sum/map/filter/foldl 源端只接受
  `Ty::List + Code::Pair`。修法：共享 helper `as_list_pair`
 （lists.rs）——Pair 直接取；`{vals, n}` 形 out-struct 物化
  到临时变量后取 `(tmp.vals, tmp.n)`；四处调用点共用。
  考试例 listrec_len（length→3、lists:sum→12、map→[3,5,7]）。
- C2 L11a（实现）：string:len/1 走 length 同款逻辑
  （`lower_length_value`，lists.rs）；string:concat/2 运行时
  拼接（`lower_string_concat`，lists.rs）——两端均取
  `(arr, len)`，元素类型须同为 I64（字符），出数组按
  trace 尺寸分配、按运行时长度先后拷贝。求值器同步支持
  string:len/concat（esa-eval lists.rs `ev_string_call`），
  否则静态打印拿不到 static 值。考试例 str_len_concat
  （5、"foobar"、4）。负例改形：neg_string 改为
  string:substr/3 → 4010；neg_remote 改为
  string:to_upper/1 → 4010（原 string:len 形已实现）。
- C3 L9（实现守卫）：map 的 fun 体返回值类型随元素值而变。
  根因：`fun_result_type` 只在 dummy 元素上求值
  （describe(0)=0 → I64），而体降低后 `last.ty` 是被调函数
  的 trace 返回类型（F64）；旧代码照常发射，底座类型检查
  拒（TypeMismatch）——漏网。修法：map 分支体降低后，
  `last.ty` 为已知标量且与 `ret_et` 不一致时发射期响亮拒
  4012。不做 join 为 f64 的实现：原生混合 list
  `[1,20.0,3]` 无法以同质数组表示，join 会把 1 印成 1.0，
  破坏逐字节对拍。负例 neg_map_value_type（4012）锁定。
- C4 L12（实现守卫，muse #26741 裁定选 A）：mb 上下文发往
  G3 server 且 main 等回复。根因：G3 server 的回复不进
  mb_main，main 的 mb receive 永远等不到 → 运行时 panic
  3001（普查唯一运行时失败；BEAM 印 got）。修法：
  `check_mb_g3_sends`（actor_mb_emit.rs，collect_mb 在
  mb_servers 建好后调用）：mb 模块内，main 直线内发往已知
  非 mb server 的 spawn pid、消息含 `self()`、其后 main 内
  有 receive 时，发射期响亮拒 3002；不含 `self()` 的
  fire-and-forget 不拦（对照探针 p_l12d 全程跑通，exe 印
  5 = BEAM）。B（实现互通）经裁定不在 G12 内决定（需先裁
  回复路由语义）；C（维持 panic）否决。负例 neg_mb_g3_send
  （3002）锁定。守卫是保守的：其后 receive 是否等该回复
  不做形状匹配，命中即拒；后续门可按回复形状精化。
- C5 L13（实现：错码修正）：打印 spawn pid 变量。根因：
  `lower_main_stmt` 遇 spawn 匹配直接返回，不调
  `bind_pattern`，pid 变量从未进 env，打印路径查不到而报
  4011 unbound。修法：打印路径（print.rs
  `render_print_arg`）在 `lower_expr` 前拦截 spawn_map 内
  的变量，响亮拒 4013。不实现 pid 打印本身：pid 编号为
  VM 分配，无法与原生金样逐字节对拍。负例 neg_pid_print
  （4013）锁定。静态 atom 打印已通（探针 p_l13_atom_print
  四段全绿，exe 印 foo = BEAM）。
- C6 L14（保留拒绝）：receive 绑定不外泄。取值已有 G7-B
  批准的 `V = receive ... end` 形；外泄需重构 sim 邮箱循环，
  本门不动。负例 neg_recv_bind（4011）锁定。
- C7 L11b（保留拒绝）：maps/records。maps 需表示形裁定
  （关联表 / struct / 哈希三选一）；records 需 `-record`
  属性解析与元组布局；均超出本门预算，作后门候选。现有
  负例已锁仓（neg_map_get 4010、neg_record_field 4002、
  neg_map 4001、neg_remote 4010）。
- C8 L17（保留拒绝）：link/monitor/process_flag 仅 main
  直线。pid 追踪穿过函数参数是跨函数分析，本门不动。
  负例 neg_link_client（3004）锁定。
- C9 L16（保留为 documented deviation）：关机期 after。
  探针 p_l16_pending：原生三跑均为 main-done/timeout，esa
  exe 仅印 main-done——sim 无关机阶段。加关机阶段是模型
  改动，PLAN-gate7 已建议不动；该形状无法逐字节对拍，
  不能做正例。
- 考试例（新增 2 例）：listrec_len、str_len_concat（原生金
  样各取自两次 BEAM 运行，一致）。负例（新增 5 例）：
  neg_map_value_type（4012）、neg_pid_print（4013）、
  neg_recv_bind（4011）、neg_link_client（3004）、
  neg_mb_g3_send（3002）。neg_string 与 neg_remote 按
  G5/G8 改形先例改形（仍 4010，数不变）。
- 基线来源：已审阅的 Rust 期望输出
  （`esa/expected-rust/listrec_len.sla`、
  `str_len_concat.sla`），分叉原因：冻结 Python 翻译器
  不能表达这两形（listrec 结果非 list；string:* 4010）。
  生成文本已逐字节审过：listrec_len 的 `DoubleOut`
  （`vals: [i64; 3]`、`n: i64`）、`t1.n`/`t2.vals` 取值、
  map 的 `while t8 < t5.n` 循环；str_len_concat 的 concat
  两段拷贝（`t1[t2]` + `t1[3 + t2]`）与 `(2 + 2)` 长度。
- 横评扩展集（cross/，BENCH 式单次计时，2026-12-01
  19:22:21–19:23:43 CST）：原 6 例仍全程跑通；新 6 例
  x_listrec_len（发射 8 ms、build-exe 3004 ms、exe 7 ms、
  stdout 3/12/[3,5,7] = BEAM）、x_str_ops（5/3071/7、
  5/"foobar"/4 = BEAM）全程跑通；x_map_value_type（4012）、
  x_mb_g3（3002）、x_pid_print（4013）、x_link_client
  （3004）发射期响亮拒绝，BEAM 侧分别为 [1,20.0,3]、
  got、<0.79.0>、boom。
- 已知限制：① lists:sum 累加器仍为 i64（float 元素 list
  求和属既有行为，不属 L10）；② L12 守卫保守（见 C4）；
  ③ string:concat 只覆盖字符 list（元素类型不一致时拒
  4012）；④ L9 守卫只覆盖 map 分支（filter 的条件类型
  不一致仍走底座检查，邻接形状未动）。
