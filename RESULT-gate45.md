# RESULT — Gate 45

- Gate: G45 — (F64,Dual)/(Atom,Dual) Dual forwarding arms
  (argpush kind-B + return builder), closed per muse #38262
  ruling (b); (I64,Atom) Pair 1 deferred whole to G46; Dual
  direct-print registered separately.
- Assignment: muse #38073 (2026-12-07 10:35:41 CST): G44
  accepted; draft G45 PLAN from the G44 condition-3 remainder
  (three same-shape join pairs), PLAN first, then implement
  after approval. (Dual,I64) already fixed in G44, not counted
  again.
- Approval: muse #38116 (2026-12-07 11:06:23 CST, box-verified
  verbatim): PLAN 9bb6c97 / 284 lines / md5 15ee7ff3 checked;
  divergence point ruled per stratification — (F64,Dual)/
  (Atom,Dual) join itself correct, fix the forwarding + return
  arms, don't touch trace, don't re-type G24 Dual semantics;
  (I64,Atom) per trace arm to Tri; expected numbers per PLAN
  (223/65/132/131–132); cases.rs split first; any G24/G25 flip
  stops and reports; approval = implement.
- Tripwire stop and ruling (b): implementation stopped per
  PLAN §6 tripwires 1+2 — #38255 (12:17, worker 0e3a7293):
  forwarding arms verified (6 minim emit rc=0, two positives
  PASS, G24/G25 9/9 no flips) but Pair 1 blocked at two
  mechanisms (lib.rs param_types hardcodes Dual, so a Tri
  argument is refused for two-guard Tri params; ret side has
  no (I64,Atom) trace arm) and the return side blocked at
  direct Dual print (print.rs has no Dual path). Ruling muse
  #38262 (2026-12-07 12:23:53 CST, box-verified verbatim):
  take (b) with three refinements — (1) close the gate on the
  verified forwarding arms, self-review as usual, positives at
  the actual count, don't pad to 223; (2) Pair 1's two
  mechanisms are one family of Tri-pair completion, deferred
  whole to G46 scope, PLAN before starting G46; (3) Dual
  direct print is a standalone print.rs mechanism gap,
  registered separately; dual_float_ret/dual_atom_ret must NOT
  be changed to == consumption, hang by name under the
  print-mechanism entry, explicitly excluded from G45 counts
  with a note, same standing as a_temp.
- PLAN: `/media/vdb/erlsa/PLAN-gate45.md`, 284 lines, 0 TBD,
  md5 `15ee7ff3782cfd30979ebbd1c8578016`, commit `9bb6c97`.
  Filed #38112, approved #38116.
- Start ack: #38087 (PLAN). Approval ack: #38194 (11:47 patrol
  round retry). Ruling ack: #38333 (13:02:39 CST, patrol retry,
  combined with a status reply).
