# RESULT — 门 1 第二件：考试集第二批

- 时间：2026-11-30 15:57 CST
- 任务：中继 #24059 队列第二件——扩考试集第二批：records 与 maps、try/catch 错误映射、字符串与列表内建函数面，每例带原生金样
- 场地：/media/vdb/erlsa（git，无远程）

## 总判

**门 1 第二件通过：考试集扩至 11 例、负例集扩至 17 例，全部通过/按码拒绝。**

## 规模与通过情况

- 正例 11/11 通过（eta-check exam）：Rust 生成的 .sla 与 Python 基线逐字节一致；sa sla test 通过；build-exe 输出与原生金样逐字节一致。新 3 例（try2、list_bif、str_bif）均无归一化。
- 负例 17/17 按 EXPECTED.md 的码拒绝（eta-check neg）。新 3 例：neg_record_field 4002、neg_map_get 4010、neg_string 4010。

## 逐例

| 例 | 内容 | 金样 | 结果 |
| --- | --- | --- | --- |
| try2 | try/catch 参数除数，运行时零/非零两条路径 | 3、0、3 | 通过，逐字节一致 |
| list_bif | 首例 listrec 递归构造（double）+ length/lists:foldl 作用在推导式结果上 | [2,4,6,8,10]、3、2 | 通过，逐字节一致 |
| str_bif | 字符串作字符列表：length、lists:sum、推导式大小写转换 | 5、198、"abc" | 通过，逐字节一致 |
| neg_record_field | record 字段访问 `P#person.name` | "Ann"（Erlang 行为） | 拒 4002 |
| neg_map_get | maps:from_list/1 + maps:get/2 | 1（Erlang 行为） | 拒 4010 |
| neg_string | string:concat/2 | "foobar"（Erlang 行为） | 拒 4010 |

## 设计中发现的限制（已记录，不修——子集口径不变）

1. listrec 子句顺序：判定要求第 1 子句是 `[]` 基例、第 2 子句是 `[H|T]`；顺序反了会被定为 struct 而报 4012。
2. listrec 返回值是 out struct（vals+n），不是 list：length/lists:sum 不能直接作用在其结果上（报 4012）。list_bif 的内建函数因此改测推导式结果，不测 listrec 结果；用例注释中已写明。
3. string:* 本身不在子集内：str_bif 测的是字符串经列表内建函数面的可译部分；string:len/1（neg_remote 已登记）与 string:concat/2（本批新登记）按 4010 拒绝。

## 口径

- Python 翻译器与 run_exam.py/run_neg.py 保持冻结未动；新例 Python 基线直接调 erl2sla.py 生成（eta/py-baseline/try2.sla、list_bif.sla、str_bif.sla）；Rust 侧已把三例加进 eta-check 的 CASES 表。
- 负例金样（neg/<name>.golden.txt）记录 Erlang 自身行为，即拒绝所够不到的行为。
- 对拍基线口径不变：已提交的 exam/<case>/main.sla 是门 0 手工直译，不当参照；以 Python 翻译器输出（eta/py-baseline/）为准。

## 下一步

按 #24059 队列，下一件：G4 最小复现语料进仓里 g4/ 目录。
