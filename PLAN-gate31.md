# PLAN-gate31.md — G31: Bytes 元素列表相等补全（list_eq_bytes）

- 派单：muse #32041，2026-12-04 14:57:44 CST（G30 收账 + G31 开工；
  主题 list_eq_bytes，DEF-BYTES-ARR 已落地 87b451bc 解锁，PLAN 先行）。
- 基线（G30 HEAD 087e859）：exam 155/156（仅 a_temp，已知底座缺陷，
  口径排除）、neg 70/70、普查 47/47、横评 9/9、cargo 零警告、
  每文件 ≤700 行（expr.rs 699、print.rs 700、list_eq.rs 487、fnlower.rs 669、
  case_value.rs 277）。
- 插件钉版变更（本门关键）：隔离 HOME /home/ctyun/g16-home 门首仍是旧钉版
  （38301496 B、2026-12-02 15:01:26、md5 642948f1ce9b5e9cd8bad1207e8e8451、
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4）；
  muse #32041 称 87b451bc 已装双 HOME 并 md5 核对 f6880394。实测：
  /media/vdb/plugin-87b451bc/zig-out/lib/libsla.so 与 /root/.local/…/0.1.8/libsla.so、
  /home/ctyun/.local/…/current 与 0.1.8 均为 md5 f6880394e0a624e48fac67fe488f3b5f
  （38718624 B，2026-12-04 14:54），与 muse 所称一致；隔离 HOME 未被覆盖。
  已按 muse“装机已换到该构建”的意图切换隔离 HOME：旧钉版整目录备份至
  …/installed/sla/pinned-20261202/（md5 复核 642948f1…），新构建四文件
  （libsla.so、sap.json、sap.lock、permissions.lock）拷入 current/，复核
  md5 f6880394e0a624e48fac67fe488f3b5f、
  sha256 308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1、
  38718624 B、2026-12-04 14:54。sap.json 唯一差异：language_extensions 增 ".gsa"。
  本门新钉版即此（门末再核对一次）。
- 巡查首工（14:56 轮）只做了插件核查未写 PLAN；本 PLAN 由主会话续接工写。
  首工未向 muse 发过 G31 消息（#32041 之后 beacon 只发了 #32044「收到」问候回复）。
- 门首盒况（15:05–15:13 CST）：Sunny oracle（vext-fix，remed-full.list）与
  mexext sa build-exe（push10588）在跑，负载 ~3.9–5.4，可用内存 ~10.3–10.6G。
  PLAN 与探针为轻活；实现构建与全量跑须等盒安静（muse #28844 单重活令），
  跑前发占场通知、跑前回 muse 进程已起。

## §1 选簇依据

- 派单即范围：muse #32041 点名 list_eq_bytes（G28 挂起项，muse #31944 解封）。
- G28 偏差登记（RESULT-gate28.md §3.1）：SLA 数组存不住 Bytes 载荷——
  字面量与下标赋值后 bytes_len 均为 0、bytes_eq 空对空恒 true；函数返回含
  Bytes 数组的结构体致段错误（t17/t18）。属底座层缺陷（数组的 Bytes 移动/
  拷贝语义），与 bytes_to_str 同类，已登记为底座项请 muse 路由。
  muse #31944：Kit 的 DEF-BYTES-ARR 已落地（插件 87b451bc），list_eq_bytes 解封；
  muse #32041：装机已换到该构建。
- 复核探针（/home/ctyun/g31-probe/，2026-12-04 15:08–15:11，新插件 87b451bc，
  隔离 HOME 已切换；G28 原探针 .sla 原样重跑）：
  - 已通（翻绿）：t21 字面量 [a, b]（bytes_len 1、bytes_get 97、
    bytes_eq(a, b) false、bytes_eq(a, a2) true）；t22 下标赋值（lens 1/1、
    gets 97/98）；t23 bytes_push 数组（lens 1/1、eq false）；t17 while 循环
    填表 + 结构体返回（eq true/true、lens 1、gets 97/97，无段错误）；
    list_eq_bytes 全探针（SLA-TEST 1 passed，exe 输出 true/false/true/false/true
    与 BEAM 一致——注：main 的打印为静态内联字面量，实证在 @test 断言）。
  - 仍坏（底座残留）：t18 直接字面量返回结构体 `MkOut { vals: [a, b], n: 2 }`
    仍段错误（exe rc=139）。与 t17 的唯一差别是结构体字段数组由字面量直接
    初始化 vs while 循环下标填充。手写 .sla 直测，属底座层缺陷（结构体字面量内
    Bytes 数组的移动/拷贝语义），不在 esa 发射侧；登记不修，本门不绕。
  - 结论：DEF-BYTES-ARR 修好了数组载荷本身（字面量/下标/bytes_push 三形）与
    while 填充后返回结构体的路径；list_eq_bytes 正例（G28 既定 .esa 形：
    f 单元素 + mk while 填充形）可落；t18 形仍为底座项，立普查探针登记，
    不立正例、不阻塞本门。

