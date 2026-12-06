# RESULT-gate40.md — G40: coerce capacity 4011, non-literal head double-use, mk-param ordering

Scope per muse #35889 (2026-12-06 10:44:38 CST): G39 remainder item 4,
all three pieces — (1) coerce capacity mismatch 4011, (2) non-literal
head double-use UseAfterMove, (3) variable-forwarded mk parameter as
ordering 4012. PLAN `/media/vdb/erlsa/PLAN-gate40.md` (179 lines, md5
`fc533beddbfd5b6cfa61694ec24ba63e`, commit e192826). G40 ran
pre-authorized ("directly open, no need to wait"); the PLAN filing went
out as #35911 and the implementation started immediately after.

## Verdict (self-review)

**PASS.**
The implementation is complete and exam-verified (198/199, only a_temp,
the known base defect); the census ran 116/116 with emit-ok 112 and
MISMATCH 0; the cross sample ran 9/9 byte-identical and the full bench
ran 54 programs with only the 4 expected esa refusals and stdout
50/50 byte-identical. One in-gate correction was needed (the universe
fallback first admitted a G37-pinned refusal; see In-gate fix §2) —
the first full exam caught it, the fix landed, and the second full exam
passed clean. No code change is pending.

## Numbers

| Check | Result | Evidence |
|---|---|---|
| Positives | **198/199** (only a_temp FAILs) | `/home/ctyun/g40-exam-full2.log` md5 `79fe3151a790cb2447d7d41b4dd08cac`, 277 lines, EXAM_DONE rc=0 2026-12-06 12:59:43 CST, `ALL CHECKS PASS` |
| Negatives | **69/69** REFUSED with expected codes | same log, `ALL 69 NEGATIVE CASES REFUSED WITH EXPECTED CODES` |
| Census | **116/116, emit-ok 112, MISMATCH 0** | `/home/ctyun/g40-census.log` md5 `3da253b0c34c4871d7432384d45efa49`, 686 lines, run 2026-12-06 13:08:18–13:23:23 CST; 4 emit refusals all expected (4011 ×1, 4012 ×3); the single build-exe gap is q_str_empty (known empty-array type inference, same as G39); the single non-zero EXE is q_dual_arith_atom rc=117 + PANIC 501 (BEAM itself crashes badarith on it, same as G39) |
| Cross bench | **9/9 byte-identical** (sample) + full bench 54 programs, 4 expected refusals, stdout 50/50 identical | sample `/home/ctyun/g40-cross.log` md5 `4bbeb09c8ff067c41a5375711a0693a6`, 66 lines, done 13:27:37 CST; full bench `/home/ctyun/g40-cross-bench.stdout` md5 `c10ac3a12e3092de9b53158256b197f8`, CROSS DONE 13:36:14 CST; `cross/results.tsv` 55 lines (header + 54); emit 50×rc=0 + 4×rc=2 (x_map_value_type, x_mb_g3, x_pid_print, x_link_client); buildexe/exe/beam/erlc no other non-zero; exe.out vs beam.out 50/50 byte-identical |
| cargo build | rc=0, **0 warnings** (release + debug) | release `/home/ctyun/g40-cargo-build.log` md5 `a333795906f4f1f252a7bdfdfe4b74a4` (no-op 0.13 s; full build 38.75 s, 0 warnings); debug `/home/ctyun/g40-cargo-build-debug.log` md5 `01adeca0d3af65a8f82a7f1bef7e9d05` (no-op 0.05 s; full build 9.81 s, 0 warnings). rustfmt not installed (rc=127); cargo build is the authority |
| Files ≤ 700 lines | **all pass** (max 700) | re-checked 2026-12-06 13:36, no file over 700 in `esa-emit/src`; call.rs 699, print.rs 700, maps.rs 699 all untouched |

Positives went 195 → 198 (PLAN said 195 → 198 for 3 cases). Negatives
69 → 69. Census probes 113 → 116 (3 new G40 probes, all run: emit-ok,
BUILD-EXE rc=0, EXE matches BEAM).

## What was implemented

6 source files + 2 re-baselined expected outputs, +753/−445
(`git diff --stat` vs e192826; the two `.sla` baselines account for
454 of the changed lines, mostly temp renumbering). Plus 3 new
expected-rust baselines (untracked until the implementation commit).

