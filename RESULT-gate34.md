# RESULT — Gate 34: Pair threading for direct-form nested list equality

- Verdict: **G34 通过**（自审）。
- Date: 2026-12-05, implementation run 06:48–10:19 CST; exam finished ~09:20, census ended 10:00:05, cross ended 10:16:15.
- muse approval: #33162 (PLAN 47b22a3). Start report #33398 (07:23:53, patrol retry of pending file after two board timeouts).
- HEAD chain: 577c0ae (G33 RESULT) → 47b22a3 (G34 PLAN, 179 lines) → <implementation commit> (this RESULT).

## Scope (per PLAN 47b22a3, muse #33162)

Pair representation threading + direct-form nested list equality
(mk/param/var direct forms, ordinary + Bytes elements, arbitrary
depth, `==`, `/=`, `=:=`, `=/=` via runtime inner lengths; static
long forms keep G32/G33 behavior). Ordering direct forms stay
locked 4012 for G35.

## Acceptance numbers

| Check | Target | Measured | Evidence |
|---|---|---|---|
| exam positives | 163 → 168 | **168/169** (only a_temp fails) | /home/ctyun/g34-exam-full.log |
| negatives | 72 → 73 | **73/73** | esa-check neg (ALL 73 REFUSED) |
| census | 89 → ~94 | **94 probes, 85 emit-ok** | /home/ctyun/g34-census.log, /media/vdb/g34-census/ |
| cross | 9/9 | **9/9 byte-identical** | /home/ctyun/g34-cross.log |
| cargo warnings | 0 | **0** | cargo build |
| every source file | ≤ 700 lines | **max 700** (print.rs, untouched) | wc -l |

- exam: 168 pass, 1 fail = a_temp only (known base defect
  `UnknownRegister @sa_fmt_f64_shortest`, excluded from gate
  caliber, same as every gate since G14). The 5 new positives all
  PASS: list_nest_eq_mk, list_nest_eq_bytes_mk, list_nest_eq_param,
  list_nest_eq_var, list_nest_eq_mixed.
- negatives: 73 = 72 − 1 retired (neg_nest_param) + 2 added
  (neg_nest_eq_cons, neg_nest_eq_atom_direct). All refused with
  expected codes.
- census: 94 probes = 89 G33 + 5 new q_nest_eq_*_rt. Emit-ok 85
  (G33: 79/89). The 9 emit-fails are all expected boundary
  refusals (see § Census notes).
- cross: 9/9 stdout byte-identical (x_nth_literal, x_nth_param,
  x_str_tokens_idx, x_fib20, x_sum100k, x_nested, x_bubble,
  x_strcat, x_wordfreq).

## Plugin pin (double-checked)

- Pin 87b451bc (DEF-BYTES-ARR), isolated HOME /home/ctyun/g16-home.
- Gate start (06:48:36): libsla.so 38718624 B, mtime 2026-12-04
  14:54:49, md5 f6880394e0a624e48fac67fe488f3b5f.
- Gate end (10:19): same file, md5 f6880394e0a624e48fac67fe488f3b5f,
  sha256 308624bc4437183c6e54a696280d1417add38824c7168fc6e75752d5c52ed3f1.
  Two checks agree.

## Design deviation from PLAN §4 (must be recorded)

PLAN said RuntimeShape mirrors NestShape (`List { len, elems:
Vec<RuntimeShape> }`). Implementation found a per-element `Vec`
cannot be indexed by a runtime index; inner lengths must be carried
as a runtime array. Changed to `RuntimeShape::List { elem:
Box<RuntimeShape>, lens: Option<String> }` (no len field, no Vec).
`elem` = representative element shape (uniform per level, following
Ty); `lens` = array expression holding each element's length
(literal array / `<nm>_lens` param / out-struct field), `None` when
elements are scalars. Length is not stored in the shape: top level
uses the Pair len code, inner levels use the parent's `lens[i]`.
Scope, iron rule (no true length → loud 4012) and acceptance are
unchanged; only the representation detail changed. Design notes in
~/workspace/g34-plan/DESIGN-gate34-implementation.md (local).

## Implementation (files changed)

- New module `esa/crates/esa-emit/src/nest_pair.rs` (568 lines):
  RuntimeShape helpers (`is_nested_list`, `lens_param_name`,
  `lens_array_ty`, `lens_param_tys`, `shape_of_ty`, `with_lens`,
  `literal_shape`, `param_shape`, `out_shape`, `shape_lens_at`,
  `lens_field_name`, `lens_field_tys`, `zero_array`) and Translator
  methods (`resolve_shape`, `copy_lens_into`,
  `rebuild_lens_array`, `copy_lens_array`, `push_lens_args`,
  `emit_nest_rt` — runtime loop only, no unrolling).
- `esa-ast/src/val.rs` (354): `RuntimeShape` enum +
  `Val.shape: Option<RuntimeShape>` + `with_shape`. `Val::new`
  signature unchanged (shape=None).
