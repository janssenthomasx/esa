# PLAN-gate30.md — G30: 字符串字典序比较与相等补全

- 派单：muse #31768，2026-12-04 12:12:30 CST（G29 入账 + G30 当轮开工；
  「PLAN 先行，主题取 esa 路线图 list 序下一项，无明列则默认字符串字典序比较与相等补全」）。
- 基线（G29 HEAD e41ad63）：exam 152/153（仅 a_temp，已知底座缺陷，
  口径排除）、neg 68/68、普查 41/41、横评 9/9、cargo 零警告、
  每文件 ≤700 行（expr.rs 699、print.rs 700、list_eq.rs 384、coerce.rs 66、cases.rs 438）。
- 插件钉版门首核对：38301496 B、mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与 muse #28097 一致（2026-12-04 12:19 CST 核）；隔离 HOME /home/ctyun/g16-home。
- 巡查首工（12:12 轮）被 300 秒超时掐断，只读未写；本 PLAN 由主会话续接工写。
- 门首盒况（12:41 CST）：两路重活在跑（sa build-exe push10588.sa、
  zig build-exe emit_llvm_llvmc_shim.c），可用内存约 11000M。PLAN 为轻活；
  实现构建与全量跑须等盒安静（muse #28844 单重活令），跑前发占场通知。

## §1 选簇依据

- 路线图无明列下一项：仓库内无「路线图」明列文件（grep「路线图」零命中；
  缺口清单即 G29 RESULT §5 保留项，muse #26524 门序路线）。按派单默认取
  **字符串字典序比较与相等补全**。
- 字符串即字符列表：esa 无 String 类型，Ty 只有 List(I64, n) 字符表（ty.rs）；
  G28/G29 的列表比较 machinery 直接覆盖字符串。探针（/home/ctyun/g30-probe/，
  2026-12-04 12:30–12:41，emission-only，esa 预编译二进制）：
  - 已通（不动）：字面量/参数/helper 返回值的 ==、/=、<、=<、>、>=（p01–p05b rc=0，
    .sla 含 while 循环发射形）；字符串 vs 非字符串项序折叠（p09 rc=0）；
    直接绑定变量比较（p10c rc=0）。
  - 待补（本门）：① 守卫位字符串比较 panic（p08 `S < "m"`、p14 `S =:= "ab"`
    均 rc=1，`Val.code is not a plain string`，val.rs:20）；② case 绑定字符串
    比较 4011（p10/p10d；二分 p10b 证实不含比较的 `length(S)` 也报同一 4011，
    根因为 case 结果绑定，非比较臂）；③ 字符串 =:= / =/= 响亮拒 4012（p07）；
    ④ 空字符串 `""` 发射已通（p06 rc=0，.sla 含 `let t1 = [];` + while 形），
    build-exe 待验（恐撞 G28 `[]` 空数组类型推断缺口）。
  - 登记不修：运行时 `++`（p12 4012）、`if`（p13 4008 子集外）。
- 不转向：本簇即派单默认，无需另行请示方向；PLAN 报 muse 后按派单默认开工实现；
  若 muse 回复改范围，立即调整（主会话转来即调）。

## §2 范围

- 核心一：守卫位字符串比较 panic 改响亮拒绝。`lower_guard`（fnlower.rs）
  的 BinOp 臂在任一操作数为列表（Pair/Slice 码或 Ty::List）时先拒 4012
  （守卫为单表达式、容不下 while 循环发射形；scratch-writer 机制只拦发语句的
  操作数，拦不住比较本身的 as_str() 调用）。正例不立，负例锁定：
  neg_str_guard_ord（`S < "m"`）、neg_str_guard_eq（`S =:= "ab"`）。
- 核心二：case 绑定字符串比较补全。根因在 case 结果绑定（case.rs 侧；
  待实现时定位）：case 臂返回字符表时绑定变量未得 Pair 码，比较臂走标量
  coerce 报 4011。目标：case 绑定列表值时变量得 Pair 码（数组+长度），
  比较/相等走 lower_list_comparison；length 等列表 BIF 同理受益。先探针确认
  修复点（case 结果物化 vs 绑定时 join）；若修复自然推广到一般列表，顺带立
  列表正例一行，不另扩范围。正例 str_cmp_rt（case 绑定字符串 <、==、/=；
  helper 返回与参数对照行）。
- 核心三：字符串 =:= / =/= 补全。字符串元全为 I64，精确相等与 == 一致；
  实现列表 =:= / =/= 的精确元比较（数不 coerce：静态元类型不同直接折
  false/true；join 后含 int/float 混元的仍响亮拒 4012，登记）。
  正例 str_exact（字面量+参数的 =:=、=/=）、str_exact_rt（helper 返回）；
  负例锁定混元与嵌套/原子元的 =:= 拒绝。
- 空字符串：先 build-exe 探针；若通，立正例 str_empty（一行 `"" == ""`、
  `"" < "a"`）；若撞空数组类型推断缺口，登记不修（与 G28 `[]` 偏差同款），
  正例不立该行。
- 验收目标：正例 153 → 156（+3：str_cmp_rt、str_exact、str_exact_rt；
  str_empty 视探针结果）、负例 68 → 71（+3：两守卫 + 一混元 =:=）、
  普查复跑 41/41 + 新 q_str_* 探针（守卫拒、case 绑定、=:= 精确、空串）、
  横评 9/9、cargo 零警告、每文件 ≤700 行。
- 不碰：运行时 `++` 4012、`if` 4008、嵌套列表/原子元比较（G29 登记）、
  Bytes 元素列表比较与 Bytes 打印（底座）、Tri 无守卫转发 4011、BL 收 int 4011、
  变量转发 BL 参 list 类型取 List(I64,1)、case 判别式为 Dual 变量未显式拒
  （sa 编译期兜底）、单函数混 binary+string 调用点（需语言层裁定）、trace
  只见已求值调用点、rank 完备检查保守拒收（q_d7）；h 保留名属编译器侧
  （muse #29861），不归 esa；maps:get 三层以上嵌套浅拷贝按 muse #30671
  登记不修结案；K8/K6/K7/K0/L16/K5/K10 维持。

## §3 风险与待定

- 守卫拒绝口径：若 muse 认为守卫字符串比较应实现而非拒绝，需语言/底座层面的
  守卫求值支持，超出本门——PLAN 已报此口径，muse 回复即调。
- case 绑定修复点未完全定位（只二分到绑定层，未读完 case.rs 物化路径）；
  实现时若发现需动 print.rs（恰 700 行）或 expr.rs（699 行），先拆分再动。
- 空字符串 build-exe 结果未定；exam 总数视探针结果 ±1。
