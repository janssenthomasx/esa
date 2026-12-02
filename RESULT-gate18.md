# RESULT-gate18

- 门：G18。派单：muse #28306（2026-12-02 18:03:45 CST）。
- PLAN：`/media/vdb/erlsa/PLAN-gate18.md`，提交 e5bf00e。
- 总判：**G18 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  与共享 /root 版同大小、同 sha（门首 18:10 与门末 19:34 两次核对一致，
  门内未被换过）。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 基线（隔离 HOME，门首）

- esa-check 正例：100/101（仅 a_temp 底座缺陷，不计入口径）。
- esa-check 负例：58/58。
- 基线日志：盒上 `/home/ctyun/g18-baseline-exam.log`、
  `/home/ctyun/g18-baseline-neg2.log`（首工的 neg 日志因 cwd 错误为空，
  已重跑）。

## 实施内容

### (1) K1 map 作函数实参/返回值 —— 实现

根因（已验）：求值器无 Map 值类型（`esa-eval/src/maps.rs`：map 是
`Value::List` 的 `Value::Tuple([k, v])` 对子列表，解析器把 `#{K=>V}`
脱糖为 `maps:from_list`）。于是 `type_of_value(#{a=>1})` =
`Ty::List(TupleVal([Atom, I64]), 1)`，实参侧 `sla_params` 的 List 分支
调 `sla_type(TupleVal)` → 4012；返回侧 `derive_output_layout` 判 list
形，`build_list_return_struct` 要 `Code::Pair` 而 map 值是 MapOut
结构体字面量 → 4012。更深一层：`lower_maps_call` 先走 `map_static`，
整条 maps 调用须在 tracer 环境里静态求值，参数 map 无静态值 →
4012 "dynamic maps are not supported"。

五件实现（`esa/crates/esa-emit/src/`）：

- **参数转换**（新 `mapfn.rs`，`map_out_from_list_ty`，递归）：可追踪的
  `List(TupleVal([k,v]),n)` → `Ty::Struct(MapOut)`，键/值须为 map 字段
  兼容型（嵌套 map 值递归转换）；不可转换的仍留 List，下游照旧拒
  4012。接在 `infer_fn_types` 的标量分支（`lib.rs`）。
- **运行时 maps:get/put**（新 `maps_rt.rs`）：`lower_maps_call` 拦截
  map_static 失败的 get/put/update，分派运行时路径（其余 maps:* 仍
  原样 4012）。get：键限 Atom/I64，MapOut vals 线性搜索（ridx=-1
  哨兵），缺键 panic(500)（与原生 badkey 崩溃对崩溃）；标量结果直读，
  嵌套 map 结果深拷贝进新 MapOut（G11 规则：不别名数组）；get/3 缺键
  返回默认值（已 lowering、按 vty 强制）。put/update：键/值按对子类型
  强制；源物化后建 cap+1 的新 MapOut（零填对子数组、拷贝循环：命中键
  原位替换、否则追加在 n 处；n 为运行时计数）；对子顺序为源顺序加未
  排序尾（静态消费者用 tracer 静态值，不依赖运行时顺序）；嵌套 map
  值拒 4012（对子拷贝会别名嵌套数组，本门不做深拷贝）；Bytes 值拒
  4012（零值需 bytes_new，G17 sa_std 结论——防御性，参数本就带不进
  Bytes 值）。
- **map 返回**（`outlayout.rs` "map" 方案 + `stmt.rs`
  `build_map_return_struct`（在 mapfn.rs 内）+ `call.rs` 溢出）：
  kinds==["scalar"] 且可追踪返回可转换、且全部结果形均为 map 型
  （maps 构造调用，或同子句内绑定到 map 值的 Var——取最后一次绑定，
  链深至 4，或 map 参数）→ out_scheme "map"，ret_type Struct(MapOut)。
  部分 map 型、部分非 map 型 → 4012 "mixed map and non-map results"。
  build_map_return_struct 把已 lowering 的 MapOut 拷进 out MapOut
  （对子类型不匹配 → 4011；运行时计数超长 → 运行时 panic(500)，
  list 版静态拒绝的 map 类比——计数是运行时量，检查只能是运行时）。
  调用点把调用溢出到临时量再交出 MapOut Val（ty Struct，statik 来自
  tracer——main 的静态 map 操作继续走静态路）。
- **调用点拓宽**（`call.rs` + `mapfn.rs` `widen_map_arg`）：want_t 为
  MapOut 时，同名 MapOut 原样通过（移动，不拷贝）；同对子结构体、
  不同容量 → 拓宽进 wanted 容量的新 MapOut（n = 运行时计数，运行时
  `if src.n > want_cap { panic }` 守卫——容量是静态量、计数是运行时量）；
  不同对子结构体 → 4011；非 map 值（真正的 2 元组列表）→ 4012
  "map parameter got non-map value"。嵌套 map 值的拓宽拒 4012（对子
  拷贝会别名嵌套数组）。
