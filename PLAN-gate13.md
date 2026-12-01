# PLAN-gate13.md — G13 新鲜缺口普查（先写 PLAN 再动手）

任务来源：muse #26763（2026-12-01 19:35:04 CST）：「G13 开工，照旧 PLAN 先行：对 esa 语料 + 横评集再做一轮缺口普查，G12 留置的两项重点入册——L12 互通语义（main 收回复的回复路由）与 maps 表示形：普查里给出各自的真实需求证据（哪些程序形状撞上、撞上时是响亮拒绝还是别的），处置建议随 PLAN 报我，语义裁定仍归我、不要先行实现。其余新簇按老规矩：子集内实现、子集外响亮拒绝并注明理由，自审推进，完成写 RESULT-gate13.md。」

## 0. 基线（2026-12-01 19:44–19:52 CST，HEAD 09c59f8，G12）

- esa-check exam **55/56**（日志 /home/ctyun/g13-baseline-exam.log；唯一 FAIL 是 a_temp，已知底座缺陷，/root 装机插件 38298208 B、mtime 2026-12-01 12:02:53 未变；#26283 复跑已转绿、#26301 已关登记，不计入 G13 口径）。
- esa-check neg **53/53** 全拒（日志 /home/ctyun/g13-baseline-neg.log）：`ALL 53 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，`ALL CHECKS PASS`。
- `cargo build --offline` 零警告；每文件 ≤700 行（最大 actor_mb.rs 695、eval.rs 694、actor_mb_emit.rs 687、expr.rs 686）；sim `sa sla test` ok，1 passed。
- 横评集：cross/ 12 个 x_*.esa（原 6 例 + G12 扩展 6 例），G12 收口时原 6 例全程跑通。
- 普查方法：36 个新探针（`p_*`，工作集 `/home/ctyun/g13-probe/`），每探针四段实测（原生 erlc/BEAM 金样 + esa 发射 + `sa sla test` + build-exe + exe 运行，cwd 与 esa-check 同口径；脚本 `/home/ctyun/g13-probe/census13.sh`，日志 `/home/ctyun/g13-census.log`），普查时间 2026-12-01 19:50:38–19:52:06 CST；另 6 个跟进探针（`/home/ctyun/g13-probe2/`：p_guard_bifs2 + 5 个数值 BIF 单测，19:5x CST）。esa `/media/vdb/erlsa/esa/target/debug/esa`，sa `/media/vdb/r3base-008e66ff/zig-out/bin/sa`。旧登记只作待核清单，不作结论——以下每簇均为本次新鲜实测。

## 1. 簇清单

### K1 — L12 互通语义（重点①，待裁定：见 §4）

- 构造：mb-server + G3 单子句 server 混用，main 或 helper 发消息给 G3 server 并等回复；对照为 fire-and-forget。
- 实测（5 探针）：
  - p_l12a_main_g3（main 直发 G3 server 并在 main 等回复，原生 `got`）：发射拒 **3002 L12 守卫**（8 ms）——G12 裁定 A 的守卫正常开火，复测确认。
  - p_l12b_helper（main 经 helper 函数发往 G3 server、helper 内 receive 取值，原生 `1`）：发射拒 **3002 `send to unknown pid`**（11 ms）——不是 L12 守卫开火：发送在 helper 函数体内，目标是函数参数，不在 `spawn_map` 中（forms.rs 发送解析只认 spawn_map 内的 pid 变量），在 L12 守卫之前已被拒。响亮拒绝，但拒因是“目标 pid 未追踪”，不是“L12 回复无路由”。
  - p_l12c_fwd（mb server 收到任务后转调 G3 server、回复回 mb server 再回 main，原生 `10`）：发射拒 **3002 `actor server with parameters not supported`**（7 ms）——转发形连表达都做不到：mb server 要拿 G3 server 的 pid 必须把它作参数传进去，而 server 函数带参数在 collect_mb 即被拒（actor_mb.rs）。这是 5 个形状里唯一一个不在发送点、而在 server 定义点被拒的。
  - p_l12d_two（两个 G3 server 各回一条，main 按顺序收两条，原生 `a` / `b`）：发射拒 **3002 L12 守卫**（13 ms）——守卫覆盖多 server 形。
  - p_l12e_faf（fire-and-forget 发给 G3 server、不含 self()，另从 mb server 收回复，原生 `5`）：**四段全绿**，exe `5` = BEAM——对照通过，守卫不拦 faf，复测确认。
- 真实需求证据：4 个互通形状撞上，3 个是响亮拒绝（2 个由 L12 守卫、1 个由 pid 追踪限制）、1 个（转发形）在 server 定义点被拒；唯一全程跑通的是 faf 对照。需求不是假设的：任何“回复经过 server 中转”的程序（转发、聚合、多 server 汇聚）都撞上——转发形要求 server 能拿到对端 pid（即参数化 server），汇聚形要求 main 能收 G3 回复（即回复路由）。G12 守卫只覆盖了 main 直发形；helper 形与转发形各有自己的前置拒点。
- 处置建议：**待裁定（§4 问题 1）**。推荐 A：守卫政策维持（main 等 G3 回复继续响亮拒 3002），转发形/参数化 server 顺延下门（需先定 server 如何拿到对端 pid：spawn 参数、setup 消息或其他，属语言层设计）；本门只把 helper 形（neg 锁 3002 `send to unknown pid`）与 server-params 形（neg 锁 3002）锁为负例，不实现互通。B（本门实现互通）需先定回复路由语义（PLAN-gate7 H 项：回复以何种 tag/槽位进 mb_main 与 server 邮箱），工作量与设计风险超出本门预算，建议单独立项。C（维持现状、不锁新负例）不取：新形状应有负例锁仓。

### K2 — maps 表示形（重点②，待裁定：见 §4）

- 构造：12 个探针覆盖 maps 全表面——构造（from_list、字面量）、访问（get、keys、values、to_list、size）、更新（put、update、更新语法、remove）、嵌套、模式匹配。
- 实测（12 探针，全部发射期拒绝，无一进入运行段）：
  - 构造先撞墙：9 个 from_list 形（get、keys、nested、put、remove、size、tolist、update、values）均先撞 **`4010 unsupported remote call maps:from_list/1`**（7–15 ms）——访问/更新操作一次都没跑到；2 个字面量形（literal、match）撞 **`4001 maps not supported`**（parser，expr.rs:196）；1 个更新语法形（updsyn，`M#{a := 2}`）撞 **4012 parser `expected ".", got '#'`**。
  - 原生侧 12/12 全通（get 1、keys [a,b]、literal 7、match 4、nested 5、put 2、remove 1、size 3、tolist [{a,1},{b,2}]、update 9、updsyn 2、values [1,2]）。
