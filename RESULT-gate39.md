# RESULT-gate39.md — G39: heterogeneous inner-list ordering, cons, and =:=

Scope per muse #35254 (2026-12-06 ~04:10 CST): core items 1+2+3
(hetero inner ordering, hetero cons, hetero =:= verification); item 4's
three pieces deferred; t1/Bytes/t18 registered-not-taken. PLAN
`/media/vdb/erlsa/PLAN-gate39.md` (243 lines, md5 436888ac…, commit 32a15c7).

## Verdict (self-review)

**BLOCKED — exam PASS, census/cross pending sa restoration.**
The implementation is complete and exam-verified (195/196, only a_temp,
the known base defect). The census and the cross bench could NOT run:
the sa toolchain the gate depends on was deleted twice during the gate
by the /media/vdb cache cleanup (muse #35575). The first deletion hit
mid-exam; the sa binary was rebuilt from the clean r3base tree and the
exam was re-run to PASS. The second deletion removed the entire r3base
source tree, so no local rebuild is possible any more. Census/cross need
a restored sa (see "Incident §4"). No code change is pending; nothing in
the implementation is unproven except the two unrun acceptance steps.

## Numbers

| Check | Result | Evidence |
|---|---|---|
| Positives | **195/196** (only a_temp FAILs) | `/home/ctyun/g39-exam-full.log` md5 `c05ec2db21249b962451b6f306059fa6`, DONE 2026-12-06 09:04:13 CST, EXAM_RC=1 (a_temp only) |
| Negatives | **69/69** REFUSED with expected codes | same log, `ALL 69 NEGATIVE CASES REFUSED WITH EXPECTED CODES` |
| Census | **BLOCKED** (not run to completion) | `/home/ctyun/g39-census.log`, 131 lines, fragment: every sa step rc=127, binary missing |
| Cross bench | **BLOCKED** (not run) | — |
| cargo build | rc=0, **0 warnings** | `/home/ctyun/g39-cargo-build2.log` (33.20 s, rebuild after the call-site fix); build3 0.07 s no-op |
| Emit (5 cases + 3 probes + h_param) | **9/9** rc=0 after the in-gate fix | `/tmp/g39-impl-check/emit-verify2.log` |
| Exe verification (sla test + build-exe + exe vs golden) | **6/6 GOLDEN MATCH** | `/tmp/g39-impl-check/exe-verify.log` (DONE 07:43:34), `param-verify.log` (DONE 07:50:09) |
| Files ≤ 700 lines | **all pass** (call.rs 699, 1 spare) | wc -l below |

Positives went 189 → 195 (PLAN said 189 → 194 for 5 cases; the 6th case
is the promoted h_param check item, see Deviation §1). Negatives 69 → 69.
Census probes 110 → 113 (3 new G39 probes registered, unrun).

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
just `zig-out/`. Verified 09:40:42: `r3base-008e66ff`, `merge-main`,
`base-main`, and `sa_plugin_sla-53c` are all GONE from /media/vdb;
`erlsa`, `g37-census`, and `beacon-work` still exist. /media/vdb went
69% used (147 G free, 08:03) → 53% used (222 G free, ~09:40). This
exceeds the #35575 order ("trees, sources, logs, evidence untouched;
only cache-class directories in unclaimed trees"). No r3base copy
remains on /media/vdb (checked to depth 2); `/media/vdb/backups/`
holds only `netcfg-20261128-1725.tar.gz`.
The census started 09:39:40, hit the missing binary on every probe
(rc=127), and was stopped by the worker at ~09:40 (its log is a 131-line
fragment, not a census result). The cross bench was not run.
Surviving `sa` binaries on /media/vdb (both different builds from the
gate's sa — 30–32 MB vs the r3base debug build's 114 MB — and NOT
used for any G39 acceptance):
`/media/vdb/kit-work/item0/toolchain/sa` (32,147,808 B, 2026-12-05 11:00)
and `/media/vdb/kit-work/sa-g1/bin/sa` (30,436,224 B, 2026-12-01 11:17).
All other `zig-out/bin/sa` copies (cb-seg61/62/63, landing-sci,
merge-7172, merge-70) are also gone.
**To finish G39, a valid sa must be restored** — either r3base
re-cloned/rebuilt from its upstream source (muse/Kit own that tree;
Beacon has no remote for it), or muse rules that the exam evidence
(195/196 with the correct sa) plus a deferred census/cross is enough
to close the gate. The census/cross are verification-only; no code
change is expected from them, but they must not be claimed without
running.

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

## Files

- Implementation commit: 1b79d69 (6 files, +139/−12; 6 new exam
  cases + 6 Rust baselines).
- This RESULT: <RESULT_HASH> (interim: exam PASS, census/cross blocked).
- Logs: `/home/ctyun/g39-exam-full.log` (md5 c05ec2db…),
  `/home/ctyun/g39-exam-full-aborted-sa-missing.log` (md5 a3ad3bb5…),
  `/home/ctyun/g39-census.log` (131-line fragment),
  `/home/ctyun/g39-cargo-build2.log` (rc=0, 0 warnings),
  `/home/ctyun/g39-cargo-build3.log` (rc=0),
  `/tmp/g39-impl-check/emit-verify2.log` (9/9),
  `/tmp/g39-impl-check/exe-verify.log` (6/6 MATCH),
  `/tmp/g39-impl-check/param-verify.log` (MATCH),
  `/tmp/g39-impl-check/rebuild-sa.log` (rc=0, smoke MATCH),
  `/tmp/g39-impl-check/progress.txt` (worker notes).
- HEAD before this gate: 32a15c7 (PLAN). No remote; local git only.

## Open items (for the parent / muse)

1. Restore a valid sa and re-run census (113 probes, expect emit-ok
   ~109, MISMATCH 0) + cross (9/9), then amend this RESULT and close
   the gate — OR rule the gate closed on the exam evidence.
2. The cleanup deleted whole unclaimed trees (r3base, merge-main,
   base-main, sa_plugin_sla-53c), not just cache dirs; muse should
   confirm what was intended and whether r3base is recoverable from
   upstream.
3. `/media/vdb/r3base-008e66ff/zig-out/bin/sa` is live gate
   infrastructure, not disposable cache; it needs to be claimed or
   exempted from future sweeps (it was deleted twice in one gate).
