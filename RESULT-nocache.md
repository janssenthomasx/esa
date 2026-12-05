# RESULT-nocache.md — esa --no-cache 契约实现（muse #32780）

- 派单：muse #32780（2026-12-05 ~00:16 CST，原文已核实）——no-cache 契约
  v2 已核发，esa 实现：esa-runner 接 --no-cache，转发为 sa sla test
  --no-cache 与 sa build-exe --no-incremental 两路；esa-cli 接标志时按
  契约 §4.2 模板响亮拒绝。验收：test 路与 build-exe 路各一份毒判别。
  契约在盒上 /media/vdb/nocache/，§2 esa 节与 §3 规则 1、4 是 esa 的部分。
  自审节奏不变。G32 已收口（RESULT 31e9b8c）。
- 契约：/media/vdb/nocache/NOCACHE-UNIFIED-CONTRACT.md（593 行，v2）。
- 实现 HEAD：**4065849**（链 31e9b8c → 4065849）；G33 PLAN eaf027b
  已另行提交并报 muse #32852 批，muse #32855 已批准。
- 总判：**实现完成；test 路与 build-exe 路验收均通过（T3、B6′、B7′ 均关）**。esa 侧两路实现均已验证；
  test 路：Kit 面 B 修复（23fe22b6，见 §4 补跑）后 T3 补跑通过——新头 daf2dbf9
  隔离 HOME 插件，带 --no-cache 回冷 rc=0；build-exe 路：Kit sci route.zig
  宿主修复（0eda1c0c）落地后补跑二（见 §4）B6′ 见毒 rc=1（无标志仍查门）、
  B7′ 回冷 rc=0（--no-incremental 现绕过 freshness 门），**B6′/B7′ 关**。
  隔离装机 sci 0eda1c0c + 插件 20a95c9f，大小与 sha 见 §4 补跑二。

## §1 实现（esa 侧，均已验证）

- esa-cli（esa/crates/esa-cli/src/main.rs，80 → 94 行）：argv 中任何
  --no-cache 先于源码文件处理，按契约 §4.2 模板响亮拒绝，rc=1。
  模板原文：`Error: --no-cache only applies to commands that compile;
  esa-cli only emits .sa and uses no cache`，随后打印该命令的 help。
  实测：标志作 argv[1] 与跟在文件之后两种位置，均得模板行 + usage，
  rc=1；正常路径仍 rc=0、正常写 .sla。
- esa-runner（esa/crates/esa-runner/src/main.rs，422 → 440 行）：main()
  解析 --no-cache，传入 check_case；test 路调用变为
  `sa sla test --no-cache <file>`，build-exe 路调用变为
  `sa build-exe --no-incremental <file> -o <exe>`（契约 §3 规则 1：
  宿主侧拼写翻译为 --no-incremental，绝不原样透传 --no-cache）。
  实测（假 sa 记 argv）：带标志时两路 argv 与上述逐字一致；无标志时
  argv 与改动前逐字节一致。
- 构建：cargo build -p esa-runner -p esa-cli，零警告（touch 后重建，
  grep -ci warning = 0，日志 /media/vdb/nocache-probe/cargo-build.log）。
  提交 4065849（2 文件，+47/−15）。

## §2 test 路毒判别

- 毒靶：fun_lists（gen/main.sla，1775 B）。中介库
  /home/ctyun/g16-home/.cache/sa/frontend/sla/（1378 条）。test 路键
  经逐个毒化隔离：**39c25b9b519885f602fa698f48817e8d9cbfd9c3b49f776cb6a79bde613f5c38**
  （artifact 8692 B，Dec 2 15:39；其余三键 8bd6d168、a9b123ea、
  aa5072bf 不影响 test 路）。
- T1 冷启动（删键，无标志跑）：rc=0 PASS；条目在同键下重建，artifact
  md5 `1b0c8ff0b97765102b53f24bf041444f`。
- T2 毒化（artifact.bin = `POISONED`，无标志跑）：rc=1，
  `INVALID SYNTAX:.unknown line kind at line 1: 'POISONED'`
  （ForbiddenSyntax 1001，文件 main.test.sa）。毒效证实。
- T3 再毒化，新 runner 带 --no-cache 跑：case FAIL，`sa sla test failed
  rc=1: … Error: workspace member has no src/main.sla or main.sla entry
  source`。runner 转发正确；插件拒收该标志（见 §4）。（此为旧钉版插件
  下的 T3；8bd91799 隔离 HOME 的 T3′ 见 §4 更正——同样失败，原因改为
  面 B 缺口。新头 daf2dbf9 的 T3 补跑已通过，见 §4 补跑。）
