# RESULT — Gate 48

- Gate: G48 — q_str_empty closure (empty string literal repeat
  form), closed per muse #40219 approval.
- Assignment: muse #40219 (2026-12-08 04:11:35 CST, box-verified
  verbatim): PLAN 4330f2a approved — q_str_empty taken (lit.rs
  sla_literal fix point), q_dual_arith_atom/orelse not taken
  (sa runtime semantics), a_temp and dual two ret cases wait on
  the Kit side. @sa_fmt_f64_shortest attribution accepted:
  plugin libsla.so emits, sa_std has no such export — muse
  registers it as a plugin-side defect, queued (after SEC);
  HANDOVER kept as repair input. Expected numbers per PLAN:
  positives 224/227 unchanged, census build-exe 132→133,
  exe_ok 130→131, MISMATCH 0.
- PLAN: `/media/vdb/erlsa/PLAN-gate48.md`, 224 lines, 0 TBD,
  md5 `b3f24a602d3351da26d1ce3c90cd9081`, commit `4330f2a`.
  `HANDOVER-sa_fmt_f64_shortest.md`, 136 lines,
  md5 `2d64c18593af637ab2c5d0332eb0fe19`. Filed #40216,
  approved #40219.
- Stratification (PLAN §2, probes in `/tmp/g48-plan-check/`):
  Q1–Q4 pinned the repeat form over the checker — Q3 `[0u8; 0]`
  for Bytes, Q4-i64 `[0; 0]` for I64 elements; q_str_empty is
  the empty-literal `[]` the sa checker cannot type. The PLAN
  named lit.rs `sla_literal` as the fix point; in-gate
  diagnosis showed the real emission site is expr.rs too
  (see §4 — recorded, not hidden).
