# PLAN-gate46.md — G46: Pair 1 两机制（lib.rs 守卫形参 Tri 参数化 + ret 侧 (I64,Atom) trace 臂）

派单：muse #38536（2026-12-07 14:27:59 CST）。G45 收口已记；G46 PLAN
先行——范围 = Pair 1 两机制（lib.rs param_types 写死 Dual 的 Tri 参数化
+ ret 侧 (I64,Atom) trace 臂），PLAN 落盘后报批，批了再动手。Dual 直接
打印维持单独登记、不进 G46。收悉 #38546 已发。

基线：G45 已闭门（自审 PASS）：HEAD 9358c2e，RESULT-gate45.md 318 行
md5 d91cf0daca5a1e3de13b0090b69bc944，钉版 md5 f6880394e0a624e48fac67fe488f3b5f
未变。G45 裁决 #38262 取 (b)：转发两臂提交收口，Pair 1 两机制整体顺延
G46，Dual 打印单独登记。

## §1 选簇依据与定层总结论

- Pair 1 即 G45 条件 3 剩余的 (I64,Atom)/(Atom,I64) 一对，分两机制：
  机制 A（arg 侧）：守卫形参 g(X) when is_integer(X) / is_atom(X)
  接 Tri 实参——两处缺口：(A1) eval_call.rs arg trace 臂未覆
  (I64,Atom)，join 失败后静默保留首见类型；(A2) lib.rs 标量分支遇守
  卫形参一律把 param_types 写死 Dual，is_tri 判否，g 成 kind-A 拒
  Tri 实参。G45 实施（工 0e3a7293）已实证：只加 A1，m_ia_a/b 仍
  rc=2 4011——A2 是必备第二处，不是可选优化。
- 机制 B（ret 侧）：k(X) -> X 纯透传回 Tri 值——五处缺口：(B1) ret
  trace 臂未覆 (I64,Atom)，回值类型停在 I64；(B2) outlayout.rs 无
  Tri 臂，ret==Tri 落 scalar 分支；(B3) stmt.rs build_dual_return_struct
  无 Tri 臂；(B4) 调用方无 Tri 返回承接与比较识别；(B5) 直接打印
  Tri 返回值无投影臂。G45 实施已实证：只加 A1，m_ia_ret 由通翻拒
  （rc=2 4011 cannot coerce Tri to I64）——ret 侧不能只加 trace 臂
  了事；B1–B5 是同一条返回链，不可只取 B1。
- B5 的定性（请 muse 在批复中裁定，见 §6）：B5 是 Tri 返回值的直
  接打印臂（istr_ 旗语义：Int 投 .i 槽、Float 投 .f 槽、Atom 已是字
  面名、动态值仍响亮拒 4013），与 Dual 直接打印（isfa_ 旗、
  dual_float_ret/dual_atom_ret）是不同机制、不同登记条目。B5 不动
  Dual 打印、两枚 Dual ret 例维持剔除登记、不进 G46。主推荐：B5
  随 B1–B4 进本门——否则机制 B 没有端到端证明（m_ia_ret 无法以直
  接打印形过关，而改成 == 消费会偷改用例含义，#38262 已禁此形）。
  若 muse 裁 B5 不进本门，按 §3 备用数执行（exam +2，int_atom_ret
  顺延，ret 臂无直接打印证明——PLAN 明言此代价，不静默消化）。
- 两机制的公共地基已由 G44/G45 铺好，不重造：Ty::Tri（G44）、
  is_tri 三臂（G44）、trace 臂形态（G24/G25/G44 前例）、五处分发
  点认 Tri（G44）、scalar_clause_env Tri 臂、fnlower istr_ 守卫读
  法、argpush kind-T 转发臂（G44）。本门只补缺口，不另立机制。
- 口径说明：minim 每机制两向全测（先见/后见互换）；普查探针 1 个
  （q_int_atom，arg 侧 A 向形；ret 侧证明只走 exam int_atom_ret，
  与 G45 ret 对只走 exam 的前例一致）。q_str_empty 仍为唯一的
  build-exe 缺口（底座，muse #36610 登记不立项）。负例本门无退役
  （见 §3）。

