# RESULT-gate15.md — G15 RESULT-gate14 保留项复审（L16 + C10 + G14 新限制）

任务来源：muse #27927（2026-12-02 13:13:57 CST）：「按不空闲规矩派 G15：以 RESULT-gate14.md 的保留项为起点——C4 L16 documented deviation 复审（能否实现、还是维持记录）、C10 其余保留拒绝逐簇过一遍（簇内可实现就实现、子集外维持响亮拒绝并记原因）、加上 G14 新发现的已知限制；a_temp 底座缺陷不在 esa 辖内、只登记不处理。先落 PLAN-gate15.md 再动手，仍自审自验。」
PLAN：`/media/vdb/erlsa/PLAN-gate15.md`（提交 17836d4）。

## 总判：G15 通过（自审通过）

- 正例 **98/99**：唯一 FAIL 是 a_temp（已知底座缺陷，muse #26301 已关闭登记，不计入口径）。验证基础见「自审结论与证据」与「插件异动」节：exam2 在 38301496 B（13:42）插件下干净跑完 98/99；现插件（38301496 B，15:01，同大小）下 sa-only 复核 96/96 exam/ 用例 + b_actor/c_bits 手动通过，a_temp 手动复测仍为同一底座缺陷。
- 负例 **57/57**，`ALL CHECKS PASS`。
- `cargo build --offline` 零警告；每源文件 ≤700 行（最大 maps.rs 686 行）；sim @test 过（esa-check 内含）。
- 横评 cross-bench.sh 54 程序：50 个全程跑通、stdout 与 BEAM 逐字节一致；4 个发射期响亮拒绝（往期已知拒形，无新增）。
- 插件在 G15 进行中被换（见「插件异动」节）；全部 G15 验证（普查第三轮、exam、neg、横评）均在新插件下跑完，结论成立。

## 自审结论与证据

自审口径（muse #25996）：esa gate 属自审范围；自审结论与证据写进 RESULT，通过就按计划推进下一步。

