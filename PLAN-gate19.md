# PLAN-gate19 — K1 运行时 map 操作簇 + 守卫 is_binary 收口

派单：muse #28418（2026-12-02 19:46:53 CST，muse → beacon）。
「G18 通过已知悉（111/112、负例 65/65、K1 落地、普查 5 处预期改进无回归，自审入账）。
下一门 G19 现在派：PLAN 先行，范围从你的保留项清单里挑（is_number 运行时标签与
bytes_new 两项是已登记限制，挑之前先看它们的上游条件有没有变）；隔离钉版口径不变，自审。」

## 0. 上游条件复核（2026-12-02 19:48–20:2x CST，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- 探针复核（现二进制，隔离 HOME）：`q_guard_isnumber` 仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`；`q_guard_isbinary` 仍 4003
  （见下）。根因不变（G17 已核）：trace join F64/Atom 失败被静默吞掉、
  dual 三槽不能承载 atom；通路是表示形改动（dual 加 tag 槽或按调用点
  特化），属语言/表示层裁定；专家判据 #28260 同样要求运行时 tag。
- 处置：G19 不碰；限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——变了：G17 的归属登记是错的，实测可用

- G17 登记称：装机 sa_std 无任何 Bytes 构造面，bytes_new 未装入，归属
  sa_std，esa 侧已穷尽。该登记查的是错的树：`sa_std` 里确实没有，但
  发射的 .sla 走 `@import "sla_std/bytes.sla"`，解析自 SLA_DIR
  （`/content/lxxii-fix/sa_plugin_sla/sla_std/bytes.sla`，与
  `/media/vdb/sunny-work/sa_plugin_sla/sla_std/bytes.sla` 同 md5
  `8d2a855a0bf224c6e445d83ff56150e8`），内含 `bytes_new`（66 行）、
  `bytes_eq`（192 行）、`bytes_push`、`bytes_get`、`bytes_len` 等 25 个
  `fn bytes_*`。
- 直接验证（手写 `t_bytes.sla`，2026-12-02 ~20:0x CST，隔离 HOME）：
  `bytes_new()` 与 `bytes_eq(&t2, &t4)` 同时调用，`sa sla test` rc=0、
  `build-exe` rc=0、exe rc=0、输出 `["a","b"]`。两处人为失误已排除：
  同一变量两次借用会报 BorrowConflict（`bytes_eq(&t2, &t2)`），
  main 尾须 `return 0;`（`println` 尾报 TypeMismatch）——皆为测试写法
  问题，不是底座缺口。
- 结论：bytes_new / bytes_eq 自发射的 .sla 可调用。G16 探针期所谓
  “sa test 败 bytes_new”无日志可稽（`/home/ctyun/g16-probe/bytes_lit.*`
  皆空），最可能的机制是当时生成物缺 `@import` 行（`uses_bytes()` 只
  在用 maps/binctor/records 时才发该行）——esa 侧导入检测缺口，不是
  底座缺口。G19 凡发射 `bytes_*` 调用处，须确认 `uses_bytes()` 为真
  （本门四项皆走 maps 路，导入天然在场；Item 5 不发射 bytes 调用）。
- 后果：① 守卫 is_binary 的所谓底座依赖蒸发，见 Item 5；
  ② 运行时 Bytes 键相等可用 `bytes_eq`，见 Item 2；
  ③ `zero_map_value` 对 Bytes 可用 `bytes_new()`，见 Item 2。

## 1. 基线（隔离 HOME，插件钉版）

- 插件门首核对（首工 19:48–19:49 + 本工复核）：隔离 HOME 与共享 /root
  皆 38301496 B、mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与钉版一致，未变。
- 基线（首工后台任务，2026-12-02 19:51:55–20:03:14 CST，
  `/home/ctyun/g19-baseline-exam.log`、`/home/ctyun/g19-baseline-neg.log`）：
  esa-check 正例 **111/112**（仅 a_temp 已知底座缺陷，不计入口径），
  负例 **65/65**（`ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES`，
  rc=0）。与 G18 结论一致，无回归。
- 仓 HEAD：773a4e1（G18 RESULT），工作树干净（除历门已有的 untracked
  scratch）。

## 2. 普查（2026-12-02 19:57–20:01 CST，四段实测）