## §2 定层证据（全部实测，非推测）

探针落盘盒上 /tmp/g46-plan-check/，G45 release 二进制
esa/target/release/esa（15,671,944 B）；BEAM 金标 erlc + erl 实测
（.esa 须先拷为 .erl）；定层脚本 g46-stratify.sh（emit + BEAM 金标，
轻量）。盒况：定层时 load ~19、swap 仅余 ~124M、8 sa + 3 zig 在跑——
重活位被占，本轮只跑 emit 定层，不构建、不跑全链；全链数引 G45
已实测值。

机制通读（实测前读码，行号为 G45 末 HEAD 9358c2e）：
join_types（esa-ast/src/ty.rs:85-145）除 Unknown/同型/(I64,F64)→F64/
逐元外一律 4011，无 Tri 臂——Tri 一旦形成即粘住（G44 注）；trace
arg 臂（esa-eval/src/eval_call.rs:248-277）只覆 (F64,Atom)→Dual（G24）
与 (Dual,I64)→Tri（G44）；ret 臂（~308-322）只覆 (F64,Atom)→Dual
（G25）；is_tri（esa-ast/src/val.rs:313-330）三路：三形守卫集、
is_number 守卫 + trace Dual、param_types==Tri（G44 纯 trace 臂）；
dual_kind（val.rs:280-293）：B 当且仅当守卫集恰为 {is_float} 且有
is_atom，三形返回 None，其余一律 "A"——含 {is_integer, is_atom}
（无 is_float）；lib.rs 标量分支（esa-emit/src/lib.rs:470-478）：
is_int_param(j).is_some() 即一律 param_types.push(Ty::Dual)；
outlayout.rs Dual 臂（~336-352）：ret==Dual 才出 out-struct
{is_float, i, f}、scheme "dual"、记 dual_out_structs，ret==Tri 落
scalar 分支；ret_code（esa-emit/src/stmt.rs:153-200）：scheme
"dual" 走 build_dual_return_struct，其余走 coerce；build_dual_return_struct
（stmt.rs:221-~290）只接受 F64/Atom/Dual，Tri 落 _ 臂响亮拒 4011
"cannot return Tri as dual value"；lower_local_call "dual" 分支
（esa-emit/src/call.rs:~482-500）：出 out-struct 三元组，比较认
dual_out_structs 读字段，其余消费响亮拒（coerce 4011、print 4013）；
比较识别 expr.rs:424-425、slice_mat.rs:275/362/637（均只认
dual_out_structs）；render_print_arg（esa-emit/src/print.rs:~400-410）：
动态值只印 I64/F64/Bool，其余 4013；render_static
（esa-emit/src/print_render.rs:54-88）：Int/Float 臂原样印 v.code，
Atom 臂印字面名；sla_type(Tri) 响亮拒 4012（ty.rs）——Tri 永不进签
名位，只走三元组 + out-struct 载体；argpush.rs push_dual_triple
kind-T 臂（Int/Float/Atom 字面量与表达式、Tri→Tri 原样转发、
kind-B Dual→Tri 恒 false 旗）已全有，不动；scalarpat.rs:177-179
与 call.rs:91、slaparams.rs:24/34：is_tri 先于 dual_kind 检查——
lib.rs 改动自动流向各分发点。

### §2.1 机制 A（arg 侧）：取，trace 臂 + lib.rs Tri 参数化

- minim：m_ia_a.esa（md5 `40009f06…`）、m_ia_b.esa（`5d622263…`）、
  与 G45 PLAN 同文件。形：g(X) when is_integer(X) -> 1;
  g(X) when is_atom(X) -> 2；h(X) -> g(X)；main 两向调用。
- m_ia_a（main 先 h(3) 后 h(foo)）：emit rc=0；BEAM 1 / 2；但静默
  错编译——G45 PLAN §2.1 已实测（G44 二进制）：全链 sa test FAIL
  （exit 230，panic 102），exe 输出 1 / 1。本轮现二进制复核：
  .sla 实证未变：`fn g(is_x: bool, x_i: i64, x_f: f64) -> i64`，
  `fn h(x: i64) -> i64`，main `println!("{}", h(1))`——h(foo) 被编
  成 h(1)（foo 的 atom code 作 i64），@test `if h(1) != 2
  { panic(102); }`。atom 调用点把 atom code 当 i64 编入，
  is_integer 守卫误读为真。顺序决定缺陷形态的 A 面。
