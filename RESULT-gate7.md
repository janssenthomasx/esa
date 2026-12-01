# RESULT-gate7.md — G7：main 侧 after 真等待 + receive 取值式进 client + 非 trap 异常退出杀 main（#25235）

- 任务：muse #25235（2026-12-01 ~03:22 CST）：主推 A+B+C 定案开工；D（参数运行时表示，L4+L5）顺延 G8；拉伸 E–H 本门不做；动工前先拆 forms.rs（700 行压线）再写逻辑。
- 总判：**G7 通过**。
- 仓：/media/vdb/erlsa（本地 git，无远程）。

## 前置：forms.rs 拆分

- forms.rs 恰好 700 行：lists 高阶组（lower_lists_sum、resolve_fun_arg、fun_result_type、lower_lists_higher_order、lower_lists_map、lower_lists_filter、lower_lists_foldl，225–597 行）移入新文件 esa-emit/src/lists.rs（384 行）；forms.rs 剩 lower_bin、lower_comp、lower_send、lower_try（326 行）；lib.rs 加 `pub mod lists;`。纯移动，逻辑一字未改。拆分验证：cargo 零警告，esa-check exam 35/35、neg 40/40 全过，无回退。

## A：main 侧 receive-after 真等待

- K = 100（`MB_MAIN_INF_WAIT_TICKS`，actor_mb.rs）：main 侧 `after infinity` 最多等 100 个逻辑 tick，无匹配则打印 `deadlock: waited 100 ticks, no match` 再 panic 3001；真 Erlang 会永远等，sim 以 K 为界使卡住的测试能终止。时钟口径：main 侧等待按自身循环迭代计 tick，每迭代为每个存活的 mb-server 驱动一轮，推进该 server 自己的 `ticks`（与 server 侧 after 计时同口径）；after N 等 N tick，after infinity 等 K tick。
- 机制：`self() ! Msg` 入队不驱动 round（新 `lower_mb_self_send`；round 内进 `mb`，main 内进 `mb_main`，非 mb 模块/标量函数仍拒 3002）；迟到回复由 server 子句自发 `{delayed, From}` 再下一轮回复（a1 原生探针验证可行）。存活跟踪：spawn 处 `let alive_<pid> = true;`，每轮后 `if <r>.exited { alive_<pid> = false; };`（lower_mb_send 与 wait loop 共用新 helper `emit_mb_exit_propagation`）。Wait loop 在 `lower_mb_receive_main`（新 actor_mb_recv.rs）与 `lower_mb_receive_value`（actor_mb_value.rs）：after N/infinity 时每 tick 驱动每个存活 server 一轮再重扫邮箱，命中即胜，否则 after 体或 deadlock 诊断 + panic；无 after/after 0 仍单扫，与 G6 输出逐字节一致。
- 拆分（700 行上限）：actor_mb_emit.rs 785 → receive 侧移入新 actor_mb_recv.rs（199 行），emit 剩 596；esa-runner/main.rs 710 → REPO/Case/cases() 移入新 cases.rs（298 行），main 剩 421。
- 考试例（新增 2 例，35→37）：main_after_wait（取值式，after 5，迟到回复 42，金样 `got 42/done`）、main_after_inf（陈述式，after infinity，迟到回复 7，金样 `got 7/done`）；原生各跑两次逐字节一致。
- 手动诊断探针（非 esa-check 例，因 exe panic 致 rc≠0）：after infinity 无匹配实测 `deadlock: waited 100 ticks, no match` + `PANIC: code=3001`，rc=57。
- 验证：cargo build --offline 零警告；esa-check exam 37/37 PASS、neg 40/40，ALL CHECKS PASS。13 个旧 mb 例基线因 alive 行 + wait loop 而变，已逐 diff 核对后重生成。提交 6300521（muse #25367 已确认）。

## B：receive 取值式扩展到 client 函数

- mb-client = main 可达且能抵达 receive 取值式的函数（直接含，或经另一 mb-client 间接抵达），排除 main 与 mb-server；只转发调用的 pass-through 函数也是 mb-client。client 只能在传入的 mailbox 上 RECEIVE，不能向 mb-server 发消息（只有 main 驱动 round）；client 内 after N ≡ after 0，after infinity 无匹配时 panic 3001。
- 关键修法 MbRet：sim 是值语义，client 须返回 `MbRet { v: i64, mb: SimMailbox }`（struct 定义进 emit_mb_helpers 与 sim/actor_sim.sla，保持逐字节一致）；调用点把调用落 temp、写回 `<mbvar> = <tmp>.mb`、以 `<tmp>.v` 为调用值。修前 client_two 得 `sum 20`（leg1 的删除丢在副本里），修后 `sum 30`。
- 考试例（新增 2 例，37→39）：client_recv（main 发 {task}，client `ask()` 收 {res, 21} 返回，main 打印 `got 21/done`）、client_two（main 发 {task,1}/{task,2}，leg1()/leg2() 各收一腿，main 打印 `sum 30/done`）；原生各跑两次逐字节一致。负例 40→41：新增 neg_recv_value_server_call（server 体内调 mb-client，拒 3002）；neg_recv_value_client 仍拒 3002，理由改为 B 的“无 mailbox 模型”。
- 基线：MbRet struct 加入 helpers 后 15 个旧 mb 例基线重生成（diff 仅 5 行 MbRet struct，已复核）。拆分：fnlower.rs 拆出 stmt.rs，maintest.rs 拆出 testassert.rs。
- 验证：cargo build --offline 零警告；esa-check exam 39/39 PASS、neg 41/41，ALL CHECKS PASS。提交 d6fdcf0。

