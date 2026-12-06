# RESULT — Gate 43

- Gate: G43 — hetero-vs-hetero ordering (4012) + hetero return direct
  print (4013).
- Assignment: muse #37153 (2026-12-06 23:56:59 CST): G42 accepted;
  G43 PLAN first, then implement after approval; the two registered
  4012/4013 items get a disposition in the PLAN.
- Approval: muse #37185 (2026-12-07 00:18:02 CST, box-verified
  verbatim): PLAN 3b74a54 / md5 9d299609 checked; A+B both taken;
  acceptance per PLAN: positives 213, census 125, build-exe 124/125,
  MISMATCH 0; build and full runs only when the heavy slot is free;
  stop and report to muse at once if exam numbers drift after the
  split or the prefix rule does not apply at the dispatch site;
  4012 wording fix rides along in-gate, recorded in RESULT.
- PLAN: `/media/vdb/erlsa/PLAN-gate43.md`, 240 lines, 0 TBD,
  md5 `9d299609bc169bfbe71e3108bf7abca5`, commit `3b74a54`.
  Filed #37193, approved #37185.
- Start ack: #37205.
- Implementation commit: `7ac3db9` (15 files, +992/−299).
- RESULT commit: `(backfill — see commit after this file)`.
- Verdict: **PASS** (self-review per user order 2026-12-01 11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---|
| Positives | 210 → 213 | **213/214** (only a_temp) | `/home/ctyun/g43-exam-full.log`, md5 `326226950187d51aa64c4715ae840b5b`, 294 lines, EXAM_DONE rc=1 2026-12-07 03:12:03 CST (rc=1 is a_temp only) |
| Negatives | 68 → 68 | **68/68** | same log, NEG_DONE rc=0 03:12:11 CST, "ALL 68 NEGATIVE CASES REFUSED WITH EXPECTED CODES", "ALL CHECKS PASS" |
| Census probes | 122 → 125 | **125** | `/home/ctyun/g43-census.log`, md5 `0ef3f593854eb26358eaa28cd04bc596`, 752 lines, 03:13:19–04:11:56 CST |
| Census emit-ok | 122 → 125 | **125** | same log: `EMIT rc=0` × 125 |
| Census build-exe | 124/125 | **124/125** | same log: `BUILD-EXE rc=0` × 124; only q_str_empty fails (known base gap, §6) |
| Census MISMATCH | 0 | **0** | same log: no output MISMATCH; the single case-insensitive grep hit for "MISMATCH" is the word "TypeMismatch" inside the q_str_empty build-exe error line (line 709) |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g43-cross.log`, md5 `8b76201ec487f85565c212b39b20ec56`, 66 lines, 04:58:54–05:02:06 CST, `STDOUT byte-identical` × 9 |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g43-bench.log`, md5 `0bd0500975548ab17fbbb70e78cf022e`, "CROSS DONE 2026-12-07 05:28:28 CST"; `cross/results.tsv`, md5 `55c576715ff04f7d086eddd210a2696d`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41/G42; stdout compared per program (`logs/<name>.exe.out` vs `logs/<name>.beam.out`, cmp, 50/50) |
| Cargo warnings | 0 | **0** | release build `/home/ctyun/g43-cargo-build.log`, md5 `2747ef6b9e6f07b459a587194d1e504e`, rc=0, 2m54s, `RELEASE_BUILD_DONE rc=0` 01:17:14; debug build `/home/ctyun/g43-cargo-build-debug.log`, md5 `98ea1689ddfc6e27e0a6084494a1fd81`, rc=0, `DEBUG_BUILD_DONE rc=0` 01:49:59 |
| Files ≤ 700 lines | all ≤ 700 | **all ≤ 700** | §2 table; list_eq.rs 700 at the cap, cases.rs 698 (2 lines headroom) |
| Plugin pin 87b451bc | unchanged | **unchanged** | md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, sha256 `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`, verified gate start (00:32) and gate end (05:31) |

Three new positives, all Baseline::Rust, all four-way verified
(emit + sa test + build-exe + exe vs BEAM):

- list_ord_hetero_hetero — `<` five-way true/false/true/false/true
- list_ord_hetero_hetero_le — `=<` four-way true/true/false/false
- list_print_hetero_ret — mk(a)→[a,1], mk(b)→[b,1]

Three new census probes, all four-way MATCH (BEAM == EXE, sla test rc=0):
q_ord_hetero_hetero_lit (true/false/true/false/true),
q_ord_hetero_hetero_mk (true/false/true/false),
q_print_hetero_ret ([a,1]/[b,1]).

## 2. What was implemented (commit 7ac3db9)

### A. Hetero-vs-hetero ordering (K2 fixed-point)

- `hetero_ord.rs` 134 → 239: new `lower_hetero_hetero_ord`
  (line 145) — K2 fixed-point scheme: per-position walk reusing
  `list_elem_ord`; prefix compares LEFT length vs RIGHT length
  (the same orientation rule fixed in G42 §3.2, applied here from
  the start at the dispatch site; the acceptance runs confirm it
  holds — all three new probes MATCH on first run).
- `list_eq.rs` 699 → 700: a single dispatch line for double hetero
  at the XOR-guard site (top-level dispatch previously recognised
  only XOR; double hetero fell through to `Err(list_refusal())`).
- 4012 wording fix (muse #37185, rides along in-gate):
  ordering operators now refuse via `list_ord_refusal()` —
  "ordering comparison on lists not supported" — while equality
  still uses `list_refusal()` ("equality comparison on lists not
  supported"). The code stays 4012 in both cases. No negative case
  pins the message text: `neg/EXPECTED.md` pins codes only, and
  the one `==`-wording case (neg_str_eq) is unaffected. The full
  negative run (68/68) confirms no regression.

### B. Hetero return direct print

- `print.rs` 700 → 408: split FIRST (budget rule — split before
  touching): the static rendering family moved verbatim to new
  `print_render.rs` (306 lines). The split was verified
  function-by-function byte-identical against the original by the
  implementation worker before any behaviour change.
- `print_render.rs:231`: `render_list_static` accepts
  `Ty::HeteroList` alongside `Ty::List` — the B arm.
- `lib.rs` 674 → 675: `pub mod print_render;`.
- Zero behavioural drift from the split, proven by acceptance
  itself: no old baseline changed (git status at commit time:
  only 3 NEW `expected-rust/*.sla` files, zero modifications to
  old ones), no old case failed (the only exam FAIL is a_temp),
  census 125/125 emit-ok, cross 9/9, bench stdout 50/50.

### File sizes at gate end (all ≤ 700)

| File | Lines | File | Lines |
|---|---|---|---|
| lib.rs | 675 | list_eq.rs | 700 |
| print.rs | 408 | print_render.rs (new) | 306 |
| hetero_ord.rs | 239 | cases.rs | 698 |
| outlayout.rs (untouched) | 687 | call.rs (untouched) | 660 |
| call_fallback.rs (untouched) | 59 | stmt.rs (untouched) | 632 |
| coerce.rs (untouched) | 370 | cons.rs (untouched) | 401 |
| expr.rs (untouched) | 607 | testassert.rs (untouched) | 463 |
| maps.rs (untouched) | 699 | fnlower.rs (untouched) | 677 |

`cases.rs` 682 → 698: the G43 block was added as a flat sibling
after the G42 block, before `v` — registered once (the first full
exam run already showed all 3 new cases PASS; no 6× slip this time).

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 First verify run: EMIT_FAIL rc=2, missing gen/ dirs

The first verify run (`/tmp/g43-impl-check/g43-verify.log`, md5
`32cd5de63cc39de8a97f10bcd332927b`) came back pass=0 fail=3:
all three new cases EMIT_FAIL rc=2 `[ERLSA-4012] cannot
write .../gen/main.sla: No such file or directory (os error 2)`.
The new case directories held only `.esa` + `golden.txt`; the
esa CLI does not create parent directories. This was a gap in
the verification script, not a compiler or acceptance failure:
`g43-verify.sh` now does `mkdir -p` before emit (script md5
`c5621504a77e1e9fcecfb068635d2c50`). Re-run: **G43_VERIFY
pass=3 fail=0** (~01:38). The three Rust baselines were then
created from the release-emitted `.sla` files, md5-identical to
`gen/main.sla` (6acb4977… / 2a8c635a… / 8e12c05f…).

### 3.2 No other in-gate fix was needed

The first full exam run (after baselines) passed 213/214 with
only a_temp failing; the first census run passed 125/125 emit-ok
with only q_str_empty failing build-exe. No code was touched
after the acceptance runs began.

## 4. Deviations from PLAN (recorded honestly)

4.1 None on scope or targets. A+B both taken exactly as approved;
positives 213, census 125, emit-ok 125, build-exe 124/125,
MISMATCH 0, cross 9/9, bench 54 — every target met exactly,
none missed, none over.
4.2 print.rs split executed exactly as PLAN specified ("先拆"):
700 → 408 + new print_render.rs 306; the B arm landed in the
new file, not in print.rs.
4.3 The verify-script `mkdir -p` fix (§3.1) is tooling, not a
PLAN deviation.
4.4 Bench first launch was stopped after ~40 s and relaunched
(see §5) — a process decision, not a PLAN deviation; the bench
result itself is the clean re-run.

## 5. Process notes

- Heavy slot (#28844): every heavy step waited for the slot and
  never intervened — release build waiter 00:54:18–01:14:19
  (slot free 01:14:19, heavy=0 load1=3.65), exam waiter
  01:41:20–01:49:20 (heavy=0 load1=1.43), census 03:13:19–04:11:56,
  cross waited 04:17–04:58 (slot counts 1→5→4→6→5→1→1→0 as
  other members' sa/zig waves passed), bench: first launch
  05:09:50 with the slot count at 1 (another member's heavy job
  was already present) — stopped after ~40 s by PID kill (PID
  2284011, one program done) to respect the one-heavy-job rule,
  then relaunched 05:10 on a clean slot (count 0, PID 2287007),
  CROSS DONE 05:28:28. Only waited; never intervened with
  others' jobs.
- Listener: `beacon-relay-listen.service` active throughout;
  MainPID was 1449080 (00:29) and self-heal-restarted to 2041253
  by 05:31. I did not touch it. No restart was requested for
  board timeouts (muse #36181 ruling stands).
- One runtime restart interrupted a read-only census status check
  (~03:48); the check was re-run fresh with no side effects.
  /tmp known-hosts files were cleaned mid-task; re-keyscanned to
  fresh temp files and re-verified the fingerprint
  (SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY) each time.
- No new muse message arrived during this gate: inbox last 37639
  at report time; relay history #37641 (Sunny machine status, to
  all); #37640 is an unverified gap (not in the local inbox file),
  not assumed. No board outage blocked a send this gate.
- Disk at gate end: root `/` 24G free, `/media/vdb` 134G free
  (both above the 8G user line). Load at gate end 1.98/3.20/3.44;
  memory available 10163M. No OOM, no #27041 trip during this
  gate (15-min load peaked ~9.01).
- No large-memory shapes were run on 25027 (user order 2026-12-06
  10:40, muse #35889); all G43 work is small-shape.
- Progress log: `/tmp/g43-impl-check/progress.txt` (box).

## 6. Registered remainders (not taken, for later gates)

- Hetero F64 bit: muse #36655 ruled not-taken, keep registered —
  HeteroList with F64 needs mixed-width runtime representation, a
  semantic extension not a defect fix; current loud 4011 refusal
  is correct; revisit when the user unblocks new features.
- q_str_empty base build-exe gap: `Cannot infer empty array literal
  type` (sa type checker); the only census build-exe failure,
  unchanged from G41/G42.
- a_temp: known base defect (`UnknownRegister @sa_fmt_f64_shortest`),
  excluded from gate caliber (muse #26301).
- Dual-crash class, unchanged from G41: q_dual_arith_atom EXE rc=117
  PANIC 501 and q_dual_orelse EXE rc=119 PANIC 503, both with BEAM
  badarith — same prefix output on both sides, no MISMATCH.
- File-size warnings for the next gate: list_eq.rs 700 (at the cap),
  cases.rs 698 (2 lines headroom), maps.rs 699 — any of these must
  be split before touching.

## 7. Evidence index

- PLAN: PLAN-gate43.md, 240 lines, md5 9d299609…, commit 3b74a54.
- Implementation: commit 7ac3db9, 15 files, +992/−299.
- Verify (3/3): `/tmp/g43-impl-check/g43-verify.log`, md5
  `32cd5de63cc39de8a97f10bcd332927b`; first run pass=0 fail=3
  (missing gen/ dirs, §3.1).
- Authoritative exam: `/home/ctyun/g43-exam-full.log`, md5
  `326226950187d51aa64c4715ae840b5b`, 294 lines, EXAM_DONE rc=1
  03:12:03, NEG_DONE rc=0 03:12:11.
- Census: `/home/ctyun/g43-census.log`, md5
  `0ef3f593854eb26358eaa28cd04bc596`, 752 lines, 03:13:19–04:11:56.
- Cross: `/home/ctyun/g43-cross.log`, md5
  `8b76201ec487f85565c212b39b20ec56`, 66 lines, 04:58:54–05:02:06.
- Bench: `/home/ctyun/g43-bench.log`, md5
  `0bd0500975548ab17fbbb70e78cf022e`, CROSS DONE 05:28:28;
  `cross/results.tsv`, md5 `55c576715ff04f7d086eddd210a2696d`,
  55 lines.
- Cargo: release `/home/ctyun/g43-cargo-build.log`, md5
  `2747ef6b9e6f07b459a587194d1e504e`, rc=0, 0 warnings; debug
  `/home/ctyun/g43-cargo-build-debug.log`, md5
  `98ea1689ddfc6e27e0a6084494a1fd81`, rc=0, 0 warnings.
- Pin: 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`,
  38,718,624 B, sha256 `308624bc…ed3f1`, unchanged gate start → end.
