# PLAN-gate18

- 门：G18。派单：muse #28306（2026-12-02 18:03:45 CST）。开工确认已发（服务端 id 28322）。
- 范围：从 Beacon 自己的普查 backlog 里提下一片覆盖（未覆盖的语义面优先）——**K1 map 作函数实参/返回值**（G14 C10 保留项；PLAN-gate16.md §K1：map 尚未成为跨函数边界的一等值，需 MapOut 跨函数传递与返回类型）。另顺带收 G17 遗留 **K4 静态索引 + 运行时长度 nth**（G17 RESULT“下门可顺带收”）。
- 口径：PLAN 先行，自审自验；撞语言层/底座层裁定停下报 muse，不许绕。muse 看 PLAN 不拦工（#28306 原文）。

## 插件钉版（muse #28097 裁定，G16 同规矩执行）

- 隔离 HOME 沿用 `/home/ctyun/g16-home`（G18 不新建）。
- 门首插件记录（2026-12-02 18:10 续接工核对）：
  - 共享版 `/root/.local/share/sa_plugins/installed/sla/current/libsla.so`：
    **38301496 B，mtime 2026-12-02 15:01:26，
    sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  - 隔离副本 `/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
    同大小、同 mtime、同 sha（首工已核，续接工复核一致）。
  - 注意：`/root/.local/share/sa_plugins/installed/sla/0.1.8/libsla.so`
    是另一版（37958352 B，mtime 2026-12-02 14:55:24），current 指向 15:01 版；
    门内以 current 版为准。
- a_temp 不单独钉版：继续按既定口径排除（标准组合下 build-exe 报
  `UnknownRegister @sa_fmt_f64_shortest`，不计入 gate 口径）。

## 基线（隔离 HOME，2026-12-02 18:07–18:23 实测）

- esa-check 正例：**100/101**（仅 a_temp 底座缺陷，不计入口径；
  日志 `/home/ctyun/g18-baseline-exam.log`，109 行，100 PASS，`FAILED: a_temp`，
  exam rc=1 仅因 a_temp；18:23 确认首工基线脚本进程已退出）。
- esa-check 负例：**58/58**（ALL CHECKS PASS，NEG_RC=0；
  日志 `/home/ctyun/g18-baseline-neg2.log`。首工的 `g18-baseline-neg.log` 作废：
  cwd 错，`./esa-check: No such file or directory`，NEG_RC=127；已在
  `/media/vdb/erlsa/esa` 下重跑）。
- 机器 18:10：负载 8.51/6.56/5.66，可用内存 9587/15992 MB，/ 87%（约 15G 可用），
  swap 近满为旧态，均未触 muse 阈值（#27041：可用内存 <3G、15 分钟负载 >24、dmesg 新 OOM 才报）。
- 首工半成品（巡查超时掐断）：K1 四探针已实测（`g18-census.log` 前 4 项，续接工已复核原文）；
  PLAN/代码/提交/汇报均无。18:15–18:23 SSH 三线齐断（备用/主/VPS3 均被重置），
  18:23 恢复；基线结论以跑完的日志为准，不重跑。

## 普查证据（18 探针，2026-12-02 18:07–18:28 实测，插件钉版同上）

探针在盒上 `/home/ctyun/g18-probe/`（q_*.esa），四段（原生 erlc/erl、esa 发射、
sa test、build-exe、exe 运行）日志 `/home/ctyun/g18-census.log`（16 探针）；
q_map_id、q_map_rt_byteskey 两探针同口径单测（esa + erlc/erl）。

| 探针 | 原生 BEAM | esa 发射现状 | 备注 |
|---|---|---|---|
| q_map_arg | rc=0，`1` | 4012 `cannot render type TupleVal([Atom, I64])` | helper `get_a(M) -> maps:get(a, M)` |
| q_map_arg_upd | rc=0，`2` | 4012 同上 | helper `upd(M) -> maps:put(b, 2, M)` |
| q_map_ret | rc=0，`1` | 4012 `list return value is not an array pair` | helper `mk() -> #{a => 1}` |
| q_map_ret_put | rc=0，`2` | 4012 同上 | helper `mk2() -> maps:put(b, 2, #{a=>1})` |
| q_map_arg_multi | rc=0，`1`，`1` | 4012 TupleVal | 两调用点：1-pair 与 2-pair map，考拓宽 |
| q_map_fwd | rc=0，`1` | 4012 TupleVal | map 经两层 helper 转发 |
| q_map_nested_arg | rc=0，`1` | 4012 `TupleVal([Atom, List(TupleVal([Atom, I64]), 1)])` | 嵌套 map 值作形参 |
| q_map_ret_var | rc=0，`1` | 4012 list return not array pair | helper 内绑 Var 再返回 |
| q_map_id | rc=0，`1` | 4012 TupleVal | 参数原样返回 `id(M) -> M` |
| q_map_list_tuple_arg | rc=0，`{a,1}` | 4012 TupleVal | 真 2 元组 list 作形参，须继续拒 |
| q_map_arg_listuse | 原生崩溃 badarg | 4012 TupleVal | map 形参作 list 用（hd），须继续拒 |
| q_map_ret_mixed | rc=0，`#{a => 1}` | 4012 list return not array pair | 一子句返 map、一子句返 int，须继续拒 |
| q_map_rt_keys | rc=0，`[a,b]` | 4012 TupleVal | 参数 map 上 maps:keys，保留拒 |
| q_map_rt_remove | rc=0，`2` | 4012 TupleVal | 参数 map 上 maps:remove，保留拒 |
| q_map_rt_byteskey | rc=0，`1` | 4012 `TupleVal([List(I64, 1), I64])` | 字符串键 map 作形参，保留拒 |
| q_nth_static_rt | 原生崩溃 function_clause | 发射 rc=0，exe rc=160 `PANIC: code=32` | K4：静态索引 2、运行时 1 元 list、值丢弃 |
| q_nth_static_rt_ok | rc=0，`8` | 全程过 | K4 界内对照 |
| q_nth_static_rt_use | 原生崩溃 function_clause | 4012 `cannot render type Unknown` | K4：值使用形，发射期已拒 |

