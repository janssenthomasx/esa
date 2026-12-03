# RESULT-gate20

- 门：G20。派单：muse #29053（2026-12-03 04:39:10 CST）。续跑令：muse #29193（2026-12-03 06:39:35 CST）。
- PLAN：`/media/vdb/erlsa/PLAN-gate20.md`，提交 be725bc。
- 总判：**G20 通过**，自审通过。

## 隔离插件记录（muse #28097 裁定，G16 同规矩）

- 隔离 HOME：`/home/ctyun/g16-home`（沿用 G16 副本，未新建）。
- 插件：`/home/ctyun/g16-home/.local/share/sa_plugins/installed/sla/current/libsla.so`
  **38301496 B，mtime 2026-12-02 15:01:26，
  sha256 83f37a7ec33250c6f00774e92509e19fb71533aec07f933dc72b51153be743c4**；
  与共享 /root 版同大小、同 sha（门首 06:48、普查 08:51、G19 普查 09:06、
  横评 09:17 脚本内记录、门末 09:21 五次核对一致，门内未被换过）。
- a_temp 不单独钉版（按裁定，继续排除口径）。

## 0. 上游条件复核（PLAN §0，实测为准）

### (a) is_number 运行时标签——未变，仍是已登记限制

- `q_guard_isnumber` 现二进制复核仍发射期响亮拒
  `[ERLSA-4011] cannot coerce Atom to F64`；根因不变（G17 已核：
  trace join F64/Atom 失败被静默吞掉、dual 三槽不能承载 atom；
  通路是表示形改动，属语言/表示层裁定）。G20 不碰；
  限制登记与负例 `neg_guard_isnumber` 维持。

### (b) bytes_new——可用，G19 纠正站得住（本工活测补验）

- `sla_std/bytes.sla` md5 `8d2a855a0bf224c6e445d83ff56150e8`，含
  `bytes_new` 等 25 个 `fn bytes_*`；与
  `/media/vdb/sunny-work/sa_plugin_sla/sla_std/bytes.sla` 同 md5
  （门首 04:45–04:50 首工复核）。
- 本工活测（09:24，隔离 HOME，手写 `/tmp/t_bytes_g20.sla`：
  `bytes_new()` + `bytes_len` 断言）：`sa sla test` rc=0
  （1 passed）、`build-exe` rc=0、exe rc=0。G19 纠正站得住。

## 基线（隔离 HOME，门首）

- esa-check 正例：**127/128**（仅 a_temp 已知底座缺陷，不计入口径）。
- esa-check 负例：**62/62**（`ALL 62 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`，rc=0）。
- 基线日志：盒上 `/home/ctyun/g20-baseline-exam.log`、
  `/home/ctyun/g20-baseline-neg.log`（首工后台任务，
  2026-12-03 04:58:36–05:45:30 CST）。与 G19 结论一致，无回归。

## 实施内容

### (1) Item 1a — maps:get 返回 map 的分类（outlayout.rs）

- `outlayout.rs`（439 行）：把 `maps:get` 纳入 map 构造调用表，
  get 臂返回 map 时走 map 构造路径，为 Item 1b 的深拷贝提供
  分类依据。

### (2) Item 1b — get 臂嵌套深拷贝（maps_rt.rs）

- `maps_rt.rs`（668 行，净减 27 行）：get 嵌套臂改调递归
  `deep_copy_map_out`；先把嵌套值绑到 temp 再逐对深拷贝并加
  容量 panic 检查。旧发射无容量检查、遇超容会越界写；新发射
  响亮 panic——行为等价或更安全。

### (3) Item 2 — 二进制字面量作 map 键（maps.rs）+ List(Bytes) @test（testassert.rs）

- `maps.rs`（699 行，净增 0 行）：`Value::Bytes` 按 Bytes 键计
  （`bytes_eq` 比较），与运行时 maps 操作一致。
- `testassert.rs`（427 行）：List(Bytes) @test 断言改走 fresh
  temp，不再索引 `[Bytes; N]` 数组（该数组形无运行时打印/索引
  面，是 q_bin_keys @test 败因）。

### (4) 新正例 3 个（cases.rs 注册，619 行）

- map_get_deep3、map_get_deep3b、map_bin_keys；expected .sla
  均已生成并审读（geta/getb 分类为 map 返回；get 臂先绑嵌套值到
  temp 再逐对深拷贝并加容量 panic 检查；map_bin_keys 为
  `MapPair_Bytes_I64`，@test 用 fresh temp 调 `bytes_len`/`bytes_get`）。

### (5) 三旧正例 expected 基线更新（Item 1b 发射改动的直接后果）