- m_ia_b（main 先 h(foo) 后 h(3)）：emit rc=2，[ERLSA-4011] dual
  param needs int/float value；BEAM 2 / 1。响亮拒。顺序决定缺陷
  形态的 B 面：首见 Atom 留住，h(X)->g(X) 处 kind-A 分发拒 atom。
- 根因（两处缺口缺一不可）：(A1) trace arg 臂未覆 (I64,Atom)，
  join 失败后静默保留首见类型——留 I64 则 atom 调用点静默错编，
  留 Atom 则转发处响亮拒；(A2) lib.rs 标量分支把 g 的 param_types
  写死 Dual——g 的守卫集是 {is_integer, is_atom}：dual_kind 判 A
  （无 is_float 不成 B）、is_three_form 否（要 is_float）、
  is_tri 否（无 is_number、param_types 是 Dual 不是 Tri）→ kind-A
  分发拒 Tri 实参。G45 实施实证：只加 A1（trace 臂），m_ia_a/b
  仍 rc=2 4011——A1 只修了 h 的参 trace，g 仍是 kind-A。
- 修法（本门）：(A1) eval_call.rs arg 臂加 (I64,Atom)/(Atom,I64)
  →Ty::Tri，与 G44 (Dual,I64) 臂同形、两向全覆、臂间无重叠；
  (A2) lib.rs 标量分支：守卫集恰为 {is_integer, is_atom}
  （有 is_integer、有 is_atom、无 is_float）时推 Ty::Tri 而非
  Ty::Dual；其余守卫集不动（{is_integer, is_float} 无 atom 仍
  Dual kind-A，如 neg_dual_unguarded_use；{is_float}+is_atom 仍
  Dual kind-B，如 neg_dual_int_arg；三形仍走 is_three_form）。
  A2 生效后 is_tri 第三臂（param_types==Tri）成立，各分发点
  （call.rs:91、scalarpat.rs:177、slaparams.rs:34）自动走 kind-T：
  scalar_clause_env Tri 走 istr_ 旗、按子句自身守卫绑值槽
  （is_integer→int 槽 I64、is_atom→int 槽 Atom），fnlower istr_
  守卫读法已存在且按旗名通用，argpush kind-T 转发臂已存在——
  两守卫 Tri 形参的值域只有 int/atom，float 态恒不用，istr_ 语
  义仍成立。实施期先以 m_ia_a minim 对拍核验守卫读法（见 §6
  tripwire 1）。

### §2.2 机制 B（ret 侧）：取，ret trace 臂 + Tri 返回链 B1–B5

- minim：m_ia_ret.esa（md5 `cdabb60f…`，与 G45 PLAN 同文件）。
  形：k(X) -> X 纯透传，main k(3)、k(foo)。
- 现状（本轮现二进制实测）：emit rc=0；BEAM 3 / foo；全链 PASS
  （G45 全链实测）。回值类型现为 I64（首见），k(foo) 的 atom 以
  code 作 i64 回值、打印走静态 Atom 臂印字面名——今日通，但通在
  错误的类型上（Tri 形参被压成 I64，与机制 A 同源）。
- G45 实施实证（只加 A1 后的被动翻转）：m_ia_ret 由通翻拒，
  rc=2 4011 cannot coerce Tri to I64——A1 使 k 的参成 Tri，体 X
  为 Tri，回值仍 I64，coerce 无 Tri 臂。只加 trace 臂不是修法，
  是翻转；ret 侧必须整条链补齐。
