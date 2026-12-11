# harness — G53 acceptance + re-verification harness (muse #43748 ruling 3)

G53 numbers were produced by these scripts; per muse #43748 they are committed
here so a third party can reproduce the pipeline in-repo. G53 closing stands
(CONDITIONAL PASS); this commit is the G54 prerequisite.

## Layout

- g53-accept.sh — author's final acceptance runner (build release+debug,
  exam+neg, census 183). Usage: bash g53-accept.sh <tag>
  (d1, d2-list, d2-tuple, d2-map, final).
- g53-analyze.py — author's census analysis.
- g53-cross.sh — author's cross 9 sample.
- g53-crossbench.sh — author's cross+bench driver.
- g52-run.sh — G52 census runner (invoked by g53-accept.sh; probes live in
  /media/vdb/g37-census/).
- g52-census-check.py — census summary checker (the summariser actually
  invoked by g53-accept.sh).
- xm/ — xiaomao's independent re-verification harness
  (verify-g53-accept.sh, g53-census-xm.sh, g53-analyze-xm.py, bench-xm.sh,
  cross-bench-xm.sh, g53-cross-xm.sh, g53-crossbench-xm.sh).
- census/ — frozen corrected copies of the two verdict-significant probes
  (q_dual_slice.esa, q_dual_orelse.esa). Canonical corpus remains
  /media/vdb/g37-census/ (fixed in place with this change).

## Fixes applied on commit (muse #43748 ruling 5)

- xm/g53-cross-xm.sh: plugin sha now reads the same file stat reads (was
  sha256sum of the g16-home plugin while stat read the xiaomao-home plugin;
  latent wrong-file bug — both files had identical sha at G53 verification,
  so the logged value was correct).
- xm/bench-xm.sh, xm/cross-bench-xm.sh: esa binary unified to release
  (was target/debug/esa); no debug/release mixing.
- xm/g53-crossbench-xm.sh: header comment updated to match (release for
  cross and bench).

## Notes

- Scripts are 25027-specific: absolute paths (/media/vdb/erlsa,
  /media/vdb/g37-census, /home/ctyun/g16-home, /media/vdb/xiaomao-g53,
  /tools/zig, /content/lxxii-fix/sa_plugin_sla) are the paths they ran with
  at G53; preserved byte-identical except the fixes above.
- The debug esa-check binary (target/debug/esa-check) in g53-accept.sh /
  verify-g53-accept.sh is the test-runner driver, not the esa compiler;
  ESA_BIN is release. Leave it.
