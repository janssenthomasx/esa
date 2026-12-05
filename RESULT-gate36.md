# RESULT — Gate 36: Runtime cons-built nested list ordering

- Verdict: **G36 通过**（自审）。
- Date: 2026-12-05, implementation run 15:01–17:13 CST; exam round 1 finished ~16:29 (178/179), census ended 16:44:02, exam round 2 finished 17:07:54 (179/180), cross ended 17:09:40.
- muse approvals: #34015 (PLAN 2c6abab, 162 lines); scope ruling #34150 (16:25:02, option (a) accept spillover). Start + scope-question report #34133.
- HEAD chain: 2c6abab (G36 PLAN) → <implementation commit> → <this RESULT commit>.

## Scope (per PLAN 2c6abab, muse #34015; as amended by muse #34150)

Runtime cons-built nested list ordering (`[H1,..,Hk | T]`,
tail not statically evaluable; ordinary + Bytes elements,
arbitrary depth, `<`, `=<`, `>`, `>=`); static long forms and
G35 direct forms unchanged. First regression neg_nest_ord_cons.
Per muse #34150 (a), the scope also takes the equality
spillover (see § Design deviation): nested list equality on
runtime cons-built lists, via the G34 equality runtime arm.

## Acceptance numbers

| Check | Target | Measured | Evidence |
|---|---|---|---|
| exam positives | 173 → 178 (+1 ruling) → 179 | **179/180** (only a_temp fails) | /home/ctyun/g36-exam-full2.log |
| negatives | 73 → 73 (+ruling) → 72 | **72/72** | esa-check neg (ALL 72 REFUSED) |
| census | 100 → ~105 (+1 ruling) → 106 | **106 probes, 99 emit-ok** | /home/ctyun/g36-census.log, /media/vdb/g36-census/ |
| cross | 9/9 | **9/9 byte-identical** | /home/ctyun/g36-cross.log |
| cargo warnings | 0 | **0** | cargo build (grep warning = 0) |
| every source file | ≤ 700 lines | **max 700** (print.rs, untouched) | wc -l |

- exam: 179 pass, 1 fail = a_temp only (known base defect
  `UnknownRegister @sa_fmt_f64_shortest`, excluded from gate
  caliber, same as every gate since G14). The 6 new positives
  all PASS: list_nest_ord_cons, list_nest_ord_cons_bytes,
  list_nest_ord_cons_param, list_nest_ord_cons_var,
  list_nest_ord_cons_deep, list_nest_eq_cons. First regression
  neg_nest_ord_cons flipped pass (was 4012 in G35);
  neg_nest_eq_cons flipped pass too (was 4012 in G34).
  Round 1 (before the ruling) was 178/179; round 2 (after
  registering list_nest_eq_cons) is 179/180.
- negatives: 72 = 73 − 2 retired (neg_nest_ord_cons,
  neg_nest_eq_cons) + 1 added (neg_nest_ord_cons_mixed). All
  refused with expected codes.