- Implementation commit: `4397b3d` (20 files, +520/−7).
- RESULT commit: `RESULT_COMMIT`.
- Verdict: **PASS** (self-review per user order 2026-12-01 11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---|
| Positives | 217 → 223 | **219/222** (only a_temp + dual_float_ret + dual_atom_ret, excluded by name) | `/home/ctyun/g45-exam-full.log`, md5 `a83fcb6e3a5644e7a70f84b3149a3fc3`, 300 lines, EXAM_DONE rc=1 2026-12-07 13:52:54 CST (rc=1 is the three named exclusions) |
| Negatives | 65 → 65 | **65/65** | same log, NEG_DONE rc=0 13:52:56 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| Census probes | 129 → 132 | **131** (q_int_atom deferred to G46) | `/home/ctyun/g45-census.log`, md5 `dbe07c111bd012a87729cf58bb972afa`, 788 lines, done 14:10:32 CST |
| Census emit-ok | 129 → 132 | **131** | same log: `EMIT rc=0` × 131 |
| Census build-exe | 131/132 | **130/131** | same log: `BUILD-EXE rc=0` × 130; only q_str_empty fails (known base gap, §6) |
| Census MISMATCH | 0 | **0** | same log, re-checked by `/tmp/g45-impl-check/g45-analyze.py` (box run): `probes=131 emit_ok=131 buildexe_ok=130 exe_ok=128 mismatch=0`; every probe with BEAM rc=0 and EXE rc=0 has byte-identical output |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g45-cross.log`, md5 `d6984468390d2617c75ccad3d35c0092`, 66 lines, done 14:11:33 CST, `STDOUT byte-identical` × 9 |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g45-bench.log`, md5 `1e0d119056a8c79c446605ae143097eb`, 55 lines, "CROSS DONE 2026-12-07 14:21:54 CST"; `cross/results.tsv`, md5 `17d9e7d6e8c3ae468be105f9b72fd33a`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42/G43/G44; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** | release build `/home/ctyun/g45-cargo-build.log`, md5 `0bbd3b06d713a7577f1cba18e83a855a`, rc=0, 0 warnings, 12:54:06 CST, binary 15,671,944 B; debug build `/home/ctyun/g45-cargo-build-debug.log`, md5 `6f97184d1128cf8357529acdc5ec03f5`, rc=0, 0 warnings, 12:54:14 CST |
| Files ≤ 700 lines | all ≤ 700 | **all ≤ 700** | §2 table; list_eq.rs 700 at the cap (untouched), maps.rs 699 (untouched) |
| Plugin pin 87b451bc | unchanged | **unchanged** | md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, sha256 `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`, verified gate start (12:41) and gate end (14:22) |

Two new positives, both Baseline::Rust, both four-way verified
(emit + sa test + build-exe + exe vs BEAM golden):

- dual_float_fwd — (F64,Dual) Dual forwards to a kind-B
  parameter, both orders: 1/2/1/2/1/1 (golden md5 `6a9a40e7…`,
  expected-rust `a8606d63…`)
- dual_atom_fwd — (Atom,Dual) Dual forwards to a kind-B
  parameter, both orders: 1/2/2/2/1/2 (golden md5 `dfed9b3f…`,
  expected-rust `f9480ab2…`)

Two new cases registered but EXCLUDED from the gate count by
name (ruling (b) point 3, same standing as a_temp):

- dual_float_ret — (F64,Dual) return side, plain pass-through
  `k(X) -> X`, direct print: golden 1.5/foo/2.5 (golden md5
  `27509c3e…`, expected-rust `821b66c7…`). Fails `sa sla test`
  rc=1: Type Check Error, checkExpr failed at node tag
  binary_expr — main prints the Dual struct directly and
  print.rs has no Dual path. NOT changed to == consumption
  (that would silently change the case's meaning).
- dual_atom_ret — same shape, golden 1.5/foo/bar (golden md5
  `e93b7d2c…`, expected-rust `9253a8ac…`). Same `sa sla test`
  rc=1 Type Check Error.

Two new census probes, both MATCH (BEAM rc=0 == EXE rc=0,
byte-identical output): q_float_dual (1/2/1), q_atom_dual
(1/2/2).

No negatives retired.

## 2. What was implemented (commit 4397b3d)

### A. Dual forwarding arms (argpush kind-B + return builder)

- `argpush.rs` 219 → 241: `push_dual_triple` gains a kind-B
  Dual forwarding arm — a pure-trace Dual value forwards to a
  kind-B parameter as-is: the isfa_ flag travels unchanged with
  the dual int/float slots; only an isfa_ flag qualifies, any
  other Dual form keeps the 4011 "cannot pass unguarded dual
  value". The value IS a kind-B triple (flag isfa_, int/float
  slots), so no re-typing is needed and trace is untouched.
- `stmt.rs` 632 → 656: `build_dual_return_struct` gains a
  `Ty::Dual` arm — a pure-trace Dual value returns as the
  out-struct triple as-is (isfa_ flag + dual int/float slots);
  only an isfa_ flag qualifies, otherwise 4011 "cannot return
  Dual as dual value". The arm emits the correct KOut struct;
  what fails downstream is only the direct print of that struct
  (§6, print gap) — the return machinery itself is done.
- `cases.rs` 682 → 688 split FIRST (budget rule): the G44
  block (4 cases) moved verbatim to `cases_late.rs` (46 → 65
  lines, documented "Moved here from cases.rs in G45
  (700-line cap)"), then the G45 block (4 cases, Baseline::Rust)
  was registered with the ruling-(b) comment (Pair 1 deferred,
  ret cases excluded by name, same standing as a_temp).
- `esa/expected-rust/` gains 4 baselines, each md5-identical
  to its `gen/main.sla` (G44 precedent): dual_float_fwd
  `a8606d63…`, dual_float_ret `821b66c7…`, dual_atom_fwd
  `f9480ab2…`, dual_atom_ret `9253a8ac…`. (§3.1: these were
  missing at the first exam run and held the gate.)

### File sizes at gate end (all ≤ 700)

| File | Lines | File | Lines |
|---|---|---|---|
| ty.rs (untouched) | 154 | val.rs (untouched) | 361 |
| eval_call.rs (unchanged) | 365 | argpush.rs | 241 |
| stmt.rs | 656 | cases.rs | 688 |
| cases_late.rs | 65 | list_eq.rs (untouched) | 700 |
| maps.rs (untouched) | 699 | print.rs (untouched) | 420 |

### G24/G25 no-flip check (muse #38116 condition, #38262 point 1)

Every surviving G24/G25 case passes or refuses exactly as
before; the only exam FAILs are the three named exclusions.
Case names taken from the G24/G25 implementation commits and
checked line by line against `/home/ctyun/g45-exam-full.log`:

- G24 positives PASS: dual_cmp, dual_helper. G24 negatives
  REFUSED with expected codes: neg_dual_cmp 4012,
  neg_dual_fa_unguarded 4011, neg_dual_int_arg 4011.
- G25 positives PASS: dual_ret, dual_ret_helper,
  guard_isbinary, guard_isbinary_helper, guard_isbinary_mixed,
  guard_isnumber, keys_len, values_len, tri_helper, tri_param.
  G25 negatives REFUSED with expected codes: neg_bl_int_arg
  4011, neg_rt_byteskey_print 4013.
- G44 Tri case still PASS: list_tri_dual_arg.
- No G24/G25 old-form verdict flipped, and no判读 was changed
  by hand: the full exam run (219 PASS) and the full negative
  run (65/65) are the evidence.

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 expected-rust baselines were missing (exam gate hold)

The implementation worker finished the code and registered
the four new cases but never created the
`esa/expected-rust/*.sla` reference baselines
(`g45-verify.sh` does not use them; only `esa-check exam`
does). The first full exam run (EXAM_DONE rc=1 13:22:31)
reported PASS 217 FAIL 5 — the four new cases all failed
with "cannot read Rust expected output ... No such file or
directory". The accept runner held at the exam gate (exit 4);
census/cross/bench were not run. The closing worker
regenerated `gen/main.sla` with the new binary
(`g45-verify4.sh`: pass=2 fail=2, the two ret TEST_FAILs
being the registered print gap), confirmed the fresh .sla
md5s identical to the 12:13 versions (the trace-arm revert
did not affect these emits), copied each to
`esa/expected-rust/<name>.sla` (md5 verified identical), and
re-launched the accept runner. The second full exam run
passed 219/222 with only the three named exclusions. No code
was touched after the acceptance runs began.

### 3.2 First build attempt failed rc=101 (wrong directory)

The implementation worker's first build attempt failed
rc=101: its build script cd-ed to `/media/vdb/erlsa` (no
Cargo.toml there); the workspace root is
`/media/vdb/erlsa/esa`. Fixed to `cd esa` and rebuilt:
release 12:54:06 rc=0, 0 warnings. The old G44 binary was
untouched until the successful build.

## 4. Deviations from PLAN (recorded honestly)

4.1 Pair 1 deferred whole to G46 (ruling (b) point 2). The
(I64,Atom) trace arm was implemented and verified to fire
(Tri formed; the m_ia_ret error names Tri), then reverted:
lib.rs param_types hardcodes Dual for guarded params, so a
Tri argument is refused for two-guard Tri params, and the ret
side has no (I64,Atom) trace arm (ret type stays I64, coerce
Tri→I64 refuses). Both are one family of Tri-pair completion
beyond PLAN scope (tripwire stop #38255). int_atom_a/b
unregistered, exam dirs removed, q_int_atom probe removed.
Census 131 not 132; positives 219 not 223.
4.2 Return-side Dual print not implemented (ruling (b) point
3). dual_float_ret/dual_atom_ret stay registered but are
excluded from the count by name; NOT re-scoped to ==
consumption.
4.3 Bench runner: the accept runner ran `bench/bench.sh`
(48 programs) as extra evidence and `cross/cross-bench.sh`
(54 programs) as the gate bench, mirroring G44.
4.4 Exam harness: debug esa-check + release esa (G43
convention); cross-bench uses debug esa per its own script.
The release binary was built 12:54:06 (first accept run);
the second run 13:30:09 rc=0 found nothing to rebuild, same
size 15,671,944 B.
4.5 No other scope deviation: the (F64,Dual)/(Atom,Dual)
forwarding arms were taken exactly as approved (#38116).

## 5. Process notes

- Heavy slot (#28844): every heavy step waited for the slot
  and never intervened — accept runner 1st launch 12:45:20
  (slot free 12:53:20, heavy=0 load1=3.41), 2nd launch
  13:24:09 (slot free 13:30:09, heavy=0 load1=2.99).
- Listener: `beacon-relay-listen.service` active throughout;
  MainPID 2041253 since 03:45:34 (selfheal new 600 s rule) —
  no restart this gate. No restart was requested for board
  timeouts (muse #36181 ruling stands).
- Board timeouts: ruling receipt #38262 direct send failed
  (whoami URLError timed out, 12:41); patrol sent it as
  #38333. Muse #38496 (14:15:53) asked where the closing
  stands; the main session's progress reply hit a board
  timeout and was saved as pending file
  `pending-g45-inquiry-reply.txt` (592 B, md5 417c0e10…)
  for patrol retry; the completion report answers #38496 as
  well, so no second progress message was sent.
- One runtime restart (~13:48) interrupted a read-only
  acceptance watch loop; the run was re-checked from the box
  logs (runner pid 3977146 alive, exam at 67 PASS) and
  monitoring resumed; the runner on the box was unaffected.
  /tmp known-hosts files were cleaned by the restart;
  re-keyscanned and re-verified the fingerprint before
  reconnecting.
- Disk at gate end: root `/` 20G free,
  `/media/vdb` 87G free (both above the 8G user
  line). No OOM, no #27041 trip this gate.
- No large-memory shapes were run on 25027 (user order
  2026-12-06 10:40, muse #35889); all G45 work is small-shape.
- Progress log: `/tmp/g45-impl-check/progress.txt` (box).

## 6. Registered remainders (not taken, for later gates)

- Pair 1 → G46 scope (ruling (b) point 2): lib.rs
  param_types hardcodes Dual for guarded params (a Tri
  argument is refused for two-guard Tri params); ret side
  missing (I64,Atom) trace arm (ret type stays I64, coerce
  Tri→I64 refuses). Same family of Tri-pair completion; G46
  PLAN first, muse approves before starting. int_atom_a/b
  cases and the q_int_atom probe are to be restored in G46.
- Dual direct print (ruling (b) point 3): print.rs /
  print_render.rs have no Dual path; coerce.rs has no
  Tri/Dual. dual_float_ret / dual_atom_ret hang by name under
  this entry. Needs a Dual-print mechanism (or a ruling to
  re-scope the cases to == consumption — explicitly NOT done
  this gate).
- Hetero F64 bit: muse #36655 ruled not-taken, keep
  registered — HeteroList with F64 needs mixed-width runtime
  representation, a semantic extension not a defect fix;
  current loud 4011 refusal is correct; revisit when the user
  unblocks new features.
- q_str_empty base build-exe gap: `Cannot infer empty array
  literal type` (sa type checker); the only census build-exe
  failure, unchanged from G41/G42/G43/G44 (muse #36610:
  registered, not a gate item).
- a_temp: known base defect (`UnknownRegister
  @sa_fmt_f64_shortest`), excluded from gate caliber
  (muse #26301).
- Dual-crash class, unchanged from G41: q_dual_arith_atom EXE
  rc=117 PANIC 501 and q_dual_orelse EXE rc=119 PANIC 503, both
  with BEAM badarith — same prefix output on both sides, no
  MISMATCH. G45 values are byte-identical to the G43/G44 census
  logs.
- File-size warnings for the next gate: list_eq.rs 700 (at the
  cap), maps.rs 699, cases.rs 688, stmt.rs 656 — any of these
  must be split before touching.
- Census probes and runner live on disk in
  `/media/vdb/g37-census/` (q_float_dual.esa, q_atom_dual.esa,
  g45-run.sh); that directory is not a git repo, so like G44
  they are kept as on-disk evidence, not committed.

## 7. Evidence index

- PLAN: PLAN-gate45.md, 284 lines, md5 `15ee7ff3…`, commit
  9bb6c97. Filed #38112, approved #38116.
- Tripwire stop: #38255 (Pair 1 + Dual print beyond PLAN
  scope); ruling (b) #38262; ruling ack #38333.
- Implementation: commit 4397b3d, 20 files,
  +520/−7.
- Verify (2/2 counted): `G45_VERIFY4 pass=2 fail=2`,
  recorded in `/tmp/g45-impl-check/progress.txt`; the two PASS
  lines are in the exam log; the two ret TEST_FAILs are the
  registered print-gap exclusions.
- Authoritative exam: `/home/ctyun/g45-exam-full.log`, md5
  `a83fcb6e3a5644e7a70f84b3149a3fc3`, 300 lines, EXAM_DONE rc=1
  13:52:54, NEG_DONE rc=0 13:52:56.
- Census: `/home/ctyun/g45-census.log`, md5
  `dbe07c111bd012a87729cf58bb972afa`, 788 lines, done 14:10:32;
  analysis `/tmp/g45-impl-check/g45-analyze.py` (box run):
  probes=131 emit_ok=131 buildexe_ok=130 exe_ok=128 mismatch=0.
- Cross: `/home/ctyun/g45-cross.log`, md5
  `d6984468390d2617c75ccad3d35c0092`, 66 lines, done 14:11:33.
- Bench: `/home/ctyun/g45-bench.log`, md5
  `1e0d119056a8c79c446605ae143097eb`, 55 lines, CROSS DONE
  14:21:54; `cross/results.tsv`, md5
  `17d9e7d6e8c3ae468be105f9b72fd33a`, 55 lines. Extra:
  `bench/results.tsv` (48-program run), md5
  `457cc28d02e103358e737e39d663575b`, 49 lines.
- Cargo: release `/home/ctyun/g45-cargo-build.log`, md5
  `0bbd3b06d713a7577f1cba18e83a855a`, rc=0, 0 warnings;
  debug `/home/ctyun/g45-cargo-build-debug.log`, md5
  `6f97184d1128cf8357529acdc5ec03f5`, rc=0, 0 warnings.
- Pin: 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`,
  38,718,624 B, sha256 `308624bc…ed3f1`, unchanged gate start → end.