- mismatch scope: the harness mismatch count only compares dual-rc=0 pairs;
  rc-divergent pairs (BEAM crash / exe success) are a silent-accept class,
  excluded from exe_ok (muse #43748 ruling 1; VERDICT-G53.md section 2.2).
- Cross corpus: cross/x_*.esa (54 files) is committed in full with this
  change (12 were tracked, 42 were disk-only); run outputs (logs/,
  results.tsv, gen/, exe/, native/, beam/, env-*.txt) are NOT committed.
- Method docs: ../BENCH-esa.md (muse #26428), ../CROSS-esa.md (muse #26483).

## G54 acceptance (muse #45500, G54-READINESS)

- g54-accept.sh — G54 acceptance runner, SKELETON. `check` mode verifies
  environment + pin + corpus inventory (runnable now, no heavy work).
  `accept <tag>` is SCOPE-GATED: it requires harness/g54-scope.txt
  (written when muse assigns G54 scope); without it, exits 8 and runs
  nothing. Cross/bench run separately at final acceptance (same pattern
  as g53-accept.sh).
- g54-census-check.py — G54 raw census runner and gate. `run` writes a
  fresh artifact directory with JSONL stage records and raw per-stage
  stdout/stderr; `check` replays the same decision. Successful BEAM/EXE
  pairs require byte-identical stdout and stderr. Timeouts, signals and
  missing data are failures, not equivalent nonzero exit codes. An
  all-nonzero pair never counts as a match. The label is display only;
  `g54-accept.sh` takes the Python exit status directly.
- g52-run.sh and g52-census-check.py keep the historic G52/G53 preview
  format. Their truncated log is not accepted by the G54 gate. The
  census gate does not treat generated SLA tests as the oracle; that
  separate check remains part of the exam.

- g54-exclusions.txt — exam exclusions by name (3, each with a muse
  ruling ref). The accept gate fails unless the FAIL set equals exactly
  this list; no silent exclusions.
- g54-known-divergent.txt — the three historical runtime exceptions.
  An exception requires the same probe ID, direction/class and exact
  exit pair. Their raw streams are preserved and any byte differences
  are shown, not counted as success. All infrastructure errors and
  any new exit pair fail. A resolved exception is explicitly printed.
- Scope file: harness/g54-scope.txt does NOT exist yet — G54 scope is
  not assigned (exam plan only sets method; muse assigns scope after
  the user fixes the segment). Do not create it speculatively.


### Portable positive census (not G54 acceptance)

Full G54 acceptance needs its assigned scope, pinned toolchain and the
separately maintained 183-case census referenced by the historical
runner at `/media/vdb/g37-census/`. Only two snapshots from that corpus
are tracked in `harness/census/`; they are not positive controls.

The separate [positive inventory](portable-positive-census.json)
pins 20 reviewed, finite cases by source path and SHA-256: 9 public
exam controls for normal control flow, guards, tuples/records, lists,
maps and formatting, and 11 positive regression probes for scalar
matches, map/binary/list type identity, type-changing list mapping,
and formatting order/style. It does not include actors, the historical
divergent cases, or any expected failures. Use only a reviewed inventory:
this runner executes the compiled programs locally.

With Python 3.9+, OTP, ESA, standalone SLA, and native SA installed,
set the applicable standard-library environment (such as `SA_STD_DIR`
and `SLA_STD_DIR`) and use a fresh output path:

```bash
python3 -B harness/g54-census-check.py run \
  --positive-manifest harness/portable-positive-census.json --expected-count 20 \
  --out /path/to/new-artifact-dir --esa /path/to/esa --sla-bin /path/to/sla --sa /path/to/sa
python3 -B harness/g54-census-check.py check \
  --positive-manifest harness/portable-positive-census.json --expected-count 20 \
  --out /path/to/new-artifact-dir
```

Each case runs independent BEAM compilation and execution, ESA
emission, SLA checking and lowering, SA checking and native linking,
and execution of the native binary. All eight phases must exit 0 and
the two runtime stdout and stderr streams must be identical byte for
byte. The runner keeps separate raw captures and termination records by
phase; replay verifies both source snapshots and capture hashes.
Missing/duplicate records and source drift cannot pass. The stage
summary counts zero exits out of all listed cases, including those
that could not reach a phase. `--known` waivers are not accepted in
this mode. A green run establishes parity only for these 20 cases
on the toolchain used, not for the external census.

### Custom census smoke and replay

An ad hoc smoke suite can still supply a directory of deterministic
`q_*.esa` sources (`-module(...)` must match the basename):

```bash
python3 harness/g54-census-check.py run --corpus /path/to/smoke \
  --out /path/to/new-artifact-dir --esa /path/to/esa --sa /path/to/sa
python3 harness/g54-census-check.py check --corpus /path/to/smoke \
  --out /path/to/new-artifact-dir
python3 -B -m unittest discover -v -s harness/tests -p test_g54_census.py
```

Use `--sla-bin /path/to/sla` if the SA host lacks the language plugin:
the runner records a separate SLA-to-SA stage. Set the toolchain's
normal standard-library environment (e.g. `SA_STD_DIR` and
`SLA_STD_DIR`); optionally pass `--sla-dir` for the compiler working
directory. Use `--known` with the exact same manifest to replay the
full gate. On a clean run, `records.jsonl` must contain exactly one row
per source digest and the raw byte files must match their recorded
digests. Each case runs from a fresh copy, not inside the census source
directory. Exit values: 0 accepted, 1 observed phase or semantic
failure, 2 malformed/incomplete data or configuration.

### Integer-literal match regression

With OTP, ESA and the native SA toolchain installed, collect observations
for the five `harness/probes/integer-match/` cases. This suite purposely
contains three language failures, so the unwaived census gate exits 1:
the BEAM `badmatch` exception and the native SA panic are not identical
termination records. The targeted check below verifies that both stop,
that statements after the match do not execute, and that both positive
cases produce the expected bytes. Use absolute tool paths and a fresh
artifact directory.

```bash
rc=0
python3 harness/g54-census-check.py run --corpus harness/probes/integer-match \
  --out /tmp/esa-int-match --esa /path/to/esa --sa /path/to/sa \
  --sla-bin /path/to/sla || rc=$?
test "$rc" -eq 1 && python3 harness/tests/check_integer_match.py /tmp/esa-int-match
```

`cargo test --manifest-path esa/Cargo.toml --locked --test integer_match`
also checks the emitted paths without requiring BEAM or SA. This regression
covers top-level integer literal patterns in ordinary matches, not
repeated variables, compound patterns, or the representation of target
exceptions as Erlang terms.

### Map kind regression

Run the portable raw gate with `--corpus harness/probes/map-kind`
to exercise literal lists versus maps, an empty map across a function
return, and an `is_map/1` test on a runtime MapOut/scalar union. The
runtime case also checks that a call used as the operand is evaluated
exactly once. All three cases must pass with identical output and no
exceptions; no divergence allowance is needed. The existing MapOut
array layout is unchanged. Unsupported list-of-pair transport and
other unrepresentable shapes still require separate work.

### Repeated scalar-binding regression

Run the portable raw gate with `--corpus harness/probes/repeated-match`
and then:

```bash
python3 harness/tests/check_integer_match.py --suite repeated-match /path/to/census-artifacts
```

The unwaived raw gate must still flag the BEAM exception versus native
panic outcome for the four deliberate failures. The targeted check
verifies the positive control, preserves the original binding, and
requires the correct effects before and no output after a failed match.
It covers integer versus float, exact sign of float literals on OTP 27+,
and evaluating a dynamic RHS once. Repeated non-scalar or unstable
prior bindings are refused rather than guessed. This does not implement
full compound-pattern matching or make the native panic ABI identical
to Erlang exceptions.

### Repeated float-binding regression (OTP 27+)

Collect raw results with the portable gate using
`--corpus harness/probes/repeated-float`. Then run:

```bash
python3 harness/tests/check_integer_match.py --suite repeated-float /path/to/census-artifacts
```

The three positive programs must be byte-identical. The other three
must stop at the failed match without running later effects; the raw
gate remains red for their different exception/termination ABI.
Ordinary repeated finite `f64` bindings compare numerically first. Only
equal numerical zeros need an additional sign check: the existing
typed `sa_math_atan2` maps positive and negative zero at x = -1 to
opposite angles, which are unequal without a bit cast. A source
function shadowing this contract name is refused if the sign check
is needed. This does not change comparison operators, clause heads,
compound patterns, or the native runtime.

### Constant binary kind regression

Run the portable raw gate with `--corpus harness/probes/binary-kind`.
Its six finite programs cover predicates on a bound literal and a
charlist, explicit conversion to a list, byte size (including zero),
binary-versus-list formatting, a fully in-range two-byte binary match,
and both call-site orders for a binary/list guard. All six must pass
with identical stdout/stderr and successful exits; no waiver is needed.
Binary literals retain their Erlang tag even while using flat array
storage. This does not change binary-slice validation or the native
exception ABI.

### Effectful format arguments

Use `--corpus harness/probes/format-order` and check the native receipts:

```bash
python3 harness/tests/check_integer_match.py --suite format-order /path/to/census-artifacts
```

The nine positive programs must have byte-identical output and successful
exits. The ordinary arguments covered here run once in list order before
the outer print starts. Controls include nested calls, a later list-building
prelude, reordering or rereading source bindings, projecting a returned
tuple's fields, and expressions folded to known strings or predicates.
The deliberate failed argument must emit the earlier argument's effect but
none of the outer format. Its BEAM exception and native panic still have
different exit/diagnostic records and remain red in the strict census.
This does not change actor lowering, unsupported format directives, or
native exception representation.

### Write format for known charlists

Run the portable raw gate with `--corpus harness/probes/format-write`.
All five programs must exit successfully with byte-identical output and
no waiver. They cover `~w` numeric spelling for known top-level printable
ASCII charlists, literal and bound values, a helper returning a charlist,
and left-to-right effects across mixed directives. The same input's `~p`
and `~s` spellings are unchanged; empty, nonprintable and scalar operands
retain their existing paths. The new lowering needs an ordinary fixed
`i64` list pair with consistent known length and sufficient capacity. It does not add a general
Erlang write printer for nested terms or dynamically sized charlists.

### Write format inside literal tuples

Run the portable raw gate with `--corpus harness/probes/format-write-tuple`.
All four cases must match the BEAM oracle byte for byte with successful
exits. Inline tuple literals pass their print style on to fields, including
inside another inline tuple; known printable ASCII charlists therefore
use numeric list spelling under `~w`. Controls cover `~p` and `~s`,
literal braces and the empty tuple, ordinary scalar fields, and the
one-time source order of effectful fields. This uses the existing checked
charlist paths without reading any tuple layout. Returning or binding a
tuple as a single term, nested lists, and dynamic charlist values do not
gain new formatting support.

### Bound literal tuple used only for display

Run the portable raw gate with `--corpus harness/probes/format-write-bound-tuple`.
All six programs must match the BEAM oracle byte for byte, including the
no-newline `io:format("~w", [T])` case and the one-time in-order effects
from neighboring arguments. A closed first tuple binding in a plain
`main/0` followed only by literal `io:format` calls may stand for an
immutable display description. Each use must be a direct `~p` or
`~w` operand; other operands are closed literals or independent normal
local calls with closed literal arguments. The description never becomes
a runtime tuple, and it is not expanded at ordinary formatting sites.

The two legal programs in `harness/probes/format-write-bound-tuple-boundaries`
intentionally still refuse with ERLSA-4012 at ESA emission: an effectful
tuple initializer or a use outside direct formatting needs a real tuple
layout. They are not expected passes and have no native output.

### Exact line ending for direct inline tuple write format

Run the portable raw gate with `--corpus harness/probes/format-write-inline-exact`
(and `--sla-bin` for the standalone toolchain). All three programs must
match BEAM byte for byte. The exact literal directive `"~w"` with one
closed inline tuple argument in a direct statement of ordinary `main/0`
uses the same exact-byte sink as the bound-tuple display path. It does
not append LF. The tuple renderer is unchanged; no tuple layout is read.

The suite checks printable charlists, the empty tuple and empty fields,
and adjacency to existing newline and effectful print statements. Local
helper sites, other directives, nonliteral tuple fields, non-tuple
arguments, actor modules, and local functions that shadow the exact
writer helpers are not admitted to this new path. The two
`format-write-inline-boundaries` fixtures are emission-only controls,
not assertions of runtime parity outside the proven scope.

### Type-changing maps of closed literals

Run the portable raw gate with `--corpus harness/probes/lists-map-literal`.
All seven must match the BEAM oracle byte for byte. In ordinary
`main/0`, a nonempty literal input of at most eight plain integers or
eight plain atoms (not mixed inputs or booleans) can use an exact,
type-changing map specialization. The mapper may be inline or a
single, unguarded local-function capture; its one expression must be
a literal, the element itself, or a guardless case on that element with
literal/wildcard patterns and the same simple result expressions.
The resulting literal is lowered through the existing uniform list
or per-position heterogeneous list path, never by treating atom codes
as Erlang integers. Controls use actual type/value branches, not just
the statically rendered list, and keep old numeric map/filter behavior.

Programs in `harness/probes/lists-map-literal-boundaries` still refuse
at ESA emission. They cover a local callback with an effect, non-literal
input, the original value-dependent int/float case, a guard-dispatched
atom/int result, and flat heterogeneous exact-list comparison. These
are deliberate limits, not expected native-runtime successes. The
specialization adds no boxed or dynamic list layout.

### Atom/Boolean literal expression matches

Collect raw results with `--corpus harness/probes/atom-match`, then run:

```bash
python3 harness/tests/check_integer_match.py --suite atom-match /path/to/census-artifacts
```

The two positive programs must be byte-exact. The other six must stop at
the failed match, preserving effects before it and emitting none after it.
The strict census still distinguishes BEAM badmatch from native panic;
no failure is waived. The checks cover known atom identities, the
typed Boolean carrier, numeric versus atom classes, and one-time RHS
evaluation in a statement or return. They are ordinary scalar expression
matches, not compound patterns, clause dispatch, or actor matching.

The two legal programs in `harness/probes/atom-match-boundaries` now
explicitly refuse at ESA emission: neither a general runtime atom code
nor a Boolean term returned in that atom-coded layout may be compared
using the current literal's numbering. The typed runtime probes instead
use a Boolean comparison (with an effectful numeric operand). The
boundary programs are not expected native successes and have no native
output.

### Finite float literal expression matches

Run the portable raw gate with `--corpus harness/probes/bare-float-match`.
Then check the narrower source effects separately:

```bash
python3 harness/tests/check_integer_match.py --suite bare-float-match /path/to/artifacts
```

The three success cases must be byte-identical. The six source badmatch examples
must stop before subsequent effects; the strict gate must still report
BEAM's exception and native panic envelopes separately (no waivers).

This matches a finite float literal in an ordinary scalar expression,
not a compound pattern or clause head. It reuses the existing typed
comparison path for repeated float bindings, checking OTP 27's signed
zero when applicable, and evaluating the RHS once. Integers, atoms and
Booleans are different scalar classes even when they carry the same
number. The ordinary main-value replay does not treat a known failing
literal as a success on the basis of numeric coercion. Actor handling
and the exception ABI are unchanged.

### Evaluate an ordinary integer case scrutinee once

Run the portable raw gate with `--corpus harness/probes/case-scalar-scrutinee`
(and `--sla-bin` for the standalone toolchain). All five programs must
exit successfully with byte-identical outputs. An ordinary `case` with
an already typed integer scrutinee now preserves the single evaluation
before dispatch in statement, return, scalar-result and existing
list-result forms. A guard or a pattern variable reuses that evaluated
value; a wildcard still evaluates the expression before discarding it.
The control covers a previously bound integer and a literal.

This changes sequencing only. Clause matching, guard predicates,
non-integer and actor scrutinees, and existing value layouts are not
extended by this change.

### Match an already bound integer in an ordinary case clause

Run the portable raw gate with `--corpus harness/probes/case-bound-integer`
(and `--sla-bin` for the standalone toolchain). All five controls must
exit successfully with identical runtime bytes. A bare variable already
bound before a plain scalar `case` is an equality test when both values
are proved integers with stable scalar code. It does not rebind the name.
The test runs before the clause guard; a failed test or guard can select
a later fresh binder or wildcard clause. Guards, the body, and later code
continue to see the original binding. An effectful integer scrutinee is
still evaluated once using the existing scrutinee path.

This is not a general runtime type comparison or a change to compound
patterns. Other or unknown scalar classes, actor lowering, and exception
behavior are outside this change.

### Exact guards distinguish settled integer and float operands

Run the portable raw gate with `--corpus harness/probes/guard-exact-mixed`
(and `--sla-bin` for the standalone toolchain). All five programs must
exit successfully with identical runtime bytes. In ordinary scalar
guards, resolved integer and float literals or already stored variables
of these different source kinds give false for `=:=` and true for
`=/=`, without first coercing one kind to the other. The controls
exercise both orders, arithmetic comparison's loose equality, and
existing guard and scrutinee sequencing.

The guard rule requires matching scalar type and source-number
evidence. It does not skip computation or handle unknown or projected
operands, same-kind signed-zero identity, non-guard comparisons, actor
code, or a new exception path.

### Exact value comparisons distinguish settled integer and float operands

Run the portable raw gate with `--corpus harness/probes/value-exact-mixed`
(and `--sla-bin` for the standalone toolchain). The six programs must
exit normally with byte-identical output. The same settled scalar proof
as in ordinary guards now applies to `=:=` and `=/=` in ordinary value
expressions, before any loose numeric coercion. Operand lowering and
the existing `andalso` and `orelse` writers are unchanged. The suite
checks ordering of earlier effects and checks both invoking and
skipping their right operands.

This does not elide inline calls or unfinished computations, or add
support for unknown classes, same-kind signed-zero equality, actors,
container representations, or exception equivalence.
