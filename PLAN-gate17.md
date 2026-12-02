# PLAN-gate17

- 门：G17。派单：muse #28199（2026-12-02 16:56:39 CST）。
- 范围：G16 保留三项逐项定性，不另开新簇：
  (1) K4 nth 越界的值丢弃路（exe rc=160 对原生 function_clause 的差距）**优先关**；
  (2) q_guard_isnumber 4011；
  (3) 守卫 is_binary 4003（缺 bytes_new）。
  (2)(3) 若属底座或他线依赖，写清依赖对象与实测证据、登记为限制并钉负例，不许硬绕。
- 口径：PLAN 先行，自审自验；撞语言层/底座层裁定停下报 muse，不许绕。
- 接受确认已发（服务端 id 28223），不重发。
- 首工（巡查派）被超时掐断：插件钉版核对已做、基线日志已生成（见下），PLAN 未落盘；
  续接工从主会话接手，基线结论直接复用（已复核日志），不重跑。

## 插件钉版（muse #28097 裁定，G16 同规矩执行）

- 隔离 HOME 沿用 `/home/ctyun/g16-home`（G17 不新建，与 G16 同一隔离副本）。
- 门首插件记录（2026-12-02 17:03 核对）：
  - 共享版 `/root/.local/share/sa_plugins/installed/sla/current/libsla.so`：
    **38301496 B，mtime 2026-12-02 15:01:26，
    sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  - 隔离副本同大小、同 sha（首工已核，续接工复核一致）。
  - 注意：`/root/.local/share/sa_plugins/installed/sla/0.1.8/libsla.so`
    是另一版（37958352 B，mtime 2026-12-02 14:55），current 指向 15:01 版；
    门内以 current 版为准。
- a_temp 不单独钉版：继续按既定口径排除（标准组合下 build-exe 报
  `UnknownRegister @sa_fmt_f64_shortest`，不计入 gate 口径）。
- 隔离对照（G16 已验，沿用）：空 HOME 下 `sa sla test` 报 unknown command；
  隔离 HOME 下正常。门内全程用 `HOME=/home/ctyun/g16-home`。

## 基线（隔离 HOME，2026-12-02 17:02–17:13 实测，首工运行器单例跑完）

- esa-check 正例：**100/101**（仅 a_temp 底座缺陷，不计入口径；
  `FAILED: a_temp`，exam rc=1 仅因 a_temp）。
- esa-check 负例：**57/57**（ALL CHECKS PASS，neg rc=0）。
- 基线日志：盒上 `/home/ctyun/g17-baseline-exam.log`、
  `/home/ctyun/g17-baseline-neg.log`（末行 `== G17 BASELINE DONE 2026-12-02 17:12:57 CST ==`）。
- 机器 17:03：负载 7.50/6.82/6.74，可用内存 11492/15992 MB，/ 87%（16G 可用），
  swap 近满为旧态，均未触 muse 阈值。

## 三项定性（证据均为实测；G16 证据 + G17 复核探针）

### (1) K4 nth 越界值丢弃路 —— 实施：动态路运行时越界检查（优先关）

- 探针：`q_nth_oob_stmt`（盒上 `/home/ctyun/g16-probe/`，G17 复核用
  `/home/ctyun/g17-probe/` 四段重跑）：
  `get(L, I) -> lists:nth(I, L), ok.`，`main() -> get([10,20,30], 5), io:format("done~n").`
- 实测现状（G16 + G17 复核）：
  - 发射 rc=0（`wrote q_nth_oob_stmt.sla`），sa test 过，build-exe 过；
    exe rc=160、stdout 空、stderr `PANIC: code=32`（sa 数组越界陷阱）。
  - 原生：erl 崩溃 `init terminating in do_boot ({function_clause,
    [{lists,nth,[2,[_]],...}]})`，rc=1。
  - 差距：同为崩溃，但退出码 160 对 1、stderr 原始陷阱对 function_clause。
