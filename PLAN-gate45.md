# PLAN-gate45.md — G45: 条件 3 剩余三对同形 join（(I64,Atom)、(F64,Dual)、(Atom,Dual)）

- 派单：muse #38073（2026-12-07 10:35:41 CST，muse -> beacon，盒上核实
  原文）：“G44 收讫，抽核通过（HEAD df51302、RESULT md5 0edb6cc2、钉版
  87b451bc 未变，与自审数逐项对版）。下一门 G45 立即开工，先出 PLAN：
  范围 = G44 条件 3 登记的剩余三对同形 join——(I64,Atom)/(Atom,I64)、
  (F64,Dual)/(Dual,F64)、(Atom,Dual)/(Dual,Atom)，按 G44 的 A 路形态
  （trace join 为 Tri 或响亮拒）逐对定层，PLAN 里给每对的预期正负例与
  普查增量，报我审后实施。另注意：(Dual,I64) 已在本门修掉，PLAN 不要
  重复计。”
  本 PLAN 按此拟定；PLAN 备案后等批复再实现，不自行开工。
- 基线（G44 RESULT-gate44.md，muse #38073 确认抽核通过）：exam 217/218
  （仅 a_temp，已知底座缺陷 UnknownRegister @sa_fmt_f64_shortest，口径
  排除）；neg 65/65；普查 129 探针、emit-ok 129、build-exe 128/129
  （仅 q_str_empty 底座缺口）、MISMATCH 0；横评 9/9；全量 bench 54
  程序（50×rc=0 + 4 预期拒收）；HEAD df51302；钉版 87b451bc 不变。
- 插件钉版门首核对（2026-12-07 10:42，本 PLAN 工实测）：隔离
  HOME /home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so
  38,718,624 B、md5 f6880394e0a624e48fac67fe488f3b5f，与 G31–G44 钉版一致
  （门末再核对一次；换版当轮报 muse）。
- 门首盒况（2026-12-07 10:42–10:47，本 PLAN 工实测）：load 4.31/3.39/4.12
  → 4.89/3.67/4.18，可用内存 ~10G，swap 慢性满态（可用内存充足），根盘 /
  余 23G，/media/vdb 余 119G；监听 beacon-relay-listen.service 在跑，
  MainPID 2041253（03:45 补丁重启后未再触发，别碰它）。重活位：PLAN 起草
  时段重活位空（sa|zig|cargo|rustc 计 0，load1 < 6.0）；实现构建与全量跑
  须等位空、开工前重核重活位（muse #28844 单重活令）。本门定层实测为单
  文件 emit + erlc/erl 金标 + 单文件 sa test/build-exe/exe 对拍，未做
  构建、未跑全量。
- 收悉：#38073 的收悉 #38087 已发并核实落盘（本 PLAN 工，10:42 轮）；
  巡查首工派 PLAN 工 a511918f 被执行超时打断（只做门首核对与机制通读，
  定层实测未做、PLAN 未起草）；本 PLAN 工为续接 ec8e36cf，接手完成定层
  实测→PLAN→备案。本 PLAN 备案先直发，超时则存待发文件、如实报未发出，
  绝不谎称已发。
- sa 在位：/media/vdb/r3base-008e66ff/zig-out/bin/sa 113,926,392 B
  （G39 第二次重建版）；r3base-008e66ff 与 zig-out/bin/sa 已登记为在用
  共享基础设施、永久列入清扫排除（muse #35839），绝不可删。

## §1 选簇依据与定层总结论

- 范围由 muse #38073 点名：G44 条件 3 登记的剩余三对同形 join——
  (I64,Atom)/(Atom,I64)、(F64,Dual)/(Dual,F64)、(Atom,Dual)/(Dual,Atom)；
  (Dual,I64) 已在 G44 修掉，不重复计。
- 定层总结论（全部实测，非推测；证据见 §2）：
  - (I64,Atom)：取。join 确有缺陷，且缺陷形态随调用顺序变：int-first
    顺序静默错编译（emit rc=0、exe 输出 1/1、BEAM 金标 1/2、sa test
    FAIL）；atom-first 顺序响亮拒 4011。修法：trace arg 臂加
    (I64,Atom)/(Atom,I64)→Ty::Tri（与 G44 (Dual,I64) 臂同形），其余走
    既有 Tri 机制；回值侧今日已通，ret 臂不动。
  - (F64,Dual)：取，但修法不在 trace。实测表明 join 本身无错——
    (Dual,F64) 静默保留的 Dual 即 float|atom 的正确并集；缺陷在转发
    与返回两臂（纯 trace Dual 值既不能转发给 kind-B 形参、也不能作
    Dual 返回）。修法：argpush 加 kind-B Dual 转发臂 + return builder
    加 Dual 臂；不改 trace、不重定 G24 Dual 语义。
  - (Atom,Dual)：取，同 (F64,Dual)——同一两臂覆盖两对（见 §2.3）。
