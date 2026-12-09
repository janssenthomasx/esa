#!/bin/bash
# G53 independent re-verification (xiaomao) — adapted from g53-accept.sh.
# Builds MY clone at 44fece5, runs exam+neg, then census (183 probes).
# All paths under /media/vdb/xiaomao-g53 (data disk); nothing on /home or /tmp
# except transit. Logs land on disk first (direct redirection, never tee).
# Usage: bash verify-g53-accept.sh <tag>
set -u
TAG="${1:?tag required}"
BASE=/media/vdb/xiaomao-g53
PROG=$BASE/progress.txt
LOGDIR=$BASE/logs
ESA_DIR=$BASE/erlsa/esa
export HOME=$BASE/home
export CARGO_HOME=$BASE/cargo-home
export SA_PLUGIN_DEV=1
export PATH=/tools/zig:$PATH
echo "G53-VERIFY accept [$TAG] started $(date '+%F %T %Z') pid $$" >> "$PROG"
deadline=$(( $(date +%s) + 2*3600 ))
while :; do
  heavy=$(ps -eo comm= | grep -c -E '^(sa|zig|cargo|rustc)$' || true)
  load1=$(awk '{print $1}' /proc/loadavg)
  load_ok=$(awk -v l="$load1" 'BEGIN { print (l < 6.0) ? 1 : 0 }')
  if [ "$heavy" -eq 0 ] && [ "$load_ok" -eq 1 ]; then break; fi
  if [ "$(date +%s)" -ge "$deadline" ]; then echo "G53_VERIFY_${TAG}_WAIT_TIMEOUT $(date '+%F %T %Z')" >> "$PROG"; exit 3; fi
  sleep 120
done
echo "slot free $(date '+%F %T %Z') heavy=$heavy load1=$load1 -- verify accept [$TAG] starting" >> "$PROG"
(cd "$ESA_DIR" && cargo build --release > "$LOGDIR/g53-cargo-build-$TAG.log" 2>&1)
brc=$?
echo "G53_VERIFY_${TAG}_RELEASE_BUILD_DONE rc=$brc $(date '+%F %T %Z')" >> "$PROG"
echo "release warnings: $(grep -ci warning "$LOGDIR/g53-cargo-build-$TAG.log") binary: $(ls -l $ESA_DIR/target/release/esa 2>/dev/null | awk '{print $5}')" >> "$PROG"
if [ "$brc" -ne 0 ]; then echo "G53_VERIFY_${TAG}_HOLD release build failed rc=$brc" >> "$PROG"; exit 6; fi
(cd "$ESA_DIR" && cargo build > "$LOGDIR/g53-cargo-build-debug-$TAG.log" 2>&1)
brc=$?
echo "G53_VERIFY_${TAG}_DEBUG_BUILD_DONE rc=$brc $(date '+%F %T %Z')" >> "$PROG"
echo "debug warnings: $(grep -ci warning "$LOGDIR/g53-cargo-build-debug-$TAG.log")" >> "$PROG"
if [ "$brc" -ne 0 ]; then echo "G53_VERIFY_${TAG}_HOLD debug build failed rc=$brc" >> "$PROG"; exit 7; fi
{
echo "== G53 verify [$TAG] exam start $(date '+%F %T %Z') ESA_BIN=$ESA_DIR/target/release/esa =="
ESA_BIN=$ESA_DIR/target/release/esa "$ESA_DIR/target/debug/esa-check" exam
echo "EXAM_DONE rc=$? $(date '+%F %T %Z')"
ESA_BIN=$ESA_DIR/target/release/esa "$ESA_DIR/target/debug/esa-check" neg
echo "NEG_DONE rc=$? $(date '+%F %T %Z')"
} > "$LOGDIR/g53-exam-$TAG.log" 2>&1
fails=$(grep -c ' FAIL ' "$LOGDIR/g53-exam-$TAG.log")
echo "verify [$TAG] exam PASS lines: $(grep -c ' PASS ' "$LOGDIR/g53-exam-$TAG.log") FAIL lines: $fails" >> "$PROG"
grep ' FAIL ' "$LOGDIR/g53-exam-$TAG.log" >> "$PROG"
grep -E "EXAM_DONE|NEG_DONE|ALL .* NEGATIVE|ALL CHECKS PASS" "$LOGDIR/g53-exam-$TAG.log" >> "$PROG"
if [ "$fails" -ne 3 ] || ! grep -q '^a_temp * FAIL ' "$LOGDIR/g53-exam-$TAG.log" \
  || ! grep -q '^dual_float_ret * FAIL ' "$LOGDIR/g53-exam-$TAG.log" \
  || ! grep -q '^dual_atom_ret * FAIL ' "$LOGDIR/g53-exam-$TAG.log"; then
  echo "G53_VERIFY_${TAG}_HOLD exam gate: fails=$fails (expect exactly a_temp + dual_float_ret + dual_atom_ret)" >> "$PROG"; exit 4
fi
neg_rc=$(grep "NEG_DONE" "$LOGDIR/g53-exam-$TAG.log" | head -1 | sed -n 's/.*rc=\([0-9]*\).*/\1/p')
if [ "$neg_rc" != "0" ]; then
  echo "G53_VERIFY_${TAG}_HOLD neg gate: NEG_DONE rc=$neg_rc" >> "$PROG"; exit 5
fi
bash "$BASE/g53-census-xm.sh" "$LOGDIR/g53-census-$TAG.log"
echo "G53_VERIFY_CENSUS_${TAG}_DONE $(date '+%F %T %Z') probes=$(grep -c '^### ' "$LOGDIR/g53-census-$TAG.log") emit_ok=$(grep -c 'EMIT rc=0' "$LOGDIR/g53-census-$TAG.log") buildexe_ok=$(grep -c 'BUILD-EXE rc=0' "$LOGDIR/g53-census-$TAG.log")" >> "$PROG"
python3 /media/vdb/g52-impl/g52-census-check.py "$LOGDIR/g53-census-$TAG.log" >> "$PROG" 2>&1
echo "G53_VERIFY_ACCEPT_${TAG}_DONE $(date '+%F %T %Z')" >> "$PROG"
