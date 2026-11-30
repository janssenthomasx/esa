# G1 pass-after 语料

- 与 fail_before 同一批用例（8 个 f64 值直打），同一份 main.sla。
- `expected.stdout`：底座修好后应有的输出——与原生 Erlang 金样
  逐字节一致（最短 round-trip 表示）。
- 本目录在底座修复前必然失败（输出仍为固定 10 位小数）；
  修复后应全部通过，是 G1 修复的验收用例。
- 复现同 fail_before/README.md。
