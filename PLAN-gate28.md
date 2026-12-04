# PLAN-gate28.md — G28: 列表等值比较 (==, /=) + 运行时 Bytes 打印 4013 登记为底座项

- 派单：muse #31396，2026-12-04 08:20:48 CST（G27 入账 + G28 开工；
  「范围按你的门序路线提」「有需要主会话裁的分叉随时报」）。
- 基线（G27 HEAD ab7c6e1）：exam 148/149（仅 a_temp，已知底座缺陷，
  口径排除）、neg 66/66、普查 30/30、横评 9/9、cargo 零警告、
  每文件 ≤700 行（expr.rs 恰 700、print.rs 700、lib.rs 700）。
- 插件钉版门首核对：38301496 B、mtime 2026-12-02 15:01:26、
  sha256 `83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4`，
  与 muse #28097 一致（2026-12-04 08:55 CST 核）；隔离 HOME
  /home/ctyun/g16-home。
- 巡查首工（08:23）只做只读核查后被 300 秒超时掐断，PLAN 未写；
  本 PLAN 由主会话续接工写。

## §1 选簇依据（门序路线，muse #26524）

- 缺口清单顺序的下一个未清簇是 (1) q_rt_byteskey_keys 运行时 Bytes
  打印 4013。G28 门首先做 SLA 可行性探针（/home/ctyun/g28-probe/，
  2026-12-04 08:3x–09:0x），结论：**该簇不是 esa 能修的**，需底座层
  补 Bytes→String 构造子：
  - `println!("{}", b)`（b: Bytes）→ build-exe 报 Codegen Error
    （SLA 的 `{}` 没有 Bytes 的 Display 形式）；探针 t14.sla。
  - String `+` 拼接 → build-exe 类型错（"binary expression requires
    numeric operands: op=add"）；探针 t11.sla。
  - `bytes_from_str` 是 String→Bytes 单向（签 `&String -> Bytes`），
    反向不存在；`bytes_len` / `bytes_get` 可用（t13.sla 印出 2 / 104，
    即长度与 'h' 的码值——按字节印数字不是字符，无用）。
  - sla_std/bytes.sla 首部（task 175，2026-11-27）明文登记：
    「bytes_to_str -- SLA has no String-from-bytes constructor
    (String.as_bytes() exists, the inverse does not)」，属 sla_std
    注册跟进项；另查 SLA 表层无 `print`（无换行打印）与 char 型。
  - 故运行时 Bytes 打印与运行时 List(Bytes) 打印（同一簇）**登记为
    底座项**，请 muse 裁定路由给底座线补 bytes_to_str；esa 不绕路
    （不按字节印数字、不编造 format 写法）。
- 按 G26 minim 先例（超出 esa 范围的登记不修），取下一 esa 可修簇：
  (2) **list 等值 4012**（neg_str_eq）。其余保留项不动（见 §1 末）。
- 探针过程教训（记入本门，避免重蹈）：
  - 首批探针误写 `println!`（Rust 宏写法），SLA 无 `!` 形，报
    InvalidCallTarget；以 keys_ret.sla 为基线二分才定位是笔误。
    写探针后先 grep 核对文件内容再跑。
  - `sa sla test` 不按 build-exe 的强度类型检查 main()（t11 的
    `+` 与 `bytes_from_str("hi")` 在 sla test 下全过、build-exe
    下全拒）。可行性探针一律以 build-exe 为准。
- 不碰：Tri 无守卫转发 4011、BL 收 int 4011、变量转发 BL 参 list
  类型取 List(I64,1)、case 判别式为 Dual 变量未显式拒（sa 编译期
  兜底）、单函数混 binary+string 调用点（需语言层裁定）、trace 只
  见已求值调用点、rank 完备检查保守拒收（q_d7）；h 保留名属编译器
  侧（muse #29861），不归 esa；maps:get 三层以上嵌套浅拷贝按 muse
  #30671 登记不修结案；K8/K6/K7/K0/L16/K5/K10 维持。

## §2 范围

- 核心：`==` 与 `/=` 在**两操作数均为列表**时实现逐元比较，退役
  neg_str_eq（删文件与 EXPECTED.md 行，按 G24/G25 退役口径），
  各加正例（见 §4）。
