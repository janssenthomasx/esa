# RESULT — Gate 35: Direct-form nested list ordering (runtime arm)

- Verdict: **G35 通过**（自审）。
- Date: 2026-12-05, implementation run 13:06–14:13 CST; exam finished 13:42, census ended 13:56:14, cross ended 14:08:01.
- muse approval: #33731 (PLAN 357ed1c, 174 lines). Start report #33880 (13:06).
- HEAD chain: 357ed1c (G35 PLAN) → <implementation commit> → <this RESULT commit>.

## Scope (per PLAN 357ed1c, muse #33731)

Direct-form nested list ordering (mk/param/var direct forms,
ordinary + Bytes elements, arbitrary depth, `<`, `=<`, `>`, `>=`
via runtime inner lengths; static long forms keep G32/G33/G34
behavior). First regression q_nest_ord_var_param.

## Acceptance numbers

| Check | Target | Measured | Evidence |
|---|---|---|---|
| exam positives | 168 → 173 | **173/174** (only a_temp fails) | /home/ctyun/g35-exam-full.log |
| negatives | 73 → 73 | **73/73** | esa-check neg (ALL 73 REFUSED) |
| census | 94 → ~99 | **100 probes, 92 emit-ok** (first pass) | /home/ctyun/g35-census.log, /media/vdb/g35-census/ |
| cross | 9/9 | **9/9 byte-identical** | /home/ctyun/g35-cross.log |
| cargo warnings | 0 | **0** | cargo build (touch + rebuild, grep warning = 0) |
| every source file | ≤ 700 lines | **max 700** (print.rs, untouched) | wc -l |

- exam: 173 pass, 1 fail = a_temp only (known base defect
  `UnknownRegister @sa_fmt_f64_shortest`, excluded from gate
  caliber, same as every gate since G14). The 5 new positives all
  PASS: list_nest_ord_mk, list_nest_ord_bytes_mk, list_nest_ord_param,
  list_nest_ord_var, list_nest_ord_mixed. First regression
  q_nest_ord_var_param flipped pass (was 4012 in G34).
- negatives: 73 = 73 − 2 retired (neg_nest_ord_mk,
  neg_nest_ord_bytes_mk) + 2 added (neg_nest_ord_cons,
  neg_nest_ord_atom_direct). All refused with expected codes.
- census: 100 probes = 94 G34 + 6 new q_nest_ord_*_rt. Emit-ok 92
  (first pass). The 8 emit-fails are all expected boundary
  refusals (see § Census notes). Build-ok 91 (q_str_empty fails
  at build-exe, known gap). BEAM-vs-EXE mismatches: none.
- cross: 9/9 stdout byte-identical (x_nth_literal, x_nth_param,
  x_str_tokens_idx, x_fib20, x_sum100k, x_nested, x_bubble,
  x_strcat, x_wordfreq).

## Plugin pin (double-checked)

- Pin 87b451bc (DEF-BYTES-ARR), isolated HOME /home/ctyun/g16-home.
- Gate start (13:06): libsla.so 38718624 B, mtime 2026-12-04
  14:54, md5 f6880394e0a624e48fac67fe488f3b5f. (#33738 also
  verified the same md5 at /media/vdb/plugin-87b451bc/zig-out/
  lib/libsla.so.)
- Gate end (14:13): same file, md5 f6880394e0a624e48fac67fe488f3b5f,
  sha256 308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1.
  Two checks agree.

## Design deviation from PLAN §4 (must be recorded)

PLAN estimated the new runtime emitter `emit_nest_ord_rt` at
+150 lines in nest_ord.rs. Actual: nest_ord.rs 193 → 370
(+177, +27 over estimate). The per-layer prefix rule, the
List-vs-Scalar term-order fold branches, and the ord==0 guards
at every step took more lines than estimated. Scope, design,
and acceptance are unchanged; the file is 370 lines, well under
the 700 cap. No other deviation.

## Implementation (files changed)

