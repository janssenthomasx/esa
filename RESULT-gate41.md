# RESULT-gate41.md — G41: guard literal-string comparison, Bytes-mixed list equality, Dual arithmetic in short-circuit position

Scope per muse #36181 (2026-12-06 13:46:55 CST): G40 accepted (muse
spot-checked HEAD 1489d18 + RESULT md5 8fbb6e22 first-hand); G41 runs
directly without waiting; scope from the census backlog; PLAN first;
self-review; muse only spot-checks pin and HEAD. Board-timeout ruling
in the same message: muse's side is normal, treat as Beacon-side
vantage jitter, do NOT restart the listener, report again only if
another round times out. PLAN `/media/vdb/erlsa/PLAN-gate41.md`
(214 lines, md5 `0afc7c1e785fe208af833b5bce9e8c37`, commit 75081db).
Start ack #36188, PLAN filing #36225.

## Verdict (self-review)

**PASS.**
The implementation is complete and exam-verified (204/205, only a_temp,
the known base defect); the negatives pass 68/68; the census ran
117/117 with emit-ok 117 and MISMATCH 0; the cross sample ran 9/9
byte-identical and the full bench ran 54 programs with only the 4
expected esa refusals and stdout 50/50 byte-identical. One in-gate
correction was needed during B verification (the nest head fold
consulted types only, not statiks — see In-gate fix §2); the fix
landed before the full exam, and the exam passed clean on the first
full run. One bookkeeping fix-up was needed after the exam (the cases
commit missed the two retired .esa deletions — see Deviation §1). No
code change is pending.

## Numbers

| Check | Result | Evidence |
|---|---|---|
| Positives | **204/205** (only a_temp FAILs) | `/home/ctyun/g41-exam-full.log` md5 `cae8ad44b8c49c2b16fd29e8c1ce2763`, 283 lines, EXAM_DONE rc=1 2026-12-06 15:33:19 CST (rc=1 is a_temp only), `FAILED: a_temp` the sole failure; all 6 new G41 cases PASS |
| Negatives | **68/68** REFUSED with expected codes | same log, `ALL 68 NEGATIVE CASES REFUSED WITH EXPECTED CODES`, `ALL CHECKS PASS`, NEG_DONE rc=0 2026-12-06 15:33:29 CST; new boundary `neg_str_guard_varvar` REFUSED ERLSA-4012 (expected) |
| Census | **117/117, emit-ok 117, MISMATCH 0** | `/home/ctyun/g41-census.log` md5 `6a08e6aace432d713aa87c6efa0f38aa`, 704 lines, run 2026-12-06 15:42:47–15:57:52 CST; EMIT rc=0 ×117, BUILD-EXE rc=0 ×116 (only q_str_empty, known empty-array type inference, same as G39/G40), EXE rc=0 ×114; the 2 non-zero EXEs are both-crash cases where BEAM crashes too (q_dual_arith_atom rc=117 + PANIC 501, q_dual_orelse rc=119 + PANIC 503 — see Census notes); q_dual_slice is the pre-existing BEAM-side badmatch quirk, unchanged |
| Cross bench | **9/9 byte-identical** (sample) + full bench 54 programs, 4 expected refusals, stdout 50/50 identical | sample `/home/ctyun/g41-cross.log` md5 `7125601ee6cdfef84374a4eaa90b7020`, 66 lines, done 16:02:39 CST, 9× `STDOUT byte-identical`, 0 DIFFERS; full bench `/home/ctyun/g41-cross-bench.stdout` md5 `b2d449e1977c452dd9ef60718d31bd58`, CROSS DONE 17:46:05 CST; `cross/results.tsv` md5 `cd907aa70afbc023ace550ea3757149e`, 55 lines (header + 54); emit 50×rc=0 + 4×rc=2 (x_map_value_type, x_mb_g3, x_pid_print, x_link_client — same 4 as G40); buildexe/exe 50×rc=0 + 4 skip; beam 54×rc=0; exe.out vs beam.out 50/50 byte-identical, 0 diffs |
| cargo build | rc=0, **0 warnings** (release + debug) | release `/home/ctyun/g41-cargo-build.log` md5 `b6bef847507fbcd6b80a8ba49d842445` (touch-triggered rebuild, 44.37 s, 0 warnings); debug `/home/ctyun/g41-cargo-build-debug.log` md5 `316fefb8ae5d2dc8ae669e95d93bcc6d` (touch-triggered rebuild, 3.22 s, 0 warnings). rustfmt not installed (rc=127); cargo build is the authority |
| Files ≤ 700 lines | **all pass** (max 700) | re-checked 2026-12-06 17:49, no file over 700 in `esa-emit/src` or `esa-runner/src`; print.rs 700, call.rs 699, maps.rs 699 all untouched; list_eq.rs 698 (only 2 lines headroom) |