- census: 106 probes = 100 G35 + 5 new q_nest_ord_cons_*_rt
  + 1 supplemental q_nest_eq_cons_rt (muse #34150). Emit-ok 99.
  The 7 emit-fails are the same known set as G35 (see
  § Census notes). Build-ok 98 (q_str_empty fails at
  build-exe, known gap). BEAM-vs-EXE mismatches: none.
- cross: 9/9 stdout byte-identical (x_nth_literal, x_nth_param,
  x_str_tokens_idx, x_fib20, x_sum100k, x_nested, x_bubble,
  x_strcat, x_wordfreq).

## Plugin pin (double-checked)

- Pin 87b451bc (DEF-BYTES-ARR), isolated HOME /home/ctyun/g16-home.
- Gate start (14:45, re-checked 15:03): libsla.so 38718624 B,
  mtime 2026-12-04 14:54, md5
  f6880394e0a624e48fac67fe488f3b5f.
- Gate end (17:13): same file, md5
  f6880394e0a624e48fac67fe488f3b5f, sha256
  308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1.
  Two checks agree.

## Design deviation from PLAN §4 (must be recorded)

PLAN approved ordering only; the equality spillover was not
in scope. The cons-threaded shape (`RuntimeShape::List`,
built by `cons_nested_shape`) is also consumed by the G34
equality runtime arm, so neg_nest_eq_cons
(`[[1] | T] == [[1] | T]`, registered 4012 in G34) now
translates and computes correctly. The flip was found by the
neg suite (neg_nest_eq_cons FAILED the expected refusal) and
verified before any scope decision: exe prints `true` =
BEAM for f([[2]]), and a differentiating probe
(`== [[2] | T]`, `== [[1], [3]]`, `/= [[1], [3]]`,
f([[0]])) prints false/false/true/false, line-identical to
BEAM — not a vacuous pass. Reported to muse as #34133; muse
ruled (a) accept in #34150 (16:25:02): retire
neg_nest_eq_cons, add positive list_nest_eq_cons with the
same census + cross checks, counts 173→179 / 73→72, and
record the spillover + ruling here. Option (b) — marking the
shape to withhold it from the equality path — was rejected
by muse as contrary to the line's calibre. No code change
was needed for the equality path (zero lines): the shape is
a valid RuntimeShape and the G34 arm consumes it as designed.
The consumer-side emitters (ordering and equality) are
untouched, per PLAN.

## Implementation (files changed)

- `esa/crates/esa-emit/src/cons.rs` (100 → 307, +207):
  construction allow-list admits List elements (struct/tuple
  still refuse 4012, same wording); zero-fill via
  `zero_array` (`zero_lit` renders "0" for a List); head
  writes via `elem_code` (`as_str` panics on Pair codes);
  mixed-kind check refuses 4012 when heads mix list/non-list
  or heads' list-ness differs from the tail element type
  (join_types would call the same mix a 4011 type conflict,
  but the mixed cons itself is the capability gap); new
  `cons_nested_shape` threads the runtime shape like
  `literal_shape` (heads' Pair len codes + tail level-1 lens
  while-copied into a fresh top lens array, never aliased —
  per the #33837 lesson; representative-element lens rebuilt
  as the nested array of every element's own lens array, None
  when every element is a flat list, Some/None mix refuses
  the shape; tail must carry a threaded shape with level-1
  lens present, else no shape and the comparison refuses 4012
  at its own site).
- `esa/crates/esa-runner/src/cases.rs`: G36 block (+6 cases,
  Rust baselines).
- `neg/EXPECTED.md`: retire neg_nest_ord_cons +
  neg_nest_eq_cons, add neg_nest_ord_cons_mixed, correct the
  G35 typo (neg_nest_ord_cons "Erlang itself prints true" →
  false; BEAM prints false for f([[2]])); Gate 36 notes
  appended.
- New exam cases (Rust baselines in `esa/expected-rust/`):
  list_nest_ord_cons, list_nest_ord_cons_bytes,
  list_nest_ord_cons_param, list_nest_ord_cons_var,
  list_nest_ord_cons_deep, list_nest_eq_cons (each with .esa +
  golden.txt; .sla byte-identical to gen/main.sla for all
  six). The mk/var cases pass list arguments through `id/1`
  (see § Base issue update); the eq case (f/g/k/m, == and /=)
  was landed by patrol wrap-up worker 71f9fded, verified
  against this worker's own BEAM measurements, and continued
  by this worker as the sole running G36 worker (parent
  16:35).
- New negatives: neg/neg_nest_ord_cons_mixed.esa. Deleted
  neg/neg_nest_ord_cons.esa, neg/neg_nest_eq_cons.esa.
- Census: /media/vdb/g36-census/ (106 probes) + g36-run.sh
  (adapted from g35-run.sh). Cross sample script
  /media/vdb/beacon-work/g36-cross-sample.sh (same 9 programs
  + log format as G35).

## Fixed real problems found in-gate (all verified by re-run)

1. **var case: `id/1` reused with two argument types → 4011.**
   `id([1, 2])` (flat) and `id([[1, 0]])` (nested) in one
   module made the translator unify `id`'s parameter type
   across call sites (each function is typed
   monomorphically): join of List(I64, 2) with
   List(List(I64, 2), 1) conflicts I64 vs List(I64, 2).
   Fix: separate `id2/1` for the nested head; re-ran PASS.
2. **param case: `[A | T] < [A | T]` → SA UseAfterMove.**
   A non-literal head is moved into the out array on the
   first cons, so the second cons site fails the SA build
   (`identifier 'a' was already consumed`). The tail, by
   contrast, is copied element-wise (while-copy) and reusable;
   a literal head can be re-emitted. Fix: redesigned to one
   cons per function compared against a literal; BEAM golden
   re-verified (false/true/true/false); re-ran PASS. The
   move semantics is a base-layer (SA type system) behavior,
   recorded in § Retained limitations.
3. **Census glob timing for the eq probe.** The eq census
   probe (q_nest_eq_cons_rt.esa) landed at 16:33, after the
   census run started (16:30:48), so the run script's glob
   missed it. Fix: ran the single probe through the same
   five stages manually and appended the section to
   /home/ctyun/g36-census.log (BEAM true|false, EMIT 0,
   SLA-TEST 0, BUILD-EXE 0, EXE true|false). Census total
   is 106 probes, 99 emit-ok.
4. **Neg-suite failure that exposed the spillover.** The
   post-implementation neg run failed neg_nest_eq_cons (it
   translated instead of refusing). Investigation proved the
   equality flip correct end-to-end (see § Design deviation),
   not a bug; the scope question went to muse (#34133) and
   the ruling (#34150 (a)) closed it. No workaround was
   applied.

## Base issue update (#33837 follow-up, DEF (lxxxiii))

Unchanged from G35: the sla codegen out-struct aliasing
defect is registered; CB segment 64 is fixing it (muse
#33989); the G36 mk/var exam cases still use the `id/1`
workaround for array-literal arguments. The G36
implementation itself introduces no new aliasing: the
threaded lens arrays are fresh temps, and the tail lens is
while-copied, never aliased.

## Census notes

- 106 probes: 99 emit-ok. The 7 emit-fails are the same
  known set as G35 (q_dual_arith_andalso 4011,
  q_list_eq_bytes_mixed, q_list_ord_atom, q_nest_ord_atom,
  q_str_exact_mixed, q_str_guard_eq, q_str_guard_ord, all
  4012); the G35 arm probe q_nest_ord_arm_rt now passes
  (fixed in G35 round 2). So 99 = 93 (G35 effective) + 5 new
  cons + 1 eq.
- Flipped refuse → pass (G36): the two retired negatives'
  shapes plus the 5 new cons probes and the eq probe, all
  BEAM == EXE.
- New probes all pass (EMIT rc=0, SLA-TEST rc=0, BUILD-EXE
  rc=0, exe output = BEAM output): q_nest_ord_cons_rt
  (false|true), q_nest_ord_cons_bytes_rt (true|false),
  q_nest_ord_cons_param_rt (false|true),
  q_nest_ord_cons_var_rt (false|true),
  q_nest_ord_cons_deep_rt (false|true),
  q_nest_eq_cons_rt (true|false).
- Edge cases identical to G35: q_str_empty fails BUILD-EXE
  (Cannot infer empty array literal type); q_dual_arith_atom
  BEAM rc=1 (badarith crash, BEAM-side instability) with EXE
  rc=117 + PANIC 501 (locked in G27).

## Retained limitations (for later gates)

- Runtime cons ordering and equality are DONE this gate
  (removed from the retained list; G36 scope closed).
- Atom-element ordering 4012 (neg_nest_ord_atom_direct;
  `list_elem_ord` has no atom arm).
- A non-literal cons head used in two cons sites fails the
  SA build with UseAfterMove (head array is moved into the
  out array; only literal heads re-emit, tails are
  element-wise copied). Base-layer behavior, not an esa bug.
- Non-literal list-head capacity mismatch in runtime cons
  refuses 4011 via `coerce_list` (it only re-renders array
  literals; element-wise coercion needs a copy loop it cannot
  emit). Refuses loudly, never silently wrong; out of PLAN
  scope.
- Mixed head/tail kinds in runtime cons still refuse 4012
  (neg_nest_ord_cons_mixed).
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
- The #33837 aliasing base issue is registered, DEF
  (lxxxiii) approved by the user 2026-12-05 13:10, CB 64
  fixing it.
- File sizes after G36: cons.rs 307 (room 393), nest_ord.rs
  370, list_eq.rs 691, expr.rs 699, print.rs 700 (must split
  before touching), call.rs 684, nest_pair.rs 568, lib.rs 659.

## Self-review

- Conclusion: **G36 通过**. All four acceptance numbers meet
  the amended targets (exam 179/180, neg 72/72, census 106
  probes / 99 emit-ok / 0 mismatches, cross 9/9); cargo zero
  warnings; every file ≤ 700 lines; plugin pin verified at
  gate start and end (md5 f6880394 both times); HEAD chain
  clean (PLAN 2c6abab → implementation → this RESULT). No
  no-cache-line files touched; no G35 RESULT or logs touched;
  shared pin installation untouched (only md5 checked). Root
  disk / 36G free, /media/vdb 157G free at gate end; load
  10.00/6.79/4.76, available memory 12489M — no #27041
  threshold trip (available > 3G, 15-min load < 24, no new
  OOM), no intervention.
