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

## G54 readiness skeleton (muse #45500, G54-READINESS)

- g54-accept.sh — G54 acceptance runner, SKELETON. `check` mode verifies
  environment + pin + corpus inventory (runnable now, no heavy work).
  `accept <tag>` is SCOPE-GATED: it requires harness/g54-scope.txt
  (written when muse assigns G54 scope); without it, exits 8 and runs
  nothing. Cross/bench run separately at final acceptance (same pattern
  as g53-accept.sh).
- g54-census-check.py — census summary checker implementing the
  FULL-COMPARISON rule (muse #43748 ruling 1): exe_ok counts only
  dual-rc=0 + stdout-identical pairs; rc-divergent pairs are listed as
  silent_accept / both_fail_divergent, never counted in exe_ok or
  mismatch. Supersedes g52-census-check.py (dual-rc=0-only comparison)
  for G54; g52's checker stays untouched as the G53 record.
- g54-exclusions.txt — exam exclusions by name (3, each with a muse
  ruling ref). The accept gate fails unless the FAIL set equals exactly
  this list; no silent exclusions.
- g54-known-divergent.txt — registered rc-divergent census pairs
  (q_dual_slice silent-accept; q_dual_arith_atom + q_dual_orelse
  both-fail-divergent). The accept gate fails on any divergent pair
  not listed here.
- Scope file: harness/g54-scope.txt does NOT exist yet — G54 scope is
  not assigned (exam plan only sets method; muse assigns scope after
  the user fixes the segment). Do not create it speculatively.
