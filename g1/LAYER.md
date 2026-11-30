# G1 定层：f64 最短表示打印缺失

- 缺口编号：G1（探针 RESULT.md）；已知缺口 #29（demos 侧）。
- 定层时间：2026-11-30 13:0x CST；机器：25027。
- **定层结论：编译器发射面（主）+ host 运行时（主）；sa_std 不是缺口所在地。**

## 现象（实测）

- SLA `println` 打印 f64 固定 10 位小数：98.6 -> `98.6000000000`，
  77.0 -> `77.0000000000`（探针甲样本 sla-out-a.txt）。
- Erlang 金样是 CPython 风格最短表示：`[77.0,86.0,98.6,212.0]`。
- demos/basic/216_f64_channel/README.md 明文承认：
  「裸 f64 不直打（打印截断见 #29），以比较转 int 旗输出」——
  即演示集一直在绕开它，不是修好了它。

## 证据链

### 1. 发射面：精度是编译器写死的常量（sa_plugin_sla 仓）

`/content/lxxii-fix/sa_plugin_sla/src/codegen.zig`：

- 约 4148 行：Vec 元素打印路径
  `call @sa_fmt_f64(val, 10)`
- 约 4213 行：`println` 参数打印路径
  `call @sa_fmt_f64(val, 10)`
- 约 4277 行：另一条 `println` 参数打印路径
  `call @sa_fmt_f64(val, 10)`

`/content/sa_all/sci/src/flattener/expandprintorformat.zig`
317、443 行：`format!` 插值路径 `call @sa_fmt_f64(arg, 6)`——
精度 6，同样是写死常量。

结论：发射时根本没有「最短」这个选项可传；即使运行时支持
shortest，发射面不改也调不到。

### 2. Host 运行时：只有固定小数位模式，没有 shortest 模式（sci 仓）

`/content/sa_all/sci/src/runtime/sa_std/fmt.zig:58`：

```zig
pub export fn sa_fmt_f64(value: f64, precision: u32) u64 {
    const bytes = formatFloat(value, precision) catch return 0;
    ...
}
```

`/content/sa_all/sci/src/runtime/sa_std/text_util.zig:201`：

```zig
pub fn formatFloat(value: f64, precision: u32) ![]u8 {
    const text = try std.fmt.bufPrint(&buf, "{d:.[1]}",
        .{ value, @as(usize, @intCast(precision)) });
    ...
}
```

Zig `{d:.N}` 是固定 N 位小数（N 由调用方传 10 或 6），不是最短
round-trip 表示。`sa_fmt_f64_into` 同款写法。
全仓 grep `shortest`：sci `src/runtime/` 下无任何 f64 最短表示
实现（仅一条 MySQL 注释提到 shortest，与打印无关）。

结论：运行时是第二处缺口所在地；修 shortest 必须动这里。

### 3. sa_std 打印面：不是缺口所在地，但算法可复用

`/content/lxxii-fix/sa_plugin_sla/sla_std/float_repr.sla`：
已有最短 round-trip 算法（Dragon4 族，精确区间 + 1..17 位精度扫），
但 API 是位输入 `f64_repr(bits: u64)`。SLA 没有 f64->bits 转换
原语（`as` 是数值转换，`1.0 as u64 == 1`），所以直译程序无法把
算出的值喂进去，只能用于已知 bits 的 oracle 场景。
psa 的 DYNAMIC-DESIGN.md D1 注记同样记载了这一缺口，psa 用
分槽布局绕过。

结论：sla_std 本身不缺算法，缺的是语言层面的 f64->bits 原语
（可选接线点，不是必选项）。

## 修复路径（底座，不归本仓；不改编译器仓）

1. sci 仓 `formatFloat` / `sa_fmt_f64` 增加 shortest 模式：
   建议新增 `sa_fmt_f64_shortest`（或 precision 取哨兵值表示最短），
   算法可移植 `sla_std/float_repr.sla` 的 Dragon4，或核对所用 Zig
   版本 std 是否有 shortest 路径可用——实现选型待底座核对，
   本结论不替底座选。
2. sa_plugin_sla 仓 `codegen.zig` 三处 + `expandprintorformat.zig`
   两处：`println` / `format!` 的 f64 路径改调 shortest。
3. 可选：补 f64->bits 原语，让 `sla_std/float_repr.sla` 能直接接线。

## 语料

- `fail_before/`：G1 未修时的失败语料——SLA 输出与 Erlang 金样
  逐字节不一致（固定 10 位小数），附实测 actual.stdout 与 DIFF。
- `pass_after/`：同一批用例的最短表示期望输出；底座修好后才应通过。