- `esa-emit/src/coerce.rs` 243 → 319 (+77/−1): new `coerce_w` (item 1).
  The static `coerce` runs first; on exactly the non-literal List→List
  failure it emits a runtime copy loop — a zero-filled array of the
  target capacity `nb`, a while-copy of the runtime length's elements,
  each coerced by the scalar arms; the result is `Pair(new_arr, len)`
  with statik preserved. Pre-checks before emitting anything: a
  per-element probe coerce and `zero_code(eb)`. Nested-list elements
  still refuse 4011, as do element types with no zero literal and
  Str-coded lists. In-bounds because `join_types` takes the max List
  capacity. The head-coercion site in cons.rs now calls `coerce_w`.
  Verified: m_coerce4 emit rc=0, build-exe rc=0, exe prints `true` =
  BEAM.
- `esa-emit/src/cons.rs` 329 → 379 (+51/−1): item 2, in
  `lower_runtime_cons`. After the `out` allocation and before the head
  write loop, each non-literal list head (`Ty::List|HeteroList`,
  `Code::Pair`, `strip_array_literal` returns None) is cloned into a
  fresh temp array (`zero_array(&hv.ty)`, while-copy `len` elements via
  indexed reads — a copy, like the tail loop; the original is never
  moved). Literal heads (fresh value per write) and scalar heads
  (Copy) need no clone. Clone preserves ty/statik/shape. Verified:
  m_move4 emit rc=0, build-exe rc=0 (was rc=1 UseAfterMove), exe
  prints `false` = BEAM. Evidence: `t1[0] = a` moves the whole
  variable `a`, while indexed tail reads (`t[t2]`) do not move.
- `esa-emit/src/atom_ord.rs` 163 → 297 (+142/−8): item 3, the universe
  fallback inside `atom_ord_pairs` (now `&mut self`). The static path
  runs first (unchanged when statik succeeds); the fallback applies
  only when a failing side's statik is `None` **and** its type can
  contain atoms **and** the side is a function-call return (see
  In-gate fix §2 for why the third condition exists). Fallback set =
  the whole-module atom universe from `module_atom_universe` (sweep of
  `self.module.funcs` clauses — args, guard, body — for `Node::Atom`,
  skipping true/false, sorted+deduped, cap 8; >8 refuses 4012 as
  today). Codes resolve via `atom_code_global` **only**
  (assign-on-demand; global codes are injective, so no degenerate
  (c,c) pair from mixing per-function atoms-table codes with global
  codes; memoisation makes f's pair-chain agree with the code main
  later passes). A superset of pairs is sound because
  `list_elem_ord`'s Atom arm only fires a pair's code-equality
  conditions for atoms actually present, and equal codes leave `ord`
  unchanged. Verified: v_arg emit rc=0, build-exe rc=0, exe prints
  `true` = BEAM. Side effect: the flat atom-list path
  (`lower_list_ord`, list_eq.rs:213) shares `atom_ord_pairs`, so flat
  mk/call-result atom orderings are admitted too by the same
  mechanism.
- `esa-emit/src/list_eq.rs` 673 → 674 (+4/−3) and
  `esa-emit/src/nest_ord.rs` 403 → 406 (+5/−2): stale comments updated
  to reflect G40 (no behavior change).
- `esa-runner/src/cases.rs` 617 → 637 (+20/−0): the 3 new exam cases
  (G40 block, `Baseline::Rust`).
- `esa/expected-rust/list_nest_ord_cons_param.sla` (115+/103−) and
  `list_nest_ord_cons_var.sla` (339+/327−): re-baselined. Both are
  int-element orderings, so the atom fallback never touches them; the
  diff is the item-2 clone insertion + temp renumbering only. Each new
  `.sla` was verified by hand before the baseline was overwritten:
  build-exe rc=0, exe == golden (cons_param false/true/true/false;
  cons_var false/false/true). The old baselines are in
  `/tmp/g40-impl-check/*.old.sla` for rollback.
- New baselines: `esa/expected-rust/list_coerce_var_len.sla` (210
  lines), `list_move_head_reuse.sla` (204), `list_ord_mk_param.sla`
  (96).

New exam cases (each prints both directions, BEAM goldens verified,
`.sla` reviewed and copied to `esa/expected-rust/`):