## C：非 trap 异常退出杀死 main

- 裁定（muse #25367）：A 案——杀死例用 sim 自定格式打印原因码，golden 记 sim 输出，RESULT 注明原生参照（退出码 1、init 行）为 documented deviation。放行（muse #25390）：在盒上原树建 g7-c 分支干（基底 6300521），不需要从别处取回。
- 改动唯一：`emit_mb_exit_propagation`（esa-emit/src/actor_mb_emit.rs）的非 trap 异常分支，`panic(3001)` 改为 `println!("killed: {}", <r>.reason)` + `return 0;`（main 立即结束，后续语句不跑；exe rc=0）。trap 分支、normal 分支、DOWN 入队一字不动；两个调用点（`lower_mb_send` 与 A 的 wait loop）共用该 helper，一次改动全覆盖。
- 考试例（新增 3 例，39→42）：kill_boom（link + worker `exit(boom)`，main 被杀，只出 `killed: 1`；末尾 `should-not-print` 未打印，证明 main 已死）、trap_boom（trap 对照，收 `{'EXIT', W, boom}` 继续跑，原生金样 `exit-boom/done`）、link_normal（normal 对照，link + 正常退出不受影响，原生金样 `work-done/done`）。负例无新增：C 不引入新拒构形；`exit/1` 直接写 main 已拒 4009（既有 neg_exit）。
- 原因码→atom 映射：kill_boom boom=1、normal=2；trap_boom boom=1（EXIT tag=2）；link_normal normal=2（done tag=3）。
- 原生参照（documented deviation，实测 2026-12-01 07:11–07:16 CST）：kill_boom 的 golden 记 sim 输出 `killed: 1`。原生侧：平铺 `-s kill_boom main` 下 main 未被杀（打印 should-not-print 后 VM 挂起至超时）——实测证明 `-s` 求值进程 trap=true，exit 信号变 mailbox 消息，是 `-s` 测量 artifact，非语义反例（阻塞变体、立即退出、ack 后退出三探针同理）；driver 证明（spawn_link 后 monitor）：`main died: boom`，rc=0——普通进程确被杀死；`-s` 进程内直接 `exit(boom)`：VM 退出 rc=1，stdout `{"init terminating in do_boot",boom}`——即裁定 A 说的“退出码 1、init 行”。
- 落地：B 先落地 d6fdcf0 后，g7-c rebase 到 master（快进，唯一冲突 cases.rs 同锚点，手工合入：保留 B 的 client 循环，其后追加 C 的 kill 循环）；rebase 后 3 个 C 基线因 B 的 MbRet struct 失效，diff 仅 5 行，已重生成并逐字节复核（各 +50 字节）。
- 验证：rebase 前（6300521+C）exam 40/40、neg 40/40；rebase 后（d6fdcf0+C）cargo build --offline 零警告，esa-check exam 42/42 PASS、neg 41/41，ALL CHECKS PASS。

## 收尾全量

- **esa-check exam 42/42 PASS**（基线逐字节一致、@test 过、stdout 与金样逐字节一致；a_temp 经 G1 f64 归一化，c_bits 经 G4 binary 归一化；kill_boom 的 golden 按裁定 A 记 sim 输出）；**neg 41/41 按 EXPECTED.md 拒码**；`cargo build --offline` **零警告**；每文件 **≤700 行**（最大 actor_mb.rs 687）。
- `sa sla test sim/actor_sim.sla`：ok，1 passed。
- G1 至 G6 无回退：收尾全量即完整复跑（42/42、41/41 含全部旧例）。

## 语义分叉（与 Erlang 真语义的已知差异，写明）

- **kill_boom 的 golden 记 sim 输出**（裁定 A）：见 C 节原生参照；driver 证明普通进程确被杀死，`-s` 平铺测不到是 trap artifact。
- **main 侧 after infinity 以 K=100 为界**（A）：真 Erlang 永远等；sim 无匹配时打印 deadlock 诊断再 panic 3001，使卡住的测试能终止。
- **receive 取值式进 client 后仍有限制**（B）：client 不能发消息、不能驱动 round；client 内 after N ≡ after 0；server 体内调 mb-client 拒 3002；mb-client 返回须是裸 i64。
- **G6 遗留分叉已清账**：L1 main 侧 after 真等待（A）、L2 receive 取值式一半进 client（B；server 体内仍拒）、L3 非 trap 异常退出杀 main（C）。D（L4+L5 参数运行时表示）顺延 G8。

## 过程记录

- rebase 冲突只一处（cases.rs 同锚点），按语义合入，B 的 MbRet 改动一字未丢；基线重生成与 G6 前例同款（helper 文本变 → 逐字节审 diff → 重生成）。
- 工具链教训：`esa-check exam neg` 只跑 neg（末位参数定模式），正负例须分两次跑；手动 `sa sla test` 须 `SA_PLUGIN_DEV=1` 且 PATH 含 /tools/zig；SSH 长会话 ~276 秒无输出会被出口代理掐断，全量检查用 nohup + 日志轮询。
- 验收口径 #24915：小步自验即落地，整门报大节点验收。