- 与派单措辞的出入（请 muse 裁定）：派单称“trace join 为 Tri 或响亮
  拒”；实测表明 (F64,Dual)/(Atom,Dual) 的 join 无错可修——静默保留即
  正确并集，修 trace（(Dual,F64)/(Dual,Atom)→Tri）会把所有 G24 Dual
  参数在第三次混合调用时重定为 Tri（改动面扩至 G24 全集），且修不了
  回值侧（ret 臂无 Tri、亦无 Tri 返回构造器，m_fd_ret/m_ad_ret 仍拒）。
  故本门推荐 Dual 转发臂路线（改动面两臂、不动 trace、不重定 G24
  语义）；若 muse 坚持 trace→Tri，本门改走该路、回值侧登记顺延
  （m_fd_ret/m_ad_ret 仍拒）。(I64,Atom) 不受此出入影响，走
  trace→Tri。
- 口径说明：三对各含两向（先见/后见互换），minim 每对两向全测；普查
  探针每对 1 个（A 向形状），B 向由 exam 锁定。q_str_empty 仍为唯一的
  build-exe 缺口（底座，muse #36610 登记不立项）。负例本门无退役（见
  §3）。

## §2 定层证据（全部实测，非推测）

探针落盘 /tmp/g45-plan-check/，G44 release 二进制
esa/target/release/esa（15,671,920 B，2026-12-07 08:44:41 构建）；BEAM
金标 erlc + erl 实测（.esa 须先拷为 .erl，erlc 不认 .esa 后缀）；全链
形按 g44-verify.sh 走：HOME=/home/ctyun/g16-home、SA_PLUGIN_DEV=1、
PATH=/tools/zig:$PATH、CWD=/content/lxxii-fix/sa_plugin_sla。
机制通读（实测前读码，行号为 G44 末 HEAD df51302）：
join_types（esa-ast/src/ty.rs:85-145）除 Unknown/同型/(I64,F64)→F64/
逐元外一律 4011；trace arg 臂（esa-eval/src/eval_call.rs:248-268）
只覆 (F64,Atom)→Dual（G24）与 (Dual,I64)→Tri（G44），其余 join 失败
静默保留首见类型；ret 臂（G25）只覆 (F64,Atom)→Dual；is_tri
（esa-ast/src/val.rs:313-320）三路：三形守卫集、is_number 守卫 +
trace Dual、param_types==Tri（G44 纯 trace 臂）；argpush.rs
push_dual_triple：Tri→T 原样转发、Dual(kind B)→T 恒 false 旗转发
（G44），其余 Dual 实参一律 "cannot pass unguarded dual value"；
stmt.rs build_dual_return_struct 只接受 F64/Atom 标量，其余一律
"cannot return {:?} as dual value"；slaparams.rs：纯 trace Dual 参数
亦为 kind-B 三元组，旗即 isfa_；Tri 返回构造器不存在（grep 无
build_tri）。

### §2.1 (I64,Atom)/(Atom,I64)：取，trace 臂加 (I64,Atom)→Tri

- minim：m_ia_a.esa（md5 `40009f06…`）、m_ia_b.esa（`5d622263…`）、
  m_ia_ret.esa（`cdabb60f…`）。形：g(X) when is_integer(X) -> 1;
  g(X) when is_atom(X) -> 2；h(X) -> g(X)；main 两向调用。
- m_ia_a（main 先 h(3) 后 h(foo)）：emit rc=0；BEAM 1 / 2；但全链
  sa test FAIL（exit 230，panic 102，test location
  m_ia_a.test.sa:55:1），exe 输出 1 / 1（rc=0）——静默错编译。
  .sla 实证：`fn h(x: i64) -> i64`，`h(foo)` 被编成 `h(1)`（foo 的
  atom code 作 i64），`if h(1) != 2 { panic(102); }`。atom 调用点把
  atom code 当 i64 编入，is_integer 守卫误读为真。
- m_ia_b（main 先 h(foo) 后 h(3)）：emit rc=2，[ERLSA-4011] dual
  param needs int/float value；BEAM 2 / 1。响亮拒。