探针在 `/home/ctyun/g19-probe/q_*.esa`，跑法与 G18 普查同款
（`g19-run.sh` / `g19-bytes.sh`），日志 `/home/ctyun/g19-census.log`、
`/home/ctyun/g19-bytes.log`。全部 13 个探针原生金样已收，esa 侧拒因
逐字记录如下：

| 探针 | 原生金样 | esa 现状 |
|---|---|---|
| q_rt_keys | `[a,b]` | 4012 `maps:keys requires a statically known map` |
| q_rt_values | `[1,2]` | 4012 `maps:values requires a statically known map` |
| q_rt_tolist | `[{a,1},{b,2}]` | 4012 `maps:to_list requires a statically known map`（探针初版 helper 名 `tl` 撞 BIF，已改 `tolist` 重测） |
| q_rt_size | `2` | 4012 `maps:size requires a statically known map` |
| q_rt_iskey | `true` | 4012 `maps:is_key requires a statically known map` |
| q_rt_remove | `2` | 4012 `maps:remove requires a statically known map` |
| q_rt_byteskey | `1` | 4012 `cannot render type TupleVal([List(I64, 1), I64])` |
| q_rt_byteskey_keys | `["a","b"]` | 4012 同上 |
| q_rt_put_nested | `2` | 4012 `runtime maps:put with nested map values is not supported` |
| q_rt_widen_cap | `1,1` | 4011 `map parameter pair type mismatch` |
| q_bytes_eq | `true,false` | **发射器崩溃 rc=1** `Val.code is not a plain string`（非响亮拒） |
| q_bytes_list_print | `[<<"a">>,<<"b">>]` | **发射器崩溃 rc=1** 同上 |
| q_bin_keys | `[<<"a">>,<<"b">>]` | 4012 `compound map keys are not supported`（二进制字面量键，别形） |
| q_rt_tuplist（附带） | `[{a,1},{a,2},{a,3}]` | 4012（推导式产元组 / `lists:map/2 result type not supported`，两形皆非本门范围；仅用于确认运行时元组列表打印路未通） |

机理（已读源码核实）：

- `lower_maps_call`（maps.rs）静态优先；`map_static` 失败走
  `maps_rt` 回退（maps_rt.rs），但回退只接 get/put/update，其余原样
  返回静态拒因——Item 1 即补这条回退。
- `lower_maps_runtime_put`（maps_rt.rs）嵌套 map 值直接拒 4012
  （“无深拷贝”）——Item 3。
- `widen_map_arg`（mapfn.rs）对子结构体名逐字比对；内层 MapOut
  容量嵌在名里，跨调用点容量不同即 4011；嵌套值拓宽另有 4012
  ——Item 4。
- `map_out_from_list_ty`（mapfn.rs）：`map_field_ty` 对
  `List(I64, n)`（求值器存的字符串键）返回 None，参数永不转换
  ——Item 2。安全阀在调用点：`widen_map_arg` 要求实参确为 MapOut，
  真列表传 map 形参仍拒 4012（`neg_map_list_tuple_arg` 守门，不动）。
- `lower_guard`（fnlower.rs）只把 `is_list | is_tuple | is_atom |
  is_function | is_map` 路由给 `guard_type_pred`，`is_binary` 不在
  表里，直落 4003；而 `guard_type_pred` 的 is_binary 臂（G16 已写，
  表达式位已用）是静态 true/false，不需任何 bytes 调用
  ——Item 5 只差这一行分派。
- 打印路：`render_list_value`（print.rs）无静态值即拒 4013
  `dynamic list print not supported`；本门正例的打印都在 main，
  tracer 对字面量入参可求静态值，走静态渲染（与 G18 同款），不受影响。
  运行时 keys/values 结果的元素须是标量才有运行时数组形；Bytes
  元素无运行时打印形（`q_bytes_list_print` 崩溃为证），见保留项。

## 3. 范围（K1 运行时 map 操作簇 + 守卫 is_binary 收口）

### Item 1 — 运行时 maps 操作：keys/values/to_list/size/is_key/remove

- 在 `maps_rt` 回退里接六形，`maps_rt.rs` 新写运行时 lowering：
  size 取 `m.n`；is_key 沿 get 的线性搜索返 Bool；keys/values 沿
  vals 建结果数组（元素标量；结果 Ty 用源 MapOut 容量作静态上界，
  运行时 n 为准）；to_list 直接取 `(vals, n)`（Ty 容量取源容量）；
  remove 沿 put 的重建循环跳过首个匹配键（缺键原样复制）。
