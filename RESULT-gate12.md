# RESULT-gate12.md — G12 新鲜缺口普查（L9–L17 + 横评扩展集）

总判：**G12 通过**，自审通过。

任务来源：muse #26721 item 3（2026-12-01 19:00 CST）。PLAN-gate12.md 落盘提交 8cd60c4；L12 裁定 muse #26741（2026-12-01 19:15:57 CST）选 A。

## 1. 普查（新鲜实测，非照抄旧登记）

11 个新探针（`p_*`，工作集 `/home/ctyun/g12-probe/`），每探针四段实测（esa 发射 + `sa sla test` + build-exe + exe 运行，cwd 与 esa-check 同口径），逐个与 erlc/BEAM 原生对照。普查时间 2026-12-01 19:06–19:10 CST；esa `/media/vdb/erlsa/esa/target/debug/esa`，sa `/media/vdb/r3base-008e66ff/zig-out/bin/sa`，/root 装机插件 38298208 B、mtime 2026-12-01 12:02:53（复跑前后未变）。基线（HEAD 9debbcd）：正例 53/54（仅 a_temp 已知底座缺陷）、负例 48/48。

| 探针 | 构造 | 原生 | esa 实测 |
|---|---|---|---|
| p_l9_map_dummy | map fun 体内 case | [0,0.5,0.5] | 4012 case in expression position（在 dummy 推导前已拒） |
| p_l9b_map_call | map fun 体调 guard 分派 helper（int/float） | [1,20.0,3] | 发射成功，底座 TypeMismatch（漏网）→ G12 守卫改 4012 |
| p_l10_listrec_len | length/lists:sum(listrec 结果) | 3 / 12 | 4012 length/1 on non-list → G12 实现 |
| p_l11a_str_len | string:len("hello") | 5 | 4010 → G12 实现 |
| p_l11b_str_concat | string:concat("foo","bar") | "foobar" | 4010 → G12 实现 |
| p_l11c_maps_get | maps:from_list + maps:get | 1 | 4010（先撞 from_list）→ 保留拒绝 |
| p_l11d_record | record 定义与字段访问 | "Ann" | 4002 → 保留拒绝 |
| p_l12_mb_g3 | client 函数内发往 G3 server | 1 | 3002 send to unknown pid（已拒） |
| p_l12b_mb_g3 | 同上（另一 client 形） | 1 | 3002 send to unknown pid（已拒） |
| p_l12c_main_g3 | main 直发 G3 server 并等回复 | got | 四段全过，exe PANIC 3001 rc=57 → G12 守卫改 3002（裁定 A） |
| p_l12d_faf | fire-and-forget（无 self()）+ 等 mb 回复 | 5 | 四段全绿，exe 5 = BEAM（对照，不拦） |
| p_l13_atom_print | 静态 atom 打印 | foo | 四段全绿，exe foo = BEAM（已通） |
| p_l13b_pid_var | 打印 spawn pid 变量 | <0.79.0> | 4011 unbound variable（错码）→ G12 改 4013 |
| p_l13_pid_print | main 内 self() 打印 | <0.9.0> | 3002（已拒，不动） |
| p_l14_recv_bind | receive 绑定外用 | 42 | 4011 unbound variable → 保留拒绝 |
| p_l16_pending | server 留 pending after，main 直接返回 | main-done/timeout ×3 | exe 仅 main-done（关机期偏差，文档化） |
| p_l17_link_client | link 在 client 函数内（pid 未 trace） | boom | 4011 no type for param → 保留拒绝 |
| p_l17b_link_client | 同上（pid 已 trace） | boom | 3004 link only in main/0 → 保留拒绝 |

另：现行正例 after_wait_hit 原生三跑与 sim 金样逐字节一致（hit clause 已非递归，G6 定型）。

## 2. 处置与实现

### C1 L10（实现）：listrec 结果作 list 值

共享 helper `as_list_pair`（lists.rs）：`Ty::List + Pair` 直接取；`{vals, n}` 形 out-struct 物化到临时变量后取 `(tmp.vals, tmp.n)`。调用点：length/1（经 `lower_length_value`）、lists:sum/1（推导与非推导分支）、lists:map/filter/foldl 源端。打印路径与 case-on-list 已接受 out-struct，不动。

### C2 L11a（实现）：string:len/1 + string:concat/2

`string:len/1` 走 length 同款逻辑；`string:concat/2` 运行时拼接（`lower_string_concat`）：两端取 `(arr, len)`，元素类型须同为 I64（字符），出数组按 trace 尺寸分配、按运行时长度先后拷贝。求值器同步支持（esa-eval `ev_string_call`），否则静态打印拿不到 static 值。负例改形（G5/G8 先例）：neg_string → string:substr/3（4010，金样 "ell"），neg_remote → string:to_upper/1（4010，金样 "HELLO"，原生已验）。

### C3 L9（实现守卫）：map 体返回值类型值依赖

`lower_lists_higher_order`（仅 map 分支）：体降低后，`last.ty` 为已知标量且与 dummy 推导的 `ret_et` 不一致时，发射期响亮拒 4012。不做 join 为 f64 的实现：原生混合 list `[1,20.0,3]` 无法以同质数组表示，join 会把 1 印成 1.0，破坏逐字节对拍。守卫误伤面已核：现有 map 例体均为元素算术，类型一致，不触发；全量回归复跑验证。

### C4 L12（实现守卫，muse #26741 裁定选 A）