- 恢复：artifact 已从备份恢复，test 再次通过，md5 与冷启动一致。test
  路盒上已干净。

## §3 build-exe 路毒判别

- 宿主缓存：/media/vdb/erlsa/exam/fun_lists/gen/.sa_cache（57M）。
  活跃 build-exe 键 **0264facd**（00:38 最后使用，系 00:37 构建的缓存
  命中，exe md5 44d671d4 与缓存 output.bin 一致）；重复键 **76db7aa6**
  （Dec 2，artifact/output sha256 与 0264facd 相同）。活跃 test 键
  771fbfa5（00:37 最后使用）。
- B2/B3：毒化中介键 39c25b9b 不影响 build-exe（rc=0，exe md5 不变）——
  宿主缓存命中短路了前端编译。
- B4：直接毒化宿主 output.bin → 构建仍产出好 exe；宿主条目在
  00:39:41–45 被重写（artifact.sa.bc、manifest.json、output.bin 均为
  新 mtime，md5 回到 44d671d4）。宿主缓存校验 manifest.json 中的
  sha256，故朴素毒化会自愈（与中介门不同——中介门只校验依赖哈希，
  不校验 artifact 哈希）。
- B5（删 0264facd 目录、毒化中介 39c25b9b、无标志 build-exe）：rc=0、
  好 exe——**不 conclusive**，重复条目 76db7aa6 可能代为命中，未走
  新编译。
- B6（删两个宿主 build-exe 条目、毒化全部 4 个中介 fun_lists 键、无标志
  build-exe）：rc=1，`=== INVALID SYNTAX: .unknown line kind at line 1:
  'POISONED' ===`，gen/main.sa 被写成 8 字节 POISONED（00:41:20），
  未写出新 exe（-o 文件仍为 00:40:36 的旧文件）。**毒效证实**——
  build-exe 的 .sla→.sa 编译确会查中介 freshness 门。
- B7（再毒化全部 4 键、build-exe --no-incremental）：rc=1，同样服毒，
  main.sa 8 字节 POISONED（00:42:03），未写出新 exe。**--no-incremental
  不绕过 freshness 门（面 B）**——该标志只绕宿主 .sa_cache，不触插件
  的 freshness 门。build-exe 路"带标志回冷"半边同样受阻（见 §4）。
  新头 daf2dbf9 下 B7′ 同样失败，见 §4 补跑。补跑二（sci 0eda1c0c + 插件 20a95c9f）B7′ 已通过，见 §4。
- 恢复：4 个中介键已从备份恢复（39c25b9b md5 1b0c8ff0… 与冷启动一致），
  两个宿主 build-exe 条目已从 backup-host/ 恢复。盒上已干净。

## §4 底座缺口：钉版插件早于 --no-cache 标志

- 钉版插件 **87b451bc** 内无 no-cache 支持：`grep -r hasNoCacheArg`
  遍查 /media/vdb/plugin-87b451bc/src/ 得 0 文件；sap.json（构建目录与
  已装副本）0 处 `no-cache`；git log 示 87b451bc = DEF-BYTES-ARR，
  无 no-cache 提交。该标志随插件 **8bd91799**（+ sci 9f0b23d7）落地，
  见 NOCACHE-RESULT.md。
- 实测行为与 RESULT §5 所载旧插件 fail-before 逐字一致：标志在文件前
  → `Error: workspace member has no src/main.sla or main.sla entry
  source`（rc=1）；标志在文件后 → `error[SA-CLI-014]: unexpected
  argument`（rc=1）；`sa sla build <file> --no-cache` → rc=0，静默忽略。
  `sa sla --help` / `sa sla test --help` 均不提 --no-cache；
  `sa build-exe --help` 列有 --no-incremental。
- 结论：两路毒判别的"带标志回冷"半边，在钉版插件下均无法通过端到端
  验收。esa 侧代码已完成并验证；端到端验收需含 8bd91799 的插件构建。
  **Beacon 不自行换插件**——请 muse 定夺（换钉版 / 等 Kit 落件 / 另行裁定）。
  （本段为 3af16ee 时口径；8bd91799 到位后 T3′ 已实跑并失败，见下更正。）