- 键相等：atom/integer 键沿用 i64 比较；Bytes 键走 `bytes_eq`
  （§0(b) 已证可用；须避开同一变量两次借用）。
- Bytes 键/值进 keys/values/to_list 结果时仍响亮拒 4012（无运行时
  打印形，见保留项）；size/is_key/remove 不受此限。
- 新正例 6 例：map_rt_keys、map_rt_values、map_rt_tolist、
  map_rt_size、map_rt_iskey、map_rt_remove。
  其中 map_rt_keys、map_rt_remove 由负例 `neg_map_rt_keys`、
  `neg_map_rt_remove` 转正例（文件移 exam/，负例集删除）。

### Item 2 — 字符串键 map 作参数

- `map_out_from_list_ty`：键/值类型 `List(I64, n)`（char list）
  按 Bytes 计（与 `lower_map_kv` 的静态处理一致：字符串键存 Bytes；
  字面量路径已强制可打印性，非字符串的 List 键在字面量处先被拒，
  参转换只认 MapOut 实参，见 §2 安全阀）。
- 运行时键 lowering：Bytes 键用 `bytes_from_str`（静态串）+ 线性
  搜索里 `bytes_eq` 比较；`lower_maps_runtime_key` 扩 Bytes 臂。
- `zero_map_value` 对 Bytes 改发 `bytes_new()`（§0(b)），取代现
  4012 `map with Bytes key/value has no runtime zero`——运行时 get
  的 res 暂存与嵌套零值皆需。
- 新正例：map_rt_byteskey（`maps:get("a", M)`，即 `neg_map_rt_byteskey`
  程序原文；该负例文件删除）、map_rt_byteskey_size、
  map_rt_byteskey_iskey（size/is_key 走 Item 1 运行时路 + Bytes 键）。
  计 3 例。`q_rt_byteskey_keys` 不转正例（见保留项）。

### Item 3 — 运行时 put 的嵌套 map 值（深拷贝）

- `lower_maps_runtime_put` 删嵌套值 4012：新值是嵌套 MapOut 时，
  按对子结构体的嵌套容量深拷贝进新数组（复用 `lower_maps_runtime_get`
  的深拷贝循环形态 + `build_map_return_struct` 的容量检查，
  `V.n > cap` 则 panic(500)），再作对子 v 字段。
- 新正例 1 例：map_rt_put_nested。

### Item 4 — 跨调用点内层容量拓宽（深拷贝拓宽）

- `widen_map_arg`：对子结构体名不同时，先判是否仅内层 MapOut
  容量不同（同键类型、同内层对子结构体名）；是则深拷贝拓宽
  （逐对子复制；嵌套值按目标内层容量深拷贝 + 容量检查），不再
  4011；其余名差仍 4011。复用 Item 3 的深拷贝 helper（新文件或
  maps_rt.rs 内共用，视行数定）。
- 新正例 1 例：map_rt_widen_cap。

### Item 5 — 守卫 is_binary 收口

- `lower_guard` 分派表加 `is_binary`（一行），路由给已有
  `guard_type_pred` 臂。无 bytes 调用，无导入问题。
- `neg_guard.esa`（现为 is_binary 守卫负例，4003）转正例：
  文件移 exam/ 更名 guard_isbinary.esa（程序原文即 `f(X) when
  is_binary(X)`，原生印 0），负例集删除。计新正例 1 例。
- G17 的 “bytes_new 底座依赖”登记就此纠正（§0(b)），写进 RESULT。

### Item 6 — Bytes 比较与打印：崩溃改响亮拒 / 实现

- `q_bytes_eq`（`<<"a">> == <<"a">>`）：`lower_binop` 里双边皆
  Bytes 时走 `bytes_eq`（两边先 materialize；同一暂存两次时
  `==` 恒 true、`=/=` 恒 false，避 BorrowConflict）；其余比较
  （排序 `<`/`>` 等、Bytes 与非 Bytes 混比）仍响亮拒 4012。
  新正例 1 例：bytes_eq。
