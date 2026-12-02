# PLAN-gate16

- 门：G16。派单：muse #28097（2026-12-02 15:30:33 CST）。
- 范围：G15 RESULT 的保留项（K0–K10），逐个处置；不另开新簇。
- 口径：PLAN 先行，自审自验；撞语言层/底座层裁定停下报 muse，不许绕。
- 接受确认已发（服务端 id 28100），不重发。

## 插件钉版（muse #28097 裁定执行）

- 自 G16 起，esa 各门改用隔离 HOME 安装插件，门内不受他人换共享版影响。
- 隔离 HOME：`/home/ctyun/g16-home`，内含
  `/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/`，
  由 2026-12-02 15:01:26 的共享版复制而来。
- 门首插件记录：`/root/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  隔离副本 sha256 与之一致。
- 隔离对照（已验）：空 HOME 下 `sa sla test` 报
  `error[SA-CLI-013]: unknown command`（插件未加载）；
  隔离 HOME 下 `sa sla test` 正常返回 `test result: ok`。
  证明 sa 用的是隔离 HOME 的插件。
- a_temp 不单独钉版：14:55 版偶然带 `sa_fmt_f64_shortest` 声明属已知底座缺陷的
  窗口形态；a_temp 继续按既定口径排除（标准组合下 build-exe 报
  `UnknownRegister @sa_fmt_f64_shortest`，不计入 gate 口径）。
- 通报规则：任何一线往共享 /root 装插件，当轮须在中继里通报（已装、大小）；
  无通报即无安装，事后对账。

## 基线（隔离 HOME，2026-12-02 15:49–16:06 实测）

- esa-check 正例：**98/99**（仅 a_temp 底座缺陷，不计入口径；唯一 FAIL 行为
  build-exe `UnknownRegister @sa_fmt_f64_shortest`，与 G15 一致）。
- esa-check 负例：**57/57**（ALL CHECKS PASS，neg rc=0）。
- cargo build --offline：Finished dev（缓存），零警告（tail 未见警告；实现后
  全量重编复核）；最长文件 print.rs 699 行，其余均 ≤700 行。
- 基线日志：盒上 `/home/ctyun/g16-baseline-exam.log`、
  `/home/ctyun/g16-baseline-neg.log`、`/home/ctyun/g16-baseline-build.log`。
  15:38/15:47/15:51 三拨并行运行器曾互相覆盖同一批日志文件（杂散 esa-check
  子进程存活所致），已全部停掉；15:55 单例（pid 927325）重跑中，
  其 exam 已复核 98/99 与上轮一致，neg/build/census 复核进行中。
  教训：启动前先查 ps，杀运行器须连同其 esa-check 子进程一起停。

## 普查（39 探针，四段实测）

- 探针集：盒上 `/home/ctyun/g16-probe/`，36 个 G15 保留探针 + 3 个 G16 新探针
  （q_guard_isnumber、q_expr_isbinary、q_nth_oob）；运行器
  `/home/ctyun/g16-probe/census16.sh`，日志 `/home/ctyun/g16-census.log`。
- 每探针四段：esa 发射、sa sla test、build-exe、exe 运行，逐个对原生
  erlc/BEAM。普查结果（2026-12-02 15:49:28–15:53:28，隔离 HOME，
  插件 38301496 B sha 83f37a7e…）：**14 全程通过、19 响亮拒绝（拒因与 G15
  PLAN 一致）、1 底座缺陷、2 保留偏差、3 个 G16 目标**。15:55 单例复核进行中。
- K4 补充实验（不在 39 探针内，见 K4 节）：q_nth_oob_rt、q_nth_oob_big、
  q_nth_oob_stmt。

| 探针 | 簇 | 普查结果 |
|---|---|---|
| q_atom_literal_print | 对照 | 全程通过（EXE boom = BEAM） |
| q_dynmap2 | K2 | 拒 4012（动态 map） |
| q_expr_isbinary | K9 新 | 拒 4012 type test outside guard（BEAM true/false）——G16 目标 |
| q_fmt_float | K7 | 发射+test 过，build-exe 败 UnknownRegister @sa_fmt_f64_shortest（底座缺陷） |
| q_fun_arg | K5 | 拒 4011 no type for apply1/2 param 0 |
| q_fun_named_arg | K5 | 拒 4011 同上 |
| q_fun_ret | K5 | 拒 4012 cannot render type Unknown |
| q_funlit_isfunc | K9 已清（G15） | 全程通过（true） |
| q_guard_isnumber | K9 新 | 拒 4003 guard call is_number not supported（BEAM 1/1/0）——G16 目标 |
| q_l16_long | K0 | 全程通过（main-done；偏差维持） |
| q_l16_pending | K0 | 全程通过（EXE main-done，原生 main-done/timeout；偏差维持） |
| q_map_arg | K1 | 拒 4012 TupleVal |
| q_map_arg_upd | K1 | 拒 4012 TupleVal |
| q_map_compkey | K2 | 拒 4012 tuple literal without a target struct |
| q_map_floatkey | K2 | 拒 4012 float map keys not supported |
| q_map_intkeys | K2 已清（G15） | 全程通过（[1,2]） |
| q_map_listval | K2 消息 | 拒 4012 non-printable string as map key/value——消息文不对题，G16 目标 |
| q_map_mixed2 | K2 | 拒 4012 mixed key/value types |
| q_map_mixedval | K2 | 拒 4012 mixed key/value types |
| q_map_ret | K1 | 拒 4012 list return value is not an array pair |
| q_map_ret_put | K1 | 拒 4012 同上 |
| q_map_strkeys | K3 已清（G15） | 全程通过（["a","k"]） |
| q_map_strtolist | K2 已清（G15） | 全程通过（[{"a","b"},{"k","v"}]） |
| q_map_strvals | K3 已清（G15） | 全程通过（["b","v"]） |
| q_map_tupleval | K2 | 拒 4012 tuple literal without a target struct |
| q_nth_literal | K4 已清（G15） | 全程通过（20） |
| q_nth_oob | K4 新 | 拒 4012 cannot render type Unknown（原生 function_clause 崩溃）——G16 目标 |
| q_nth_param | K4 已清（G15） | 全程通过（20） |
| q_pred_num | K9 已清（G15） | 全程通过（true/true） |
| q_rec_arg | K10 | 拒 4012 TupleVal |
| q_rec_fieldtype | K10 | 拒 4012 record field type differs |
| q_rec_print | K10 | 全程通过（{person,"Ann",3}） |
| q_rec_tagcheck | K10 | 拒 4012 tuple literal without a target struct（原生 badmatch 崩溃） |
| q_rec_tagcheck2 | K10 | 拒 4011 cannot coerce List to I64（原生 badmatch 崩溃） |
| q_rec_update_nonvar | K10 | 全程通过（4） |
| q_recv_atom_msg | K8 | 拒 3003 atom message payload not supported |
| q_recv_atom_print | K8 | 偏差维持（EXE 印 2，原生 boom） |
| q_spawn_link_noop | K6 | 偏差维持（EXE PANIC 3001 rc=57，原生 boom） |
| q_str_tokens_idx | K4 已清（G15） | 全程通过（"b"） |

## 逐簇处置

### K0 — L16 关机期 after（documented deviation，保留）

- q_l16_long、q_l16_pending：原生自身即关机时序竞态（after 100 触发、after 2000
  不触发）；维持 documented deviation，不修。

### K1 — map 作函数实参/返回值（保留拒绝 4012）

- q_map_arg、q_map_arg_upd（TupleVal）、q_map_ret_put
  （"list return value is not an array pair"）、q_map_ret：map 尚未成为
  跨函数边界的一等值（需 MapOut 跨函数传递与返回类型）；属子集外，保留
  响亮拒绝并注明理由，不在本门实现。

### K2 — 动态/混杂/浮点/复合键、元组/list 值（保留拒绝 4012；只修一条消息）

- 保留：q_dynmap2（真动态键）、q_map_compkey（复合键）、q_map_floatkey
  （浮点键）、q_map_mixed2（混杂键）、q_map_mixedval（混杂值）、
  q_map_tupleval（元组值）。理由与 G15 一致：键类型限子集内已实现精确相等 +
  term 序的类型，范围外响亮拒绝。
- 修消息（唯一改动）：q_map_listval（map 值 `[1,2]`）。根因已定位：
  `esa-emit/src/maps.rs` 的 `bytes_from_static`，char list 经
  `char_list_to_string` 后通不过可打印检查（32..=126），拒因写的是
  "non-printable string as map key/value"——[1,2] 是 list 值不是字符串，
  文不对题。改为按值形分消息：Bytes 值仍报 non-printable string；
  char list 值报 list 值不是可打印字符串（代码仍 4012，不改行为）。
  只改消息文本，不改拒绝码与拒绝点。

### K3 — 已清（G15），无保留项

- q_map_strkeys、q_map_strvals 普查只作回归确认。

### K4 — lists:nth 运行时越界（保留；不做运行时检查——已实测无静默错编）

- q_nth_oob：`get([10,20,30],5)`，原生 function_clause 崩溃；esa 发射期响亮拒
  4012 "cannot render type Unknown"。无静默错编。
- 补充实验（2026-12-02 16:0x，隔离 HOME，探针在 `/home/ctyun/g16-probe/`）：
  - q_nth_oob_rt（递归建表 + 静态越界下标 5）：同样发射期拒 4012——
    tracer/evaluator 能折叠闭程序的递归建表，越界在发射前即被拒。
  - q_nth_oob_big（递归建 200 元表 + 下标 201）：同样拒 4012——折叠上限
    在 200 之上。
  - q_nth_oob_stmt（越界 nth 结果丢弃、语句位置，`get(L,I) -> lists:nth(I,L), ok`）：
    唯一能走到运行时的一形——发射 rc=0、test rc=0、build-exe rc=0，
    exe rc=160、stdout 为空、stderr `PANIC: code=32`（sa 数组越界陷阱）；
    原生 rc=1 function_clause 崩溃。**崩溃对崩溃，无静默错值、无 "done"
    误印。**
- 处置：**保留，不做运行时越界检查。**理由：① 闭程序里越界 nth 要么发射期
  被拒（值被使用时），要么运行时由 sa 数组陷阱崩溃（值被丢弃时），
  两种形态均无静默错编；② 运行时检查只会把 panic 码从 sa 的 32 换成
  esa 的 500+N，可观察行为不变（stdout 皆空、皆非零退出），属 churn；
  ③ lower_lists_nth 是热路径，加检查有回归风险而收益为零。
  `.sla` 的运行时守卫形态本身存在（case 回退 `panic(500+N)` 同款），
  不做不是因为形态缺失，而是因为不可达 + 无行为收益。
- 已知消息小瑕疵（带入下门，不修）："cannot render type Unknown" 未点明
  nth 越界；根因在 `esa-ast/src/ty.rs` 的通用类型渲染（`render_type` 遇
  `Ty::Unknown` 即报），把 nth 上下文穿过去属 tracer 手术，超出本门范围。

### K5 — fun 作函数实参/返回值（保留拒绝 4011/4012）

- q_fun_arg、q_fun_named_arg、q_fun_ret：需 Ty::Fun 跨函数类型，属子集外，
  保留响亮拒绝。

### K6 — spawn_link 非 server fun（保留模型缺口）

- q_spawn_link_noop：sim 内为 no-op，exe PANIC 3001 rc=57；原生期望 boom。
  属模型缺口，保留，不修。

### K7 — ~p 浮点打印（底座缺陷，只登记）

- q_fmt_float：同 a_temp（`sa_fmt_f64_shortest` 未声明），底座缺陷，esa 不修。

### K8 — receive 绑定的 EXIT 原因直接打印（保留偏差）

- q_recv_atom_print：exe 印数字码 `2`，原生印 `boom`。plain-message 路径已有
  响亮守卫 3003，EXIT 路径无守卫点；不对称已记录，维持，不修。
- q_recv_atom_msg：回归确认。

### K9 — 类型谓词两处（本门主实现）

- 守卫位 `is_number/1`（q_guard_isnumber，f(3)/f(1.5)/f(a) → 原生 1,1,0）：
  现状守卫位拒 4003（`fnlower.rs` 的 `lower_guard` 只给 is_integer/is_float
  开了 dual-aware 专路，is_number 既不在专路也不在 `guard_type_pred` 转发
  表里，落到 "guard call is_number not supported"）。
  实现：把 is_number 并入 is_integer/is_float 专路——dual 参恒 true（dual 即
  int-or-float）；env 内已知类型按 `Ty::I64 | Ty::F64` 判；未知变量仍响亮拒
  4011；非变量实参沿用 is_integer 同款处理（4011）。单态特化机制已覆盖
  （guard_bifs 的 t_int/f_int 即同款：每调用点类型已知、守卫静态可决）。
- 表达式位 `is_binary/1`（q_expr_isbinary，
  is_binary(<<"a">>)/is_binary("a") → 原生 true,false）：
  现状表达式位拒 4012（`expr_call.rs`  blanket 拒 "type test outside guard"）。
  实现：经 `guard_type_pred` 新增 is_binary 臂——Bytes 类型/静态值判 true，
  char list 判 false；字面量走 ev（BinStr → Value::Bytes，Str → char list）；
  dual 参判 false；真正未知仍响亮拒 4012。守卫位 is_binary 视同款路径是否
  干净而定：若 `lower_guard` 转发表并入后同探针干净则一并收，否则保留。
- 表达式位 is_number/is_integer/is_float 与 is_function（fun 字面量）已在 G15
  清掉（q_pred_num、q_funlit_isfunc 只作回归确认）。

### K10 — records 边界（保留拒绝）

- q_rec_arg（TupleVal）、q_rec_fieldtype（字段类型首建固定）、
  q_rec_tagcheck / q_rec_tagcheck2（错 tag 原生自身 badmatch 处响亮拒）、
  q_rec_print、q_rec_update_nonvar：保留拒绝/保留现状，理由与 G15 一致，
  不在本门实现。

## 实施顺序

1. 基线 + 普查收齐（单例运行器 pid 927325），填上表。
2. K2 消息修（maps.rs）→ K9 守卫 is_number（fnlower.rs）→
   K9 表达式 is_binary（expr_call.rs + fnlower.rs is_binary 臂；
   守卫位 is_binary 视同款路径是否干净而定，干净则一并收）。
   K4 已定为保留，不写代码。
3. 全量复验：exam/neg 全量、cargo 零警告、每文件 ≤700 行、sim @test、
   横评抽核（原 6 例 + 扩展集抽核）。
4. 写 RESULT-gate16.md（自审结论 + 证据 + 隔离插件记录），自审通过后报 muse。

## 约束

- 只在 `/media/vdb/erlsa` 仓内操作；冻结 Python 参照（translator/、run_exam.py、
  run_neg.py、esa/py-baseline/）一律不动；不改编译器仓；不 git fetch/pull
  到本地副本。
- 每源文件 ≤700 行；esa 源文件扩展名一律 .esa。
- 磁盘只监测（muse #28077）：可用空间跌破 3G 守卫线时再报。
- 机器阈值（muse #27041）：不干预、不杀进程；仅当可用内存 <3G、15 分钟
  负载 >24 或 dmesg 新 OOM kill 时报 muse。
