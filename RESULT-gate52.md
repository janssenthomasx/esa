# RESULT — Gate 52 (esa, 2026-12-08)

**Status: CLOSED — per muse ruling #41826, option (a): closed at 177/183. A/B/E/D3 delivered, no regressions; D1+D2 deferred (§8).**

- PLAN: commit `5289073` (parent `ab059a3`), 515 lines, md5 `03a32575d28677ef52ff3574088ffa05`, 0 TBD.
- Approved: muse #41525/#41526 (2026-12-08 19:01:31/19:01:46 CST), two identical messages.
- Implementation commit: `1154791` (7 files, +210/−10).
- RESULT commit: `3322015`.
- Head after implementation: `1154791`.
- Nail (plugin `87b451bc`, 38,718,624 B): md5 `f6880394e0a624e48fac67fe488f3b5f` — unchanged.
- Toolchain: sa `113,922,210 B`, `sa --version` → `sa 0.1.11-优化` (rebuilt 18:00, verified).
- Baseline (G51 end, 2026-12-08 20:02): release rc=0 zero warnings, debug rc=0 zero warnings; exam 236/239; neg 65/65; census 142/142/140, mismatch 0.

## §1 Scope delivered

Four clusters from PLAN §1. Three delivered, one partially delivered, one blocked:

| Cluster | Probe | Result |
|---|---|---|
| A1 `{}` print silent miscompile | m_tuple_empty | PASS (`{}` == BEAM) |
| A2 Bytes literal print compiler panic (`val.rs:20`) | m_bytes_print | PASS (`<<"abc">>` == BEAM) |
| A3 BL-returned Bytes prints first byte | m_mixed_binstr | PASS (`<<"a">>`/`"a"` == BEAM) |
| B nested empty F64 list | m_nest_f64_empty | PASS (`true`/`false` == BEAM) |
| E map `==` | m_map_cmp | PASS (`true`/`false`/`false` == BEAM) |
| D1 Tri forward order sensitivity | m_tri_fwd | **BLOCKED** — EMIT 4011 (see §5) |
| D2 container-guard mixed calls | m_guard_is_list / _is_tuple / _is_map | **BLOCKED** — EMIT 4011/4012/4012 (see §5) |
| D3 andalso combined guards | m_guard_andalso | PASS (`true`×4 == BEAM) |

Repair probes: **6/10 pass** (A×3, B, E, D3). D1+D2 (4 probes) blocked, not force-fixed.

## §2 Acceptance numbers (run 2, 2026-12-08 21:00–21:50 CST)

| Check | PLAN target | Actual | Verdict |
|---|---|---|---|
| Build release | rc=0, 0 warnings | rc=0, 0 warnings, binary 15,714,248 B | PASS |
| Build debug | rc=0, 0 warnings | rc=0, 0 warnings | PASS |
| Exam positives | 236/239 | **236/239** (FAIL exactly a_temp, dual_float_ret, dual_atom_ret) | PASS |
| Exam negatives | 65/65 | **65/65** (ALL CHECKS PASS) | PASS |
| Census probes | 183 | 183 | — |
| Census emit_ok | 183 | **179** | **FAIL** |
| Census buildexe_ok | 183 | **179** | **FAIL** |
| Census exe_ok | 181 | **177** | **FAIL** |
| Census mismatch | 0 | **0** | PASS |
| Cross | 9/9 | **9/9** | PASS |
| Bench48 | 47/48 exe, stdout diff 2 | **47/48 exe** (buildexe fails only a_temp, expected); stdout same 45, diff 2 (`c_bits`, `kill_boom` — pre-existing, same as G51) | PASS |
| Bench54 | 54 | **54** (50×rc=0 + 4 expected refusals: x_map_value_type, x_mb_g3, x_pid_print, x_link_client; stdout same 50, diff 0) | PASS |
| cargo warnings | 0 | 0 | PASS |
| Files ≤ 700 lines | all ≤ 700 | all ≤ 700 (lib.rs 700, list_eq.rs 700, maps.rs 699 untouched) | PASS |
| G24/G25 | no flips | positives OK, negatives as expected | PASS |
| Nail | unchanged | f6880394… unchanged | PASS |

Census shortfall is exactly the 4 blocked probes:
- emit_fail: `q_g52_guard_is_list`, `q_g52_guard_is_map`, `q_g52_guard_is_tuple` (D2), `q_g52_tri_fwd` (D1) — all EMIT rc=2.
- exe_fail: `q_dual_arith_atom` (rc=117), `q_dual_orelse` (rc=119) — the expected two.
- build_fail: none. mismatch: none.

The accept script held at the census gate (`G52_ACCEPT_HOLD census gate failed`, 21:50:23). Cross (9/9) and bench were run separately afterwards to complete the evidence.

## §3 What was changed (7 files, +210/−10)

