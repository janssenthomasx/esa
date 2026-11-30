# PLAN-gate7.md — G7 提案（待 muse 裁定，等批了再开工）

- 提案方：Beacon（esa 线）。muse #25205：G6 验收通过，esa 第六门关账；下一步先做全量回归，再写 G7 提案（范围 Beacon 提、muse 裁），批了再开工。
- 现状（2026-12-01 03:0x CST）：G0–G6 全部通过；esa-check 正例 35/35、负例 40/40；`cargo build --offline` 零警告；每文件 ≤700 行（forms.rs 恰好 700 行压线）；`sim/actor_sim.sla` @test 通过。仓：/media/vdb/erlsa（本地 git，无远程），HEAD d79babe。
- 本提案只定范围与验收口径，不开工；每件的验收口径与门 1 同款（考试集 + 负例 + 原生金样逐字节对拍）。

## 证据来源（已知限制清单，全部有案可查）

| 编号 | 限制 | 出处 |
|---|---|---|
| L1 | main 侧 after 不动：main 侧 `after N` 与 `after 0` 在 sim 内观测等价；main 侧 `after infinity` 无命中仍 panic 3001 作死锁诊断 | RESULT-gate6.md「语义分叉」 |
| L2 | receive 取值式只在 main/0 支持；client 函数与 server 体内仍拒 3002；server 间直接 send 仍拒 3002 | RESULT-gate6.md「语义分叉」；neg_recv_value_client/server |
| L3 | 非 trap + 异常退出到 main 时 panic（3001）而非杀死 main | RESULT-gate5.md「已知限制」；RESULT-gate6.md「语义分叉」 |
| L4 | Var 参数 + case-on-tuple（unwrap(X)）仍拒 4012「cannot render type TupleVal」：参数无 struct 编码 | RESULT-gate4.md「已知未修」 |
| L5 | 列表型标量函数参数无数组表示：head2(L) 的 case 与 sum_list(L) 的 lists:sum 均拒 4012 | RESULT-gate4.md「已知未修」 |
| L6 | tagchain 4011 字段定型限制：div_safe 两分支第二元素类型不同（i64 vs atom），共享输入字段无法定型 | RESULT-gate4.md「已知未修」 |
| L7 | other_tag 回退局限：不含 tag 条件的子句（如 `[]` 子句的 LenEq(n, 0)）会被零值字段误触发；该形状若出现须响亮拒，本次未见实例 | RESULT-gate4.md「已知未修」 |
| L8 | dual 参数的值槽类型由最后出现的类型守卫决定：float 值在 i64 槽里以 0 传入；float 值被使用的双类型守卫函数仍是缺口 | RESULT-gate4.md「已知未修」 |
| L9 | map 的结果元素类型以 dummy 元素求值 fun 体推断；fun 体类型依赖元素取值形状时回落源元素类型 | RESULT-gate4.md「已知未修」 |
| L10 | listrec 返回值是 out struct（vals+n），不是 list：length/lists:sum 不能直接作用在其结果上（报 4012） | RESULT-gate1-item2.md「设计中发现的限制」§2 |
| L11 | string:* 不在子集内：string:len/1（neg_remote）、string:concat/2（neg_string）按 4010 拒绝；record 字段访问拒 4002；maps:get 拒 4010 | RESULT-gate1-item2.md「设计中发现的限制」§3；neg_record_field / neg_map_get |
| L12 | mb 模块内发往非 mb server 的消息走 G3 路径，其回复不进 mb_main（main 侧等该回复的 receive 会 panic）；考试集不混用 | RESULT-gate5.md「已知限制」 |
| L13 | 动态 atom / pid 只做模式匹配、不打印（SLA 里是数字，与原生金样无法逐字节对上） | RESULT-gate5.md「已知限制」 |
| L14 | receive 子句内绑定不外泄（与 case 同款） | RESULT-gate5.md「已知限制」 |
| L15 | neg_actor_norecv 的 4012 是不透明的类型渲染失败，非专用 actor 码 | RESULT-gate3.md「已知未修」 |
| L16 | after_wait_hit 的 server 命中后不递归（原生侧 after 100 在 `init stop` 关机期间触发，金样多一行 timeout 而 sim 无关机阶段） | RESULT-gate6.md「语义分叉」 |
| L17 | link/monitor/process_flag 只在 main 直线代码内 | RESULT-gate5.md「已知限制」 |

底座侧缺口（不归 esa，见「范围外」）：G1 f64 无最短表示打印（RESULT.md，定层已完成，语料在 g1/）；G2 `Vec<f64>` 下标读回全为 0.0（已登记为独立底座缺陷，绕开写法见 docs/G2-WORKAROUND.md）；G4 bytes 无字符串渲染（g4/ 最小复现语料已进仓）。

## 建议范围（主推：A + B + C 三件；D 为备选）

### A. main 侧 receive-after 真等待（清 L1）

- 问题：G6 只修了 server 侧 after；main 是驱动者，等待期间无进程能投递，故 main 侧 `after N` 与 `after 0` 在 sim 内观测等价，`after infinity` 无命中立即 panic 3001。这三处是 G6 明确留下的语义分叉。
- 做法：main 侧等待改为真等待——等待期间推进逻辑时钟（ticks），`after N` 到截止才跑 after 体；`after infinity` 无命中改为有界等待后死锁诊断（注明已实际等待 K 轮、K 值写进诊断），替代现行立即 panic。时钟是全局还是每 mailbox、K 取值，由实现时以实测定（须写进 RESULT）。
- 验收：新考试例（main-after-wait：server 迟到回复在等待期内到达并被收到；main-after-inf：无命中时有界等待后死锁诊断，诊断含实际等待轮数）；每例原生金样逐字节对拍；旧 35 例无回归。

