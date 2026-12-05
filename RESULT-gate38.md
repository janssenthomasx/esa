# RESULT-gate38.md — G38: call-boundary atom collapse + heterogeneous inner-list typing

- Gate: G38 (muse #34559 assignment, PLAN 00b52ad, approval #34595)
- Scope: core = call-boundary atom collapse (incl. scalar form + t1
  assertion gap) + heterogeneous inner-list join to Unknown 4012;
  conditional stretch = empty-list/empty-string inference (EXITED,
  see Deviation §2); deferred = coerce 4011, non-literal-head
  UseAfterMove; registered-only = Bytes printing 4013, t18.
- Head (implementation): 29e5504
- Head (RESULT): 90b5375 (bulk of this RESULT; this follow-up commit fills the RESULT head)
- Plugin pin: 87b451bc (start md5 f6880394e0a624e48fac67fe488f3b5f,
  38718624 B, verified 2026-12-05 ~20:38; end md5
  f6880394e0a624e48fac67fe488f3b5f, 38718624 B, verified
  2026-12-06 ~03:17 — unchanged)

## Verdict (self-review)

PASS — G38 passes self-review. Exam 189/190 (only a_temp, the
known base defect); negatives 69/69; census 110 probes,
emit-ok 106, MISMATCH 0; cross sample 9/9 byte-identical;
cargo zero warnings; every source file ≤ 700 lines; plugin
pin unchanged (87b451bc). The two core items (A1 call-boundary
atom collapse, B1 hetero inner lists) are implemented and
verified against BEAM goldens; the stretch exited per
muse #34595 (see Deviation §2); the testassert global
fallback was implemented then reverted (see Deviation §3).

## Numbers

- Exam: 189 / 190 (a_temp excluded: known base defect
  UnknownRegister @sa_fmt_f64_shortest; full log
  /home/ctyun/g38-exam-full.log; re-run 33/33 ALL CHECKS
  PASS, log /home/ctyun/g38-exam-rerun.log — 160 full-run
  + 29 re-run = 189; the 29 re-run passes are the
  testassert-revert fix, see Deviation §3)
- Negatives: 69 / 69 (retired neg_nest_ord_atom_direct and
  neg_nest_eq_atom_direct; same log, line 322: ALL 69
  NEGATIVE CASES REFUSED WITH EXPECTED CODES)
- Census: 110 probes, emit-ok 106, MISMATCH 0 (108 G37 probes +
  q_nest_ord_atom_mk_rt + q_nest_eq_atom_mk_rt; run
  2026-12-06 01:42:33–02:39:02 CST, log
  /home/ctyun/g38-census.log md5 d2d5e046467d6527448ec71e0686b050,
  script /media/vdb/g37-census/g38-run.sh — copy of g37-run.sh
  with only LOG retargeted to /home/ctyun/g38-census.log,
  so the G37 baseline log is not truncated; G37 baseline log
  md5 unchanged 11dba72dfe28474068858701af22a0de). Emit-ok 106 =
  baseline 103 + 1 (q_nest_ord_bool regression fixed, see
  Deviation §1) + 2 (new probes, both full-pass: EMIT/TEST/
  BUILD-EXE/EXE RC=0, exe matches BEAM). Emit-fail 4, all
  expected refusals: q_dual_arith_andalso (4011 unguarded dual
  arithmetic), q_list_eq_bytes_mixed (4012), q_str_guard_eq and
  q_str_guard_ord (4012 guard). BEAM-fail 2 (pre-existing
  BEAM-side crashes: q_dual_arith_atom badarith,
  q_dual_slice badmatch). q_str_empty stays emit-ok +
  build-fail (Cannot infer empty array literal type). One
  load artifact: q_nest_eq_mk_rt timed out in-census
  (SLA-TEST rc=124, BUILD-EXE rc=124, 183s) while the box
  ran other members' zig tests (15-min load ~36 during the
  census); it passes on re-run (test rc=0 20281ms, build
  rc=0 23001ms, exe true/false = BEAM; log
  /home/ctyun/g38-q_nest_eq_mk_rt-rerun.log, 02:40:52–
  02:41:35 CST). It passed identically in the G37 baseline
  (build 3354ms). Not a regression.