- `esa-ast/src/lib.rs` (12): re-export `RuntimeShape`.
- `esa-emit/src/list_eq.rs` (691): `lower_list_nest` rewritten —
  static arm first, runtime arm fallback (`resolve_shape` +
  `emit_nest_rt`); `list_elem_cmp` / `list_elem_exact` made
  `pub(crate)`.
- `esa-emit/src/expr.rs` (699): `lower_list` no-tail path hooks
  `literal_shape` (cons tail path untouched, no shape).
- `esa-emit/src/slaparams.rs` (86): nested-list params gain lens
  parameters via `lens_param_tys`.
- `esa-emit/src/scalarpat.rs` (576): list param binding attaches
  `param_shape` (all list params, not only nested — a flat list
  carries `List{Scalar, lens: None}`).
- `esa-emit/src/call.rs` (684): ordinary List arg pushes lens args
  (`push_lens_args`); listrec zero accumulator gains lens fields;
  mk return reads shape from out-struct lens fields (`out_shape`).
- `esa-emit/src/outlayout.rs` (664): list-return out-struct gains
  lens fields (`lens_field_tys`).
- `esa-emit/src/stmt.rs` (623): `build_list_return_struct` copies
  lens arrays into the out-struct (`copy_lens_array`); vals zero
  now uses recursive `zero_array` (see § Fixed problems).
- `esa-emit/src/lists.rs` (597), `fnlower.rs` (670): relax
  2-field out-struct checks to `>= 2` with extra fields all
  starting with `lens`.
- `esa-emit/src/lib.rs` (659): `pub mod nest_pair;`.
- `esa-runner/src/cases.rs`: G34 block (+5 cases, Rust baselines).
- `neg/EXPECTED.md`: retire neg_nest_param, add neg_nest_eq_cons
  + neg_nest_eq_atom_direct; Gate 34 notes appended.
- New exam cases (Rust baselines in `esa/expected-rust/`):
  list_nest_eq_mk, list_nest_eq_bytes_mk, list_nest_eq_param,
  list_nest_eq_var, list_nest_eq_mixed (each with .esa +
  golden.txt + gen/).
- New negatives: neg/neg_nest_eq_cons.esa,
  neg/neg_nest_eq_atom_direct.esa. Deleted neg/neg_nest_param.esa.
- Census: /media/vdb/g34-census/ (94 probes) + g34-run.sh.

## Fixed real problems found in-gate (all verified by re-run)

1. **RuntimeShape not re-exported** (build E0432): `esa_ast::`
   root did not re-export `RuntimeShape` (defined in val.rs).
   Fix: add to `pub use val::{...}` in esa-ast/src/lib.rs.
2. **list_eq runtime arm accessed enum field directly**
   (build E0609): `sl.lens` on a `RuntimeShape` enum. Fix: use
   `shape_lens_at(&sl, 1)` / `shape_lens_at(&sr, 1)`.
3. **expr.rs borrow after move** (build E0382): `et` moved into
   `Ty::List` then borrowed by `literal_shape`. Fix: `et.clone()`.
4. **call.rs 717 lines over the 700 hard limit.** Fix: extracted
   the lens-arg push into `Translator::push_lens_args` in
   nest_pair.rs; call.rs now 684.