## §2 范围

- 核心：Bytes 元素列表相等补全。list_eq.rs 的 Bytes 元路径已在 G28 落地
  （元素臂：Ty::Bytes 对走 bytes_eq(&lc, &rc)；发射正确，待底座修好即通——
  RESULT-gate28.md §3.1）。本门：确认该路径在新插件下全通，立正例；
  若实测发现发射侧仍有缺口（例如 Bytes 列表参数的类型 join、helper 返回的
  Pair 码），在 list_eq.rs 内修，不动 expr.rs/print.rs（均近限，先拆分再动
  是硬规）。list_eq.rs 内 G28 期的旧注（arrays hold no Bytes payload）按实测更新。
- 正例两件（沿用 G28 既定 .esa 形，金标由 BEAM 实测）：
  - list_eq_bytes：f 单元素 Bytes 列表 ==（<<"a">> vs <<"a">> / <<"b">>）+
    mk 双元素 ==、/=（G28 探针 .erl 原样，5 行输出 true/false/true/false/true）。
  - list_eq_bytes_rt：运行时形——helper 返回 Bytes 列表（while 填充形，t17 式）
    与参数、++ 拼接的 ==、/= 对照。注：t18 形（结构体字面量直返）不入正例。
- 负例：新增 1 条 neg_list_eq_bytes_nested（嵌套 Bytes 列表
  [[<<"a">>]] == [[<<"a">>]] 响亮拒 4012；嵌套列表元素比较仍在 G28/G29 登记边界内）。
  其余 Bytes 相关拒绝（Bytes 打印 4013）不动。
- 普查：G30 的 47 个探针复跑无回归 + 新 q_list_eq_bytes_* 探针：
  - q_list_eq_bytes_lit（字面量 [a, b] ==，t21 形）、q_list_eq_bytes_sub
    （下标赋值形，t22）、q_list_eq_bytes_push（bytes_push 形，t23）、
    q_list_eq_bytes_mk（while 填充结构体返回，t17 形）、q_list_eq_bytes_t18
    （直接字面量返回结构体——预期仍段错误 rc=139，登记为底座残留，不计失败）、
    q_list_eq_bytes_ord（Bytes 列表 < 走 bytes_cmp？先探针：若通则记为附带通过，
    若拒 4012 则登记——G29 的 lower_list_ord 已有 Bytes 元 bytes_cmp 路径，
    列表序比较的 Bytes 元是否打通待实测）。
  - 另：q_list_exact 探针注释过期（仍写“stays refused 4012”），本门顺手更新
    （G30 RESULT §5 留）。
- 验收目标：正例 156 → 158（+2：list_eq_bytes、list_eq_bytes_rt）、
  负例 70 → 71（+1：neg_list_eq_bytes_nested）、普查 47 → 53（47 基线 + 6 新探针）、
  横评 9/9、cargo 零警告、每文件 ≤700 行。
- 不碰：t18 形底座残留（登记）；Bytes 打印 4013 与 List(Bytes) 打印 4013（底座）；
  空列表字面量/空串类型推断；嵌套/原子元 =:= 与序比较（登记）；Tri 4011、
  BL 4011、单函数混 binary+string、rank 保守拒收、trace、cons 带尾、h 保留名
  （编译器侧）；maps:get 三层以上嵌套浅拷贝（muse #30671 结案）；K8/K6/K7/K0/L16/K5/K10 维持。
- 附带注意：`sa sla test` 已提示废弃（建议改 `sa test <file.sla>`），普查脚本仍用
  旧形且可用；本门不改调用形，只记一笔，待底座过渡完成后再跟。

## §3 风险与待定

- 新插件 87b451bc 除 DEF-BYTES-ARR 外的改动未逐项核对（sap.json 仅
  language_extensions 增 ".gsa"；构建体积 38301496 → 38718624 B）。全量 exam 即
  回归网：若旧正例出现非 a_temp 的新 FAIL，先二分是底座行为变化还是 esa 回归，
  再定是修是报 muse。
- t18 形若在实现探针中发现 esa 发射侧亦有责（例如结构体字面量字段的数组码生成），
  需另行评估——PLAN 暂按纯底座登记；实现时若证据指向 esa 侧，立即停下报 muse，
  不擅自扩范围。
- 盒上重活未停：实现构建与全量跑须等盒安静；若 muse 另有占场安排，PLAN 报 muse
  后按 muse 的口径走。