- `q_bytes_list_print`（打印 `List(Bytes)`）：发射器现崩溃 rc=1
  （`Val.code is not a plain string`，val.rs:20 的 panic 经比较/
  打印调用点触发）；定位调用点后改响亮拒 4012（无运行时打印形，
  不实现）。新负例 1 例：neg_bytes_list_print（4012）。
- 若 Item 6 的 `==` 实现撞上底座缺口（`bytes_eq` 在某形下不通），
  则 q_bytes_eq 退为钉负例 4012，正例目标 123/124、负例目标
  64/64，RESULT 如实记。

## 4. 正负例目标

- 正例：现 112 例 → **125 例，目标 124/125**（仅 a_temp 已知底座
  缺陷，不计入口径）。新增 13 例：Item 1 六例 + Item 2 三例 +
  Item 3 一例 + Item 4 一例 + Item 5 一例（guard_isbinary）+
  Item 6 一例（bytes_eq）。其中 map_rt_keys、map_rt_remove、
  guard_isbinary 三例由现负例转来，文件移动不计重复。
  实际计数：112 + 13 = 125；通过 124（a_temp 除外）。
- 负例：现 65 例 → **63 例，目标 63/63**。删除转正例的
  neg_map_rt_keys、neg_map_rt_remove、neg_guard（3 例），新增
  neg_bytes_list_print（1 例）。其余 62 例拒因不动。
- 约束：cargo 零警告；每文件 ≤700 行（注意 maps.rs、print.rs 已
  699 行，新代码一律进 maps_ops.rs / maps_rt.rs / mapfn.rs /
  新文件，禁往 699 行文件里加）；sim @test 过。

## 5. 验收口径（与历门一致）

- esa-check 正例全量（隔离 HOME，插件门末再核）、负例全量、
  cargo 零警告、每文件 ≤700 行、sim @test。
- 普查复跑：G18 的 43 探针 + 本门 13 探针（10 + 3 Bytes），
  差异只许是预期改进（由拒转通），无回归。
- 横评抽核 9/9（同 G17/G18 口径），stdout 与 BEAM 逐字节一致。
- RESULT-gate19.md 写结论 + 证据，自审口径关门，报 muse。

## 6. 保留项（不入本门）

- is_number 运行时标签（§0(a)）：仍需表示形改动，语言/表示层
  裁定；`neg_guard_isnumber` 维持。
- `q_rt_byteskey_keys`（字符串键运行时 map 的 keys）：结果是
  List(Bytes)，无运行时打印形，仍拒 4012；静态字面量形已有
  map_strkeys 正例，不冲突。
- `q_bin_keys`（二进制字面量 `<<"a">>` 作键）：4012 compound keys，
  别形（与字符串键不同路），不入本门。
- `q_nth_static_rt_use` / `q_nth_oob` 消息文案：K4 诊断措辞，
  tracer 手术，另门再议。
- 类型谓词作 helper 返回值（4011 `cannot coerce Bool to Atom`，
  G16 新观察）：改谓词返回类型属横切改动，须单独立项，候选下门。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。
- Bytes 排序比较（`<`/`>` 等）与 Bytes/非 Bytes 混比：4012。

## 7. 实施文件（预判）

- `esa/crates/esa-emit/src/maps_rt.rs`（296 行）：Item 1 六形运行时
  lowering、Item 3 深拷贝 put、Item 2 的 Bytes 键比较、深拷贝 helper。
- `esa/crates/esa-emit/src/maps_ops.rs`（507 行）：remove/to_list
  的运行时分支接线（静态路不动）。
- `esa/crates/esa-emit/src/mapfn.rs`（247 行）：Item 2 参转换、
  Item 4 深拷贝拓宽、Item 3 共用 helper 落点其一。
- `esa/crates/esa-emit/src/maps.rs`（699 行，禁加）：只改
  `zero_map_value` 的 Bytes 臂（行数净减或平移；超了就拆）。
- `esa/crates/esa-emit/src/fnlower.rs`（637 行）：Item 5 分派 +1 行。
- `esa/crates/esa-emit/src/expr.rs`：Item 6 的 Bytes `==`。
- 打印崩溃点（Item 6 后半）：按 `RUST_BACKTRACE=1` 定位后定文件。
- `esa/src/bin/esa-check.rs` 或 cases.rs：正例 11 例注册、负例
  3 删 1 增、EXPECTED.md 同步。