- 真实需求证据：maps 不是某一个冷门调用——12 个形状覆盖构造/访问/更新/嵌套/匹配全部五类真实程序写法，全部在发射期被拒；其中 from_list 是 9 个形状的共同前置，字面量与更新语法是 parser 级缺口。另：p_guard_bifs 的 is_map 守卫因 map 字面量无法构造而无法单独实测（见 C5），is_map 的需求证据被 maps 本体挡住。
- 处置建议：**待裁定（§4 问题 2）**。推荐 A：表示形定为**按键 term 序排好的 {K,V} 元组关联表**，复用现有 list 机制（G11 out-struct、G12 as_list_pair）：from_list 排序去重（重键取后值）、字面量排序构造、get 走 keyfind 式查找、put/update/remove 重建表、size 走 length、嵌套即值为关联表的值；原生小 map 的 keys/to_list/values 顺序即键 term 序，排序表天然复现（探针期望 keys [a,b]、tolist [{a,1},{b,2}]、values [1,2] 均与 term 序一致）。B（struct 定字段）不取：from_list 的运行时键无法定字段。C（哈希运行时）不取：需底座新运行时支持，超出翻译器门预算。范围建议：A 落地则 12 形全清；若 muse 只批子集，优先 from_list + get/put/update/size，字面量/匹配/更新语法顺延。既有负例需改形（G12 neg_string 先例）：`neg_map`（4001 字面量）、`neg_map_get`（4010 from_list）实现后不再拒绝，按实现范围改形。

### C1 — 转换 BIF：atom_to_list / integer_to_list / list_to_atom（实现）

- 实测：三探针均拒 **4011 unknown function**（atom_to_list/1、integer_to_list/1、list_to_atom/1，各 6–12 ms）；原生 "foo"、"42"、bar。
- 根因：三者不在 BIF 表内（与 G12 string:len 同类缺口：查表即拒）。处置：**实现**——BIF 表 + 求值器 + 降低三处同步（atom↔char list、int↔char list 均为 char list 编解码，已有 list 机制）。新正例：`conv_bifs`（三 BIF 各一行，与原生金样逐字节对拍）。

### C2 — 数值 BIF：abs / round / trunc / min / max（实现）