- `esa/crates/esa-emit/src/nest_ord.rs` (193 → 370):
  `lower_list_nest_ord` now tries the static arm first
  (G33 behavior unchanged) and falls back to the G34 runtime
  shapes on failure (`resolve_shape` + new emitter
  `emit_nest_ord_rt`, same shape-source order as
  `list_eq::lower_list_nest`). `emit_nest_ord_rt`: runtime
  `while ord == 0` loop, inner lengths from `lens[i]`
  (`shape_lens_at`), per-layer prefix rule (runs only while
  ord is still 0), List-vs-Scalar term-order fold (only when
  an element pair exists to fold; an empty side falls through
  to the prefix rule), scalar pairs via `list_elem_ord`,
  nested pairs recurse. ord is non-idempotent: every step is
  guarded by ord==0.
- `esa/crates/esa-runner/src/cases.rs`: G35 block (+5 cases,
  Rust baselines).
- `neg/EXPECTED.md`: retire neg_nest_ord_mk +
  neg_nest_ord_bytes_mk, add neg_nest_ord_cons +
  neg_nest_ord_atom_direct; Gate 35 notes appended.
- New exam cases (Rust baselines in `esa/expected-rust/`):
  list_nest_ord_mk, list_nest_ord_bytes_mk, list_nest_ord_param,
  list_nest_ord_var, list_nest_ord_mixed (each with .esa +
  golden.txt + gen/main.sla; .sla md5 matches gen/main.sla for
  all five). The mk/var cases pass list arguments through
  `id/1` (see § Base issue update); the mk case includes the
  PLAN §5 guard cases (`[[1,9]] < [[2,0]]` and its mirror, so
  a decided first element must not be overwritten).
- New negatives: neg/neg_nest_ord_cons.esa,
  neg/neg_nest_ord_atom_direct.esa. Deleted neg/neg_nest_ord_mk.esa,
  neg/neg_nest_ord_bytes_mk.esa.
- Census: /media/vdb/g35-census/ (100 probes) + g35-run.sh.
  Cross sample script /media/vdb/beacon-work/g35-cross-sample.sh
  (same 9 programs + log format as G34).

## Fixed real problems found in-gate (all verified by re-run)

1. **Negative-run quoting bug** (first neg round void):
   the first neg round used an stdin-pipe transfer that broke
   on quoting — the retired files were deleted but the new
   files never landed, so that round's 73/73 was void. Fix:
   per-file base64 direct transfer, re-ran clean 73/73.
2. **Arm-consistency probe malformed**
   (`q_nest_ord_arm_rt`): the original probe passed the bare
   comparison as `io:format`'s 2nd arg on the literal lines
   (not a list); BEAM crashed (badarg) and esa refused 4012
   ("io:format arg list must be a literal list"). Fix round 1
   over-wrapped the mk lines as `[[mk(...) < mk(...)]]` (the
   values printed `[false]`/`[true]`; both arms still agreed).
   Fix round 2 wrapped only the literal lines and restored the
   mk lines to `[mk(...) < mk(...)]`; re-run PASS: BEAM
   `false|false|true|true`, EXE identical, SLA-TEST ok. Static
   and runtime arms agree line by line. Both fixes are
   documented in the probe file comments and in the census log
   (corrected re-run sections appended).
3. **No gate cross-sample runner**: `cross/cross-bench.sh`
   is not executable (Permission denied) and runs the full
   53-case bench, not the 9-program gate sample. Wrote
   `g35-cross-sample.sh` (same 9 programs + log format as
   G34) and ran that instead. cross-bench.sh untouched.
4. **Exam done-file watcher date bug** (cosmetic, in the
   watcher command, not the repo): `date +%Y-%m-%d %H:%M:%S`
   was unquoted, so `g35-exam-done.txt` carries a "date: extra
   operand" error line. Counts unaffected (PASS 173; FAIL
   lines 2 = the a_temp line + the "FAILED: a_temp" summary
   line, i.e. one failing case).

## Base issue update (#33837 follow-up to G34 § Base issue)

