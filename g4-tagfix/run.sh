#!/bin/bash
# Re-run the G4 item 1 pass-after check on 25027.
# Usage: bash g4-tagfix/run.sh   (from /media/vdb/erlsa)
set -e
cd /media/vdb/erlsa
export PATH=/tools/zig:$PATH
export SA_PLUGIN_DEV=1
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
W=/tmp/g4-tagfix-rerun
rm -rf $W; mkdir -p $W
./esa/target/debug/esa g4-tagfix/pass_after/t_tag8.esa -o $W/t_tag8.sla
cmp $W/t_tag8.sla g4-tagfix/pass_after/t_tag8.sla && echo "SLA-MATCH"
$SA sla test $W/t_tag8.sla 2>&1 | grep "test result"
$SA build-exe $W/t_tag8.sla -o $W/t_tag8.exe >/dev/null 2>&1
$W/t_tag8.exe > $W/out.txt
cmp $W/out.txt g4-tagfix/pass_after/golden.txt && echo "GOLDEN-MATCH"
echo "PASS-AFTER-OK"