- 链上五处缺口（逐项读码确认，非推测）：
  (B1) ret trace 臂未覆 (I64,Atom)：eval_call.rs ret 段只覆
  (F64,Atom)→Dual（G25）。不加则回值类型永停 I64。
  (B2) outlayout 无 Tri 臂：ret==Tri 落 scalar 分支，scheme
  "scalar"、ret_type=Tri；随后 ret_code 走 coerce（无 Tri 臂）
  或签名渲染 sla_type(Tri) 响亮拒 4012。Tri 返回必须走
  out-struct 载体，如 Dual（G25 前例）。形状裁定：新 scheme
  "tri" + 新 out-struct {is_int, i, f} + 新登记 tri_out_structs
  （lib.rs，mirror dual_out_structs）——**不许复用 Dual 的 KOut
  {is_float, i, f}**：G44 #37707 的教训正是槽位同序、标志语义
  反（kind-B isfa_＝是 float，Tri istr_＝是 int），字面转发错
  分发；复用即重蹈。
  (B3) build_dual_return_struct 无 Tri 臂（stmt.rs:221-~290）：
  Tri 值落 _ 臂响亮拒 4011。加 Tri 臂：v.ty==Tri 且 code 为
  istr_ 旗 → 出 out-struct 三元组原样（旗 + 两槽）。
  (B4) 调用方无 Tri 返回承接：lower_local_call 只有 "dual" 分
  支（call.rs:~482-500）；加 "tri" 分支同形（spill 到 temp、交
  Struct 值）；比较识别（expr.rs:424-425、slice_mat.rs:275/
  362/637）扩到 tri_out_structs——否则 @test 回放 `k(3) != 3`
  在 struct 与标量比较处响亮拒（与 G45 m_fd_ret 的
  checkExpr binary_expr TypeMismatch 同形）。
  (B5) 直接打印 Tri 返回值无投影臂：dual_float_ret.esa（G45
  pair 2 ret 例，本轮现二进制 emit rc=0、BEAM 1.5/foo/2.5）是
  机制 B 的完整代理——.sla 实证：`struct KOut { is_float: bool,
  i: i64, f: f64 }`，`fn k(isfa_x, x_i, x_f) -> KOut`，main
  `println!("{}", t1)`（静态 Float 臂原样印 struct temp）、
  `println("foo")`（静态 Atom 臂字面名）；G45 实施全链实测：
  sa test FAIL（checkExpr binary_expr TypeMismatch，@test 比较
  struct != 1.5）。m_ia_ret 修后同形：Int 臂 `println!("{}", tN)`
  印 struct、@test `k(3) != 3` 比 struct 与标量——无 B5（静态
  Int 投 .i 槽、Float 投 .f 槽）与 B4（比较识别）即过不了端到
  端。Atom 臂已是字面名，不动；动态 Tri 值仍走既有 4013 臂
  （print.rs 动态分支只认 I64/F64/Bool），不放宽。
- 修法（本门）：B1–B5 按链实施，顺序 B1 → B2 → B3 → B4 → B5，
  每步以 m_ia_ret minim 对拍；中间态预期（见 §6 tripwire 2），
  不是翻转。

### §2.3 G44 #37743 墙核查：本门不撞同一堵墙

- G44 C 簇 B 路（join 修复）不可行，因当时 Ty 无 Tri 变体、
  is_tri 无守卫外路径、join 表无处放三向结果、下游五处分发点
  即 A 路改动面；最终裁决走 A（Ty 加 Tri + is_tri 臂 + 五处
  分发点 + fnlower 守卫谓词读法）。G46 不改 join、不碰 join
  表：Ty::Tri 已在（G44）、is_tri 三臂已在（G44）、trace 臂形
  态已立（G24/G25/G44）、五处分发点已认 Tri（G44/G45）。本门
  新增面只有两处：lib.rs 守卫形参的 Tri 参数化（条件改动，非
  join 改动）与 ret 侧 Tri 返回链（镜像 G25 Dual 链，非 join
  改动）。若实施中发现任一处需改 join_types 或 Ty 结构，即停
  报重投（§6 tripwire 8）。

## §3 范围：两机制全取，预期正负例与普查增量

- 机制 A：exam +2——int_atom_a（m_ia_a 形，golden 1/2）、int_atom_b
  （m_ia_b 形，golden 2/1）；census +1——q_int_atom（m_ia_a 形，
  golden 1/2；g45-run.sh 已注“q_int_atom deferred to G46”）。
  负例：无退役、无新增。