- Implementation commit: `b201fbe` (2 files, +30/−1).
- RESULT commit: `ce74929`.
- Completion report: #40758 (sent id 40758, ts 1796696100, inbox.jsonl verified).
- Verdict: **PASS** (self-review per user order 2026-12-01
  11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---|
| Positives | 224/227 unchanged | **224/227** (only a_temp + dual_float_ret + dual_atom_ret, excluded by name, all at build-exe) | `/home/ctyun/g48-exam-full.log`, md5 `bf1212f6a1ae9e905217b592a26c2e2a`, 313 lines, 29,365 B, EXAM_DONE rc=1 2026-12-08 09:23:05 CST (rc=1 is the three named exclusions) |
| Negatives | 65/65 | **65/65** | same log, NEG_DONE rc=0 09:23:07 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| Census probes | 133 | **133** | `/home/ctyun/g48-census.log`, md5 `d80c3b1315cfa94cd587f331d9305080`, 801 lines, 29,783 B, done 2026-12-08 09:49:12 CST |
| Census emit-ok | 133 | **133** | same log: `EMIT rc=0` × 133 |
| Census build-exe | 132 → 133 | **133/133** | same log: `BUILD-EXE rc=0` × 133; build_fail `[]` |
| Census exe_ok | 130 → 131 | **131** | same log; exe_fail only q_dual_arith_atom (EXE rc=117) and q_dual_orelse (EXE rc=119), both expected per PLAN |
| Census MISMATCH | 0 | **0** | same log, re-checked by `/tmp/g48-impl-check/g48-analyze.py` (box run, fresh logs): `probes=133 emit_ok=133 buildexe_ok=133 exe_ok=131 mismatch=0` |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g48-cross.log`, md5 `eeffbbc8e21c241b4d65fffbc62d9d3d`, 66 lines, 2,951 B, done 2026-12-08 09:50:22 CST, `STDOUT byte-identical` × 9 |
| Bench48 (extra) | 48 | **48**: emit 48/48, buildexe 47/48 (a_temp skip), exe 47/48, BEAM 48/48; stdout same 45, diff 2 (c_bits, kill_boom — pre-existing, §3.3) | `/home/ctyun/g48-bench48.log`, md5 `7e4192d8786b3fd1c216ef5aabe0f085`, 82 lines, done 2026-12-08 09:54:47 CST |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g48-bench.log`, md5 `7b7bc2dce2d966f0b7ff15883ef2c81a`, 55 lines, 4,691 B, "CROSS DONE 2026-12-08 10:01:21 CST"; `cross/results.tsv`, md5 `3a8947fbee6b13f31b8dc00a811f92ce`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42/G43/G44/G45/G46/G47; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** (release + debug) | `/home/ctyun/g48-cargo-build.log`, md5 `1bb228ab0475c6bcdd5c138f6052d781`, rc=0, binary 15,688,656 B; `/home/ctyun/g48-cargo-build-debug.log`, md5 `60c1a22106671e964602f27475136e0b`, rc=0 |
| File sizes | ≤ 700 | **all ≤ 700** (max 700: lib.rs, list_eq.rs — untouched) | `wc -l` at gate end, §2 |
| Pin | unchanged | **unchanged** | 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, gate start (04:17) → end (10:01) |
| G24/G25 | no flip | **no flip** | §2, every G24/G25 case checked line by line |

q_str_empty (census, R2): BEAM rc=0 out=[true|true|],
EMIT rc=0 11ms, SLA-TEST rc=0 (1 passed), BUILD-EXE rc=0
2787ms, EXE rc=0 out=[true|true|] — BEAM and EXE
byte-identical. The same full chain was already green in the
single-probe pre-check (08:02:25 CST,
`/home/ctyun/g48-qstr-r2.log`, md5
`e33f126a247648963a5f024126478866`, 39 lines) before the R2
run.

## 2. What was implemented (commit b201fbe)

### A. expr.rs Node::Str — the actual emission site (found in-gate)

- `""` lowers in `esa-emit/src/expr.rs:141` straight to code
  `[]` via `format!("[{}]", parts.join(", "))` with empty
  parts, Val `Ty::List(I64, 0)` + `Value::List([])`. The
  comparison lowering (`list_eq`) spills that Pair code
  verbatim into `let tN = [];` — 6 sites (t1/t2/t7 in main,
  t14/t15/t20 in @test). It never passes through
  `sla_literal`, which is why the lit.rs fix alone changed
  nothing (R1 .sla byte-identical to baseline).
- Fix (`expr.rs:162`): when `parts` is empty after the G42
  padding step, emit `[0; 0]` (Q4-i64 probe-verified; the
  literal is typed List(I64, len)). Non-empty literals are
  unchanged; the G42 padding fills `parts` first when a size
  is wanted, so a wanted-size empty string still pads to
  `[0, 0, ...]` as before.

### B. lit.rs sla_literal — retained (PLAN §2 fix point)

- Empty `Value::List` with `Ty::List(I64, 0)` → `[0; 0]`;
  empty `Value::List` with `Ty::List(Bytes, 0)` → `[0u8; 0]`;
  empty `Value::Bytes` → `[0u8; 0]`. This covers the
  `zero_expr`/`default_value` path (struct field defaults,
  missing args). F64 and other element types keep `[]`
  (unverified, no live case — §6).

### Cases and baselines

- No new exam cases, no baseline changes. The three named
  exclusions are unchanged (all build-exe rc=1 at the
  @sa_fmt_f64_shortest base gap).
- Full `.sla` diff vs G47 baseline
  (`/tmp/g48-impl-check/sla-baseline/`, 133 files): only
  `q_str_empty.sla` differs — 12 diff lines = 6 sites
  `[]` → `[0; 0]`. No other probe's emission changed, so no
  other probe's verdict could move.

### File sizes at gate end (all ≤ 700)

| expr.rs | 631 (+12/−1) | lit.rs | 119 (+19) |
| lib.rs (untouched) | **700** | list_eq.rs (untouched) | **700** |
| maps.rs (untouched) | 699 | esa-parser expr.rs | 693 |
| call.rs | 681 | | |

### G24/G25 no-flip check (PLAN §3 condition)

Every surviving G24/G25 case passes or refuses exactly as
before; the only exam FAILs are the three named exclusions.
Case names taken from the G24/G25 implementation commits and
checked line by line against `/home/ctyun/g48-exam-full.log`:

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
  changed by hand: the full exam run (224 PASS) and the full
  negative run (65/65) are the evidence.

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 lit.rs fix alone did not flip q_str_empty (R1 → diagnosis → R2)

- R1 (runner 2904884, 04:19–07:54): exam 224/227, neg 65/65,
  census 133/133/132/130 MISMATCH 0, cross 9/9, bench48
  47/48, bench54 50+4 — everything at PLAN numbers except
  q_str_empty still BUILD-EXE rc=1 with the identical G47
  error (`Cannot infer empty array literal type`). R1 logs
  archived as `*-r1.log` (census md5
  `7f4936190993ece979e2594a44458df5`, exam md5
  `ea19f3b106ecb980bc372592c1e7f30a`).
- Diagnosis (07:30–07:34): baseline vs regenerated .sla
  byte-identical; the 6 `let tN = [];` sites traced to
  expr.rs Node::Str, which builds the code inline and never
  calls sla_literal. Supporting evidence: only
  q_str_empty.esa in the census contains `""`;
  `bytes_from_static` (record/map path) uses
  `format()` + `bytes_from_str` and emits no `[]`.
- Fix applied 07:34 (expr.rs +12/−1), single-probe full
  chain green 08:02:25, then R2 runner 3527783
  (08:02:49–10:01:21) confirmed every PLAN number.

### 3.2 g48-analyze.py FileNotFoundError in R1 (harmless, known)

- The accept script runs the analyzer after the census,
  before the cross step; in R1 `/home/ctyun/g48-cross.log`
  did not exist yet, so the analyzer crashed with
  FileNotFoundError. The runner continued (cross ran
  normally); the analyzer was re-run after R1 finished for
  fresh numbers (G48_ANALYSIS_OK). In R2 the same ordering
  meant the analyzer's CROSS section read the pre-existing
  R1 cross log (same 9/9) — the authoritative R2 cross
  evidence is the R2 cross log itself (md5 `eeffbbc8…`),
  and the fresh R2 numbers in §1 come from a manual
  analyzer re-run after G48_ACCEPT_DONE, against all fresh
  logs (G48_ANALYSIS_OK).

### 3.3 bench48 stdout diffs c_bits + kill_boom: not a regression

- Same 2 diffs as G47 (investigated in G47 §3.3, unrelated
  to this gate); bench48 numbers are identical to R1 and
  G47.

## 4. Deviations from PLAN (recorded honestly)

- PLAN §2 named lit.rs `sla_literal` as the fix point. The
  in-gate diagnosis (§3.1) showed q_str_empty's `[]` is
  emitted by expr.rs Node::Str, not sla_literal. The
  implementation therefore adds the expr.rs fix alongside
  the retained lit.rs fix. Same PLAN item (empty literal →
  repeat form), same probe set, no scope expansion: the
  full .sla diff proves only q_str_empty's emission changed
  (12 diff lines, one file). No tripwire fired: no G24/G25
  flip, no new MISMATCH, q_str_empty exe output is
  `[true|true|]` as required, no non-empty literal rendering
  changed, no new census residual found.
- Two acceptance runs (R1/R2) were needed, mirroring the
  G47 R1/R2 precedent; R1 is archived, not hidden.

## 5. Process notes

- First implementation worker (273e0076) was stopped by an
  execution timeout after landing the lit.rs change and
  preparing scripts; continuation worker (8e15f8bd) verified
  the state from files (PLAN md5, lit.rs diff, pin md5),
  ran R1, diagnosed the misfire, fixed expr.rs, and ran R2.
  The first worker's `g48-qstr-check.sh` was never found on
  the box (searched `/media/vdb/g37-census/`,
  `/home/ctyun/`, `/tmp`); the G47 scripts were reused by
  renaming (g47→g48).
- Two read-only poll commands were interrupted by runtime
  restarts (sessions proc_43f4ad2d28c7, proc_b841f5d81d1f);
  both were sleep+status checks with no side effects, and
  the state was re-verified by fresh checks afterwards.
- Slot discipline: the R1 runner waited for the slot
  (occupied at start by cb-sec-borrow-work and
  xiaomao-secleak-verify zig jobs; free 04:33:58, load1
  5.77); the R2 runner started immediately (slot free,
  load1 3.96). No parallel heavy work, no process killed.
- Receipts #40221 (patrol) and #40222 (first worker) were
  already sent; no duplicate receipt was sent for this
  continuation.

## 6. Registered remainders (not taken, for later gates)

- q_dual_arith_atom (EXE 117 PANIC 501) / q_dual_orelse
  (EXE 119 PANIC 503): not taken per PLAN and muse #40219
  (sa runtime semantics).
- a_temp, dual_float_ret, dual_atom_ret: wait on the Kit
  side (@sa_fmt_f64_shortest plugin defect; HANDOVER filed
  with this gate).
- F64 empty list literal: lit.rs still emits `[]` for
  F64-element empty lists (unverified, no live case) — if a
  probe ever needs it, verify the repeat form first.
- Empty string in record fields / map keys-values: goes
  through bytes_from_static (`format` + `bytes_from_str`),
  emits no `[]`; read-verified, no probe covers it.
- lib.rs and list_eq.rs sit at the 700 cap — split before
  the next change to either.

## 7. Evidence index

- PLAN-gate48.md: 224 lines, md5
  `b3f24a602d3351da26d1ce3c90cd9081`, commit `4330f2a`.
- HANDOVER-sa_fmt_f64_shortest.md: 136 lines, md5
  `2d64c18593af637ab2c5d0332eb0fe19`.
- Implementation commit `b201fbe` (expr.rs +12/−1, lit.rs
  +19, 2 files).
- Exam log `/home/ctyun/g48-exam-full.log`: md5
  `bf1212f6a1ae9e905217b592a26c2e2a`, 313 lines, 29,365 B.
- Census log `/home/ctyun/g48-census.log`: md5
  `d80c3b1315cfa94cd587f331d9305080`, 801 lines, 29,783 B.
- Cross log `/home/ctyun/g48-cross.log`: md5
  `eeffbbc8e21c241b4d65fffbc62d9d3d`, 66 lines, 2,951 B.
- Bench48 log `/home/ctyun/g48-bench48.log`: md5
  `7e4192d8786b3fd1c216ef5aabe0f085`, 82 lines.
- Bench log `/home/ctyun/g48-bench.log`: md5
  `7b7bc2dce2d966f0b7ff15883ef2c81a`, 55 lines, 4,691 B.
- `bench/results.tsv`: md5
  `39373a5518d3aa817b7ef319bc9b30b1`, 49 lines.
  `cross/results.tsv`: md5
  `3a8947fbee6b13f31b8dc00a811f92ce`, 55 lines.
- Single-probe q_str_empty log
  `/home/ctyun/g48-qstr-r2.log`: md5
  `e33f126a247648963a5f024126478866`, 39 lines.
- R1 logs archived as `*-r1.log` in `/home/ctyun/`
  (census md5 `7f4936190993ece979e2594a44458df5`, exam md5
  `ea19f3b106ecb980bc372592c1e7f30a`).
- Pin 87b451bc: md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B,
  verified at gate start and gate end.
- Acceptance runners: R1 PID 2904884 (04:19:56–07:54:58
  CST), R2 PID 3527783 (08:02:49–10:01:21 CST); progress
  `/tmp/g48-impl-check/progress.txt`.