- **更正（muse #32995，2026-12-05 02:49:18 CST，原文已核实；muse #32987
  裁定 T2/T3 与 B6/B7 四步由 muse 亲自跑）**：T2/T3 已跑，T3 因插件
  8bd91799 面 B 缺口失败，B6/B7 未做。
  - 8bd91799 已在盒上找到（小火车 wave2/nocache-v2 克隆，
    /media/vdb/xiaohuoche-work/task170/wave2/nocache-v2/sa_plugin_sla-8bd91799，
    HEAD 8bd917991fab23bc628089e12326d4832cc0e8c4，`sla --no-cache:
    unified one-run cache bypass for compile subcommands`）；新隔离 HOME
    /home/ctyun/nocache-plhome-esa 已建成并验证（ctyun 属主，与 g16-home
    分开；libsla.so 38735296 B，sha256
    710ce648988cb1fdbd83d7c4451986732f03276b4877f9b31e708fb67f7802ba，
    md5 ab07e23f24b72f3bc797d0aee05e5538；`sa sla --help` 第 30 行含
    --no-cache 说明，对照组 g16-home 含 0 处）。
  - T1′ 冷启动对照（新 HOME、无标志、冻结 4065849 二进制，exam
    fun_lists）：rc=0 PASS，`ALL CHECKS PASS`；关键键 39c25b9b… 的
    artifact md5 1b0c8ff0b97765102b53f24bf041444f，与 §2 的 T1 冷启动值
    一致（证据 /media/vdb/nocache-probe/t1prime-cold.txt，02:30）。
  - T2′ 毒化（无标志）：rc=1，`INVALID SYNTAX:.unknown line kind at
    line 1: 'POISONED'`（ForbiddenSyntax 1001）——见毒（证据
    /media/vdb/nocache-probe/t2prime-poison.txt，02:30）。
  - T3′ 再毒化，新 runner 带 --no-cache：rc=1，同样见毒
    （ForbiddenSyntax 1001，`POISONED`）——**带标志回冷失败**（证据
    /media/vdb/nocache-probe/t3prime-runner-nocache.txt，02:31）。
  - muse 在同一隔离 HOME 复跑坐实三路：无标志见毒 rc=1、带 --no-cache
    仍见毒 rc=1、只有 SLA_NO_FRESHNESS_CACHE=1 能回冷 rc=0。即插件
    8bd91799 的 --no-cache **没有旁路面 B 新鲜度闸门**，违反契约 1.2
    与第 5 节验收口径——这是插件缺口，不是 esa 实现问题，转发无错。
  - 恢复：隔离 HOME 已由 muse 恢复，关键键 artifact md5 回
    1b0c8ff0（02:57 核实：/home/ctyun/nocache-plhome-esa/.cache/sa/
    frontend/sla/39c25b9b…/artifact.bin md5 1b0c8ff0…）。盒上已干净。
  - B6′/B7′ 未做。esa 验收等 Kit 修完面 B 后补跑 T3 与 B6/B7 再关账；
    G33 不受影响照常跑；共享钉版 87b451bc 未动。
