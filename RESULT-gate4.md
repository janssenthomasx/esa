# G4：模式匹配补全 + 高阶子集 — RESULT

- 任务：muse #24669（2026-11-30 18:49 CST）。
- **总判：G4 通过。**

## 验收数字

- esa-check 正例 **22/22 PASS**（14 → 22，+8），负例 **31/31 按 EXPECTED.md 码响亮拒绝**（25 → 31，+6）。
- `cargo build --offline` **零警告**；每个源文件 **≤700 行**（最大 forms.rs 688 行；eval.rs 本门新增 map/filter 后一度到 704 行，已拆出 `esa-eval/src/lists.rs`（129 行，`lists:*` 求值 + `apply_fun`），现 eval.rs 620 行；拆分后全量复跑仍通过）。
- 每正例：与基线逐字节一致 + @test 通过 + build-exe 输出与原生 Erlang 金样逐字节一致。

## 四件完成情况

### ① 元组模式函数参数编码 bug（G3 已知未修项）——已修

- 根因：`esa-emit/src/layout.rs` `pattern_conds` 的 Tuple 分支把任何嵌套层级的元组首 atom 都当成输入 struct 的判别 tag（`tag_atoms` 登记 + `Cond::Tag`），`tag({ok, {a, V}})` 生成 `inp.tag == 1 && inp.tag == 2`（同一字段两个互斥值，子句永不可达；error 分支被污染到 tag 3），`sa sla test` FAILED、panic 500。
- 修复：仅顶层（path 为空）元组首 atom 发 `Cond::Tag`；嵌套首 atom 走普通递归，落为字段（如 `f1_f0`）+ `Cond::AtomEq`，与 match_depth 的嵌套字段展平口径一致。
- 同族第二处：`Translator.clause_conds` 是共享槽，每次 `derive_input_layout` 都覆盖；同模块两个 struct 函数时，先 lowered 的函数用了后一个函数的条件（f 的 LenEq/HeadEq 全丢，静默错译）。条件改存进每函数的 `FnInfo.clause_conds`（`esa-ast/src/val.rs` 加字段），`struct_clause_conds` 改读它，共享槽删除。
- 语料：`g4-tagfix/`（fail_before / pass_after + run.sh），fail-before 复现 panic 500，pass-after @test 通过、输出 `5` / `0` 与原生金样一致。
- `lower_local_call` 的 other_tag 回退：曾改为响亮拒绝，复跑即见 match_depth 失败（classify(42) 靠它走 catch-all 子句），已改回原行为并加注释。other_tag = tag 数 +1，永不等于真实子句 tag，分派上只能到达 catch-all 子句或尾 panic；标量参数走 catch-all 是对的。

### ② 函数头多子句 + when 守卫子集与 case 深层元组/列表模式——已实现

- 多子句 + when 守卫：发射器本就支持（fact、sign、guard_case），本门只扩考试覆盖：`clauses_guard`（双参数比较守卫 `A >= B`、`andalso` 复合守卫、`is_float` 首子句的 dual 顺序）。
- case 深层模式（`esa-emit/src/case.rs`）：Tuple/List 分支由 4014 拒绝改为真实现。Res（`{ok, P}` 查 `.ok` 绑 `.v`；`{error, _}` 查 `!.ok`；`{error, Atom}` 查 `.err` 码）、tagged struct（`{Atom, P}` 查 `.tag`，码取自 producer 函数的 atom_codes）、plain struct（逐字段绑/查）、List（`[]`/`[P…]`/`[P…|_]` 查长度，元素绑 `arr[j]`）；scrutinee 为 Res/Struct 调用结果时先 spill 到 temp `let`；`{error, Var}` 绑 reason 拒 4014（会拿到数字 err 码而非原子）；绑 tail `[H|T]`（T 被用）拒 4012；嵌套模式拒 4014；Bin 模式仍 4014。`check_case_patterns` 收窄为仅 Bin 拒 4014。
- 考试例 `case_deep`：Res case（`{error, zero_div}` 原因码）、tagged struct case、带守卫的 list case，三路输出 `5` / `0` / `3`。
- 附带修复（考试集搭建时发现）：
  - 解析器 `=:=` 无法解析：`binprec` 只有 `'=:= '`（尾空格，Python 同款 quirk），词法器出的 `=:=` 永不匹配，`X =:= 0` 在任何位置都解析失败。评估器与发射器早已正确处理 `"=:="`，故只修解析器一处（加 `"=:="`，优先级 6）。Python（冻结）仍不能解析 `=:=`，故 clauses_guard 走 Rust 基线。
  - dual 守卫取反 bug：`lower_guard` 的 dual 查表对 is_integer 与 is_float 都返回同一 `is_<param>` 标志；`describe/1`（is_float 首子句、is_integer 第二子句）两子句都降为 `if is_x`，float 子句不可达，@test panic 107。修为 is_float 返回 `(!is_x)`。guard_case（仅 is_integer）不受影响，全量复跑确认。
  - case.rs spill 检查原对 Pair 码调 `as_str()` 会 panic；forms.rs 里 lower_comp / lower_lists_sum / lower_lists_foldl 的 Pair 匹配原为 `unreachable!()`，列表参数到达会直接 panic（exit 101）。现一律改为响亮 4012「list value is not an array pair」。

### ③ fun 表达式与捕获、lists 高阶子集——已实现