The G34 base issue (`sa sla test` mishandles array-literal
arguments to functions returning nested lists) now has a
minim + layering (worker 44421914, 13:01, verified by the
main session): `minim_33837.esa` (313 B), README-33837.md,
comparison.txt in /media/vdb/beacon-work/minim-33837/.
**Layer conclusion: neither the test-runner evaluation path
nor a compile-option divergence. Root cause is sla codegen
(plugin/sci side): the out-struct return stores the caller's
array pointer verbatim (aliasing, no copy); the caller then
ends the literal buffer's lifetime, the second call's alloc
reuses the block, and the first result is overwritten.**
Evidence: `sa sla test` rc=1 FAIL panic 101; `sa test main.sa`
same FAIL (identical compiled products); E2
`mk([1,2])==mk([3,4])` also computes true (first result
overwritten, not elements miscomputed); **exe runtime is
also wrong** (hand-edited .sa prints RUNTIME-TRUE; build-exe's
`false` is a translator static inline literal); moving the
`!tmp_198` lifetime-end past the comparison makes `sa test`
PASS. Registered only, no fix; summary sent to muse **#33876**.
The G35 mk/var exam cases still use the `id/1` workaround
until a DEF is approved.

## Census notes

- 100 probes: 92 emit-ok first pass, 8 emit-fails. The 8 are
  all expected boundary refusals: q_dual_arith_andalso (4011),
  q_list_eq_bytes_mixed, q_list_ord_atom, q_nest_ord_atom,
  q_str_exact_mixed, q_str_guard_eq, q_str_guard_ord (all
  4012), plus q_nest_ord_arm_rt (4012, malformed probe —
  fixed and re-run passing, see § Fixed problems). After the
  arm fix, effective emit-ok is 93.
- Flipped refuse → pass (G35): q_nest_ord_mk (EMIT rc=0, exe
  true = BEAM true), q_nest_ord_var_param (EMIT rc=0, exe true
  = BEAM true; its TEST shows 0 passed/0 failed — no @test in
  the probe, the verdict is the exe run).
- New 6 probes all pass (EMIT rc=0, SLA-TEST rc=0, BUILD-EXE
  rc=0, exe output = BEAM output): q_nest_ord_mk_rt
  (false|true), q_nest_ord_param_rt (true|false),
  q_nest_ord_bytes_mk_rt (true|false), q_nest_ord_var_rt
  (false|true), q_nest_ord_mixed_rt (true|false),
  q_nest_ord_rt (true|false|false). Arm probe after fix:
  false|false|true|true (static vs runtime arms agree).
- Edge cases identical to G33/G34: q_str_empty fails SLA-TEST
  and BUILD-EXE (Cannot infer empty array literal type);
  q_dual_arith_atom BEAM rc=1 (badarith crash, BEAM-side
  instability) with EXE rc=117 + PANIC 501 (locked in G27).

## Retained limitations (for later gates)

- Ordering direct forms are DONE this gate (removed from the
  retained list; G35 scope closed).
- Runtime cons-built nested list ordering refuses 4012
  (neg_nest_ord_cons; the cons tail path carries no threaded
  shape).
- Atom-element ordering 4012 (neg_nest_ord_atom_direct;
  `list_elem_ord` has no atom arm).
- Nested BL params: no threading (comparison refuses 4012).
- No NestShape→RuntimeShape fallback: a static literal whose
  shape is None compared against a threaded operand refuses.
- Empty-list literal / empty-string type inference
  (q_str_empty fails at build-exe); Bytes printing 4013;
  t18 base residue (struct literal returning a Bytes array
  segfaults, exe rc=139); Tri unguarded forwarding 4011; BL
  receiving int 4011; rank conservative refusal; trace only
  shows evaluated call sites; `h` reserved name (compiler
  side); maps:get 3+ level nested shallow copy (muse #30671
  closed as registered-not-fixed); K8/K6/K7/K0/L16/K5/K10
  stand.
- The #33837 aliasing base issue is registered, awaiting the
  user's nod for a DEF (summary #33876).
- File sizes after G35: nest_ord.rs 370 (room 330), list_eq.rs
  691, expr.rs 699, print.rs 700 (must split before touching),
  call.rs 684, nest_pair.rs 568, lib.rs 659.

## Self-review

- Conclusion: **G35 通过**. All four acceptance numbers meet
  or exceed target; cargo zero warnings; every file ≤ 700 lines;
  plugin pin verified at gate start and end (md5 f6880394 both
  times); HEAD chain clean (PLAN 357ed1c → implementation →
  this RESULT). No no-cache-line files touched; no G34 RESULT or
  logs touched; shared pin installation untouched (only md5
  checked). Root disk / 39G free, /media/vdb 175G free at gate
  end; load 4.20/3.67/3.88; available memory 11970M — all within
  thresholds, no intervention.