- Cross: 9 / 9 byte-identical (sample log
  /home/ctyun/g38-cross.log md5 e068a7265837cb04881b9ddadd4505ea,
  run 2026-12-06 03:10:00–03:14:51 CST; 9 programs:
  x_nth_literal, x_nth_param, x_str_tokens_idx, x_fib20,
  x_sum100k, x_nested, x_bubble, x_strcat, x_wordfreq —
  each EMIT/ERLC/BUILD-EXE/EXE/BEAM RC=0, exe stdout
  byte-identical to BEAM). Full bench (script
  cross/cross-bench.sh; log /home/ctyun/g38-cross-bench.log
  md5 e587c46498b9ea7deacf1076b4ad71d8; results.tsv, 54
  programs, run ~02:50–03:07:19 CST): all RC=0 except
  4 expected esa refusals (emit rc=2: x_map_value_type,
  x_mb_g3, x_pid_print, x_link_client — out-of-scope
  forms; erlc 0/54, beam 0/54).
- cargo: zero warnings (final rebuild 2026-12-06 01:22 CST,
  28.51s, log /tmp/g38-build11.log, 0 warnings; the revert
  rebuild after the testassert change)
- Every source file ≤ 700 lines: yes (call.rs 689, expr.rs 563,
  list_eq.rs 642, atomcode.rs 38, listlit.rs 177,
  list_hetero.rs 69, nest_pair.rs 623, atom_ord.rs 149,
  testassert.rs 427 (reverted to HEAD), print.rs 700,
  maps.rs 699; also changed this gate: stmt.rs 628,
  nest_ord.rs 403, list_exact.rs 206, lib.rs 664,
  records.rs 223, retderive.rs 310, ty.rs 149, value.rs 189,
  cases.rs 594; all re-verified 2026-12-06 03:17 CST)

## What was implemented

1. G37 census baseline (step 0, before any G38 code): fixed the
   4 stale /media/vdb/g36-census/ paths in g37-run.sh, rebuilt esa,
   ran the G37 census 2026-12-05 20:52:29–21:07:15 CST: 108 probes,
   emit-ok 103, MISMATCH 0, beam-fail 2 (pre-existing BEAM-side
   crashes), emit-fail 5 (all expected refusals), test-fail 1 +
   exe-fail 1 (q_str_empty, the stretch item). The 103 (not ~104)
   is explained by one G37 regression found by this census — see
   Deviation §1. The G38 emit-ok target was therefore ~105
   (103 + 2 new probes); the actual is 106, because the
   regression fix restores q_nest_ord_bool as well (103 + 1
   fix + 2 new).
2. A1 — call-site caller-code passthrough (call.rs + atomcode.rs):
   new helper caller_atom_code: for a callee whose input_atom_codes
   is empty (no pattern atoms, no case dispatch), an atom argument
   takes the caller's code (enclosing function's input-table code
   when the name is in it, else the GLOBAL code via the existing
   atom_code_global) instead of other_atom_code (1). Callees WITH
   pattern atoms keep the old input_atom_code convention (their
   case dispatch compares against input codes). The tuple-tag
   branch (call.rs) and the Dual arg-pushing (argpush.rs) are
   untouched. Verified: e_mk_eq.sla now emits mk(1)/mk(2) (was
   mk(1)/mk(1)); sa test RC=0, build-exe RC=0, exe prints
   true/false (BEAM: true, false).
3. t1 scalar-form assertion gap (testassert.rs): the t1 case now
   carries its 2 @test assertions through the Bool arm (the
   asserted values are Bool comparisons f(a)==f(b) /
   f(a)==f(a), checked against the literals false/true:
   `if (f(1) == f(4)) != false { panic(101); };` and
   `if (f(1) == f(1)) != true { panic(102); };`). A global_atoms
   fallback in the Atom arm was implemented first, then REVERTED
   (see Deviation §3) — the Bool-arm assertions do not need it,
   and the fallback silently added @test assertions to 29
   existing cases. Verified: f(b) emits f(4) (was f(1));
   list_atom_scalar PASS (diff byte-identical, @test ok);
   sa test RC=0, exe true/false (BEAM: true, false).