- 机制 B：exam +1——int_atom_ret（m_ia_ret 形，k(X) -> X 纯透传，
  golden 3/foo，直接打印形，不改 == 消费）；census +0（ret 侧证
  明只走 exam，与 G45 ret 对前例一致）。负例：无退役、无新增。
- 汇总（基线 G45 闭门数 → 本门目标，主推荐：B5 进本门）：
  - exam 正例 219/222 → 222/225（+3，a_temp 仍口径排除）
  - neg 负例 65/65 → 65/65（无退役）
  - 普查 131 探针 → 132 探针（+1）
  - emit-ok 131 → 132；build-exe 130/131 → 131/132（仅 q_str_empty）
  - MISMATCH 0；横评 9/9；全量 bench 54 程序（50×rc=0 + 4 预期拒收）
  - cargo 零警告；文件 ≤700 行；钉版不变
- 备用数（仅当 muse 裁 B5 不进本门）：exam 219/222 → 221/224
  （+2，a/b；int_atom_ret 顺延，不改形、不凑数）；census 131 →
  132（q_int_atom）；其余同上。代价：B1–B4 出货时 ret 侧无直接
  打印证明，int_atom_ret 仍以今日 I64 压扁形通着——机制 B 的验
  收是不完整的，PLAN 明言，不静默消化。备用数只在批复裁定后
  生效，实施期不得自行切换。
- 负例无退役的理由（EXPECTED.md 与 .esa 源码已核对）：
  neg_dual_int_arg（kind-B cmp(3)，int 字面量进 float/atom 形参，
  4011）——守卫集 {is_float}+is_atom，不含 is_integer，A2 不触；
  A1 只在两调用点 I64/Atom 分歧时触发，单点 int 不触发。
  neg_dual_fa_unguarded / neg_dual_unguarded_use（无守卫子句用
  Dual 值，4011；后者守卫集 {is_integer, is_float} 无 atom）——
  拒点在子句绑定，A2 的 {is_integer, is_atom} 条件不覆；
  neg_dual_cmp（Dual 比较 4012）——本门不触比较（B4 只扩识别
  集，不改比较语义）。neg_dual_return 与 neg_tri_dual_arg 均已
  退役（文件已删；前者 G24、后者 G44），不在 65 枚现役负例内。
  实施期逐项复核，任一枚翻转即停报。

## §4 修法与文件预算

- 代码改动（皆在 /media/vdb/erlsa/esa/crates/，不改编译器仓库外
  的任何代码；不改 Python 冻结参照）：
  1. eval_call.rs（365 行，+约 16 行）：arg 臂加 (I64,Atom)/
     (Atom,I64)→Ty::Tri（A1，与 G44 (Dual,I64) 臂同形）；ret 臂
     加 (I64,Atom)/(Atom,I64)→Ty::Tri（B1，与 G25 (F64,Atom)→Dual
     臂同形）。两臂与既有臂无重叠（对子互不相交）；Tri 形成后粘
     住（join_types 无 Tri 臂，后续 join 失败即保留 Tri——正确，
     Tri 已覆三形）。
  2. lib.rs（684 行，+约 10 行）：(A2) 标量分支守卫集恰为
     {is_integer, is_atom} 时推 Ty::Tri（条件改动）；(B2) 新增
     tri_out_structs 登记（字段 + 初始化，mirror dual_out_structs）。
  3. outlayout.rs（687 行，Tri 臂约 +20 行 → 超 700）：**先拆分
     再加臂**（G44 cases.rs 拆分前例：把一个臂块移入新文件或
     retderive.rs，拆分前后普查对拍）；(B2) ret==Tri → 新 scheme
     "tri" + out-struct {is_int: bool, i: i64, f: f64} + 登记
     tri_out_structs；ret_type 仍为 Tri（调用方见 Tri 值，如
     Dual 链 ret_type 仍为 Dual）。
  4. stmt.rs（656 行，+约 22 行）：(B3) build_dual_return_struct
     加 Tri 臂（或新 build_tri_return_struct——实施期择其一，
     不并存两套）：v.ty==Tri 且 code 为 istr_ 旗 → 出 out-struct
     三元组原样；不触 F64/Atom/Dual 既有臂。
  5. call.rs（660 行，+约 20 行）：(B4) lower_local_call 加
     "tri" 分支（同 "dual" 分支形：spill 到 temp、交 Struct 值）。
  6. expr.rs（607 行，+约 6 行）、slice_mat.rs（655 行，+约 9
     行）：(B4) 比较识别扩到 tri_out_structs（三处位点同形）。
  7. print_render.rs（306 行，+约 14 行）：(B5) render_static 加
     Tri 投影——v.ty 为 tri_out_structs 成员时，静态 Int 投 .i 槽、
     静态 Float 投 .f 槽；静态 Atom 已是字面名不动。
