# RESULT-gate6.md — G6：已知限制清账 + 多进程规模语义（#25113）

- 任务：muse #25113（2026-12-01 00:49:50 CST）。
- 总判：**G6 通过**。
- 仓：/media/vdb/erlsa（本地 git，无远程）。

## 第一件：修 G5 两条已知限制（server 侧 after）

G5 的限制是：sim 里 after N 与 after 0 被等同、after infinity
无命中时 panic。按 Erlang 真语义修：

- **逻辑时钟等待**：`SimMailbox` 加 `ticks`（本 server 的
  round 次数）与 `wait_until`（0=未等待，>0=截止 tick，
  -1=无限等）。每 round 入口 ticks+1；`after N`：首轮无命中
  记 `wait_until = ticks + N`，未到截止返回等待（不跑 after
  体、不 panic），到截止才跑 after 体；`after infinity`：无
  命中记 `wait_until = -1`，永久等待，永不跑 after 体、永不
  panic；命中子句时 `wait_until` 清零。`after 0` 保持立即超
  时；无 after 保持原样。等待码只在 after 为 Ms/Infinity 的
  server 的 round 里发。
- **main 侧 receive 不动**（有意为之，见下「语义分叉」）。
- 改动：`esa/crates/esa-emit/src/actor_mb_emit.rs`
  （helpers + `lower_mb_round` + 新 `emit_round_after_body`）、
  `actor_mb.rs`（模块注释）、`sim/actor_sim.sla`（同构改动 +
  @test 断言 ticks/wait_until 非零 → panic 309/310）。
  helpers 文本与 sim 文件逐字节一致（diff 为空）。
- 证据：新考试例 after_wait_hit / after_wait_timeout /
  after_inf_wait / after_inf_end（见第二件）各带原生金样，
  正负例对拍见下。

## 第二件：多进程考试例（fan-out/fan-in 汇聚，含乱序到达）

- **fan_sum**：1 个 `worker()` 派生 3 份（W1/W2/W3），worker
  双子句（`{task, N, From}` 回 `{res, N, N * N}`、
  `{stop, _}` → `exit(normal)`）；main 乱序发任务
  （W3/W1/W2），按 id 选择性收（先收 2 再收 1、3，证明乱
  序到达仍汇聚正确），求和 1+4+9=14，打印 `sum=14`，stop
  收尾，打印 `done`。原生金样两次运行一致。
- 为 fan-in 新加 **receive 取值式**（main/0，mb 模块）：
  `V = receive Pat -> Expr end`，子句体末表达式为值。
  新文件 `esa/crates/esa-emit/src/actor_mb_value.rs`
  （`lower_mb_receive_value` + `lower_body_value` +
  `lower_value_stmt`；无命中无 after/after infinity 时
  panic 3001）；`maintest.rs`：`lower_main_stmt` 的 Match
  臂拦截、`lower_tests` 跳过集（spawn/receive-value Match
  及其依赖 Match，refs 扣 spawn pid 变量）；
  `actor_mb.rs`：`collect_mb` 把 main 顶层 Match 的 Receive
  右值算作 mb 用法。非 main 内仍拒 3002（见第三件负例）。
- 考试例 30 → 35（+5）：after_wait_hit、after_wait_timeout、
  after_inf_wait、after_inf_end、fan_sum。负例 38 → 40
  （+2）：neg_recv_value_client、neg_recv_value_server
  （各 → 3002）。

## 第三件：收尾全量

- **esa-check exam 35/35 PASS**（基线逐字节一致、@test 过、
  stdout 与原生金样逐字节一致）；**neg 40/40 按 EXPECTED.md
  拒码**；`cargo build --offline` **零警告**；每文件 **≤700
  行**（最大 forms.rs 恰好 700，fnlower.rs 698，
  esa-runner/main.rs 697，maintest.rs 668）。
- `sa sla test sim/actor_sim.sla`：ok，1 passed。
- 8 例 G5 Rust 基线因 helpers 文本变化重生成（逐字节审阅
  diff：仅 SimMailbox 字段与 sim_mailbox_new 初始化行变）；
  新 5 例走 Rust 基线（冻结 Python 翻译器无邮箱模型）。

## 语义分叉（与 Erlang 真语义的已知差异，写明）

- **main 侧 after 不动**：main 是驱动者，等待期间无任何进程
  能向 mb_main 投递（server 只在 main 发消息时才跑 round），
  故 main 侧 `after N` 与 `after 0` 在 sim 内观测等价；main
  侧 `after infinity` 无命中仍 panic(3001)，因真语义是永久
  阻塞、程序永不结束，sim 以响亮的死锁诊断代替挂起测试集。
- **after_wait_hit 的 server 命中后不递归**：若递归重进
  receive，原生侧 after 100 会在 `init stop` 关机期间触发，
  金样多一行 `timeout` 而 sim 无关机阶段——实测发现，命中
  子句改不递归（server 命中后即结束），等待机制本身（junk
  置 wait_until、hit 清零）仍被覆盖。
- **fan_sum 三处 receive 取值用不同变量**（X1/X2/X3）：
  Erlang 单赋值，共用 X 会让后一处 receive 把 X 当已绑定
  值匹配而挂起（原生实测挂起，erlc 报 exported 警告）。
- **receive 取值式只在 main/0 支持**：client 函数与 server
  体内仍拒 3002（负例各一）；server 间直接 send 仍拒 3002；
  非 trap + 异常退出到 main 时 panic 而非杀死 main；
  link/monitor 只在 main 直线代码内；receive 子句内绑定不
  外泄（与 case 同款）。

## 过程记录

- G6 全程实测修掉的三处真 bug/真坑：① 生成码 SLA 语法错
  （手写 `if mb.wait_until == 0 { ... }` 缺分号，`}` 应为
  `};`，sa 报 "found 'return', expected semicolon"）；
  ② fan_sum 共用变量 X 致原生挂起；③ after_wait_hit 关机
  竞态致金样多行；④ 两负例初版被拒 4012（类型推断在
  lowering 前丢了 Receive 的类型）——按 exit/1 先例在
  collect_mb 加收集期扫描，抢在 4012 前拒 3002。
- 工具链教训：SSH 长会话（~276 秒无输出）会被出口代理掐
  断，全量检查改 nohup 后台跑 + 日志轮询；fan_sum 挂起的
  beam 进程按 PID 杀（不用 pkill -f 模式匹配）。
- 验收口径 #24915：小步自验即落地，整门报大节点验收。
