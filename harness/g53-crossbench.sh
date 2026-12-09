#!/bin/bash
# G53 cross + bench runner: wait for slot, then cross sample (9), bench48, bench54.
# Output lands on disk first (direct redirection, never tee) per muse #41164.
set -u
PROG=/media/vdb/beacon/g53-impl/progress.txt
export HOME=/home/ctyun/g16-home SA_PLUGIN_DEV=1 PATH=/tools/zig:$PATH
echo "G53 crossbench started $(date '+%F %T %Z') pid $$" >> "$PROG"
deadline=$(( $(date +%s) + 2*3600 ))
while :; do
  heavy=$(ps -eo comm= | grep -c -E '^(sa|zig|cargo|rustc)$' || true)
  load1=$(awk '{print $1}' /proc/loadavg)
  load_ok=$(awk -v l="$load1" 'BEGIN { print (l < 6.0) ? 1 : 0 }')
  if [ "$heavy" -eq 0 ] && [ "$load_ok" -eq 1 ]; then break; fi
  if [ "$(date +%s)" -ge "$deadline" ]; then echo "G53_CROSSBENCH_WAIT_TIMEOUT $(date '+%F %T %Z')" >> "$PROG"; exit 3; fi
  sleep 120
done
echo "slot free $(date '+%F %T %Z') heavy=$heavy load1=$load1 -- crossbench starting" >> "$PROG"
bash /media/vdb/beacon/g53-impl/g53-cross.sh
echo "G53_CROSS_DONE $(date '+%F %T %Z')" >> "$PROG"
bash /media/vdb/erlsa/bench/bench.sh > /home/ctyun/g53-bench48.log 2>&1
echo "G53_BENCH48_DONE $(date '+%F %T %Z')" >> "$PROG"
bash /media/vdb/erlsa/cross/cross-bench.sh > /home/ctyun/g53-bench54.log 2>&1
echo "G53_BENCH54_DONE $(date '+%F %T %Z')" >> "$PROG"
python3 /media/vdb/beacon/g53-impl/g53-analyze.py > /home/ctyun/g53-analysis.log 2>&1
echo "G53_ANALYSIS rc=$? $(date '+%F %T %Z')" >> "$PROG"
cat /home/ctyun/g53-analysis.log >> "$PROG"
echo "G53_CROSSBENCH_DONE $(date '+%F %T %Z')" >> "$PROG"
