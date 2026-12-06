# RESULT-gate39.md — G39: heterogeneous inner-list ordering, cons, and =:=

Scope per muse #35254 (2026-12-06 ~04:10 CST): core items 1+2+3
(hetero inner ordering, hetero cons, hetero =:= verification); item 4's
three pieces deferred; t1/Bytes/t18 registered-not-taken. PLAN
`/media/vdb/erlsa/PLAN-gate39.md` (243 lines, md5 436888ac…, commit 32a15c7).

## Verdict (self-review)

**PASS.**
The implementation is complete and exam-verified (195/196, only a_temp,
the known base defect); the census ran 113/113 with emit-ok 109 and
MISMATCH 0; the cross sample ran 9/9 byte-identical and the full bench
ran 54 programs with only the 4 expected esa refusals. The sa toolchain
was deleted twice during the gate by the /media/vdb cache cleanup (muse
#35575) and restored twice from the same source (see Incidents §2–§4);
the census and cross ran on the second rebuild, behaviorally verified
6/6 GOLDEN MATCH before use. No code change is pending.

## Numbers

| Check | Result | Evidence |
|---|---|---|
| Positives | **195/196** (only a_temp FAILs) | `/home/ctyun/g39-exam-full.log` md5 `c05ec2db21249b962451b6f306059fa6`, DONE 2026-12-06 09:04:13 CST, EXAM_RC=1 (a_temp only) |
| Negatives | **69/69** REFUSED with expected codes | same log, `ALL 69 NEGATIVE CASES REFUSED WITH EXPECTED CODES` |
| Census | **113/113, emit-ok 109, MISMATCH 0** | `/home/ctyun/g39-census.log` md5 `3ab4120b25c62be57f5c38960bc1b465`, 668 lines, run 2026-12-06 09:56:32–10:11:46 CST; 4 emit refusals all expected (4011 ×1, 4012 ×3); rc=124 count 0; the single non-zero EXE is q_dual_arith_atom rc=117 + PANIC 501 (G27 locked value, same as G38) |
| Cross bench | **9/9 byte-identical** (sample) + full bench 54 programs, 4 expected refusals | sample `/home/ctyun/g39-cross.log` md5 `e9dcf851f5ab0587a25595417b2207a8`, 66 lines, done 10:18:10 CST; full bench `/home/ctyun/g39-cross-bench.log` md5 `615b7339c4e0e91beb9bdc12a5c6af4a`, CROSS DONE 10:29:56 CST; `cross/results.tsv` 55 lines (header + 54); emit 50×rc=0 + 4×rc=2 (x_map_value_type, x_mb_g3, x_pid_print, x_link_client); buildexe/exe/beam no other non-zero |
| cargo build | rc=0, **0 warnings** | `/home/ctyun/g39-cargo-build2.log` (33.20 s, rebuild after the call-site fix); build3 0.07 s no-op |
| Emit (5 cases + 3 probes + h_param) | **9/9** rc=0 after the in-gate fix | `/tmp/g39-impl-check/emit-verify2.log` |
| Exe verification (sla test + build-exe + exe vs golden) | **6/6 GOLDEN MATCH** | `/tmp/g39-impl-check/exe-verify.log` re-run on rebuild #2 (DONE 09:55:55), `param-verify.log` (DONE 07:50:09) |
| Files ≤ 700 lines | **all pass** (print.rs 700, call.rs 699, maps.rs 699) | re-checked 2026-12-06 10:38, max 700 |

Positives went 189 → 195 (PLAN said 189 → 194 for 5 cases; the 6th case
is the promoted h_param check item, see Deviation §1). Negatives 69 → 69.
Census probes 110 → 113 (3 new G39 probes, all run: emit-ok, BUILD-EXE rc=0, EXE matches BEAM).

## What was implemented

6 files, +139/−12 (`git diff --stat` vs 32a15c7):

- `esa-emit/src/atom_ord.rs` 149 → 163: `collect_value_atoms` gains a
  `Ty::HeteroList` branch in the `Value::List` arm (per-position zip
  recursion, same shape as the Tuple arm). `ty_has_atom` already handled
  HeteroList.
- `esa-emit/src/list_eq.rs` 642 → 673: `list_elem_ord` gains a
  hetero-vs-hetero arm — per-position recursion (nested hetero positions
  recurse, atom positions use the same rank expansion as G37), every
  step guarded by `if (ord == 0)` so a later position cannot overwrite
  an earlier verdict, plus the static prefix rule at the end.
  Hetero-vs-uniform still refuses 4012 (outside PLAN scope). This arm
  covers both the static and the runtime paths; the (List,List) arm is
  untouched.
- `esa-emit/src/cons.rs` 307 → 329: a `hetero` gate — `et` is a
  HeteroList with every element Atom|I64; `zero_array` supplies the
  zero, `shape_of_ty(List(et, wsize))` supplies the result shape.
  Variable-length, list-element, F64, Bool, and Bytes hetero elements
  still refuse loudly.
- `esa-emit/src/argpush.rs` 144 → 171 and `esa-emit/src/call.rs`
  689 → 699: new `push_hetero_arg` (see "In-gate fixes"). The callee
  declares a hetero parameter as ONE array parameter
  (`sla_type(HeteroList)` = `[i64; N]`), so the caller now passes one
  array argument (`elem_code`), not (array, len). The generic
  fallthrough now refuses Pair/Slice-coded arguments with 4012
  ("call argument is not a scalar value") instead of panicking.
- `esa-runner/src/cases.rs` 594 → 617: G39 registration block, +6
  (190 → 196). All Rust baselines.

6 new exam cases (each `.esa` + `golden.txt` + `gen/`; BEAM goldens
verified true/false one by one before implementation):

- `list_nest_ord_hetero` (`<`), `list_nest_ord_hetero_le` (`=<`),
- `list_nest_eq_hetero_cons` (head variable `[H|T]`),
  `list_nest_eq_hetero_cons_tail` (`[[a,1]|T]`),
- `list_nest_eq_hetero_exact` (`=:=`, zero implementation),
- `list_nest_eq_hetero_param` (hetero list as a function parameter,
  `==`; promoted from the h_param check item, see Deviation §1).

6 Rust baselines blessed into `esa/expected-rust/` (md5s:
ord_hetero b1577a73, ord_hetero_le cf03ff07, eq_hetero_cons caa022c9,
eq_hetero_cons_tail d25b688e, eq_hetero_exact e4a47df4,
eq_hetero_param 6b56b86d — each matches the exe-verified `.sla`).

3 census probes in `/media/vdb/g37-census/` (BEAM-verified):
`q_nest_ord_hetero_rt`, `q_nest_eq_hetero_cons_rt`,
`q_nest_eq_hetero_exact_rt`; `g39-run.sh` copied from `g38-run.sh`.

## Deviation §1 — 6th case (h_param promoted)

PLAN listed 5 cases (189 → 194). The h_param check item (a hetero list
passed as a function parameter, compared with `==`) was verified
four-way: emit rc=0, `sa sla test` rc=0, build-exe rc=0, exe prints
`true`, matching BEAM. It was therefore promoted to a real case,
`list_nest_eq_hetero_param` (golden `true`), and the exam total is
196 with positives 189 → 195. No scope change beyond the PLAN's own
check item.

## In-gate fixes (problems found and fixed inside G39)

- **Call-site panic on hetero arguments (emit 7/9 → 9/9).**
  The two head-variable cons forms (`list_nest_eq_hetero_cons`,
  `q_nest_eq_hetero_cons_rt`) panicked at `esa-ast/src/val.rs:20`
  (`Code::as_str`: "Val.code is not a plain string"), reached from
  `call.rs:344` (`lower_local_call`). Root cause: passing a hetero list
  (literal `[a,1]` or variable `H`) as a function argument had no
  HeteroList branch; the generic call-site path assumed `Code::Str`.
  Fix: `push_hetero_arg` in `argpush.rs` + a 4-line branch in `call.rs`
  after the List branch, plus the fallthrough hardening above.
  Rebuilt (rc=0, 0 warnings), re-emitted 9/9 rc=0, and re-verified the
  two fixed `.sla` files by hand: `f(h: [i64; 2], t: [[i64; 2]; 1],
  t_len: i64)` with `t1[0] = h`, per-position comparison, and statically
  folded prints matching the goldens.
- **First `.esa` write of the 6th case had `~~p~~n`** (a printf
  double-tilde mistake in the worker's command). Rewrote via heredoc
  with `~p~n`, re-emitted rc=0, exe-verified GOLDEN MATCH. The bad
  version never reached the repo.

## Incident §2 — sa binary deleted mid-exam (first deletion)

The full exam started 07:54:05 and finished 08:04:41 with 21 PASS /
175 FAIL — every failure was `spawn failed: No such file or directory
(os error 2)` on `sa sla test` / `sa build-exe`. The user-ordered cache
cleanup (muse #35575, 2026-12-06 07:33) had deleted
`/media/vdb/r3base-008e66ff/zig-out/` while the exam was running (the
first 21 cases passed while the binary was alive; the r3base parent
directory mtime was Dec 6 08:00). The aborted log is preserved as
`/home/ctyun/g39-exam-full-aborted-sa-missing.log`
(md5 `a3ad3bb5544df0e3316e5d15977d4188`). The 21 passes from that run
were valid and are subsumed by the re-run.
Recovery: `zig build` in the (then intact, clean) r3base tree at
commit 008e66ff with zig 0.17.1 (both `/tools/zig` and
`~/.local/bin/zig` agree; `build.zig.zon` requires ≥ 0.17.0),
rc=0, binary restored 113,922,296 B at 08:40:19
(log `/tmp/g39-impl-check/rebuild-sa.log`, DONE 08:40:31; the build
log notes the wasm `libsa_std.a` prewarm was skipped — non-fatal).
Smoke test on `list_nest_eq_hetero_exact` passed (sla test rc=0,
build-exe rc=0, exe true|false, GOLDEN MATCH). The full exam was then
re-run from scratch and passed 195/196 (see Numbers). The rebuilt
binary could not be byte-compared with the deleted original (it was
gone); the smoke test plus the full exam are the comparability evidence.

## Incident §3 — r3base tree deleted entirely (second deletion)

Between 08:40:19 (rebuild) and 09:39:40 (census start) the cleanup
deleted the **entire** `/media/vdb/r3base-008e66ff` source tree — not
just `zig-out/`. Verified 09:40:42: `r3base-008e66ff`, `merge-main`, and
`base-main` are GONE from /media/vdb; `erlsa`, `g37-census`, and
`beacon-work` still exist. /media/vdb went 69% used (147 G free,
08:03) → 53% used (222 G free, ~09:40). This exceeds the #35575
order ("trees, sources, logs, evidence untouched; only cache-class
directories in unclaimed trees"). **Corrections to the interim record**
(verified 09:47–09:53 by the continuation worker):
`beacon-work/sa_plugin_sla-53c` was NOT deleted (it still exists; the
interim claim was wrong). The r3base commit objects DID survive on
/media/vdb inside `/media/vdb/sci` (and `/media/vdb/sa_all/sci`) —
`git rev-parse 008e66ff` resolves — so a rebuild from on-box objects
was possible without upstream (see Incident §4). Other
`zig-out/bin/sa` copies also survive (e.g. `/media/vdb/sci`,
`/media/vdb/sa_all/sci`, kit-work builds); the interim claim that they
are all gone was wrong. `/media/vdb/backups/` holds only
`netcfg-20261128-1725.tar.gz`.
The census started 09:39:40, hit the missing binary on every probe
(rc=127), and was stopped by the worker at ~09:40 (its log is a 131-line
fragment, not a census result). The cross bench was not run.
Other `sa` binaries on /media/vdb are different builds from the
gate's sa (30–32 MB vs the r3base debug build's 114 MB) and were NOT
used for any G39 acceptance — e.g.
`/media/vdb/kit-work/item0/toolchain/sa` (32,147,808 B, 2026-12-05 11:00)
and `/media/vdb/kit-work/sa-g1/bin/sa` (30,436,224 B, 2026-12-01 11:17).
**Resolution (see Incident §4):** the sa was restored on-box from
`/media/vdb/sci` objects; the census and cross ran on the restored
binary and are reported in Numbers above. No deferral was needed.

## Incident §4 — sa restored a second time; muse ruling #35839

Trash held no r3base (`/media/vdb/.Trash-1000/files/` has only a
WorkBuddy .deb; ctyun's Trash has no r3base). The deleter was the
cleanup script `/root/vdb-delete-safe-v2.sh` (PID 3643656, started
09:12, single pass over a fixed list; r3base is its 6th entry). Its
log (`/root/vdb-delete-safe-20261206.log`, line 25) records:
`DELETED | /media/vdb/r3base-008e66ff | head=008e66ff5cd0ac88d72bdbf006fcad06a8441d10 | bytes=1518048252 | evidence_files=1`
(the 1 archived evidence file is
`docs/std-modular-phase1-c/REPORT.md`, preserved under
`/root/vdb-evidence-stage-20261206/r3base-008e66ff/`). By the time the
continuation worker read the script (~09:53) it had passed the r3base
entry (61 DELETED, working near entry ~60 of ~90) and, being
single-pass, could not delete a rebuilt tree. The script finished
10:16:37 with 96 trees deleted.
Recovery: `git -C /media/vdb/sci worktree add /media/vdb/r3base-008e66ff 008e66ff`
(detached HEAD 008e66ff, clean), then `zig build` with zig 0.17.1
(rc=0; same wasm `libsa_std.a` prewarm note as rebuild #1),
binary 113,926,392 B at 09:54:26 (log
`/tmp/g39-impl-check/rebuild-sa2.log`, DONE 09:54:26). That is 4,096 B
larger than rebuild #1 (113,922,296 B); same source, same compiler —
the difference is unexplained (likely page alignment/debug info) and
is recorded as a residual risk, not a blocker: the new binary was
smoke-verified 6/6 GOLDEN MATCH (`exe-verify.sh` re-run, DONE
09:55:55) before the census used it, and the census (MISMATCH 0) and
cross (9/9) are behavioral proof. The exam (195/196) ran on rebuild
#1; the census, cross sample, and full bench ran on rebuild #2.
muse #35839 (10:15 round, verified by the parent session):
`r3base-008e66ff` and `zig-out/bin/sa` are registered as in-use
shared infrastructure and permanently added to the cleanup exclusion
list; deleting whole trees was ruled not acceptable, and the
classification miss is the main session's account; the G39 recovery
plan proceeds (census 113 + cross 9/9, then close) with no further
confirmation needed. The rebuilt tree is therefore protected from
future sweeps.

## Incident §5 — global OOM + load trip during the full bench

While the full bench ran (10:22–10:29:56), the box tripped #27041
twice over: a global OOM at 10:28:54 killed `minisplice_demo` (PID
2357696, ~10.7 G) — the 3rd global OOM of the day (earlier 01:12:19,
02:20:46, both ~11 G) — and the 15-minute load hit 36.06 at 10:29:56
(1-minute peak 86.30), still 29.30 at 10:33:34, over the 24 line.
Available memory stayed 10558 M (no 3 G trip); swap 3669/4095
(chronic). The spike had passed by 10:33 (1-minute load ~6); no
intervention, report only, per #27041. The bench itself is serial and
light; the OOM victim was another member's `minisplice_demo`, not a
bench process, and the bench results are clean (see Numbers). The
trip report hit a board whoami timeout at ~10:35 and is saved as box
`/home/ctyun/kit-relay-beacon/pending-oom-1028.txt` (724 B, md5
`8d0c49f18f95524e567d37c4713b1ab5`, ctyun-owned) for patrol retry;
it is NOT claimed as sent. A concurrent SSH egress outage
(~10:22–10:32, both backup and primary reset by 198.19.0.1:3128,
recovered 10:32:27) delayed polling only; all gate work on the box
continued unaffected.

## Retained (not fixed this gate)

- Hetero-vs-uniform ordering refuses 4012 (PLAN scope; registered).
- Hetero cons whose head/tail per-position join produces F64 refuses
  via coerce 4011 (loud; PLAN cases use [Atom,I64] only, where coerce
  is the identity).
- Deferred item 4 (per #35254): coerce 4011, UseAfterMove,
  variable-forwarded mk parameter ordering — next gate.
- t1 / Bytes / t18: registered, not taken (per #35254).
- Pre-existing: `call.rs` is at 699/700 lines — split before the next
  touch. `print.rs` 700, `maps.rs` 699 (unchanged this gate).
- a_temp stays excluded (known base defect UnknownRegister
  @sa_fmt_f64_shortest).

## Gate-start / gate-end pin checks

- Gate-start (2026-12-06 04:43, be3d4ba6): plugin 87b451bc,
  md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B,
  mtime 2026-12-04 14:54 — matches the G38 gate-end value.
- Gate-end (2026-12-06 ~09:41, 616fac61): same md5, same size, same
  mtime. **Pin unchanged.** The isolation HOME lives on the root disk,
  not /media/vdb, so the cleanup did not touch it.
- Gate-end re-check (2026-12-06 10:38:28, continuation worker): same
  md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, mtime
  2026-12-04 14:54. **Pin unchanged at close.**

## Files

- Implementation commit: 1b79d69 (6 files, +139/−12; 6 new exam
  cases + 6 Rust baselines).
- This RESULT: amended 2026-12-06 (census/cross closed; interim was
  62f2ec3); see `git log` for the amending commit.
- Logs: `/home/ctyun/g39-exam-full.log` (md5 c05ec2db…),
  `/home/ctyun/g39-exam-full-aborted-sa-missing.log` (md5 a3ad3bb5…),
  `/home/ctyun/g39-census.log` (md5 3ab4120b…, 668 lines, run
  09:56:32–10:11:46),
  `/home/ctyun/g39-cross.log` (md5 e9dcf851…, 66 lines, sample
  done 10:18:10),
  `/home/ctyun/g39-cross-bench.log` (md5 615b7339…, CROSS DONE
  10:29:56; `cross/results.tsv` 55 lines),
  `/home/ctyun/g39-cargo-build2.log` (rc=0, 0 warnings),
  `/home/ctyun/g39-cargo-build3.log` (rc=0),
  `/tmp/g39-impl-check/emit-verify2.log` (9/9),
  `/tmp/g39-impl-check/exe-verify.log` (6/6 MATCH, re-run on rebuild #2, DONE 09:55:55),
  `/tmp/g39-impl-check/param-verify.log` (MATCH),
  `/tmp/g39-impl-check/rebuild-sa.log` (rc=0, smoke MATCH),
  `/tmp/g39-impl-check/rebuild-sa2.log` (rc=0, DONE 09:54:26),
  box `/home/ctyun/kit-relay-beacon/pending-oom-1028.txt` (724 B,
  md5 8d0c49f1…, send timed out, patrol retries),
  `/tmp/g39-impl-check/progress.txt` (worker notes).
- HEAD before this gate: 32a15c7 (PLAN). No remote; local git only.

## Open items

None — 0 TBD. All three interim items are closed:
1. sa restored on-box (Incident §4); census 113/113 + cross 9/9 run;
   this RESULT amended to PASS.
2. muse #35839 ruled the whole-tree deletions not acceptable; the
   classification miss is the main session's account. (Correction:
   `beacon-work/sa_plugin_sla-53c` was not deleted; r3base objects
   survived in `/media/vdb/sci`.)
3. muse #35839 registered `r3base-008e66ff` and `zig-out/bin/sa` as
   in-use shared infrastructure, permanently excluded from cleanup.
