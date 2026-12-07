# RESULT — Gate 44

- Gate: G44 — var-var guard strings (4012) + nested param ordering
  (4012) + Tri dual-arg (4011), implemented via the A route
  (param kind re-typing + Tri expression).
- Assignment: muse #37645 (2026-12-07 05:37:20 CST): G43 accepted;
  draft G44 PLAN from the G43 remainder list, PLAN first, then
  implement after approval.
- Approval: muse #37683 (2026-12-07 06:03:56 CST, box-verified
  verbatim): PLAN cf9d4d9 / 261 lines / md5 36b8cfd3 checked; A+B+C
  all taken; cases.rs split first, list_eq.rs capped, C layout
  check as the first implementation step, A K1 stop rule.
- Tripwire stops and re-vote: implementation stopped twice on the
  PLAN tripwires — #37707 (C layout check, 06:24: isfa/istr flag
  semantics differ, int cannot enter a kind-B parameter) and
  #37733 (B route infeasible under muse #37718 condition 2, Ty has
  no Tri variant, join table has nowhere to put a three-way
  result). Re-vote ruling muse #37743 (2026-12-07 06:41:24 CST,
  box-verified verbatim): C cluster via A (param kind re-typing /
  add Tri expression); Jev A 1.0, 氢 A 0.78, same direction, no
  Opus escalation. Conditions: (1) full exam + census + cross +
  bench per PLAN, MISMATCH 0 hard line, any G24/G25 old-form flip
  stops and reports, no silent re-reading; (2) the other four
  silent-fail join pairs are only registered in RESULT, not
  repaired this gate; (3) A/B proceed in-gate, targets unchanged
  (217/65/129/128–129).
- PLAN: `/media/vdb/erlsa/PLAN-gate44.md`, 261 lines, 0 TBD,
  md5 `36b8cfd327e910c84a3087e18cb56f03`, commit `cf9d4d9`.
  Filed #37680, approved #37683.
