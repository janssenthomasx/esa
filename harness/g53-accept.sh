#!/bin/bash
# G53 acceptance runner (parameterized): rebuild (release+debug) -> exam+neg
# -> census (183 probes). Cross/bench run separately at final acceptance.
# Output lands on disk first (direct redirection, never tee) per muse #41164.
# Usage: bash g53-accept.sh <tag>   (tag: d1, d2-list, d2-tuple, d2-map, final)
# Logs: /home/ctyun/g53-cargo-build-<tag>.log, g53-exam-<tag>.log,
#       g53-census-<tag>.log. Progress: /media/vdb/beacon/g53-impl/progress.txt.
set -u
TAG="${1:?tag required}"
PROG=/media/vdb/beacon/g53-impl/progress.txt
IMPL=/media/vdb/g52-impl
ESA_DIR=/media/vdb/erlsa/esa
export HOME=/home/ctyun/g16-home SA_PLUGIN_DEV=1 PATH=/tools/zig:$PATH
echo "G53 accept [$TAG] started $(date '+%F %T %Z') pid $$" >> "$PROG"
deadline=$(( $(date +%s) + 2*3600 ))
while :; do
  heavy=$(ps -eo comm= | grep -c -E '^(sa|zig|cargo|rustc)$' || true)
  load1=$(awk '{print $1}' /proc/loadavg)
  load_ok=$(awk -v l="$load1" 'BEGIN { print (l < 6.0) ? 1 : 0 }')
  if [ "$heavy" -eq 0 ] && [ "$load_ok" -eq 1 ]; then break; fi
  if [ "$(date +%s)" -ge "$deadline" ]; then echo "G53_ACCEPT_${TAG}_WAIT_TIMEOUT $(date '+%F %T %Z')" >> "$PROG"; exit 3; fi
  sleep 120
done
echo "slot free $(date '+%F %T %Z') heavy=$heavy load1=$load1 -- accept [$TAG] starting" >> "$PROG"
(cd "$ESA_DIR" && cargo build --release > /home/ctyun/g53-cargo-build-$TAG.log 2>&1)
brc=$?
echo "G53_${TAG}_RELEASE_BUILD_DONE rc=$brc $(date '+%F %T %Z')" >> "$PROG"
echo "release warnings: $(grep -ci warning /home/ctyun/g53-cargo-build-$TAG.log) binary: $(ls -l $ESA_DIR/target/release/esa | awk '{print $5}')" >> "$PROG"
if [ "$brc" -ne 0 ]; then echo "G53_ACCEPT_${TAG}_HOLD release build failed rc=$brc" >> "$PROG"; exit 6; fi
(cd "$ESA_DIR" && cargo build > /home/ctyun/g53-cargo-build-debug-$TAG.log 2>&1)
brc=$?
echo "G53_${TAG}_DEBUG_BUILD_DONE rc=$brc $(date '+%F %T %Z')" >> "$PROG"
echo "debug warnings: $(grep -ci warning /home/ctyun/g53-cargo-build-debug-$TAG.log)" >> "$PROG"
if [ "$brc" -ne 0 ]; then echo "G53_ACCEPT_${TAG}_HOLD debug build failed rc=$brc" >> "$PROG"; exit 7; fi
{
echo "== G53 accept [$TAG] exam start $(date '+%F %T %Z') ESA_BIN=$ESA_DIR/target/release/esa =="
ESA_BIN=$ESA_DIR/target/release/esa "$ESA_DIR/target/debug/esa-check" exam
echo "EXAM_DONE rc=$? $(date '+%F %T %Z')"
ESA_BIN=$ESA_DIR/target/release/esa "$ESA_DIR/target/debug/esa-check" neg
echo "NEG_DONE rc=$? $(date '+%F %T %Z')"
} > /home/ctyun/g53-exam-$TAG.log 2>&1
fails=$(grep -c ' FAIL ' /home/ctyun/g53-exam-$TAG.log)
echo "accept [$TAG] exam PASS lines: $(grep -c ' PASS ' /home/ctyun/g53-exam-$TAG.log) FAIL lines: $fails" >> "$PROG"
grep ' FAIL ' /home/ctyun/g53-exam-$TAG.log >> "$PROG"
grep -E "EXAM_DONE|NEG_DONE|ALL .* NEGATIVE|ALL CHECKS PASS" /home/ctyun/g53-exam-$TAG.log >> "$PROG"
if [ "$fails" -ne 3 ] || ! grep -q '^a_temp * FAIL ' /home/ctyun/g53-exam-$TAG.log \
  || ! grep -q '^dual_float_ret * FAIL ' /home/ctyun/g53-exam-$TAG.log \
  || ! grep -q '^dual_atom_ret * FAIL ' /home/ctyun/g53-exam-$TAG.log; then
  echo "G53_ACCEPT_${TAG}_HOLD exam gate: fails=$fails (expect exactly a_temp + dual_float_ret + dual_atom_ret)" >> "$PROG"; exit 4
fi
neg_rc=$(grep "NEG_DONE" /home/ctyun/g53-exam-$TAG.log | head -1 | sed -n 's/.*rc=\([0-9]*\).*/\1/p')
if [ "$neg_rc" != "0" ]; then
  echo "G53_ACCEPT_${TAG}_HOLD neg gate: NEG_DONE rc=$neg_rc" >> "$PROG"; exit 5
fi
bash "$IMPL/g52-run.sh" /home/ctyun/g53-census-$TAG.log
echo "G53_CENSUS_${TAG}_DONE $(date '+%F %T %Z') probes=$(grep -c '^### ' /home/ctyun/g53-census-$TAG.log) emit_ok=$(grep -c 'EMIT rc=0' /home/ctyun/g53-census-$TAG.log) buildexe_ok=$(grep -c 'BUILD-EXE rc=0' /home/ctyun/g53-census-$TAG.log)" >> "$PROG"
python3 "$IMPL/g52-census-check.py" /home/ctyun/g53-census-$TAG.log >> "$PROG" 2>&1
echo "G53_ACCEPT_${TAG}_DONE $(date '+%F %T %Z')" >> "$PROG"
