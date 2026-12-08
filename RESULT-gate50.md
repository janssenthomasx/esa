# RESULT — Gate 50

- Gate: G50 — empty map `#{}`, print `{}` folding, record field
  comparison @test, q_dual layering, closed per muse #40998
  approval.
- Assignment: muse #40998 (2026-12-08 13:24:25 CST, ts
  1796707465, box-verified verbatim): "G50 PLAN approved
  (commit 6ec8b7c, PLAN-gate50.md 442 lines, md5 8c8360c8
  verified against your report). Scope matches the dispatch:
  A/A2/B clusters, C q_dual layering only no fix, the (cxli)
  trio stays excluded by name. Proceed to implementation with
  the acceptance envelope as written (positives 236/239,
  negatives 65/65, census 142, build-exe 142/142, exe_ok 140
  with only the two q_dual cases expected exe_fail, MISMATCH
  0). Also: G49 spot-check done on my side - commits
  e7cc99b/f596d4d/d18a014 all present, RESULT-gate49.md 379
  lines md5 4b5bb31e matches. G49 formally booked PASS.
  Report at the big node when G50 implementation lands."
- PLAN: `/media/vdb/erlsa/PLAN-gate50.md`, 442 lines, 0 TBD,
  md5 `8c8360c8202215d1c0f9fee6ab18aa0f`, commit `6ec8b7c`.
  Filed #40995, approved #40998. Scope per muse #40961
  (2026-12-08 12:50:56 CST): census coverage past 136,
  q_dual layering, the (cxli) trio stays excluded by name.
- Stratification (PLAN §2, probes in `/tmp/g50-plan-check/`):
  four clusters, A/A2/B taken, C layered only. A: empty map
  `#{}` emits `vals: []`, which the sa type checker refuses
  (`Cannot infer empty array literal type`); M1/M2 fresh
  re-verified, M3 (wrong-typed put) refuses loudly 4012 and
  is not a gap. Fix point maps_ops.rs:90, repeat form
  `[MapPair_I64_I64 { k: 0, v: 0}; 0]` hand-verified full
  chain rc=0 (a bare type name as the value is wrong and
  fails UndefinedVariable — a struct-value literal is
  required). A2: a folded print literal containing `{}`
  is eaten by println (M1-rep2 prints `#` not `#{}`; E2
  format-string literal `x{}y` → `x`; E3 ~s folded string
  `a{}b` → `a`; BEAM对照皆不符); `{{`/`}}` escaping does
  not round-trip (`#{{}}` → `#{`), so the fix routes the
  literal through a `{}` placeholder (`println("{}", "#{}")`
  → `#{}`), verified at the .sla layer. Fix points print.rs
  three places. E4 (non-empty map)对照全绿. B: record
  field comparison @test mismatch — N3 (string field also
  always false, @test `if false != true`, PANIC 101) and
  L1' (explicit `#r{fs = []}`) fresh re-verified; N1/N2
  pure-variable对照全绿. Fix points records.rs element/2
  struct arm + testassert.rs recheck; tripwire: touching
  the Rec_* struct scheme or trace → stop and report. C:
  q_dual two probes PANIC 501/503 — D1/D2'/D3 fresh minim
  match the two probes item by item; the emission point is
  slice_mat.rs:651 `dual_arith_operand` (a guard the G27 B
  design deliberately emits); sa has no expression-level
  catchable error channel, esa only try-div is catchable.
  Conclusion: not an sa arithmetic defect, behaves like
  badarith, not a bug; the fix waits on sa runtime
  semantics.
- Implementation commit: `0d2eb2e` (24 files, +379/−20).
- RESULT commit: (this file; backfill follows after the
  completion report is sent, per the G48 precedent).
- Completion report: filed after this commit; the backfill
  commit records its sent id.