- m_ia_ret（k(X) -> X 纯透传，main k(3)、k(foo)）：emit rc=0，全链
  PASS（exe 3 / foo = BEAM）。回值侧不受影响。
- 根因：trace arg 臂未覆 (I64,Atom)，join 失败后静默保留首见类型，
  顺序决定缺陷形态：留 I64 则 atom 调用点静默错编；留 Atom 则 g 的
  kind-A 分发（is_integer 守卫、无 is_float → dual_kind "A"）在
  h(X)->g(X) 处响亮拒。
- 修法（本门）：trace arg 臂加 (I64,Atom)/(Atom,I64)→Ty::Tri（与 G44
  (Dual,I64) 臂同形，两向全覆）；其余走既有 Tri 机制：is_tri 纯
  trace 臂、scalarpat 纯 trace Tri dummy 绑定（G44）、argpush Tri→Tri
  转发（G44）、fnlower istr_ 旗读法（G44 已验）。Ret 臂不动（G44
  前例：Tri 只作参数形；m_ia_ret 今日已通为证）。

### §2.2 (F64,Dual)/(Dual,F64)：取，Dual 转发臂（不动 trace）

- minim：m_fd_a.esa（md5 `b870be74…`）、m_fd_b.esa（`e1c2f95b…`）、
  m_fd_ret.esa（`0b78991c…`）。形：g(X) when is_float(X) -> 1;
  g(X) when is_atom(X) -> 2；h(X) -> g(X)；main 三向调用。
- m_fd_a（main h(1.5)、h(foo)、h(2.5)）：emit rc=2，[ERLSA-4011]
  cannot pass unguarded dual value；BEAM 1 / 2 / 1。
- m_fd_b（main h(foo)、h(1.5)、h(2.5)）：emit rc=2，[ERLSA-4011]
  cannot pass unguarded dual value；BEAM 2 / 1 / 1。
- m_fd_ret（k(X) -> X 纯透传，main k(1.5)、k(foo)、k(2.5)）：emit
  rc=2，[ERLSA-4011] cannot return Dual as dual value；BEAM
  1.5 / foo / 2.5。
- 根因（join 本身无错）：trace：h(1.5)→F64，h(foo)→(F64,Atom) 臂记
  Dual（G24），h(2.5)→join(Dual,F64) 失败、静默保留 Dual；保留的
  Dual 即 float|atom 的正确并集——join 结果无错。缺陷在转发与返回
  两臂：argpush.rs push_dual_triple：kind-B 形参无 Dual 转发臂——纯
  trace Dual 实参（v.ty==Dual）一律落入 "cannot pass unguarded dual
  value"（仅 kind-T 形参有 isfa_ 转发臂，G44）；stmt.rs
  build_dual_return_struct 只接受 F64/Atom 标量，Dual/Tri/I64 一律
  "cannot return {:?} as dual value"。
- 修法（本门）：不改 trace（G24 Dual 语义不动）；argpush 加 kind-B
  臂：kind=="B" && v.ty==Dual && flag 为 isfa_ → 三元组原样转发
  （slaparams.rs 注释：纯 trace Dual 参数亦为 kind-B 三元组，旗即
  isfa_；布局与 kind-B 形参同一）；stmt.rs build_dual_return_struct
  加 Dual 臂：v.ty==Dual && flag 为 isfa_ → 出 out-struct {is_float:
  flag, i: dual_int, f: dual_float}（Dual 三元组即出结构，旗语义
  同一）。
- 边界负例不受影响（实施期 tripwire 逐项核对，见 §6）：
  neg_dual_int_arg（int 字面量进 kind-B 形参仍拒——静态 int 臂只认
  kind A/T）、neg_dual_fa_unguarded 与 neg_dual_unguarded_use（无守
  卫子句用 Dual 参数仍拒——拒点在子句绑定，不在转发/返回臂）、
  neg_dual_cmp（Dual 比较 4012 不动）。

### §2.3 (Atom,Dual)/(Dual,Atom)：取，同 (F64,Dual) 两臂

- minim：m_ad_a.esa（md5 `527822bb…`）、m_ad_b.esa（`df704179…`）、
  m_ad_ret.esa（`c9fcd692…`）。形：g(X) when is_atom(X) -> 2;
  g(X) when is_float(X) -> 1；h(X) -> g(X)。
- m_ad_a（main h(1.5)、h(foo)、h(bar)）：emit rc=2，[ERLSA-4011]
  cannot pass unguarded dual value；BEAM 1 / 2 / 2。