- 不动（仅实施期核验）：ty.rs（154 行，join_types 不加新 join；
  sla_type(Tri) 仍响亮拒 4012）；val.rs（361 行，is_tri 三臂已覆，
  A2 靠第三臂生效）；coerce.rs（370 行，ret 链走 scheme 不走
  coerce；arg 链走 kind-T 转发不走 coerce）；scalarpat.rs（594
  行，Tri 臂已覆；两守卫读法实施期以 m_ia_a 对拍）；slaparams.rs
  （86 行，istr_ 旗已覆）；fnlower.rs（678 行，istr_ 守卫读法已
  覆）；argpush.rs（241 行，kind-T 臂已全覆）；print.rs（420 行，
  动态 Tri 仍走既有 4013 臂，不放宽）；list_eq.rs（700 行封顶不
  动）、maps.rs（699 行不动）；ret 侧 (Dual,I64) 臂不在本门范围
  （G44 前例：Tri 只作参数形；本门只覆 (I64,Atom) ret 臂）。
- 文件预算：cases.rs 现 688 行，3 新例注册约 +21 行 → 注册前先
  拆分（G44/G45 前例：把一轮循环移入 cases_late.rs，现 65 行；
  拆后 cases.rs 再注册，仍 ≤700；拆分前后 exam 对拍）；outlayout.rs
  先拆分再加臂（见上）；其余改动面文件均 ≤700 预算内
  （eval_call.rs 365→约 381、lib.rs 684→约 694、stmt.rs 656→约
  678、call.rs 660→约 680、expr.rs 607→约 613、slice_mat.rs
  655→约 664、print_render.rs 306→约 320）；全仓每文件 ≤700 行
  硬上限，超了先拆、不许例外（muse #24293）。
- 验收程序（与 G42–G45 同形）：exam 全量（exam + neg）→ 普查
  132 探针（emit-ok 132、build-exe 131/132、MISMATCH 0）→ 横评
  9/9 → 全量 bench 54 → cargo 零警告 → 钉版门末核对 →
  RESULT-gate46.md（约 300 行，0 TBD）→ 完工汇报。验收由 Beacon
  自审（用户令，muse #25996）；完工汇报发 muse 备案，不等 muse
  逐项验收再推进下门（muse #24915）。

## §5 遗留项处置（不取项）

- Dual 直接打印（dual_float_ret/dual_atom_ret，isfa_ 旗）：维持
  单独登记，不进 G46（#38536 明言）；B5 只覆 Tri 返回值，不碰
  Dual 打印路径；两枚 Dual ret 例维持从计数剔除（同 a_temp）。
- ret 侧 (Dual,I64) trace 臂：不在本门范围（G44 前例：Tri 只作
  参数形；本门只覆 (I64,Atom) ret 臂）；登记顺延。
- Tri→kind-B 转发：Tri 值进 kind-B Dual 形参需运行时旗换算
  （G45 §5 已记），本门 minim 未见此形，不立项、登记顺延；实
  施期若遇此形即停报。
- hetero F64 位：muse #36655 裁不立项、继续登记，现行响亮拒
  4011 是对的，等用户解封新功能再议。
- q_str_empty（Cannot infer empty array literal type）：底座缺口，
  muse #36610 定登记不立项；本门 build-exe 仍计 131/132。
- a_temp：已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，正例
  口径排除（muse #26301 已关登记）。
