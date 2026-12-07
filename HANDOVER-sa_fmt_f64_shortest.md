# 交接件：@sa_fmt_f64_shortest 底座缺口（G48 附带）

- 日期：2026-12-08 CST；随 G48 PLAN（PLAN-gate48.md）同提交落盘。
- 派单：muse #40176/#40177（2026-12-08 03:42 CST）其一：缺口出 minim 与修复面归属。
- 结论：缺口在 **Kit 侧**——sla 插件（钉版 87b451bc 的 libsla.so）发射了对
  `@sa_fmt_f64_shortest` 的调用，但 sa_std 既未在接口中声明它、也未提供
  它的实现。esa 树内无此符号、无法修；本件只交接，不含修复代码。
- 影响：全部 float 直印 end-to-end 不通（build-exe 撞墙）；exam 全仓回避
  float 输出；bench a_temp 跳过；sala 示例避开 float 打印。

## 1. 现象与最小复现

build-exe rc=1（其余三段皆 rc=0：esa emit、sa sla test 均通过）：

```
error[UnknownRegister]: callee is not declared
    tmp_1 = call @sa_fmt_f64_shortest(tmp_0)
```

### minim 1：裸 float 字面量直印（m_fp_plain.esa，md5 6bd97d8a…）

```erlang
-module(m_fp_plain).
-export([main/0]).
main() ->
    io:format("~p~n", [1.5]),
    V = 2.5,
    io:format("~p~n", [V]).
```

### minim 2：record 字段 float 直印（m_fp_field.esa，md5 f4b217af…）

```erlang
-module(m_fp_field).
-export([main/0]).
-record(r, {f}).
main() ->
    R = #r{f = 1.5},
    io:format("~p~n", [R#r.f]).
```

### minim 3：float 列表直印（a_temp，bench/native/a_temp.erl，摄氏转华氏后印 float 列表）

### exam 例（G47 验收原文）：dual_float_ret.esa（md5 11cc2350…）、
### dual_atom_ret.esa（md5 73136f6f…）——emit 与 sa-test 已通，只卡 build-exe

新鲜复现（当前 HEAD 3445549，2026-12-08 03:56:19–03:56:52 CST，
`/tmp/g48-plan-check/`，负载约 3.4）：

- m_fp_plain：EMIT rc=0、SLA-TEST rc=0、BUILD-EXE rc=1，
  trap `{"trap":"UnknownRegister","trap_code":1007,
  "file":"/tmp/g48-plan-check/m_fp_plain.sa","line":20,
  "source_text":"    tmp_1 = call @sa_fmt_f64_shortest(tmp_0)",
  "message":"callee is not declared"}`。
- m_fp_field：同错，`.sa` line 29，
  `tmp_3 = call @sa_fmt_f64_shortest(tmp_2)`。
- sa-test 对三形皆 rc=0——缺口只在 build-exe（链接/声明解析），
  不在类型检查。

## 2. 归属证据链（全部实测，非推断）

1. **被调函数不存在于接口**：生成 `.sa` 首部 `@import "sa_std/fmt.sai"`；
   `sa_std/fmt/fmt.sai` 全文只声明两个 float 格式化函数，无 shortest：
   ```
   5:@extern sa_fmt_f64(value: f64, precision: u32) -> u64
   11:@extern sa_fmt_f64_into(value: f64, precision: u32, out: ptr, out_cap: u64, &out_len: ptr) -> i32
   ```
2. **不存在于运行时导出**：`nm -D libsa_std.so`（r3base-008e66ff/zig-out/lib/）
   导出 `sa_fmt_f64`、`sa_fmt_f64_into`、`sa_fmt_i64`、`sa_fmt_u64`、
   `sa_fmt_bool`、`sa_fmt_bytes`（各带 `_into`）及 `sa_fmt_buffer_*`，
   无 `sa_fmt_f64_shortest`；`nm libsa_std.a` 同样无此符号。
3. **不存在于任何 sa 侧源码**：`grep -r "f64_shortest"` 扫
   r3base-008e66ff 全树（除 zig-out/.git）结果为空；扫
   `sa_plugin_sla-53c` 树同样为空。