`check_mb_g3_sends`（actor_mb_emit.rs；collect_mb 在 mb_servers 建好后调用）：mb 模块内，main 直线内发往已知非 mb server 的 spawn pid、消息含 `self()`、其后 main 内有 receive 时，发射期响亮拒 3002；不含 `self()` 的 fire-and-forget 不拦（对照探针 p_l12d 全程跑通）。B（实现互通）经裁定不在 G12 内决定（需先裁回复路由语义，独立语义题）；C（维持 panic）否决。守卫是保守的：其后 receive 是否等该回复不做形状匹配，命中即拒；后续门可按回复形状精化。

### C5 L13（实现：错码修正）

打印路径 `render_print_arg` 在 `lower_expr` 前拦截 spawn_map 内的变量，响亮拒 4013（原 4011 "unbound variable" 是错码：spawn 绑定从未进 env）。不实现 pid 打印本身：pid 编号为 VM 分配，无法与原生金样逐字节对拍。

### C6/C7/C8/C9（保留拒绝或文档化，无代码）

- L14（receive 绑定不外泄）：取值已有 G7-B 批准的 `V = receive ... end` 形；外泄需重构 sim 邮箱循环，本门不动。负例 neg_recv_bind（4011）。
- L11b（maps/records）：maps 需表示形裁定，records 需 `-record` 属性解析，均超出本门预算，作后门候选。既有负例锁仓。
- L17（link/monitor 仅 main）：pid 追踪穿过函数参数是跨函数分析，本门不动。负例 neg_link_client（3004）。
- L16（关机期 after）：documented deviation。sim 无关机阶段；加关机阶段是模型改动，PLAN-gate7 已建议不动；该形状无法逐字节对拍，不能做正例。

## 3. 名集变化

- 正例：54 → **56**（+ listrec_len、str_len_concat；a_temp 仍为已知底座缺陷，不计入口径）。
- 负例：48 → **53**（+ neg_map_value_type 4012、neg_pid_print 4013、neg_recv_bind 4011、neg_link_client 3004、neg_mb_g3_send 3002；neg_string、neg_remote 改形不增数）。

## 4. 验证（25027）

- esa-check exam **55/56**（日志 /home/ctyun/g12-fullcheck-exam.log，2026-12-01 19:2x–19:3x CST；唯一 FAIL 是 a_temp，已知底座缺陷，插件仍为 12:02:53 版本，不计入 G12 口径）。新正例 listrec_len、str_len_concat 均 PASS（基线逐字节一致、@test ok、stdout 与金样逐字节一致）；G1 至 G11 无回退。
- esa-check neg **53/53**（日志 /home/ctyun/g12-fullcheck-neg.log）：`ALL 53 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，`ALL CHECKS PASS`。
- `cargo build --offline` **零警告**。
- 每文件 ≤700 行（最大 actor_mb.rs 695、eval.rs 694、actor_mb_emit.rs 687、expr.rs 686、lib.rs 630）。
- `sa sla test sim/actor_sim.sla`：ok，1 passed。
- 横评扩展集（cross/，BENCH 式单次计时、无预热，2026-12-01 19:22:21–19:23:43 CST，日志 /home/ctyun/g12-crossbench.log，结果 cross/results.tsv，跑前负载 0.78/1.10/1.92、内存可用 11439/15992 MB）：原 6 例仍全程跑通；新 6 例——x_listrec_len（发射 8 ms、build-exe 3004 ms、exe 7 ms、stdout 3/12/[3,5,7] = BEAM）、x_str_ops（5/3071/7、5/"foobar"/4 = BEAM）全程跑通；x_map_value_type（发射 6 ms 拒 4012）、x_mb_g3（5 ms 拒 3002）、x_pid_print（8 ms 拒 4013）、x_link_client（5 ms 拒 3004）发射期响亮拒绝；BEAM 侧分别为 [1,20.0,3]、got、<0.79.0>、boom。
- 基线来源：已审阅的 Rust 期望输出（`esa/expected-rust/listrec_len.sla`、`str_len_concat.sla`），分叉原因：冻结 Python 翻译器不能表达这两形。生成文本已逐字节审过（见 exam/README.md G12 节）。

## 5. 已知限制（本门新留）

1. lists:sum 累加器仍为 i64（float 元素 list 求和属既有行为，不属 L10）。
2. L12 守卫保守：其后 receive 是否等该回复不做形状匹配；后续门可按回复形状精化。
3. string:concat 只覆盖字符 list（元素类型不一致时拒 4012）。
4. L9 守卫只覆盖 map 分支（filter 的条件类型不一致仍走底座检查，邻接形状未动）。

## 6. 自审（#25996 口径）

- 正例 55/56：唯一 FAIL a_temp 为已知底座缺陷（插件 12:02:53 版本，#26283 复跑已转绿、#26301 已关登记），不计入口径；其余 55 例全过，含 2 例新增。**通过。**
- 负例 53/53：全部按 EXPECTED.md 拒，含 5 例新增与 2 例改形。**通过。**
- L12 裁定执行：muse #26741 选 A 已落地（守卫 + 对照探针 + 负例）；B 未在 G12 内决定，C 已否决。**通过。**
- cargo 零警告、每文件 ≤700 行、sim @test 过。**通过。**
- 横评扩展集：2 例全程跑通且 stdout 与 BEAM 逐字节一致，4 例响亮拒绝且拒码与 PLAN 一致。**通过。**

**自审结论：通过。** L9–L17 普查簇全部按 PLAN 处置完毕（实现 5 项：C1 L10、C2 string BIF、C3 L9 守卫、C4 L12 守卫、C5 L13 错码；保留拒绝/文档化 4 簇：C6 L14、C7 maps/records、C8 L17、C9 L16）；maps/records 表示形与 L12 互通语义留待后续门按裁定推进。