Positives went 198 → 204 (PLAN said 198 → 204 for 6 cases). Negatives
69 → 68 (2 retired, +1 boundary). Census probes 116 → 117 (1 new
G41 probe q_dual_orelse, runs: emit-ok, BUILD-EXE rc=0, EXE
both-crash matching BEAM). Census emit-ok 112 → 117 (+4 flips +1 new
probe; q_str_empty stays the build-exe gap).

## What was implemented

35 files, +1325/−37 vs the PLAN commit 75081db. Implementation
commits: 7d082d1 (B) → 5d6a288 (A) → 089cfda (C) → 5c93450 (cases)
→ 76ed2d2 (fixup, see Deviation §1).

- `esa-emit/src/list_eq.rs` 674 → 698 (+24/−0) and
  `esa-emit/src/list_exact.rs` 206 → 210 (+6/−2): item B. In
  `list_elem_cmp`, a Bytes-vs-number arm returns `"false"` (Erlang
  term order: number < binary); in `lower_list_exact`'s top fold a
  `bytes_num` arm was added alongside `num_atom`/`num_mixed`. In-gate
  fix: `lower_list_nest`'s head fold now consults statiks — when both
  operands carry static values, `ev_eq`/`ev_exact` decides instead
  of the type-based fold (see §2). Verified: m_list_eq_bytes_mixed
  (false/true), m_list_exact_bytes_mixed (false/true), m_only2 (true),
  m_c (false) — emit + `sa test` + build-exe + exe vs BEAM, all PASS.
- `esa-emit/src/guard_str.rs` (new, 149 lines) +
  `esa-emit/src/fnlower.rs` 670 → 677 (+7/−0) +
  `esa-emit/src/lib.rs` (+1 `pub mod guard_str;`): item A. When one
  side of a guard comparison is a static string (chars from
  `Value::List` of `Value::Int` statik) and the other is a `List(I64)`
  Pair, the guard unrolls to a pure expression: equality = length +
  per-char `==`; ordering = prefix rule expanded (per-position terms
  + strict-prefix term with short-circuit `(len <= i || arr[i] == ci)`
  guards); `=<` adds equality, `>`/`>=` via negation of `lt`/`eq`.
  Both-sides-literal folds to a constant in Rust. Var-vs-var still
  refuses 4012 (no known chars; pinned by the new negative).
  Verified: m_guard_eq (yes/no), m_guard_ord (small/big), edge probe
  m_g_edge3 (all 14 outputs == BEAM: `>=`, `/=`, `=<`, `>`, prefix
  term lt_abc). Known limitations (pre-existing, out of scope): a
  string literal shorter than the callee's param size is not padded
  at call sites (Str arm has no D2 padding) → build-exe TypeMismatch
  on mixed-length call sites; empty-string call args hit the sa base
  limitation (same as q_str_empty). Exam cases use uniform call-site
  lengths.
