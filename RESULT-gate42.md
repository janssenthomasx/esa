# RESULT — Gate 42

- Gate: G42 — hetero-vs-uniform ordering + nested coerce + cons F64 tail
  + literal-string call-site padding.
- Assignment: muse #36655 (2026-12-06 18:35:09 CST, box-verified verbatim):
  A+B+C all taken; hetero F64 bit ruled not-taken, keep registered,
  current loud 4011 refusal correct; revisit when the user unblocks
  new features.
- PLAN: `/media/vdb/erlsa/PLAN-gate42.md`, 291 lines, 0 TBD,
  md5 `d459c03ba95fe72c28e9d66b968902df`, commit `c32af83`.
  Filed #36654, approved #36655.
- Start ack: #36659 (sent by the first implementation worker; not resent).
- Implementation commit: `977517d` (42 files, +2175/−89).
- RESULT commit: TBD (backfilled after this commit lands).
- Verdict: **PASS** (self-review per user order 2026-12-01 11:59, muse #25996).

## 1. Acceptance

| Check | Target (PLAN) | Measured | Evidence |
|---|---|---|---|
| Positives | 204 → 210 | **210/211** (only a_temp) | `/home/ctyun/g42-exam-full2.log`, md5 `2aa003c50071fa42a03a9accdb57f8b2`, 291 lines, EXAM_DONE rc=1 2026-12-06 21:02:04 CST (rc=1 is a_temp only) |
| Negatives | 68 → 68 | **68/68** | same log, NEG_DONE rc=0 21:02:07 CST, "ALL 68 NEGATIVE CASES REFUSED WITH EXPECTED CODES", "ALL CHECKS PASS" |
| Census probes | 117 → 122 | **122** | `/home/ctyun/g42-census.log`, md5 `e857fa42b2e3c29b6ab0a7601ff33000`, 734 lines, 21:06:57–21:22:57 CST |
| Census emit-ok | 117 → 120 | **122** (over target by 2, see §4.4) | same log: `EMIT rc=0` × 122 |
| Census build-exe | 121/122 | **121/122** | same log: `BUILD-EXE rc=0` × 121; only q_str_empty fails (known base gap, §6) |
| Census MISMATCH | 0 | **0** | same log: `MISMATCH` × 0 |
| Cross sample | 9/9 | **9/9** byte-identical | `/home/ctyun/g42-cross.log`, md5 `ed954d08d47de4c6662df2e64dce7984`, 66 lines, 22:44:59–22:45:56 CST, `STDOUT byte-identical` × 9 |
| Full bench | 54 (50×rc=0 + 4 expected refusals) | **54: 50×rc=0 + 4×rc=2**, stdout **50/50 identical** | `/home/ctyun/g42-cross-bench.stdout`, md5 `b166eb0e7df476792c28487361caab14`, "CROSS DONE 2026-12-06 23:43:56 CST"; `cross/results.tsv`, md5 `b0b592b6a4eb9110a58ff322e04b999b`, 55 lines (header + 54); 4 refusals are exactly x_map_value_type, x_mb_g3, x_pid_print, x_link_client — the same 4 as G40/G41 |
| Cargo warnings | 0 | **0** | release build2 `/home/ctyun/g42-cargo-build2.log`, md5 `f44d667fa9caece1182484290f7d147d`, 41.20 s, rc=0; debug build2 `/home/ctyun/g42-cargo-build-debug2.log`, md5 `7511e1c5e111f75df9cf16fb3432247d`, rc=0; first builds also 0 warnings (`g42-cargo-build.log` md5 `265806ab968aa0697e36dcd38f96d39e`, `g42-cargo-build-debug.log` md5 `cd06648e8639c6861b9e472b976528d5`) |
| Files ≤ 700 lines | all ≤ 700 | **all ≤ 700** | §2 table; print.rs 700 and list_eq.rs 699 at the cap, both untouched except list_eq.rs +1 dispatch line |
| Plugin pin 87b451bc | unchanged | **unchanged** | md5 `f6880394e0a624e48fac67fe488f3b5f`, 38,718,624 B, sha256 `308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1`, verified gate start (18:58) and gate end (23:48) |

Six new positives, all Baseline::Rust, all four-way verified
(emit + sa test + build-exe + exe vs BEAM):

- list_ord_hetero_uni — true/false/false/true
- list_ord_hetero_uni_le — true/false/true/false
- list_mk_hetero_ret — false/true/true/true (pinned through ordering;
  direct print refuses 4013, §6)
- list_coerce_nested — `[[[19, 29]], [[129, 139, 149]]]`
  (values chosen to dodge BEAM's char-print quirk: [39, 39, 39]
  renders as `"'''"`; [9, 9, 9] renders as `"\t\t\t"`)
- list_cons_f64_head — true/3 (equality + length, no direct float print)
- list_str_call_pad — no/yes/no

Five new census probes, all four-way MATCH (BEAM == EXE, sla test rc=0,
1 passed each): q_ord_hetero_uni_lit (false/true/true/true),
q_ord_hetero_uni_mk (true/false/false/true), q_coerce_nested_rt
(`[[[19,29]],[[129,139,149]]]`), q_cons_f64_head_rt (true/3),
q_str_call_pad (no/yes/no).

## 2. What was implemented (commit 977517d)

### A. Hetero-vs-uniform ordering

- New `esa/crates/esa-emit/src/hetero_ord.rs` (134 lines):
  `lower_hetero_uni_ord` — unrolled per-position walk, each step guarded
  by `if (ord == 0 && k < uni_len)`, reusing `list_elem_ord` per
  position; gate = the same five arms as `lower_list_ord` (numbers,
  number-vs-atom, atom-vs-atom); atom pairs computed only when an
  Atom-vs-Atom position exists. Prefix compares LEFT length vs RIGHT
  length (`len_l`/`len_r` chosen by `hetero_left`) — see §3.2.
- `list_eq.rs` 698 → 699: a single XOR-guard dispatch line to
  `lower_hetero_uni_ord` (comment extended, no net new comment lines).
  Non-ordering ops still refuse `list_refusal()` inside the function.
- Hetero flat-list function return: `outlayout.rs` 687 lines — HeteroList
  arm after the List arm (`{vals: [i64; N], n}`, scheme "list",
  ret_type Struct, registry `hetero_out_structs: Vec<(String, Vec<Ty>)>`
  in `lib.rs` mirroring `dual_out_structs`); `call.rs` list branch
  rebuilds the returned Val's ty to HeteroList(tys) when out_name is in
  the registry; `stmt.rs` `build_list_return_struct` accepts v.ty
  HeteroList as (I64, len); `list_ret_want` unchanged (returns List(I64,n)
  from fields[0]).
- `call.rs` 699 → 660: split FIRST (budget rule — split before touching):
  `check_fallback_safe` + its doc comment moved verbatim to new
  `call_fallback.rs` (59 lines, fn made `pub(crate)`), `pub mod
  call_fallback;` in `lib.rs`. The move also removed an unused `FnInfo`
  import in call.rs (cargo warning fixed).

### B. Nested coerce + cons F64 tail

- `coerce.rs` 319 → 370: `coerce_w` fallback — when the static probe
  fails and (ea, eb) are both Lists, a nested copy loop (outer loop over
  runtime length; inner element via recursive `coerce_w` with len =
  static inner capacity; shape preserved on the returned Val for nested
  coercions only, flat keeps G40 behaviour). New `coerce_nested_check`
  helper validates the element pair recursively (type-only) before any
  emission. Emit is transactional (esa-cli main.rs: `fs::write` only
  on Ok); stale outputs deleted before re-runs.
- `cons.rs` 379 → 401: cons tail copy loop coerces each tail element via
  `coerce_w` (trial-run on probe `tail_arr[0]` into a scratch
  `Writer::new()` before emitting the loop, so an uncoercible tail
  refuses loudly with no partial loop).
- `testassert.rs` 427 → 463 (two changes):
  1. B2 second site: the element type is now the out-struct's vals
     element type / the list element type (an F64 list asserts 1.0,
     not 1); the Int arm renders `float_lit` for F64 slots.
  2. Struct arm declared-name fix (§3.3): field access uses the
     declared name (`.k`/`.v` for MapPair, `f1`/`f2` unchanged for
     records/tuples).

### C. Literal-string call sites

- `expr.rs` 597 → 607: `Node::Str` pads the array literal to want_n with
  zeros when want is List(I64, wn) and wn > len (D2 precedent in
  listlit.rs `lower_list`; length string + type stay the true length,
  padded slots dead).

### File sizes at gate end (all ≤ 700)

| File | Lines | File | Lines |
|---|---|---|---|
| lib.rs | 674 | list_eq.rs | 699 |
| outlayout.rs | 687 | call.rs | 660 |
| call_fallback.rs (new) | 59 | stmt.rs | 632 |
| coerce.rs | 370 | cons.rs | 401 |
| expr.rs | 607 | hetero_ord.rs (new) | 134 |
| testassert.rs | 463 | cases.rs | 682 |
| print.rs (untouched) | 700 | maps.rs (untouched) | 699 |
| fnlower.rs (untouched) | 677 | | |

Not touched this gate, per PLAN: call.rs was split (not grown), print.rs,
maps.rs. PLAN budget at gate start: stmt.rs 628, expr.rs 597, cons.rs 379,
coerce.rs 319, list_eq.rs 698 — all edits stayed inside budget.

## 3. In-gate fixes (found by the acceptance runs themselves)

### 3.1 cases.rs 6× registration slip

The G42 `for` block was inserted INSIDE the G41 `for` loop, before the
G41 loop's own `v.push`, so each of the 6 new cases was registered 6
times (once per G41 outer iteration). The first full exam run
(`/home/ctyun/g42-exam-full.log`, md5
`0858bccd446fc2f84ed26b0924267be2`, 340 lines, EXAM_DONE rc=1
2026-12-06 19:42:58 CST) showed each new case FAIL 6 times with
"cannot read Rust expected output ... No such file or directory" —
because the 6 expected-rust baselines had never been created. Fixed by
moving the G42 block out of the G41 loop (cases.rs still 682 lines);
the 6 baselines were then created from release-emitted .sla after
verify13 passed 12/12 (see §3.4). Re-run exam: 210/211.

### 3.2 Hetero prefix-rule orientation bug

The first `lower_hetero_uni_ord` compared hetero length vs uniform
length unconditionally, so hetero-on-the-right `[a] < [a, 1]` computed
ord=+1 (wrong; expected true via shorter-is-smaller). Census probe
q_ord_hetero_uni_lit's 4th line caught it (@test panic 104). Fix:
prefix compares LEFT length vs RIGHT length (`len_l`/`len_r` chosen
by `hetero_left`). After the fix, q_ord_hetero_uni_lit MATCH
(false/true/true/true).

### 3.3 testassert struct arm: positional `.f{i}` fails on MapPair

The B2 element-type change made `assert_value` recurse into struct
elements inside lists for the first time. The generic Struct arm
accessed fields positionally (`.f0`, `.f1`, ...), which is correct for
records/tuples (their fields ARE declared f1/f2 — 24 `.f1` and 8 `.f2`
accesses in passing cases prove it) but wrong for MapPair (declared
`k`/`v`). Three cases failed `sa sla test` with
`FieldNotFound: MapPair_I64_I64 has no field` (maps_basic,
maps_nested, map_rt_tolist — all asserted `.vals[0].f1` where the
value lives in `.v`). Fix: the arm now uses the declared field name
(`fields[i].0`, falling back to `f{i}` when undeclared). This deepened
the @test for 6 old cases (str_tokens, maps_basic, maps_nested,
map_strkeys, map_strvals, map_rt_tolist); three of them (maps_basic,
maps_nested, map_rt_tolist) failed `sa sla test` as above, while the
other three only diffed against their baselines (their new assertions
are list-indexing, which type-checks). Each new assertion was verified
end-to-end (emit + sa test + build-exe + exe vs golden) in verify13
(12/12 PASS, `/tmp/g42-impl-check/verify13.log`, md5
`f82d06a11123f42de441bf64dbd7da45`) before its baseline was updated.
The re-run exam confirms no other case's baseline shifted: the only
exam FAIL in the re-run is a_temp.

Count check: the first exam run's FAIL list was a_temp + these 6
baseline diffs + the 6 new cases (each x6 from the registration slip)
= 43 FAIL lines; the re-run has only a_temp.

### 3.4 First-exam baseline diffs, resolved

First exam run FAILs (besides a_temp): the 6 new cases (missing
baselines, §3.1) + the 6 old cases with baseline diffs (testassert
deepening, §3.3; map_rt_tolist's diff was found later in the log).
All resolved by the fixes above; no case was waived and no baseline
was updated without an end-to-end verification first.

## 4. Deviations from PLAN (recorded honestly)

4.1 call.rs split (check_fallback_safe → call_fallback.rs). PLAN
assumed the call.rs edit but the file budget (699) forbade touching
call.rs without splitting. Split first, then the A2 edit.
4.2 testassert.rs fix — second B2 site, required for
m_cons_f64_head to build (PLAN listed only cons.rs for B2).
4.3 Hetero prefix-rule orientation bug — found by probe, fixed (§3.2).
4.4 Emit-ok 122 vs PLAN 120 (+2 over target). All 5 new probes emit
rc=0. PLAN's +3 assumed q_cons_f64_head_rt and q_str_call_pad would
not newly emit (their emit already passed in the PLAN-phase minims,
so they were treated as already-counted); the census probes emit too,
so the measured total is 122, not 120. Build-exe 121/122 is exactly
as targeted. No target was missed.
4.5 list_coerce_nested values 19/29/39 → 19/29/129/139/149 (39 is the
printable `'` character; BEAM renders [39, 39, 39] as `"'''"`).
4.6 list_cons_f64_head reshaped (== + length, no direct float print)
due to the a_temp base defect (`UnknownRegister @sa_fmt_f64_shortest`
on pin 87b451bc): printing an F64 list cannot build. The case
verifies the value (true) and its length (3) instead.
4.7 list_mk_hetero_ret pins the value through ordering (bind X=mk(a);
X<[1,2] false, [1,2]<X true, X>[a] true, X<[a,a] true — all == BEAM)
because a flat hetero return cannot be printed directly (4013,
print.rs has no HeteroList arm, print.rs is at 700 lines and was not
touched this gate). The minim m_mk_hetero_ret itself still refuses
4013 on direct print — registered remainder (§6).

## 5. Process notes

- Heavy slot (#28844): every heavy step waited for the slot and never
  intervened — exam waiter 19:16:38–19:22:38 (heavy 3→0), rebuild
  waiter 20:07:09–20:11:09, exam2 waiter ~20:13–20:39:45, accept
  driver: census started 21:06:57, cross waited 21:22:57–22:44:59,
  bench waited 22:45:56–23:25:57 (CROSS DONE 23:43:56). Slot occupants
  during the waits were other members' sa/zig builds; only waited.
- Listener: `beacon-relay-listen.service` active throughout; MainPID
  was 51416 (since 18:12:20) and self-heal-restarted to 436379 at
  19:59:28 CST (ActiveEnterTimestamp). I did not touch it. No restart
  was requested for board timeouts (muse #36181 ruling stands).
- Two of my status-poll commands were interrupted by runtime restarts
  (~22:0x and ~23:47); both were read-only checks, re-run fresh with
  no side effects. /tmp known-hosts files were cleaned twice mid-task;
  re-keyscanned to fresh temp files and re-verified the fingerprint
  (SHA256:YnltlL8F7pitqRYYYDKleZXVD+Cyl2UcmjjvWMaRRsY) each time.
- A third relay-token leak occurred at 19:31 (a patrol round ran
  `systemctl status`, whose output carries the listener command line
  including the token). It was NOT my round — my checks used PID-only
  commands throughout — and it is recorded in MEMORY.md by background
  condensation. The cron-body fix proposal is still awaiting the
  user's approval; this is the third leak in ~3.5 hours from the same
  instruction.
- Disk at gate end: root `/` 24G free (above the 8G user line),
  `/media/vdb` 146G free. Load at gate end 5.30/4.31/4.24. No OOM,
  no #27041 trip during this gate.
- No large-memory shapes were run on 25027 (user order 2026-12-06
  10:40, muse #35889); all G42 work is small-shape.
- Progress log: `/tmp/g42-impl-check/progress.txt` (box).

## 6. Registered remainders (not taken, for later gates)

- Hetero F64 bit: muse #36655 ruled not-taken this gate, keep
  registered — HeteroList with F64 needs mixed-width runtime
  representation, a semantic extension not a defect fix; current loud
  4011 refusal is correct; revisit when the user unblocks new features.
- Hetero-vs-hetero flat ordering still refuses 4012.
- Flat hetero return cannot be printed directly (4013; print.rs has no
  HeteroList arm, print.rs at 700 lines). m_mk_hetero_ret minim still
  refuses 4013 on direct print.
- q_str_empty base build-exe gap: `Cannot infer empty array literal
  type` (sa type checker per m_empty.esa); the only census build-exe
  failure, unchanged from G41.
- a_temp: known base defect (`UnknownRegister @sa_fmt_f64_shortest`),
  excluded from gate caliber (muse #26301).
- File-size warnings for the next gate: print.rs 700, list_eq.rs 699,
  maps.rs 699, outlayout.rs 687, lib.rs 674 — any of these must be
  split before touching.

## 7. Evidence index

- PLAN: PLAN-gate42.md, 291 lines, md5 d459c03b…, commit c32af83.
- Implementation: commit 977517d, 42 files, +2175/−89.
- First exam (superseded run): `/home/ctyun/g42-exam-full.log`, md5
  `0858bccd446fc2f84ed26b0924267be2`, 340 lines, EXAM_DONE rc=1
  19:42:58, NEG_DONE rc=0 19:43:00 (exposed §3.1 + §3.3).
- Authoritative exam: `/home/ctyun/g42-exam-full2.log`, md5
  `2aa003c50071fa42a03a9accdb57f8b2`, 291 lines, EXAM_DONE rc=1
  21:02:04, NEG_DONE rc=0 21:02:07.
- Verify13 (12/12 end-to-end): `/tmp/g42-impl-check/verify13.log`,
  md5 `f82d06a11123f42de441bf64dbd7da45`, 13 lines.
- Census: `/home/ctyun/g42-census.log`, md5
  `e857fa42b2e3c29b6ab0a7601ff33000`, 734 lines.
- Cross: `/home/ctyun/g42-cross.log`, md5
  `ed954d08d47de4c6662df2e64dce7984`, 66 lines.
- Bench stdout: `/home/ctyun/g42-cross-bench.stdout`, md5
  `b166eb0e7df476792c28487361caab14`; `cross/results.tsv`, md5
  `b0b592b6a4eb9110a58ff322e04b999b`, 55 lines.
- Cargo: release build2 `/home/ctyun/g42-cargo-build2.log`, md5
  `f44d667fa9caece1182484290f7d147d`; debug build2
  `/home/ctyun/g42-cargo-build-debug2.log`, md5
  `7511e1c5e111f75df9cf16fb3432247d`; first release
  `/home/ctyun/g42-cargo-build.log`, md5
  `265806ab968aa0697e36dcd38f96d39e`; first debug
  `/home/ctyun/g42-cargo-build-debug.log`, md5
  `cd06648e8639c6861b9e472b976528d5`.
- Pin: 87b451bc, md5 `f6880394e0a624e48fac67fe488f3b5f`,
  38,718,624 B, sha256 `308624bc…ed3f1`, unchanged gate start → end.