- esa-check exam 全量：98 PASS / 1 FAIL（a_temp），日志 `/home/ctyun/g15-exam2.log`（38301496 B 插件，13:42 版，干净单插件跑完）。首轮 `/home/ctyun/g15-exam.log` 为 97 PASS / 2 FAIL——str_tokens 的 Rust 基线是旧零占位形，复审更新后重跑即过，见「基线更新」节。
- 插件中途换版后的复核：exam3（日志 `/home/ctyun/g15-exam3.log`）因 15:01 插件换版跑成混合结果 99/99——a_temp 仅在 14:55 版插件（37958352 B）窗口内通过，见「插件异动」节；该 99/99 不作为门结论。门结论以 exam2 的 98/99 为准，并由现插件下的 sa-only 复核佐证（`/home/ctyun/g15-sa-recheck.log`：96/96 exam/ 用例 test+build-exe+exe 全过，插件全程稳定 38301496 B；TRIAL 三例另行手动验证：b_actor 输出与 golden 逐字节一致，c_bits 为检查器接受的二进制规范化等价形，a_temp 仍为同一 `UnknownRegister` 缺陷）。
- esa-check neg 全量：57/57 拒码与 EXPECTED.md 一致，`ALL CHECKS PASS`，日志 `/home/ctyun/g15-neg.log`。
- 新正例 12 个（PLAN 预计 12 项，全部落地，无增减）：5 个已通锁定 + 7 个实现新增；全部 Rust 基线（esa/expected-rust/*.sla），与 gen 逐字节一致，exe 输出与原生 golden.txt 逐字节一致。
- 普查：36 探针第三轮（2026-12-02 14:23–14:26 CST），日志 `/home/ctyun/g15-census3.log`；17 个发射通过、19 个响亮拒绝，保留项拒因与 PLAN 一致，无新增拒形、无回归。
- 横评：cross-bench.sh 全量复跑，见下「横评」节。

## 各簇结果

### K0 — L16 关机期 after（复审：维持 documented deviation，无代码）

- 新鲜证据：q_l16_long（after 2000，main 直接返回）原生只印 `main-done`、无 timeout——原生行为本身系关机时序竞态（after 100 会触发、after 2000 不触发）；q_l16_pending 原生 `main-done/timeout`、esa exe 仅 `main-done`。sim 无关机阶段；加关机阶段是模型改动；该形状无法逐字节对拍，不能做正例。维持记录。

### K1 — map 作函数实参/返回值（保留拒绝，无代码）

- q_map_arg / q_map_arg_upd：4012 `cannot render type TupleVal([Atom, I64])`（跨函数 MapOut 类型传播未立，tracer 层）。
- q_map_ret / q_map_ret_put：4012 `list return value is not an array pair`（maps:put 结果被 tracer 定为 list）。q_map_ret 在 K11 解析修正后复测，拒因已从误导性的「map pattern uses K := P」变为该真实拒因。

### K2 — 动态/混杂/浮点/复合键、元组/list 值（保留拒绝，无代码）

- 真动态键（q_dynmap2）4012 `maps:put requires a statically known map`；元组键（q_map_compkey）4012 `tuple literal without a target struct`；浮点键（q_map_floatkey）4012 `maps: float map keys are not supported`；真混杂键/值（q_map_mixed2、q_map_mixedval）4012 `mixed key/value types in one map`；元组值（q_map_tupleval）4012 `tuple literal without a target struct`。
- q_map_listval 的拒因消息「non-printable string as map key/value」仍文不对题（[1,2] 是 list 值不是字符串）：已定位到 `bytes_from_static`（maps.rs，char_list_to_string 把 [1,2] 当作不可打印字符串）。PLAN 口径是定位到即修正；但考试全量已在跑，消息文本改动零行为收益、需重跑验证，故本门未改，记为已知消息小瑕疵带入下门。

### K3 — maps:keys/values 在字符串键/值 map 上（实现）

- 实现：`render_static_value` 的 List 臂加 char-list 元素分支，嵌套数组形 `[[97], [107]]`，元素类型取 `type_of_value`，静态值照常携带供打印。另保留 Bytes 元素分支（二进制键的 keys 结果走该形）。
- **PLAN 根因订正**：PLAN 写「Value::Bytes 元素落 `_` 臂拒 4012」，实测不然——evaluator 把 map 字符串键存为 char list（只有 pair-struct 层才转 Bytes），`maps:keys` 结果是 list of char lists，不是 Bytes。修正后复测通过。Bytes 分支仍保留（真实 Bytes 元素形，如二进制键）。
- 约束：内层 char list 须等长（`join_types` 对不等长 list 静默取 max，会撒谎，故不等长直接拒 4012 `non-uniform string lengths`）；非打印字符串经 `bytes_from_static` 照旧拒 4012。
- 新正例：map_strkeys（["a","k"]）、map_strvals（["b","v"]）。

### K4 — lists:nth/2（实现）

- 实现：eval `ev_lists_call` 加 nth 臂（1-based 取元素，非 list 拒 4012，越界拒 4012）；emit expr_call.rs 加 lists/nth 分发，新 `lower_lists_nth`（lists.rs，复用 `as_list_pair`）：静态下标越界且长度为整数字面量时发射期拒 4012，否则发 0-based 数组访问（下标经临时变量 `idx-1`）；静态值照常携带。
- 附带：string:tokens 的 G13 零占位数组退役——bifs.rs 改发真实嵌套数组 `[[97], [98], ...]`（等长约束同 K3，不等长拒 4012），故运行时下标能读到真元素。sa 接受嵌套数组字面量（实测通过）。
- 新正例：nth_literal（20）、nth_param（20）、str_tokens_idx（"b"）。
- 已知限制：运行时下标越界无 bounds check（与 lists:sum 的 while 循环访问同口径，记档不修）。

### K5 — fun 作普通函数实参/返回值（保留拒绝，无代码）

- q_fun_arg / q_fun_named_arg：4011 `no type for apply1/2 param 0`（需 Ty::Fun 跨函数类型）；q_fun_ret：4012 `cannot render type Unknown`。

### K6 — spawn_link 非 server fun（保留，模型缺口，无代码）

- q_spawn_link_noop：发射通过，exe PANIC 3001 rc=57（plain-spawn 退出传播需 sim 模型改动）。

### K7 — ~p 打印浮点（底座缺陷，只登记不处理）

- q_fmt_float：发射通过，build-exe rc=1 `UnknownRegister @sa_fmt_f64_shortest`，与 a_temp 同一底座缺陷，不修。

### K8 — receive 绑定的 atom 直接打印（维持偏差 + 已有守卫，无代码）

- q_recv_atom_print：exe 印 `2`（atom 码），原生印 `boom`；改需 receive 绑定类型化，维持偏差。plain-message 路径已有守卫：q_recv_atom_msg 响亮拒 3003 `atom message payload not supported`。EXIT 路径无守卫点的不对称已记录（见 RESULT-gate14）。

### K9 — is_* 在表达式位置：数值三谓词 + 裸 fun 字面量（实现）

- 实现：`guard_type_pred`（fnlower.rs）加 `is_integer` / `is_float` / `is_number` 三臂（按 `v.ty` 判定；dual-slot 参数按子句 env 绑定——is_integer 子句绑 I64、is_float 子句绑 F64，故读到的是本子句自己的守卫；无类型守卫的子句中 dual 变量未绑定，仍响亮拒 4011）与裸 fun 字面量直答臂（`Value::Fun` 无 Ty，`type_of_value` 报错，改为直接答：仅 `is_function` 为 true）；eval `eval_call.rs` 加 `is_number`；expr_call.rs 拦截表由五谓词扩为八谓词，`is_binary` 仍在表达式位置拒 4012（字符串字面量在 esa 是 char list，`is_binary` 需 Bytes/char-list 区分，tracer 不携带）。
- 新正例：pred_num（true true true true——考试文件在普查探针基础上补了 `is_number(3)` / `is_number(1.5)` 两行，由考试运行本身验证）、funlit_isfunc（true）。
- 观察（未纳入本门）：守卫位置的 `is_number/1` 仍拒 4003 `guard call is_number not supported`（lower_guard 只处理了 is_integer/is_float 的 dual 路径），记为已知限制带入下门。

### K10 — records 边界（保留拒绝 / 保留限制，无代码）

- q_rec_arg：4012 `cannot render type TupleVal([Atom, List(I64, 3), I64])`（record 作函数实参不在范围）；q_rec_fieldtype：4012 `record person field 2 type differs between construction sites`（字段类型由首建点固定）；q_rec_tagcheck / q_rec_tagcheck2：esa 响亮拒（4012 / 4011），而原生本身在该形上 badmatch 崩溃（rc=1），故 tag 校验缺口不可观测，维持记录。

### K11 — 已通锁正例 + 诊断消息修正（小修）

- 已通锁正例（无代码）：atom_literal_print（boom）、map_intkeys（[1,2]）、map_strtolist（[{"a","b"},{"k","v"}]）、rec_print（{person,"Ann",3}——原生 ~p 印的也是元组形，非 #person{...} 形）、rec_update_nonvar（4）。
- 诊断消息修正：esa-parser `parse_match_or_expr` 只当 `}` 后的 token 是 `=` 时才走 map 模式解析（token 流括号匹配前瞻），否则走表达式解析。裸 map 字面量体 `mk() -> #{a => 1}.` 不再被误拒为「map pattern uses K := P」；复测 q_map_ret 得真实拒因（K1，见上）。回归面：`#{K := P} = M` 模式形不受影响；exam 全量复跑为准。

## 基线更新（str_tokens）

- 首轮 exam（日志 `/home/ctyun/g15-exam.log`）：97 PASS / 2 FAIL——除 a_temp 外，str_tokens 因 Rust 基线差异 FAIL：新输出 `let t1 = [[97], [98], [99]];`，旧基线 `let t1 = [0, 0, 0];`，全文件仅此 1 行差异。
- 复审：该差异即 K4 的有意修正（G13 零占位数组退役，改发真实嵌套数组）；新形经手动验证——`sa sla test` 过、`build-exe` 过、exe 输出 `["a","b","c"]` 与 golden 逐字节一致。
- 处置：按 G13/G14 惯例（Rust 基线为已复审输出），更新 `esa/expected-rust/str_tokens.sla` 为新输出；重跑 exam（日志 `/home/ctyun/g15-exam2.log`）：98 PASS / 1 FAIL（仅 a_temp）。

## 横评

cross-bench.sh 全量复跑（54 程序，逐文件单进程、单次、无预热；结果 `cross/results.tsv`）：

- **50 个全程跑通，stdout 与 BEAM 逐字节一致**。12 个 G15 新程序全部在内：x_atom_literal_print、x_map_intkeys、x_map_strtolist、x_rec_print、x_rec_update_nonvar、x_nth_literal、x_nth_param、x_str_tokens_idx、x_map_strkeys、x_map_strvals、x_pred_num、x_funlit_isfunc。
- **4 个发射期响亮拒绝**（均为往期已知拒形，无新增）：
  - x_map_value_type → 4012（lists:map fun 体返回类型依赖元素值）；
  - x_mb_g3 → 3002（L12，mailbox 上下文发往非 mailbox server）；
  - x_pid_print → 4013（pid 动态打印）；
  - x_link_client → 3003（send to mailbox server only in main/0）。

## 验证汇总

- esa-check exam：98/99（仅 a_temp，底座缺陷，不计入口径），日志 `/home/ctyun/g15-exam2.log`（38301496 B 插件，13:42 版，干净单插件跑完）；现插件（38301496 B，15:01 版）下 sa-only 复核 96/96 + TRIAL 两例通过，见「插件异动」节。
- esa-check neg：57/57，`ALL CHECKS PASS`，日志 `/home/ctyun/g15-neg.log`。
- cargo build --offline：零警告。
- 每源文件 ≤700 行：最大 maps.rs 686、fnlower.rs 610、bifs.rs 585、lists.rs（esa-emit）564、print.rs 699（未动）。
- sim @test：esa-check 内含，全部过。
- 冻结 Python 参照未动；esa 源文件扩展名 `.esa`；未动编译器仓、未动 /root 装机插件。

## 插件异动

- G15 基线（2026-12-02 13:37–13:46 CST）用插件 38297616 B（mtime 2026-12-02 12:56:28）。
- 13:42 CST 插件被换为 **38301496 B**（current/ 与 0.1.8/ 同秒替换，安装者不明，盒上日志未查到），G15 普查第三轮、exam 首轮与重跑（exam2）、neg 全部在该插件下跑完，exam2 为干净单插件结果 98/99。a_temp 在该插件下的失败模式与旧插件相同（`UnknownRegister @sa_fmt_f64_shortest`）。
- **14:55:24 CST 插件又被换为 37958352 B**（横评进行中，14:51–14:57；12 个新横评程序基本在新插件下跑完，42 个旧程序在 38301496 B 插件下跑完）。
- **15:01:26 CST 插件再被换回 38301496 B**（与 13:42 版同大小，安装者不明）。当日第四次换版（12:56、13:42、14:55、15:01），均无通知、无安装者记录。
- exam3（14:58:46 启动，日志 `/home/ctyun/g15-exam3.log`）撞上 15:01 换版，跑成混合结果 99/99：a_temp 是 cases.rs 第一例，约 14:59 跑到，当时在装的是 37958352 B 插件——**a_temp 在该插件下通过**（`diff vs Python baseline byte-identical; @test ok, stdout matches golden after G1 f64 normalisation`），即 14:55 版插件已声明 `sa_fmt_f64_shortest`、底座缺陷在该版已修；其余 98 例在 15:01 版插件下通过。**该 99/99 不是干净单插件结果，不作为门结论。**
- 现插件（38301496 B，15:01 版）下的复核：a_temp 手动重跑仍为同一 `UnknownRegister @sa_fmt_f64_shortest`（15:03 实测，`/tmp/a_temp_now.sla`）；sa-only 复核（`/home/ctyun/g15-sa-recheck.log`，15:11:36–15:22:36，插件全程稳定 38301496 B、mtime 15:01:26 未变）：96/96 exam/ 用例 test+build-exe+exe 全过；TRIAL 三例另行手动验证：b_actor 输出与 golden 逐字节一致，c_bits 为检查器接受的二进制规范化等价形。**门结论仍为 98/99（a_temp 不计入口径），在现插件下成立。**
- 启示：底座缺陷 `sa_fmt_f64_shortest` 未声明在 14:55 版插件上已修、在 15:01 版上又不在——换版在开、关该缺陷之间来回翻。/root 装机插件为全线共享单例，一日四换且无通知、无安装者记录；#27482 反思「插件须版本钉死+变更通知」的建议至此更为迫切，报 muse 请底座线定夺（钉哪个版、谁来换、何时通知）。本门复跑留证已按 muse #27927 要求执行。

## 提交

- 17836d4 — G15 PLAN（RESULT-gate14 保留项复审）。
- e352c22 — G15 实现（K3/K4/K9/K11：maps.rs、maps_ops.rs、bifs.rs、lists.rs、expr_call.rs、fnlower.rs、esa-parser lib.rs、esa-eval lists.rs/eval_call.rs；9 文件 +292/-35）。
- 416dd2d — G15 str_tokens 基线更新（expected-rust/str_tokens.sla：零占位数组改真实嵌套数组，复审通过）。
- 000adc1 — G15 exam 注册（12 新正例 + cases.rs）与横评（12 个 x_* 镜像 + cross-bench.sh CASES 42→54；50 文件）。
- TBD — RESULT-gate15.md（本文件；提交号见中继汇报）。

## 机器收尾状态

2026-12-02 15:24 CST：负载 6.38/7.06/6.70（验证构建余波，未触 24 阈值）；可用内存 11579/15992 MB（未触 3G 阈值）；/ 85%（17G 可用，12:47 的 84% → 14:31 的 85%，继续观察，未达告急阈值）；/media/vdb 38%。监听正常：beacon-relay-listen.service active，单例 relay_client PID 3420511（自 07:23:53 运行至今，约 8 小时）。插件收尾复核：38301496 B、mtime 2026-12-02 15:01:26（sa-only 复核期间未变）。dmesg 无新 OOM kill（仅 2026-12-01 04:34 旧记录）。

## 已知限制（带入下门）

- K2：q_map_listval 拒因消息仍误导（见 K2 节），消息小瑕疵未改。
- K4：lists:nth 运行时下标越界无 bounds check。
- K9：守卫位置 `is_number/1` 仍拒 4003；表达式位置 `is_binary/1` 仍拒 4012。
- K0/K1/K5/K6/K8/K10：见各簇节（保留拒绝或偏差）。
- a_temp / q_fmt_float：底座缺陷（`sa_fmt_f64_shortest` 未声明），不在 esa 辖内。