- Start ack: #37689. Re-vote ack: #37745.
- Implementation commit: `38ff3ee` (33 files, +1072/−115).
- RESULT commit: (filled after the RESULT commit).
- Verdict: **PASS** (self-review per user order 2026-12-01 11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---|
| Positives | 213 → 217 | **217/218** (only a_temp) | `/home/ctyun/g44-exam-full.log`, md5 `f77ebeebb422d6e6242899e040b7771e`, 294 lines, EXAM_DONE rc=1 2026-12-07 09:20:25 CST (rc=1 is a_temp only) |
| Negatives | 68 → 65 | **65/65** | same log, NEG_DONE rc=0 09:20:27 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| Census probes | 125 → 129 | **129** | `/home/ctyun/g44-census.log`, md5 `20d262986117dbe5de3f2e2c354cac33`, 776 lines, done 09:43:51 CST |
| Census emit-ok | 125 → 129 | **129** | same log: `EMIT rc=0` × 129 |
| Census build-exe | 128/129 | **128/129** | same log: `BUILD-EXE rc=0` × 128; only q_str_empty fails (known base gap, §6) |
| Census MISMATCH | 0 | **0** | same log, re-checked by `/tmp/g44-impl-check/g44-analyze.py` (box run): `probes=129 emit_ok=129 buildexe_ok=128 exe_ok=126 mismatch=0`; every probe with BEAM rc=0 and EXE rc=0 has byte-identical output; the single case-insensitive grep hit for "MISMATCH" is the word "TypeMismatch" inside the q_str_empty build-exe error line, as in G43 |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g44-cross.log`, md5 `8a391d45f783e48ba321ad6b10c02afc`, 66 lines, done 09:44:58 CST, `STDOUT byte-identical` × 9 |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g44-bench.log`, md5 `b6642c8adcc3e427bfe8a42019baefea`, 55 lines, "CROSS DONE 2026-12-07 10:20:41 CST"; `cross/results.tsv`, md5 `2c9a3cecfb2b72f3d6b2d74ffde251b0`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42/G43; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** | release build `/home/ctyun/g44-cargo-build.log`, md5 `8cb873be507e83bc5076965347461873`, rc=0, 0 warnings, 08:44:41 CST, binary 15,671,920 B; debug build `/home/ctyun/g44-cargo-build-debug.log`, md5 `d44c195c0c58692e56d47cfc0ea9f794`, rc=0, 0 warnings, 08:45:22 CST |
| Files ≤ 700 lines | all ≤ 700 | **all ≤ 700** | §2 table; list_eq.rs 700 at the cap (untouched), maps.rs 699 (untouched) |
| Plugin pin 87b451bc | unchanged | **unchanged** | md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, sha256 `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`, verified gate start (07:50) and gate end (10:26) |

Four new positives, all Baseline::Rust, all four-way verified
(emit + sa test + build-exe + exe vs BEAM golden):

- list_guard_varvar_eq — guard `=:=` var-vs-var: yes/no/no
  (golden md5 `885fa418…`, expected-rust `3f40372f…`)
- list_guard_varvar_ord — guard `<` var-vs-var: lt/gt/eq/gt
  (golden md5 `7a2b7371…`, expected-rust `0d105ef6…`)
- list_nest_ord_atom_param — `[[A]] < [[b]]` nested param:
  true/false/false/false (golden md5 `9426b7c5…`,
  expected-rust `f79f0bad…`)
- list_tri_dual_arg — Tri forwards Dual (float/atom) + int:
  2/3/1 (golden md5 `8aeb1f8f…`, expected-rust `f54fb9a2…`)

Four new census probes, all MATCH (BEAM rc=0 == EXE rc=0,
byte-identical output): q_guard_varvar_eq (yes/no/no),
q_guard_varvar_ord (lt/gt/eq/gt), q_nest_ord_atom_param
(true/false/false/false), q_tri_dual_arg (2/3/1).

Three negatives retired (entries removed from `neg/EXPECTED.md`,
`.esa` files deleted; the prose note for neg_tri_dual_arg remains
at EXPECTED.md:416): neg_str_guard_varvar (4012),
neg_nest_ord_atom_param (4012), neg_tri_dual_arg (4011).

## 2. What was implemented (commit 38ff3ee)

### A. Var-var guard strings (K1 verified before coding)

- `guard_str.rs` 149 → 246: `try_guard_str` gains a `tr: &mut
  Translator` parameter; the (None, None) arm now synthesizes a
  `__erlsa_guard_str_ord_N` helper when both sides are runtime
  char lists (`Code::Pair` + `Ty::List(I64)`, both whole-list
  parameters per `is_direct_param`: array a plain identifier,
  length exactly `{arr}_len` — a tail view or materialised temp
  keeps the G30 refusal). The helper emits a three-way
  lexicographic compare (-1/0/1, Erlang list order: element-wise,
  shorter prefix smaller); the call site compares it against 0
  per operator (`==`/`=:=` → `== 0`, `/=`/`=/=` → `!= 0`,
  `<`/`=<`/`>`/`>=` → `< 0`/`<= 0`/`> 0`/`>= 0`). Any other shape
  still returns None and the caller keeps the G30 refusal.
- `lib.rs` 675 → 684: `Translator` gains `guard_str_helpers:
  Vec<String>` + `guard_str_helper_n: usize` (one helper per
  var-vs-var guard site, numbered globally).
- `print.rs` 408 → 420: `lower()` emits the collected helpers
  after every lowering step that can register one, so no helper
  is ever referenced before it is emitted.
- `fnlower.rs` 677 → 678: the guard call site passes `self` to
  `try_guard_str`.
- K1 (PLAN §6) verified before implementation: `k1-probe.sla`
  md5 `eaac0f3a…`, sa test rc=0, build-exe rc=0, exe all correct
  — the helper route (one helper per guard site, defined after
  its caller) compiles and runs.

### B. Nested param ordering

- `atom_ord.rs` 297 → 284: `atom_ord_pairs` fallback lifted
  from call-result-only to ANY side failing only for missing
  statik — a bare parameter, a cons-built value, or a
  constructed temp with a var element (the B cluster `[[A]] <
  [[b]]`). The G40 call-result restriction (`is_call_result_list`)
  is removed; the ≤8 whole-module atom universe bound still
  applies, and a side that HAS statik but cannot be collected
  still refuses. The G37 literal/var boundary (muse #34344 (a))
  is lifted for runtime atoms only. neg_nest_ord_atom_param
  retires; neg_nest_ord_cons_mixed is unaffected.

### C. Tri dual-arg (A route, muse #37743)

- `ty.rs` 149 → 154: new `Ty::Tri` variant — a three-form
  parameter (int | float | atom) joined from a Dual plus an int
  call site; a Tri travels as the (istr_, i, f) triple, the same
  three slots as a Dual.
- `val.rs` 354 → 361: `is_tri` gains a third arm — a pure-trace
  Tri parameter (`param_types == Ty::Tri`, no guard marks
  involved), alongside the G25 three-form guard set and the
  is_number-guard-on-trace-Dual arm.
- `eval_call.rs` 352 → 365: new trace arm — a (Dual, I64) or
  (I64, Dual) call-site pair joins to `Ty::Tri` (mirror of the
  G24 Dual arm; the return arm is untouched — Tri is a parameter
  form only this gate, and a Tri already covers all three forms
  so it sticks once formed).
- `scalarpat.rs` 576 → 594: an unguarded clause's pure-trace Tri
  parameter dummy-binds to its istr_ flag with type Tri
  (condition `param_types == Tri` only); any other unguarded dual
  keeps the unbound behaviour.
- `argpush.rs` 171 → 219: `push_dual_triple` gains a Tri→Tri
  as-is arm (istr_ flag + dual int/float slots; a non-flag code
  refuses 4011 "tri value has no flag form") and a Dual(kind
  B)→Tri arm (constant false flag — a Dual holds only float/atom,
  never int, so istr_ "is int" is always false; int/float slots
  travel unchanged; only an isfa_ flag qualifies, otherwise 4011
  "cannot pass unguarded dual value"). Any other Dual form still
  refuses 4011. The fnlower flag reads already support istr_;
  no change was needed there.
- `cases.rs` 698 → 664 split FIRST (budget rule): the G42+G43
  blocks moved verbatim to new `cases_late.rs` (46 lines,
  documented "G44+ stays in cases.rs"), `mod cases_late;` in
  `main.rs` 440 → 441; then the G44 block (4 cases) was
  registered → 682.
- `neg/EXPECTED.md` −3 entries (the three retirements above).

### File sizes at gate end (all ≤ 700)

| File | Lines | File | Lines |
|---|---|---|---|
| ty.rs | 154 | val.rs | 361 |
| eval_call.rs | 365 | argpush.rs | 219 |
| atom_ord.rs | 284 | fnlower.rs | 678 |
| guard_str.rs | 246 | lib.rs | 684 |
| print.rs | 420 | scalarpat.rs | 594 |
| cases.rs | 682 | cases_late.rs (new) | 46 |
| main.rs | 441 | list_eq.rs (untouched) | 700 |
| maps.rs (untouched) | 699 | print_render.rs (untouched) | 306 |
| hetero_ord.rs (untouched) | 239 | call.rs (untouched) | 660 |

### G24/G25 no-flip check (muse #37743 condition 1)

Every surviving G24/G25 case passes or refuses exactly as before;
the only exam FAIL is a_temp. Case names taken from the G24/G25
implementation commits (2f30f3f, 663ef23) and checked line by line
against `/home/ctyun/g44-exam-full.log`:

- G24 positives PASS: dual_cmp, dual_helper. G24 negatives
  REFUSED with expected codes: neg_dual_cmp 4012,
  neg_dual_fa_unguarded 4011, neg_dual_int_arg 4011.
- G25 positives PASS: dual_ret, dual_ret_helper, guard_isbinary,
  guard_isbinary_helper, guard_isbinary_mixed, guard_isnumber,
  keys_len, values_len, tri_helper, tri_param. G25 negatives
  REFUSED with expected codes: neg_bl_int_arg 4011,
  neg_rt_byteskey_print 4013.
- Not a flip: neg_dual_return, neg_dual_ret_order,
  neg_dual_ret_unguarded, neg_guard_isnumber are no longer in
  `neg/EXPECTED.md` (retired in later gates, before G44);
  neg_tri_dual_arg was retired by this gate by design — its `h`
  now forwards Dual→Tri and returns 2/3/1 (list_tri_dual_arg).
- No G24/G25 old-form verdict flipped, and no判读 was changed
  by hand: the full exam run (217 PASS) and the full negative
  run (65/65) are the evidence.

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 Registration was missed by the implementation worker

The implementation worker finished the code but never registered
the four new cases: `cases.rs` held only the split, no G44
block, so the new cases were not in the exam list. The
continuation worker completed it (08:27, `g44-register.py`
rc=0): G44 block added (4 cases, Baseline::Rust), three
negatives retired, four `expected-rust/*.sla` baselines created
from `gen/main.sla` (md5-identical). No code was touched after
the acceptance runs began; the first full exam run after
registration passed 217/218 with only a_temp failing.

### 3.2 First verify run: log 0 bytes (SIGPIPE, not a failure)

The first `g44-verify.sh` run (waiter pid 2677838) produced a
0-byte log: the SSH session carrying the waiter had dropped, so
`tee`'s stdout died first and the file never landed — the same
SIGPIPE cause as the build waiter's rc=141 (§3.3). PASS/FAIL
was not established by that run and was not trusted. Re-run via
waiter pid 2783191, 08:20:46: **G44_VERIFY pass=4 fail=0** (all
four new cases end-to-end: emit → sa test → build-exe → exe vs
golden). The verify outcome is recorded in
`/tmp/g44-impl-check/progress.txt`; the exam log's four PASS
lines are the authoritative evidence.

### 3.3 Build waiter rc=141 was a SIGPIPE artifact

The build waiter exited rc=141, but the build itself succeeded:
cargo finished 07:58:07 ("Finished release [optimized] target(s)
in 3m 12s", 0 warnings) and the release binary was updated
(15,671,920 B vs the G43 15,654,976 B). rc=141 is SIGPIPE: the
waiter's SSH session had dropped, `tee` died, and cargo writing
to the closed pipe was killed. The binary, not the exit code,
is the evidence — and the acceptance runner rebuilt release
(08:44:41, rc=0, 0 warnings) and debug (08:45:22, rc=0, 0
warnings) before the full runs.

## 4. Deviations from PLAN (recorded honestly)

4.1 Bench runner corrected mid-gate. The acceptance runner
first ran `bench/bench.sh` (48 programs) — that is NOT the
bench-54 target. The bench-54 target is `cross/cross-bench.sh`
(54 x_* programs, writes `cross/results.tsv`, prints "CROSS
DONE"), the same runner G42/G43 used. `cross-bench.sh` was
re-run fresh on the G44 binary (waiter pid 3183046, slot free
10:15:02, CROSS DONE 10:20:41) and its numbers are the ones in
§1. The 48-program run is kept as extra evidence only:
`bench/results.tsv`, md5 `aaaa52cdd5d27e5276c3fb2d6a920b69`,
48 rows: emit 48/48, buildexe 47 (only a_temp rc=1), exe 47,
beam 48/48, stdout 45 same / 2 diffs — c_bits (G4 binary
normalisation: exe prints payload bytes, BEAM prints
`<<"hello">>`) and kill_boom (G7-C documented deviation:
BEAM prints `should-not-print` on timing, sim prints
`killed: 1` per ruling A). Neither affects the gate.
4.2 Exam harness: debug esa-check + release esa (G43
convention); cross-bench uses debug esa per its own script.
The release binary was not relinked at 08:44:41 (cargo found
nothing to rebuild — the registration edits touch only
esa-runner, not the esa CLI crate), so its mtime stays 07:58
with the same size 15,671,920 B; the code state is identical.
4.3 No scope or target deviation: A+B+C all taken as approved
(C via the A-route re-vote #37743); every target met exactly,
none missed, none over. The two tripwire stops (§3 preamble)
were PLAN §6 working as designed, not deviations.

## 5. Process notes

- Heavy slot (#28844): every heavy step waited for the slot
  and never intervened — build waiter 07:28:53–07:54:55 (slot
  free 07:54:55, heavy=0 load1=1.35), accept runner
  08:34:32–08:44:33 (slot free 08:44:33, heavy=0 load1=0.91),
  cross-bench waiter 09:55:01–10:15:02 (slot free 10:15:02,
  heavy=0 load1=4.87).
- Listener: `beacon-relay-listen.service` active throughout;
  MainPID 2041253 since 03:45:34 (selfheal new 600 s rule) —
  no restart this gate. No restart was requested for board
  timeouts (muse #36181 ruling stands).
- One runtime restart (~09:29) interrupted a read-only
  acceptance watch loop; the run was re-checked from the box
  logs and monitoring resumed; the runner on the box was
  unaffected. Two SSH proxy resets (~09:05–09:07) — retried,
  recovered.
- Disk at gate end: root `/` 23G free, `/media/vdb` 119G free
  (both above the 8G user line). Load at gate end 2.93/4.57/6.11;
  memory available 10998M. No OOM, no #27041 trip this gate.
- No large-memory shapes were run on 25027 (user order
  2026-12-06 10:40, muse #35889); all G44 work is small-shape.
- Progress log: `/tmp/g44-impl-check/progress.txt` (box).

## 6. Registered remainders (not taken, for later gates)

- Condition-3 join pairs (muse #37718 condition 3, #37743
  condition 2 — registered only, NOT repaired this gate):
  (I64,Atom)/(Atom,I64), (F64,Dual)/(Dual,F64),
  (Atom,Dual)/(Dual,Atom). Same silent-fail shape as
  (Dual,I64)/(I64,Dual), which this gate DID repair via the
  trace arm (§2 C). Repairing these needs the same
  kind-mechanism work; not this gate.
- Hetero F64 bit: muse #36655 ruled not-taken, keep registered
  — HeteroList with F64 needs mixed-width runtime
  representation, a semantic extension not a defect fix; current
  loud 4011 refusal is correct; revisit when the user unblocks
  new features.
- q_str_empty base build-exe gap: `Cannot infer empty array
  literal type` (sa type checker); the only census build-exe
  failure, unchanged from G41/G42/G43 (muse #36610: registered,
  not a gate item).
- a_temp: known base defect (`UnknownRegister
  @sa_fmt_f64_shortest`), excluded from gate caliber
  (muse #26301).
- Dual-crash class, unchanged from G41: q_dual_arith_atom EXE
  rc=117 PANIC 501 and q_dual_orelse EXE rc=119 PANIC 503, both
  with BEAM badarith — same prefix output on both sides, no
  MISMATCH. G44 values are byte-identical to the G43 census log.
- File-size warnings for the next gate: list_eq.rs 700 (at the
  cap), maps.rs 699, cases.rs 682, lib.rs 684, fnlower.rs 678 —
  any of these must be split before touching.

## 7. Evidence index

- PLAN: PLAN-gate44.md, 261 lines, md5 `36b8cfd3…`, commit
  cf9d4d9. Filed #37680, approved #37683.
- Tripwire stops: #37707 (C layout), #37733 (B route
  infeasible); re-vote ruling #37743 (C via A).
- Implementation: commit 38ff3ee, 33 files, +1072/−115.
- Verify (4/4): `G44_VERIFY pass=4 fail=0`, 08:20:46,
  recorded in `/tmp/g44-impl-check/progress.txt`; the four
  PASS lines are in the exam log.
- Authoritative exam: `/home/ctyun/g44-exam-full.log`, md5
  `f77ebeebb422d6e6242899e040b7771e`, 294 lines, EXAM_DONE rc=1
  09:20:25, NEG_DONE rc=0 09:20:27.
- Census: `/home/ctyun/g44-census.log`, md5
  `20d262986117dbe5de3f2e2c354cac33`, 776 lines, done 09:43:51;
  analysis `/tmp/g44-impl-check/g44-analyze.py` (box run):
  probes=129 emit_ok=129 buildexe_ok=128 exe_ok=126 mismatch=0.
- Cross: `/home/ctyun/g44-cross.log`, md5
  `8a391d45f783e48ba321ad6b10c02afc`, 66 lines, done 09:44:58.
- Bench: `/home/ctyun/g44-bench.log`, md5
  `b6642c8adcc3e427bfe8a42019baefea`, 55 lines, CROSS DONE
  10:20:41; `cross/results.tsv`, md5
  `2c9a3cecfb2b72f3d6b2d74ffde251b0`, 55 lines. Extra:
  `bench/results.tsv` (48-program run), md5
  `aaaa52cdd5d27e5276c3fb2d6a920b69`.
- Cargo: release `/home/ctyun/g44-cargo-build.log`, md5
  `8cb873be507e83bc5076965347461873`, rc=0, 0 warnings;
  debug `/home/ctyun/g44-cargo-build-debug.log`, md5
  `d44c195c0c58692e56d47cfc0ea9f794`, rc=0, 0 warnings.
- Pin: 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`,
  38,718,624 B, sha256 `308624bc…ed3f1`, unchanged gate start → end.