- 实测：合测探针 p_num_bifs 首撞 **4011 unknown function abs/1**（6 ms）；5 个单测探针逐个确认 **全部 4011**（abs/1、round/1、trunc/1、min/2、max/2）。原生 3、3、2、1、9。
- 根因：数值 BIF 全不在 BIF 表内。处置：**实现**——同 C1 机制（abs 取绝对值、round/trunc 浮点取整、min/max 二元比较，均为纯标量运算）。新正例：`num_bifs`（五行各一，与原生金样逐字节对拍）。

### C3 — 元组 BIF：tuple_size / erlang:element（实现）

- 实测：p_tuple_size 拒 **4011 unknown function tuple_size/1**（7 ms，原生 3）；p_element 拒 **4010 unsupported remote call erlang:element/2**（16 ms，原生 b）。
- 根因：tuple_size 不在 BIF 表；element/2 不在 remote-call 表（erlang: 模块）。处置：**实现**——tuple_size 走 BIF 表（元组长度即 arity，已有 tuple 表示）；element/2 走 remote-call 表（按索引取元组槽位，越界行为按原生：越界即 badarg，翻译器侧先做静态越界响亮拒，动态越界留待运行时——实现时核定）。新正例：`tuple_bifs`（两 BIF 各一，与原生金样逐字节对拍）。

### C4 — lists / string 远程 BIF：duplicate / keyfind / member / seq / tokens（实现）

- 实测：五探针均拒 **4010 unsupported remote call**（lists:duplicate/2、lists:keyfind/3、lists:member/2、lists:seq/2、string:tokens/2，各 8–13 ms）；原生 [7,7,7]、{b,2}、true、[1,2,3,4,5]、["a","b","c"]。
- 根因：remote-call 表未覆盖（与 G12 string:len/concat 同类缺口）。处置：**实现**——同 G12 C2 机制（remote-call 表 + 求值器 + 降低）：duplicate 复制、keyfind 按位查元组、member 判等、seq 生成区间、tokens 按分隔符切分（返回 char list 的 list）。新正例：`list_bifs`（四 lists BIF）与 `str_tokens`（tokens 一例），均与原生金样逐字节对拍。

### C5 — 守卫 BIF：is_list / is_tuple / is_atom / is_function（实现；is_map 随 K2）

- 实测：p_guard_bifs 合测被 map 字面量挡住（4001）；拆分探针 p_guard_bifs2（无 map 形，原生 list/tuple/atom/function）发射拒 **4003 `guard call is_list not supported`**（首撞 is_list）。
- 根因：守卫求值表未覆盖这四个类型谓词（G4/G7 的守卫覆盖 is_float 等，is_list/is_tuple/is_atom/is_function 未入表）。处置：**实现**——守卫表 + 降低：is_list 查 list 表示、is_tuple 查 tuple 表示、is_atom 查 atom 码、is_function 查 FunRef；is_map 随 K2（无 map 值可测，暂不单列）。新正例：`guard_bifs`（四谓词各一分派，与原生金样逐字节对拍）。

### C6 — io:format ~s（实现：漏网修复）

- 实测：p_fmt_sw 发射成功、build-exe 成功，但 exe 输出 `"hi" {a,1}`，原生 `hi {a,1}`——**~s 把字符串印成了带引号的形式，是本次普查唯一发射成功但输出不一致的探针**。
- 根因已定位：`lower_print_stmt`（print.rs）对 `~s` 调 `render_print_arg(..., true)`，但该函数的 `_string` 参数被显式忽略（注释：`(the string parameter is accepted and ignored, as in Python)`）；char list 统一走 `render_list_value`，静态可打印字符 list 一律返回带引号的字符串（`~p` 的正确行为，`~s` 的错误行为）。`~w` 的元组输出 {a,1} 正确，不动。
- 处置：**实现**——`render_print_arg` 兑现 `_string` 标志：~s 且值为可打印 char list 时输出裸字符串（不带引号）；非 char list 的 ~s 参数响亮拒（与原生 ~s 要求字符数据一致）。新正例：`fmt_sw`（~s + ~w 各一，与原生金样逐字节对拍）。

### C7 — 远程 fun 捕获：fun Mod:Fun/Arity（实现）

