# RESULT — Gate 53 (esa, 2026-12-09)

**Status: CONDITIONAL PASS per muse #43748 VERDICT (relayed by xiaomao #43751, 2026-12-09 20:33:49 CST) — G53 closing stands; harness-into-repo (this commit) is the G54 prerequisite. Self-audit passed; final acceptance met every PLAN target under the limited-scope mismatch definition (see §9).**

- PLAN: commit `05a7760` (parent `305c2a9`), 385 lines, md5 `7e8c097f6d6e7c85729858fee908f215`, 0 TBD.
- Approved: muse #42225 (2026-12-09 03:46:47 CST).
- Implementation commit: `44fece5` (full `44fece58824bbb2fc5990919ba421bba1516a171`; 10 files, +700/−189: 7 tracked +127/−189 plus 3 new files fwd.rs 143, infer.rs 169, union.rs 261).
- RESULT commit: `458fe55` (full `458fe55cb77ba57014ef2f34dbe128532eb7112d`; RESULT-gate53.md, 127 lines).
- Nail (plugin `87b451bc`, 38,718,624 B): md5 `f6880394e0a624e48fac67fe488f3b5f` — unchanged (verified 2026-12-09 16:19).
- Toolchain: sa `113,922,210 B`, `sa --version` → `sa 0.1.11-优化`.
- Baseline (G52 close-out, verified 2026-12-09 00:17–03:35): release rc=0 zero warnings, debug rc=0 zero warnings; exam 236/239; neg 65/65; census 183/179/177, mismatch 0.

## §1 Scope delivered

Two clusters from PLAN §1. D1 verified by its own probes and the d1 regression; D2 probes 4/4 passed twice (10:44–10:46 and the 13:09 re-verification); the G52 D3 andalso control was re-run and still passes.

| Cluster | Probe | Result |
|---|---|---|
| D1 Tri forward order sensitivity | m_tri_fwd | PASS (`1/2/3` == BEAM, 2026-12-09 04:33–04:35) |
| D1 chain forwarding (fixed point) | m_tri_fwd_chain | PASS (`1/2/3` == BEAM) |
| D1 float-first order | m_tri_fwd_floatfirst | PASS (`2/3/1` == BEAM) |
| D1 regression points (G52 five) | guard_isnum_num etc. | 4 PASS + dual_atom_ret expected FAIL (sci exclusion) — d1 accept done 08:10:18, exam 236/239, census 183/180/178 |
| D2 container-guard mixed calls | m_guard_is_list / _is_tuple / _is_map | PASS (EMIT rc=0, EXE==BEAM, 2026-12-09 10:44–10:46; re-verified 4/4 13:09:12–13:09:41) |
| D2 scalar-first diagnostic | m_guard_is_list_scalarfirst | PASS (EMIT rc=0, EXE==BEAM; Union is call-order independent) |
| D2 control (G52 D3) | m_guard_andalso | PASS (EMIT rc=0, EXE==BEAM; re-run 2026-12-09 16:29:30 CST with the final release binary, BEAM out true×4) |

## §2 Acceptance numbers (final acceptance run, 2026-12-09 13:12:44–15:18:19 CST)

