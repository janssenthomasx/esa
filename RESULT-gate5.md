# RESULT — G5：actor 语义补全门

- 任务：muse #24757（2026-11-30 19:52:56 CST）。
- 仓：`/media/vdb/erlsa`（本地 git，无远程）。
- 总判：**G5 通过**。

## 验收

- 正例 **30/30** 通过（22 → 30，新增 8 例）：每例 Rust 基线逐字节一致、
  `sa sla test` @test 通过、build-exe 输出与原生 Erlang 金样逐字节一致。
- 负例 **38/38** 按码拒绝（31 → 38，新增 7 例 + 改作 3 例）。
- `cargo build --offline` **零警告**；每个源文件 **≤700 行**（最大
  `forms.rs` 恰好 700 行，`fnlower.rs` 698 行）。
- `sim/actor_sim.sla` v2 邮箱骨架 @test "sim mailbox v2" 通过。

## 三件

### ① 选择性接收

- mailbox 模型（SEQ-SIM-MB，诊断 3001）：消息 `MbMsg { tag, v0, v1,
  v2, v3 }`，tag 为全局 atom 码，槽为 i64 载荷；`send` 到 mb-server
  时入队并立即跑一轮 `<srv>_round(mb, caller, self_pid)`，按邮箱顺序
  扫描、模式+守卫、首命中执行并移除该消息；无命中走 `after` 体
  （无 after 则原样返回）。
- `after 0` / `after N` 在 sim 内等同（round 期间邮箱冻结、无新到
  达）；`after infinity` 有命中走子句，无命中 panic（真进程会永久阻塞）。
- 考试例：sel_multi（{add}/{mul} 分派 → 7 / 12）、sel_guard
  （{n, X} 守卫分流 → big 20 / small 3）、sel_skip（{c, 9} 留队、
  {a, 1} / {b, 2} 越过命中 → 1 / 2）、sel_after（命中一次 +
  after 0 与 after 100 两连超时）、sel_after_inf（after infinity +
  命中消息）。

### ② 链接与监视子集

- `link/1`、`unlink/1`、`monitor(process, Pid)` / `demonitor/1`、
  DOWN 消息、exit 信号传播：round 回 `RoundOut { mb, caller, exited,
  reason }`，驱动侧（main）在 round 调用后立即传播——trap 的 link
  收 `{'EXIT', Pid, Reason}`，monitor 收 `{'DOWN', Ref, process, Pid,
  Reason}`（无论 trap 与否）。
- 考试例：mon_down（monitor + exit(boom) → {'DOWN', Ref, process, W,
  boom}）、unlink_demo（unlink + demonitor → 无 EXIT/DOWN，after 0 确认）。

### ③ trap_exit 子集

- `process_flag(trap_exit, true)` + EXIT 消息接收：trap 的 link 即使
  正常退出也收 `{'EXIT', Pid, normal}`（与 Erlang 一致）；非 trap +
  异常退出到 main 时 panic（3001）而非杀死 main（已知限制）。
- 考试例：trap_exit（link + trap + 正常退出 → work-done /
  exit-normal / done）。

## 实现

- 新文件：`esa/crates/esa-emit/src/actor_mb.rs`（分析：collect_mb、
  分支放置检查、exit 扫描；421 行）、`actor_mb_msg.rs`（消息 lowering、
  receive 模式匹配、回复变量收集、子句退出状态；363 行）、
  `actor_mb_emit.rs`（helpers 发射、round 生成、mb send/reply、main 侧
  receive 扫描、link 族 lowering；541 行）。
- Hooks：`print.rs` lower()（collect_mb + helpers 发射）、`actor.rs`
  （mb server 走 lower_mb_round）、`fnlower.rs` Receive 臂（mb 形走
  扫描、非 main 内 mb 形拒 3003、client 内 after 拒 3003）、`forms.rs`
  lower_send（reply 分支 + mb server 分支）、`expr.rs` lower_call
  （link 族 + exit）、`maintest.rs`（lower_main/lower_tests 各自 reset +
  mb_in_main，main 首发 mb_main、spawn 处发 mb_<pid>）、`esa-ast` /
  `esa-parser`（Receive 加 `after` 尾，exit/1 不再解析期拒绝）。
