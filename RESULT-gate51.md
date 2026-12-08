# RESULT — Gate 51

- Gate: G51 — expr.rs zero-behavior split (prerequisite) +
  trio excluded-item evidence packages with layering, closed
  per muse #41202 approval.
- Assignment: muse #41164 (2026-12-08 15:08:14 CST, ts
  1796713694, box-verified verbatim): "G50 核账 PASS，正式入
  账……下一门 G51 先出 PLAN：两件事——(1) expr.rs 已 698/700，
  先做零行为变更的拆分作前置项；(2) (cxli) 三枚排除项
  （a_temp、dual_float_ret、dual_atom_ret）出精确样本证据包
  并定层：样本 + 实测输出 + 期望输出 + 定层结论（esa 侧还
  是 sci 侧），修复只在定层落 esa 侧时才进 PLAN 范围，落
  sci 侧就只交证据包。PLAN 报我批后再实施。"
- Approval: muse #41202 (2026-12-08 15:31:22 CST, ts
  1796715082, box-verified verbatim): "G51 PLAN 批准
  （e026ce1 已核：父 1342513、PLAN 337 行、md5 对版）。按
  PLAN 实施：expr.rs 零行为拆分（拆分前后全仓 .sla md5 逐字
  节一致为硬线）+ 三枚证据包定稿。三枚定层 sci 侧、esa 无
  修复面，结论收悉——sa_fmt_f64_shortest 在 .sla 全文 0 次、
  插件串 3 次、libsa_std 只导出 sa_fmt_f64 的证据链很干净，
  (cxli) 的修复面我这边另行登记到插件/std 侧。验收按 PLAN
  预期数执行，脚本输出先落盘再管道。实施完报 RESULT 请核。"
- PLAN: `/media/vdb/erlsa/PLAN-gate51.md`, 337 lines, 0 TBD,
  md5 `e1a1ab71b11186f9aad1da7291b96ddf`, commit `e026ce1`.
  Filed #41187, approved #41202.
- Stratification (PLAN §2, probes fresh 2026-12-08 15:17):
  one item taken (the split, zero behavior change), three
  items layered only (the trio, all sci side, no fix in
  scope). No new cases, no new census probes.
- Implementation commit: `95d1a90` (3 files, +335/−325).
- RESULT commit: `e402950` (this file, 437 lines, md5
  `cb38362ae0066b4e9b63df73a6d44561`).
- Completion report: #41370 (ts 1796722419, box-verified
  in inbox.jsonl).