4. B1 — heterogeneous inner lists (Ty::HeteroList, esa-ast ty.rs
   + value.rs + esa-emit listlit.rs / list_eq.rs / list_hetero.rs /
   nest_pair.rs / nest_shape.rs / retderive.rs / records.rs /
   stmt.rs / call.rs):
   - New Ty variant HeteroList(Vec<Ty>): a fixed-length hetero-
     geneous list, one type per position, in order. Created only
     when the element join fails but every element is an i64-width
     scalar (Atom/I64), so the runtime layout is a flat i64 array.
     A hetero list is never a tuple and never a map entry.
     sla_type renders [i64; n]; join_types joins per position
     (arity mismatch or unjoinable position -> 4011); hetero never
     joins with a uniform list. type_of_value returns HeteroList
     on join failure (this fixes the trace: mk's return becomes
     List(HeteroList([Atom, I64]), 1) instead of Unknown).
   - lower_list (moved to listlit.rs): on join failure, if all
     element types are Atom/I64, record hetero and build the array
     literal per position (no D2 padding — hetero length is exact).
     The tail path (cons with tail) is untouched — hetero + tail
     still refuses 4011.
   - emit_hetero_cmp (moved to list_hetero.rs): (HeteroList,
     HeteroList) -> length check, then per-position unroll
     (recursing for a hetero position; scalar positions via
     list_elem_cmp / list_elem_exact per the exact flag), each step
     guarded by if (res). (HeteroList, List(e)) with e != Unknown
     -> fold false (a HeteroList always holds both an Atom and an
     I64 position, so some position disagrees with any single
     uniform type). Unknown / non-List -> loud 4012.
   - Routing (is_listish in nest_pair.rs): lower_list_eq,
     lower_list_ord, lower_list_nest, lower_list_nest_ord and
     lower_list_exact treat HeteroList as listish, so hetero
     element types route to the nested arms instead of the flat
     loop (which refused). The (List, List) arms of emit_nest_elem
     (static) and emit_nest_rt (runtime) call emit_hetero_cmp
     directly for hetero elements (a hetero element is a
     fixed-length array, not a uniform list — the recursion expects
     Ty::List element types; the runtime arm also has no lens to
     look up for a hetero inner list, so it loops over the outer
     length instead).
   - Shape gate (call.rs): a nested-list call return now attaches
     its runtime shape whenever the element type is listish, not
     only when the out-struct has a lens field. A hetero return
     has no lens field (its inner length is fixed in the type), so
     the old gate left l.shape None and lower_list_nest refused
     the runtime arm.
   - Zero (nest_pair.rs zero_array + stmt.rs
     build_list_return_struct): a hetero list zeroes per position
     ([0, 0] for [Atom, I64]); the out-array zero for a hetero
     element type is the per-position array literal, not
     zero_lit's "0" (which made the out array [i64; n] and the
     struct copy fail the SLA type check with TypeMismatch in mk).
   - Verified: t4.esa (mk(a,1)==mk(a,1)) emit RC=0, sa test RC=0,
     build-exe RC=0, exe prints true (BEAM: true); the false
     direction mk(a,1)==mk(b,1) prints false (BEAM: false). The
     literal hetero form [[a,1]]==[[a,1]] also emits and compares
     per position (t4c).
5. Splits (700-line cap): call.rs 684 -> 689 after the A1 + shape
   work, split first in effect by moving input_atom_code +
   caller_atom_code to new atomcode.rs (38 lines; call.rs 689).
   expr.rs 699 -> 731 after B1, split by moving lower_list to new
   listlit.rs (177 lines; expr.rs 563). list_eq.rs 629 -> 702
   after B1 + the (List, List) arm fix, split by moving
   emit_hetero_cmp to new list_hetero.rs (69 lines; list_eq.rs
   642). lib.rs registers atomcode, listlit, list_hetero.
   Zero-behavior-change is NOT separately verified by a split run
   (the splits landed interleaved with the B1 arms); the full exam
   is the verification (see Numbers).
6. New positives (4, all Rust baselines in esa/expected-rust/):
   list_nest_ord_atom_mk (mk(a)<mk(b) true, mk(b)<mk(a) false),
   list_nest_eq_atom_mk (mk(a)==mk(b) false, mk(a)==mk(a) true),
   list_atom_scalar (f(a)==f(b) false, f(a)==f(a) true; the @test
   assertions pin the t1 gap), list_nest_eq_atom_hetero
   (mk(a,1)==mk(a,1) true, mk(a,1)==mk(b,1) false). BEAM goldens
   verified per item (see exam goldens); each .sla reviewed
   (mk(1)/mk(2) distinct, f(4) for b, per-position vals[][0]/[1]
   comparisons, 2 @test panics each) before copying to
   expected-rust/.
