# G1 fail-before 语料

- 缺口：G1 f64 无最短表示打印（底座缺陷规格，见 ../LAYER.md）。
- 用例：8 个 f64 值直打（77.0、98.6、212.0、0.1+0.2、1/3、-0.5、2.5、0.25）。
- `g1_f64.erl`：原生 Erlang 源；`expected.stdout`：erlc/erl 实测金样（~p 最短表示）。
- `main.sla`：同值直译。底座未修时 `sa sla build-exe` 运行输出见
  `actual.stdout`，与 `expected.stdout` 逐字节不一致（固定 10 位小数），
  差异见 DIFF.md。底座修好后本目录用例应全部通过（届时与 pass_after 一致）。
- 复现（在 /content/lxxii-fix/sa_plugin_sla 下，SA_PLUGIN_DEV=1）：
  `sa sla build-exe <本目录>/main.sla` 后运行产物，比对 expected.stdout。
