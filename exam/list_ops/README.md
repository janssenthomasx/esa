# list_ops — 列表

- 覆盖：列表推导（map+filter）、求和、折叠、长度。
- 源：list_ops.erl；金样：golden.txt。
- 直译（main.sla）：推导 -> 下标 while 循环 + 定长数组收集；
  sum/foldl -> while 累加；length -> 数组长度常量。
  注意：SLA while 闭合花括号后不加 `;`（初版因此报 UnexpectedToken，
  已修）。输出 "[{},{},{}]" 逐字节还原 Erlang 列表文本。
- @test 通过；build-exe 输出与 golden.txt 逐字节一致（CMP-OK）。