7. Negatives 71 -> 69: retired neg_nest_ord_atom_direct and
   neg_nest_eq_atom_direct (files deleted, entry lines removed
   from neg/EXPECTED.md, Gate 38 notes appended). No new
   negatives added.
8. Census probes +2: q_nest_ord_atom_mk_rt (var-forwarded mk call
   results M1<M2 true, M2<M1 false) and q_nest_eq_atom_mk_rt
   (var-forwarded mk arg X=a; mk(X)==mk(b) false, mk(X)==mk(a)
   true). Both verified individually (emit/test/build/exe RC=0,
   exe matches BEAM). Note: the ord probe uses var-forwarded call
   RESULTS, not var-forwarded ARGS — mk(X)<mk(b) with X=a still
   refuses (the call result carries no statik; see Retained §2).

## Deviation §1 — census baseline 103 (not ~104) and the q_nest_ord_bool regression

The G37 census (step 0) measured emit-ok 103, not the ~104 the
G37 PLAN expected. The one-probe gap is a G37 regression, found by
this census and fixed in G38 stage 1:

- Probe q_nest_ord_bool ([[[false]] < [[true]]], 3-level nested
  bool ordering, G33): G36 census EMIT rc=0 (full pass); G37
  census EMIT rc=2 4012 "ordering comparison on lists not
  supported". Same probe file in both census dirs (verified
  identical by diff). Reproduced with the pre-fix binary:
  [[false] < [true]] (2-level) RC=0, [[[false]] < [[true]]]
  (3-level) RC=2, [[[1]] < [[2]]] (3-level numbers) RC=0,
  [[[a]] < [[b]]] (3-level atoms) RC=0 — bool-specific at depth 3.
- Root cause: G37 added an unconditional
  atom_ord_pairs(l, r, atoms).ok_or_else(list_ord_refusal)? in
  lower_list_nest_ord (nest_ord.rs). atom_ord_pairs walks (statik,
  ty) in parallel; the parser produces Node::Atom("false"/"true"),
  the type system types them Ty::Bool, but the evaluator stores
  them as Value::Atom("false"/"true") (there is no Value::Bool);
  collect_value_atoms's Atom arm requires ty == Ty::Atom and
  returns false for a Bool-typed atom leaf -> atom_ord_pairs
  returns None -> refusal.
- Fix (atom_ord.rs collect_value_atoms Atom arm): a
  Value::Atom("true"/"false") leaf returns true immediately (a
  bool literal, not a rank atom; do not collect, do not require
  ty Atom). Verified: q_nest_ord_bool.esa now emits RC=0.
- Consequence for G38 acceptance: the baseline emit-ok is 103,
  not ~104, so the pre-fix G38 target was ~105 (103 + 2 new
  probes). The actual G38 census is 106: the fix restores the
  regressed probe, so 103 + 1 (q_nest_ord_bool fixed) + 2
  (new probes) = 106. RESULT-gate37.md lines 33/99-100 record
  the expected flips (q_list_ord_atom, q_nest_ord_atom,
  q_str_exact_mixed) and expected emit-ok ~104; actual 103 =
  99 + 3 flips + 2 new probes - 1 regression.

## Deviation §2 — stretch (empty-list/empty-string inference): NOT taken, exits

Per muse #34595: if no clean approach exists, the stretch exits,
the loud refusal is kept, and the core gate is unaffected. No
clean approach exists (tested 2026-12-05 ~23:2x, all on the
current pin 87b451bc):

- m_empty.esa (`let t1 = [];`): esa emits RC=0; sa build-exe
  fails RC=1 "Cannot infer empty array literal type" (the sa type
  checker, not esa). This is the pre-existing q_str_empty
  census behavior (test-fail + exe-fail in the G37 baseline).
- `let t1: [i64; 0] = [];` (explicit type annotation on the empty
  literal): sa build-exe STILL fails with the same "Cannot infer
  empty array literal type" — the annotation is parsed but does
  not resolve the inference.
- `([] as [i64; 0])` (cast): same failure.
- `[0; 0]` (repeat syntax): compiles, but the zero-size
  allocation is unsound — println on it traps BorrowConflict
  ("pointer offset exceeds allocation size"). Not a clean
  approach for a value the translator must emit.