- map_nested_arg、map_rt_put_nested、map_rt_widen_cap：全量 exam
  首轮 emission diff，非行为错。更新前逐例手工验证：`sa sla test`
  rc=0、`build-exe` rc=0、exe rc=0、stdout 与 golden 逐字节一致。
  旧版备份 `/tmp/exp-map_{nested_arg,rt_put_nested,rt_widen_cap}.sla.old`；
  新版与 exam 生成的 `gen/main.sla` 逐字节一致；
  map_rt_widen_cap 的 138 行 diff 经筛查全属 get 臂改法 + temp
  重编号，无其他构造改动。先例：G15 str_tokens baseline 更新
  同款做法。

## 保留项（全部钉负例或登记，4012 除注明外）

- is_number 运行时标签（4011，需表示形改动，语言层裁定）。
- 单函数混 binary+string 调用点（q_guard_isbinary：BEAM `[1|0|]`
  vs EXE `[1|1|]`，SLA-TEST rc=1；param join 致 is_binary 误判
  true，需语言层裁定；G19 普查两边完全相同）。
- q_rt_byteskey_keys（List(Bytes) 无运行时打印形，4012，打印
  子系统另议）。
- q_binkeys2/q_binkeys3 曾为 @test 败因（`[Bytes; N]` 数组索引），
  本门随 testassert 修复转通，见普查。
- 其余：K8/K6/K7/K0/L16/K5/K10 等既有登记维持。

## 验证（实现后，隔离 HOME）

- cargo build --offline：rc=0（18.18s），touch 重编全量抓
  warning/error 为零（日志 `/tmp/g20-build.log` 仅 3 行）。
- esa-check 正例：首轮 **127/131**（07:04–07:51，日志
  `/home/ctyun/g20-exam.log`；FAIL 为 a_temp + 三发射 diff）；
  基线更新后第二轮 **130/131**（07:55–08:43，日志
  `/home/ctyun/g20-exam2.log`；仅 a_temp FAIL）——达到 PLAN 目标。
  map_get_deep3、map_get_deep3b、map_bin_keys 及三更新基线全 PASS。
- esa-check 负例：**62/62**（`ALL 62 NEGATIVE CASES REFUSED WITH
  EXPECTED CODES`，rc=0；日志 `/tmp/g20-neg.log`）。
- 每文件 ≤700 行（print.rs 700、maps.rs 699、lib.rs 698、expr.rs
  693、maps_rt.rs 668、cases.rs 619、outlayout.rs 439、
  testassert.rs 427）。
- sim @test：esa-check 内含，通过正例 @test 均过。
- 普查复跑（隔离 HOME）：
  - G20 的 8 探针（盒上 `/home/ctyun/g20-census.log`，
    08:51:26–08:55:19）：与 PLAN §2 基线（04:50 表）对照，
    **5 处预期改进 + 1 处回归守门通过 + 2 处保留**——q_get_deep3、
    q_get_deep3b 由 4012 转全程通过（exe 与 BEAM 一致）；
    q_bin_keys、q_binkeys2、q_binkeys3 由 @test 败转全程通过
    （exe 与 BEAM 一致）；q_get_alias 通过（回归守门）；
    q_guard_isnumber 仍 4011 保留；q_rt_byteskey_keys 仍 4012
    保留。无回归。
  - G19 的 26 探针（盒上 `/home/ctyun/g19-census.log`，
    09:06:28–09:10:00，实路径重跑）：与 Dec 2 备份
    `/home/ctyun/g19-census-g19.log` 机器比对，**25 项完全一致，
    唯一差异 q_bin_keys**：旧 EMIT rc=2（4012 拒）→ 新全程通过、
    exe 与 BEAM 一致——为本门预期改进；零回归。
    q_guard_isbinary 的已知保留异常两边完全相同。
  - 备注：G20 普查的 04:50 基线原始日志已被 05:59 部分复跑覆盖
    （见过程事故），对照以 PLAN §2 表为准；05:59 部分复跑的
    日志现存 `/home/ctyun/g20-census-0559-partial.log`（仅 6 探针、
    被中断，q_get_deep3/3b 当时已通过，binkeys 三例 @test 仍败
    ——与 testassert 修复时序一致）。
- 横评抽核（9 程序，隔离 HOME，盒上 `/home/ctyun/g20-cross.log`，
  09:17:35 完成）：x_nth_literal、x_nth_param、x_str_tokens_idx、
  x_fib20、x_sum100k、x_nested、x_bubble、x_strcat、x_wordfreq，
  **9/9 stdout 与 BEAM 逐字节一致**。（日志尾标误写
  "G19 cross sample done"，系脚本 sed 漏改尾行字面量，妆点问题，
  不重跑。）

