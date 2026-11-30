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
