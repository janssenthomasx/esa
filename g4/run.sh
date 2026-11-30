#!/bin/bash
# Run the G4 repro corpus and record outputs into *.expected.txt.
# Run from /media/vdb/erlsa/g4 (or anywhere; paths below are absolute).
set -u
cd /content/lxxii-fix/sa_plugin_sla
export SA_PLUGIN_DEV=1
export PATH=/tools/zig:$PATH
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
G4=/media/vdb/erlsa/g4

run_one() {
  local name="$1"
  local out="$G4/$name.expected.txt"
  {
    echo "\$ $SA build-exe $G4/$name.sla -o /tmp/$name"
    "$SA" build-exe "$G4/$name.sla" -o "/tmp/$name" 2>&1
    echo "rc=$?"
  } > "$out" 2>&1
  echo "$name -> $out"
}

run_one g4-1-println-bytes
run_one g4-2-bytes-repr
{
  echo "\$ $SA build-exe $G4/g4-3-workaround-ceiling.sla -o /tmp/g4-3-workaround-ceiling"
  "$SA" build-exe "$G4/g4-3-workaround-ceiling.sla" -o /tmp/g4-3-workaround-ceiling 2>&1
  echo "rc=$?"
  echo "\$ /tmp/g4-3-workaround-ceiling"
  /tmp/g4-3-workaround-ceiling 2>&1
  echo "rc=$?"
} > "$G4/g4-3-workaround-ceiling.expected.txt" 2>&1
echo "g4-3-workaround-ceiling -> $G4/g4-3-workaround-ceiling.expected.txt"
echo RUN-DONE