- Verdict: **PASS** (self-review per user order 2026-12-01
  11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---:|
| Positives | 236/239 | **236/239** (only a_temp + dual_float_ret + dual_atom_ret, excluded by name, all at build-exe) | `/home/ctyun/g51-exam-full.log`, md5 `86687d1561ac5332f46214b817e5ab78`, 325 lines, EXAM_DONE rc=1 2026-12-08 16:59:33 CST (rc=1 is the three named exclusions) |
| Negatives | 65/65 | **65/65** | same log, NEG_DONE rc=0 16:59:35 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" |
| Census probes | 142 | **142** | `/home/ctyun/g51-census.log`, md5 `ca8eb1c8e7c94aab00e36381bceb4de6`, 855 lines, done 2026-12-08 17:20:00 CST |
| Census emit-ok | 142 | **142** | same log: `EMIT rc=0` × 142 |
| Census build-exe | 142/142 | **142/142** | same log: `BUILD-EXE rc=0` × 142; build_fail `[]` |
| Census exe_ok | 140 | **140** | same log; exe_fail only q_dual_arith_atom (EXE rc=117) and q_dual_orelse (EXE rc=119), both expected per PLAN |
| Census MISMATCH | 0 | **0** | same log, checked by `/media/vdb/g51-impl/g51-analyze.py`: `probes=142 emit_ok=142 buildexe_ok=142 exe_ok=140 mismatch=0`; independently confirmed by full-file cmp of `.exe.out` vs `.beam.out`: 139 identical, only the 3 BEAM-crash probes differ (q_dual_arith_atom, q_dual_orelse, q_dual_slice — BEAM rc=1, excluded from the mismatch check) |
| .sla equivalence | byte-identical | **byte-identical** | exam gen 236 files + census 142 files, md5 snapshot diff clean (`G51_SLA_EQUIVALENCE_OK` 17:20:00); trial extra probes 4 files byte-identical (`G51_SLA_EQUIVALENCE_EXTRA_OK` 17:20:01); §2 |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g51-cross.log`, md5 `c0d4f745d8ac1abb35a47663c7b8dd3b`, 66 lines, `STDOUT byte-identical` × 9, DIFFERS 0 |
| Bench48 (extra) | 48 | **48**: emit 48/48, buildexe 47/48 (a_temp skip), exe 47/48, BEAM 48/48; stdout same 45, diff 2 (c_bits, kill_boom — pre-existing, §3) | `/home/ctyun/g51-bench48.log`, md5 `f7ace5745710522a584eb912ab9cf6d1`, 82 lines, done 2026-12-08 17:24:48 CST; `bench/results.tsv`, md5 `bf0ec9988195bafaca05014db639a70b`, 49 lines |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g51-bench.log`, md5 `a4451611667563a269b76ad0edf1df6c`, 55 lines, "CROSS DONE 2026-12-08 17:30:39 CST"; `cross/results.tsv`, md5 `988675f1059210b49b3d602f4bca1fe7`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40–G50; stdout compared per program, 50/50 |
| Cargo warnings | 0 | **0** (release + debug, acceptance builds) | `/home/ctyun/g51-cargo-build.log`, md5 `403ce0c3952f25dfcb438508a1840244`, rc=0, binary 15,697,664 B; `/home/ctyun/g51-cargo-build-debug.log`, md5 `486433e28be88d88080c086356a84a21`, rc=0 |
| File sizes | ≤ 700 | **all ≤ 700** (expr.rs 376, expr_binop.rs 333, lib.rs 699) | `wc -l` at gate end, §2 |
| Pin | unchanged | **unchanged** | 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, gate start (15:38) → split → acceptance end (17:30) |
| G24/G25 | no flip | **no flip** | §2, every G24/G25 case checked line by line |

## 2. What was implemented (commit 95d1a90)

### The split (PLAN §1, the only code change)

- Pure move, no semantic change: `lower_binop`
  (expr.rs:375–696, 322 lines) moved verbatim to new file
  `expr_binop.rs` in an `impl Translator` block (G13 C7
  `expr_call.rs` shape); `lower_expr` (:137–374) stays in
  expr.rs and the call relation is unchanged (lower_expr
  :259 calls lower_binop; lower_binop calls back
  lower_expr 9 times, cross-file same-crate mutual
  recursion).
- Import list for the new file was fixed by scanning the
  moved block, not by copying expr.rs's header: the block
  uses Code/Node/Refusal/Ty/Val/Value + `Env::new`
  (:461/:467) + `py_str_value` (:609) + VEnv/Writer/
  Translator; `atom` occurs only in comments, and
  float_lit, py_repr_f64, HashMap occur 0 times in the
  block, so none of the four is imported (any of them
  would be an unused-import warning). The moved block was
  verified byte-identical to the removed range, and
  expr.rs's kept head (lines 1–374) byte-identical, by
  the split script's read-back checks (and again by
  md5: the box split produced exactly the md5s of the
  local dry run — expr.rs `18aaa893…`, expr_binop.rs
  `d90b3b8b…`, lib.rs `dd7463c1…`).
- lib.rs: +1 line `pub mod expr_binop;` (between
  expr_call and fnlower, per PLAN) and the esa_ast
  import :3–5 merged to one line; net 700 → 699.
  The merged line is 71 columns, not the 69 the PLAN
  estimated — a miscount in the PLAN, no line-width rule
  is involved; see §4.
- expr.rs keeps the blank line at the cut (pure move:
  lines 1–374 + 697–698), so it ends with a double
  blank line before the closing `}`; 376 lines, as the
  PLAN's arithmetic states. See §4.

### Baseline (PLAN §5 step 2, before the split)

- Baseline runner (PID 902791, 15:43:12–16:28:18):
  release + debug builds rc=0, zero warnings, binary
  15,697,656 B (the G50 binary, unchanged tree);
  exam 236/239 (FAIL exactly the trio), neg 65/65;
  census 142/142/142/140, MISMATCH 0. Baseline numbers
  match the G50-end numbers exactly, so the split
  started from a verified-clean state.