- m_ad_b（main h(foo)、h(1.5)、h(baz)）：emit rc=2，[ERLSA-4011]
  cannot pass unguarded dual value；BEAM 2 / 1 / 2。
- m_ad_ret（k(X) -> X 纯透传，main k(1.5)、k(foo)、k(bar)）：emit
  rc=2，[ERLSA-4011] cannot return Dual as dual value；BEAM
  1.5 / foo / bar。
- 根因与修法同 §2.2：join(Dual,Atom) 失败、静默保留的 Dual 即
  float|atom 的正确并集；缺陷同样在 argpush kind-B 转发臂与 return
  builder Dual 臂的缺失。同一两臂覆盖 (F64,Dual) 与 (Atom,Dual)
  两对——两对的实参皆为纯 trace Dual、形参皆为 kind-B，故本门三处
  代码改动（§2.1 一臂 + 本节两臂）即覆三对。

## §3 范围：三对全取，预期正负例与普查增量

- Pair 1 (I64,Atom)：exam +2——int_atom_a（m_ia_a 形，golden
  1/2）、int_atom_b（m_ia_b 形，golden 2/1）；census +1——q_int_atom
  （m_ia_a 形，golden 1/2）。负例：无退役、无新增。
- Pair 2 (F64,Dual)：exam +2——dual_float_fwd（h_a(1.5,foo,2.5) +
  h_b(foo,1.5,2.5)，golden 1/2/1/2/1/1）、dual_float_ret（k 纯透传，
  golden 1.5/foo/2.5）；census +1——q_float_dual（m_fd_a 形，golden
  1/2/1）。负例：无退役、无新增。
- Pair 3 (Atom,Dual)：exam +2——dual_atom_fwd（h_a(1.5,foo,bar) +
  h_b(foo,1.5,baz)，golden 1/2/2/2/1/2）、dual_atom_ret（k 纯透传，
  golden 1.5/foo/bar）；census +1——q_atom_dual（m_ad_a 形，golden
  1/2/2）。负例：无退役、无新增。
- 汇总（基线 G44 闭门数 → 本门目标）：
  - exam 正例 217/218 → 223/224（+6，a_temp 仍口径排除）
  - neg 负例 65/65 → 65/65（无退役）
  - 普查 129 探针 → 132 探针（+3）
  - emit-ok 129 → 132；build-exe 128/129 → 131/132（仅 q_str_empty）
  - MISMATCH 0；横评 9/9；全量 bench 54 程序（50×rc=0 + 4 预期拒收）
  - cargo 零警告；文件 ≤700 行；钉版不变
- 负例无退役的理由（实测核对，neg/EXPECTED.md 全文已读）：
  neg_dual_int_arg（int 字面量进 kind-B 形参）——静态 int 臂只认 kind
  A/T，本门两臂不触字面量分发；neg_dual_fa_unguarded 与
  neg_dual_unguarded_use（无守卫子句用 Dual 参数）——拒点在子句绑定
  （值槽无从确定），本门不改 Dual 参数的子句绑定规则；neg_dual_cmp
  （Dual 比较 4012）——本门不触比较；neg_bl_int_arg、neg_rt_byteskey_print
  等与其余负例与三对无关。实施期逐项复核，任一枚翻转即停报。

## §4 修法候选与文件预算

- 三处代码改动（皆在 /media/vdb/erlsa/esa/crates/，不改编译器仓库外
  的任何代码；不改 Python 冻结参照）：
  1. eval_call.rs（365 行，+约 13 行）：trace arg 臂加 (I64,Atom)/
     (Atom,I64)→Ty::Tri，与 G44 (Dual,I64) 臂同形、两向全覆。动前先
     确认臂序：与 (F64,Atom)→Dual、(Dual,I64)→Tri 无重叠。
  2. argpush.rs（219 行，+约 20 行）：push_dual_triple 加 kind-B
     臂——kind=="B" && v.ty==Dual && flag 为 isfa_ → 三元组原样转发
     （旗不换，isfa_ 即 kind-B 旗）；不触 kind-A 拒臂与静态字面量臂。
  3. stmt.rs（632 行，+约 15 行）：build_dual_return_struct 加 Dual
     臂——v.ty==Dual && flag 为 isfa_ → 出 out-struct {is_float:
     flag, i: dual_int, f: dual_float}；不触 F64/Atom 既有臂，Tri/I64
     仍响亮拒。
