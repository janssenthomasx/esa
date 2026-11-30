# RESULT — 门 1 第三件：G4 最小复现语料

- 时间：2026-11-30 16:02 CST
- 任务：中继 #24059 队列第三件——G4 的 bytes 渲染缺口补一份最小复现语料放进仓里 g4/ 目录，给底座线留证据
- 场地：/media/vdb/erlsa（git，无远程），语料在 g4/

## 总判

**门 1 第三件通过：G4 最小复现语料已进仓，三例实测输出与缺口描述一致，证据完整。**

## 语料

| 文件 | 内容 | 实测 |
| --- | --- | --- |
| g4-1-println-bytes.sla | `println("{}", b)` 直接打印 Bytes | `Codegen Error: failed to generate SA code: error.CodegenError`，rc=1 |
| g4-2-bytes-repr.sla | `println("{}", bytes_repr(&b))` | 同样 Codegen Error，rc=1 |
| g4-3-workaround-ceiling.sla | 逐字节 bytes_get 以 i64 打印（对照：能工作的上限） | 编译通过，运行输出 `104,101,108,108,111`，rc=0 |

另有 g4/README.md（缺口说明、运行方法、与 c_bits 的对照）与 g4/run.sh（复跑三例，输出写进各 `.expected.txt`）。运行方法：cwd /content/lxxii-fix/sa_plugin_sla，SA_PLUGIN_DEV=1，zig 在 PATH，`sa build-exe <file.sla>`。

## 缺口（3 点，底座源码已核实）

1. SLA 无 bytes→String 构造：`sla_std/bytes.sla` 只有 `bytes_from_str(&String)
   -> Bytes`（String→Bytes 方向）；`bytes_to_hex`/`bytes_to_b64` 返回值也是
   Bytes；全文件 grep 无 `-> String` 的 bytes 转换函数。
2. `println` 不能打印 Bytes（g4-1 实测 Codegen Error）。
3. `bytes_repr(b: &Bytes) -> Bytes`（bytes.sla 422 行起，注释明言 CPython
   repr 算法）产出 `b'hello'` 风格，但返回值仍是 Bytes，同样无法直接打印
   （g4-2）；且因第 1 点，repr 结果无法落到 String。

## 对照

- Erlang 侧：c_bits 原生金样是 `payload=<<"hello">>`；翻译器只能以字节十进制
  逐个打印代替（g4-3 的绕法），语义等价、渲染不等价。G4 不影响语义正确性，
  只影响渲染落点；验收时改断言口径即可（探针总判）。
- 底座修好后（任一）：bytes→String 构造、或 println 支持 Bytes、或
  bytes_repr 返回 String——g4-1/g4-2 即应通过，届时把 expected.txt 更新为
  通过输出即可。

## 门 1 队列总账

三件至此全部完成：一，Rust esa + 对拍全等（esa/RESULT.md，中继 #24433）；
二，考试集第二批（RESULT-gate1-item2.md，中继 #24442）；三，G4 最小复现语料
（本件）。考试集现 11 例、负例集 17 例；esa workspace 9074 行，每文件 ≤700 行。