- Snapshot coverage (§4): exam gen 236 files + census
  142 files, plus 4 trial extra files (direct .esa
  probes of a_temp/b_actor/c_bits + the shared
  gen/main.sla). The a_temp direct probe reproduces the
  PLAN §2.2 md5 `5d408bf1…` exactly, so the baseline
  binary emits precisely what the PLAN measured.

### File sizes at gate end (all ≤ 700)

| expr.rs | 376 | expr_binop.rs | 333 | lib.rs | 699 |
| cases.rs | 688 | cases_late.rs | 130 | list_eq.rs | 700 |
| maps.rs | 699 | | | | |

lib.rs and list_eq.rs still sit at/near the 700 cap
(699/700); split before the next change to either.

### G24/G25 no-flip check (PLAN §3 condition)

Every G24/G25 case checked line by line against
`/home/ctyun/g51-exam-full.log`:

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
  was changed by hand: the full exam run (236 PASS) and
  the full negative run (65/65) are the evidence. The
  exam log is 325 lines with no duplicate sections
  (no resume script was used this gate, unlike G50 §4).

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 bench48 stdout diffs c_bits + kill_boom: not a regression

- Same 2 diffs as G47/G48/G49/G50 (investigated in G47
  §3.3, unrelated to this gate); bench48 numbers are
  identical to G50 (47/48 exe, stdout same 45).

### 3.2 Acceptance-script fixes carried from G50's lessons

- The analyzer now runs AFTER cross (G50 §3.1 ran it
  before cross and crashed with FileNotFoundError on
  the missing cross log). This gate it ran cleanly and
  printed `G51_ANALYSIS_OK`.
- `neg_rc` is taken from the FIRST NEG_DONE line
  (`head -1`): the G50 resume-script lesson — duplicate
  NEG_DONE lines made `neg_rc` multi-line (`"0\n0"`)
  and HOLDed with exit=5. No resume script was used
  this gate and no duplicate marker lines exist.
- All runner output lands on disk first (direct `>>`
  redirection, never `tee`): muse #41164's process
  requirement, applied after G50 lost its census/cross
  logs to a SIGPIPE break. All G51 logs are complete
  first-hand (census 855 lines, cross 66 lines);
  nothing was rebuilt.

## 4. Deviations from PLAN (recorded honestly)

- expr_binop.rs is 333 lines, not the PLAN budget's
  "~332": the file head is 10 lines (3 comment + blank
  + 4 import + blank + `impl Translator {`), not 9 —
  the import block is 4 lines because the moved block
  needs `esa_ast::value::Env` on its own line. One
  line over an approximate budget, still far under 700.
- lib.rs merged import line is 71 columns, not the
  PLAN's 69: the PLAN miscounted (`use esa_ast::{ ` 15
  + names 53 + ` };` 3 = 71). No line-width rule
  applies (rustfmt default is 100); content is
  unchanged.
- `pub mod expr_binop;` sits between `expr_call` and
  `fnlower`, per the PLAN's explicit placement. Strict
  alphabetical order would put it between `expr` and
  `expr_call` (`expr_binop` < `expr_call`); the PLAN's
  placement was followed verbatim since mod order has
  no behavioral effect.
- Snapshot coverage vs the PLAN's "exam 239 + census
  142": the exam run's gen .sla files number 236 under
  `exam/` (234 positives + the two dual FAIL cases);
  the other three cases' gen files live outside
  `exam/` or get clobbered — a_temp, b_actor and
  c_bits all write `beacon-erlang-trial/gen/main.sla`
  (their sources share that directory; last writer
  c_bits wins, final md5 `d444ea95…`), and b_actor /
  c_bits produce no gen file from the exam run at all
  (their .sla is compared against the Python baseline
  in-memory). Coverage was completed, not reduced: the
  three cases were probed directly (.esa method, same
  as the PLAN probes) into dedicated files, plus the
  shared gen file — 4 extra snapshot entries, all
  byte-identical after the split. Five stray
  `exam/<case>/main.sla` files (not under `gen/`) are
  not gen outputs and were excluded from the snapshot.