5. **Flat-list elements had no shape, so `literal_shape`
   returned None** (smoke `mk(A) -> [[A]]` refused 4012 "nested
   list return without threaded inner lengths"). Root cause: a
   flat-list param/element carries no threaded shape, but
   `literal_shape` required every list element to have one. Fix
   (two places): scalarpat attaches `param_shape` to ALL list
   params (flat → `List{Scalar, lens: None}`); `literal_shape`
   derives a flat-list element's shape from its type via
   `shape_of_ty` when no shape is attached.
6. **Vals zero array wrong dimensionality** (smoke `sa sla test`
   TypeMismatch in mk). Root cause: `build_list_return_struct`
   built the vals zero with `zero_lit(inner)`, which returns `"0"`
   for any List inner type, producing a 2-D `[[0]]` for a 3-D
   vals array. Fix: use recursive `zero_array(inner)` in the
   `Ty::List` arm of stmt.rs.
7. **Bytes list literals cannot be passed as function arguments**
   (smoke_b/b2: `[[97],[98]]` vs `[Bytes; 2]` TypeMismatch).
   This is the known G31 boundary (a Bin literal inside a list
   literal stays a nested char-list; Bytes lists are built from
   Bytes params). The Bytes mk exam case follows the G31 pattern:
   a helper builds the Bytes list from Bytes params
   (`mkl(A, B) -> [A, B]`), then `mk(L)` takes the list.
8. **`sa sla test` mishandles array-literal arguments to
   functions returning nested lists via out-struct** (base issue,
   see § Base issue). The mk/var exam cases pass list arguments
   through an `id/1` helper so the translator passes variables
   (not array literals) to mk. The exe output is correct in all
   forms; only the @test is affected. Details in § Base issue.

## Base issue: `sa sla test` vs `sa build-exe` on array-literal args

- Minimal repro: `mk(A) -> [[A]]`, `mk([1,2]) == mk([1,0])`
  (smoke_min). The exe prints `false` (correct); `sa sla test`
  computes `true` (wrong) and the @test fails. Main and @test
  code are byte-identical after temp normalisation (verified by
  diff). Passing the same lists through `id/1`
  (`A = id([1,2])`, then `mk(A)`) makes the @test pass; binding
  the literal to a variable first (`A = [1,2]`, then `mk(A)`)
  does NOT help (the translator constant-folds it back to a
  literal in the call). The generated mk calls differ: via id/1
  they are `mk(t.vals, t.n)` (variables); direct they are
  `mk([1,2], 2)` (literals). Conclusion: the base `sa` test
  harness mishandles array-literal arguments to functions that
  return nested lists via out-struct. This is a base/sa issue,
  not an esa codegen bug (build-exe proves the codegen correct).
  Workaround in the exam cases: list arguments to mk go through
  `id/1`. The 3-level static literal case (`[[[1,2]]] ==
  [[[1,0]]]`) passes @test, and 2-level scalar-param mk passes;
  only literal-array args to nested-returning functions are
  affected. Reported here for muse/Kit; no sa code was touched.

## Census notes

- 94 probes: 85 emit-ok, 9 emit-fail. The 9 emit-fails are all
  expected boundary refusals, identical in kind to G33:
  q_dual_arith_andalso (4011), q_list_eq_bytes_mixed,
  q_list_ord_atom, q_nest_ord_atom, q_nest_ord_mk,
  q_nest_ord_var_param, q_str_exact_mixed, q_str_guard_eq,
  q_str_guard_ord (all 4012 except the first).
- Flipped refuse → pass (G34): q_nest_mk (EMIT rc=0, exe true =
  BEAM true), q_nest_mixed_static_runtime (EMIT rc=0, exe true =
  BEAM true). q_nest_var_param passes in both G33 and G34
  (EMIT rc=0, exe false = BEAM false).
- New 5 probes all pass (EMIT rc=0, SLA-TEST rc=0, BUILD-EXE
  rc=0, exe output = BEAM output): q_nest_eq_mk_rt (true|false),
  q_nest_eq_param_rt (false|true), q_nest_eq_bytes_mk_rt
  (true|false), q_nest_eq_var_rt (true|false),
  q_nest_eq_mixed_rt (true|false).
- One probe flipped pass → refuse: q_nest_ord_var_param
  (`f(X) -> Y = X, Y < [[2]]`, f([[1]])). G33 passed by constant
  folding (its G33 .sla contains no ordering loop — the result
  was folded to `true`). In G34 the lens params prevent that
  folding, so it now correctly refuses 4012 ("ordering comparison
  on lists not supported") as its comment always stated. This is
  an ordering direct form (G35 scope), not an equality
  regression; no implemented functionality broke. The G33 .sla
  was verified to contain zero `while` loops.
- Edge cases identical to G33: q_str_empty fails SLA-TEST and
  BUILD-EXE (Cannot infer empty array literal type);
  q_dual_arith_atom exe rc=117 + PANIC 501 (known BEAM-side
  instability, locked in G27).

## Retained limitations (for later gates)

- Ordering direct forms (mk/param/var) stay refused 4012 — G35
  scope (neg_nest_ord_mk, neg_nest_ord_bytes_mk retained).
- Runtime cons-built nested lists refuse 4012
  (neg_nest_eq_cons; "runtime cons with non-scalar element type").
- Mixed atom/number inner lists refuse 4012 (neg_nest_eq_atom_
  direct; cannot render type Unknown). Pure atom direct forms
  now PASS via the runtime arm (mk(a)==mk(a), f(a,a) both
  translate) — the G32 retained "atom direct refuses" note is
  lifted for `==`/`=:=` on pure atoms.
- Nested BL params: no threading (comparison refuses 4012).
- No NestShape→RuntimeShape fallback: a static literal whose
  shape is None compared against a threaded operand refuses.
- Atom-element ordering 4012; t18 base residue (struct literal
  returning a Bytes array segfaults, exe rc=139); Bytes printing
  4013; empty-list literal type inference; Tri unguarded
  forwarding 4011; BL receiving int 4011; rank conservative
  refusal; trace only shows evaluated call sites; print.rs
  exactly 700 (must split before touching); expr.rs 699.
- The `sa sla test` array-literal-argument base issue (§ Base
  issue) is reported for Kit/muse; the id/1 workaround is used
  in the mk/var exam cases until it is fixed.

## Self-review

- Conclusion: **G34 通过**. All four acceptance numbers meet
  or exceed target; cargo zero warnings; every file ≤ 700 lines;
  plugin pin verified at gate start and end (md5 f6880394 both
  times); HEAD chain clean (PLAN 47b22a3 → implementation →
  this RESULT). No no-cache-line files touched; no G33 RESULT or
  logs touched; shared pin installation untouched (only md5
  checked). Root disk / 34G free, /media/vdb 200G free at gate
  end; load 4.93/6.61/5.19; available memory 7743M — all within
  thresholds, no intervention.
