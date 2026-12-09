#!/bin/bash
# G53 independent re-verification (xiaomao) — cross 9 + bench48 + bench54.
# Adapted from /media/vdb/beacon/g53-impl/g53-crossbench.sh; all paths under
# /media/vdb/xiaomao-g53, own esa binaries (release for cross and bench; muse #43748 ruling 5: no debug/release mixing).
# Output lands on disk first (direct redirection, never tee) per muse #41164.
set -u
BASE=/media/vdb/xiaomao-g53
PROG=$BASE/progress.txt
export HOME=$BASE/home CARGO_HOME=$BASE/cargo-home SA_PLUGIN_DEV=1 PATH=/tools/zig:$PATH
echo "G53-VERIFY crossbench [xm-final] started $(date '+%F %T %Z') pid $$" >> "$PROG"
deadline=$(( $(date +%s) + 2*3600 ))
while :; do
  heavy=$(ps -eo comm= | grep -c -E '^(sa|zig|cargo|rustc)$' || true)
  load1=$(awk '{print $1}' /proc/loadavg)
  load_ok=$(awk -v l="$load1" 'BEGIN { print (l < 6.0) ? 1 : 0 }')
  if [ "$heavy" -eq 0 ] && [ "$load_ok" -eq 1 ]; then break; fi
  if [ "$(date +%s)" -ge "$deadline" ]; then echo "G53_VERIFY_xm-final_CROSSBENCH_WAIT_TIMEOUT $(date '+%F %T %Z')" >> "$PROG"; exit 3; fi
  sleep 120
done
echo "slot free $(date '+%F %T %Z') heavy=$heavy load1=$load1 -- verify crossbench [xm-final] starting" >> "$PROG"
bash $BASE/g53-cross-xm.sh
echo "G53_VERIFY_CROSS_xm-final_DONE $(date '+%F %T %Z')" >> "$PROG"
bash $BASE/bench-xm.sh > $BASE/logs/g53-bench48-xm-final.log 2>&1
echo "G53_VERIFY_BENCH48_xm-final_DONE $(date '+%F %T %Z')" >> "$PROG"
bash $BASE/cross-bench-xm.sh > $BASE/logs/g53-bench54-xm-final.log 2>&1
echo "G53_VERIFY_BENCH54_xm-final_DONE $(date '+%F %T %Z')" >> "$PROG"
python3 $BASE/g53-analyze-xm.py > $BASE/logs/g53-analysis-xm-final.log 2>&1
echo "G53_VERIFY_ANALYSIS_xm-final rc=$? $(date '+%F %T %Z')" >> "$PROG"
cat $BASE/logs/g53-analysis-xm-final.log >> "$PROG"
echo "G53_VERIFY_CROSSBENCH_xm-final_DONE $(date '+%F %T %Z')" >> "$PROG"