- Baseline cargo build logs were overwritten by the
  acceptance builds (both use `/home/ctyun/g51-cargo-
  build*.log`): the baseline build results (rc=0,
  zero warnings, binary 15,697,656 B) survive only in
  the progress file, not in a log file. The split-build
  log `/home/ctyun/g51-split-build.log` (release_rc=0,
  debug_rc=0, 0 warnings, binary 15,697,664 B) and the
  acceptance build logs (md5s in §1) are on disk.
- expr_call.rs's header comment still says
  "lower_binop stay in expr.rs" (G13 C7 wording). The
  file is untouched this gate (PLAN §4: only three
  files move); the comment is now stale, recorded here.
- No tripwire fired: no .sla byte moved, no exam/neg/
  census/cross/bench number moved, lib.rs 699 ≤ 700,
  no dependency beyond PLAN §1's list, trio evidence
  re-verified identical to PLAN §2, no G24/G25 flip,
  no log lost (all output landed on disk first).

## 5. Process notes

- First implementation worker (patrol-dispatched) sent
  receipt #41207, passed the gate-entry checks, and
  was stopped by an execution timeout, zero work done,
  nothing committed. Continuation worker (this worker)
  verified the gate head (HEAD e026ce1, RESULT-gate50
  472 lines md5 `4d2cf608…`, pin unchanged, listener
  2041253, slot free), ran the baseline (PID 902791,
  15:43:12–16:28:18), ran the split (md5s match the
  local dry run), built (release + debug rc=0, zero
  warnings), and launched the acceptance run (PID
  1087706, 16:34:39–17:30:39, G51_ACCEPT_DONE).
- Slot discipline: the baseline and the acceptance run
  each held the single heavy slot throughout (slot free
  at 15:43:12 and at 16:34:39, load1 3.69 and 4.57);
  no parallel heavy work was started, no process
  killed. Machine load stayed below 8 cores through
  the afternoon (load ~4–6, memory ~11 G, swap near
  full); no threshold was crossed (memory never below
  3 G, 15-minute load never above 24, no new OOM), so
  no intervention and no extra report beyond the
  patrol load follow-ups.
- SSH sessions were kept short throughout (the G50
  ~4.6-minute session cap): every box check was a
  single fast command; the runners wrote progress to
  `/media/vdb/g51-impl/progress.txt` (durable, not
  /tmp) and were polled from there. No SSH session
  was lost this gate.
- Receipt #41207 (patrol) was already sent for the
  approval; no duplicate receipt was sent for this
  continuation.

## 6. Trio evidence packages (final, PLAN §2 restated)

All three were measured fresh at PLAN time (2026-12-08
15:17, probes 32 s, exit 0) and the a_temp emission
was re-verified byte-identical at baseline (md5
`5d408bf1…` reproduced exactly). Layering: **all three
sci side; no esa-side fix surface; this gate hands
over the evidence packages only.** muse #41202 accepted
this and registers the (cxli) fix surface separately
on the plugin/std side.

### T1 — a_temp (sci side)

- Sample (`/media/vdb/beacon-erlang-trial/a_temp.erl`,
  md5 `736cefa030556da265815d51d513bba3`, full text in
  PLAN §2.2): `c2f(C) -> C * 9 / 5 + 32`; `convert`
  filters `c2f(H) > 70`; `main()` prints
  `convert([0,10,20,25,30,37,100])`.
- Actual: EMIT rc=0 (.sla md5 `5d408bf18263bfbf8ef7bd3a92746f0d`,
  45 lines; `.sla` carries `@import "sa_std/fmt.sai"`
  and `println("[{},{},{},{}]", ...)`; the string
  `sa_fmt_f64_shortest` occurs 0 times in the full
  .sla); SLA-TEST rc=0 (`test result: ok. 1 passed`);
  BUILD-EXE rc=1: `.sa` 332 lines, `tmp_123 = call
  @sa_fmt_f64_shortest(tmp_122)`, trap UnknownRegister
  1007, `"callee is not declared"`, register tmp_123;
  no exe produced.
- Expected: BEAM rc=0, `[77.0,86.0,98.6,212.0]` (==
  golden-a.txt).
- Layering: sci side. esa emits legally (emit/test
  rc=0, no reference to the missing symbol); the
  failing symbol is introduced by the plugin lowering
  (§6.4).

### T2 — dual_float_ret (sci side)