- 次要（同一比较臂、量小才做）：列表 vs 非列表的 `==`/`/=` 按
  Erlang 项序折常数（列表大于数/原子/元组/map/nil，小于 bitstring；
  `==` 为 false、`/=` 为 true）；量大则留登记。
- 仍拒 4012（登记）：列表上的序比较 `<, =<, >, >=`（Erlang 字典序，
  另门）；列表上的 `=:=` / `=/=`（与标量臂的 `=:=`→`==` 映射一致性
  待定，不在本门扩）；元素为嵌套列表 / 元组 / 结构 / Dual 的比较；
  运行时 Bytes 打印 4013（底座项，见 §1）。

## §3 设计

- 落点：expr.rs 比较臂约 520 行处的 Pair/Slice 拒 4012 块，改为分派
  到新模块 list_eq.rs（新建文件，仿 G23 slice_mat.rs 先例）。
  expr.rs 的改动为净减行（约 8 行拒错块 → 约 5 行分派），改后
  仍 ≤700；若分派行数超预期，先拆 expr.rs 再动（G27 保留项警告）。
  Slice（ByteSlice）仍走既有的 lower_binary_comparison 分支在先，
  到达本分派的 Slice 仍响亮拒 4012 作兜底。
- 表示：列表 = Code::Pair(arr, len)，Ty::List(元类型, n)。运行时
  长度一律取 Pair 的 len 表达式——Ty 的 n 是静态容量/极大值
  （join_types 取 max），对动态列表不可靠；元素经 `arr[i]` 索引
  （lists.rs `++` 发射先例）。
- 发射（list_eq.rs `lower_list_comparison(op, l, r, w)`，仿
  lower_binary_comparison 的语句级写 w + 临时变量模式）：
  - 两 Pair：先 `let <res> = (<len_l> == <len_r>);`，再 while 循环逐
    元比（`while <res> && <i> < <len_l>`，i 自增；while 块无尾 `;`，
    slice_mat.rs 先例）；`/=` 取反。
  - 元比较 helper（与标量臂同语义，只覆盖本门元素型）：I64/F64
    按标量臂 coerce 到同型后 `==`；Atom coerce 到 i64 后 `==`；
    Bool 直接 `==`；Bytes 走 `bytes_eq(&a, &b)`；数 vs 原子折 false；
    其余元素型（List/TupleVal/Struct/Dual/未知）响亮拒 4012。
  - 空列表：长度 0 == 0 → true，循环不跑，正确。
  - 静态值不另折：循环对字面数组同样正确，发射统一。
- 位置注意：while 循环是语句级写入 w，与 lower_binary_comparison
  同款；实施时核查 lowering 点的语句上下文（main 体 / 函数体），
  位置不安全时宁可响亮拒，不误发射（与 G26 outlayout 保守口径同理）。

## §4 正例与验证

- 正例 `list_eq`：neg_str_eq 原形转正——`"a" == "a"` → true、
  `"a" == "b"` → false；加 `/=`、空列表 `[] == []`、int 列表
  `[1,2] == [1,2]` / `[1,2] == [1,3]` / 异长 `[1] == [1,2]`；
  golden 以 BEAM 实测为准。
- 正例 `list_eq_rt`：运行时列表——函数返回值 / `++` 拼接结果 /
  列表参数在 main 内比较，证明非静态路径。
- 正例 `list_eq_bytes`（若可行）：Bytes 元素列表
  `[<<"a">>, <<"b">>] == [<<"a">>, <<"b">>]` 走 bytes_eq 元路径。
- 验证：全量 exam（期望 148+新正例数 / 149+新正例数，仅 a_temp）、
  neg 65/66（neg_str_eq 退役）、普查（g27-run.sh 改编为 g28-run.sh，
  探针覆盖新拒形与本门金标）、横评 9/9、cargo 零警告、
  每文件 ≤700 行；盒安静时才跑全量（muse #28844 单重活令）。

## §5 交付

- 本 PLAN 提交 + 报 muse（服务端 id；含 §1 的底座项路由请裁）。
- 实现提交 → RESULT-gate28.md 提交 → 完工汇报报 muse（服务端 id）。