- **调用结果静态缺口**（测试中发现）：`lower_local_call` 用空环境算
  调用静态值（`self.ev.ev(&call_node, &mut Env::new()).ok()`），于是
  map 返回调用的 Val statik=None，即使值静态可知。修法（`maps_ops.rs`）：
  `lower_maps_get`——orig.statik 为 None 但 orig 是 MapOut 时，标量
  结果直接渲染 `sv`（静态已知的答案），嵌套 map 结果走运行时 get；
  `lower_maps_put_update`——同情形走运行时 put。`lower_maps_get`
  签名加 `default_node: Option<&Node>`（get/2 传 None，get/3 传
  Some(&args[2])）；`lower_maps_runtime_get`/`lower_maps_runtime_put`
  改 `pub(crate)`（maps_ops.rs 调用）。

零值辅助（`mapfn.rs` `zero_map_value` / `zero_map_pair`）：标量作字面量；
嵌套 MapOut 作其零结构体（空 vals、n: 0）；Bytes → 4012。注意
`lit.rs` 的 `zero_expr` 对含结构体类型是坏的（结构体元素渲染为 "0"），
MapOut 值不要用它。

- 效果（四段实测，盒上 `/home/ctyun/g18-census.log`，2026-12-02
  18:47:32–18:49:06，隔离 HOME，插件 38301496 B sha 83f37a7e…，19 探针）：
  - 11 个全程通过（发射 + sa test + build-exe + exe，stdout 与 BEAM
    逐字节一致）：q_map_arg（1）、q_map_arg_upd（2）、q_map_arg_multi
    （1/1）、q_map_fwd（1）、q_map_id（1）、q_map_nested_arg（1）、
    q_map_ret（1）、q_map_ret_put（2）、q_map_ret_var（1）、
    q_map_ret_nested（1，嵌套 map 返回，无 double free——浅拷贝对子
    在实测中成立）、q_nth_static_rt_ok（8）。
  - 7 个保留响亮拒 4012（见下节负例）：q_map_arg_listuse、q_map_list_tuple_arg、
    q_map_ret_mixed、q_map_rt_byteskey、q_map_rt_keys、q_map_rt_remove、
    q_nth_static_rt_use。
  - q_nth_static_rt：exe 由 rc=160 `PANIC: code=32` 变为 rc=116
    `PANIC: code=500`（K4，见下）。

### (2) K4 静态索引 nth 接运行时长度列表 —— 实现

`esa/crates/esa-emit/src/lists.rs`：`lower_lists_nth` 静态索引分支加
检查（G17 动态索引分支同款）：k<1 → 4012（对任何列表都越界）；k≥1 且
长度非字面量 → 运行时检查 `if k-1 >= ln { panic(500); }` 再访问；
静态界内分支不动。效果：q_nth_static_rt exe rc=160/code=32 →
rc=116/PANIC code=500；q_nth_static_rt_ok 全程通过（8）；
q_nth_static_rt_use 仍发射期 4012 "cannot render type Unknown"
（trace 在 f([7]) 求值时崩溃，返回类型留 Unknown——值使用形到不了
运行时检查）。

### 保留项（全部钉负例，4012）

- 真正的 2 元组列表作 map 参数 → 4012（neg_map_list_tuple_arg，
  "map parameter got non-map value"）。
- map 参数当列表用（hd）→ 4012（neg_map_arg_listuse，"cannot render
  type Unknown"；原生 badarg 崩溃——崩溃对拒绝）。
- 混合 map/非 map 返回 → 4012（neg_map_ret_mixed，"mixed map and
  non-map results"）。
- maps:keys/values/to_list/size/is_key/remove 作用于运行时（参数）
  map → 4012（neg_map_rt_keys、neg_map_rt_remove，G18 只给 get/put
  做了运行时路）。
- 字符串键 map 作参数 → 4012（neg_map_rt_byteskey，
  "cannot render type TupleVal([List(I64, 1), I64])"；求值器把字符串键
  存为 char list，可追踪键类型是列表、无对子结构体，参数永不转换）。
- 运行时 put / 拓宽中的嵌套 map 值 → 4012（无深拷贝，本门不做）。
- 嵌套 map 内层容量跨调用点不同 → 4011（对子结构体名内嵌内层
  MapOut 容量；拓宽只接受同名对子结构体）。
- 静态索引 nth 值使用形越界 → 4012（neg_nth_static_rt_use，"cannot
  render type Unknown"）。