Diff vs PLAN commit `5289073` (`git diff --stat`, box `/media/vdb/erlsa`):

| File | Before | After | Change |
|---|---|---|---|
| `esa/crates/esa-emit/src/print.rs` | 431 | 439 | A1: `Node::Tuple` arm routes static fragments (empty tuple `{}` renders as a value, not a bare format string) |
| `esa/crates/esa-emit/src/print_render.rs` | 355 | 386 | A2/A3: `render_bytes_value` renders Bytes from the static value — literal for Slice/Pair codes, plain variables, and call results; keeps the old `bytes_get` form for struct field accesses (see §4) |
| `esa/crates/esa-emit/src/coerce.rs` | 370 | 403 | B: `coerce_list` empty-list short-circuit (pads to the sibling length; `[0.0; 0]` alone is a type error — see §4) |
| `esa/crates/esa-emit/src/lit.rs` | 119 | 132 | B: `sla_literal` empty-list arm gains F64/Bool/Atom (same shape as `listlit.rs` G49) |
| `esa/crates/esa-emit/src/maps_ops.rs` | 515 | 621 | E: `lower_map_comparison` + `map_pair_tys` (field-wise map `==`, term-order fold for mixed map/non-map, ordering operators refuse 4012). **621 lines exceeds the PLAN §4 estimate (~540) but is within the 700 hard cap.** `maps.rs` (699) untouched. |
| `esa/crates/esa-emit/src/expr_binop.rs` | 333 | 341 | E: `==` arm dispatches to the map comparison after the Dual/Tri refusal |
| `esa/crates/esa-emit/src/lib.rs` | 699 | 700 | D3: `infer_fn_types` guard-Dual branch widens to Tri when the trace is Tri (1 line of logic + comment) |

`eval_call.rs` (398 lines) is **unchanged** — the D1 trace change was tried, regressed 5 exam tests, and was fully reverted (see §4). No other files touched. `maps.rs`, `expr.rs`, `expr_call.rs`, `list_eq.rs`, `cases.rs`, `cases_late.rs` untouched.

## §4 Two regressions found and fixed in the first acceptance run

Acceptance run 1 (20:17–20:41) gave exam 231/239 — 8 FAILs: the expected 3 plus 5 regressions. All 5 were fixed and verified gone in run 2 (exam back to 236/239, FAIL exactly the expected 3).

### 4.1 c_bits (cluster A, too broad)

My first `render_bytes_value` rendered every static Bytes as a literal (`<<"hello">>`). `c_bits` pins the old form twice: its `.sla` must stay byte-identical to the Python baseline (the baseline emits `let t14 = t13.f2;` then `bytes_get`), and its golden (`golden-c.txt`) expects the payload as byte values `104,101,108,108,111` (the G4 gap: SLA has no bytes→string rendering). Fix: the literal rendering now applies only to Slice/Pair codes, plain variables, and call results; a struct field access (a simple path containing `.`, e.g. `t13.f2`) keeps the old `bytes_get` form. The first narrowing attempt (simple-variable-only) broke A3, because a BL call result's code is the call expression `f(t2)`, not a variable — the final rule keys on the code form, not on simplicity.

### 4.2 guard_isnum_num / dual_ret_order / list_nest_ord_rt / dual_atom_fwd / dual_atom_ret (cluster D1, too broad)

My first D1 fix recorded `(I64, F64) → Dual` in the call trace (`eval_call.rs`). That turned every int+float mixed-call function into a Dual, which:
- made the `is_number`-guarded `f` in `guard_isnum_num` a Tri (`fn f(x: f64)` → `fn f(istr_x: bool, x_i: i64, x_f: f64) -> i64`), and
- broke dual returns and a list ordering comparison in four more tests.

Fix: the whole D1 trace change was reverted (`eval_call.rs` back to 398 lines, zero G52 markers, no diff). The `(Dual, Atom) → Tri` arm was reverted too — without the `(I64, F64) → Dual` arm, a Dual can only come from float+atom, so a further Atom site is still just float+atom, not a Tri. D3's `lib.rs` change is untouched (it only widens guard-Dual params when the trace is already Tri, and caused no regression).

## §5 Blocked: D1 and D2 (stopped at tripwire, not force-fixed)

### D1 — Tri forward order sensitivity (m_tri_fwd)

A forwarder `f(X) -> g(X)` where `g` is Tri (int/float/atom guards) must itself be Tri, but the trace collapses `I64+F64 → F64` (join_types) before the Atom site makes it Dual (float/atom), so the int call site is refused 4011. The naive trace fix (record `(I64, F64) → Dual`) regresses 5 existing tests (§4.2) because it cannot distinguish a forwarder (needs Tri) from an `is_number`-guarded parameter (needs plain F64: the trace must stay F64 for `guard_isnum_num`, and Dual would make it Tri) or from unguarded int+float functions (which would land in kind-B Dual and refuse int). The correct fix is forwarding-aware: widen a parameter to Tri only when the function body forwards it to a Tri/Dual callee. That needs body analysis and exceeds the D tripwire (3 files / 150 lines). Per PLAN "rather stop and report than force-expand", D1 is blocked.

