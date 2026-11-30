# erlsa 门 0 — 结果

- 任务来源：中继 #24004（立项批准，用户亲令）+ #24006（G3 定案：混合门）。
- 门 0 时间：2026-11-30 13:06–13:15 CST；机器：25027；仓：/media/vdb/erlsa。
- 工具链：Erlang/OTP BEAM 13.2.2.5，sa 0.1.11-优化
  （/media/vdb/r3base-008e66ff/zig-out/bin/sa），zig（/tools/zig/zig）。

## 总判

**门 0 通过：Erlang 前端第一刀可切静态子集 + 顺序模拟 actor。**
模式匹配、递归、算术、guard、列表、位语法构造/解析、错误元组均可
直译且值正确；actor 按顺序模拟子集交付（非真并发，已响亮标注）。
G1 已定层（底座修，语料已备）；G2 已登记为独立底座缺陷（本仓绕开）；
G3 混合门已落地；G4 渲染缺口可接受（验收改断言口径）。

## 分段结果

| 段 | 内容 | 结果 |
|---|---|---|
| 段 1 | 建仓 + G1 定层 + fail-before/pass-after 语料 | 定层完成，中继 #24022 已报 |
| 段 2 | G3 顺序模拟子集（sim/） | @test 2/2 过，样本 CMP-OK |
| 段 3 | 语料扩容（exam/ 新扩 5 例）+ G2 绕开文档 | @test 5/5 过，CMP 5/5 OK |

全量复核（2026-11-30 13:15 CST）：@test 7/7 通过，
build-exe 输出与金样逐字节比对 6/6 一致（含 sim 样本）。
考试集总规模：探针 3 例 + 新扩 5 例 = 8 例，全部通过。

## G1 定层结论（段 1，详见 g1/LAYER.md）

定层：**编译器发射面（主）+ host 运行时（主）；sa_std 不是缺口所在地。**
- 发射面：sa_plugin_sla/src/codegen.zig 三处 `call @sa_fmt_f64(val, 10)`
  写死精度，format 路径为 6（expandprintorformat.zig:317/443），
  发射面无 shortest 选项。
- 运行时：sci/src/runtime/sa_std/fmt.zig:58 `sa_fmt_f64` ->
  text_util.zig:201 `formatFloat` 用 Zig `{d:.N}` 固定小数位；
  sci runtime 全仓 grep shortest 无 f64 最短实现。
- sla_std：`sla_std/float_repr.sla` 已有 Dragon4 最短算法，但 API 是
  位输入 `f64_repr(bits: u64)`，SLA 无 f64->bits 原语，无法接线。
- 修复路径（底座，不归本仓）：sci 给 formatFloat/sa_fmt_f64 加
  shortest 模式 + codegen 三处改调 shortest；可选补 f64->bits 原语。
- 语料：g1/fail_before（8 例实测复现，cmp 首行即差，
  0.1+0.2 被截成 0.3000000000）/ g1/pass_after（同批最短期望）。

## 缺口清单（门 0 终态）

- **G1（底座）：f64 无最短表示打印。** 已定层，语料已备，待底座修。
- **G2（底座缺陷，已登记，不归本仓）：`Vec<f64>` 下标读回全为 0.0。**
  本仓绕开写法：定长数组 + struct 返回（见 docs/G2-WORKAROUND.md）。
- **G3（前端+底座）：SLA 无 actor/并发原语。** #24006 已定案走混合门：
  门 0 顺序模拟子集照现行口径交付（sim/，三级响亮标注：文件头 /
  模拟点注释 / sim_diag 诊断，诊断码 3001）；底座原语另行立线，
  原语就绪后前端再切换、模拟子集降为兼容层。
- **G4（底座）：bytes 无字符串渲染。** 可接受：语义全对、仅渲染差，
  验收改断言口径（binary2 例：负载字面量打印 + @test 逐字节断言）。

## 从 psa 与 gosla 借的套路

- psa：动态随源语言、静态随 SLA（本仓 8 例全走静态面）；f64 位缺口
  的分槽绕法可复用；验收口径「失败也是数据，记 FAIL-TO-COMPILE +
  精确缺口，不改规格迁就前端」（frontend-bench SPEC.md）。
- gosla：门禁（.erl -> .sla -> build-exe -> diff expected.stdout，
  转不过的用 expect.refused 定位拒收，永不静默错码）；前端只做
  AST->AST 翻译与语义映射，检查与运行复用 SLA 编译器；标准库建模
  复用 sla_std；发射器与底座缺口分离记账（G1/G4 底座、G3 前端+底座、
  G2 底座缺陷）。
- frontend-bench：参考实现产金样，三前端同规格对拍，输出逐字节一致；
  本仓每例的 expected.stdout 即原生 Erlang 金样。

## 第一刀该切哪里、最大风险

- 第一刀：静态子集（模式匹配深度、guard、列表、二进制、错误映射）
  + 顺序模拟 actor；G1 待底座修好后重跑 fail-before/pass-after 验收。
- 最大风险：G3 顺序模拟被误读为真并发——已用三级标注防范，
  但任何消费方（测试、报告、诊断）都必须原样展示 sim_diag 标注，
  不得只贴 stdout；G2 的 Vec<f64> 读 0 是静默错值（非报错），
  新样本若误用 Vec<f64> 会无声算错，须守定长数组写法。