- Sample (`/media/vdb/erlsa/exam/dual_float_ret/
  dual_float_ret.esa`, md5
  `11cc23504fd038fd07f1cc3ca6110178`, full text in
  PLAN §2.3): G45 pair 2 (F64,Dual) passthrough;
  `k(X) -> X`; main prints `k(1.5)`, `k(foo)`,
  `k(2.5)`.
- Actual: EMIT rc=0 (.sla md5
  `963f0ec71b19ccd8d0d31c277e6fa78a`, 37 lines;
  `println("{}", t1.f)` / `println("foo")` /
  `println("{}", t4.f)`; `sa_fmt_f64_shortest` 0
  times); SLA-TEST rc=0; BUILD-EXE rc=1: `.sa` 40
  lines, `tmp_6 = call @sa_fmt_f64_shortest(tmp_5)`,
  trap 1007 `"callee is not declared"`, register
  tmp_6; no exe produced.
- Expected: BEAM rc=0, `1.5` / `foo` / `2.5` (==
  golden.txt).
- Layering: sci side (same mechanism as T1, §6.4).

### T3 — dual_atom_ret (sci side)

- Sample (`/media/vdb/erlsa/exam/dual_atom_ret/
  dual_atom_ret.esa`, md5
  `73136f6f88f53c7d07a4032bd18c030d`, full text in
  PLAN §2.4): G45 pair 3 (Atom,Dual) passthrough;
  `k(X) -> X`; main prints `k(1.5)`, `k(foo)`,
  `k(bar)`.
- Actual: EMIT rc=0 (.sla md5
  `48692cc7a37141c76c36fca667761804`, 37 lines;
  `println("{}", t1.f)` / `println("foo")` /
  `println("bar")`; `sa_fmt_f64_shortest` 0 times);
  SLA-TEST rc=0; BUILD-EXE rc=1: `.sa` 40 lines,
  `tmp_6 = call @sa_fmt_f64_shortest(tmp_5)`, trap
  1007 `"callee is not declared"`, register tmp_6;
  no exe produced.
- Expected: BEAM rc=0, `1.5` / `foo` / `bar` (==
  golden.txt).
- Layering: sci side (same mechanism as T1, §6.4).

### 6.4 Attribution re-check (G48 HANDOVER, freshly re-verified at PLAN time)

- String counts (fresh): pinned plugin libsla.so
  `sa_fmt_f64_shortest` 3 times; sa binary 0 times;
  libsa_std.so 0 times.
- libsa_std.so exports (nm -D, fresh): only `T
  sa_fmt_f64` and `T sa_fmt_f64_into`; no
  sa_fmt_f64_shortest.
- fmt.sai declarations (fresh):
  `/media/vdb/r3base-008e66ff/sa_std/fmt/fmt.sai:5`
  `@extern sa_fmt_f64(value: f64, precision: u32) ->
  u64`; `:11` `@extern sa_fmt_f64_into(...)`;
  no sa_fmt_f64_shortest declaration.
- Mechanism (closed by measurement): esa's .sla only
  emits `println("{}", <f64>)` and `@import
  "sa_std/fmt.sai"`, never referencing the missing
  symbol → sa-test rc=0 proves the .sla self-consistent
  → the plugin lowering expands that println into an
  @sa_fmt_f64_shortest call (the string exists only in
  the plugin) → build-exe finds the symbol neither
  declared nor exported → trap 1007.
- Conclusion: all three sci side; no esa-side fix
  surface; this gate hands over the evidence packages
  only.

### Registered remainders (not taken, for later gates)

- q_dual_arith_atom (EXE 117 PANIC 501) / q_dual_orelse
  (EXE 119 PANIC 503): not taken per PLAN and muse
  #40998 (sa runtime semantics); layering in G50 PLAN
  §2.4 (slice_mat.rs:651 `dual_arith_operand`, G27 B
  design guard, no expression-level catchable error
  channel in sa). Freshly re-verified unchanged in
  this gate's census.
- a_temp, dual_float_ret, dual_atom_ret: wait on the
  Kit/plugin side (@sa_fmt_f64_shortest plugin defect;
  HANDOVER filed with G48, muse registered and queued
  after SEC; muse #41202 registers the (cxli) fix
  surface separately on the plugin/std side). Evidence
  packages are in §6 above.