4. **调用由插件发射**：字符串 `sa_fmt_f64_shortest` 在钉版插件
   `/media/vdb/plugin-87b451bc/zig-out/lib/libsla.so` 中出现 **3 次**，
   在 `sa` 二进制中出现 **0 次**；即 `.sla`→`.sa` 降级时由插件把
   `println("{}", <float>)` 展开为对该函数的调用（同文件内其他被调
   函数 `sa_fmt_buffer_data/len/free`、`sa_print_bytes`、`sa_mem_set`
   均正常解析，报错只针对此一函数）。
   盒上插件源码树（sa_plugin_sla-53c）中查不到该字符串，发射点的
   具体行号在盒上无法定位——Kit 侧自行定位。
5. **esa 侧无此符号**：`grep -r "sa_fmt_f64_shortest"` 扫
   erlsa `esa/crates/` 结果为空；esa 只在 `.sla` 层发射
   `println("{}", <float>)`，降级发生在下游。esa 侧无法通过改名、
   改打印形态绕过（被调函数根本不存在；G47 §7 同款禁令）。
6. **全仓核查**：225 枚 exam 例的 golden 中仅 dual_float_ret 与
   dual_atom_ret 含 float 输出——全仓 exam 在回避 float 直印，
   与该缺口一致（G47 PLAN §1.3）。

## 3. esa 侧需求（给 Kit 的语义口径）

esa 需要的是**最短往返（shortest round-trip）** float 格式化，
即 Python `repr(float)` / BEAM `~p` 打印 float 时的语义：
输出能无损读回同一 f64，且为最短形式（`1.5` 印 `1.5`，
不是 `1.500000`）。依据：esa `esa-ast/src/ty.rs:36` 注释
"Python repr(float): shortest round-trip"。

现有的 `sa_fmt_f64(value, precision)` 是**定精度**格式化，
不能替代：精度取多少都会改输出（`1.5` 在 precision=6 下
会变成 `1.500000`，与 BEAM 金标逐字节比对冲突）。

## 4. 建议修复面（Kit 裁定，二选一）

- **(a) 首选**：在 sa_std fmt 中补声明 + 实现
  `sa_fmt_f64_shortest(value: f64)`（`fmt.sai` 加 `@extern` 声明，
  实现侧提供最短往返格式化；复用既有 buffer 机制
  `sa_fmt_buffer_data/len/free`，与插件已发射的调用形态一致）。
  插件不用改。
- **(b) 备选**：改插件降级，float 直印改调已有的
  `sa_fmt_f64` 并算一个“恰好最短”的精度。语义风险大
  （精度与最短往返的等价性须逐值证明），不推荐。

以 Kit 裁定为准；本件不替 Kit 选。

## 5. Kit 修复后的复核步骤（不在本门做，待 muse 另派单）

1. 盒上重跑本件 §1 三个 minim 的 build-exe，应 rc=0；
   exe 输出与 BEAM 一致（m_fp_plain 印 `1.5` / `2.5` 各一行）。
2. 重验 exam 例 dual_float_ret、dual_atom_ret 与 bench a_temp
   的 build-exe；三枚全通后方可重回正例计数
   （224/227 → 227/227），由 muse 派单复核，不在本门扩范围。
3. 全量回归：普查 133、横评 9/9、bench54，确认无翻转。

## 6. 证据索引

- 派单 muse #40176/#40177（ts 1796672556 / 1796672567）；G48 PLAN。
- G47 PLAN §1.3 / §2.4（定层三形 + 全仓核查）、RESULT §6（登记）。
- 新鲜复现日志与产物：`/tmp/g48-plan-check/`（`m_fp_plain.esa/.sla/.sa`、
  `m_fp_field.esa/.sla/.sa`，各段 `.emit/.test/.build.out/.err`；
  探针脚本 `/tmp/g48-probes.sh`，本地存档
  `~/workspace/goals/25027/hidden_files/g48-probes.sh`）。
- 接口：`/media/vdb/r3base-008e66ff/sa_std/fmt/fmt.sai`；
  导出表：`nm -D /media/vdb/r3base-008e66ff/zig-out/lib/libsa_std.so`；
  插件：`/media/vdb/plugin-87b451bc/zig-out/lib/libsla.so`
  （钉版 87b451bc，md5 `f6880394e0a624e48fac67fe488f3b5f`）。