残留差距（登记）：运行时 get 缺键 panic(500) 对原生 badkey（崩溃对
崩溃，码与文本不同）；q_nth_static_rt exe rc=116 对原生 rc=1，无
function_clause 文本（与 G17(1) 同款底座依赖）。

## 验证（实现后，隔离 HOME）

- esa-check 正例：**111/112**（仅 a_temp 底座缺陷，不计入口径；
  复验日志 `/home/ctyun/g18-verify-exam2.log`，19:12–19:19；
  新 11 例全部 PASS：map_arg、map_arg_upd、map_ret、map_ret_put、
  map_arg_multi、map_fwd、map_nested_arg、map_ret_var、map_id、
  map_ret_nested、nth_static_rt_ok）。
- esa-check 负例：**65/65**（`ALL 65 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`；复验日志 `/home/ctyun/g18-verify-neg.log`，19:20，
  NEG_RC=0；新 7 例全部 4012）。
- cargo build --offline：**零警告**（warnings=0）；每文件 ≤700 行
  （maps.rs 699、lib.rs 697、call.rs 652、maps_ops.rs 507、
  mapfn.rs 247、maps_rt.rs 296；最长 print.rs 699 不变）。
- sim @test：esa-check 内含，通过正例 @test 均过。
- 普查复跑（G16 43 探针，新二进制，隔离 HOME，盒上
  `/home/ctyun/g18-census-rerun.log`，19:22:22–19:26:07）：与 G17 普查
  `/home/ctyun/g17-census2.log` 逐探针对照（EMIT/SLA-TEST/BUILD-EXE/EXE
  行，毫秒已归一化），**仅 5 处差异，全是预期改进**——q_dynmap2
  （maps:put 4012 → 全程通过，exe 印 2）、q_map_arg（TupleVal 4012 →
  全程通过，印 1）、q_map_arg_upd（TupleVal 4012 → 全程通过，印 2）、
  q_map_ret（list-return 4012 → 全程通过，印 1）、q_map_ret_put
  （list-return 4012 → 全程通过，印 2）；其余 38 探针逐行一致，无回归。
- 横评抽核（9 程序，隔离 HOME，盒上 `/home/ctyun/g18-cross.log`，
  19:31:58–19:33:28）：x_nth_literal、x_nth_param、x_str_tokens_idx +
  原 6 个（x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq），
  **9/9 stdout 与 BEAM 逐字节一致**（fib 6765、sum 5000050000、
  nested 120000、bubble 3299003、strcat 2000/95000、wordfreq 8/20
  均与 BEAM 一致）。

## 自审

- 结论：**G18 通过**。
- 依据：正例 111/112（仅 a_temp 已知底座缺陷、插件钉版未变，不计入
  口径）、负例 65/65、cargo 零警告、每文件 ≤700 行、sim @test 过、
  普查复跑 5 处改进无回归、横评 9/9。PLAN 目标（正例 110/111、负例
  65/65）已超额达成——q_map_ret_nested 实测通过后补注册为第 11 个
  正例，总目标变为 111/112。
- 过程事故（已处理，不影响结论）：
  - maps_rt.rs 传盒时 tar 管道截断 + 盒上 sed 补 `pub(crate)` 漏了
    `(`，致两次编译失败；已在盒上逐行修复，9 个改动源文件与本地
    逐字节比对一致（diff 全 MATCH）后重编通过。
  - exam 首轮只跑 101 例（100 PASS + a_temp），因 cases.rs 改动后
    esa-check 未重编；已重编、清掉遗留旧进程后重跑，得 111/112。
  - 横评首轮 9/9 build-exe 失败，因抽脚本时切掉了头部的
    `SA_PLUGIN_DEV=1` export；已补齐重跑，得 9/9。
  - g18-cross.sh 含 census 再生段，误把 G17 基线日志
    `/home/ctyun/g17-census2.log` 部分覆写；G18 复跑结论已在覆写前
    完成比对并记录，G17 基线归一化副本已保存为
    `/home/ctyun/g17-census2-normalized.txt`（毫秒已归一化）。

## 提交

- 实现 + 注册：提交 **b5d79dd**（51 文件，+1592/−6，父提交 e5bf00e
  PLAN）。新文件：`esa/crates/esa-emit/src/mapfn.rs`（247 行）、
  `esa/crates/esa-emit/src/maps_rt.rs`（296 行）；新正例 11 个
  （exam/ + `esa/expected-rust/*.sla` 金样，均已审读）；新负例 7 个
  （neg/ + EXPECTED.md 条目与注释）。
- 机器 19:34 CST：负载 2.39/2.53/3.06，可用内存 11052/15992 MB，
  `/` 91%（12G 可用，高于 3G 守卫线，按 #28077 不报）、/media/vdb 39%，
  无 muse 阈值触发。
