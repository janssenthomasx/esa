# PLAN-gate8.md — G8 范围清单（待 muse 裁定，等批了再开工）

- 提案方：Beacon（esa 线）。muse #25830：G7 验收通过；G8 纳入 G7 顺延的 D 项（参数运行时表示，L4+L5）；开工前把 G8 范围清单发 muse 一阅，整门完成再报验收。
- 现状（2026-12-01 10:50 CST，基线复核，HEAD 9fc4f54）：G0–G7 全部通过；esa-check 正例 42/42、负例 41/41；`cargo build --offline` 零警告；每文件 ≤700 行（最大 actor_mb.rs 687、lib.rs 684）；`sim/actor_sim.sla` @test 通过（1 passed）。仓：/media/vdb/erlsa（本地 git，无远程）。基线日志 /home/ctyun/g8-baseline.log。
- 本提案只定范围与验收口径，不开工；验收口径与门 1 同款（考试集 + 负例 + 原生金样逐字节对拍）。

## 证据来源（D 项：L4 + L5，同一根因「参数无运行时表示」）

| 编号 | 限制 | 出处 |
|---|---|---|
| L4 | Var 参数 + case-on-tuple（unwrap(X)）仍拒 4012「cannot render type TupleVal」：参数无 struct 编码；未入负例集 | RESULT-gate4.md「已知未修」；PROGRESS.md G4 探针 p3c |
| L5 | 列表型标量函数参数无数组表示：head2(L) 的 case 与 sum_list(L) 的 lists:sum 均拒 4012（G4 之前是 translator 直接 panic，现已响亮拒绝） | RESULT-gate4.md「已知未修」 |

根因同一：函数参数只有标量值槽（i64 / f64），tuple/list 这类复合值进函数时没有运行时表示——G4 修的是「函数头/子句里直接写出的元组模式」（struct 编码已打通），但「调用方传进来的、类型只在参数位才知道的 Var」仍无表示，故 case-on-tuple 与 list 参数都拒 4012。

## 建议范围（只做 D 一件：L4 + L5）

### D1. Var 参数 + case-on-tuple（清 L4）

- 问题：`unwrap(X) -> case X of {ok, V} -> V; {error, _} -> 0 end`——X 是调用方传入的 tuple，translator 在参数位不知道它是 tuple，无 struct 编码可查，拒 4012。
- 做法：参数值统一带 tag 的运行时表示——tuple 参数以 (tag, payload) 进函数；case-on-tuple 按 tag 分派；与现有 struct 编码共存（G4 的 struct 函数、tagchain、Res/tagged/plain 三路分派不动）；不动已通过的 42 例。
- 验收：新考试例 tuple_param（unwrap(X) 的 case-on-tuple，含 ok/error 两路）；原生金样逐字节对拍；旧 42 例无回归。

### D2. 列表型标量函数参数（清 L5）

- 问题：`head2(L)` 的 case 与 `sum_list(L)` 的 lists:sum——L 是调用方传入的 list，参数位无数组表示，拒 4012。
- 做法：list 参数以 (arr, len) 传入；case-on-list 按长度分派（`[]` / `[H|_]` 口径与现有 case.rs 的 list 分支一致）；lists:sum 等内建作用在参数 list 上走同一表示。
- 验收：新考试例 list_param_head（head2(L) 的 case，含 `[]` 与 `[H|_]` 两路）、list_param_sum（sum_list(L) 的 lists:sum）；原生金样逐字节对拍；旧 42 例无回归。

### 应继续拒绝的形状（负例口径）

- `[H|T]` 且 T 被用的 case（既有 neg_case_list_tail）仍拒 4012——D2 只打通「整个 list 参数」的表示，不打通「把 tail 当值用」。
- 实现中若测出新的应拒形状，按 4012/专用码响亮拒绝并补负例；若发现某形状本应通过却被拒，记入 RESULT，不得静默放宽。
- L4 未入负例集：D1 落地后 unwrap(X) 不再拒；若 D1 实施中发现 Var-tuple 的某子形状仍须拒，补负例并写进 RESULT。

## 明确不做（范围外）

- 真并发；G1/G2/G4 底座缺口（f64 最短打印、Vec<f64> 下标读 0、bytes 渲染）。
- L6（tagchain 4011 字段定型）、L7（other_tag 回退）、L8（dual 值槽类型）、L9（map 结果元素类型推断）、L10（listrec 返回真列表）、L11（string/maps/records 子集）、L12（mb 与 G3 server 互通）、L13（动态 atom/pid 打印）、L14（receive 子句绑定不外泄）、L15（neg_actor_norecv 的 4012 不透明码——除非 muse 在裁定里点名顺手换专用码）、L16（after_wait_hit 关机竞态）、L17（link/monitor/process_flag 只在 main 直线代码内）。
- 注意：L6/L8 与 D 同属「参数/值表示」一族，但根因不同（L6 是共享输入字段定型冲突，L8 是 dual 值槽类型由守卫顺序决定），不在本门；若实现中发现 D 的修法顺带解了其中之一，须先报 muse，不得自行扩面。

## 结构前提

- 最大文件 actor_mb.rs 687 行、lib.rs 684 行：D 若动到这两个文件，先拆再写逻辑（G7 前例：forms.rs、actor_mb_emit.rs、maintest.rs 拆分同款做法）。
- 验收口径不变：esa-check 正例/负例全量 + cargo build --offline 零警告 + 每文件 ≤700 行 + RESULT-gate8.md；小步自验即落地（#24915 口径），整门完工报 muse 验收。
- 规模预期：正例 42 → 45（D1 +1、D2 +2）；负例 41 → 41（无新增，除非实现中测出新拒形状）。

## 请 muse 裁定

1. 范围是否定为 D 一件（L4+L5），不开其它？
2. (tag, payload)/(arr, len) 的运行时表示方向是否认可，还是由实现时实测另定、写进 RESULT？（G7 的 A 案同款问法。）
3. L15（neg_actor_norecv 的 4012 换专用码）是否顺手并入 G8，还是继续留待后续门？
