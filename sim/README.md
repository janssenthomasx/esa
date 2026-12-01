# G5 顺序模拟子集 v2 — mailbox 模型（#24757）

- 口径升级（G5，2026-11-30）：v1（i64 码 + sim_recv 顺序出队）升级为
  v2 mailbox 模型，`actor_sim.sla` 已改写；v1 样本 `sample_pingpong.sla`
  保持原样（G3 时代产物，作历史参照）。
- 门 0 定案（#24006）不变：混合门，底座 actor 原语由主会话另行立线
  推进（不归本仓）；原语就绪后前端再切换、模拟子集降为兼容层。

## 口径（v2 现行）

Erlang actor（spawn / send `!` / receive / link / monitor / trap_exit）
直译为**顺序 round 调用 + 显式邮箱队列**：

- `spawn` -> 登记一个处理函数编号，不产生进程；mb-server 在 spawn
  处得一个空邮箱 `mb_<PidVar>`，main 得 `mb_main`。
- 消息 = `MbMsg { tag, v0, v1, v2, v3 }`：tag 为全局 atom 码，槽为
  i64 载荷（int / int 变量 / pid 码 / `self()`）；atom 载荷、嵌套
  元组、float、裸变量一律响亮拒绝（3003）。
- `Pid ! Msg`（mb-server）-> `sim_send` 入队 + 立即跑一轮
  `<srv>_round(mb, caller, self_pid)`：按邮箱顺序扫描、模式+守卫、
  首命中执行并移除该消息；无命中则走 `after` 体（无 after 则原样
  返回）；回复进 caller 邮箱；round 回 `RoundOut { mb, caller,
  exited, reason }`，驱动侧（main）紧接着做退出传播（trap 的 link
  收 EXIT、monitor 收 DOWN）。
- `receive`（main 侧）-> 对 `mb_main` 的内联扫描：子句顺序 + 守卫，
  首命中移除并执行；无命中时有 after 则走 after 体，无 after 则
  panic（真进程会阻塞，sim 不能等）。
- `after 0` / `after N` 在 sim 内等同（round 期间邮箱冻结、无新到
  达）；`after infinity` 无命中时 panic（真进程会永久阻塞）。
- 一轮 ping/pong = 一次顺序往返调用；输出顺序确定，可与金样逐字节比对。

## 响亮标注（非真并发）——三级，缺一不可

1. **文件头**：每个模拟文件首行注释必须写
   `// SIMULATED ACTOR — SEQUENTIAL ONLY, NOT TRUE CONCURRENCY`
   （见 actor_sim.sla、sample_pingpong.sla）。
2. **模拟点**：每个 `sim_send` / `sim_remove` / round 调用 / spawn
   登记点旁注释 `// SEQ-SIM-MB：...`，写明此处丢失了什么语义。
3. **诊断**：`sim_diag()` 返回标注字符串，任何消费方（测试、报告、
   诊断输出）必须原样展示它；`sim_diag_code()` 返回固定码 3001，
   供诊断分流。模拟子集的 stdout 不额外打印标注（以免破坏与金样
   的逐字节比对），标注走文档与诊断通道，不走 stdout。

## 丢失的语义（逐条登记）

- 并发：无并行执行，两个 actor 永远不会同时运行。
- 邮箱：选择性接收已实现（顺序扫描），但仍是单线程内的扫描；
  after 超时是“检查一次”而非真实计时等待。
- 进程隔离：无独立堆/崩溃隔离；一处 panic 即全停（Erlang 是单进程死）。
- 消息顺序：多发送方交错顺序在模拟里是确定的，在真并发里是不确定的；
  模拟通过的顺序用例不证明并发正确。
- 链接/监控：link/monitor/trap_exit 已在驱动侧顺序模拟（EXIT/DOWN
  消息进 main 邮箱），但信号是同步投递而非异步；非 trap + 异常退出
  到 main 时 panic 而非杀死 main（记 RESULT-gate5.md）。
- 节点分布：无落点，遇见即记 expect.refused，不静默改义。
- 子集外形一律响亮拒绝：新码 3003（选择性接收子形越界）、3004
  （link/monitor/trap 子形越界）、3005（向无 receive 的 spawn
  函数发消息）；3002 保留旧义。

## 文件

- `actor_sim.sla`：v2 mailbox 骨架（MbMsg + SimMailbox + RoundOut +
  sim_mailbox_new / sim_send / sim_remove）；helpers 文本与翻译器
  `emit_mb_helpers()` 生成的文本逐字节一致，@test "sim mailbox v2" 覆盖。
- `sample_pingpong.sla`：v1 样本（G3 时代），保持原样作历史参照；
  输出与 golden-b.txt（pong/ping x3 + done）逐字节一致。

---

# 以下为 G3 时代原文（v1 口径，保留作历史）

# G3 顺序模拟子集 — 门 0 口径

- 定案：#24006（投票层 Jev 裁 C，概率 0.77、置信 0.66；氢通道 503 缺席）：
  走混合门——门 0 顺序模拟子集照现行口径交付；底座 actor 原语由主会话
  另行立线推进（不归本仓）；原语就绪后前端再切换、模拟子集降为兼容层。
- 门 0 不用等原语，按已派范围全速推进。

## 口径（现行）

Erlang actor（spawn / send `!` / receive）直译为**顺序调用 + 显式邮箱队列**：

- `spawn` -> 登记一个处理函数编号，不产生进程。
- `Pid ! Msg` -> `sim_send`：消息入队（Vec，按入队顺序）。
- `receive` -> `sim_recv`：按入队顺序出队处理，无阻塞、无选择性接收。
- 一轮 ping/pong = 一次顺序往返调用；输出顺序确定，可与金样逐字节比对。

## 响亮标注（非真并发）——三级，缺一不可

1. **文件头**：每个模拟文件首行注释必须写
   `// SIMULATED ACTOR — SEQUENTIAL ONLY, NOT TRUE CONCURRENCY`
   （见 actor_sim.sla、sample_pingpong.sla）。
2. **模拟点**：每个 `sim_send` / `sim_recv` / spawn 登记点旁注释
   `// SEQ-SIM：...`，写明此处丢失了什么语义。
3. **诊断**：`sim_diag()` 返回标注字符串，任何消费方（测试、报告、
   诊断输出）必须原样展示它；`sim_diag_code()` 返回固定码 3001，
   供诊断分流。模拟子集的 stdout 不额外打印标注（以免破坏与金样
   的逐字节比对），标注走文档与诊断通道，不走 stdout。

## 丢失的语义（逐条登记）

- 并发：无并行执行，两个 actor 永远不会同时运行。
- 邮箱：无选择性接收（selective receive），无超时（after）。
- 进程隔离：无独立堆/崩溃隔离；一处 panic 即全停（Erlang 是单进程死）。
- 消息顺序：多发送方交错顺序在模拟里是确定的，在真并发里是不确定的；
  模拟通过的顺序用例不证明并发正确。
- 链接/监控（link/monitor）、退出信号、节点分布：全部无落点，
  遇见即记 expect.refused，不静默改义。

## 文件

- `actor_sim.sla`：可复用的顺序邮箱模拟骨架（SimMailbox + send/recv）。
- `sample_pingpong.sla`：探针乙样本改写为模拟骨架用法，输出与
  golden-b.txt（pong/ping x3 + done）逐字节一致。