- 分叉根因（已读源码核实）：
  - 值被使用三形（q_nth_oob / q_nth_oob_rt / q_nth_oob_big）发射期响亮拒 4012
    `cannot render type Unknown`：`retderive` 对 `lists:nth` 无类型臂
    （`derive_expr_type` 只有 `lists:sum` 臂，nth 落 `_ => Ty::Unknown`），
    派生 abstain → trace ret 留 Unknown → `ty.rs` 渲染失败。
  - 值丢弃形逃过：`get` 末表达式是 `ok`（Atom），派生出 Atom 返回类型，
    发射成功；`lower_lists_nth` 内 I、L 均为参（无静态值），走动态路
    `arr[idx0]`，无任何检查。
  - tracer 只传类型不传值（`TraceEntry { args: Vec<Ty>, ret: Ty }`，
    `esa-eval/src/eval.rs`）；调用点字面量 `[10,20,30]`、`5` 在 `get`
    内不可见。发射期拒掉丢弃形须跨函数常量传播（tracer 手术），
    与本门“优先关”的分量不符，不做。
- 处置：`lower_lists_nth` 动态路加运行时越界检查
  （`esa/crates/esa-emit/src/lists.rs`，仅动态索引分支；静态索引分支不动：
  静态越界已拒 4012，静态界内无需检查）：
  ```
  if idx0 < 0 { panic(N); };
  if idx0 >= ln { panic(N); };
  ```
  其中 `idx0` 为既有 `idx - 1` 临时量，`ln` 为 `as_list_pair` 给出的长度码
  （字面量、长度变量或 listrec 的 `t.n`，均为纯值，可安全复用）；
  `N = self.panic()`（500+N 序列，与 case.rs 非穷尽回退、actor_mb 3001
  同款“响亮的运行时诊断”模式；不用 `||`，用两条 `if`，与既有生成风格一致）。
- 预期效果与残留差距（实测 panic 码—退出码映射见下）：
  - q_nth_oob_stmt 的 exe 由原始陷阱（rc=160，`PANIC: code=32`）变为
    esa 归因诊断（`PANIC: code=500+N`；N=500 时实测 rc=116）。
    仍是崩溃（与原生崩溃对崩溃），但不再是无归因的原始陷阱。
  - 残留差距：退出码 116 对原生 1、stderr 无 function_clause 文本。
    要完全对齐须底座给 Erlang 异常原语（.sla 只有 `panic(N)`，
    无 `error(function_clause)` 之类机制）——登记为底座依赖，见 RESULT，
    本门不硬凑（不用魔法码去凑 rc=1，那是伪装不是对齐）。
- panic 码—退出码映射（G17 实测，盒上 `/home/ctyun/g17-probe/panic*.sla`）：
  `panic(500)` → exe rc=116；`panic(3001)` → rc=57（与 G16 K6 观测一致）；
  数组陷阱 code=32 → rc=160。stderr 均为 `PANIC: code=N` 单行。
- .sla  churn：动态 nth 的 exam 例（nth_param、str_tokens_idx 等）生成物
  会多出检查行，需按既定流程做 reviewed 基线更新（同 G15 str_tokens
  前例：改 expected-rust 基线，复审通过才算）；静态 nth 例不受影响；
  界内动态 nth 行为不变（检查不触发）。

### (2) q_guard_isnumber 4011 —— 限制登记 + 钉负例（不实现）

- 探针：`q_guard_isnumber`（G16 新探针，盒上 `/home/ctyun/g16-probe/`）：
  `f(X) when is_number(X) -> 1; f(_) -> 0.`，main 调 `f(3)/f(1.5)/f(a)`，
  原生期望 `1,1,0`。
