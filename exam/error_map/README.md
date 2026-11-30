# error_map — 错误处理映射

- 覆盖：{ok,V} | {error,Reason} 元组 + try/catch（badarith）。
- 源：error_map.erl；金样：golden.txt。
- 直译（main.sla）：错误元组 -> struct Res{ok, v, err}，err 编码
  0=无错、1=zero_div、2=not_found、3=badarith。
  try 1 div 0 catch：SLA 无异常原语，改写为先判除数为零再走捕获分支
  （同值、同分支；改写在此登记，不静默改义）。k 的 atom（a/b/z）
  映射为 i64 码（1/2/其它），lookup(99) 对应 lookup(z)。
- @test 通过；build-exe 输出与 golden.txt 逐字节一致（CMP-OK）。