- The [] == [] mechanism (esa annotating the empty literal's type)
  therefore has no clean .sla form to target. The stretch exits:
  no emit change; [] == [] keeps its current behavior (esa emits,
  sa refuses at build-exe). q_str_empty stays an emit-ok +
  build-fail census probe. The [] == [] default-type question
  (muse #34595: Erlang semantics, [] == [] is true) remains open
  for a later gate if the sa side gains empty-array inference.

## Deviation §3 — testassert global fallback: implemented, then reverted

The first G38 implementation added a global_atoms fallback in
assert_value's Atom arm (testassert.rs): when the callee's
atom_codes lookup missed, fall back to the global code for the
atom name. It was meant to close the t1 zero-assertion gap
(comparison results are computed, not literals). It worked for
t1, but the full exam (2026-12-05 23:41–00:58, log
/home/ctyun/g38-exam-full.log) came back 160/190 with 29
failures, all "diff vs Rust expected output" — the fallback
had silently ADDED @test assertions to 29 existing cases
(try_of, bytes_ord, bytes_mixed, slice_cmp, slice_mixed,
dual_cmp, dual_helper, map_rt_keys, map_rt_iskey,
map_rt_byteskey_iskey, dual_ret_helper, dual_ret_arith,
list_eq_rt, list_ord_rt, str_cmp_rt, str_exact, list_eq_bytes,
list_eq_bytes_rt, list_nest_eq, list_nest_eq_bytes,
list_nest_exact, list_nest_ord_bytes, list_nest_ord_rt,
list_nest_eq_param, list_nest_ord_param, list_nest_ord_cons,
list_nest_ord_cons_param, list_nest_ord_cons_deep,
list_nest_eq_cons), including the frozen Python baseline case
list_nest_eq_param (whose baseline cannot change) — and a
global code is not guaranteed to equal the callee's actually
emitted code for non-true/false atoms, so the added
assertions are not faithful. Decision: REVERT the fallback
(delete the `else if let Some((_, c)) = self.global_atoms...`
branch; testassert.rs back to exactly HEAD, verified by an
empty git diff). The revert is safe for the gate because
list_atom_scalar's 2 assertions go through the Bool arm, not
the Atom arm. Proof: after the revert + rebuild (2026-12-06
01:22 CST, zero warnings), the 33-case re-run (29 failed + 4
new, log /home/ctyun/g38-exam-rerun.log) passed 33/33, ALL
CHECKS PASS — effective exam 189/190 (only a_temp). The
revert adds no new assertion behavior; the 160 full-run
passes were unaffected by the fallback (their .sla matched
the baseline), so they still pass after removal.

## In-gate fixes (problems found and fixed inside G38)

1. q_nest_ord_bool regression (see Deviation §1): bool leaves in
   collect_value_atoms. Fixed in stage 1.
2. Build E0308 (list_eq.rs emit_hetero_cmp mixed arm): `*e` is
   Box<Ty>, not Ty — dereferenced to `**e != Ty::Unknown`.
3. Build E0624 (nest_pair.rs calls emit_hetero_cmp): the helper
   was private — made pub(crate).
4. Routing: lower_list_eq / lower_list_ord routed hetero element
   types to the flat loop (which refused) instead of the nested
   arms — widened all five route/fold sites with is_listish
   (list_eq.rs x3, nest_ord.rs, list_exact.rs).
5. (List, List) arms: emit_nest_elem / emit_nest_rt assumed
   Ty::List element types and refused hetero elements — both arms
   now call emit_hetero_cmp directly for hetero elements (the
   runtime arm also loops over the outer length, since a hetero
   inner list has no lens).
6. Shape gate (call.rs): the nested-list call-return shape was
   attached only when the out-struct had a lens field; a hetero
   return has none, so l.shape was None and the runtime arm
   refused — now attached on the element type (is_listish).
   (Borrow fix: the flag is computed before `vet` moves into the
   return type.)
7. Zero (stmt.rs + zero_array): the out-array zero for a hetero
   element type was "0" — now the per-position array literal.
   (Found via the sa TypeMismatch in mk.)
8. list_eq.rs 702 > 700 after the (List, List) arm fix — split
   emit_hetero_cmp to new list_hetero.rs (69 lines; list_eq.rs
   642). call.rs had a double blank line left by the atomcode
   split — collapsed.
9. Census probe q_nest_ord_atom_mk_rt first written with
   var-forwarded mk ARGS (mk(X)<mk(b), X=a) — refuses 4012 (the
   statik gate, see Retained §2). Rewritten to var-forwarded call
   RESULTS (M1=mk(a), M2=mk(b), M1<M2) which passes; the arg form
   is documented in the probe header and Retained §2.

## Retained (not fixed this gate)

1. Var-forwarded mk ARGS for ordering still refuse 4012:
   mk(X)<mk(b) with X=a. The call result carries no statik
   (lower_local_call evaluates with Env::new(), so X is unbound
   in the fresh env) and atom_ord_pairs needs statiks. The
   var-forwarded call-RESULT form (M1=mk(a)) passes. Fixing this
   needs the call-site evaluator to see the caller's env — a
   deeper change, out of this gate's scope. (Same family as
   neg_nest_ord_atom_param, which stays.)
2. Hetero + cons tail still refuses 4011 (lower_list tail path
   untouched); hetero cons ([H | T] with a hetero head) is not
   implemented (cons.rs `nested` check admits only Ty::List
   elements). Hetero as a function PARAMETER has no threaded shape
   (param_shape_level admits only Ty::List inner elements) — a
   hetero param would refuse at its comparison site.
3. Atomic-element / mixed-element =:= beyond G37 still refuses
   4012; hetero =:= is NOT tested (the hetero helper takes the
   exact flag and would route, but no exam case covers it).
4. Ordering on hetero lists still refuses (list_elem_ord has no
   HeteroList arm) — by design; only == / /= are implemented.
5. coerce 4011, non-literal-head UseAfterMove: deferred per PLAN.
   Bytes printing 4013, t18: base items, registered only.
6. t1's @test now covers the scalar collapse (2 Bool-arm
   assertions). The general "computed atom, no literal"
   assertion gap may still recur for other callee shapes: with
   the global fallback reverted, an Atom-typed assertion whose
   callee table misses is silently dropped (as before G38),
   and the Bool arm only covers true/false-valued comparisons.
   A faithful fix would need the callee's actually emitted code
   for the atom, not the global code — a later gate, if the gap
   bites again.