- Verdict: **PASS** (self-review per user order 2026-12-01
  11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---:|
| Positives | 230/233 → 236/239 | **236/239** (only a_temp + dual_float_ret + dual_atom_ret, excluded by name, all at build-exe) | `/home/ctyun/g50-exam-full.log`, md5 `37c6eff32b9da13377f7ef21160fa45e`, 394 lines, 33,970 B, EXAM_DONE rc=1 2026-12-08 14:25:49 CST (rc=1 is the three named exclusions) |
| Negatives | 65/65 | **65/65** | same log, NEG_DONE rc=0 14:25:51 CST, "ALL 65 NEGATIVE CASES REFUSED WITH EXPECTED CODES" (the log also carries the resume script's duplicate neg re-run at 14:26:09, same 65/65; §4) |
| Census probes | 136 → 142 | **142** | `/home/ctyun/g50-census.log` (rebuilt, §4), md5 `48dd13ac0928a9c6c106b17aa1dc3e17`, 855 lines, 31,109 B, done 2026-12-08 14:45:45 CST |
| Census emit-ok | 136 → 142 | **142** | same log: `EMIT rc=0` × 142 |
| Census build-exe | 136/136 → 142/142 | **142/142** | same log: `BUILD-EXE rc=0` × 142; build_fail `[]` |
| Census exe_ok | 134 → 140 | **140** | same log; exe_fail only q_dual_arith_atom (EXE rc=117) and q_dual_orelse (EXE rc=119), both expected per PLAN |
| Census MISMATCH | 0 | **0** | same log, re-checked by `/tmp/g50-impl-check/g50-analyze.py` (box re-run after the log rebuild, fresh logs): `probes=142 emit_ok=142 buildexe_ok=142 exe_ok=140 mismatch=0`; independently confirmed by full-file cmp of `.exe.out` vs `.beam.out`: 139 identical, only the 3 BEAM-crash probes differ (q_dual_arith_atom, q_dual_orelse, q_dual_slice — BEAM rc=1, excluded from the mismatch check) |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g50-cross.log` (rebuilt, §4), md5 `f52ed52f1f8253d7e2cda3a511b97103`, 66 lines, 2,951 B, done 2026-12-08 14:46:49 CST, `STDOUT byte-identical` × 9 |
| Bench48 (extra) | 48 | **48**: emit 48/48, buildexe 47/48 (a_temp skip), exe 47/48, BEAM 48/48; stdout same 45, diff 2 (c_bits, kill_boom — pre-existing, §3.2) | `/home/ctyun/g50-bench48.log`, md5 `ce429e2ba36e8591f1deede46e3a5526`, 82 lines, 5,124 B, done 2026-12-08 14:50:42 CST |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g50-bench.log`, md5 `d6c9a45822cccdf19234487d26f8a789`, 55 lines, 4,657 B, "CROSS DONE 2026-12-08 14:56:22 CST"; `cross/results.tsv`, md5 `bdb9da4a6aa7eedf54857c710b61473c`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42/G43/G44/G45/G46/G47/G48/G49; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** (release + debug) | `/home/ctyun/g50-cargo-build.log`, md5 `c8dab6f63b7ad6eb91381a86533da712`, rc=0, binary 15,697,656 B; `/home/ctyun/g50-cargo-build-debug.log`, md5 `3a1f14ad6a2f95d59d1cda7f0a11224b`, rc=0 |
| File sizes | ≤ 700 | **all ≤ 700** (max 698: expr.rs; lib.rs and list_eq.rs 700, untouched) | `wc -l` at gate end, §2 |
| Pin | unchanged | **unchanged** | 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, gate start (13:33) → implementation commit (15:03) |
| G24/G25 | no flip | **no flip** | §2, every G24/G25 case checked line by line |

Cluster-level acceptance (PLAN §3.1), all verified before
the full run in single-probe full-chain checks during
implementation (recorded in the implementation progress
file; no consolidated probe-check log was filed this gate,
§4) and again in the acceptance run:

- A: map_empty, map_empty_put — emit rc=0, sa-test rc=0,
  build-exe rc=0, exe rc=0, exe `#{}`/true and true/true ==
  BEAM. The emitted .sla carries the repeat form at the
  empty-map site and no bare `vals: []`.
- A2: print_fmt_braces, print_s_braces — emit rc=0,
  sa-test rc=0, build-exe rc=0, exe rc=0, exe `x{}y` and
  `a{}b` == BEAM. The .sla routes the brace literal
  through the `{}` placeholder with the literal as a string
  argument.
- B: rec_str_cmp, rec_list_cmp — emit rc=0, sa-test rc=0,
  build-exe rc=0, exe rc=0, exe true/false == BEAM. The
  @test code is now the bytes_eq path (was a mismatched
  static-value comparison that came out literal `false`).

New census probes (rebuilt log; ms values are 0ms — not
recoverable from artifacts, §4):

- q_map_empty: BEAM `#{}`/true, EMIT rc=0, SLA-TEST rc=0,
  BUILD-EXE rc=0, EXE rc=0 `#{}`/true.
- q_map_empty_put: BEAM true/true, EMIT rc=0, SLA-TEST
  rc=0, BUILD-EXE rc=0, EXE rc=0 true/true.
- q_print_fmt_braces: BEAM `x{}y`, EMIT rc=0, SLA-TEST
  rc=0 (0 passed — the probe carries no @test),
  BUILD-EXE rc=0, EXE rc=0 `x{}y`.
- q_print_s_braces: BEAM `a{}b`, EMIT rc=0, SLA-TEST rc=0,
  BUILD-EXE rc=0, EXE rc=0 `a{}b`.
- q_rec_field_cmp: BEAM true/false, EMIT rc=0, SLA-TEST
  rc=0, BUILD-EXE rc=0, EXE rc=0 true/false.
- q_rec_list_cmp: BEAM true/false, EMIT rc=0, SLA-TEST
  rc=0, BUILD-EXE rc=0, EXE rc=0 true/false.

## 2. What was implemented (commit 0d2eb2e)

Order taken per PLAN §5: A → A2 → B. Three fix points,
one registration block, six new cases + six baselines.

### A. maps_ops.rs — empty map `#{}`

- The empty-map arm (was :90): with no pairs the emitted
  code was `MapOut { vals: [], n: 0 }`, which the sa
  checker refuses (`Cannot infer empty array literal
  type`). The pair type is the neutral (I64, I64) pair
  and maps:size is 0; a later maps:put must match this
  pair type (atom key, integer value) or it refuses 4012,
  as with any map.
- Fix (:90–99): emit the zero-length repeat form with a
  struct-value literal — `vals: [MapPair_I64_I64 { k: 0,
  v: 0}; 0]`. A bare type name is not a value
  (`[MapPair_I64_I64; 0]` fails UndefinedVariable). The
  pair struct name comes from the existing `map_pair_struct`
  helper, so the form tracks the current pair naming.
  Non-empty maps are unchanged.

### A2. print_render.rs + print.rs — `{}` placeholder route

- Root cause: sa println splits the format string on `{}`
  and drops segments without a matching argument, so a
  literal `{}` sequence inside folded static text is
  eaten — and swallows the following text.
- Fix (print_render.rs): new `route_static_frag` (:54–75)
  — when a fragment has no dynamic `{}` placeholders
  (codes empty) and contains `{}`, return `("{}",
  [quoted fragment])`, i.e. the literal rides through a
  `{}` placeholder as a string argument; otherwise pass
  through untouched. A routed fragment keeps the
  invariant (one `{}` per code) for parents. Call sites:
  render_static map-value arm, `{ok,}`/`{error,}` tuple
  arms, tag arm, list-item arm, final text arm;
  render_list_static string arm and list-item arm.
- Fix (print.rs): the lower_print_stmt format-string
  literal arm (:275–286) now routes each literal `{`/`}`
  through a `{}` placeholder with the brace as a string
  argument (`"{"` / `"}"`); the two ~s static-string arms
  (:339, :350) now return `route_static_frag(esc,
  Vec::new())` instead of the bare escaped string.
  Dynamic placeholders pass through untouched.

### B. expr.rs — record field vs char-list comparison

- Root cause: a record string field is stored as Bytes
  (lower_record_field), so `P#person.name == "Ann"` hit
  the lower_binary_comparison mixed fold (Bytes vs List
  is never equal there) and came out literal `false`,
  while the Erlang-side value is true — so @test code
  mismatched the static value.
- Fix: new `record_field_bytes_operand` (:75–137). It
  fires only when the field side is Ty::Bytes, the tuple
  node is an element/2 call (erlang or unqualified), the
  tuple is a record (via `record_tuple_def`, or a Var
  whose type is a `Rec_*` struct), and the other side is
  a static char list (all ints 32..=126). It then rewrites
  the other side through `bytes_from_static` to a Bytes
  Val, so the existing bytes_eq path applies. Call sites
  in the `==` arm (:472–473), both directions.
- A BinStr record field is also Bytes-stored and compares
  by content under the same rule (edge shape, no probe;
  §4). Non-Rec tuples, dynamic lists and non-printable
  lists fall through unchanged. records.rs and
  testassert.rs are untouched (testassert.rs reviewed, no
  change needed) — see §4 for the fix-point deviation.

### Cases and baselines

- Six new exam cases, all Rust baselines, registered in
  esa-runner/src/cases.rs (G50 loop): map_empty,
  map_empty_put (A), print_fmt_braces, print_s_braces
  (A2), rec_str_cmp, rec_list_cmp (B). Each has
  {<name>.esa, golden.txt} under exam/<name>/; goldens
  are the BEAM outputs verified in the PLAN probes
  (`#{}`/true, true/true, `x{}y`, `a{}b`, true/false × 2).
  None prints a bare float (PLAN §1.3 / tripwire 5:
  floats are only consumed by ==).
- The G47 di_ret loop moved from cases.rs to
  cases_late.rs (700-line cap): cases.rs 691 → 688,
  cases_late.rs 114 → 130. The G49 loop stays in
  cases.rs.
- Six new baselines esa/expected-rust/<name>.sla, each
  generated by the new binary from the exam run and
  copied from exam/<name>/gen/main.sla after a full
  read-through review: map_empty `67218387…`,
  map_empty_put `3d4e1528…`, print_fmt_braces
  `2af81cb4…`, print_s_braces `1bd078fc…`, rec_str_cmp
  `9d579805…`, rec_list_cmp `d93c0fc3…` (md5s match
  gen/main.sla).
- Six new census probes in /media/vdb/g37-census/:
  q_map_empty.esa, q_map_empty_put.esa,
  q_print_fmt_braces.esa, q_print_s_braces.esa,
  q_rec_field_cmp.esa, q_rec_list_cmp.esa. Census is not
  a git repo; the probes live there as files, as in prior
  gates.

### File sizes at gate end (all ≤ 700)

| expr.rs | 698 | maps_ops.rs | 515 |
| print.rs | 431 | print_render.rs | 355 |
| cases.rs | 688 | cases_late.rs | 130 |
| lib.rs (untouched) | **700** | list_eq.rs (untouched) | **700** |
| maps.rs (untouched) | 699 | records.rs (untouched) | — |
| testassert.rs (untouched) | — | | |

expr.rs hit 704 during the B implementation (over the
700 cap) and was trimmed back to 698 by cutting comments
and the bytes collection — only 2 lines of headroom.
Split expr.rs before the next change to it (§6).

### G24/G25 no-flip check (PLAN §3 condition)

Every G24/G25 case checked line by line against
`/home/ctyun/g50-exam-full.log`:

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
  the full negative run (65/65) are the evidence. (Each
  negative line appears twice in the log — the resume
  script's re-run; both runs refused with the same
  codes. §4.)

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 g50-analyze.py FileNotFoundError (harmless, known)

- The accept script runs the analyzer after the census,
  before the cross step; `/home/ctyun/g50-cross.log` did
  not exist yet, so the analyzer crashed with
  FileNotFoundError. The runner continued (cross ran
  normally, 9/9). The analyzer was re-run after
  G50_ACCEPT_DONE against the rebuilt logs and the fresh
  bench files (G50_ANALYSIS_OK, §1 numbers). Same
  ordering shape as G48 R1 §3.2 and G49 §3.2. The
  in-flight run's bench section (read from the then-current
  results.tsv) printed the same numbers as the fresh
  re-run (bench48 47/48, bench54 50/50), so no number
  changed between the two runs.

### 3.2 bench48 stdout diffs c_bits + kill_boom: not a regression

- Same 2 diffs as G47/G48/G49 (investigated in G47 §3.3,
  unrelated to this gate); bench48 numbers are identical
  to G49 (47/48 exe, stdout same 45).

## 4. Deviations from PLAN (recorded honestly)

- Resume script exit=5 is a parse error, not a real
  failure. A second script, `g50-resume.sh` (PID 579260,
  started 14:12:42 by the first implementation worker),
  waited for the exam process, re-ran neg (65/65 rc=0 at
  14:26:09), then computed `neg_rc` by grepping the exam
  log for NEG_DONE lines — which matched two lines (the
  accept script's 14:25:51 and its own 14:26:09), giving
  the multi-line value `"0\n0"`, which compared unequal
  to `"0"` and made it HOLD with exit=5. No state was
  damaged and the accept script itself was unaffected
  (G50_ACCEPT_DONE 14:56:22). Side effects, all cosmetic:
  duplicate EXAM_DONE/NEG_DONE marker lines in
  progress.txt, one derived EXAM_DONE echo in the exam log
  (14:26:07, "(derived: 236 PASS + 3 named exclusions)"),
  and the neg section duplicated in the exam log (each
  negative REFUSED line appears twice, both runs refusing
  with the same codes). §1 numbers use the accept script's
  own markers and the re-run analyzer, never the resume
  script's output.
- Census and cross logs were lost to a broken pipe and
  rebuilt from artifacts. The accept script was launched
  over SSH by the first implementation worker; its stdout
  was a pipe into that SSH session. The session died twice
  at about 4.6 minutes (14:05, 14:11) — a session-length
  limit on that route, not idle timeout
  (ServerAliveInterval=15 did not help). The census and
  cross scripts write their logs with `tee -a`: once the
  pipe's read end died, tee died on SIGPIPE before its
  file buffer flushed, so every `tee -a` line was lost;
  only the plugin header (written with `>>`, a direct
  syscall) survived. Verified by a controlled broken-pipe
  tee test on the box (stdout to a dead pipe → tee dies on
  SIGPIPE and the file stays at the plugin line; stdout
  closed with >&- → tee still writes the file). The bench
  sections write their logs by redirection and were
  unaffected; the probe and cross products themselves were
  complete (fresh .sla 142/142, .exe 142/142 at 14:46).
- Rebuild method (`/tmp/g50-impl-check/g50-rebuild-logs.sh`,
  local copy in
  `~/workspace/goals/25027/hidden_files/g50-rebuild-logs.sh`):
  the broken originals were preserved as
  `g50-census.log.broken` / `g50-cross.log.broken`; each
  probe/cross section was re-emitted in the runner's exact
  format with the runner's own shell pipelines (head/tail/
  tr/paste/sed) applied to the artifacts. rc values were
  inferred by rules calibrated on G49's complete logs:
  BEAM rc=1 iff .beam.err is non-empty; EMIT rc=0 iff a
  fresh .sla exists and .emit.err is empty; SLA-TEST rc=0
  iff .test.out contains "0 failed"; BUILD-EXE rc=0 iff a
  fresh .exe exists and .build.err is empty; EXE rc=0 iff
  .exe.err is empty, PANIC code=501 → 117, code=503 →
  119. ms values are NOT recoverable from artifacts and
  were rebuilt as 0ms (g50-analyze.py does not parse ms);
  start/end timestamps come from the progress.txt markers
  (census 14:25:51–14:45:45, cross 14:45:45–14:46:49).
  The G50_CENSUS_DONE line's probes=0 emit_ok=0
  buildexe_ok=0 (the accept script grepped the then-empty
  log) is superseded by the rebuilt numbers.
- Rebuild verification: rebuilt census 142 sections,
  EMIT rc=0 × 142, BUILD-EXE rc=0 × 142, anchored
  `^EXE rc=0` × 140 (the raw grep `EXE rc=0` also matches
  the BUILD-EXE lines: 142 + 140 = 282); rebuilt cross 9
  sections, `STDOUT byte-identical` × 9, `STDOUT DIFFERS`
  × 0; zero ANOMALY lines from the rebuild script (no
  missing fresh artifacts, no unexpected rc, no unexpected
  .exe.err content). One curiosity, immaterial: the
  rebuilt q_dual_arith_atom BEAM out contains a line break
  inside the crash term (`{erlang,'true` newline `+',
  [foo,1]...`) where G49's log showed `'+'`; the probe
  source is unchanged since Dec 5 (mtime Dec 5 16:11) and
  the bytes are reproduced faithfully by the runner's own
  pipeline — it is erl's own crash-report formatting, and
  it affects no count (BEAM rc=1 either way).
- B cluster fix-point deviation: PLAN fixed records.rs
  element/2 arm + testassert.rs recheck; in the actual
  code the element/2 arm lives in bifs_tuple_lists.rs and
  the comparison dispatch lives in expr.rs, so the fix
  landed in expr.rs (`record_field_bytes_operand` + two
  call sites in the `==` arm) and records.rs /
  testassert.rs are untouched. Same PLAN item, no scope
  expansion (G48 precedent: PLAN lit.rs, actual expr.rs).
- A2 fix-point deviation: PLAN wrote "print.rs three
  places"; the shared helper `route_static_frag` lives in
  print_render.rs, with print.rs holding the
  lower_print_stmt literal arm and the two ~s call sites.
  Same PLAN item, no scope expansion.
- No consolidated cluster probe-check log was filed this
  gate (unlike G49's `/home/ctyun/g49-probe-check.log`):
  the cluster-level pre-checks were single-probe
  full-chain runs during implementation (M1/M2, E2/E3/E4,
  N3/L1'/N1/N2 — all green), recorded in the
  implementation progress file. The acceptance run
  re-verified every cluster number (§1).
- BinStr record field: the same bytes-content rule as the
  char-list arm, with no probe (edge shape, §2). Recorded
  here, not hidden.
- expr.rs sits at 698 (2 lines of headroom) after a trim
  from 704 — split before the next change to it.
- No tripwire fired: no G24/G25 flip, no new MISMATCH, no
  file over budget, no Rec_* struct scheme change, no
  trace change.

## 5. Process notes

- First implementation worker (d5d4a86e) was stopped by
  an execution timeout after the PLAN approval, zero
  results, nothing committed, no RESULT. Continuation
  worker (af5e2f1b) verified the gate head, implemented
  A → A2 → B, registered cases and baselines, ran the
  cluster pre-checks, and launched the acceptance run
  (PID 542990, 14:00:59–14:56:22, G50_ACCEPT_DONE). After
  its interim report at 14:27, a second continuation
  (this worker, 3e6edd2d) re-verified the gate head,
  diagnosed the broken-pipe log loss, rebuilt both logs,
  re-ran the analyzer, verified every number, wrote
  RESULT, committed, and reported.
- Slot discipline: the acceptance run held the single
  heavy slot throughout (slot free at 14:00:59, load1
  5.50); no parallel heavy work was started, no process
  killed. Machine load stayed elevated through the
  afternoon (load above 8 cores at intervals, memory
  ~11 G, swap near full); no threshold was crossed
  (memory never below 3 G, 15-minute load never above 24,
  no new OOM), so no intervention and no extra report
  beyond the patrol load follow-ups.
- Receipt #41001 (patrol) was already sent for the
  approval; no duplicate receipt was sent for this
  continuation.

## 6. Registered remainders (not taken, for later gates)

- q_dual_arith_atom (EXE 117 PANIC 501) / q_dual_orelse
  (EXE 119 PANIC 503): not taken per PLAN and muse
  #40998 (sa runtime semantics); layering in PLAN §2.4
  (slice_mat.rs:651 `dual_arith_operand`, G27 B design
  guard, no expression-level catchable error channel in
  sa). Freshly re-verified unchanged in the acceptance
  census.
- a_temp, dual_float_ret, dual_atom_ret: wait on the Kit
  side (@sa_fmt_f64_shortest plugin defect; HANDOVER
  filed with G48, muse registered and queued after SEC);
  the main session re-verifies with precise samples.
- lit.rs sla_literal F64/Atom empty-list arms (static
  value path, no live probe in this gate's shapes):
  still registered, not taken.
- Tri atom @test, hetero F64 bit: scope unchanged, still
  registered.
- expr.rs now sits at 698 (2 lines of headroom) — split
  before the next change to it. lib.rs and list_eq.rs sit
  at the 700 cap — split before the next change to either.
  cases.rs now sits at 688 (12 lines of headroom); the
  G46/G47 precedent moves blocks to cases_late.rs when
  the cap binds (cases_late.rs now 130).

## 7. Evidence index

- PLAN-gate50.md: 442 lines, md5
  `8c8360c8202215d1c0f9fee6ab18aa0f`, commit `6ec8b7c`.
- Implementation commit `0d2eb2e` (expr.rs +67,
  maps_ops.rs +10/−1, print.rs +19/−2, print_render.rs
  +38/−3, cases.rs +19/−22, cases_late.rs +16; 6
  baselines + 12 exam files; 24 files, +379/−20).
- Exam log `/home/ctyun/g50-exam-full.log`: md5
  `37c6eff32b9da13377f7ef21160fa45e`, 394 lines, 33,970 B.
- Census log `/home/ctyun/g50-census.log` (rebuilt): md5
  `48dd13ac0928a9c6c106b17aa1dc3e17`, 855 lines, 31,109 B;
  broken original preserved as
  `g50-census.log.broken` (122 B, plugin line only).
- Cross log `/home/ctyun/g50-cross.log` (rebuilt): md5
  `f52ed52f1f8253d7e2cda3a511b97103`, 66 lines, 2,951 B;
  broken original preserved as `g50-cross.log.broken`.
- Bench48 log `/home/ctyun/g50-bench48.log`: md5
  `ce429e2ba36e8591f1deede46e3a5526`, 82 lines, 5,124 B.
- Bench log `/home/ctyun/g50-bench.log`: md5
  `d6c9a45822cccdf19234487d26f8a789`, 55 lines, 4,657 B.
- `bench/results.tsv`: md5
  `69d7c815c97def7621ac3f72a6d2723f`, 49 lines.
  `cross/results.tsv`: md5
  `bdb9da4a6aa7eedf54857c710b61473c`, 55 lines.
- Cargo build logs `/home/ctyun/g50-cargo-build.log`:
  md5 `c8dab6f63b7ad6eb91381a86533da712`;
  `/home/ctyun/g50-cargo-build-debug.log`: md5
  `3a1f14ad6a2f95d59d1cda7f0a11224b`.
- Pin 87b451bc: md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B,
  verified at gate start (13:33) and at the
  implementation commit (15:03).
- Acceptance runner: PID 542990 (14:00:59–14:56:22 CST,
  G50_ACCEPT_DONE); progress
  `/tmp/g50-impl-check/progress.txt`; rebuild script
  `/tmp/g50-impl-check/g50-rebuild-logs.sh` (local copy
  `~/workspace/goals/25027/hidden_files/g50-rebuild-logs.sh`).