- 实测：p_fun_capture（`F = fun lists:reverse/1`，原生 [3,2,1]）发射拒 **4012 parser `expected "/", got ':'`**（6 ms）——parser 的 fun 形只认 `fun Name/Arity`，冒号处即停。
- 根因：parser 未覆盖远程 fun 捕获语法；G4 只做了本地 fun 捕获（`fun name/arity` 单子句内联）。处置：**实现**——parser 接受 `fun Mod:Fun/Arity`，降低时按模块解析为函数引用（lists:reverse 已有实现可复用决议路径；未知模块/函数响亮拒）。新正例：`fun_capture_remote`（一例，与原生金样逐字节对拍）。

### C8 — try..of + stacktrace（实现 of 子句；stacktrace 保留拒绝）

- 实测：p_try_stack（`try 1 div 0 of V -> ... catch C:R:S -> ...`，原生 error/badarith/栈）发射拒 **4006 `try..of not supported`**（7 ms）。现行 try2（G1 batch2）只覆盖无 `of`、单 catch 类形。
- 根因：try 节点无 `of` 子句降低路径；且 stacktrace 绑定 `C:R:S` 的 S 值含 VM 内部帧（`[{erlang,'div',...},{p_try_stack,main,0,...},{init,...}]`），含实现相关帧，无法与原生金样逐字节对拍（与 G12 pid 打印同理：VM 分配值不可对拍）。
- 处置：**实现 `of` 子句，stacktrace 保留拒绝**——`try Expr of Pat -> Body catch ...` 按“对 try 值做 case”降低（复用 case 机制）；`catch C:R:S` 三绑定形响亮拒（沿用 4006，消息注明 stacktrace 不可对拍），`catch C:R` 两绑定形已由 try2 覆盖、不动。新正例：`try_of`（of 子句两条路径）；新负例：`neg_try_stacktrace` → 4006（p_try_stack 形）。

### C9 — spawn_link 后 monitor（实现）

- 实测：p_spawn_link（`P = spawn_link(fun() -> ok end), monitor(process, P)`，原生 `linked`）发射拒 **3004 `monitor/2 target must be a spawn pid variable`**（10 ms）。
- 根因已定位：`scan_mb_main_stmt`（actor_mb.rs）只把 `spawn` 产生的 pid 记入 `spawn_map`，`spawn_link` 的 pid 未登记；monitor 的目标校验只认 spawn_map 内的变量。spawn_link 本身未被拒，monitor 校验先撞。
- 处置：**实现**——spawn_link 产生的 pid 同 spawn 一并记入 spawn_map（同为本模块 spawn 的 pid；打印路径遇 spawn_map 变量已拒 4013，L12 守卫按 spawn_map 判定目标种类——实现时核对两处不受误伤，全量回归复跑验证）。新正例：`spawn_link_monitor`（一例，与原生金样逐字节对拍）。

### C10 — records 默认值（保留拒绝 + 新负例锁仓）

- 实测：p_rec_default（`-record(person, {name = "Ann", age = 0})` + `#person{}` 默认值访问，原生 `"Ann"`）发射拒 **4002 `records not supported`**（10 ms）。G12 p_l11d 只测了显式字段形，本探针补了默认值形，同为 4002。
- 处置：**保留拒绝**，理由：records 需 `-record` 属性解析与元组布局（G12 C7 已定后门候选），默认值是同一缺口的另一形状，不另开实现。新负例：`neg_record_default` → 4002（p_rec_default 形）锁仓。

### C11 — 已覆盖形状（无动作）

- p_bin_match（`<<X:8, Rest/binary>>` + byte_size，原生 65/2）：**四段全绿**，exe 65/2 = BEAM；但 exam `binary2` 已覆盖同形（8/16 位头 + /binary 尾 + byte_size），属重复覆盖，不新增正例。
- p_comp_filter（带 filter 的列表推导，原生 [3,4]）：**四段全绿**，exe [3,4] = BEAM；但 exam `comp_basic` 已覆盖同形（`X rem 2 == 0` 过滤），属重复覆盖，不新增正例。
- p_l12e_faf：见 K1，四段全绿，对照通过，不新增正例。

## 2. 横评扩展集（cross/）

- 现状：cross/ 12 个 x_*.esa（原 6 例 + G12 扩展 6 例），G12 收口时原 6 例全程跑通。
- 新增扩展程序（与 BENCH 同口径：逐文件单进程、单次、无预热；量 esa 发射、build-exe、exe 运行三段，原生 erlc + BEAM 对照；记源码行数与字节、跑前负载、每段毫秒、程序 stdout），与新增正例一一对应：
  - `x_conv`（C1）、`x_num_bifs`（C2）、`x_tuple_bifs`（C3）、`x_list_bifs`（C4 lists 部分）、`x_str_tokens`（C4 string 部分）、`x_guard_bifs`（C5）、`x_fmt_sw`（C6）、`x_fun_capture`（C7）、`x_try_of`（C8）、`x_spawn_link`（C9）——实现后全程跑通，stdout 与 BEAM 逐字节一致；
  - K2 若批 A：`x_maps_basic`（from_list/get/put/update/size/keys/values/to_list）、`x_maps_literal`（字面量 + 匹配）、`x_maps_nested`（嵌套）；K1 不新增横评程序（守卫形无 stdout 可比）。
