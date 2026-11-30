# match_depth — 模式匹配深度

- 覆盖：三层嵌套模式（元组 -> 元组 -> 列表头）+ guard（X > 10）+ 通配。
- 源：match_depth.esa；金样：golden.txt（原生 erlc/erl，~p）。
- 直译（main.sla）：元组/列表无落点，用 struct In{tag,x,head,n} + 定长数组
  表示；子句顺序即 Erlang 子句顺序，guard -> if；输出用 "{deep,{}}"
  等格式串逐字节还原元组文本（Erlang ~p 元组逗号后无空格）。
- @test 通过；build-exe 输出与 golden.txt 逐字节一致（CMP-OK）。