- `list_coerce_var_len`: `f(H,T) -> [H|T] < [[9,9]|T]`,
  `g(H,T) -> [[9,9]|T] < [H|T]` (g gives the false direction without
  changing H's traced capacity); main `f([1],[[0,0]])` /
  `g([1],[[0,0]])`; golden `true/false`.
- `list_move_head_reuse`: `f(A,T) -> [A|T] < [A|T]`,
  `h(A,T) -> [A|T] < [[9]|T]` (h gives the true direction); main
  `f([1],[[2]])` / `h([1],[[2]])`; golden `false/true`.
- `list_ord_mk_param`: `mk(A) -> [[A]]`, `f(X) -> mk(X) < mk(b)`; main
  `f(a)` / `f(c)`; golden `true/false`; universe {a,b,c} → 3 pairs
  (2,1),(2,3),(1,3).

Second-direction design: swapped-operand helper functions, so no call
site changes any parameter's traced capacity (a second call site with a
different capacity would change the trace join and could eliminate the
coercion).

New census probes (BEAM goldens verified, all BEAM==EXE):

- `q_coerce_var_rt` (variable-bound H, BEAM `true`).
- `q_move_head_rt` (variable-bound A, BEAM `false`).
- `q_ord_mk_param_rt` (`Y = a`, `f(Y)` / `f(c)`, BEAM `true/false`).

## Deviation §1 — PLAN G1 premise does not hold (no call.rs change, no split)

PLAN §4's G1 premise is wrong: f's VEnv cannot supply X's statik.
`scalar_clause_env` (scalarpat.rs) binds **every** parameter with
statik `None` (dual/BL/plain/list-pattern paths all
`Val::new(..., None)`); f is lowered once, generically; main is
lowered last (print.rs: non-main fns first, `lower_main` last);
`TraceEntry` holds only `args: Vec<Ty>` (types, no values). So no
caller-env statik exists to thread into `lower_local_call`'s `ev`. A
`global_atoms`-universe fallback was also rejected (incomplete at f's
lowering time, since main is not yet lowered — silent wrong answer).
The module-sweep universe is independent of lowering order.
Consequence: **no call.rs change, no call.rs split needed, no file
splits anywhere.** call.rs stays 699, print.rs 700, maps.rs 699 —
all untouched this gate. The 700-line cap therefore needs no split
action this gate, but call.rs (699) and print.rs (700) remain at the
cap for the next gate that touches them.

## In-gate fix §2 — universe fallback narrowed to call results

The first full exam (log `/home/ctyun/g40-exam-full.log`, md5
`a82c4e80bef38d4d0239499a50306268`, 281 lines, 196 PASS) failed 3 cases
beyond a_temp: `list_nest_ord_cons_param` and
`list_nest_ord_cons_var` (`.sla` diff only — see the re-baseline
above) and `neg_nest_ord_atom_param` (translated successfully,
expected refusal ERLSA-4012).

