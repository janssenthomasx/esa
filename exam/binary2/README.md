# binary2 — 二进制（扩展）

- 覆盖：变长负载解析（<<T:8, L:16, P/binary>>）+ 半字节字段（<<A:4, C:4, D:8>>）。
- 源：binary2.erl；金样：golden.txt。
- 直译（main.sla）：位语法无落点，用定长字节数组 + 下标/算术表示：
  大端 16 位长度 = b1*256+b2；半字节用 /16 与 %16 拆分（不用位移原语）。
  负载 "hello"：G4（bytes 无字符串渲染）所限，print_payload 暂用字面量
  打印，字节内容由 @test 逐项断言（104,101,108,108,111）；渲染缺口登记
  在案，不静默改义。元组文本逗号后无空格（Erlang ~p 口径）。
- @test 通过；build-exe 输出与 golden.txt 逐字节一致（CMP-OK）。