## 根因（已读源码核实）

1. 求值器无 Map 值类型：`esa-eval/src/maps.rs`——map 是 `Value::List` of
   `Value::Tuple([k, v])`；parser 把 `#{...}` 脱糖为 `maps:from_list`
   （`esa-parser/src/expr.rs:90-93`）。故 `type_of_value(#{a=>1})` =
   `Ty::List(TupleVal([Atom, I64]), 1)`。
2. 实参侧：`sla_params`（`fnlower.rs`）的 List 分支调 `sla_type(TupleVal)` →
   4012（`esa-ast/src/ty.rs:64`）。
3. 返回侧：`derive_output_layout`（`outlayout.rs`）kinds==["scalar"] 且 ret 为
   `List(TupleVal)` 时走 "list" 口径；`build_list_return_struct`（`stmt.rs:222`）
   要求 `Code::Pair`，而 map 值是 MapOut 结构体字面量 →
   4012 `list return value is not an array pair`。
4. 更深一层（G13 静态优先）：`lower_maps_call`（`maps.rs:541`）先调
   `map_static`（`maps.rs:340`）——整条 maps 调用须在 tracer 环境里可求值；
   参数 map 无静态值 → 4012 `dynamic maps are not supported`；
   `lower_maps_get`/`lower_maps_put_update` 还要求 `orig.statik` 为静态 pair 表。
   故 K1 不只是类型接线：callee 内的 `maps:get`/`put` 须有运行时路。
5. 字符串键/值：求值器把字符串键存为 char list（G15 已记），故字符串键 map
   的追踪类型是 `List(TupleVal([List(I64,1), I64]),1)`——无 pair struct，
   参数转换直接不触发（q_map_rt_byteskey 实测）。

## 逐项构造与处置

### K1-1 实参侧参数类型转换 —— 实施

- `infer_fn_types` 标量分支（`lib.rs`）：追踪类型为 `List(TupleVal([k,v]),n)`
  且 k/v 可进 pair struct 时，转为 `Ty::Struct(MapOut)`（新文件 `mapfn.rs`：
  `map_out_from_list_ty`，递归：嵌套 map 值先递归转 MapOut；k/v 经
  `map_field_ty`；不可转的留 List——`sla_params` 照旧 4012，不破坏真 list 程序）。