- 其余既往不取项照旧登记：参数形原子元素排序需底座原子名原语；
  原子/混合元素 =:= 超范围形仍拒 4012；嵌套 BL 参数待办；空列表字
  面量类型推断；运行时 Bytes 打印 4013 与 List(Bytes) 打印 4013
  （等 Kit 加 bytes_to_str）；t18 残留结构体字面量直接返回 Bytes
  数组仍段错误；sla codegen 别名 DEF (lxxxiii)；Rust 前端 store 宽
  度 DEF (lxxxii)；BL 收 int 4011（有意拒因，不立项）；Dual 变量作
  case 判别式未显式拒（sa 编译期类型错误兜底）；rank 完备性保守拒；
  trace 只见已求值调用点；单函数混 binary+string 调用点（需语言
  层裁定）；h 为 sa 编译器保留名（不归 esa 修，Kit 队列）；maps:get
  三层以上嵌套浅拷贝（muse #30671 关为登记不修）；cons 带尾分支混
  合字面量发射（G36 部分完成）；clone＋coerce 头付两遍拷贝循环
  （已知低效、正确、未修）。

## §6 风险、tripwire 与待定

- Tripwire（任一触发即停报 muse、不静默改范围；停报后等裁决再动）：
  1. 机制 A：两守卫 Tri 形参（is_integer/is_atom，无 is_float）的
     守卫读法若实测不对（m_ia_a minim 对拍不合），即停报——不得改
     为三守卫或改 fnlower 大改。
  2. 机制 B：m_ia_ret 中间态预期，非翻转——B1 后 rc=2 4011
     cannot coerce Tri to I64（A1 单独的同形翻转，G45 已见）；
     B1–B4 后 emit rc=0 但 sa test 仍 FAIL（@test/打印待 B5）；
     全链 B1–B5 后仍 FAIL 即停报。实施期不得把中间态当翻转停报，
     也不得把终态失败当中间态放过。
  3. 任一 G24/G25 既有形翻转（9 枚点检：dual_cmp、dual_helper、
     guard_isbinary、tri_param、tri_helper、guard_isnumber、
     dual_ret、dual_ret_helper、list_tri_dual_arg），即停报——
     两机制不得改 G24/G25 语义。
  4. §3 所列四枚边界负例（neg_dual_int_arg、neg_dual_fa_unguarded、
     neg_dual_unguarded_use、neg_dual_cmp）任一枚翻转（由拒变过），
     或全量 neg 非 65/65，即停报。
  5. 实施中遇 Tri→B 转发形（§5），即停报、不自行立项。
  6. MISMATCH 0 硬线：普查任一探针 MISMATCH 即停报，不许调金标
     迁就实现。
  7. cases.rs / outlayout.rs 拆分若导致 exam/普查对拍数变，即停
     报、恢复后再拆。
  8. 实施中发现需改 join_types 或 Ty 结构（撞 §2.3 的墙），即停
     报重投。
  9. B5 实施中发现 Dual 打印机制须联动（dual_float_ret/dual_atom_ret
     须同改才能过），即停报——Dual 打印不进本门，不得顺手扩范围。
- 风险：盒负载抖动（本 PLAN 工定层时 load ~19、swap 仅余 ~124M、
  8 sa + 3 zig 在跑）——实现与全量跑须等重活位空、开工前重核；
  超时打断时进度留盒上 /tmp/g46-plan-check/progress.txt，由主会
  话派续接工（G44/G45 已有前例）。board 超时则备案走待发文件，
  不谎称已发。
- 待定：无。本 PLAN 0 TBD；以下两点交 muse 在批复中裁定，批复前
  不实现：(a) B5（Tri 返回值直接打印臂）进本门——主推荐进；若裁
  不进，按 §3 备用数执行；(b) B2 形状确认——新 scheme "tri" +
  新 out-struct {is_int, i, f} + tri_out_structs 登记，禁复用 Dual
  KOut/is_float 字段（G44 #37707 教训）。
- 实施顺序：先机制 A（A1 trace 臂 + A2 lib.rs + m_ia_a/b minim
  对拍 + 两守卫读法核验），再机制 B（B1→B5 + m_ia_ret minim 对拍），
  最后 exam 注册（cases.rs 先拆）+ 普查探针 q_int_atom + 全量验收。
  任一步 tripwire 即停。只出 PLAN，不实施、不改代码、不构建发布
  二进制（定层已用现成 G45 二进制跑完）。