### D2 — container-guard mixed calls (m_guard_is_list / _is_tuple / _is_map)

`is_list`/`is_tuple`/`is_map` guards with mixed container+scalar call sites are refused (4011/4012/4012). The trace join fails between a container type and a scalar, so only the first-seen type survives; there is no "container|scalar" union parameter representation (`Ty` has no union/dynamic form). Adding one is a new parameter kind on the scale of Dual/Tri/BL, far beyond the tripwire. D2 is blocked.

**Ruled by muse (#41826, 2026-12-08 22:10:30 CST): option (a) — accept G52 at 177/183 with D1+D2 registered as deferred items (§8); no scope expansion, each gets its own gate later.**

## §6 Gap register (PLAN §6 disposition)

- D1, D2: deferred per ruling #41826 (a) — registered in §8 with mechanism requirements; each gets its own gate later.
- Three sci-side exclusions (a_temp, dual_float_ret, dual_atom_ret): untouched, still excluded by name (G51 evidence pack already with muse, vulnerability-list item 5).
- q_dual_arith_atom (rc=117), q_dual_orelse (rc=119): still expected exe_fail (sa runtime PANIC 501/503 semantics).
- maps_ops.rs 621 lines: over the PLAN §4 estimate (~540), under the 700 hard cap — recorded here, not hidden.
- All other PLAN §6 items (map pattern 4002, cons tail 4011, record patterns, nested records, Tri compare/rank/trace, receive 3002, clone double-copy, lit.rs F64/Atom empty-list arms — now done in §3, bench48 pre-existing diff 2): unchanged, carried forward as before, except the lit.rs arms which this gate completed.

## §7 Evidence

- Baseline log: `/home/ctyun/g52-baseline.log` (box); baseline done 2026-12-08 20:02:25 CST.
- Acceptance run 1 exam log: `/home/ctyun/g52-exam-full.log` (overwritten by run 2 — run 1 FAIL list recorded in `g52-impl-progress.txt`).
- Acceptance run 2: exam log `/home/ctyun/g52-exam-full.log` (236 PASS, FAIL exactly a_temp/dual_float_ret/dual_atom_ret); neg log; census log `/home/ctyun/g52-census.log` (ends 21:50:23); cross log `/home/ctyun/g52-cross-full.log`; bench logs `/home/ctyun/g52-bench48.log`, `/home/ctyun/g52-bench.log`.
- Repair probes: `/home/ctyun/g52-repair-test.log` (run 3: 6/10, A/B/E/D3 pass, D1/D2 refuse as blocked).
- Progress: `~/workspace/goals/25027/hidden_files/g52-impl-progress.txt`; box `/media/vdb/g52-impl/progress.txt`.
- Census probes: 41 `q_g52_*.esa` in `/media/vdb/g37-census/` (tar md5 `11a20c82b8a077c50ca08c1a3e0da14d`).

## §8 Deferred registration (muse ruling #41826, option (a) — closed 2026-12-08 22:10 CST)

Ruling (muse #41826, 2026-12-08 22:10:30 CST, to beacon): close per (a) at 177/183 — positives 236/239, negatives 65/65, MISMATCH 0, cross 9/9 unchanged, other numbers as booked in this RESULT. D1 and D2 are registered as deferred items, each with its mechanism requirement; each gets its own separate gate later, no scope expansion in this gate.

- D1 — Tri forward order sensitivity (`q_g52_tri_fwd`, `m_tri_fwd`): deferred. Mechanism required: forwarding-aware trace typing — widen a parameter to Tri only when the function body forwards it to a Tri/Dual callee. The attempted `(I64, F64) → Dual` trace change caused five regressions (guard_isnum_num, dual_ret_order, list_nest_ord_rt, dual_atom_fwd, dual_atom_ret) and was fully reverted (§4.2); do not retry the same shape.
- D2 — container-guard mixed calls (`q_g52_guard_is_list`, `q_g52_guard_is_tuple`, `q_g52_guard_is_map`): deferred. Mechanism required: a new "container|scalar" union parameter kind (`Ty` has no union/dynamic form); scale comparable to Dual/Tri/BL.

Close-out numbers: census 177/183 (emit 179, build-exe 179, exe 177), positives 236/239, negatives 65/65, MISMATCH 0, cross 9/9, bench48 47/48, bench54 54, cargo zero warnings, pin f6880394… unchanged. **Gate 52 is CLOSED per ruling (a).**