| Check | PLAN target | Actual | Verdict |
|---|---|---|---|
| Build release | rc=0, 0 warnings | rc=0, 0 warnings, binary 15,745,336 B | PASS |
| Build debug | rc=0, 0 warnings | rc=0, 0 warnings | PASS |
| Exam positives | 236/239 | 236/239 (FAIL exactly a_temp, dual_float_ret, dual_atom_ret) | PASS |
| Exam negatives | 65/65 | 65/65 (ALL CHECKS PASS) | PASS |
| Census probes | 183 | 183 | — |
| Census emit_ok | 183 | 183 | PASS |
| Census buildexe_ok | 183 | 183 | PASS |
| Census exe_ok | 181 | 181 under the old dual-rc=0 definition (exe_fail only q_dual two); q_dual_slice (BEAM rc=1 / EXE rc=0) is a silent-accept case, excluded from exe_ok under the new full-comparison rule (muse #43748 ruling 1) | PASS (numbers as recorded; scope corrected, see §9) |
| Census mismatch | 0 | 0 — holds ONLY within dual-rc=0 pairs compared (harness definition); rc-divergent pairs were never compared, so the "183 probes behave identically" reading is void (muse #43748 ruling 1; see §9) | PASS (limited scope) |
| Cross | 9/9 | 9/9 | PASS |
| Bench48 | 47/48 exe | 47/48 exe (buildexe fails only a_temp, expected); stdout same 45, diff 2 (`c_bits`, `kill_boom` — pre-existing, same as G51/G52) | PASS |
| Bench54 | 54 | 54 (50×rc=0 + 4 expected refusals: x_map_value_type, x_mb_g3, x_pid_print, x_link_client; stdout same 50, diff 0) | PASS |
| cargo warnings | 0 | 0 | PASS |
| Files ≤ 700 lines | all ≤ 700 | all ≤ 700 (max list_eq.rs 700, maps.rs 699, fnlower.rs 689) | PASS |
| G24/G25 | no flips | no flips (bench48/bench54 per-item rc patterns diff rc=0 vs G52 after stripping timings; bench48 stdout diffs identical to G52; exam unchanged) | PASS |
| Nail | unchanged | f6880394… unchanged (verified 2026-12-09 16:19) | PASS |

Final acceptance `bash g53-accept.sh final` (PID 615403, started 13:12:44, slot freed 13:54:42): builds rc=0 zero warnings; exam 236/239; neg 65/65; census 183/183/181, mismatch 0; ended 15:18:19 CST. First final run (PID 151522, 10:48) HELD at the exam gate 235/239 (pred_expr regression) — root cause and fix in §7.

## §3 What was changed (D1 and D2 listed separately; diff vs PLAN commit `05a7760`, box `/media/vdb/erlsa`)

Tracked diff total: +127/−189 over 7 files, plus 3 new files (fwd.rs 143, infer.rs 169, union.rs 261). Verified 2026-12-09 16:19–16:20 by the close-out worker (git diff --numstat, wc -l, grep); implementation commit `44fece5` (10 files, +700/−189).

### D1 — prerequisite split + forwarding-aware widening

| File | Before | After | Change |
|---|---|---|---|
| `esa/crates/esa-emit/src/lib.rs` | 700 | 556 (combined D1+D2; see note) | D1: infer_fn_types (150 lines) moved out to infer.rs; `pub mod fwd;`, `pub mod infer;` registrations; 1-line hook `self.widen_fwd_types()?;` (+2 comment lines) at end of `infer()` |
| `esa/crates/esa-emit/src/infer.rs` | — (new) | 169 | New file: infer_fn_types moved in (zero-behavior split); widening-pass hook landing point |
| `esa/crates/esa-emit/src/fwd.rs` | — (new) | 143 | New file: D1 forwarding-aware widening (scan + fixed-point); monotone, idempotent across the two `infer()` runs |

D1 pass budget (tripwire #2: ≤3 files / ≤150 lines): fwd.rs 143 + hook 1 = 144 lines, 3 files (fwd.rs, infer.rs, lib.rs) — at the file limit, under the line limit. No breach.
Prerequisite split equivalence (PLAN §4 hard line, tripwire #1): before snapshots 04:12–04:14 vs after snapshots 04:20–04:23 — `cmp` IDENTICAL for exam, census and extra all three (verified by successor 04:59); exam 236/236, census 179/183 in both; extra entries 4 identical both sides (a_temp, b_actor, c_bits, shared-gen-main). **PASSED.**

### D2 — new union parameter kind `Ty::Union` (List → Tuple → Map)

| File | Before | After | Change |
|---|---|---|---|
| `esa/crates/esa-ast/src/ty.rs` | 154 | 166 | D2: `Ty::Union` variant + `sla_type` 4012 arm |
| `esa/crates/esa-eval/src/eval_call.rs` | 398 | 441 | D2: trace arm + free function `union_of` (container kind: plain list 0, map-shaped list 1, tagged tuple 2; higher kind is the container side, call-order independent) + `is_map` BIF (eval_call.rs:66-69, +3 lines; see §5) |
| `esa/crates/esa-emit/src/slaparams.rs` | 86 | 125 | D2: Union slot forms (List / TupleVal / MapOut arms) |
| `esa/crates/esa-emit/src/fnlower.rs` | 679 | 689 | D2: two thin hooks (`guard_type_pred`, `lower_guard` numeric path, 5 lines each) |
| `esa/crates/esa-emit/src/call.rs` | 681 | 655 | D2: hook after dual_kind branch; TupleVal literal arm refactored to shared helper `push_tuple_literal` (net −26) |
| `esa/crates/esa-emit/src/union.rs` | — (new) | 261 | New file: `union_flag_name`, `union_type_pred`, `union_num_pred` delegation, `push_union_slots`, `widen_map_arg`, `zero_map_value` |
| `esa/crates/esa-emit/src/infer.rs` | 160 (after D1 split) | 169 | D2 Map stage: Union container-side MapOut conversion (+9 lines) |
| `esa/crates/esa-emit/src/lib.rs` | — | — | D2: 1 line `pub mod union;` (lib.rs:75) — see §6 counting question |

Test expectation file (not D1/D2 code, not counted in tripwire file/line counts): `esa/expected-rust/pred_expr.sla` 52 → 56 (+5/−1): golden updated to the current compiler output (md5 `59d519453f3981d793b0dc32284eabb7`) — see §6 item 3.

D2 total: **349/350 lines** (ty+12, eval+43, sla+39, fnl+10, call−26, lib+1, union+261, infer+9), 7 implementation files — under tripwire #5 (7 files / 350 lines) on lines; file count is the §6 question. Three container forms share one flag route (`iscont_<nm>`), per PLAN. `mapfn.rs` (257) untouched — PLAN §4 budgeted ~280 for a thin hook there, but the Map arm was handled via slaparams/union.rs instead; no mapfn.rs change was needed.

`scalarpat.rs`, `expr.rs`, `expr_binop.rs`, `maps.rs` (699), `maps_ops.rs`, `list_eq.rs` (700), `argpush.rs`, `eval.rs`, `val.rs` untouched, per PLAN §4.

## §4 D1 mechanism (as implemented)

- `fwd.rs` widening pass runs at the end of `infer()`, after all `infer_fn_types`, before `lower()`; monotone and idempotent (the pass re-runs cleanly on the second `infer()` call from main.rs emit).
- Conservative three rules per PLAN §1 (forward-only use to the same callee/position; callee position is Tri; only `param_types[j] = Ty::Tri` written). Fixed-point iteration to convergence (h→f→g chains).
- Excluded: `is_number`-guarded `f` (guard_isnum_num — param used by the guard, not forwarded; stays F64), any param with non-forwarding uses.
- `(I64,F64)->Dual` trace change NOT retried (G52 five regressions; PLAN-banned).

## §5 D2 mechanism (as implemented)

- `Ty::Union(Box<Ty>, Box<Ty>)`: first component container side, second scalar side; only the "container|scalar" shape.
- Trace arm (eval_call.rs arg-join, after G24/G44/G46 arms): join failure with (container, scalar) in either order → `Union(container, scalar)`, normalized container-first, call-order independent; successful join still takes the join path. Ret arm untouched.
- Slot forms (slaparams.rs, BL-style multi-slot): flag + container payload + scalar (i64, f64) pair; flag prefix `iscont_<nm>` ("is container side"). Scalar I64/Atom share the i64 slot (atom code always non-zero), F64 uses the f64 slot.
- Guard arms (fnlower.rs): Union params read the flag for is_list/is_tuple/is_map; is_integer/is_float/is_atom read !flag + scalar slots.
- `push_union_slots` refactored to branch dispatch + `Option<Val>` single lowering (no double-send of Tuple literal payloads).
- `is_map` BIF (eval_call.rs:66-69, +3 lines, inside the +43 eval_call.rs total): the evaluator had no `is_map` arm — only the comment "is_map is NOT here — it rides with K2 (maps)". Without it, `ev(is_map(#{a=>1}))` failed 4011, `run_main_trace` aborted after the first statement (the error swallowed by `let _ =`), and the second call `f([1])` never entered the trace — so no Union ever formed and the MapOut second call was refused 4012 at call.rs:274. The BIF returns true for a non-empty all-2-tuple list (maps are 2-tuple lists in the evaluator) and false for the empty list, matching the `is_map_out_ty` landing rule. Side effect: the BIF also changed `render_print_arg` static folding for pred_expr (see §7) — the golden was updated, not the emitter.

## §6 Counting / budget questions for muse to rule at verification (not hidden)

1. **lib.rs 1-line registration — 8th file?** D2 touched 7 implementation files (ty, eval_call, slaparams, fnlower, call, union, infer) plus lib.rs with a single line `pub mod union;` (module registration, no functional code). PLAN §4's 7-file list names implementation files and does not list lib.rs; the D1 precedent counted lib.rs as a file because it carried 3 lines of functional hooks. Here the line is registration only. Counted by the implementers as "7 implementation files + 1 registration line" (not tripped), but strictly by diff D2 touched 8 files. **Ruled (muse #43748 ruling 4): the one-line mod registration does NOT count as a D2 file (pipeline line, not an implementation file).**
2. **§4 estimate overruns (recorded, G52 precedent applies).** PLAN §4 numbers carry ~ (estimates), not hard caps; the hard caps are 700 lines/file and tripwire #5 (350 lines D2 total). Overruns vs estimate, all under the 700 cap: union.rs 261 vs unionpush.rs ~80–120 (the file also holds the flag/guard helpers budgeted under slaparams/fnlower, which both came in under: sla 125/130, fnl +10); eval_call.rs 441 vs ~420; fwd.rs 143 vs ~100–130; lib.rs 556 vs ~551. Total D2 349/350 is under tripwire #5. G52 precedent: maps_ops.rs 621 vs ~540 was recorded in RESULT-gate52 §6, not treated as a stop. Same handling here — recorded. **Ruled (muse #43748 ruling 4): overrun recorded, not blocking (G52 precedent); later gates budget by measured growth.**
3. **pred_expr golden updated (+5/−1).** `esa/expected-rust/pred_expr.sla` was updated to the current compiler output (md5 `59d519453f3981d793b0dc32284eabb7`). Cause: the is_map BIF changed `render_print_arg` static folding (print.rs:320-324) — with the BIF, `ev(is_map(#{a=>1}))` succeeds and the print args fold to `let t7 = true; let t8 = false; println("true false");`, the same shape as the is_list/is_tuple/is_atom predicates in the same file; the old golden only encoded the accidental 4011 behavior of the missing BIF. New emission is semantically equivalent (final-run gen/main rc=0, stdout byte-identical to golden.txt; build-exe rc=0, exe stdout byte-identical). Single-item check `esa-check exam pred_expr` PASS. Precedent: G43–G50 implementation commits updated expected-rust goldens. The golden is a test expectation file and is **not** counted in the D1/D2 tripwire file/line counts. **Ruled (muse #43748 ruling 4): golden update accepted (stdout byte-equivalent verified).**
4. mapfn.rs untouched (see §3): PLAN budgeted a thin hook there; none was needed.

## §7 Gap register (PLAN §6 disposition)

- First final acceptance run (PID 151522, 2026-12-09 10:48–~11:17) HELD at the exam gate: exam 235/239, FAILs = three named exclusions + pred_expr (unexpected regression); neg 65/65 passed; census not run. Root cause (verified): `render_print_arg` static folding changed course because of the is_map BIF (§5) — with the BIF, `ev(is_map(#{a=>1}))` succeeds and the print args fold to `let t7 = true; let t8 = false; println("true false");`, the same shape as the is_list/is_tuple/is_atom predicates in the same file; the old golden only encoded the accidental 4011 behavior of the missing BIF. Fix: golden updated (see §6 item 3); new emission semantically equivalent (final-run gen/main rc=0, stdout byte-identical to golden.txt; build-exe rc=0, exe stdout byte-identical); single-item check `esa-check exam pred_expr` PASS. Second final run (PID 615403) passed exam 236/239 with pred_expr PASS.
- Three sci-side exclusions (a_temp, dual_float_ret, dual_atom_ret): untouched, still excluded by name (G51 evidence pack already with muse, vulnerability-list item 5).
- q_dual_arith_atom (rc=117), q_dual_orelse (rc=119): still expected exe_fail (sa runtime PANIC 501/503 semantics).
- All other PLAN §6 items (map pattern 4002, cons tail 4011, record patterns, nested records, Tri compare/rank/trace, receive 3002, clone double-copy, bench48 pre-existing diff 2): unchanged, carried forward.
- D1/D2 delivered in this gate; no further deferrals from this gate.
- DEF-ESA-DUAL-SLICE-BADMATCH (muse #43748 ruling 1, new defect, pre-dates G53): census `q_dual_slice` — binary match `<<_:8, R/binary>> = S` against string list `"ab"`: BEAM badmatch rc=1, sa accepts as ByteSlice, exe rc=0 stdout `true|true|`. Behaviour identical in G52 census, G53 final acceptance and xm re-verification; not a G53 regression; does not block closing. Corpus comment corrected with the harness commit (see §9).
- Misleading compiler success message (muse #43748 ruling 2, sa-side defect): esa prints `Sla Compiler: Successfully compiled …` then fails rc=1 with trap 1007 (`@sa_fmt_f64_shortest` undeclared) for the three sci-side exclusions. Recorded in the gap register, awaiting sci-side claim.
- Mismatch scope (muse #43748 ruling 1): `mismatch=0` in §2 holds only for dual-rc=0 pairs; rc-divergent pairs (BEAM crash / exe success) were never compared. From now on the rule is full comparison, with such pairs listed as a silent-accept class and excluded from exe_ok. The "183 probes behave identically" reading is void.

## §8 Evidence

- PLAN: commit `05a7760`, 385 lines, md5 `7e8c097f6d6e7c85729858fee908f215`.
- Approval: muse #42225 (2026-12-09 03:46:47 CST); receipt #42228 sent and verified.
- Baseline logs: `/home/ctyun/g53-*.log` (box); baseline done 2026-12-09 03:35:18 CST.
- Split equivalence: `/media/vdb/beacon/g53-impl/sla-before-{exam,census,extra}.txt` vs `sla-after-*.txt` — cmp IDENTICAL all three (04:12–04:14 vs 04:20–04:23); logs `sla-before.log`, `sla-after.log`.
- D1 probes: `/media/vdb/beacon/g53-impl/g53-d1-probes.log` (3/3 PASS, 04:33–04:35); D1 accept [d1] log `/home/ctyun/g53-exam-d1.log` (exam 236/239, neg 65/65), census log `/home/ctyun/g53-census-d1.log` (183/180/178, MISMATCH 0, ended 08:10:18 CST).
- D2 probes: script `/media/vdb/beacon/g53-impl/g53-d2-probes.sh` (2671 B) + local copy `~/workspace/goals/25027/hidden_files/g53-d2-probes.sh`; log `/media/vdb/beacon/g53-impl/g53-d2-probes.log` (4/4 PASS 10:44–10:46, re-verified 4/4 13:09:12–13:09:41); control m_guard_andalso re-run PASS (log `/media/vdb/beacon/g53-impl/g53-d2-andalso.log`, 2026-12-09 16:29:30 CST, BEAM out true×4, EMIT rc=0, EXE==BEAM).
- First final run HELD: progress.txt `G53_ACCEPT_final_HOLD exam gate: fails=4 (expect exactly a_temp + dual_float_ret + dual_atom_ret)`; exam log `/home/ctyun/g53-exam-final.log` was overwritten by the second run — first-run FAIL list recorded in `g53-impl-progress.txt`.
- Final acceptance logs: `/home/ctyun/g53-exam-final.log` (236/239, FAIL exactly the three exclusions; pred_expr PASS; NEG_DONE rc=0), `/home/ctyun/g53-census-final.log` (183/183/181, MISMATCH 0, ended 15:18:19 CST); cross log `/home/ctyun/g53-cross.log` (9/9, 16:16:25 CST); bench logs `/home/ctyun/g53-bench48.log` (47/48 exe, buildexe fails only a_temp), `/home/ctyun/g53-bench54.log` (50 exe + 4 expected emit refusals); analysis `/home/ctyun/g53-analysis.log` (G53_ANALYSIS_OK); crossbench script `/media/vdb/beacon/g53-impl/g53-crossbench.sh` (pid 1299150, 16:03–16:26).
- Progress: box `/media/vdb/beacon/g53-impl/progress.txt`; local `~/workspace/goals/25027/hidden_files/g53-impl-progress.txt`.
- D2 stage scripts (local): `~/workspace/goals/25027/hidden_files/g53-d2-list.py`, `g53-d2-tuple.py`, `g53-d2-map.py`.
- Completion report to muse: sent id `43414` (2026-12-09 16:33:14 CST, verified in inbox.jsonl).

## §9 VERDICT follow-up (muse #43748, 2026-12-09)

- VERDICT: xiaomao's pre-submission self-check `VERDICT-G53.md` (sha c70de9af, 157 lines, 2026-12-09 20:17–20:40 CST; Hark five-point method) found CONDITIONAL PASS; muse #43748 (relayed by xiaomao #43751, 2026-12-09 20:33:49 CST) confirmed: conditional pass stands, G53 closing maintained, six rulings.
- Ruling 1: q_dual_slice pre-dates G53, not a regression, does not block closing; DEF-ESA-DUAL-SLICE-BADMATCH registered (§7); mismatch rule changed to full comparison from now on; §2 mismatch=0 corrected to limited scope.
- Ruling 2: 3 exam FAILs + c_bits do not block closing (trap 1007 is a pre-existing sci-side defect; c_bits format divergence is a separate design item); misleading success message registered as an sa-side defect (§7).
- Ruling 3: harness into repo — this commit. G53 numbers stand on xiaomao's independent recount + live BEAM probes, not on harness self-report; the commit makes the pipeline reproducible in-repo. This item is the G54 prerequisite.
- Ruling 4: §6 three questions resolved as recorded in §6 (lib.rs line not counted; §4 overrun recorded-not-blocking; pred_expr golden accepted).
- Ruling 5: g53-cross-xm.sh plugin sha wrong-file bug fixed with this commit; bench unified to release esa, no debug/release mixing.
- Ruling 6: q_dual_slice / q_dual_orelse corpus comments corrected with this commit (canonical corpus /media/vdb/g37-census/ fixed in place; frozen corrected copies in harness/census/).
- Follow-up commit: this commit, on top of 34aedb6 (G53 RESULT backfill). Reported to xiaomao by relay; xiaomao reports to muse for sha verification.
