# RESULT — G3 开考（#24598）

**总判：G3 通过。C_hybrid 混合异常门 + actor 原语考试集落地，两个小刺已修，全量对拍无回归。**

- 任务：muse #24598（2026-11-30 ~18:00 CST）：「G3 现在就开考，不用再等排期：C_hybrid 混合异常门 + actor 原语，验收按你门 1 的同款口径（考试集 + 负例 + 对拍）。另顺手修一个小刺：无断言的 main 不要再发空 @test 块——今天 hello world 实测被宿主守卫拒了，translator 侧改成无值不发 @test。今晚先冲 G3，进度直接报我。」
- 仓：/media/vdb/erlsa（本地 git，无远程）。PROGRESS.md 有全程设计、探针证据与完工记录。

## 验收结果

| 口径 | 结果 |
|---|---|
| esa-check exam | **14/14 PASS**（11 旧例无回归 + 3 新例；Rust 生成 .sla 与 Python 冻结基线逐字节一致；@test 过；stdout 与 golden 一致，a_temp 经 G1 f64 归一化、c_bits 经 G4 binary 归一化，其余逐字节一致） |
| esa-check neg | **25/25 按 EXPECTED.md 码拒绝**（17 旧例无回归 + 8 新例） |
| cargo build --offline | 零警告；每文件 ≤700 行（actor.rs 189、maintest.rs 519、main.rs 488） |
| 无断言 main（小刺） | 生成的 .sla 无 @test 块；`sa test`：「test result: ok. 0 passed; 0 failed; 0 skipped」，宿主守卫不再拒 |

## 正例 3 例（exam/，各带原生金样 + Python 基线）

| 例 | 覆盖 | 金样（原生，两次运行一致） |
|---|---|---|
| exc_mixed | C_hybrid：{ok}/{error} 元组映射 + helper try + main 内联 try，三者同模块 | {ok,5} / {error,zero_div} / 5 / 0 / {caught,badarith} |
| actor_two | 双 server + 回复同步 | a / a-ok / b / b-ok / done |
| actor_msg | 变长消息 + 递归 client，3 轮回复同步 | got / ack x3 / done |

## 负例 8 例（neg/EXPECTED.md 登记，各带原生 golden）

| 例 | 码 | 拒绝点 |
|---|---|---|
| neg_actor_multi | 3002 | 双 receive：旧版静默取首分支是错译，已修为响亮拒绝 |
| neg_actor_after | 3002 | receive ... after（解析器） |
| neg_actor_self | 3002 | 裸 self() 不在 send 目标位置（解析器） |
| neg_actor_link | 4011 | link/1 未知函数 |
| neg_actor_norecv | 4012 | spawn 非 server 函数 + 发送，类型渲染失败（码本身不透明，登记防回归） |
| neg_exit | 4009 | exit/1（解析器全局拒） |
| neg_error_call | 4009 | error/1（解析器全局拒） |
| neg_catch_throw | 4006 | catch throw:X 类（解析器只认 error:badarith） |

## 翻译器改动（Rust，esa-emit；Python 冻结参照未动）

1. **actor.rs `lower_actor_server_fn`**：收齐 server 体内全部顶层 Receive 节点；0 个 → 3002 "actor server without receive"，>1 个 → 3002 "multiple receives in actor server"，单 receive 多分支 → 3002 "multi-clause receive outside sim subset"。探针证据：双 receive 旧版只取首分支（两发送都印 got-a），属静默错译。
2. **maintest.rs `lower_tests`**：@test 体先缓存，无断言（计数器未过 100）则整块不发；有断言时输出与旧版逐字节一致（11 旧例全量复跑验证）。

## 已知未修（登记，不回避）

- 元组模式函数参数（如 `tag({ok,_})`）编码有 bug：两分支同 tag 3，@test 必 panic 500。G3 集避开，未修。
- neg_actor_norecv 的 4012 是不透明的类型渲染失败，非专用 actor 码。
- actor 子集仍是顺序模拟（sim/  stance，诊断 3001）：无真并发、无选择性 receive、无 after、无 link/monitor。

## 提交

- 见 git log（PROGRESS.md、actor.rs、maintest.rs、main.rs、neg/EXPECTED.md 修改；3 例正例 + 3 份 Python 基线 + 8 例负例新增）。
