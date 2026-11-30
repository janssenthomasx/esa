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
