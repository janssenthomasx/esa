# RESULT — Gate 49

- Gate: G49 — empty list literal `[]` three shapes + boolean
  pattern dispatch collapse, closed per muse #40810 approval.
- Assignment: muse #40810 (2026-12-08 10:46:31 CST, ts
  1796697991, box-verified verbatim): "G49 PLAN 批准，三簇全取
  照做。C 簇是静默错编译，优先级最高，先做 C 再 A 后 B 也行，
  你自定序。验收按你报的预期逐项对：正例 230/233、负例
  65/65、普查 136、build-exe 136/136、MISMATCH 0、横评 9/9、
  bench54 54；q_dual 两枚与 a_temp/dual 两 ret 不取已记。
  RESULT 落盘后报我核账。"
- PLAN: `/media/vdb/erlsa/PLAN-gate49.md`, 316 lines, 0 TBD,
  md5 `528cac0edb0360015b103ef87c537aa4`, commit `e7cc99b`.
  Filed #40806, approved #40810. Scope self-defined per muse
  #40770 ("G49 你拟个计划发我批，范围你先定").
- Stratification (PLAN §2, probes in `/tmp/g49-plan-check/`):
  three clusters, all taken. A: empty list literal `[]` as a
  comparison operand in F64/Atom/I64-element context hits the
  sa type check (`Cannot infer empty array literal type`);
  repeat forms `[0.0; 0]` / `[0; 0]` verified by hand-edited
  .sla controls (F4' `74feb416`, F7-rep `e7061f6d`). B: maps:get
  on an empty-string value renders the fetched value as `[]`
  (G48 §6 "map 值路径发不出 []" read-only conclusion
  overturned by F5/P3). C: boolean function-clause and case
  patterns both guard `== 1`, so the false clause is never
  reachable and a false call falls through to panic(500) —
  a silent miscompile, not a loud refusal. Root cause:
  layout.rs pattern_atoms excludes true/false from the
  input-atom table, guards fall back to other_atom_code (1),
  while call sites encode booleans with the global code
  (true=1, false=2).
- Implementation commit: `f596d4d` (23 files, +481/−4).
- RESULT commit: (this file; backfill follows after the
  completion report is sent, per the G48 precedent).
- Completion report: filed after this commit; the backfill
  commit records its sent id.
- Verdict: **PASS** (self-review per user order 2026-12-01
  11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---:|
| Positives | 224/227 → 230/233 | **230/233** (only a_temp + dual_float_ret + dual_atom_ret, excluded by name, all at build-exe) | `/home/ctyun/g49-exam-full.log`, md5 `2e1e9797a435a646621a4c2063f1ec83`, 319 lines, 30,002 B, EXAM_DONE rc=1 2026-12-08 12:02:27 CST (rc=1 is the three named exclusions) |
| Negatives | 65/65 | **65/65** | same log, NEG_DONE rc=0 12:02:29 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| Census probes | 133 → 136 | **136** | `/home/ctyun/g49-census.log`, md5 `91f9450356ef949252c3cd63fca4b6bd`, 819 lines, 30,342 B, done 2026-12-08 12:21:35 CST |
| Census emit-ok | 133 → 136 | **136** | same log: `EMIT rc=0` × 136 |
| Census build-exe | 133/133 → 136/136 | **136/136** | same log: `BUILD-EXE rc=0` × 136; build_fail `[]` |
| Census exe_ok | 131 → 134 | **134** | same log; exe_fail only q_dual_arith_atom (EXE rc=117) and q_dual_orelse (EXE rc=119), both expected per PLAN |
| Census MISMATCH | 0 | **0** | same log, re-checked by `/tmp/g49-impl-check/g49-analyze.py` (box run, fresh logs): `probes=136 emit_ok=136 buildexe_ok=136 exe_ok=134 mismatch=0` |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g49-cross.log`, md5 `0341c21edcb1bc6a5f8d2537b30cfdf0`, 66 lines, 2,951 B, done 2026-12-08 12:22:38 CST, `STDOUT byte-identical` × 9 |
| Bench48 (extra) | 48 | **48**: emit 48/48, buildexe 47/48 (a_temp skip), exe 47/48, BEAM 48/48; stdout same 45, diff 2 (c_bits, kill_boom — pre-existing, §3.3) | `/home/ctyun/g49-bench48.log`, md5 `bf6dcb22d082098fc34928ced34d84da`, 82 lines, 5,155 B, done 2026-12-08 12:26:20 CST |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g49-bench.log`, md5 `a21d7c056316df7f5573786ea3559a9a`, 55 lines, 4,640 B, "CROSS DONE 2026-12-08 12:31:48 CST"; `cross/results.tsv`, md5 `a27ec6105698fcbf81da1ee6742fb4f3`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42/G43/G44/G45/G46/G47/G48; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** (release + debug) | `/home/ctyun/g49-cargo-build.log`, md5 `4584c0379ba8ac2dd6be8632285791c3`, rc=0, binary 15,688,672 B; `/home/ctyun/g49-cargo-build-debug.log`, md5 `01adeca0d3af65a8f82a7f1bef7e9d05`, rc=0 |
| File sizes | ≤ 700 | **all ≤ 700** (max 699: maps.rs; lib.rs and list_eq.rs 700, untouched) | `wc -l` at gate end, §2 |
| Pin | unchanged | **unchanged** | 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, gate start (10:54) → end (12:31) |
| G24/G25 | no flip | **no flip** | §2, every G24/G25 case checked line by line |

Cluster-level acceptance (PLAN §3.1), all verified before
the full run in the single-probe pre-check
(`/home/ctyun/g49-probe-check.log`, md5
`5f2d2e6e11f12047c18126c4ccb3f9d3`, 85 lines, 10:58–11:00
CST, 10 probes full-chain green, EXE==BEAM every one) and
again in the R2 acceptance run:

- A: f64_empty, atom_empty, i64_empty — emit rc=0,
  sa-test rc=0, build-exe rc=0, exe rc=0, exe true/true ==
  BEAM. The emitted .sla carries the repeat form at every
  empty-literal site and no bare `let tN = [];` (see §2).
- B: map_get_empty — emit rc=0, sa-test rc=0, build-exe
  rc=0, exe rc=0, exe `#{a => []}`/true == BEAM. The P3
  shape (print the fetched value only) builds clean
  (build-exe rc=0, was rc=1).
- C: bool_disp, case_bool — emit rc=0, sa-test rc=0,
  build-exe rc=0, exe rc=0, exe 1/2 == BEAM. The .sla
  guards are `p0 == 1` / `p0 == 2` (function clauses) and
  `x == 1` / `x == 2` (case), not both `== 1`.

New census probes (R2 log):

- q_f64_empty: BEAM true/true, EMIT rc=0, SLA-TEST rc=0,
  BUILD-EXE rc=0 (3211 ms), EXE rc=0 true/true.
- q_map_get_empty: BEAM `#{a => []}`/true, EMIT rc=0,
  SLA-TEST rc=0, BUILD-EXE rc=0 (10247 ms), EXE rc=0
  `#{a => []}`/true.
- q_bool_disp: BEAM 1/2, EMIT rc=0, SLA-TEST rc=0,
  BUILD-EXE rc=0 (3130 ms), EXE rc=0 1/2.

## 2. What was implemented (commit f596d4d)

Order taken per muse #40810: C first (silent miscompile,
highest priority), then A, then B. Four fix points, one
registration block, six new cases + six baselines.

### C1. scalarpat.rs — function-clause Atom patterns

- `scalar_clause_conds`, Node::Atom arm (was :520): the
  guard code came from `input_atom_code_pub(info, a)`,
  which falls back to other_atom_code (1) for true/false
  because layout.rs pattern_atoms never puts them in the
  input table — so `g(true)` and `g(false)` both guarded
  `p0 == 1`.
- Fix (:519–532): a boolean pattern atom takes
  `atom_code_global(a)` (true=1, false=2, the same code
  the call site encodes); non-boolean atoms keep the input
  code. The list-head Atom arm (:566) already used the
  global code and is untouched. layout.rs table
  construction is untouched (PLAN tripwire 3: re-laying
  the table would renumber every input code).

### C2. case.rs — case-clause Atom patterns

- `case_clause`, general Node::Atom arm (was :205–210):
  an I64 scrutinee already took the global code (G14 C2);
  an Atom scrutinee took the input code — so `case X of
  true -> 1; false -> 2` guarded `x == 1` / `x == 1`.
- Fix (:205–216): a boolean pattern atom takes the global
  code for any scrutinee type; the Bool-typed scrutinee
  arm above it (true → `x`, false → `(!x)`) is untouched,
  as is the tuple-tag arm (:296, tags are ok/error-style
  atoms, never booleans). Non-boolean atoms keep the input
  code.

### A. listlit.rs — empty list literals

- `lower_list` (was :140): with empty items, `et` is
  resolved from `want` (F64/Atom/I64, default I64) but
  the array was still emitted as `[]`, which the sa
  checker cannot type; list_eq.rs then materialized it
  verbatim as `let tN = [];`.
- Fix (:140–153): empty items emit the repeat form for
  the resolved element type — F64 → `[0.0; 0]`, Bytes →
  `[0u8; 0]`, Bool → `[false; 0]`, anything else (Atom,
  I64) → `[0; 0]`. Non-empty literals are unchanged; the
  D2 padding step still fills `parts` first when a size is
  wanted, so a wanted-size empty list still pads to
  `[0, 0, ...]` as before.
- Observed (not a deviation, §4): in the F4' shape the
  resolved `et` is I64 — `want` is not propagated into
  clause-return or comparison-RHS positions — so the
  emitted form is `[0; 0]`, not `[0.0; 0]`. The rule is
  applied to the actual `et`; the hand-edited `[0.0; 0]`
  control passes identically, and the full chain is green
  with EXE==BEAM either way.

### B. maps.rs — maps:get empty-string values

- `render_static_value`, char-list arm (was :411): an
  empty `Value::List` is vacuously a char list, so its
  parts list is empty and the arm emitted `[]` as
  `Code::Pair("[]", "0")`; maps_ops.rs lower_maps_get
  (:349) routes scalar get-results through this arm, so
  the fetched empty string became an untypable `let tN
  = [];` at the use site.
- Fix (:411, one line, zero net lines — maps.rs stays
  699): empty items emit `[0; 0]` (the G48 Q4-i64
  verified form; this arm's type is Ty::List(I64, n)).
  Non-empty char lists are unchanged.

### Cases and baselines

- Six new exam cases, all Rust baselines, registered in
  esa-runner/src/cases.rs (G49 loop, 12 lines — the
  one-name-per-line form would need 19 lines and bust
  the PLAN §4 budget of 692; the push block is identical
  to the G47 di_ret form, only the name list is
  compacted, §4):
  f64_empty, atom_empty, i64_empty (A), map_get_empty
  (B), bool_disp, case_bool (C). Each has {<name>.esa,
  golden.txt} under exam/<name>/; goldens are the BEAM
  outputs verified in the PLAN probes (true/true × 3,
  `#{a => []}`/true, 1/2 × 2). None prints a bare float
  (PLAN §1.3 / tripwire 5: floats are only consumed by
  ==).
- Six new baselines esa/expected-rust/<name>.sla, each
  generated by the new binary from the exam run and
  copied from exam/<name>/gen/main.sla after a full
  read-through review (§3.1): f64_empty `93aa8b55…`,
  atom_empty `5b302410…`, i64_empty `5d3462e5…`,
  map_get_empty `65523989…`, bool_disp `caecc0dd…`,
  case_bool `3c7f869c…` (md5s match gen/main.sla).
- Full `.sla` diff vs the G48 baseline
  (`/tmp/g48-impl-check/sla-baseline/`, 133 files): only
  `q_str_empty.sla` differs — 6 sites `[]` → `[0; 0]`
  (t1/t2/t7/t14/t15/t20). That is the G48 expr.rs fix's
  footprint landing in the R1-era baseline snapshot: the
  only `[]` in q_str_empty.esa is inside a comment, so
  all 6 sites are empty-string literals fixed by G48, not
  by this gate. No other probe's emission changed, so no
  other probe's verdict could move; the 3 new probes add
  3 new .sla files.
- Three new census probes in /media/vdb/g37-census/:
  q_f64_empty.esa (F4' shape), q_map_get_empty.esa (F5
  shape), q_bool_disp.esa (F6 shape). Census is not a
  git repo; the probes live there as files, as in prior
  gates.

### File sizes at gate end (all ≤ 700)

| scalarpat.rs | 604 (+10) | case.rs | 584 (+5) |
| listlit.rs | 189 (+12) | maps.rs | 699 (±0) |
| cases.rs | 691 (+12) | lib.rs (untouched) | **700** |
| list_eq.rs (untouched) | **700** | expr.rs (untouched) | 631 |
| lit.rs (untouched) | 119 | layout.rs (untouched) | 511 |

### G24/G25 no-flip check (PLAN §3 condition)

Every G24/G25 case checked line by line against
`/home/ctyun/g49-exam-full.log`:

- G24 positives PASS: dual_cmp, dual_helper. G24
  negatives REFUSED with expected codes: neg_dual_cmp
  4012, neg_dual_fa_unguarded 4011, neg_dual_int_arg
  4011.
- G25 positives PASS: dual_ret, dual_ret_helper,
  guard_isbinary, guard_isbinary_helper,
  guard_isbinary_mixed, guard_isnumber, keys_len,
  values_len, tri_helper, tri_param. G25 negatives
  REFUSED with expected codes: neg_bl_int_arg 4011,
  neg_rt_byteskey_print 4013.
- G44 Tri case still PASS: list_tri_dual_arg.
- No G24/G25 old-form verdict flipped, and no verdict
  was changed by hand: the full exam run (230 PASS) and
  the full negative run (65/65) are the evidence.

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 R1 held at the exam gate: baselines not yet filed (sequencing slip)

- R1 (runner 4132938, 11:03:15–11:28:13): builds rc=0
  zero warnings; exam 224 PASS, neg 65/65; the gate
  held with 9 FAILs — the 6 new cases failed only with
  "cannot read Rust expected output .../expected-rust/
  <name>.sla: No such file or directory", plus the 3
  named exclusions. Cause: the accept script was launched
  before the baselines were filed — the exam generates
  gen/main.sla first and the baseline must exist before
  the run. No code was wrong; the fix was procedural.
- Recovery (11:29): each gen/main.sla was read through
  in full and verified (no bare `[]`, repeat forms at
  the right sites, C guards 1/2) and then copied to
  esa/expected-rust/<name>.sla with md5 agreement; R2
  (runner 26398, 11:29:49–12:31:48) confirmed every PLAN
  number. R1 is recorded here, not hidden; its logs were
  overwritten by R2 in place (exam/census/cross/bench
  logs share fixed paths), so R1's surviving evidence is
  the progress file
  (`/tmp/g49-impl-check/progress.txt`: exam PASS 224 /
  FAIL 9 with the six missing-baseline lines, NEG_DONE
  rc=0, G49_ACCEPT_HOLD).

### 3.2 g49-analyze.py FileNotFoundError (harmless, known)

- The accept script runs the analyzer after the census,
  before the cross step; `/home/ctyun/g49-cross.log` did
  not exist yet, so the analyzer crashed with
  FileNotFoundError. The runner continued (cross ran
  normally, 9/9). The analyzer was re-run after
  G49_ACCEPT_DONE against all fresh logs
  (G49_ANALYSIS_OK, §1 numbers). Same ordering shape as
  G48 R1 §3.2.

### 3.3 bench48 stdout diffs c_bits + kill_boom: not a regression

- Same 2 diffs as G47/G48 (investigated in G47 §3.3,
  unrelated to this gate); bench48 numbers are identical
  to G48 (47/48 exe, stdout same 45).

## 4. Deviations from PLAN (recorded honestly)

- Order: PLAN §5 listed A, B, C; muse #40810 ordered C
  first ("C 簇是静默错编译，优先级最高，先做 C 再 A 后
  B"). The implementation followed muse's order (C → A
  → B). No scope change.
- cases.rs registration: the PLAN §4 budget (≤692) assumed
  a 13-line loop; the one-name-per-line form needs 19
  lines (698). The loop was compacted to 12 lines (name
  list two-per-line, 691 total) — formatting only, same
  push block as the G47 di_ret form, still under the 700
  hard cap and inside the PLAN budget. No tripwire fired:
  no file needed splitting (maps.rs stayed 699 with zero
  net lines), lib.rs/list_eq.rs untouched, no
  join_types / Ty change, layout.rs untouched.
- F4' emits `[0; 0]` rather than the hand-edited
  control's `[0.0; 0]` (§2 A): the resolved `et` in those
  positions is I64 because `want` is not propagated into
  clause returns or comparison right-hand sides. The
  PLAN rule ("repeat form for the element type") is
  applied to the actual `et`; both forms pass the full
  chain with EXE==BEAM. Recorded as an observation, not
  a rule deviation.
- Two acceptance runs (R1/R2) were needed, mirroring the
  G47/G48 precedent; R1 is archived in the progress file,
  not hidden (§3.1).
- No tripwire fired: no G24/G25 flip, no new MISMATCH,
  no file over budget, no layout.rs change needed, no
  bare-float print in any new case, every cluster-level
  acceptance met.

## 5. Process notes

- First implementation worker (c6e2a353) was stopped by
  an execution timeout after verifying gate-head 2/3
  (HEAD e7cc99b, RESULT-gate48.md md5 a38db7a3… 261
  lines); the pin md5 was unverified, zero code changes,
  nothing committed, no completion report. Continuation
  worker (0a6f3301) verified the pin first (f6880394…
  unchanged), implemented C → A → B, ran the cluster
  pre-check, registered cases, and ran R1/R2.
- One read-only poll command was interrupted by a runtime
  restart (session proc_91aa0cb2c130); it was a
  sleep+status check with no side effects, and the state
  was re-verified by a fresh check afterwards (fingerprint
  re-keyscanned in-command, exam at 44 PASS / only
  a_temp FAIL at that point).
- Slot discipline: the R1 runner started immediately
  (slot free, load1 3.18); the R2 runner waited for the
  slot (load1 5.89 at 11:37:49). No parallel heavy work,
  no process killed. Machine load stayed elevated all
  morning (5/15-minute load above 8 cores, memory ~11 G,
  swap near full); no threshold was crossed (memory never
  below 3 G, 15-minute load never above 24, no new OOM),
  so no intervention and no extra report beyond the
  patrol follow-ups.
- Receipt #40812 (patrol) was already sent for the
  approval; no duplicate receipt was sent for this
  continuation.

## 6. Registered remainders (not taken, for later gates)

- q_dual_arith_atom (EXE 117 PANIC 501) / q_dual_orelse
  (EXE 119 PANIC 503): not taken per PLAN and muse
  #40810 (sa runtime semantics); freshly re-verified
  unchanged in the R2 census.
- a_temp, dual_float_ret, dual_atom_ret: wait on the Kit
  side (@sa_fmt_f64_shortest plugin defect; HANDOVER
  filed with G48, muse registered and queued after SEC).
- lit.rs sla_literal F64/Atom empty-list arms (static
  value path, no live probe in this gate's shapes):
  still registered, not taken.
- maps_ops.rs:90 empty map `vals: []` (#{}, G14 C9
  zero-capacity MapOut form): not taken, no probe.
- Tri atom @test, hetero F64 bit: scope unchanged, still
  registered.
- lib.rs and list_eq.rs sit at the 700 cap — split
  before the next change to either. cases.rs now sits at
  691 (9 lines of headroom); the G46/G47 precedent moves
  blocks to cases_late.rs when the cap binds.

## 7. Evidence index

- PLAN-gate49.md: 316 lines, md5
  `528cac0edb0360015b103ef87c537aa4`, commit `e7cc99b`.
- Implementation commit `f596d4d` (case.rs +7/−1,
  listlit.rs +14/−1, maps.rs +1/−1, scalarpat.rs +12/−1,
  cases.rs +12; 6 baselines + 12 exam files; 23 files,
  +481/−4).
- Exam log `/home/ctyun/g49-exam-full.log`: md5
  `2e1e9797a435a646621a4c2063f1ec83`, 319 lines, 30,002 B.
- Census log `/home/ctyun/g49-census.log`: md5
  `91f9450356ef949252c3cd63fca4b6bd`, 819 lines, 30,342 B.
- Cross log `/home/ctyun/g49-cross.log`: md5
  `0341c21edcb1bc6a5f8d2537b30cfdf0`, 66 lines, 2,951 B.
- Bench48 log `/home/ctyun/g49-bench48.log`: md5
  `bf6dcb22d082098fc34928ced34d84da`, 82 lines, 5,155 B.
- Bench log `/home/ctyun/g49-bench.log`: md5
  `a21d7c056316df7f5573786ea3559a9a`, 55 lines, 4,640 B.
- `bench/results.tsv`: md5
  `256cb06a1e5407c30cc31f4d79c93715`, 49 lines.
  `cross/results.tsv`: md5
  `a27ec6105698fcbf81da1ee6742fb4f3`, 55 lines.
- Cluster pre-check `/home/ctyun/g49-probe-check.log`:
  md5 `5f2d2e6e11f12047c18126c4ccb3f9d3`, 85 lines.
- Pin 87b451bc: md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B,
  verified at gate start (10:54) and gate end (12:31).
- Acceptance runners: R1 PID 4132938 (11:03:15–11:28:13
  CST, held at exam gate); R2 PID 26398
  (11:29:49–12:31:48 CST, G49_ACCEPT_DONE); progress
  `/tmp/g49-impl-check/progress.txt`.
