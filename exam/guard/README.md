# guard — guard 子句

- 覆盖：is_integer + 比较守卫、多子句优先级（>=90 / >=60 / 其它 / 非整数）。
- 源：guard_case.erl；金样：golden.txt。
- 直译（main.sla）：Erlang 动态类型无落点，grade 用 (is_int, s) 双参数
  表示「值 + 是否整数」；grade(2.5) 一例传 is_int=false -> invalid。
  子句顺序即优先级；原子 a/b/c/invalid 用 if 链打印字面量。
- @test 通过；build-exe 输出与 golden.txt 逐字节一致（CMP-OK）。