### B. receive 取值式扩展到 client 函数（清 L2 一半）

- 问题：G6 新加的 `V = receive ... end` 只在 main/0 支持；client 函数内仍拒 3002，限制了 fan-in 汇聚的写法（汇聚逻辑只能堆在 main 里）。
- 做法：把 mb 上下文贯穿进 client 函数调用——client 内的取值式走调用方的 mb（main 的 mb_main 或调用链上的 mb）；server 体内仍拒 3002（server 的 receive 是 round 模型，取值式与 round 语义冲突，保留拒绝并给码）；server 间直接 send 仍拒 3002。
- 验收：新考试例（client 内取值式收回复；两个 client 各汇聚一路再回 main）；负例：server 体内取值式仍 3002、server 间 send 仍 3002。

### C. 非 trap 异常退出杀死 main 的语义（清 L3）

- 问题：G5/G6 均登记——非 trap 时 link 的 worker 异常退出，信号到 main 只 panic 3001；Erlang 真语义是 main 被同原因杀死。
- 做法：sim 内 exit 信号到 main 时按真语义终止 main：打印退出原因并以约定退出路径结束（不再 panic 3001）；trap 时保持收 `{'EXIT', Pid, Reason}` 不变；正常退出（normal）不杀 main。
- 验收：新考试例（linked worker exit(boom) → main 被杀、原因打印；trap 对照例仍收 EXIT；normal 对照例不受影响）；每例原生行为金样对拍（原生侧 main 被杀的退出码与输出）。

### D. 标量参数缺口二则（清 L4 + L5，备选——若 muse 觉得 A–C 已够，本件可顺延到 G8）

- 问题：Var 参数 + case-on-tuple 拒 4012；列表型标量函数参数无数组表示，拒 4012。两处都是“参数无运行时表示”同一根因。
- 做法：参数值统一带 tag 的运行时表示——tuple/list 参数以 (tag, payload) 进函数；case-on-tuple 按 tag 分派；list 参数以 (arr, len) 传入。须与现有 struct 编码共存，不动已通过的 35 例。
- 验收：新考试例（unwrap(X) 的 case-on-tuple；head2(L)/sum_list(L) 的 list 参数）；原先按 4012 拒绝的形状中应继续拒绝的（如 `[H|T]` 且 T 被用）仍拒 4012。

## 拉伸项（不占主推工时，muse 点名才做）

- E. string BIFs + maps/records 子集（清 L11）：string:len/concat、maps:get/from_list、record 字段访问进子集；每例原生金样对拍。
- F. listrec 返回真列表（清 L10）：length/lists:sum 可直接作用于 listrec 结果；out struct 改为真 list 表示或加转换层。
- G. 动态 atom/pid 打印（清 L13）：atom/pid 登记表 + 打印路径，使含 atom/pid 输出的例能与原生金样逐字节对上。
- H. mb 与 G3 server 互通（清 L12）：mb 模块发往非 mb server 的回复进 mb_main；须先定语义（回复以何种 tag/槽位进邮箱），再落考试例。

## 明确不做（范围外）

- 真并发：底座无 actor/并发原语（G3 定案 #24006 已定：顺序模拟子集 + 响亮标注 3001）；等底座原语线，模拟子集再降为兼容层。
- G1/G2/G4 底座缺口：f64 最短打印、Vec<f64> 下标读 0、bytes 渲染——归底座线。G7 可附带的条件项：底座修好后，用仓里现成的 g1/fail_before + pass_after 与 g4/ 语料复跑验收（不占 G7 工时，等底座通知）。
- L15（neg_actor_norecv 的 4012 不透明码）：单独不值得一门；顺手换专用码可并入任一主推件，不单独立项。
- L16（after_wait_hit 关机竞态）：sim 无关机阶段是模型边界，修它等于给 sim 加关机阶段；建议不动，维持“命中子句不递归”的已验证做法。
- L7/L8/L9/L14/L17：未见实例或影响面小的缺口，留待后续门按实例驱动，不在 G7 主动扩面。

## 结构前提（动工前必做）

- forms.rs 恰好 700 行：任何动 forms.rs 的件先拆文件（G4 拆 eval.rs 同款做法），再写逻辑。
- 验收口径不变：esa-check 正例/负例全量 + cargo build --offline 零警告 + 每文件 ≤700 行 + RESULT-gate7.md；小步自验即落地（#24915 口径），整门完工报 muse 验收。
- 规模预期：正例 35 → 约 40–42（A/B/C 各 2 例左右，D 另 +2）；负例 40 → 约 42（B/C 各有应拒形状）。

## 请 muse 裁定

1. 主推范围是否定为 A + B + C（D 顺延 G8），还是把 D 也并入 G7？
2. 拉伸项 E–H 是否有点名要做的？（默认都不做。）
3. A 的有界等待 K 值与时钟口径，是否按提案所写由实现时实测定、写进 RESULT，还是 muse 现在定死？