## Gate-start / gate-end pin checks

- Start: /home/ctyun/g16-home/.local/share/sa_plugins/installed/
  sla/current/libsla.so, 38718624 B, md5
  f6880394e0a624e48fac67fe488f3b5f = pin 87b451bc, verified
  2026-12-05 ~20:38. (Bare ls of g16-home looks empty — the top
  level holds only hidden dirs; the pin lives under
  .local/share/sa_plugins/installed/sla/current/.)
- End: /home/ctyun/g16-home/.local/share/sa_plugins/installed/
  sla/current/libsla.so, 38718624 B, md5
  f6880394e0a624e48fac67fe488f3b5f = pin 87b451bc, verified
  2026-12-06 ~03:17 CST (mtime 2026-12-04 14:54:49 +0800,
  unchanged from gate start). No plugin change this gate.

## Files

- Implementation (29e5504): esa/crates/esa-ast/src/ty.rs,
  value.rs; esa/crates/esa-emit/src/atom_ord.rs, call.rs,
  expr.rs, lib.rs, list_eq.rs, list_exact.rs, nest_ord.rs,
  nest_pair.rs, records.rs, retderive.rs, stmt.rs,
  atomcode.rs (new), listlit.rs (new), list_hetero.rs (new);
  (testassert.rs: fallback implemented then reverted — file
  is identical to HEAD, not in the implementation commit);
  esa/crates/esa-runner/src/cases.rs; exam/list_nest_ord_atom_mk/,
  exam/list_nest_eq_atom_mk/, exam/list_atom_scalar/,
  exam/list_nest_eq_atom_hetero/ (each .esa + golden.txt + gen/);
  esa/expected-rust/list_nest_ord_atom_mk.sla,
  list_nest_eq_atom_mk.sla, list_atom_scalar.sla,
  list_nest_eq_atom_hetero.sla; neg/EXPECTED.md (2 entry lines
  removed, Gate 38 notes added); neg/neg_nest_ord_atom_direct.esa
  and neg/neg_nest_eq_atom_direct.esa deleted;
  /media/vdb/g37-census/q_nest_ord_atom_mk_rt.esa,
  q_nest_eq_atom_mk_rt.esa (census probes, not in the repo).
- RESULT (90b5375): RESULT-gate38.md (this file).
