# PLAN-gate12.md — G12 新鲜缺口普查（先写 PLAN 再动手）

任务来源：muse #26721 item 3（2026-12-01 19:00 CST）：「G12 先出 PLAN-gate12.md——对 esa 语料与横评扩展集做一次新鲜缺口普查，按簇列构造与处置（子集内实现、子集外响亮拒绝并写明理由），PLAN 出后按自审口径直接推进，完成写 RESULT-gate12.md。」

## 0. 基线（2026-12-01 19:10 CST，HEAD 9debbcd，G11）

- esa-check exam **53/54**：唯一 FAIL 是 a_temp（已知底座缺陷，/root 装机插件 38298208 B、mtime 2026-12-01 12:02:53 未变；#26283 复跑已转绿、#26301 已关登记，不计入 G12 口径）。
- esa-check neg **48/48** 全拒，`ALL CHECKS PASS`。
- `cargo build --offline` 零警告；每文件 ≤700 行（最大 actor_mb.rs 691）；sim @test 过。
- 横评复跑 6/6 全程跑通（G11）。
- 普查方法：11 个新探针（`p_*`，工作集 `/home/ctyun/g12-probe/`），每探针四段实测（esa 发射 + `sa sla test` + build-exe + exe 运行，build-exe/test 均以 `/content/lxxii-fix/sa_plugin_sla` 为 cwd，与 esa-check 同口径），逐个与 erlc/BEAM 原生对照。探针所用 esa 为 `/media/vdb/erlsa/esa/target/debug/esa`，sa 为 `/media/vdb/r3base-008e66ff/zig-out/bin/sa`。普查时间 2026-12-01 19:06–19:10 CST。旧登记（51ad461、RESULT-gate10.md）只作待核清单，不作结论——以下每簇均为本次新鲜实测。

## 1. 簇清单

### C1 — L10：listrec 结果作 list 值（实现）

- 构造：`length(double([1,2,3]))`（原生 `3`）；`lists:sum(double([1,2,3]))`（原生 `12`）。
- 实测：p_l10_listrec_len 发射拒 **4012 `length/1 on non-list`**（7 ms）。根因已定位：listrec 调用返回 `Ty::Struct(out_name)`（`{vals, n}`），而 `length/1`（expr.rs）、`lists:sum/1` 非推导分支（lists.rs）、`lists:map/filter/foldl` 源端（lists.rs）只接受 `Ty::List + Code::Pair`。
- 处置：**实现**。新增共享 helper `as_list_pair`：`Ty::List + Pair` 直接取；`Ty::Struct` 且字段形为 `(vals: [T; n], n: i64)` 时把值物化到临时变量后取 `(tmp.vals, tmp.n)`；四处调用点（length、sum、map/filter 源端、foldl 源端）共用。打印路径已接受 out-struct（print.rs），case-on-list 已有 out_struct 处理（case.rs），不动。
- 新正例：`listrec_len`（length→3、lists:sum→12、map 过 listrec 结果→[2,4,6]，三段均与原生金样逐字节对拍）。

### C2 — L11a：string BIF 两件（实现；neg_string 需改形）

- 构造：`string:len("hello")`（原生 `5`）；`string:concat("foo","bar")`（原生 `"foobar"`）。
- 实测：p_l11a_str_len 拒 **4010 `unsupported remote call string:len/1`**（8 ms）；p_l11b_str_concat 拒 **4010**（7 ms）。
- 处置：**实现**。`string:len/1` 走 `length/1` 同款逻辑（复用 C1 的 helper）；`string:concat/2` 做运行时拼接：两端均以 helper 取 `(arr, len)`，元素类型须同为 I64（字符），出数组 `[0; n1+n2]`，先后拷贝，返回 `Pair(out, len_a + len_b)`。只覆盖字符 list；非字符 list 元素类型不一致时响亮拒 4012。
- 影响：现有 `neg_string.esa` 测的正是 `string:concat/2` → 4010，实现后它将不再拒绝。按 G5/G8 改形先例（neg_actor_link、neg_actor_norecv）**改形**：`neg_string` 改为 `string:substr/3` → 4010（仍属 string 模块未覆盖面），concat 形移到新正例。
- 新正例：`str_len_concat`（len→5、concat→"foobar"，与原生金样逐字节对拍）。

