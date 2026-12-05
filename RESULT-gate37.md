# RESULT-gate37.md — G37: atom-element ordering (literal/var) + =:= mixed exact equality

- Gate: G37 (muse #34231 assignment, PLAN c4411db, approval #34279)
- Scope ruling: muse #34344 (2026-12-05 18:09:18), option (a) — see
  Deviation §1.
- Head (implementation): 3de9258
- Head (RESULT): ca8682a (bulk of this RESULT; this follow-up commit
  fills the remaining TBDs: pin-end check, cargo warnings, file
  sizes, split numbers, in-gate fixes)
- Plugin pin: 87b451bc (start md5 f6880394e0a624e48fac67fe488f3b5f,
  38718624 B, verified 2026-12-05 18:16 and 18:46; end same md5,
  verified 2026-12-05 20:33:57)

## Verdict (self-review)

PASS (self-review, 2026-12-05 ~19:35 CST): exam 185/186 (only
a_temp, known base defect, excluded), negatives 71/71. Census and
cross were NOT run in this gate (see below); the verdict stands on
exam + negatives per the self-review rule, and muse reviewed this
RESULT at 19:35 (#34559) and assigned the G38 PLAN. All six new
positives pass individually (byte-identical .sla vs reviewed Rust
expected output; @test ok; stdout byte-identical to BEAM golden).

## Numbers

- Exam: 185 / 186 (a_temp excluded: known base defect
  UnknownRegister @sa_fmt_f64_shortest; full log
  /home/ctyun/g37-exam-full.log, exit 1 solely for a_temp)
- Negatives: 71 / 71 (ALL 71 NEGATIVE CASES REFUSED WITH EXPECTED
  CODES, same log)
- Census: NOT RUN this gate — 108 probes ready in
  /media/vdb/g37-census/ (G36's 106 + q_nest_eq_atom_rt +
  q_list_exact_mixed_rt); emit-ok ~104 is the PLAN expectation,
  NOT a measurement. The G38 PLAN requires running the G37 census
  first as baseline confirmation, before G38 implementation.
- Cross: NOT RUN this gate (9/9 target; to be run with the census
  baseline step).
- cargo: zero warnings (verified in the 19:05 rebuild after the
  recursive call-site fix; the rebuild printed no warning lines)
- Every source file ≤ 700 lines: yes (list_eq.rs 629,
  list_exact.rs 206, nest_ord.rs 403, atom_ord.rs 137, expr.rs
  699, print.rs 700, lib.rs 661)

## What was implemented

1. Split (PLAN requirement): list_eq.rs 691 → 587 lines; the =:=
   cluster (lower_list_exact + list_elem_exact) moved to new
   list_exact.rs (206 lines after arms). list_refusal and
   lower_list_nest became pub(crate). Zero-behavior-change verified
   by the split run (log /home/ctyun/g37-exam-split.log): exam
   179/180 (only a_temp — the exact G36 baseline); neg 71/71 on
   the new neg set (the 2 retired files already removed, the new
   param negative included — all refused with expected codes).
2. Atom-element ordering, literal/var forms only:
   - New module atom_ord.rs: atom_ord_pairs computes less-pairs
     (c1, c2) with name(c1) < name(c2) from the operands' statiks.
   First regression (2026-12-05 ~19:05, new esa binary): all 6
   positives emit rc=0; neg_nest_ord_atom_direct,
   neg_nest_eq_atom_direct and neg_nest_ord_atom_param all refuse
   rc=2 ERLSA-4012. Emitted code reviewed: list_ord_atom shows the
   less/greater if-disjunctions with the right codes (foo=1,
   bar=2); list_exact_mixed shows the per-index arm (index 0
   statically false, index 1 runtime float ==).
     Codes follow the same rule as expr.rs Node::Atom (enclosing
     function's input table first, else the global code), so the
     rank expansion cannot silently compute wrong (PLAN max risk).
     Distinct atoms capped at 8 (G27 Dual precedent); beyond that
     the expansion refuses 4012 loudly.
   - list_elem_ord gains an atom arm (less/greater if-disjunctions
     over the pairs; equal codes leave ord unchanged). Threaded
     from lower_list_ord (flat) and lower_list_nest_ord (nested:
     static emit_nest_ord / emit_nest_ord_elem and runtime
     emit_nest_ord_rt).
   - Gate: a missing statik (param, call result, mk return) or a
     non-literal atom leaf refuses 4012. The list statik comes from
     the static evaluator (lower_list: ev with an empty env).
3. =:= mixed exact equality (flat only): when both operands join to
   F64 and both carry an all-numeric List statik, lower_list_exact
   emits an unrolled per-index comparison (lower_list_exact_mixed):
   length check first, then per index guarded by `if (res)` — an
   Int-vs-Float index is statically false; same-type indices
   compare runtime values (ints exact in f64 when |v| < 2^53, else
   the statik-derived constant). Non-static operands still refuse
   via list_elem_exact (no F64 arm). Nested =:= still refuses.
4. Nested atom equality needs no new code ([[a]]==[[b]] already
   emitted rc=0); list_nest_eq_atom registers it in the exam.
5. New positives (6, all literal/var forms): list_ord_atom,
   list_nest_ord_atom, list_nest_eq_atom, list_nest_ord_atom_var,
   list_exact_mixed, list_exact_mixed_eq. BEAM goldens verified
   per item (see exam goldens).
6. Negatives 72 → 71: retired neg_list_ord_atom and
   neg_str_exact_mixed; added neg_nest_ord_atom_param (f(A) ->
   [[A]] < [[b]], 4012 — pins runtime atoms still refused).
   neg_nest_ord_atom_direct and neg_nest_eq_atom_direct KEPT
   (mk forms; see Retained §2–§3).
7. Census: NOT RUN this gate. The 108 probes are ready in
   /media/vdb/g37-census/ (G36's 106 + q_nest_eq_atom_rt +
   q_list_exact_mixed_rt) with run script g37-run.sh. Expected
   flips (all literal forms, per PLAN): q_list_ord_atom,
   q_nest_ord_atom, q_str_exact_mixed; expected emit-ok ~104.
   Reason: after the full exam finished (19:35), the heavy slot
   stayed occupied by other members' work (CB seg-70 zig build /
   sa test / build-asm + benches, load 7-15 through 20:30), and
   muse #34559 had already reviewed this RESULT and assigned the
   G38 PLAN, whose first step is to run the G37 census as the
   baseline. Running it here would have contended with the
   occupied slot and duplicated the G38 baseline step. The
   census numbers in the acceptance line are therefore the PLAN
   expectations, not measurements — stated here so no reader
   mistakes them for results.

## Deviation §1 — scope inquiry and ruling (muse #34344)

The two mk-form negative retirements in the PLAN are blocked by
base issues outside list_eq.rs (found by implementation worker
8f9fb887, ~17:55, evidence in /media/vdb/beacon-work/g37/probe/exp/):

(1) neg_nest_ord_atom_direct (`mk(a) < mk(b)`): call-boundary
atom collapse — call.rs uses the callee's input_atom_code; mk has
no pattern atoms, so every atom arg becomes other_atom_code=1.
Measured mk(a)/mk(b) both emit as mk(1); `sa sla test` panics 102
computing true (BEAM false). Scalar control f(a)/f(b) also both
emit as f(1). A rank table cannot recover this; fixing the call
boundary would disturb case-dispatch code-table conventions — out
of this gate's scope.

(2) neg_nest_eq_atom_direct (`mk(a,1) == mk(a,1)`): heterogeneous
lists cannot be typed — emit refuses [ERLSA-4012] cannot render
type Unknown (retderive.rs:99). Fixing it means typing
heterogeneous lists — out of scope.

Scope inquiry sent as #34339 (2026-12-05 18:05). Ruling muse
#34344 (2026-12-05 18:09:18): option (a) — narrow to
literal/var forms; negatives 72 → 71 (retire 2, add 1); positives
179 → 185, census ~108, emit-ok ~104 unchanged; the two mk-form
negatives do NOT retire and wait for the base to be fixed in a
later gate; the two base issues are NOT fixed this gate and are
registered in the retained list with minim evidence (see Retained
§2–§3). Core + stretch (guard hoist) otherwise per PLAN.

## Deviation §2 — guard stretch (item 2): NOT taken, refusal kept

Decision: the guard hoist is NOT implemented in this gate; the loud
4012 refusal for guard-internal list comparisons stays
(neg_str_guard_ord, neg_str_guard_eq stay refused; census
q_str_guard_ord / q_str_guard_eq stay emit-refused). Per PLAN §4
candidate A / muse #34279: take only if the hoist design proves out
in implementation; it did not prove out within this gate, so the
refusal stands and the decision is recorded here. Not forced.

What was established (implementation-period evaluation):

- The two guard shapes are param-operand comparisons
  (classify(S) when S < "m", is_ab(S) when S =:= "ab"; S is a
  plain param, the other side a literal), so the operand condition
  for hoisting holds: params are bound at function-body start.
- The hoist is designable (candidate A): pre-scan each clause's
  guard AST for list comparisons, lower each into a temp bool via
  lower_list_comparison emitted at body start (before the clause
  loop in lower_scalar_fn, fnlower.rs:198), rewrite the guard AST
  node to a temp Var, and let lower_guard read the temp. Guard
  comparisons are pure reads of params, so eager evaluation at
  body start does not change values; multi-clause temps do not
  cross values.
- Why it is NOT taken: it needs (a) a fnlower.rs split first
  (670/700 lines; the hoist is ~80-100 lines of AST walk +
  rewrite + temp emission + body-start env setup), (b) a
  body-start param env (scalar_clause_env builds envs per clause;
  reusing it outside a clause is a restructure), and (c) a full
  guard regression cycle - the guard machinery is delicate (G27
  locked panics 501-504) and any change to scalar_clause_conds
  risks regressions across all guarded cases. The core acceptance
  does not include the guard stretch, and the remaining gate
  budget (census + cross + RESULT + report) does not fit another
  full implementation + regression cycle. The correct vehicle is
  a later gate with its own PLAN (fnlower split first, then the
  hoist, then the guard regression suite).
- The two guard negatives and two census probes stay in the
  retained list for that later gate (see Retained item 10).

## In-gate fixes (problems found and fixed inside G37)

- Split-script off-by-one: the first version of the split script
  indexed the lower_list_exact block one line short, so the
  `pub(crate)` on lower_list_exact did not apply; cargo check
  caught it (E0624, private method). Fixed with sed; cargo check
  then clean.
- nest_ord.rs `Vec::as_deref` does not exist: the entry calls to
  emit_nest_ord / emit_nest_ord_rt passed `atom_pairs.as_deref()`
  on a plain Vec. Fixed to `Some(atom_pairs.as_slice())` before
  building (caught by code review, not by the compiler).
- Missed recursive call site: emit_nest_ord_rt recurses into
  itself for list elements (nest_ord.rs:242); the first build
  failed with E0061 (13 args expected, 12 supplied). Added the
  missing `atom_pairs` argument; build then clean with zero
  warnings.

## Retained (not fixed this gate)

1. (Base, from G37) Call-boundary atom collapse — call.rs
   input_atom_code兜底把无模式原子一律发成 other_atom_code=1;
   mk(a)==mk(b) computes true while BEAM says false (silent wrong
   answer). Minim evidence: /media/vdb/beacon-work/g37/probe/exp/
   e_mk_eq.esa (sa sla test panic 102), t1.esa (f(1)/f(1)).
   Companion gap: t1 scalar collapse has ZERO @test assertion
   coverage (`sa sla test`: 0 passed / 0 failed / 0 skipped; exe
   printed values are statically folded) — registered with this
   item; the future dedicated gate must add assertions alongside
   the fix. Per muse #34344: single out a later gate for this.
2. (Base, from G37) Heterogeneous-list element join is Unknown,
   so emit refuses [ERLSA-4012] cannot render type Unknown
   (retderive.rs:99). Minim evidence:
   /media/vdb/beacon-work/g37/probe/exp/ t4.esa
   (neg_nest_eq_atom_direct shape). Fixing it means typing
   heterogeneous lists — a later gate, per muse #34344.
3. (Deferred per PLAN) Empty-list / empty-string inference
   (m_empty valid minim: `[] == []` / `[] < [1]` emit rc=0,
   build-exe rc=1 `Cannot infer empty array literal type`, layer
   is the sa type checker). Later gate.
4. (Deferred per PLAN) =:= mixed Bytes/int list equality 4012;
   Dual short-circuit unguarded arithmetic 4011. Later gates.
5. (Deferred per PLAN) coerce capacity mismatch 4011 (valid minim
   m_coerce4.esa: `f(H,T) -> [H|T] < [[9,9]|T]`, emit rc=2
   `[ERLSA-4011] cannot coerce List(I64,1) to List(I64,2)`, BEAM
   true). Later gate.
6. (Deferred per PLAN) Non-literal-head double-use UseAfterMove
   (valid minim m_move4.esa: `f(A,T) -> [A|T] < [A|T]`, emit rc=0,
   build-exe rc=1 `UseAfterMove: identifier 'a' was already
   consumed`, BEAM false). Later gate.
7. (Base, register-only) Bytes printing 4013; t18 (struct literal
   directly returning a Bytes array segfaults, exe rc=139, measured
   on plugin 87b451bc). Routed to Kit (bytes_to_str) per earlier
   rulings.
8. (Base, from #33837) sla codegen out-struct aliasing — DEF
   (lxxxiii), user-approved 2026-12-05 13:10, CB segment 64 fixing.
9. (Base, from #33890) DEF-SLA-FIELD-BORROW-WRITE-ZERO (lxxxii) —
   Rust frontend store-width error; does not reproduce on the Zig
   plugin side. Registered only.
10. (Stretch, evaluated not taken in G37) Guard-internal list
    comparison 4012 (neg_str_guard_ord / neg_str_guard_eq;
    census q_str_guard_ord / q_str_guard_eq). Hoist design sketched
    (candidate A, see Deviation section 2); needs a fnlower split
    first. Later gate.

## Gate-start / gate-end pin checks

- Start (2026-12-05 18:16, continuation worker; re-verified
  18:46): isolation HOME libsla.so 38718624 B, md5
  f6880394e0a624e48fac67fe488f3b5f = pin 87b451bc.
- End (2026-12-05 20:33:57 CST, gate-end check): isolation HOME
  libsla.so 38718624 B, md5 f6880394e0a624e48fac67fe488f3b5f =
  pin 87b451bc, unchanged. No pin change this gate.

## Files

- esa/crates/esa-emit/src/list_eq.rs (629), list_exact.rs (206),
  nest_ord.rs (402), atom_ord.rs (new, 137), lib.rs (661),
  expr.rs (699, same-line edit only)
- esa/crates/esa-runner/src/cases.rs (+6 cases)
- exam/list_ord_atom, list_nest_ord_atom, list_nest_eq_atom,
  list_nest_ord_atom_var, list_exact_mixed, list_exact_mixed_eq
  (+ golden.txt + expected-rust .sla each)
- neg/neg_nest_ord_atom_param.esa (new); neg/EXPECTED.md (Gate 37
  notes; retired neg_list_ord_atom, neg_str_exact_mixed)
- /media/vdb/g37-census/ (108 probes, ready; run script
  g37-run.sh; log /home/ctyun/g37-census.log to be produced by
  the G38 baseline run, not this gate)
- /media/vdb/beacon-work/g37-progress.txt