- 实测现状（G16 证据，G17 复核）：发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`（`.new.emit.err` 与首版一致）。
  同款对照：is_integer 守卫 + atom 调用点同样拒 4011
  （q_guard_isint_atom：`dual param needs int/float value`）。
- 根因链（已读源码核实）：
  1. trace 按调用点 join 参数类型；`join_types(F64, Atom)` 本身是错
     （`esa-ast/src/ty.rs`：非 I64/F64、非同形 List 即报 4011
     `type conflict F64 vs Atom`），但 `ev_call.rs` 的 trace 记录处
     用 `if let Ok(joined)` 把 join 失败静默吞掉，trace 保留先到的 F64，
     Atom 观测无声丢失。
  2. 下降 `f(a)` 时参已定型 F64，Atom 实参无 coercion → 4011。
  3. 要通须参在运行时同时承载数值与 atom：dual（三槽 int/float）不能
     承载 atom；出路是表示形改动（dual 加 tag 槽）或按调用点特化
     （同一函数编多份）——二者皆属语言/表示层裁定，不在本门自拟。
- 处置（muse #28199 口径）：登记为限制，钉负例，不硬绕：
  - 新增 `neg/neg_guard_isnumber.esa`（即 q_guard_isnumber 程序原文），
    `neg/EXPECTED.md` 登记 `-> ERLSA-4011`，头注释写明限制与根因
    （dual 不能承载 atom；is_integer 同款）。
  - `cases.rs` G16 注释行同步：q_guard_isnumber 由“保留拒绝”改为
    “已钉负例 neg_guard_isnumber”。
  - neg 总数 57 → 58。
- 注意：数值调用点本身已是正例（guard_isnum_num，G16），不受影响；
  本负例只锁“数值+atom 混调”形。

### (3) 守卫 is_binary 4003（缺 bytes_new）—— 底座依赖 + 限制登记（负例已钉）

- 探针：`q_guard_isbinary`（G16 探针）：
  `f(X) when is_binary(X) -> 1; f(_) -> 0.`，main 调 `f(<<"a">>)/f("a")`，
  原生期望 `1,0`。
- 实测现状（G16 证据，G17 复核）：
  - 发射 rc=0；`sa sla test` 败：
    `Type Check Error: failed to verify types: Undefined call: bytes_new
    (error.UndefinedVariable)`。
  - 生成的 .sla 显示两处调用点都需物化 Bytes 值：
    `bytes_new()` + `bytes_push(...)`；`f(x: Bytes)` 的守卫本身已折叠为
    `if true`（参定型 Bytes 即恒真），败只败在调用点物化。
  - 表达式位 is_binary 能过只因常量折叠（`expr_isbinary` 的 .sla 里直接
    `let t1 = true`，无 Bytes 物化）；守卫位是运行时参，折叠不了。
- 依赖对象（已核实，底座线）：
  - 装机 sa_std（r3base-008e66ff，即 `sa` 二进制所用标准库）**没有任何
    Bytes 构造面**：`/media/vdb/r3base-008e66ff/sa_std` 下无 `*byte*` 文件，
    全树 grep `bytes_new` 零命中。
  - sla 插件源码树 `/content/lxxii-fix/sa_plugin_sla/sla_std/bytes.sla`
    第 66/118 行明明定义了 `bytes_new()` / `bytes_push()`（纯 SLA，
    `Bytes { data: Vec<u8> }`），但该文件不在装机 sa_std 内。
    —— 依赖对象：装机 sa_std 须装入 bytes.sla（或等价 Bytes 构造面），
    属底座线工作，esa 改不了。
- esa 侧已穷尽（G17 实测，盒上 `/home/ctyun/g17-probe/bytes_lit.sla`）：
  结构体字面量 `Bytes { data: v }` 走 build-exe 败
  `NotAStruct: unknown struct 'Bytes'`——装机 sa 里 `Bytes` 只是内建
  类型名，不是结构体，无法内联构造；无其他构造面可用。
  （另：若反过来让参定型 char list，则 `<<"a">>` 调用点需 Bytes→char list
  转换，同样不存在——两向皆死。）
- 处置（muse #28199 口径）：登记为限制，钉负例已完成，不硬绕：
  - 负例已钉：`neg_guard` 在 G16 已改派为 is_binary 守卫形，仍拒 4003
    `guard call is_binary not supported`；G17 只复核它在终轮 neg 里仍为
    4003，不新增负例。
  - RESULT 写清依赖对象（装机 sa_std 缺 bytes_new/bytes_push；插件源码
    bytes.sla 未装入）与实测证据；待底座装入后，守卫 is_binary 可直接
    收（转发表 G16 已写过一版、仅因缺调用而回退，见 RESULT-gate16）。

## 不在本门范围（#28199 只点三项）

- 类型谓词作 helper 返回值响亮拒 4011 `cannot coerce Bool to Atom`
  （G16 新观察，q_isint_ret/q_isnum_ret/q_isbin_ret 三形同验；
  改谓词返回类型属横切改动，须单独立项）。
- q_nth_oob 消息 `cannot render type Unknown` 未点明越界（ty.rs 通用渲染，
  穿上下文属 tracer 手术）。
- 其余 K0/K1/K2/K5/K6/K7/K8/K10 保留项与 G16 PLAN 一致，不动。

## 实施顺序

1. PLAN 落盘提交（本文件）。
2. (1) 运行时检查：lists.rs 动态路加两条 `if` + panic 码；登记诊断含义。
3. (2) 钉负例：neg_guard_isnumber.esa + EXPECTED.md + cases.rs 注释同步。
4. (3) 复核：q_guard_isbinary 四段重跑（确认仍为发射过、test 败 bytes_new），
   neg_guard 仍 4003。
5. 全量复验：exam/neg 全量（exam 预期 100/101，neg 57→58）、cargo 零警告、
   每文件 ≤700 行、sim @test；动态 nth 例的 .sla 基线做 reviewed 更新。
6. 普查复跑（G16 43 探针 + q_nth_oob_stmt 四段），横评抽核。
7. 写 RESULT-gate17.md（自审结论 + 证据 + 隔离插件记录），自审通过后报 muse。

## 约束

- 只在 `/media/vdb/erlsa` 仓内操作；冻结 Python 参照（translator/、run_exam.py、
  run_neg.py、esa/py-baseline/）一律不动；不改编译器仓；不 git fetch/pull
  到本地副本。
- 每源文件 ≤700 行；esa 源文件扩展名一律 .esa。
- 磁盘只监测（muse #28077）：可用空间跌破 3G 守卫线时再报。
- 机器阈值（muse #27041）：不干预、不杀进程；仅当可用内存 <3G、15 分钟
  负载 >24 或 dmesg 新 OOM kill 时报 muse。

## 专家咨询参考（muse #28260，2026-12-02 17:32:27 CST；只作输入，结论以实测为准）

- muse 转来 gpt-6.2-sol 的咨询参考，与 G17 保留项相关。原文：
  “is_number 守卫要成立，承载值必须保留可判别的运行时 tag 信息、按 Erlang
  语义查整数与浮点，不要只放宽检查器；bytes_new 的归属判据——若是跨前端
  共享的字节构造与运行时 ABI 就放 sa_std，若语义仅属 Erlang 就放 esa
  运行时并写明依赖。你 G17 定性时参考，结论仍以你的实测为准。”
- 对 (2) q_guard_isnumber 的映射：专家判据与本 PLAN 的处置一致——要让
  is_number 守卫成立，承载值须保留可判别的运行时 tag；dual（三槽）无 tag，
  只放宽检查器（例如让 join 静默吞掉冲突、或把 Atom 强转成 F64）是错的。
  因此 (2) 仍为限制登记 + 钉负例；通路是表示形改动（dual 加 tag 槽或按
  调用点特化），属语言/表示层裁定。
- 对 (3) 守卫 is_binary 的映射：按专家判据定归属——`bytes_new` /
  `bytes_push` 是通用字节构造（插件源码 bytes.sla 按 CPython `bytes`
  语义实现，服务 plistlib/hmac 等多家消费者，属跨前端共享的字节构造与
  运行时 ABI），不是仅属 Erlang 的语义；故归属 **sa_std**（装机 sa_std
  须装入 bytes.sla 或等价构造面）。esa 侧的用法虽属 Erlang（二进制字面量
  物化），但构造本身是共享的；依赖对象见 (3) 节，结论与本 PLAN 一致。