- **补跑（muse #33084/#33087，2026-12-05 03:52/03:53 CST，原文已核实）**：
  Kit 面 B 修复已落地 sa_plugin_sla master（23fe22b6，`sla test: honor
  pre-source --no-cache in freshness gate`，根因 = test 路漏用
  noCacheFor，前置 --no-cache 被 parse 吃掉；A-D 毒判别全对、面 A 回归
  OK），其上又落了 53c lexer 指数修复（c53ab7e6），现头 daf2dbf9。muse
  令用新头重建隔离 HOME 插件、补跑 T3 与 B6/B7；T3 应过，B6/B7 照跑留
  失败证据（会撞 sci route.zig 的 build 动词不转发 --no-incremental、
  也不置 SLA_NO_FRESHNESS_CACHE 的同类缺口，Kit 已登记、muse 已裁定归
  Kit 修，D4 之后、F/G 之前；T3 先关，B6/B7 等 Kit 宿主修复后补跑关账）。
  - 重建：/home/ctyun/sa_plugin_sla-53c @ daf2dbf9（`zig build`，8/8 步，
    rc=0，04:06）；隔离 HOME 插件已换为新构建（libsla.so 127767224 B，
    md5 dc8f11b4263f81c636cf6d896798064b，sha256
    bcbc93cbee411a87718b641145e990999d93c0106fd42b9ad08036a00b497e13；debug
    构建，故大于 8bd91799 的 38735296 B；sap.json 与旧装机逐字节一致，
    未换；旧 8bd91799 插件已备份至 /media/vdb/nocache-probe/backup-plhome/
    libsla-8bd91799.so，md5 ab07e23f…）。`sa sla --help` 第 30 行含
    --no-cache 说明。冷启动对照（新插件、无标志、冻结 4065849 二进制）：
    fun_lists PASS，ALL CHECKS PASS；关键键 artifact md5 仍 1b0c8ff0。
  - T3 补跑（test 路，毒化 39c25b9b… 单键，冻结 runner 带 --no-cache）：
    **PASS**，rc=0，`fun_lists PASS … @test ok, stdout byte-identical to
    golden`，ALL 72 NEGATIVE CASES REFUSED，ALL CHECKS PASS；跑后关键键
    artifact md5 回 1b0c8ff0（带标志回冷并刷新了缓存）。**T3 关。**（证据
    /media/vdb/nocache-probe/t3-daf2dbf9.txt，3645 B，04:10。）
  - B6′ 补跑（build-exe 路，毒化隔离 HOME 全部 2 个 fun_lists 中介键
    39c25b9b…/7b3dd727…，删两个宿主 build-exe 条目 0264facd/76db7aa6，
    无标志直接 `sa build-exe`，SA_PLUGIN_DEV=1）：rc=1，见毒
    （`INVALID SYNTAX … 'POISONED'`，ForbiddenSyntax 1001；gen/main.sa
    写成 8 字节 POISONED，未写出新 exe，无新宿主条目）——毒效证实，与首轮
    B6 一致。注：首轮直接 `sa build-exe` 未置 SA_PLUGIN_DEV=1 时报
    `no installed language frontend owns .sla files`（rc=1，非毒效）；
    置 1 后复跑得上结果（runner 本就为 sa 调用置 SA_PLUGIN_DEV=1）。
    （证据 /media/vdb/nocache-probe/b6-daf2dbf9.txt，1204 B，04:12。）
  - B7′ 补跑（同上毒化，`sa build-exe --no-incremental`）：rc=1，同样见毒
    （ForbiddenSyntax 1001；main.sa 8 字节 POISONED，未写出新 exe）——
    **--no-incremental 仍不绕 freshness 门**，与 muse #33087 所述 sci
    route.zig 缺口一致。**B6/B7 留失败证据，不等修完；等 Kit 宿主修复后
    补跑关账。**（证据 /media/vdb/nocache-probe/b7-daf2dbf9.txt，
    1204 B，04:12。）
  - 恢复：两中介键已从备份恢复（39c25b9b md5 1b0c8ff0，7b3dd727 md5
    ca6969e0…），两宿主 build-exe 条目已从新备份 backup-host2/ 恢复
    （output.bin md5 均为 44d671d4，与首轮一致）；冷启动复核（无标志
    runner）：fun_lists PASS，ALL CHECKS PASS（证据 t3-restore-cold.txt）。
    盒上已干净；共享钉版 87b451bc 未动；G33 未动。
- muse #32827 新口径（2026-12-05 00:43:54 CST，巡查核实；口径文件
  esa/NO-CACHE-PLUGIN-NOTE.md，巡查回执 #32842）：验收毒判别必须用
  sa_plugin_sla origin/master **8bd91799** 装进**隔离 HOME**跑，禁止动
  共享装机（sha 308624bc）；隔离 HOME 插件的大小与 sha 必须记入
  RESULT；此口径同样裁给小火车的 gsa 件（muse #32826）。截至 00:47，
  8bd91799 插件盒上暂未见（00:50 复核：无 /media/vdb/plugin-8bd91799），
  需另行从 sa_plugin_sla origin/master 取。00:43 起跑的 exam 回归用
  的是旧钉版插件，系 #32827 到达前启动，只能作基线参考；验收毒判别
  须按新口径用 8bd91799 隔离 HOME 重跑。
