# sala 示例: scoreboard (sala_demo)

一个完整小程序, 展示 esa 在 G46 收口头 (erlsa `9c6bb80`) 的代表性子集。
全链 (esa 发射 -> `sa sla test` -> `sa build-exe` -> 运行) 通过,
可执行文件输出与 BEAM 金标逐字节一致, 见 `BUILD-LOG.md`。

## 构建与运行

```sh
ESA=/media/vdb/erlsa/esa/target/release/esa
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
export HOME=/home/ctyun/g16-home SA_PLUGIN_DEV=1 PATH=/tools/zig:$PATH
cp sala_demo.esa sala_demo.erl && erlc -o . sala_demo.erl   # BEAM 金标
erl -noshell -pa . -s sala_demo main -s init stop
$ESA sala_demo.esa -o sala_demo.sla                          # esa 发射
(cd /content/lxxii-fix/sa_plugin_sla && $SA sla test $PWD/sala_demo.sla)
(cd /content/lxxii-fix/sa_plugin_sla && $SA build-exe $PWD/sala_demo.sla -o sala_demo.exe)
./sala_demo.exe                                              # 与 BEAM 输出 cmp 一致
```

期望输出 (7 行):

```text
total 404 count 5 avg 80 avg0 0 max 92
grade a b c
bo 73 size 6 keys [ana,bo,cy,di,eli,fay]
pairs [{ana,92},{bo,73},{cy,85},{di,64},{eli,92},{fay,78}]
map #{ana => 92,bo => 73,cy => 85,di => 64,eli => 92,fay => 78}
echo 3 foo
```

## 展示什么

- 整数列表: `scores/0` 返回分数列; `lists:sum/1`、`length/1` 求和计数。
- 递归 + 累加器: `maxv/2` 求最高分 (单参无累加器的列表递归会被拒, 见下)。
- 守卫子句: `grade/1` 按分数分档 (`>= 90 -> a`, `>= 75 -> b`, 否则 `c`)。
- `try..of`: `avg/2` 用 `div`, 除零进 `catch error:badarith -> 0` (`avg0 0` 一行即此路)。
- 映射: `maps:from_list/1`、`put/3`、`update/3`、`get/2`、`size/1`、`keys/1`、`to_list/1`,
  键按序输出, 映射直接打印。
- G46 (I64,Atom) 直通: `echo/1` 原样返回, 先后传入整数 `3` 与原子 `foo`,
  两值都直接打印 (`echo 3 foo`)。这是 G46 的 Tri 形态, 与 `exam/int_atom_ret` 同款。

## 子集边界 (本头实测, 均已验证)

- 元组字面量须有目标 struct: 只能作 `maps:from_list/1` 这类已知类型函数的实参;
  裸元组列表作返回值、绑定或 `io:format` 实参会被拒:
  `[ERLSA-4012] tuple literal without a target struct`。
- 自定义函数不能接元组值 (除 `case` 按 tag 分派, 如 `exam/tuple_param` 的
  `unwrap/1`); 原样透传元组会被拒:
  `[ERLSA-4012] cannot render type TupleVal([Atom, I64])`。
  因此本例不用 `{名, 分}` 列表走自定义函数, 改用分数列 + 映射承载名分关联。
- 元组列表不能用 `[H | T]` 模式递归:
  `[ERLSA-4011] list pattern on non-list parameter`;
  单参列表递归返回非列表也被拒:
  `[ERLSA-4011] listrec total/1 result not a list`。递归须带累加器
  (`total/2`、`maxv/2` 本例即此形)。
- 可打印整数列 (如 `[92,73,85,64,92,78]`) 在 `~p` 下按 Erlang 惯例印成字符串,
  本例改印 `maps:to_list/1` (元组列) 避开此歧义。

## 响亮拒绝负例 (`neg_dual.esa`, 预期失败, 不要构建)

```erlang
-module(neg_dual).
-export([main/0]).
k(X) -> X.
main() ->
    io:format("~p~n", [k(1.5)]),
    io:format("~p~n", [k(foo)]).
```

未守卫的值可 int 可 float (Dual), 直接打印在类型检查被响亮拒绝,
发射可过 (`emit rc=0`), 但 `sa sla test` 与 `sa build-exe` 均 `rc=1`:

```text
Type Check Error: failed to verify types: checkExpr failed at node tag binary_expr (error.TypeMismatch)
```

改法: 打印前先守卫分流 (`is_integer` / `is_float` / `is_atom` 的 `case` 或
守卫子句), 或像本例 `echo/1` 那样在调用点只传已定类型的值。

## 包内文件

- `sala_demo.esa` — 程序源码 (md5 `a93871811658d7a8f761506b43a27b0c`)
- `sala_demo.sla` — esa 生成 (md5 `4b005bbf36262c44ef1398f88ec8c893`)
- `BUILD-LOG.md` — 构建运行日志 (命令、输出、退出码)
- `EXAMPLE.md` — 本页
- `neg_dual.esa` — 上述负例 (md5 `1fc67c5b33d7d7db7dc7e0ff1f7fd7b7`)
- `gen/` — 构建中间产物 (`.erl`、BEAM/可执行输出、`.exe`, 不提交)