- `esa-emit/src/forms.rs`：新增 `lower_lists_map` / `lower_lists_filter`（共用 `lower_lists_higher_order`，while 循环内联 fun 体，与 lower_comp / lower_lists_foldl 同款）：map 把 fun 体末值写入 out[cnt]，filter 按谓词真值保留源元素；map 的结果元素类型由 `fun_result_type`（以 dummy 元素求值 fun 体一次，失败回落源元素类型）确定，filter 沿用源元素类型；out 数组按结果类型零值初始化。
- `resolve_fun_arg`：fun 参数接受 inline `fun(...) -> ... end` 或 `fun name/arity` 捕获（单子句命名函数，体就地内联）；多子句捕获拒 4007；非 fun 参数拒 4007；fun 变量拒 4007。foldl 同样接受 FunRef 捕获（2-arity）。
- `esa-eval/src/eval.rs`：FunRef 求值为 `Value::Fun(单子句 params/body, 当前 env)`（多子句 4007，未知函数 4007）；新增 `apply_fun`；ev_call 新增 lists:map/2 与 lists:filter/2。
- 仅经 FunRef 引用、无直接调用点（无 trace）的函数记入 `funref_only`（`esa-emit/src/lib.rs` + `print.rs`）：infer 跳过其参数推断（否则 4011），lower() 不单独发射它（其体只在捕获点内联）。既直接调用又被捕获的函数保持原样。
- 文件行数：新增 map/filter 后 `esa-eval/src/eval.rs` 到 704 行，超 700 行硬上限；已拆出 `esa-eval/src/lists.rs`（`lists:*` 求值 + `apply_fun`，129 行），eval.rs 现 620 行；拆分是纯移动（foldl 分支原样搬移），全量复跑仍通过。
- 考试例 `fun_lists`（inline map/filter/foldl）与 `fun_capture`（`fun double/1` + `fun is_even/1`），输出均与原生金样一致；`double/1`、`is_even/1` 未单独发射。

### ④ 列表推导式——验证通过，无需发射器改动

- 考试例 `comp_basic`（map 式 + 带过滤）与 `comp_sum`（推导式 + lists:sum），输出 `[2,4,6]` / `[2,4]` 与 `14` / `12`，与原生金样一致；两例均与冻结 Python 基线逐字节一致。

## 考试集（正例 +8，14 → 22）

| 例 | 覆盖 | 基线 |
|---|---|---|
| tag_nested | ① 嵌套元组模式参数 | Rust（Python 有同一 tag bug） |
| tag_two | ① 同模块双 struct 函数 | Rust（Python 有同一共享槽 bug） |
| clauses_guard | ② 多子句 + when 守卫（双参比较、andalso、=:=、is_float 首子句） | Rust（Python 不能解析 `=:=`） |
| case_deep | ② case 深层元组/列表模式（Res / tagged / list + 守卫） | Rust（Python 拒 4014） |
| fun_lists | ③ map/filter/foldl 内联 fun | Rust（Python 拒 4010） |
| fun_capture | ③ `fun name/arity` 捕获 | Rust（Python 拒 4007/4011） |
| comp_basic | ④ 推导式 + 过滤 | Python（逐字节一致） |
| comp_sum | ④ 推导式 + lists:sum | Python（逐字节一致） |

- 基线口径（见 PROGRESS.md「对拍口径」）：esa-check 加 per-case 基线来源，默认 Python 基线；新能力例改对 `esa/expected-rust/<name>.sla`（已审阅落盘的 Rust 期望输出，回归保护用）。独立验证仍在：evaluator 独立求值 + @test 过 + build-exe 输出与原生金样逐字节一致。Python 基线文件仍按冻结版生成留档。旧 14 例不受影响，仍走 Python 逐字节对拍。

## 负例（+6，25 → 31；neg_pattern 改作）

- neg_pattern 改作（仍 4014）：旧形状（var 上 case 元组模式）已转为正例 case_deep；现登记仍拒的形状：case 二进制模式 `<<X:8, _/binary>>`。
- neg_comp_pat → 4005：推导式元组模式生成器 `[X || {A, X} <- [1, 2, 3]]`（源用普通列表，以免元组字面量先以 4012 失败遮住 4005）。
- neg_map_nonfun → 4007：`lists:map(42, [1, 2, 3])`。
- neg_funref_multi → 4007：`fun f/1` 捕获多子句函数。
- neg_foldl_arity → 4007：foldl 配 1-arity fun。
- neg_case_errbind → 4014：case `{error, R}` 绑定 reason 变量。
- neg_case_list_tail → 4012：case `[H | T]` 且 T 被用。

## 已知未修（本门范围外或已登记）

- Var 参数 + case-on-tuple（unwrap(X)）仍拒 4012「cannot render type TupleVal」：参数无 struct 编码，不在本门范围；未入负例集。
- 列表型标量函数参数无数组表示：head2(L) 的 case 与 sum_list(L) 的 lists:sum 均拒 4012（本门之前是 translator 直接 panic，现已响亮拒绝）。
- tagchain 4011 字段定型限制：div_safe 两分支第二元素类型不同（i64 vs atom），共享输入字段无法定型，修后仍响亮拒 4011。
- other_tag 回退的已知局限：不含 tag 条件的子句（如 `[]` 子句的 LenEq(n, 0)）会被零值字段误触发；该形状若出现须响亮拒，本次未见实例，未动。
- dual 参数的值槽类型由最后出现的类型守卫决定：float 值在 i64 槽里以 0 传入；函数体不用该值时无害（见 describe/1）。float 值被使用的双类型守卫函数仍是缺口。
- map 的结果元素类型以 dummy 元素求值 fun 体推断；fun 体类型依赖元素取值形状时回落源元素类型。
- selective receive 多模式接收维持 3002 拒绝（#24669 明确范围外，留待后续门）。