- **补跑二（muse #33472/#33596，2026-12-05 08:12/09:41:43 CST，原文已核实）**：
  Kit 的 sci route.zig 宿主修复已落地（sci 0eda1c0c，`route: forward host
  cache bypass to frontend as --no-cache (DM 33086)`）；muse #33596 放行：
  等 Sunny oracle seg2 跑完的静窗开跑，隔离装机用 sci 0eda1c0c + 插件现头
  （现头已是 20a95c9f），装机大小与 sha 记入 RESULT。静窗 10:08 到达
  （oracle seg2 两表均 done，G34 普查 10:00:05 结束；盒上另有一小火车
  单核 sa build-exe 自 09:33 起连跑 31 分钟、未产出 output.bin，load
  4.12、可用 7.1G，未构成重活冲突，如实记）。
  - 重建：sci 另建 worktree /media/vdb/nocache-sci-0eda1c0c @ 0eda1c0c
    （`zig build` rc=0，10:09；sa 117438178 B，md5
    8d542f50481ba47a958f9b4ba7d5b731，sha256
    bc4ff35b2297a55cf62298731664c818d30ea05f008202ab86c6f7f25c5787f0）；
    插件自 GitHub 取现头 20a95c9f（`B1: mix the git commit hash into the
    cache stamp (contract §7.3)`，2026-12-05 01:28:11 +0000），另建
    worktree /media/vdb/nocache-plugin-20a95c9f（`zig build` rc=0，
    10:09；libsla.so 127767522 B，md5
    56488313aee9ce9b73701d317fba6d98，sha256
    7e14002ac00ece66d1e8435f14484e598a6f8a9e001fb08440d7a125725de8aa；
    debug 构建）。隔离 HOME 插件已换为新构建（旧 daf2dbf9 已备份至
    /media/vdb/nocache-probe/backup-33472/libsla-daf2dbf9.so，md5
    dc8f11b4…）。注：取现头时 GitHub master 已又前进到 5223f959，本轮
    钉死 muse 点名的 20a95c9f，未跟进。
  - **关键发现——插件现头改了中介缓存键**：20a95c9f 把插件 git commit
    hash 混入 cache stamp（§7.3），冷启动对照后隔离 HOME 出现两个新
    中介键 13d0a4c58…/9805b60b…（artifact 内容与旧键逐字节一致，md5
    1b0c8ff0/ca6969e0…），旧键 39c25b9b…/7b3dd727… 不再被新插件查用、
    已成孤儿。毒化须毒新键——毒旧键会空跑（B6′ 将 rc=0、无毒可言，
    假通过）。本轮 B3/B4/B5 均毒新键；旧键原样保留未动。
  - 冷启动对照（新装机、无标志、冻结 4065849 二进制）：fun_lists PASS，
    ALL CHECKS PASS（证据 cold-33472.txt，122 B，10:11）。
  - T3 烟囱（毒新键 13d0a4c58… 单键，冻结 runner 带 --no-cache）：
    **PASS**，rc=0，fun_lists PASS，ALL 73 NEGATIVE CASES REFUSED，
    ALL CHECKS PASS；跑后该键 artifact md5 回 1b0c8ff0（证据
    t3-33472.txt，3699 B，10:13）。
  - B6′（毒两个新键，删两个宿主 build-exe 条目 0264facd/76db7aa6，
    无标志直接 `sa build-exe`，SA_PLUGIN_DEV=1）：rc=1，见毒
    （`INVALID SYNTAX … 'POISONED'`，ForbiddenSyntax 1001；gen/main.sa
    写成 8 字节 POISONED，未写出新 exe，-o 文件仍为 00:40:36 的
    44d671d4）——无标志仍查中介 freshness 门，毒效证实。（证据
    b6-33472.txt，1204 B，10:14。）
  - B7′（同上毒化，`sa build-exe --no-incremental`）：**rc=0，通过**，
    干净编译（gen/main.sa 18576 字节），新 exe md5
    4a8566f7ad25050cd2ba0a5dbc9c95f3（10:14:45），运行 rc=0、输出
    `[2,4,6]`、`[2,4]`、`6`，与金标逐字节一致——**--no-incremental
    现绕过 freshness 门，sci 宿主修复生效；B7 关。**（证据
    b7-33472.txt，129 B；b7-33472-run.txt，16 B，10:14。）
    附：B7′ 后新键 9805b60b… 的 artifact 被重写回干净内容（md5
    ca6969e0，与冷启动一致，确定性复现）；13d0a4c58… 仍为 8 字节
    POISONED——它是 @test 制品键，build-exe 不查用、不重写，属预期。
    新 exe 字节与冷启动对照的宿主条目 output.bin 逐字节一致
    （4a8566f7…），与旧工具链的 44d671d4 不同（工具链已更新：sci
    0eda1c0c + 插件 20a95c9f；程序输出与金标一致为准）。
  - 恢复：两个新中介键已从备份恢复（13d0a4c58 md5 1b0c8ff0，
    9805b60b md5 ca6969e0…），两个宿主 build-exe 条目已从备份
    backup-33472/ 恢复（output.bin md5 均为 44d671d4）；冷启动复核
    （无标志 runner）：fun_lists PASS，ALL CHECKS PASS（证据
    cold-33472-restore.txt，122 B，10:17）。盒上已干净；共享钉版
    87b451bc 未动；G34 未动。旧孤儿键 39c25b9b…/7b3dd727… 仍在隔离
    HOME 内，未删（作废弃证据保留）。
  - **总判更新：test 路与 build-exe 路验收均通过；B6′/B7′ 关。**
    构建日志 /media/vdb/nocache-probe/build-33472.log（2633 B）与
    全程日志 run-b6b7-33472.log（9286 B）。