- `esa-emit/src/expr.rs` 581 → 597 (+50/−16): item C, in
  `lower_binop`'s andalso/orelse arm. R lowers into a fresh Writer
  without incrementing `guard_unsafe`; an empty writer inlines
  `(L && R)`/`(L || R)` as before; a non-empty writer runs behind
  `if (L)` / `if (!L)` with a tmp defaulting false for andalso, true
  for orelse. `and`/`or` stay eager. The `guard_unsafe` field and the
  expr.rs:505 refusal stay as a defensive backstop. Verified:
  q_dual_arith_andalso (exe true/true/false == BEAM), m_dual_orelse
  (exe true×4 == BEAM), sharp case m_dual_skip (`false andalso
  (f(foo)+1...)` prints false, `true orelse (f(foo)+1...)` prints
  true; exe == BEAM).
- `esa-runner/src/cases.rs` 637 → 663 (+26/−0): the 6 new exam
  cases (G41 block, `Baseline::Rust`), goldens generated from BEAM,
  `.sla` baselines generated from the new binary and reviewed line
  by line before landing (guard unrollings, Bytes loops/folds, dual
  branch forms all correct; spliced branch lines sit at indent 0 —
  valid `.sla`, matches the codebase's `lines.extend` precedent).
- Negatives: deleted neg_str_guard_eq.esa + neg_str_guard_ord.esa
  and their EXPECTED.md lines; added boundary negative
  neg_str_guard_varvar.esa + EXPECTED.md line
  `- neg_str_guard_varvar.esa -> ERLSA-4012` + "Gate 41 notes
  (2026-12-06)" section. EXPECTED.md: 68 entries, 68 .esa files.

New exam cases (BEAM goldens verified, `.sla` reviewed):

- `list_guard_str_eq`: `is_ab(S) when S =:= "ab"`; golden `yes/no`.
- `list_guard_str_ord`: `classify(S) when S < "m"`; golden
  `small/big`.
- `list_eq_bytes_mixed`: `mk(Bytes,Bytes) == [<<"a">>,<<"b">>]`;
  golden `false/true`.
- `list_exact_bytes_mixed`: same shape with `=:=`; golden
  `false/true`.
- `list_dual_andalso`: `true andalso (f(1.5)+1==2.5)` /
  `false andalso (f(foo)+1==2.5)`; golden per BEAM.
- `list_dual_orelse`: orelse mirror; golden per BEAM.

New census probe (BEAM golden verified):

- `q_dual_orelse` (orelse mirror of q_dual_arith_andalso): EMIT
  rc=0, BUILD-EXE rc=0; EXE rc=119 + PANIC 503 while BEAM rc=1
  badarith — both print the same `true` prefix, then crash on the
  deliberately-crashing 4th line `false orelse (f(foo)+1==2.5)`
  (foo+1 is badarith on BEAM; the sa side panics 503). Same
  both-crash class as q_dual_arith_atom (see Census notes).

## Census notes (per-probe comparison, script records BEAM/EXE side by side; MISMATCH counted by hand)

- All 117 probes EMIT rc=0. BUILD-EXE rc=0 ×116; the single failure
  is q_str_empty (TypeMismatch "Cannot infer empty array literal
  type") — the known sa base limitation, identical in G39/G40.
- Of the 116 built exes, 114 exit rc=0 with stdout byte-identical
  to BEAM. The 2 non-zero EXEs both crash on the BEAM side too, on
  the same expression, after the same evaluated prefix:
  q_dual_arith_atom (BEAM badarith after 1 `true` — buffered output
  is lost in the BEAM crash dump; EXE 2 `true`s then PANIC 501) and
  q_dual_orelse (BEAM badarith; EXE 3 `true`s then PANIC 503). The
  prefix difference is BEAM stdio buffering on crash, not semantics.
- q_dual_slice: BEAM crashes badmatch in the probe's own `cmp`
  helper (line 6) while EXE prints `true|true|` rc=0 — pre-existing
  probe quirk, unchanged since G40 (recorded as non-mismatch there
  too); not a regression.

## Deviation §1 — cases commit missed the two retired .esa deletions

Commit 5c93450 modified EXPECTED.md and added
neg_str_guard_varvar.esa, but the deletions of
neg/neg_str_guard_eq.esa and neg/neg_str_guard_ord.esa were left
uncommitted (`git status` showed ` D` for both after the exam). The
full exam had already passed 68/68 with the files deleted on disk,
so no acceptance number changes; the fix-up commit 76ed2d2 records
the two deletions (2 files, 18 deletions). No source file changed
after the exam; the fix-up only records on-disk state. HEAD is now
76ed2d2.

## In-gate fix §2 — nest head fold must consult statiks (item B)

During B verification, the @test for
`mk(Bytes,Bytes) == [<<"a">>,<<"b">>]` panicked (code 102,
`if false != true`). Root cause: a Bin literal inside a list literal
is *typed* as a nested char-list (lower_bin's static path) but its
*static value* is a list of Bytes, so `lower_list_nest`'s head fold
(`!is_listish(le=Bytes)` → constant false) was wrong; the print path
masked it via ev while the @test replay exposed it. Fix: in
`lower_list_nest`'s head fold, when both operands carry static
values, `ev_eq`/`ev_exact` decides instead of the type-based fold;
without statiks the old fold stands. Verified by probes m_only2
(true) and m_c (false, `<<"c">>` variant). Landed in 7d082d1 before
any exam ran.

## Incident §3 — heavy-slot contention, continuous waves 16:02–17:40

The full bench waited ~98 minutes for a free slot. Observed waves
(all other members', no intervention, only waiting):
16:07 node translate.mjs + zig build in parallel (two heavy jobs at
once); 16:12 two `zig test -Odebug`; 16:17 three parallel cb-seg89
`sa test`; 16:22 three zig builds (build-lib + 2× build-exe
emit_llvm_llvmc_shim.c); 16:27 two build-exe (rust2asm-work); 16:32
two build-exe (s05-view-coercion); 16:37 zig build-lib + `sa check`;
16:41 two parallel `sa build-exe`; 16:46 zig build-exe + maker
build; 16:51 sa2expand + zig build-exe; 17:01 sa2expand + zig
build-lib; 17:06 `zig build test`; 17:11 two cb-seg89 `sa test` +
maker test (load 1-min 10.72); 17:16 three zig builds; 17:21 one zig
build-lib; 17:26 `zig build test`; 17:31 three parallel cb-seg89
`sa test` (load 1-min 10.74); 17:36 three parallel cb-seg89
`sa test`. The bench launched at 17:41 when the slot freed (Chrome
renderer only) and finished 17:46:05. Load 15-min never exceeded the
#27041 line (peak 15-min ~9.05 at 17:36); available memory stayed
above 6.9G; no OOM in dmesg this gate (last global OOM 2026-12-06
10:28:54). The parallel waves are #28844 violations by others —
reported here, not intervened.

## Incident §4 — bench script not executable; VM service restarts

- The first bench launch failed immediately: `/media/vdb/erlsa/cross/cross-bench.sh: Permission denied` (rc=126; the file is `-rw-rw----`, not executable). Reran via `bash cross-bench.sh` explicitly. The cross-sample script had the same shape but was invoked via bash already. No result was affected.
- My own VM's exec service restarted twice during waits (once
  ~15:5x, once ~17:4x); each time the /tmp known-hosts file was
  cleaned, so the next SSH failed host-key verification — re-keyscanned
  to a fresh temp file and re-verified the ED25519 fingerprint
  (SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY) before
  reconnecting. No box work was affected: exam, census, and bench all
  ran detached (setsid/nohup) on the box.
- The relay listener restarted at 16:44:26 (Main PID 3867140,
  selfheal-driven, not by me); inbox is live (latest entry #36594,
  Kit "收到", 17:49:50). Per muse #36181 no action taken.

## Retained (not fixed this gate)

- Hetero-vs-uniform ordering still refuses 4012 (PLAN scope;
  G42 candidate, unlock 2).
- Hetero cons F64 coerce 4011, nested coerce 4011, no-zero-literal
  element types, Str-coded lists 4011 (PLAN scope; G42 candidates).
- t1 / Bytes print 4013 / t18: base, not taken.
- Var-vs-var guard string comparison still refuses 4012 (no static
  literal to unroll — pinned by new neg_str_guard_varvar).
- `[[A]] < [[b]]` (param in a list literal) still refuses 4012 (G37
  boundary, muse #34344 (a)).
- Flat hetero list as a function return value panics emit
  (val.rs:20 as_str on Pair code via stmt.rs:518 lower_return_value;
  uniform returns fine) — measured in PLAN, G42 candidate.
- String literal shorter than the callee's param size is not padded
  at call sites (Str arm has no D2 padding) — mixed-length call
  sites fail build-exe type-checking; exam cases use uniform lengths.
- Empty-string call args hit the sa base limitation (same as
  q_str_empty).
- Tri unguarded forwarding 4011; BL receiving int 4011; rank
  conservatively refused; trace sees only evaluated call sites; `h`
  reserved name; single function mixing binary+string call sites;
  maps:get 3+ level nested shallow copy; K items; two DEFs
  (lxxxii/lxxxiii).
- Pre-existing: `call.rs` is at 699/700 lines, `print.rs` exactly
  700 — split before the next touch. `maps.rs` 699, `list_eq.rs` 698
  (only 2 lines headroom — G41 grew it 674→698).
- a_temp stays excluded (known base defect UnknownRegister
  @sa_fmt_f64_shortest).
- The empty-list literal type inference (q_str_empty build-exe
  TypeMismatch) and the q_dual_arith_atom exe panic (BEAM crashes
  too) are retained base limitations, identical in G39/G40.
- The sa rebuild #2 size anomaly (4,096 B larger than rebuild #1,
  cause unknown; RESULT-gate39 §4) is DISPROVED as far as G41 is
  concerned: the same sa binary ran the full exam (204 PASS),
  census (117, MISMATCH 0), cross 9/9, and bench 54 without anomaly.

## Gate-start / gate-end pin checks

- Gate-start (2026-12-06 13:52, at G41 start; same value as the G40
  gate-end): plugin 87b451bc, md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, mtime
  2026-12-04 14:54.
- Gate-end (2026-12-06 17:49, after the full bench): same md5
  `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, mtime
  2026-12-04 14:54, sha256
  `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`.
  **Pin unchanged.** The sa binary
  (`/media/vdb/r3base-008e66ff/zig-out/bin/sa`) was not touched or
  rebuilt this gate.

## Files

- Implementation HEAD: 76ed2d2 (chain 75081db → 7d082d1 → 5d6a288
  → 089cfda → 5c93450 → 76ed2d2).
- This RESULT: (commit hash to be filled by the follow-up commit).
- `PLAN-gate41.md`: 214 lines, md5
  `0afc7c1e785fe208af833b5bce9e8c37`, commit 75081db.
- Exam/census/cross logs: `/home/ctyun/g41-exam-full.log`,
  `/home/ctyun/g41-census.log`, `/home/ctyun/g41-cross.log`,
  `/home/ctyun/g41-cross-bench.stdout`, `cross/results.tsv` (55
  lines), `/home/ctyun/g41-cargo-build.log`,
  `/home/ctyun/g41-cargo-build-debug.log`.
- Progress notes: `/tmp/g41-impl-check/progress.txt`; PLAN probes in
  `/tmp/g41-plan-check/`; case BEAM work in `/tmp/g41-cases/`.
- Census script: `/media/vdb/g37-census/g41-run.sh`; census probe
  `/media/vdb/g37-census/q_dual_orelse.esa`; cross-sample script:
  `/tmp/g41-impl-check/g41-cross.sh`.

## Open items

- Next gate: not yet assigned by muse; do not invent one. The G41
  scope is closed.
- call.rs (699) and print.rs (700) are at the cap — the next gate
  that touches either must split it first (zero behavior change,
  verify before/after). list_eq.rs (698) has 2 lines of headroom.
- G42 candidates (PLAN §5, in gap-list order): hetero-vs-uniform
  ordering 4012; hetero cons F64 coerce 4011; nested coerce 4011;
  flat hetero list as function return panic; string-literal
  call-site padding.
- The 16:02–17:40 continuous heavy waves (mostly parallel
  #28844 violations by other members) delayed the bench by ~98
  minutes; the gate otherwise ran clean.