## 自审

- 结论：**G20 通过**。
- 依据：正例 130/131（仅 a_temp 已知底座缺陷、插件钉版未变，不计入
  口径）、负例 62/62、cargo 零警告、每文件 ≤700 行、sim @test 过、
  普查复跑（8+26）仅预期改进与保留项、无回归、横评 9/9。
  PLAN 目标（正例 130/131、负例 62/62）已达成。
- 过程事故（已处理，不影响结论）：
  - map_bin_keys 两次瞬时 FileNotFound（06:53、06:55，三例联跑时
    `sa sla test` 报 `error: FileNotFound`）：单例/双例/三例重跑均
    通过；两次失败时根盘 / 仅剩 1.7G（99%），重跑通过时 / 已回升
    （07:02 为 29G）。记为相关、因果未证实，不作定论。
  - G19 普查首轮（08:55–08:58）被环境因素掩盖：全部走到
    build-exe 的探针均 rc=1 `error: NotDir`。已定位：
    `/home/ctyun/g19-probe` 是符号链接 →
    `/media/vdb/root-moved/g19-probe`（07:02:50 被移走，g13–g19
    探针目录及 g13-golden、g13-maps、“下载”同批被移；g20-probe
    仍是实目录）。隔离验证：同 .sla 输出到 /tmp rc=0、输出到
    g19-probe（经链接）rc=1、输出到实路径 rc=0——`sa build-exe`
    经该符号链接写 -o 时必报 NotDir，与本次改动无关。首轮日志
    已被实路径重跑覆盖（脚本第二处 sed 未命中 LOG 行，重跑写回
    同一 `/home/ctyun/g19-census.log`）；其结论（全部 build-exe
    失败皆为 symlink 所致）在覆盖前已确立。
  - 05:59 部分复跑覆盖了 04:50 基线日志：备份时文件名误标为
    baseline-0450，实为 05:59:17 开始的部分复跑（仅 6 探针、被
    中断）；已更名为 `/home/ctyun/g20-census-0559-partial.log`。
    04:50 基线以 PLAN §2 表为准。
  - 协调令 #28844：06:10 依 muse #29137 暂停，等 Kit 报结束；
    06:39 muse #29193 准续，开工通告 #29211。考试首轮与
    splice87（07:16–07:35）及 Kit t100k 重建（07:21–07:30，
    muse #29281 杀掉第三组 build）重叠，内存 07:27 跌至 2.7G；
    muse #29267 曾许 G20 考试继续（内存破 3G 先停）。考试第二轮
    仅尾部约 9 分钟与 codebuddy seg20 启动重叠。普查/横评开工前
    均实测 slot（minisplice build 08:43–08:47 等过空闲后才开工；
    codebuddy seg20 为轻量 node 循环，~10% CPU、~440MB，未计重活）。
  - splice86 的公告与实测一度不符：#29168（06:22）称开始，06:48
    实测无 sa/zig 进程；后续收件箱 #29218（06:53）报结束
    （strconv 修复版，281,965 行，sha a28d84be…），与实测一致
    ——06:48 时该作业已近尾声或处于轻量间隙。无撞车。
  - 磁盘：/ 06:17:56 跌至 2.8G（已报 #29164），06:31:40 再跌
    2.8G（已报 #29180），06:48 仅 1.7G（99%），07:02 回升 29G
    （/tmp 25G→1.8G，探针目录被移走所致），08:06 为 52G。按
    muse #28077 只监测、不清理，跌破 3G 线才报。
  - SSH 出口 198.19.0.1:3128 间歇重置：09:06 左右备用与主地址
    先后被重置，VPS3（46.8.78.81:25027）可用，指纹一致；
    durable known-hosts 仍为
    `~/workspace/goals/25027/hidden_files/known_hosts_25027`。

## 提交

- PLAN：提交 **be725bc**（1 文件，+168）。
- 实现 + 注册 + 基线：提交 **f823707**（11 文件，+486/−189，父提交
  be725bc）。源文件 5 个（maps.rs、maps_rt.rs、outlayout.rs、
  testassert.rs、cases.rs）；expected .sla 新 3 个（map_get_deep3、
  map_get_deep3b、map_bin_keys）、更新 3 个（map_nested_arg、
  map_rt_put_nested、map_rt_widen_cap）。
- 机器 09:23 CST：负载 1.85/2.36/2.45，可用内存 10448/15992 MB，
  / 52G（55%）、/media/vdb 335G（29%），02:10:14 后无新 OOM。