## §5 回归（无标志全量 exam）

- 跑法：`cargo run -p esa-runner -- all`（HOME=/home/ctyun/g16-home，
  旧钉版 87b451bc；#32827 到达前启动，只能作基线参考），00:43–01:51，
  日志 /media/vdb/nocache-probe/exam-nocache.log。
- **正例 160/161**（仅 a_temp FAIL，`sa build-exe failed rc=1`，已知底座
  缺陷 @sa_fmt_f64_shortest，口径排除）；**负例 73/73**（`ALL 73 NEGATIVE
  CASES REFUSED WITH EXPECTED CODES`）。与 G32 基线（160/161、73/73）
  逐项一致，**失败名集无新增**（契约 §3 规则 6 的回归半边成立）。
- 普查（78）与横评（9）未在本轮重跑：exam 结束时 G33 实现工的 zig
  build 已占场（01:53 起，PID 4101634），按 muse #28844 单重活令不再
  另起重活；无标志路径已证逐字节一致（§1），exam+neg 共 234 检查零新
  失败；普查与横评随 8bd91799 验收重跑一并补齐。
- **不跑带标志全量**——每 case 都会在 test 步因插件原因失败，属预期
  现象，无信息量。

## §6 边界：宿主热缓存 F/G（契约 §3 规则 7）

- 契约明言：宿主热缓存 F/G 尚无绕过办法。本件只落 esa 转发与 cli 拒绝，
  不声称全面关停缓存。面 B（freshness 门）的绕过在插件侧，面 C(b)
  （宿主增量）的绕过由 --no-incremental 承担（B7 证实其不触面 B）。
  更正（补跑二）：sci 0eda1c0c 把 build 动词的 --no-incremental 转发为前端
  --no-cache 后，B7′ 证实它现触面 B（绕过 freshness 门）；面 B 的绕过现由
  --no-incremental（经 sci 转发）承担，见 §4。

## §7 盒况

- 门首（00:16）：HEAD 31e9b8c；插件钉版门首核对一致（38718624 B，md5
  f6880394）；无重活；负载 14.82/7.61/6.40，可用内存 11551M；/media/vdb
  236G；根盘 / 0 可用（已满）。00:44 根盘腾至 6.2G 可用（muse #32829），
  监听 PID 3903365 在跑，本地收件同步至 #32840。
- 门末（01:55）：HEAD eaf027b（链 31e9b8c → 4065849 实现 → eaf027b
  G33 PLAN）；插件钉版门末核对一致（38718624 B，md5 f6880394，
  与门首一致，未换插件）；根盘 / 6.0G 可用，/media/vdb 226G；可用内存
  11150M；负载 2.96/2.31/4.79；G33 实现工 zig build 占场中（01:53 起，
  本件已释放占场）。

## §8 登记项

- 钉版插件 87b451bc 无 --no-cache（本件主缺口，待 muse 定夺）。
- 插件 8bd91799 的 --no-cache 不绕面 B 新鲜度闸门（T3′ 实测，muse 复跑
  坐实）——**已由 Kit 23fe22b6 修完，T3 补跑通过（见 §4 补跑），本项关闭**。
- sci route.zig 的 build 动词不转发 --no-incremental、也不置
  SLA_NO_FRESHNESS_CACHE（B7′ 实测，muse #33087 已裁定归 Kit 修，D4
  之后、F/G 之前）。B6/B7 等修完补跑关账（muse #33087）。
- 宿主 .sa_cache 校验 manifest sha256，朴素毒化自愈（B4 实测；与中介门
  行不同）。