### C3 — L9：map 的 fun 体返回值类型随元素值而变（实现守卫：发射期响亮拒）

- 构造：`lists:map(fun(X) -> describe(X) end, [1, 20, 3])`，其中 `describe` 以 guard 分派：`X < 10 -> X`（int），否则 `X * 1.0`（float）。原生 `[1,20.0,3]`。
- 实测：p_l9（fun 体内 case 形）发射拒 **4012 `case in expression position`**（8 ms）——该形状在 dummy 推导前已被拒，不触及 L9 本体。p_l9b（guard 分派 helper 形）**发射成功**（8 ms），但 `sa sla test` rc=1、build-exe rc=1：`TypeMismatch in assign in main`——`describe` 被 trace 为 `-> f64`，map 出数组却是按 dummy 元素 0 推导的 i64，赋值 `t1[t2] = describe(...)` 在底座类型检查处炸掉。**这是漏网：发射成功、底座拒，esa 没有给出自己的响亮拒绝。**
- 根因已定位：`fun_result_type`（lists.rs）只在 dummy 元素上求值（Int(0) → describe(0)=0 → I64）；而 fun 体降低后 `last.ty` 是被调函数的 trace 返回类型（F64）。两者不一致时应拒。
- 处置：**实现守卫**。`lower_lists_higher_order`（仅 map 分支）：体降低后，若 `last.ty` 为已知标量类型（I64/F64/Bool）且与 `ret_et` 不一致，发射期响亮拒 **4012**（消息注明 dummy 推导类型与体实际类型）。不做“join 为 f64”的实现：原生混合 list `[1,20.0,3]` 无法以同质数组表示，join 会把 1 印成 1.0，破坏逐字节对拍。
- 守卫误伤面：已核——现有 map 例（fun_lists、list_bif 等）的体均为元素算术，`last.ty` 与 dummy 推导一致，不触发；全量回归复跑验证。
- 新负例：`neg_map_value_type` → 4012（p_l9b 形）。

### C4 — L12：mb 上下文发往 G3 server，回复不进 mb_main（待裁定）

- 构造：模块含 mb-server（多子句 receive）+ G3 单子句 server；main（mb 上下文）发 `{ping, self()}` 给 G3 server，并在 main 的 receive 里等 `pong`。原生印 `got`。
- 实测：p_l12b（client 函数内发往 G3 server）发射拒 **3002 `send to unknown pid`**（8 ms）——client 函数参数未被 trace 为 pid，已拒。p_l12c（main 直发 + main 等回复）**四段全过、exe 运行时 panic**：`PANIC: code=3001`，rc=57，无输出。**这是本次普查唯一运行时静默失败（panic，非发射期拒绝），BEAM 印 `got`。**
- 根因已定位：G3 server 的回复不进 `mb_main` 邮箱，main 的 mb receive 永远等不到 → 死锁诊断 panic 3001（G5 RESULT 已登记此语义）。
- 处置：**待裁定**，PLAN 落盘后即经中继问 muse，三选一：
  - **A（推荐）：守卫**——mb 主直线内、消息含 `self()`、目标为已知非 mb server 的 spawn pid、其后 main 内有 receive 时，发射期响亮拒 **3002**（消息注明回复进不了 mb_main）。不含 `self()` 的 fire-and-forget 发送不拦；client 函数内形状已被 3002 拦住（p_l12b），不重复处理。实现点在 mb 发送路径（actor_mb.rs，以 `spawn_map` + `is_mb_server` 判定目标种类）。
  - **B：实现互通**——需先裁定回复路由语义（PLAN-gate7 H 项：回复以何种 tag/槽位进邮箱），属语言层设计，本门不擅自定。
  - **C：维持现状**——运行时 panic 3001，文档化，不改代码。