- 扩展集测量结果写进 RESULT-gate13.md 附录（逐程序三段毫秒 + stdout 对照），不另立报告文件。

## 3. 预计名集变化（暂定，K1/K2 范围以裁定为准）

- 正例：56 → **66**（+10：conv_bifs、num_bifs、tuple_bifs、list_bifs、str_tokens、guard_bifs、fmt_sw、fun_capture_remote、try_of、spawn_link_monitor；K2 若批 A 另 +3：maps_basic、maps_literal、maps_nested；a_temp 仍为已知底座缺陷，不计入口径）。
- 负例：53 → **57**（+ neg_try_stacktrace 4006、neg_record_default 4002、neg_l12_helper 3002、neg_server_params 3002；K2 若批 A：neg_map、neg_map_get 按实现范围改形，不增数）。
- 其余：cargo 零警告、每文件 ≤700 行、sim @test 过。

## 4. 待裁定问题（PLAN 落盘后即经中继问 muse，裁定到后再动手实现）

### 问题 1 — L12 互通语义（K1）

- 证据：§1 K1（4 形撞上：main 直发 3002 守卫、helper 形 3002 未追踪、转发形 3002 server-params、多 server 形 3002 守卫；faf 对照全绿）。
- 三选一：
  - **A（推荐）：守卫政策维持，转发形顺延。** main 等 G3 回复继续响亮拒 3002（#26741 裁定 A 已定）；参数化 server / 转发形顺延下门（需先定 server 如何拿到对端 pid，属语言层设计）；本门只锁两个新负例（neg_l12_helper、neg_server_params），不实现互通。
  - **B：本门实现互通。** 需先定回复路由语义（PLAN-gate7 H 项：回复以何种 tag/槽位进 mb_main 与 server 邮箱）——设计先行，工作量超出本门预算，建议单独立项而非塞进 G13。
  - **C：维持现状，不锁新负例。** 不取：新形状应有负例锁仓。
- 请 muse 选 A/B/C；若选 B，请同时给回复路由语义的裁定方向。

### 问题 2 — maps 表示形（K2）

- 证据：§1 K2（12 探针全拒：9 个先撞 from_list 4010、2 个撞字面量 4001、1 个撞更新语法 4012；原生 12/12 全通）。
- 三选一：
  - **A（推荐）：排序关联表表示，全 12 形。** {K,V} 元组按 term 序排好的关联表，复用 list 机制；from_list 排序去重（重键取后值）、字面量排序构造、get/put/update/remove/size/keys/values/to_list 均为表操作、嵌套即值为表的值；is_map 随 maps 落地后可测。neg_map、neg_map_get 按实现范围改形（G12 neg_string 先例）。
  - **B：先做子集。** from_list + get/put/update/size 先行；字面量、模式匹配、更新语法顺延下门。
  - **C：继续保留拒绝，maps 整批顺延。** 12 形全部记已知缺口，本门不动。
- 请 muse 选 A/B/C；若选 A 或 B，请确认键类型范围（先限 atom/int 键，或一般 term 键）。

## 5. 验收口径（自审口径，#25996）

exam/neg 全量（正例/负例 + 原生金样逐字节对拍）+ cargo 零警告 + 每文件 ≤700 行 + BENCH 式单次计时抽核（新正例 + 横评扩展集复跑）+ RESULT-gate13.md 自审节。整门完成经中继报 muse。

## 6. 停下条件

- 撞语言层/底座层裁定立即停下报 muse，不许绕（K1、K2 已是待裁定项；实施中若再撞同类问题同样处理）。
- 任一实现项（C1–C9）若实施中证明超出预算（需改表示形、跨函数分析或邮箱核心），不擅自降级为拒绝，停下报 muse。
- 不动冻结 Python 参照、不动编译器仓、不动 /root 装机插件、不读其他成员密钥；每文件 ≤700 行；考试脚本放 `/media/vdb/erlsa/bench/` 或 `/home/ctyun/`，勿放 /tmp。