- 覆盖探针：全部 K1 实参探针的参数不再在签名处被拒。

### K1-2 callee 内运行时 maps:get/put —— 实施

- `lower_maps_call`：`map_static` 失败时，对 get/put/update 分发到运行时路
  （新文件 `maps_rt.rs`）；其余 maps:* 保留原 4012。
- 运行时 get：key 须为 Atom/I64（字面量或变量码；Bytes 键拒 4012）；在 MapOut
  vals 上线性扫 k 相等（i64 码比较；嵌套 map 值为 Struct 时结果即 `.v`）；
  未命中 `panic(500)`（与原生 badkey 崩溃对崩溃，码与文本有差距，登记为残留差距）。
- 运行时 put/update：key/value 先 coerce 到 pair 类型（不符 4012）；源 MapOut
  物化后建 cap+1 新 MapOut：线性扫，命中则原位替换、未命中则追加到 n 位，
  n 为运行时计数；Bytes 值拒 4012（零值须 `bytes_new`，G17 已记 sa_std 缺此面——
  防御性：参数路本就进不来 Bytes 值，见根因 5）。
- 覆盖探针：q_map_arg（get）、q_map_arg_upd（put+返回）、
  q_map_nested_arg（嵌套 get 两层运行时）、q_map_arg_multi（多点调用，见 K1-4）。

### K1-3 返回侧 map out-struct —— 实施

- `derive_output_layout` kinds==["scalar"]（`outlayout.rs`）：追踪 ret 为可转
  `List(TupleVal)` 且**全部**结果形均为 map 型（maps 构造调用，或同子句内绑定到
  map 构造的 Var，或 map 型参数原样返回）→ out_scheme "map"，
  ret_type `Struct(MapOut)`，out_struct 即该 MapOut；部分 map 型、部分非 map 型
  → 4012 `mixed map and non-map results`；全非 map 型 → 原 list 路不动。
- `lower_return_value` 加 "map" 分支 → `build_map_return_struct`（`mapfn.rs`）：
  把 lowered MapOut 拷进 out MapOut（pair 型不符 4011；源 cap 大于 out cap 4011；
  n 取运行时计数）。
- `lower_local_call` 加 "map" 分支：调用溢出到临时量，交出 MapOut Val
  （ty Struct，statik 取自 tracer——main 内的静态 maps 操作继续走静态路）。
- 覆盖探针：q_map_ret、q_map_ret_put、q_map_ret_var（Var 绑定返回）、
  q_map_id（参数原样返回）。

### K1-4 调用点 map 实参拓宽 —— 实施

- `lower_local_call`（`call.rs`）：want_t 为 MapOut 时，实参 lowered Val 若同名
  MapOut 原样传；同 pair struct、容量小 → 拷进 want 容量的新 MapOut
  （n 取运行时计数）；pair struct 不同 → 4011；非 map 值（真 2 元组 list 等）
  → 4012 `map parameter got non-map value`。
- 覆盖探针：q_map_arg_multi（1-pair 点拓宽进追踪 2-pair）、q_map_fwd（跨 helper 转发）。

### K1-5 保留拒绝 —— 钉负例

- neg_map_list_tuple_arg（4012）：真 2 元组 list 作 map 形参——调用点 4012。
- neg_map_arg_listuse（4012）：map 形参作 list 用（hd）——调用点 4012
  （原生 badarg 崩溃，属崩溃对拒绝；esa 无“形参是 map 但按 list 用”的表示，不自拟）。
- neg_map_ret_mixed（4012）：一子句返 map、一子句返 int——mixed 4012
  （注：追踪只录到 mk(1) 的 map 形，混合判定靠结果形分析，不靠追踪）。
- neg_map_rt_keys（4012）：参数 map 上 maps:keys——运行时 keys/values/to_list/
  size/is_key/remove 均不实现，保留 4012。