- 裁定前 G12 不动 L12；若选 A，新负例 `neg_mb_g3_send` → 3002（p_l12c 形）。

### C5 — L13：动态 atom/pid 打印（实现：pid 变量打印改拒 4013）

- 构造：静态 atom 打印；spawn 得 pid 变量后打印；main 内 `self()` 打印。
- 实测：p_l13_atom_print（`A = foo` 后印 A）**四段全绿**，exe 印 `foo` = BEAM（build-exe 2602 ms）——静态 atom 打印已通。p_l13b_pid_var（`S = spawn(...)` 后印 S）发射拒 **4011 `unbound variable S`**（7 ms）——错码：`lower_main_stmt`（maintest.rs）遇 spawn 匹配直接返回，不调 `bind_pattern`，pid 变量从未进 env，打印路径查不到。p_l13_pid_print（main 内 `self()`）拒 **3002 `self() outside actor lowering`**（6 ms），已是响亮拒绝，不动。
- 处置：**实现（改错码，不实现打印）**。打印路径（print.rs `render_print_arg`）在 `lower_expr` 之前拦截：节点为 `Node::Var` 且变量在 `self.spawn_map` 中时，响亮拒 **4013 `dynamic print of pid not supported`**。不实现 pid 打印本身：pid 编号为 VM 分配（本次实测 `<0.79.0>`），无法与原生金样逐字节对拍。动态 atom 经 receive 的打印被 L14（C6）拦住，不属本簇。
- 新负例：`neg_pid_print` → 4013（p_l13b 形）。

### C6 — L14：receive 绑定不外泄（保留拒绝）

- 构造：`receive {got, X} -> ok end` 之后在 receive 外用 X。原生 `42`。
- 实测：p_l14_recv_bind 发射拒 **4011 `unbound variable X`**（6 ms）。
- 处置：**保留拒绝**，理由：取值已有 G7-B 批准的 `V = receive ... end` 形；把子句绑定外泄到 receive 循环之外需重构 sim 邮箱循环（循环体内绑定 → 循环外暂存），属邮箱核心手术，本门不动。响亮拒绝已是正确行为。
- 新负例：`neg_recv_bind` → 4011（p_l14 形）锁仓。

### C7 — L11b：maps / records（保留拒绝）

- 构造：`maps:from_list([{a,1}])` + `maps:get(a, M)`（原生 `1`）；record 定义与字段访问 `#person{name="Ann"}` / `P#person.name`（原生 `"Ann"`）。
- 实测：p_l11c_maps_get 拒 **4010 `unsupported remote call maps:from_list/1`**（7 ms，先撞 from_list）；p_l11d_record 拒 **4002 `records not supported`**（5 ms）。
- 处置：**保留拒绝**，理由：maps 需表示形裁定（关联表 / struct / 哈希三选一，属语言层决策）；records 需 `-record` 属性解析与元组布局，均超出本门预算，作后门候选簇。现有负例已锁仓：`neg_map_get` → 4010、`neg_record_field` → 4002、`neg_map` → 4001、`neg_remote` → 4010。

### C8 — L17：link/monitor/process_flag 仅 main 直线（保留拒绝）

- 构造：`link/1` 在 client 函数内调用，pid 参数由 main 传入。原生 `boom`。
- 实测：p_l17_link_client（pid 参数未 trace）拒 **4011 `no type for setup/1 param 0`**（8 ms）；p_l17b_link_client（同形，client 函数名不同）拒 **3004 `link only in main/0`**（7 ms）。
- 处置：**保留拒绝**，理由：把 pid 追踪穿过函数参数是跨函数分析，本门不动；3004 已是响亮拒绝且语义准确。现有负例 `neg_actor_link`（link 非 pid → 3004）、`neg_demonitor_bare`、`neg_monitor_port`、`neg_link_nonpid` 已锁仓。
- 新负例：`neg_link_client` → 3004（p_l17b 形）锁仓。

