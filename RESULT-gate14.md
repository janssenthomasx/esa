# RESULT-gate14.md — G14 新鲜缺口普查（L14 / L17 / records / L16 + G13 已知限制）

任务来源：muse #27697（2026-12-02 10:17 CST）：「启动 G14，按既定 esa gate 口径推进，自审自验」。
PLAN：`/media/vdb/erlsa/PLAN-gate14.md`（提交 7082ee4）。

## 总判：G14 通过（自审通过）

- 正例 **86/87**：唯一 FAIL 是 a_temp（已知底座缺陷，muse #26301 已关闭登记，不计入口径）。
- 负例 **57/57**，`ALL CHECKS PASS`。
- `cargo build --offline` 零警告；每源文件 ≤700 行（最大 print.rs 699 行）；sim @test 过（esa-check 内含）。
- 横评 cross-bench.sh 42 程序：38 个全程跑通、stdout 与 BEAM 逐字节一致；4 个发射期响亮拒绝（已知拒形）。
- 插件复跑前后未变（38298208 B、mtime 2026-12-01 12:02:53）。

## 自审结论与证据

自审口径（muse #25996）：esa gate 属自审范围；自审结论与证据写进 RESULT，通过就按计划推进下一步。

- esa-check exam 全量：86 PASS / 1 FAIL（a_temp），日志 `/home/ctyun/g14-exam.log`。
- esa-check neg 全量：57/57 拒码与 EXPECTED.md 一致，`ALL CHECKS PASS`，日志 `/home/ctyun/g14-neg.log`。
- 新正例 18 个（PLAN 列 17 项；rec_fn 为第 18 项——见 C3）：全部 Rust 基线（esa/expected-rust/*.sla），与 gen 逐字节一致，exe 输出与原生 golden.txt 逐字节一致。
- Rust 基线佐证：冻结 Python 翻译器（translator/erl2sla.py，只读调用）对 18 例中的 17 例响亮拒（actor server 的 exit/1 拒 4009、records 拒 4002、case_expr 拒 4012、maps 拒 4001）；case_catchall_mid 是例外——Python 能发，但错发（独立 `if` 链，exe 印 "b" 又印 "c"，金样只有 "b"），与 G13 error_map 同例走 Rust 基线。
- 横评：cross-bench.sh 全量复跑，见下「横评」节。

## 各簇结果

### C1 — L14：receive 子句绑定外泄（实现）

- 实现：`lower_main` 预扫 statement-form receive 的外泄集（子句绑定 ∩ 后续引用），`lower_mb_receive_main` 为外泄变量声明 holder 暂存，扫描后回填 `env`（Ty::I64）；外泄变量须在每个子句都绑定，否则发射期响亮拒 4011；value-form 子句绑定仍不外泄（G7-B 契约）。
- 新正例：recv_bind（42）、recv_tuple（7）、recv_multi（9）。
- 负例改形：neg_recv_bind 改为两子句绑定不同变量集、之后用其中之一 → 4011。Erlang 本身亦拒编（variable 'X' unsafe in 'receive'），无原生 golden。

### C2 — L17：link/unlink/monitor 在 client 函数内（实现）

- 实现：`link_params.rs` 收集各函数内以形参为目标的 link-family 调用（infer 时定 I64）；`collect_mb` 参数感知扫描（目标为形参放行，非形参仍拒 3004；process_flag 仍只许 main；link-helper 只许 main 直线调用，main 内多次调用 monitor-helper 共用一个 ref id 故拒 3004）；`lower_link_family` 非 main 臂只产值不改表，main 调用点经 `apply_link_helper` 落 bookkeeping；monitor id 以 `mb_mon_base` 错开 main 与 helper。
- 实施中修了三处根因：spawn 匹配未把 pid 变量绑进 main 的 `env`；link-family 返回类型推导（link/unlink/monitor → I64，process_flag → Atom）；mailbox 绑定 atom 的 case 比较用了 input 码而非 global 码。
- 新正例：link_client（boom）、link_client_ret（boom/1）、unlink_client（unlinked）、monitor_client（boom）。
- 负例改形：neg_link_client 改为 link-helper 被另一非 main 函数调用（mid/1 → setup/1）→ 3004。原生打印 boom（合法 Erlang，esa 口径拒）。

### C3 — records：-record 定义与字段访问（实现）

- 实现：解析器解析 `-record(Name, {f1, f2 = Default,...})` 存表，`#person{...}` 脱糖为 tag 首元组（按定义顺序补齐，缺字段填默认值、无默认值填 `undefined`），`P#person.name` 脱糖为 `element/2`，`P#person{...}` 更新脱糖为 Tuple（未改字段走 `element/2`），`#person{...}` 模式脱糖为 Tuple 模式；未知 record/字段或重复字段拒 4002；发射器把 record 元组降为懒注册的 `Rec_<name>` struct（字段 f0 tag + f1…，首建点定字段类型，类型不一致的后建构造拒 4012；元组/list/map 字段值拒 4012）；record 返回的函数走 `derive_output_layout` 的 "record" 分支（ret_type = Struct(Rec_<name>)，不派生 tagged/plain out-struct）。
- 实施中修了两处根因：record 字面量以文本作 Val code、每次使用重发导致 Bytes 字段被 move 两次（UseAfterMove），改为构造时 spill 到临时变量；record 返回曾被误判为 tagged out-struct，字符串字段被 coerce 到 I64（"cannot coerce List(I64, 3) to I64"）。
- 新正例：rec_basic（"Ann"）、rec_default（"Ann"）、rec_update（4）、rec_match（"Ann"）、rec_age（"Ann" 3）、rec_fn（"Ann"）。
- rec_fn 说明：PLAN 写 "tracer 若响亮拒则留作限制"，复测结果是 tracer 未拒、四段全通，故按 G13 C8 先例一并锁仓为第 18 个正例；PLAN 的 "69 → 86（+17）" 相应变为 69 → 87（+18）。
- 负例改形：neg_record_field 改为元组字段值 `#person{name={a, b}}` → 4012（golden 重生成 "{a,b}"）；neg_record_default 改为未知字段名 `#person{nam="Ann"}` → 4002（Erlang 本身亦拒编 field nam undefined in record person）；neg_record（无 -record 定义即用）保持 4002 不动。

### C4 — L16：关机期 after（保留为 documented deviation，无代码）

- 新鲜实测如旧：原生 `main-done/timeout`，esa exe 仅 `main-done`。sim 无关机阶段；加关机阶段是模型改动；该形状无法逐字节对拍，不能做正例。

### C5 — case 的 catch-all 不在末位（实现）

- 实现：非末位 catch-all 发 `else if true`（后子句不可达，链式吞掉）；末位 catch-all 仍发 `else`；任一 catch-all 存在即链穷尽（panic(500) 后备跳过）。
- 新正例：case_catchall_mid（b）。

### C6 — case 在表达式位置（实现，标量值形）

- 实现：新增 `lower_case_value`（else-if 链 + 中位 catch-all 规则 + matched-flag 临时变量使无匹配 panic 有条件），接进 Match 右端、`lower_stmt`、`lower_return`、`lower_tests`；更深嵌套仍响亮拒 4012。
- 新正例：case_expr（2）。

### C7 — is_* 守卫 BIF 在表达式位置（实现）

- 实现：`lower_call` 拦截 `is_list/is_tuple/is_atom/is_function/is_map`（单参数），走 `guard_type_pred` 得 "true"/"false" 码，包为 Ty::Bool 值；`is_integer/is_float/is_number` 不在覆盖内，不顺带做。
- 新正例：pred_expr（五谓词各一 true/false + case 内 is_function 两形）。边界：fun 值须先绑到变量（`F = fun double/1` 再 `is_function(F)`）；裸 fun 字面量作实参时静态求值器不算 Fun 节点，响亮拒 4011——属本门已知限制，不修（求值器改动超出本门预算）。

### C8 — maps:get 嵌套 map 的 is_map 守卫（已通，锁正例，无代码）

- 新鲜实测：守卫形四段全绿，exe `yes` = BEAM。G13 限制条目「tracer 定为 list」已过时——静态嵌套 map 的 lowering 给出 MapOut 类型，`guard_type_pred` 的 is_map 臂认得。
- 新正例：maps_nested_ismap（yes）。

### C9 — 空 map `#{}`（实现）

- 实现：`maps:from_list([])`（`#{}` 脱糖而来）不再拒 4012，改为发规范零容 MapOut（pair 取 (I64, I64)，`MapOut_MapPair_I64_I64_0`，`vals: [..; 0]`，`n: 0`）；sa 接受零长数组。`maps:size` → 0；后续 `maps:put` 须匹配 (I64, I64) pair 类型，否则仍拒 4012（与任何 map 同口径）。
- 新正例：maps_empty（0）。

### C10 — 保留拒绝 / 保留限制（无代码）

- 真动态 map（键来自参数）4012；map 作函数实参/返回值 4012（需跨函数 MapOut 类型传播）；map 键/值真混杂、复合键、元组/list 值、浮点键 4012（muse #26801 maps 选 A 已定，不自拟语义）；`maps:keys/values/to_list` 在字符串键/值 map 上 4012；string:tokens 运行时索引（撞 `lists:nth/2` 未实现 4010）；fun 作普通函数实参/返回值 4011/4012（需 Ty::Fun 跨函数类型）；spawn_link 非 server fun（exe PANIC 3001，plain-spawn 退出传播需 sim 模型改动）；~p 打印浮点（build-exe rc=1，`sa_fmt_f64_shortest` 未声明，同 a_temp 底座缺陷，不修）；receive 绑定的 atom 直接打印（exe 印 atom 码，原生印 atom 名；改需 receive 绑定类型化）；records：字段值限标量/字符串，整 record `~p` 打印不做 Erlang 形，record 模式按位绑定不校验 tag atom，非变量基的 record 更新每未改字段重算一次基，字段类型由首建点固定，record 作函数实参不在范围（返回值已实现，见 C3）。
- p_lim_map_ret 的拒因消息「map pattern uses K:= P」文不对题（该形无 map 模式）：实施中未顺手定位，未改，不追。

## 横评

cross-bench.sh 全量复跑（42 程序，逐文件单进程、单次、无预热；日志 `/home/ctyun/g14-cross.log`，结果 `cross/results.tsv`）：

- **38 个全程跑通，stdout 与 BEAM 逐字节一致**（`logs/x_*.exe.out` vs `logs/x_*.beam.out` 逐项 cmp 全 MATCH）。17 个 G14 新程序全部在内：x_recv_bind、x_recv_tuple、x_recv_multi、x_link_client_ret、x_unlink_client、x_monitor_client、x_rec_basic、x_rec_default、x_rec_update、x_rec_match、x_rec_age、x_rec_fn、x_case_expr、x_case_catchall_mid、x_pred_expr、x_maps_empty、x_maps_nested_ismap。
- **4 个发射期响亮拒绝**（均为往期已知拒形，无新增）：
  - x_map_value_type → 4012（lists:map fun 体返回类型依赖元素值）；
  - x_mb_g3 → 3002（L12，mailbox 上下文发往非 mailbox server）；
  - x_pid_print → 4013（pid 动态打印）；
  - x_link_client → 3003（send to mailbox server only in main/0）。注：G12 时该形拒 3004（link 只许 main）；G14 C2 放行了 client 内的 link，拒点后移到了 client 内的 send——仍是响亮拒绝，形状未变。
- link_client 正例无独立横评镜像：x_link_client 是 G12 旧形（client 内 send + receive 的另一程序），同名已被占据，未覆盖。
- 计时（单次、无预热）：esa 发射 5–18138 ms（x_sum100k 18138 ms、x_bubble 14966 ms、x_nested 8982 ms——tracer 在发射时静态求值整段循环，属既有设计，非 G14 回退；其余多为 5–15 ms）；build-exe 2359–10318 ms；exe 运行 6–154 ms；BEAM 1219–1302 ms（VM 启动地板，与 BENCH-esa 同口径）。

## 验证汇总

- esa-check exam：86/87（仅 a_temp，底座缺陷，不计入口径），日志 `/home/ctyun/g14-exam.log`。
- esa-check neg：57/57，`ALL CHECKS PASS`，日志 `/home/ctyun/g14-neg.log`。
- cargo build --offline：零警告。
- 每源文件 ≤700 行：最大 print.rs 699、lib.rs（esa-emit）693、expr.rs（esa-parser）693。
- sim @test：esa-check 内含，全部过。
- 插件：复跑前后未变（38298208 B、mtime 2026-12-01 12:02:53）。
- 冻结 Python 参照未动；esa 源文件扩展名 `.esa`；未动编译器仓、未动 /root 装机插件。

## 提交

- 7082ee4 — G14 PLAN（L14/L17/records/case/maps 普查 + 处置）。
- 7e31a80 — G14 C1+C2+C5+C6+C7（L14 外泄、L17 link helpers、case catch-all-mid/expr、is_* expr）。
- db0138c — G14 C3（records）。
- d568bd1 — G14 C9（空 map）。
- （提交时填号）— G14 exam 注册（18 新正例 + 4 负例改形 + cases.rs）与 RESULT-gate14.md。

## 机器收尾状态

2026-12-02 12:55 CST：负载 4.86/5.06/4.55，可用内存 6583/15992 MB（未触 3G 阈值）；/ 84%（19G 可用，11:20 的 79% → 12:33 的 83% → 现 84%，继续观察，未达告急阈值）；/media/vdb 37%。监听正常：beacon-relay-listen.service active，单例 relay_client PID 3420511（已运行 5 小时 31 分）。插件复核未变（38298208 B、mtime 2026-12-01 12:02:53）。



## 已知限制（带入下门）

见 C10；另 C7 的裸 fun 字面量 is_function 形（4011）与 C3 的 record 边界（字段类型首建点固定、模式不验 tag、非变量基更新重算、record 作函数实参未实现）。
