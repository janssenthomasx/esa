# G4 最小复现语料：bytes 无字符串渲染

来源：Erlang 前端探针 G4（/media/vdb/beacon-erlang-trial/RESULT.md，
2026-11-30 12:53 CST）。本目录只留证据给底座线，不改底座、不改翻译器。

## 缺口（3 点）

1. SLA 无 bytes→String 构造：`sla_std/bytes.sla` 只有 `bytes_from_str(&String)
   -> Bytes`（String→Bytes 方向）；`bytes_to_hex`/`bytes_to_b64` 返回值也是
   Bytes；全文件 grep 无 `-> String` 的 bytes 转换函数。
2. `println` 不能打印 Bytes：`println("{}", b)` 实测 Codegen Error（g4-1）。
3. `bytes_repr(b: &Bytes) -> Bytes`（bytes.sla 422 行起，注释明言 CPython
   repr 算法）产出 `b'hello'` 风格，但返回值仍是 Bytes，同样无法直接打印
   （g4-2）；且因第 1 点，repr 结果无法落到 String。

## 语料

| 文件 | 内容 | 预期 |
| --- | --- | --- |
| g4-1-println-bytes.sla | `println("{}", b)` 直接打印 Bytes | 失败：Codegen Error |
| g4-2-bytes-repr.sla | `println("{}", bytes_repr(&b))` | 失败：Codegen Error |
| g4-3-workaround-ceiling.sla | 逐字节 bytes_get 以 i64 打印（对照：能工作的上限） | 通过，输出 `104,101,108,108,111` |

每例的实测输出在同名 `.expected.txt` 里（由 run.sh 生成，含完整命令输出）。

## 运行方法

```sh
cd /content/lxxii-fix/sa_plugin_sla
export SA_PLUGIN_DEV=1
export PATH=/tools/zig:$PATH
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
$SA build-exe /media/vdb/erlsa/g4/g4-1-println-bytes.sla -o /tmp/g4-1
$SA build-exe /media/vdb/erlsa/g4/g4-2-bytes-repr.sla -o /tmp/g4-2
$SA build-exe /media/vdb/erlsa/g4/g4-3-workaround-ceiling.sla -o /tmp/g4-3 && /tmp/g4-3
```

或直接跑 `bash run.sh`（在 g4/ 目录下，输出写进各 `.expected.txt`）。

## 与翻译器侧的对照

- Erlang 侧：`c_bits`（/media/vdb/beacon-erlang-trial/c_bits.erl）原生金样是
  `payload=<<"hello">>`；翻译器只能以字节十进制逐个打印代替（g4-3 的绕法），
  语义等价、渲染不等价。G4 不影响语义正确性，只影响渲染落点；验收时改断言
  口径即可（探针总判）。
- 底座修好后（任一）：bytes→String 构造、或 println 支持 Bytes、或
  bytes_repr 返回 String——g4-1/g4-2 即应通过，届时把 expected.txt 更新为
  通过输出即可。