Root cause for the negative case: the universe fallback as first
written was provenance-blind. It admitted `[[A]] < [[b]]` (a param
directly inside a list literal), which G37 deliberately refuses and
which the negative case pins (muse #34344 (a)). The PLAN takes only
the variable-forwarded **mk** form (`mk(X) < mk(b)`), not a param in
a literal. Fix: the fallback now applies only when the failing side
is a function-call return — `Code::Pair("{tmp}.vals", "{tmp}.n")`,
the "list" out-scheme (call.rs:431), via the new
`is_call_result_list` helper in atom_ord.rs. A literal array, a bare
parameter, or a cons-built value keeps refusing 4012. Bindings clone
the Val, so a call result forwarded through a variable keeps this
code and stays admitted. The only other `Code::Pair` with a
`.vals`/`.n` shape is `maps:to_list` (maps_rt.rs:196), whose element
type is a Struct pair — it cannot reach the Atom arm, so it cannot
admit anything through this fallback. Verified after the fix:
neg case rc=2 4012 again; v_arg rc=0; list_ord_mk_param rc=0; the two
positive cases re-emit byte-identical to the first exam's output
(the narrowing did not touch them — int orderings). The second full
exam then passed clean (see Numbers).

Known inefficiency (correct, not fixed): a head needing both clone
and coerce pays two copy loops (clone, then coerce-copy).

## Incident §3 — SSH drops during the full exam (exam survived)

The first full exam's SSH session dropped twice (~11:50 and ~11:55,
"Connection closed by remote host", exit 255 — the proxy egress
reset pattern). The exam process itself survived on the box both
times (PID 2613219 kept running; the log kept growing). The second
exam was launched detached (nohup + disown) and completed without
further drops. No OOM in dmesg during the gate (last 10:28:54, the
known global OOM #3).

## Incident §4 — heavy-slot contention with the asm line (seg83b)

The asm compile-speed line (seg83b, user TOP priority) ran
back-to-back zig builds through the middle of the gate (12:18–12:38,
load 8–13.7). The full exam #2 and the census were held until the
slot freed; the exam was launched at 12:39 when the slot was free,
the census at 13:08 when it was free again. Two light incremental
cargo rebuilds (release 38.75 s, debug 9.81 s) and two no-op cargo
verifications (0.13 s / 0.05 s) ran while a zig build held the slot;
all were sub-minute recompiles, load stayed low, no interference
observed. No intervention, no violation reported — the wait was the
correct response.

## Retained (not fixed this gate)

- Hetero-vs-uniform ordering refuses 4012 (PLAN scope; registered).
- Hetero cons whose head/tail per-position join produces F64 refuses
  via coerce 4011 (loud; PLAN cases use [Atom,I64] only, where coerce
  is the identity).
- A param directly in a list literal (`[[A]] < [[b]]`) still refuses
  4012 (G37 boundary, muse #34344 (a); pinned by
  neg_nest_ord_atom_param). The G40 fallback admits only
  function-call returns. Return-atom values and input-code callees
  (callee with pattern atoms) remain out of scope — the pairs
  mechanism assumes one (global) code per atom, same assumption as
  G37's statik path.
- Nested-list elements in a coerce still refuse 4011; element types
  with no zero literal and Str-coded lists still refuse 4011.
- t1 / Bytes / t18: registered, not taken.
- Pre-existing: `call.rs` is at 699/700 lines — split before the next
  touch. `print.rs` 700, `maps.rs` 699 (unchanged this gate).
- a_temp stays excluded (known base defect UnknownRegister
  @sa_fmt_f64_shortest).
- The empty-list literal type inference (q_str_empty build-exe
  TypeMismatch) and the q_dual_arith_atom exe panic (BEAM crashes
  too) are retained base limitations, identical in G39 and G40.

## Gate-start / gate-end pin checks

- Gate-start (2026-12-06 10:44, PLAN filing): plugin 87b451bc, md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, mtime
  2026-12-04 14:54 — matches the G39 gate-end value.
- Gate-end (2026-12-06 13:36, after the full bench): same md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, mtime
  2026-12-04 14:54, sha256
  `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`.
  **Pin unchanged.** The sa binary
  (`/media/vdb/r3base-008e66ff/zig-out/bin/sa`, 113,926,392 B) was not
  touched this gate.

## Files

- Implementation commit: c909908 (11 files: 6 source + 2 re-baselined
  .sla + 3 new .sla baselines; +753/−445 vs e192826).
- This RESULT: (this commit — hash recorded in the follow-up
  "G40 RESULT: fill in commit hashes" commit).
- `PLAN-gate40.md`: 179 lines, md5
  `fc533beddbfd5b6cfa61694ec24ba63e`, commit e192826.
- Exam/census/cross logs: `/home/ctyun/g40-exam-full.log` (exam #1,
  superseded), `/home/ctyun/g40-exam-full2.log` (exam #2, authoritative),
  `/home/ctyun/g40-census.log`, `/home/ctyun/g40-cross.log`,
  `/home/ctyun/g40-cross-bench.stdout`, `cross/results.tsv` (55 lines),
  `/home/ctyun/g40-cargo-build.log`,
  `/home/ctyun/g40-cargo-build-debug.log`.
- Progress notes + build logs: `/tmp/g40-impl-check/` (progress.txt,
  build2–build5.log, build-debug.log, exam3.log, minim .esa/.erl/.beam
  in `/tmp/g40-plan-check/`).
- Census script: `/media/vdb/g37-census/g40-run.sh`; cross-sample
  script: `/tmp/g40-impl-check/g40-cross.sh`.

## Open items

- Next gate: not yet assigned by muse; do not invent one. The G40
  scope is closed.
- call.rs (699) and print.rs (700) are at the cap — the next gate
  that touches either must split it first (zero behavior change,
  verify before/after).
- The double-copy inefficiency (clone + coerce-copy on one head) is
  a known inefficiency for a future gate, not a correctness issue.