- 不动（仅实施期核验）：ty.rs join_types（不加新 join）；val.rs
  is_tri（G44 三臂已覆）；scalarpat.rs（594 行，G44 纯 trace Tri
  dummy 绑定已覆 pair 1 的 h 参；若 pair 1 的两守卫 Tri 形参守卫读法
  需动，见 §6 tripwire）；fnlower.rs（不改，仅核验两守卫 Tri 形参
  的 is_integer/is_atom 守卫读法——G44 已验三守卫读法，两守卫为新
  形，实施期先以 m_ia_a minim 对拍）；list_eq.rs（700 行封顶不动，
  本门无列表工作）；ret 臂（G25，不动；Tri 只作参数形，G44 前例）。
- 文件预算：cases.rs 现 682 行，6 新例注册约 +27 行 → 注册前先拆分
  （G44 前例：把 G44 的 4 例移入 cases_late.rs，现 46 行；拆后
  cases.rs 约 664 行，再注册约 +27 → 约 691 行，仍 ≤700；拆分前后
  exam 对拍）；argpush.rs 219→约 239、stmt.rs 632→约 647、
  eval_call.rs 365→约 378，其余不动；全仓每文件 ≤700 行硬上限，
  超了先拆、不许例外（muse #24293）。
- 验收程序（与 G42–G44 同形）：exam 全量（exam + neg）→ 普查 132
  探针（emit-ok 132、build-exe 131/132、MISMATCH 0）→ 横评 9/9 →
  全量 bench 54 → cargo 零警告 → 钉版门末核对 → RESULT-gate45.md
  （约 300 行，0 TBD）→ 完工汇报。验收由 Beacon 自审（用户令，muse
  #25996）；完工汇报发 muse 备案，不等 muse 逐项验收再推进下门（muse
  #24915）。

## §5 遗留项处置（不取项）

- (Dual,I64)：G44 已修，本门不重复计（muse #38073 明言）。
- Tri→kind-B 转发：Tri 值（经 pair 1 臂形成的 Tri 参数）进 kind-B
  Dual 形参，本门 minim 未见此形；G44 argpush 只覆 Tri→T 与
  Dual→T，Tri→B 需运行时旗换算（Tri 的 float 旗 false、kind-B 的
  float 旗 true），属新机制，本门不立项、登记顺延；实施期若遇此
  形即停报。
- 嵌套 List(Dual)/List(F64) 等异构 join：join_types 逐元臂只覆列表
  元组异构（G42），嵌套 List 内 Dual 与 F64 的 join 未实测，本门不
  取、登记顺延。
- hetero F64 位：muse #36655 裁不立项、继续登记，现行响亮拒 4011
  是对的，等用户解封新功能再议。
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
  1. Pair 1：两守卫 Tri 形参（is_integer/is_atom，无 is_float）的
     守卫读法若实测不对（m_ia_a minim 对拍不合），即停报——不得改
     为三守卫或改 fnlower 大改。
  2. Pair 1：m_ia_ret 若实施后翻转（ret 侧被动），即停报——ret 臂
     本门不动。
  3. Pairs 2/3：任一 G24/G25 既有形翻转（dual_*、tri_*、list_tri_dual_arg
     任一 exam 不合），即停报——两臂不得改 G24 Dual 语义。
  4. Pairs 2/3：§3 所列四枚边界负例（neg_dual_int_arg、
     neg_dual_fa_unguarded、neg_dual_unguarded_use、neg_dual_cmp）
     任一枚翻转（由拒变过），即停报。
  5. 实施中遇 Tri→B 转发形（§5），即停报、不自行立项。
  6. MISMATCH 0 硬线：普查任一探针 MISMATCH 即停报，不许调金标
     迁就实现。
  7. cases.rs 拆分若导致 exam 对拍数变，即停报、恢复后再拆。
- 风险：盒负载抖动（本 PLAN 工两轮 exec 被后台化，SSH 往返 30–78
  秒）——实现与全量跑须等重活位空、开工前重核；超时打断时进度留
  /tmp/g45-plan-check/progress.txt，由主会话派续接工（本门已有前
  例）。board 超时则备案走待发文件，不谎称已发。
- 待定：无。本 PLAN 0 TBD；§1 的 (F64,Dual)/(Atom,Dual) 路线出入
  （Dual 转发臂 vs trace→Tri）交 muse 在批复中裁定；批复前不实现。
- 实施顺序：先 pair 1（trace 臂 + minim 对拍 + 两守卫读法核验），
  再 pairs 2/3（argpush 臂 + return 臂 + minim 对拍），最后 exam
  注册（cases.rs 先拆）+ 普查探针 + 全量验收。任一步 tripwire 即
  停。
