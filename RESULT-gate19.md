# RESULT-gate19

- 门：G19。派单：muse #28418（2026-12-02 19:46:53 CST）。
- PLAN：`/media/vdb/erlsa/PLAN-gate19.md`，提交 0542915。
- 总判：**G19 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  与共享 /root 版同大小、同 sha（门首首工 19:48–19:49 + 本工复核，
  与门末 21:21 两次核对一致，门内未被换过）。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 0. 上游条件复核（PLAN §0，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- `q_guard_isnumber` 现二进制复核仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`；根因不变（G17 已核：
  trace join F64/Atom 失败被静默吞掉、dual 三槽不能承载 atom；
  通路是表示形改动，属语言/表示层裁定）。G19 不碰；
  限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——变了：G17 的归属登记是错的，实测可用

- G17 登记称装机 sa_std 无任何 Bytes 构造面、bytes_new 未装入、
  归属 sa_std、esa 侧已穷尽。该登记查的是错的树：`sa_std` 里
  确实没有，但发射的 .sla 走 `@import "sla_std/bytes.sla"`，解析
  自 SLA_DIR（`/content/lxxii-fix/sa_plugin_sla/sla_std/bytes.sla`，
  与 `/media/vdb/sunny-work/sa_plugin_sla/sla_std/bytes.sla` 同 md5
  `8d2a855a0bf224c6e445d83ff56150e8`），内含 `bytes_new`（66 行）、
  `bytes_eq`（192 行）、`bytes_push`、`bytes_get`、`bytes_len`
  等 25 个 `fn bytes_*`。
- 直接验证（手写 `t_bytes.sla`，隔离 HOME）：
  `bytes_new()` 与 `bytes_eq(&t2, &t4)` 同时调用，`sa sla test`
  rc=0、`build-exe` rc=0、exe rc=0、输出 `["a","b"]`。两处人为
  失误已排除：同一变量两次借用报 BorrowConflict；main 尾须
  `return 0;`（`println` 尾报 TypeMismatch）——皆为测试写法问题，
  不是底座缺口。
- G16 探针期所谓“sa test 败 bytes_new”无日志可稽
  （`/home/ctyun/g16-probe/bytes_lit.*` 皆空），最可能的机制是
  当时生成物缺 `@import` 行（`uses_bytes()` 只在用 maps/binctor/
  records 时才发该行）——esa 侧导入检测缺口，不是底座缺口。
- 后果：① 守卫 is_binary 的所谓底座依赖蒸发（Item 5）；
  ② 运行时 Bytes 键相等可用 `bytes_eq`（Item 2）；
  ③ `zero_map_value` 对 Bytes 可用 `bytes_new()`（Item 2）。
- **G17 的“sa_std 无 Bytes 构造面”登记就此作废**，见保留项。

## 基线（隔离 HOME，门首）

- esa-check 正例：**111/112**（仅 a_temp 已知底座缺陷，不计入口径）。
- esa-check 负例：**65/65**（`ALL 65 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`，rc=0）。
- 基线日志：盒上 `/home/ctyun/g19-baseline-exam.log`、
  `/home/ctyun/g19-baseline-neg.log`（首工后台任务，
  2026-12-02 19:51:55–20:03:14 CST）。与 G18 结论一致，无回归。

## 实施内容

### (1) Item 1 — 运行时 maps 操作：keys/values/to_list/size/is_key/remove

- `maps_rt` 回退（maps_rt.rs）接六形：size 取 `m.n`；is_key 沿
  get 的线性搜索返 Bool；keys/values 沿 vals 建结果数组（元素
  标量；结果 Ty 用源 MapOut 容量作静态上界，运行时 n 为准）；
  to_list 直接取 `(vals, n)`（与静态路同形，元素为对子结构体）；
  remove 沿 put 的重建循环跳过匹配键（缺键原样复制，出容量取
  源容量）。键相等：atom/integer 键 i64 比较；Bytes 键
  `bytes_eq`（Item 2 的臂）。Bytes 键/值进 keys/values/to_list
  结果仍响亮拒 4012（无运行时打印形）；嵌套 map 值进 values
  亦拒 4012（返回会别名源数组）。
- 附带修通三处**既有共用缺口**（静态版同款探针原来同样失败，
  证为返回 machinery 的缺口，不是运行时专属；为 Item 1 正例
  所必需）：helper 返回 maps:keys/to_list/is_key 时，
  ① `build_list_return_struct`（stmt.rs）的元素类型检查接受
  I64/Atom 互换（atom 存为 i64 码，拷贝表示相同）；
  ② `derive_output_layout`（outlayout.rs）的列表 out-struct
  对 TupleVal 元素改取对子结构体（`sla_type` 渲不出 TupleVal），
  另 `build_list_return_struct` 的零值对对子结构体改取
  `zero_map_pair`（`zero_lit` 给结构体返 "0" 会使 out 数组成
  [i64; n]、拷贝报 SLA 类型错）；
  ③ `ret_code` 与 `lower_return_value`（stmt.rs）对 Bool 值配
  Atom traced 返回作转换（以全局 atom 码发 if 赋值的暂存，
  因 `coerce` 取 `&self` 不能发 atom 码）。
  静态版探针 q_static_keys/q_static_tolist/q_static_iskey 同过。
- 新正例 6 例：map_rt_keys、map_rt_values、map_rt_tolist、
  map_rt_size、map_rt_iskey、map_rt_remove（前两者由负例转来）。

### (2) Item 2 — 字符串键 map 作参数

- `map_out_from_list_ty`（mapfn.rs）：键/值类型 `List(I64, n)`
  按 Bytes 计（与 `lower_map_kv` 的静态处理一致：字符串键存
  Bytes；字面量路径已强制可打印性，非字符串的 List 键在字面量
  处先被拒；调用点安全阀不变：`widen_map_arg` 要求实参确为
  MapOut，真列表传 map 形参仍拒 4012，`neg_map_list_tuple_arg`
  守门，不动）。
- `lower_maps_runtime_key`（maps_rt.rs）扩 Bytes 臂：Bytes 型
  值直通其码；静态串/二进制字面量经 `bytes_from_static` 物化
  为 Bytes 暂存；非静态串（变量持 char list）无 Bytes 形，
  响亮拒 4012。线性搜索的键比较经 `map_key_eq`/`map_key_ne`：
  Bytes 键走 `bytes_eq`（键暂存与 map 暂存不同名，无二次借用）。
- `zero_map_value`（mapfn.rs）对 Bytes 改发 `bytes_new()`
  （§0(b)），取代 4012——运行时 get 的 res 暂存与嵌套零值皆需。
- 新正例 3 例：map_rt_byteskey（即 `neg_map_rt_byteskey` 程序
  原文，该负例文件删除）、map_rt_byteskey_size、
  map_rt_byteskey_iskey。

### (3) Item 3 — 运行时 put 的嵌套 map 值（深拷贝）

- `lower_maps_runtime_put`（maps_rt.rs）删嵌套值 4012：新值是
  嵌套 MapOut 时，按对子结构体的嵌套容量深拷贝进新 MapOut
  再作对子 v 字段。
- 共用 helper `deep_copy_map_out`（maps_rt.rs）：按目标 MapOut
  容量建新 vals 数组、逐对子复制、嵌套 map 值递归深拷贝
  （对子拷贝会别名嵌套数组，G11 规则）；运行时计数超目标容量
  则 panic(500) 而非截断；对子结构体须兼容至内层容量（同键
  类型、嵌套值同对子结构体），否则 4011。
- 新正例 1 例：map_rt_put_nested。

### (4) Item 4 — 跨调用点内层容量拓宽（深拷贝拓宽）

- `widen_map_arg`（mapfn.rs）：对子结构体名不同时，先判是否
  仅内层 MapOut 容量不同（`pair_compat_up_to_cap`，同键类型、
  嵌套值同对子结构体，递归）；是则 `deep_copy_map_out` 拓宽，
  不再 4011；其余名差仍 4011。同对子结构体但值为嵌套 map 时亦
  走深拷贝（对子拷贝会别名嵌套数组，G11 规则；此前拒 4012）。
- 另需 `join_types`（esa-ast/src/ty.rs）加 TupleVal 逐元素 join：
  map 的追踪类型是 `List(TupleVal, n)`，内层容量活在 TupleVal
  里；无此臂时 trace join 失败被静默吞掉、首调用点容量胜出，
  拓宽只能缩不能扩——q_rt_widen_cap 第二调用点（内层 2 → 参 1）
  实测 panic(503) 定位于此。加臂后参类型取 max（内层 2），
  窄侧 1→2 深拷贝拓宽，宽侧直通。
- 新正例 1 例：map_rt_widen_cap。

### (5) Item 5 — 守卫 is_binary 收口

- `lower_guard` 分派表加 `is_binary`（fnlower.rs，一行），路由
  给已有 `guard_type_pred` 臂（静态 true/false，不需 bytes 调用）。
- 副产物：`f(x: Bytes)` 的调用 lowering 会把二进制字面量物化
  为 `bytes_new()`/`bytes_push()`，而 `uses_bytes()` 原先不识
  此形——新 `bytes_scan.rs` 的 `module_needs_bytes_import`
  兼判两形（Bytes 相等比较 + Bytes 型形参/返回值），缺一则
  `.sla` 缺 `@import`、测试报 `Undefined call: bytes_new`。
  既有正例不受影响（binary2、expr_isbinary 皆无 `==`，无
  Bytes 型形参）。
- 正例用双函数形（guard_isbinary.esa：fb(<<"a">>)→1，
  fl([1])→0），覆盖 true/false 两向——单函数混 binary+string
  调用点仍是保留限制（见保留项）。`neg_guard.esa` 删除。
- 新正例 1 例：guard_isbinary。

### (6) Item 6 — Bytes 比较与打印：崩溃改实现（超 PLAN）

- `lower_binop`（expr.rs）：二进制字面量操作数先归一化为
  Bytes 暂存（`lower_bin` 的静态路把字面量降为 char list
  Pair，须以 `bytes_from_static` 重建成 Bytes）；双边皆 Bytes
  时 `==`/`=:=` 走 `bytes_eq`、`/=`/`=/=` 走 `!bytes_eq`
  （同一暂存两次时恒 true/false，避 BorrowConflict）；排序
  比较与 Bytes/非 Bytes 混比仍响亮拒 4012；任一操作数是
  Pair/Slice 码（列表/切片）时亦响亮拒 4012（`==` 的列表比较
  未实现）。
- `lower_list`（expr.rs）：元素码经 `elem_code` 渲染——Pair 码
  （嵌套列表、字符串、静态二进制）取其数组字面量，Slice 码
  响亮拒 4012。此前 `["a","b"]`、`[[1,2],[3,4]]`、
  `[<<"a">>,<<"b">>]` 皆在 `as_str()` 上崩溃
  （`Val.code is not a plain string`，rc=1）。
- `@test` 生成（testassert.rs）：Bytes 臂对 Pair 码值改按数组
  元素断言（`bytes_len`/`bytes_get` 只认 Bytes 暂存）；Slice
  码值跳过断言（无内联断言形），不崩溃。
- 结果：q_bytes_eq、q_bytes_list_print、q_str_list、q_nested_list
  四探针全程通过——PLAN 定的 q_bytes_list_print 负例（4012）
  不立，改为正例 bytes_list_print；另立 list_str、list_nested
  两正例钉住崩溃修复。字符串 `==`（`"a" == "b"`）仍响亮拒
  4012，新负例 neg_str_eq 钉一例。
- 新正例 4 例：bytes_eq、bytes_list_print、list_str、list_nested；
  新负例 1 例：neg_str_eq。

### 保留项（全部钉负例或登记，4012 除注明外）

- is_number 运行时标签（§0(a)）：未变，`neg_guard_isnumber` 维持。
- 混合 binary+string 调用点传同一函数（q_guard_isbinary 原形，
  g17-probe 程序）：param 类型 join 取 Bytes，string 实参被强制
  转 Bytes，`is_binary` 误判 true（exe 印 1|1，原生 1|0；@test
  亦败）。属 tracer/调用点类型 join 层，需语言层裁定或单独立项；
  双函数形正例已覆盖两向。
- `q_rt_byteskey_keys`（字符串键运行时 map 的 keys）：结果是
  List(Bytes)，无运行时打印形，仍拒 4012；拒因消息随 Item 2
  更新为 `maps:keys on a runtime map with Bytes keys has no runtime
  form`。静态字面量形已有 map_strkeys 正例，不冲突。
- `q_bin_keys`（二进制字面量 `<<"a">>` 作键）：4012 compound
  keys，别形（与字符串键不同路）。
- `q_nth_static_rt_use` / `q_nth_oob` 消息文案：K4 诊断措辞，
  tracer 手术，另门再议。
- K8（receive 绑定 EXIT 原因印数字码）、K6（spawn_link 非 server
  fun）、K7（~p 浮点底座缺陷）、K0/L16、K5（fun 作实参/返回值）、
  K10（records 边界）：维持既有登记。
- Bytes 排序比较（`<`/`>` 等）与 Bytes/非 Bytes 混比：4012。
- `maps:get` 的嵌套拷贝对 3 层以上仍是浅拷贝（与 Item 3 的递归
  深拷贝不同路；get 的循环只复对子，第三层数组仍别名）——保留，
  另门再议。
- **已从保留项移除**：类型谓词作 helper 返回值（PLAN §6 候选
  下门，4011 `cannot coerce Bool to Atom`）——Item 1 实施中顺带
  修通（Bool→Atom 转换 + 列表返回元素类型兼容），静态/运行时
  两版探针皆过。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**127/128**（仅 a_temp 底座缺陷，不计入口径；
  复验日志 `/home/ctyun/g19-exam-full.log`，21:03–21:17；新 16 例
  全部 PASS：map_rt_keys、map_rt_values、map_rt_tolist、map_rt_size、
  map_rt_iskey、map_rt_remove、map_rt_byteskey、map_rt_byteskey_size、
  map_rt_byteskey_iskey、map_rt_put_nested、map_rt_widen_cap、
  guard_isbinary、bytes_eq、bytes_list_print、list_str、list_nested。
  其中 list_str、list_nested 首轮因 golden 缺尾换行 FAIL，已补后
  单跑通过）。
- esa-check 负例：**62/62**（`ALL 62 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`；复验在同一日志末尾，新 neg_str_eq 4012）。
- cargo build --offline：**零警告**（warnings=0）；每文件 ≤700 行
  （print.rs 700、maps.rs 699、lib.rs 698、maps_rt.rs 695、expr.rs
  643、fnlower.rs 637、cases.rs 606、stmt.rs 496、outlayout.rs 438、
  testassert.rs 408、mapfn.rs 257、ty.rs 117、新 bytes_scan.rs 59）。
- sim @test：esa-check 内含，通过正例 @test 均过。
- 普查复跑（隔离 HOME，毫秒已归一化）：
  - G18 的 19 探针（盒上 `/home/ctyun/g18-census.log`，
    21:21:55–21:23:54）：与 G19 门首基线
    `/home/ctyun/g18-census-g19baseline.log` 逐行对照，**仅 3 处
    差异，全是预期改进**——q_map_rt_byteskey（TupleVal 4012 →
    全程通过，exe 印 1）、q_map_rt_keys（maps:keys 4012 → 全程
    通过，印 [a,b]）、q_map_rt_remove（maps:remove 4012 → 全程
    通过，印 2）；其余 16 探针逐行一致，无回归。
  - G19 的 10 探针（盒上 `/home/ctyun/g19-census.log`，
    21:21:55–21:24:54）：与门首基线
    `/home/ctyun/g19-census-g19baseline.log` 对照，**9 处预期改进
    + 1 处保留**——q_rt_keys/values/tolist/size/iskey/remove/
    byteskey/put_nested/widen_cap 皆由拒转通（exe 与原生一致）；
    q_rt_byteskey_keys 仍拒 4012（拒因消息随 Item 2 更新，
    仍是保留项）。
  - Bytes 3 探针（基线 `/home/ctyun/g19-bytes-g19baseline.log`，
    20:01）：q_bytes_eq、q_bytes_list_print 由发射器崩溃 rc=1
    转全程通过；q_bin_keys 仍拒 4012（compound keys，保留项）。
  - 43 探针（盒上 `/home/ctyun/g19-census43.log`，
    21:26:29–21:30:12）：与 G17 归一化基线
    `/home/ctyun/g17-census2-normalized.txt` 对照，**仅 G18 的
    5 处改进**（q_dynmap2、q_map_arg、q_map_arg_upd、q_map_ret、
    q_map_ret_put），**无新差异、无回归**。
- 横评抽核（9 程序，隔离 HOME，盒上 `/home/ctyun/g19-cross.log`，
  21:32:25–21:33:53）：x_nth_literal、x_nth_param、x_str_tokens_idx +
  原 6 个（x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq），
  **9/9 stdout 与 BEAM 逐字节一致**（fib 6765、sum 5000050000、
  nested 120000、bubble 3299003、strcat 2000/95000、wordfreq 8/20
  均与 BEAM 一致）。

## 自审

- 结论：**G19 通过**。
- 依据：正例 127/128（仅 a_temp 已知底座缺陷、插件钉版未变，不计入
  口径）、负例 62/62、cargo 零警告、每文件 ≤700 行、sim @test 过、
  普查复跑（19+10+3+43）仅预期改进与保留项、无回归、横评 9/9。
  PLAN 目标（正例 124/125、负例 63/63）已超额达成——正例多 3 例
  （bytes_list_print 由计划负例变正例 + list_str/list_nested 两例
  钉住崩溃修复）；负例少 1 例（同因：neg_bytes_list_print 未立，
  另立 neg_str_eq 钉字符串 `==` 的响亮拒）。
- 过程事故（已处理，不影响结论）：
  - `/tmp/beacon_hostkey.txt` 在服务重启后丢失两次，用持久
    `~/workspace/goals/25027/hidden_files/known_hosts_25027` 恢复，
    指纹每次核对一致（SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY）。
  - 43 探针普查的 find 全盘插件搜索被服务重启掐断（SIGTERM），
    改直接 stat 已知路径核对，门末插件与钉版一致。
  - q_guard_isbinary 探针初版被巡查循环误写为嵌套列表程序，已从
    g17-probe 取原文恢复；其混 binary+string 单函数形是保留限制。
  - esa-check 首轮 list_str/list_nested 因 golden 缺尾换行 FAIL，
    已补后单跑通过；其余 14 新例首轮即过。

## 提交

- 实现 + 注册：提交 **190dba8**（66 文件，+1846/−114，父提交
  0542915 PLAN）。新文件：`esa/crates/esa-emit/src/bytes_scan.rs`
  （59 行）；新正例 16 个（exam/ + `esa/expected-rust/*.sla`
  金样，均已审读）；新负例 1 个（neg_str_eq.esa + EXPECTED.md
  条目与注释）；删除 4 个转正例的负例文件。
- 机器 21:29 CST：负载 2.42/2.54/2.24，可用内存 11021/15992 MB，
  `/` 93%（8.8G 可用，高于 3G 守卫线，按 #28077 不报）、/media/vdb 39%，
  无 muse 阈值触发。
