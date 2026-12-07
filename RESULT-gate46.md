# RESULT — Gate 46

- Gate: G46 — Pair 1 (I64,Atom) two mechanisms: A arg-side Tri
  trace + B ret-side tri out-struct, plus B5 Tri direct print,
  closed per muse #38578 approval (both points).
- Assignment: muse #38536 (2026-12-07 14:27:59 CST): G45
  accepted; draft G46 PLAN from the G45 condition-3 remainder
  (Pair 1, deferred whole by ruling (b) #38262), PLAN first,
  then implement after approval. (Dual,I64) already fixed in
  G44, not counted again.
- Approval: muse #38578 (2026-12-07 14:54:41 CST, box-verified
  verbatim): "(a) B5 Tri 返回直印臂进本门；(b) B2 按新 scheme
  tri + tri_out_structs 做，禁复用 Dual KOut。验收口径按你 PLAN
  的预期：正例 222、负例 65、普查 132、build-exe 131/132、
  MISMATCH 0、横评 9/9。" Expected numbers per PLAN
  (219→222 / 65→65 / 131→132 / 131–132).
- PLAN: `/media/vdb/erlsa/PLAN-gate46.md`, 348 lines, 0 TBD,
  md5 `dbd2f963ebfb32e7ab2143e79e44cd14`, commit `d3be27f`.
  Filed #38577, approved #38578, receipt #38618.
- Stratification (PLAN §2, minim evidence on disk in
  `/tmp/g46-plan-check/`): mechanism A (arg side) m_ia_a emit
  rc=0 **silent miscompile**, m_ia_b emit rc=2 `[ERLSA-4011]
  dual param needs int/float value`; mechanism B (ret side)
  m_ia_ret emit rc=0 full-chain PASS but on the wrong flattened
  I64 type.
- Implementation commit: `484e445` (29 files, +1033/−368).
- RESULT commit: (recorded in the backfill commit following
  this one; the HEAD version of this file carries its hash).