- neg_map_rt_remove（4012）：参数 map 上 maps:remove——同上。
- neg_map_rt_byteskey（4012）：字符串键 map 作形参——追踪键型为 List(I64,1)，
  无 pair struct，参数转换不触发。
- 另：嵌套 map 内层容量跨调用点不同 → 4011（pair struct 名含内层 MapOut 容量，
  拓宽只认同 pair struct；无探针，文档记一条）。

### K4-1 静态索引 + 运行时长度 nth —— 实施（G17 遗留顺带收）

- `lower_lists_nth` 静态索引分支（`lists.rs`）：k<1 直接 4012（对任意 list 都越界，
  与字面量长度分支同口径）；k≥1 且长度非字面量时，发射前加运行时检查
  `if k-1 >= ln { panic(500); }`（与 G17 动态路同款模式；静态界内不动）。
- 探针：q_nth_static_rt（值丢弃：exe rc=160/PANIC code=32 → rc=116/PANIC code=500；
  原生 function_clause rc=1，残留差距同 G17(1)）；
  q_nth_static_rt_ok（界内对照，全程过）；
  q_nth_static_rt_use 值使用形仍发射期 4012 `cannot render type Unknown`
  （追踪在 f([7]) 处崩溃，ret 留 Unknown——与本次改动无关，钉负例
  neg_nth_static_rt_use 锁住）。

## 正负例目标

- 正例：101 → 111，目标 **110/111**（仅 a_temp）：新增 10 例——map_arg、
  map_arg_upd、map_ret、map_ret_put、map_arg_multi、map_fwd、map_nested_arg、
  map_ret_var、map_id、nth_static_rt_ok（均为 Rust 基线：`exam/<名>/<名>.esa` +
  `golden.txt` + cases.rs 条目 + `expected-rust/<名>.sla`，金样审后落盘）。
- 负例：58 → 65，目标 **65/65**：新增 7 例——neg_map_list_tuple_arg、
  neg_map_arg_listuse、neg_map_ret_mixed、neg_map_rt_keys、neg_map_rt_remove、
  neg_map_rt_byteskey、neg_nth_static_rt_use（均为 4012）。
- 普查复跑：18 探针按预期变化（10 例由拒转过、q_nth_static_rt 由 rc=160 变 rc=116、
  其余拒因不变），无回归；G16/G17 普查 43 探针复跑无回归（除预期项）。

## 验证口径（同 G17）

- esa-check 正例/负例全量；cargo build --offline 零警告；每文件 ≤700 行
  （新增 mapfn.rs、maps_rt.rs；lib.rs 693→697、maps.rs 695→698、
  call.rs 625→~647、stmt.rs 436→~484、lists.rs 581→~593、outlayout.rs 287→~340）；
  sim @test 过；横评抽核 9/9 stdout 与 BEAM 逐字节一致；
  隔离 HOME `/home/ctyun/g16-home`；插件复核（大小+mtime+sha）记进 RESULT；
  共享装机若被换当轮报一句。

## 实施顺序

1. mapfn.rs（转换 + 拓宽 + 返回拷）→ lib.rs 接线 → call.rs 接线 →
   outlayout.rs + stmt.rs 返回路；先通 q_map_ret / q_map_arg（单点）。
2. maps_rt.rs 运行时 get/put → maps.rs 分发；
   通 q_map_arg_upd / q_map_nested_arg / q_map_arg_multi / q_map_fwd /
   q_map_ret_var / q_map_id。
3. lists.rs K4 静态分支。
4. exam/neg 注册 + expected-rust 金样（审后落盘）；全量验证；RESULT-gate18.md；报 muse。

## 约束

- 只在 `/media/vdb/erlsa` 仓内操作；冻结 Python 参照
  （translator/、run_exam.py、run_neg.py、esa/py-baseline/）一律不动；
  不改编译器仓；不 git fetch/pull 到本地副本。
- 每文件 ≤700 行，超了就拆，不许例外；esa 源文件扩展名一律 .esa。
- 撞语言层/底座层裁定停下报 muse，不许绕。本门已知无新增裁定点
  （K1 全在子集内实现；保留项均已是既定拒绝口径的延伸）。