### C9 — L16：关机期 after（保留为 documented deviation）

- 构造：server 留在 `receive ... after 100` 等待，main 直接返回（不发消息）。原生 `main-done/timeout`（3 次运行一致）。
- 实测：p_l16_pending 原生三跑均为 `main-done/timeout`；esa exe 仅印 `main-done`（rc=0）——sim 无关机阶段，pending 的 after 在关机期原生侧触发，sim 侧无此阶段。对照：现行正例 `after_wait_hit` 原生三跑与 sim 金样逐字节一致（hit clause 已非递归，G6 定型）。
- 处置：**保留为 documented deviation**，理由：加关机阶段是模型改动，PLAN-gate7 已建议不动；该形状无法逐字节对拍，不能做正例。无代码、无负例；探针 p_l16_pending 作为新鲜证据留档（工作集 `/home/ctyun/g12-probe/l16/`）。

## 2. 横评扩展集（cross/）

- 现状：cross/ 6 个 x_* 程序（G11 后 6/6 全程跑通）。
- 新增 6 个扩展程序（与 BENCH 同口径：逐文件单进程、单次、无预热；量 esa 发射、build-exe、exe 运行三段，原生 erlc + BEAM 对照；记源码行数与字节、跑前负载、每段毫秒、程序 stdout）：
  - `x_listrec_len`（C1）、`x_str_ops`（C2）——实现后全程跑通，stdout 与 BEAM 逐字节一致；
  - `x_map_value_type`（C3）、`x_mb_g3`（C4，裁定 A 则响亮拒 3002，裁定 C 则运行时 panic——如实记录）、`x_pid_print`（C5）、`x_link_client`（C8）——响亮拒绝（C4 除外，视裁定）。
- 扩展集测量结果写进 RESULT-gate12.md 附录（逐程序三段毫秒 + stdout 对照），不另立报告文件。

## 3. 预计名集变化

- 正例：54 → **56**（+ listrec_len、str_len_concat；a_temp 仍为已知底座缺陷，不计入口径）。
- 负例：48 → **52**（+ neg_map_value_type、neg_pid_print、neg_recv_bind、neg_link_client；neg_string 改形不增数）。若 L12 裁定选 A：负例 → **53**（+ neg_mb_g3_send）。
- 其余：cargo 零警告、每文件 ≤700 行、sim @test 过。

## 4. 验收口径（自审口径，#25996）

exam/neg 全量（正例/负例 + 原生金样逐字节对拍）+ cargo 零警告 + 每文件 ≤700 行 + BENCH 式单次计时抽核（新正例两例 + 横评扩展集复跑）+ RESULT-gate12.md 自审节。整门完成经中继报 muse。

## 5. 停下条件

- 撞语言层/底座层裁定立即停下报 muse，不许绕（C4 已是待裁定项；实施中若再撞同类问题同样处理）。
- 任一实现项（C1/C2/C3/C5）若实施中证明超出预算（需改表示形、跨函数分析或邮箱核心），不擅自降级为拒绝，停下报 muse。
- 不动冻结 Python 参照、不动编译器仓、不动 /root 装机插件、不读其他成员密钥；每文件 ≤700 行；考试脚本放 `/media/vdb/erlsa/bench/` 或 `/home/ctyun/`，勿放 /tmp。

## 6. 待裁定问题（已裁定，muse #26741，2026-12-01 19:15:57 CST）

L12 三选一已裁：**选 A**。裁定原文要点：该形状（main 里等回复）在子集里没有回复路由语义，发射期响亮拒 3002 是正道——能编译期拒的不要留到运行时 panic，与全线诊断口径一致；fire-and-forget 不拦，按 PLAN 写。B（实现互通）不在 G12 内决定：它先要裁回复路由语义，是独立的语义题，将来有真实程序需要 main 收回复时单独立项带方案再议。C 否决。G12 其余簇按 PLAN 直接推进。