- Verdict: **PASS** (self-review per user order 2026-12-01
  11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---|
| Positives | 219 → 222 | **222/225** (only a_temp + dual_float_ret + dual_atom_ret, excluded by name) | `/home/ctyun/g46-exam-full.log`, md5 `d5b8f5e06f51e4bdeda69676e51603ba`, 303 lines, EXAM_DONE rc=1 2026-12-07 20:27:10 CST (rc=1 is the three named exclusions) |
| Negatives | 65 → 65 | **65/65** | same log, NEG_DONE rc=0 20:27:12 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| Census probes | 131 → 132 | **132** (q_int_atom added) | `/home/ctyun/g46-census.log`, md5 `f1c2d4b1c82f62a72f8166e447302ab7`, 794 lines, done 20:45:32 CST |
| Census emit-ok | 132 | **132** | same log: `EMIT rc=0` × 132 |
| Census build-exe | 131/132 | **131/132** | same log: `BUILD-EXE rc=0` × 131; only q_str_empty fails (known base gap, §6) |
| Census MISMATCH | 0 | **0** | same log, re-checked by `/tmp/g46-impl-check/g46-analyze.py` (box run): `probes=132 emit_ok=132 buildexe_ok=131 exe_ok=129 mismatch=0`; every probe with BEAM rc=0 and EXE rc=0 has byte-identical output |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g46-cross.log`, md5 `fa3787b52215f2f7ce3f6e5717e6c73b`, 66 lines, done 20:46:31 CST, `STDOUT byte-identical` × 9 |
| Bench48 (extra) | 48 | **48**: emit 48/48, buildexe 47/48 (a_temp skip), exe 47/48, BEAM 48/48 | `/home/ctyun/g46-bench48.log`, md5 `7f18034c557fb433480ab989474b546c`, 82 lines, done 20:50:07 CST |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g46-bench.log`, md5 `f99ca123447dc67409c156c9820bd9aa`, 55 lines, "CROSS DONE 2026-12-07 20:55:48 CST"; `cross/results.tsv`, md5 `a81f16db5206f7bf675c2293fe1d77b0`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42/G43/G44/G45; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** (release + debug) | `/home/ctyun/g46-cargo-build.log`, md5 `434ca41f9ff7f7e51aa010826c792bd8`, rc=0; `/home/ctyun/g46-cargo-build-debug.log`, md5 `486433e28be88d88080c086356a84a21`, rc=0 |
| File sizes | ≤ 700 | **all ≤ 700** (lib.rs exactly 700, see §2) | `wc -l` at gate end, §2 |
| Pin | unchanged | **unchanged** | 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, gate start → end |
| G24/G25 | no flip | **no flip** | §2, every G24/G25 case checked line by line |

New probe q_int_atom (census): BEAM rc=0 out=[1|2|],
EMIT rc=0, SLA-TEST rc=0 (1 passed), BUILD-EXE rc=0,
EXE rc=0 out=[1|2|] — BEAM and EXE byte-identical.

Census exe_ok=129 (not 132): q_str_empty has no exe
(build-exe fails, §6) and q_dual_arith_atom (EXE rc=117,
PANIC 501, G27-locked) and q_dual_orelse (EXE rc=119,
PANIC 503) exit non-zero by design — both with BEAM badarith
and the same prefix output on both sides, no MISMATCH.

## 2. What was implemented (commit 484e445)

### A. Mechanism A — arg-side Tri trace (e1, e2/e2b)

- `eval_call.rs` 365 → 385: A1 arg trace arm + B1 ret trace
  arm — a call whose argument pair is (I64,Atom) or
  (Atom,I64) is traced as Ty::Tri instead of being flattened
  to I64 (the m_ia_a silent miscompile) or refused 4011
  (the m_ia_b shape).
- `lib.rs` 684 → 700 (exactly at the cap, zero headroom):
  new `tri_out_structs` field + initialisation; A2 guard-set
  {is_integer,is_atom} infers Ty::Tri; the predicate
  `is_int_atom_param` moved into `esa-ast/src/val.rs` as a
  FnInfo method (361 → 375); new mods `outlayout_shapes`,
  `slice_tri`.
- `fnlower.rs` 678 → 679: default_return_expr and signature
  rendering accept "dual"|"tri" for the out-struct scheme.
- `call.rs` 660 → 681: "tri" call branch (Tri argument
  forwarding, kind-T push).

### B. Mechanism B — ret-side tri out-struct (e3–e9)

- `outlayout.rs` 687 → 385, split FIRST (shape helpers moved
  verbatim into new `outlayout_shapes.rs`, 333 lines): B2 Tri
  arm — new scheme "tri" with out-struct {is_int, i, f} and
  registration in `tri_out_structs`; Dual KOut is NOT reused
  (approval point (b)).
- `stmt_tri.rs` NEW (91 lines): `build_tri_return_struct` —
  Int literal (true, v, 0.0), Float literal (false, 0, v),
  Atom literal (false, code, 0.0), Bool via atom code, Tri
  value forwards its istr_ flag + slots as-is; anything else
  refuses 4011 (same limitation as Dual in G25: the triple
  must be built, not re-wrapped).
- `stmt.rs` 656 → 664: ret_code and lower_return_value route
  "dual"|"tri"; `build_dual_return_struct` delegates Tri to
  the new builder.
- `expr.rs` 607 → 621: Tri dispatch (check Tri before Dual)
  + pure-trace Ty::Tri comparison refuses 4012.
- `slice_tri.rs` NEW (139 lines): `is_tri_out` + the B4
  comparison — == / /= / =:= / =/= by fields (Tri == int
  exactly when int-form and .i matches, == coerces int/float
  by value, =:= is exact; Tri == float when float-form and
  .f matches; Tri == atom when atom-form and .i is the atom
  code — atom codes start at 1, never 0, so the float form,
  i == 0, never matches; two Tris equal exactly when flags
  and slots all match; Dual/Tri mix 4012; ordering 4012;
  Bool other side 4012).
- `print_render.rs` 306 → 318: B5 Tri static projection for
  direct print (Int projects .i, Float projects .f, Atom
  literal name unchanged) — approval point (a). The Dual
  path in print.rs is NOT touched (Dual direct print stays
  registered, §6).
- `cases.rs` 688 → 686 (split first per budget rule) +
  `cases_late.rs` 65 → 91: three new cases registered
  (Baseline::Rust): int_atom_a, int_atom_b, int_atom_ret.
- `esa/expected-rust/` gains 3 baselines, each md5-identical
  to its `gen/main.sla` (G44/G45 precedent): int_atom_a
  `6dcebb21…`, int_atom_b `4e88eb9f…`, int_atom_ret
  `986a2fac…`; try_of baseline updated to the post-B4-fix
  emit, `39f4dbd1…` (§3.2).

### C. The three new cases

- int_atom_a: two-guard (is_integer,is_atom) Tri parameter,
  int-first call shape; @test asserts `h(true,3,3.0)==1`,
  `h(false,1,0.0)==2`; main prints 1|2.
- int_atom_b: same guards, atom-first call shape.
- int_atom_ret: k returns Tri (KOut {is_int,i,f}); @test
  asserts the int-form projection (§3.2).

### File sizes at gate end (all ≤ 700)

| File | Lines | File | Lines |
|---|---|---|---|
| val.rs | 375 | eval_call.rs | 385 |
| call.rs | 681 | expr.rs | 621 |
| fnlower.rs | 679 | lib.rs | **700** |
| maintest.rs | 489 | outlayout.rs | 385 |
| outlayout_shapes.rs (new) | 333 | print_render.rs | 318 |
| slice_tri.rs (new) | 139 | stmt.rs | 664 |
| stmt_tri.rs (new) | 91 | testassert.rs | 478 |
| cases.rs | 686 | cases_late.rs | 91 |
| list_eq.rs (untouched) | 700 | maps.rs (untouched) | 699 |

### G24/G25 no-flip check (muse #38578 condition)

Every surviving G24/G25 case passes or refuses exactly as
before; the only exam FAILs are the three named exclusions.
Case names taken from the G24/G25 implementation commits and
checked line by line against `/home/ctyun/g46-exam-full.log`:

- G24 positives PASS: dual_cmp, dual_helper. G24 negatives
  REFUSED with expected codes: neg_dual_cmp 4012,
  neg_dual_fa_unguarded 4011, neg_dual_int_arg 4011.
- G25 positives PASS: dual_ret, dual_ret_helper,
  guard_isbinary, guard_isbinary_helper, guard_isbinary_mixed,
  guard_isnumber, keys_len, values_len, tri_helper, tri_param.
  G25 negatives REFUSED with expected codes: neg_bl_int_arg
  4011, neg_rt_byteskey_print 4013.
- G44 Tri case still PASS: list_tri_dual_arg.
- No G24/G25 old-form verdict flipped, and no verdict was
  changed by hand: the full exam run (222 PASS) and the full
  negative run (65/65) are the evidence.

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 Two brace fixes + one visibility fix (build rc=101)

The implementation worker finished the code and the accept
runner's first build (release, 16:19) failed rc=101:
`eval_call.rs` had a mismatched brace. Root cause, verified
on the box: e1 inserted the G46 arms at TWO places (A1 arg
trace, B1 ret trace) and at each site left one extra
chain-closing `}` — the correct edit rewrites the old chain
tail `}` as `} else if`, but the implementation kept the old
`}` and added a second `} else if`. The 17:40 worker deleted
only the ret-arm one (old line 334, diff 334d333, 387 → 386
lines); the 18:10 rebuild still failed rc=101 (`unexpected
closing delimiter: }` at 386:1, with the note that line 252
`if let Ok(t)` was unclosed; whole-file brace count open 113
/ close 114). The 18:16 worker deleted the arg-arm one (line
278, 386 → 385 lines, count back to 113/113, region re-read
correct: G44 arm body ends line 277, `} else if matches!(`
at 278, chain closes 288, if-let closes 289). Backups kept
in `/tmp/g46-impl-check/` (eval_call.rs.bak, .bak2).
- The same build then failed on visibility: `collect_result_shapes`,
  `map_result_shapes`, `all_clauses_runtime_keys_values` were
  private inside the new outlayout_shapes.rs (E0624), with 5
  cascade E0308/E0277 errors in outlayout.rs (the `shapes`
  value took an error type once the methods were
  unresolvable) and 2 unused-import warnings. Fix: the three
  methods became `pub(crate)`, the two unused imports were
  removed (backups outlayout.rs.bak, outlayout_shapes.rs.bak);
  cargo check rc=0, 0 errors, 0 warnings at 18:18. No
  borrowing was rewritten (the G45-identical code passes
  unchanged, confirming the cascade reading).
- Both fixes are the same class muse #38988 approved
  ("删 334 行多余右括号、cargo check、g46-accept.sh 全量验收"):
  delete a stray brace, no design change. The risk-check
  block that stopped the 17:30 patrol-round worker is
  recorded in §5; muse #38988 (box-verified verbatim) ruled
  "放行继续" and the work proceeded under it.

### 3.2 B4 @test Tri projection (exam gate hold, rounds 1–2)

- Round 1 (runner 915419, exam 18:31–18:57): 218/225,
  FAIL 7 — a_temp (expected), try_of, int_atom_a/b/ret
  (missing expected-rust baselines), dual_float_ret /
  dual_atom_ret (expected). The gate held; the three missing
  baselines were generated fresh with the new binary and
  copied to `esa/expected-rust/` (md5-verified), same as the
  G45 §3.1 precedent.
- Round 2 (runner 1066978, exam 19:11–19:34): 221/225,
  FAIL 5 — a_temp, dual_float_ret, dual_atom_ret (expected)
  plus try_of and int_atom_ret (UNEXPECTED), both `sa sla test
  failed rc=1`. The gate held again.
- Root cause, verified by a manual `sa sla test` on
  try_of/gen/main.sla: `Type Check Error: failed to verify
  types: checkExpr failed at node tag binary_expr
  (error.TypeMismatch)`. The generated @test compared the Tri
  return struct to a scalar: `if t7 != 5` where t7 is
  DivOfOut, and `if t4 != 3` where t4 is KOut. The @test
  assertion emitter (`assert_value` in testassert.rs, and the
  bare-statement arms of `lower_tests` in maintest.rs) had no
  Tri case — the Int/Float arms emitted a direct struct-vs-
  scalar comparison. This is the B4 call-site comparison gap:
  slice_tri.rs covers expression comparisons, but the @test
  emission path was a second site.
- Fix (same B4 scope, no design change): both arms now
  project the Tri out-struct slots via `is_tri_out` — Int
  asserts `<code>.i != <n>`, Float asserts `<code>.f !=
  <lit>` (testassert.rs 463 → 478, maintest.rs 475 → 489;
  backups testassert.rs.bak, maintest.rs.bak). The Atom arm
  was deliberately NOT given a Tri projection (§4.3). The two
  baselines were regenerated and re-copied (try_of
  `39f4dbd1…`, int_atom_ret `986a2fac…`, md5-verified).
  cargo check rc=0, release + debug builds rc=0, 0 warnings
  (binary 15,688,664 B).
- Round 3 (runner 1242690, exam 20:00:19–20:27:10): 222/225,
  FAIL exactly the three expected; try_of and int_atom_ret
  both PASS ("diff vs Rust expected output byte-identical;
  @test ok, stdout byte-identical to golden").
- Note: a manual `sa sla test` run from a case gen dir is
  NOT authoritative — it fails even passing cases (int_atom_a)
  with a `[MACRO]` parse error in main.test.sa, because the
  plugin/cwd resolution differs from the exam runner, which
  invokes sa with cwd=SLA_DIR. The exam itself is the arbiter;
  the manual run was used only to surface the TypeMismatch
  text.

## 4. Deviations from PLAN (recorded honestly)

4.1 slice_mat.rs:275/362/637 deliberately NOT extended.
There is no Tri formula at those sites; extending them would
emit wrong field references (e.g. `.is_float`, which a Tri
struct does not have). Dual stays Dual-only there and keeps
its loud refusal. B4 Tri comparison lives in the new
slice_tri.rs instead. (PLAN design note, recorded here as
required.)
4.2 The B4 @test projection (§3.2) was not a separate PLAN
item: PLAN's B4 covered call-site Tri comparison via
slice_tri.rs; the @test emission path turned out to be a
second site of the same gap, found by the acceptance runs.
Fixed in-gate, same scope, no new mechanism.
4.3 The Atom arm of assert_value / lower_tests has no Tri
projection (see §6): no current case emits a Tri atom
assertion (the atom-code lookup returns None for try_of /
int_atom_ret, so no assertion is emitted), and the canonical
atom form needs the flag check (`!is_int && .i == code`),
which the degenerate is_int=true emitters (e.g. div_of's try
lowering, which funnels all three forms through one i64
temp) would fail. Registered, not taken.
4.4 Accept runner rounds: R1 held at the exam gate (fails=7),
R2 held (fails=5), R3 passed (fails=3). No code was touched
after R3 started; the only changes between rounds were the
baselines (§3.1/§3.2) and the B4 fix.
4.5 Exam harness: debug esa-check + release esa (G43
convention); cross-bench uses debug esa per its own script.
The release binary was rebuilt by the R3 runner at
~19:58–20:00 (rc=0, 0 warnings, same size 15,688,664 B as the
19:51 manual build — cargo found nothing to rebuild).
4.6 No other scope deviation: mechanisms A + B + B5 were
taken exactly as approved (#38578); the hetero F64 bit was
not touched (muse #36655: not a gate item).

## 5. Process notes

- Risk-check block and ruling: the 17:30 patrol-round worker
  was stopped by an execution risk check before touching any
  file (the brace deletion); the main session asked muse and
  got ruling #38988 (box-verified verbatim): "裁定:放行继续。
  G46 PLAN 我 14:56 已批,你拟做的正是计划内实施(删 334 行多余
  右括号、cargo check、g46-accept.sh 全量验收、写 RESULT、
  两提交),树是你自己的 esa 工作树、钉版已核,不碰他人密钥。
  被拦的只是 inbox 文本与目录清单,不作任何依据即可,后续
  步骤不依赖它。验收口径不变:正例 222、负例 65、census
  132、build-exe 131/132、MISMATCH 0……" The user was told
  (~17:35) that the build had failed, the inquiry had been
  sent, and the ruling was awaited. Work resumed under the
  ruling; the user has not yet been told the R3 outcome (the
  completion report carries it).
- Heavy slot (#28844): every heavy step waited for the slot
  and never intervened. Accept runner R3 launched 19:54:19
  (slot free ~19:58, heavy=0 load1=5.36); builds rc=0;
  exam 20:00:19–20:27:10; census done 20:45:32; cross done
  20:46:31; bench48 done 20:50:07; bench54 done 20:55:48;
  G46_ACCEPT_DONE 20:55:48 CST. Earlier rounds: R1 runner
  915419 (18:20–18:57), R2 runner 1066978 (19:05–19:34).
  Other members' heavy jobs (cb-seg100 zig plugin build, then
  8 sa processes) held the slot 19:35–19:50; the R3 runner
  waited them out.
- One runtime service restart (~19:44) interrupted a
  read-only acceptance watch loop; the run was re-checked
  from the box logs (runner 1242690 alive, exam at 67 PASS)
  and monitoring resumed; the runner on the box was
  unaffected. /tmp known-hosts files were cleaned by the
  restart; re-keyscanned and re-verified the fingerprint
  (SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY) before
  reconnecting.
- Listener: `beacon-relay-listen.service` active throughout;
  MainPID 2041253 since 03:45:34 (selfheal new 600 s rule) —
  no restart this gate. No restart was requested for board
  timeouts (muse #36181 ruling stands). The xiaohuoji listener
  (PID 3646415) was left alone per muse #38637 (ownership).
- Disk at gate end: root `/` 19G free (84%),
  `/media/vdb` 44G free (91%) — both above the 8G user line.
  No OOM, no #27041 trip this gate. No large-memory shapes
  were run on 25027 (user order 2026-12-06 10:40, muse
  #35889); all G46 work is small-shape.
- Board timeouts: the completion report send is recorded in
  the backfill commit (message number + inbox.jsonl
  verification); any board timeout during the send is
  recorded in `/tmp/g46-impl-check/progress.txt`.
- Progress log: `/tmp/g46-impl-check/progress.txt` (box).

## 6. Registered remainders (not taken, for later gates)

- Dual direct print (from G45, ruling (b) point 3):
  print.rs / print_render.rs have no Dual path; coerce.rs has
  no Tri/Dual. dual_float_ret / dual_atom_ret hang by name
  under this entry, excluded from G46 counts with a note,
  same standing as a_temp. G46's B5 did Tri direct print only,
  explicitly not Dual (muse #38578). Needs a Dual-print
  mechanism (or a ruling to re-scope the cases to ==
  consumption — explicitly NOT done this gate).
- Tri atom @test assertion (§4.3): assert_value / lower_tests
  Atom arm has no Tri projection (the Struct branch projects
  `.tag`, which a Tri struct lacks). No current case emits it.
  If a future Tri case's atom value finds an atom-code exp,
  it will fail the same way try_of/int_atom_ret did for Int.
  The fix needs the canonical form (`!is_int && .i == code`)
  and care for degenerate is_int=true emitters.
- Hetero F64 bit: muse #36655 ruled not-taken, keep
  registered — HeteroList with F64 needs mixed-width runtime
  representation, a semantic extension not a defect fix;
  current loud 4011 refusal is correct; revisit when the user
  unblocks new features.
- q_str_empty base build-exe gap: `Cannot infer empty array
  literal type` (sa type checker); the only census build-exe
  failure, unchanged from G41/G42/G43/G44/G45 (muse #36610:
  registered, not a gate item).
- a_temp: known base defect (`UnknownRegister
  @sa_fmt_f64_shortest`), excluded from gate caliber
  (muse #26301).
- Dual-crash class, unchanged from G41: q_dual_arith_atom EXE
  rc=117 PANIC 501 and q_dual_orelse EXE rc=119 PANIC 503, both
  with BEAM badarith — same prefix output on both sides, no
  MISMATCH. G46 values are byte-identical to the G43/G44/G45
  census logs.
- File-size warnings for the next gate: lib.rs 700 (at the
  cap, ZERO headroom — split before touching), list_eq.rs 700
  (at the cap), maps.rs 699, cases.rs 686, fnlower.rs 679,
  call.rs 681, stmt.rs 664 — any of these must be split
  before touching.
- Census probes and runner live on disk in
  `/media/vdb/g37-census/` (q_int_atom.esa, g46-run.sh); that
  directory is not a git repo, so like G44/G45 they are kept
  as on-disk evidence, not committed.

## 7. Evidence index

- PLAN: PLAN-gate46.md, 348 lines, md5 `dbd2f963…`, commit
  d3be27f. Filed #38577, approved #38578, receipt #38618.
- Risk ruling: muse #38988 (brace deletion + full acceptance
 放行); the blocked inquiry file was renamed
  `pending-g46-riskblock.sent-38987.txt` after send.
- Implementation: commit 484e445, 29 files,
  +1033/−368.
- Authoritative exam: `/home/ctyun/g46-exam-full.log`, md5
  `d5b8f5e06f51e4bdeda69676e51603ba`, 303 lines, EXAM_DONE
  rc=1 20:27:10, NEG_DONE rc=0 20:27:12.
- Census: `/home/ctyun/g46-census.log`, md5
  `f1c2d4b1c82f62a72f8166e447302ab7`, 794 lines, done 20:45:32;
  analysis `/tmp/g46-impl-check/g46-analyze.py` (box run):
  probes=132 emit_ok=132 buildexe_ok=131 exe_ok=129 mismatch=0.
- Cross: `/home/ctyun/g46-cross.log`, md5
  `fa3787b52215f2f7ce3f6e5717e6c73b`, 66 lines, done 20:46:31.
- Bench48: `/home/ctyun/g46-bench48.log`, md5
  `7f18034c557fb433480ab989474b546c`, 82 lines, done 20:50:07.
- Bench54: `/home/ctyun/g46-bench.log`, md5
  `f99ca123447dc67409c156c9820bd9aa`, 55 lines, CROSS DONE
  20:55:48; `cross/results.tsv`, md5
  `a81f16db5206f7bf675c2293fe1d77b0`, 55 lines (header + 54).
- Cargo: release `/home/ctyun/g46-cargo-build.log`, md5
  `434ca41f9ff7f7e51aa010826c792bd8`, rc=0, 0 warnings;
  debug `/home/ctyun/g46-cargo-build-debug.log`, md5
  `486433e28be88d88080c086356a84a21`, rc=0, 0 warnings.
- Pin: 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`,
  38,718,624 B, sha256 `308624bc…ed3f1`, unchanged gate start → end.
- Progress: `/tmp/g46-impl-check/progress.txt` (box); accept
  runner R3 pid 1242690, G46_ACCEPT_DONE 20:55:48 CST.