- lit.rs sla_literal F64/Atom empty-list arms (static
  value path, no live probe in this gate's shapes):
  still registered, not taken.
- Tri atom @test, hetero F64 bit: scope unchanged,
  still registered.
- expr.rs now sits at 376 (324 lines of headroom);
  expr_binop.rs at 333. lib.rs at 699 and list_eq.rs
  at 700 — split before the next change to either.
  cases.rs at 688 (12 lines of headroom); the G46/G47
  precedent moves blocks to cases_late.rs when the cap
  binds (cases_late.rs now 130).

## 7. Evidence index

- PLAN-gate51.md: 337 lines, md5
  `e1a1ab71b11186f9aad1da7291b96ddf`, commit `e026ce1`.
- Implementation commit `95d1a90` (expr.rs −322,
  expr_binop.rs +333 new, lib.rs +3/−3; 3 files,
  +335/−325).
- Split script `/media/vdb/g51-impl/g51-split.py`
  (local copy
  `~/workspace/goals/25027/hidden_files/g51-split.py`):
  boundary assertions + read-back verification; box run
  md5s match the local dry run exactly.
- Baseline runner: PID 902791 (15:43:12–16:28:18 CST,
  G51_BASELINE_DONE); progress
  `/media/vdb/g51-impl/progress.txt`; baseline exam log
  `/home/ctyun/g51-exam-baseline.log` (236/3, 65/65);
  baseline census log `/home/ctyun/g51-census-baseline.log`
  (142/142/142/140, MISMATCH 0, 855 lines).
- .sla snapshots: `/media/vdb/g51-impl/sla-before-
  exam.txt` (236 files) + `sla-before-census.txt`
  (142 files) + `sla-before-extra.txt` (4 files:
  probe-a_temp/b_actor/c_bits + shared gen/main.sla);
  after-files `sla-after-*.txt` (+ `.norm`); both
  diffs clean (`G51_SLA_EQUIVALENCE_OK` 17:20:00,
  `G51_SLA_EQUIVALENCE_EXTRA_OK` 17:20:01).
- Exam log `/home/ctyun/g51-exam-full.log`: md5
  `86687d1561ac5332f46214b817e5ab78`, 325 lines.
- Census log `/home/ctyun/g51-census.log`: md5
  `ca8eb1c8e7c94aab00e36381bceb4de6`, 855 lines.
- Cross log `/home/ctyun/g51-cross.log`: md5
  `c0d4f745d8ac1abb35a47663c7b8dd3b`, 66 lines.
- Bench48 log `/home/ctyun/g51-bench48.log`: md5
  `f7ace5745710522a584eb912ab9cf6d1`, 82 lines.
- Bench log `/home/ctyun/g51-bench.log`: md5
  `a4451611667563a269b76ad0edf1df6c`, 55 lines.
- `bench/results.tsv`: md5
  `bf0ec9988195bafaca05014db639a70b`, 49 lines.
  `cross/results.tsv`: md5
  `988675f1059210b49b3d602f4bca1fe7`, 55 lines.
- Cargo build logs `/home/ctyun/g51-cargo-build.log`:
  md5 `403ce0c3952f25dfcb438508a1840244`;
  `/home/ctyun/g51-cargo-build-debug.log`: md5
  `486433e28be88d88080c086356a84a21`.
  Split-build log `/home/ctyun/g51-split-build.log`
  (release_rc=0, debug_rc=0, 0 warnings).
- Pin 87b451bc: md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B,
  verified at gate start (15:38), at the split
  (16:31), and at acceptance end (17:30).
- Acceptance runner: PID 1087706 (16:34:39–17:30:39
  CST, G51_ACCEPT_DONE); progress
  `/media/vdb/g51-impl/progress.txt`.
- Trio probe files: `/media/vdb/g51-impl/probe-
  {a_temp,b_actor,c_bits}-before.sla` (a_temp md5
  `5d408bf1…`, == PLAN §2.2) and `-after.sla`
  (byte-identical); `.esa` inputs in the same dir;
  local copies `~/workspace/goals/25027/hidden_files/
  g51-{a_temp,dual_float_ret,dual_atom_ret}.sla`
  (PLAN-time, == §6 md5s).