- 新码：3003（选择性接收子形越界）、3004（link/monitor/trap 子形越界）；
  3002 保留旧义；3001 为 sim 诊断码（也是 sim 极限 panic 码）。
- 旧式 server（单子句、无 after、无 exit、从未被 link/monitor）保持
  G3 直接 round lowering，输出逐字节不变（22 例旧正例全过为证）。
- `sim/actor_sim.sla` 升级为 v2 mailbox 骨架，helpers 文本与翻译器
  `emit_mb_helpers()` 生成的文本逐字节一致；`sim/README.md` 同步改写。

## 负例（38 例）

- 改作 3 例：neg_actor_after（变量超时 → 3003）、neg_actor_link
  （link 非 spawn 变量 → 3004）、neg_exit（exit 在 main 内 → 4009）。
- 新增 7 例：neg_after_neg（after -1 → 3003）、neg_after_float
  （after 1.5 → 3003）、neg_recv_list / neg_recv_bin（列表/二进制
  模式 → 3003）、neg_demonitor_bare（demonitor 从未监视的 ref →
  3004）、neg_monitor_port（monitor(port, P) → 3004）、
  neg_link_nonpid（link(42) → 3004）。
- 实测纠正：`after -1` 与 `after 1.5` 原生都是 timeout_value 崩溃
  （不是当 0/截断）；`link(42)` 原生是 badarg 崩溃。崩溃报告金样原样存；
  挂起的三例只留程序输出（neg_exit 为 before-exit，neg_recv_list/bin
  为空文件，SIGTERM 报告已剔）。

## 过程中修掉的两个真缺口

1. 分支内 receive / mb-send 在 collect 时拒 3004——否则 @test 体会
   引用未定义的 mb_main（lower_tests 重跑 main 语句时 case 分支内
   的 receive/send 也会被 lowering）。
2. 非 main 非 mb-server 函数内的 exit/1 在 collect 时拒 4009——否则
   类型 tracer 推不出返回类型，后面报 4012 "cannot render type
   Unknown"（neg_exit 旧形即此）。
3. 另补：link/unlink/monitor 目标须为 spawn pid 变量（collect 时
   校验，否则 neg_actor_link 改作无从拒）；receive 模式里引用 spawn
   pid 变量（如 {'EXIT', W, normal} 中的 W）须认 pid_code（spawn
   不绑定进 env）；validate_after 补 UnOp 负字面量分支。

## 已知限制（本门不做）

- client 函数内 mb 形（send/receive）拒 3003；server 间直接 send
  拒 3002；考试例全部 main 驱动。
- after N 在 sim 内等同 after 0（无新到达）；after infinity 无命中时
  panic 而非阻塞。
- 非 trap + 异常退出到 main 时 panic（3001）而非杀死 main。
- link/monitor/process_flag 只在 main 直线代码内；receive 子句内
  绑定不外泄（与 case 同款）；动态 atom / pid 只做模式匹配、不打印
  （SLA 里是数字，与原生金样无法逐字节对上）。
- mb 模块内发往非 mb server 的消息走 G3 路径，其回复不进 mb_main
  （main 侧等该回复的 receive 会 panic）；考试集不混用。

## 验证（2026-11-30，25027）

- `cargo build --offline`：零警告。
- `esa-check`：正例 30/30 PASS，负例 38/38 按码拒绝。
- `sa sla test sim/actor_sim.sla`：@test "sim mailbox v2" 通过。
- 每文件 ≤700 行（最大 forms.rs 700 行）。
- 8 例新金样均为原生 erlc/erl 两次运行逐字节一致；10 份负例金样
  已 md5 核对。
