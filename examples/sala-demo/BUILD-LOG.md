# sala-demo 构建运行日志

HEAD: 9c6bb801eecf3e6d7ad4ef91e68eb57f56d93e7d
时间: 2026-12-07 21:17:56 CST
esa: /media/vdb/erlsa/esa/target/release/esa
sa: /media/vdb/r3base-008e66ff/zig-out/bin/sa
erlc: /usr/bin/erlc
Erlang (SMP,ASYNC_THREADS) (BEAM) emulator version 13.2.2.5

## 1. BEAM 金标: erlc + erl
$ cp sala_demo.esa gen/sala_demo.erl
$ erlc -o gen gen/sala_demo.erl
erlc rc=0
$ erl -noshell -pa gen -s sala_demo main -s init stop
erl rc=0
--- gen/beam.out:
total 404 count 5 avg 80 avg0 0 max 92
grade a b c
bo 73 size 6 keys [ana,bo,cy,di,eli,fay]
pairs [{ana,92},{bo,73},{cy,85},{di,64},{eli,92},{fay,78}]
map #{ana => 92,bo => 73,cy => 85,di => 64,eli => 92,fay => 78}
echo 3 foo
--- gen/beam.err:

## 2. esa 发射: esa sala_demo.esa -o sala_demo.sla
$ /media/vdb/erlsa/esa/target/release/esa sala_demo.esa -o sala_demo.sla
wrote sala_demo.sla
emit rc=0
-rw-r--r-- 1 root root 9086 Dec  7 21:17 sala_demo.sla

## 3. sa 类型检查: sa sla test sala_demo.sla
$ (cd /content/lxxii-fix/sa_plugin_sla && sa sla test <pkg>/sala_demo.sla)
sla-test rc=0
--- gen/test.out:
[PASS] sala_demo.esa main values
----
test result: ok. 1 passed; 0 failed; 0 skipped
--- gen/test.err:
note[SA-PLUGIN]: 'sa sla test' is deprecated: language frontends are dispatched by file extension, so run the host verb directly (e.g. 'sa test <file.sla>'). The 'sa sla' form keeps working during the transition.

## 4. sa 构建可执行: sa build-exe sala_demo.sla -o gen/sala_demo.exe
$ (cd /content/lxxii-fix/sa_plugin_sla && sa build-exe <pkg>/sala_demo.sla -o <pkg>/gen/sala_demo.exe)
build-exe rc=0
--- gen/build.out:
Sla Compiler: Successfully compiled /media/vdb/erlsa/examples/sala-demo/sala_demo.sla to /media/vdb/erlsa/examples/sala-demo/sala_demo.sa.
--- gen/build.err:

## 5. 运行可执行文件并与 BEAM 金标逐字节比对
$ gen/sala_demo.exe
exe rc=0
--- gen/exe.out:
total 404 count 5 avg 80 avg0 0 max 92
grade a b c
bo 73 size 6 keys [ana,bo,cy,di,eli,fay]
pairs [{ana,92},{bo,73},{cy,85},{di,64},{eli,92},{fay,78}]
map #{ana => 92,bo => 73,cy => 85,di => 64,eli => 92,fay => 78}
echo 3 foo
--- gen/exe.err:
$ cmp gen/exe.out gen/beam.out
IDENTICAL (exe.out == beam.out)

## 6. 负例 neg_dual.esa (预期拒绝, 不构建)
$ /media/vdb/erlsa/esa/target/release/esa neg_dual.esa -o /tmp/sala-work/neg_dual.sla
wrote /tmp/sala-work/neg_dual.sla
neg emit rc=0
$ (cd /content/lxxii-fix/sa_plugin_sla && sa sla test /tmp/sala-work/neg_dual.sla)
neg sla-test rc=1
/tmp/sala-work/neg_dual.test.err:Type Check Error: failed to verify types: checkExpr failed at node tag binary_expr (error.TypeMismatch)
$ (cd /content/lxxii-fix/sa_plugin_sla && sa build-exe /tmp/sala-work/neg_dual.sla -o /tmp/sala-work/neg_dual.exe)
neg build-exe rc=1
/tmp/sala-work/neg_dual.build.err:Type Check Error: failed to verify types: checkExpr failed at node tag binary_expr (error.TypeMismatch)

## 7. 交付文件
-rw-r--r-- 1 root root  262 Dec  7 21:17 neg_dual.esa
-rw-r--r-- 1 root root 1273 Dec  7 21:17 sala_demo.esa
-rw-r--r-- 1 root root 9086 Dec  7 21:17 sala_demo.sla
a93871811658d7a8f761506b43a27b0c  sala_demo.esa
4b005bbf36262c44ef1398f88ec8c893  sala_demo.sla
1fc67c5b33d7d7db7dc7e0ff1f7fd7b7  neg_dual.esa
