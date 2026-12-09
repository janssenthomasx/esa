#!/usr/bin/env python3
"""G52 census check: parse one census log, print the compact summary.
Usage: g52-census-check.py <census-log> [label]
Exits non-zero only on a structurally broken log (no sections at all);
counts are reported, gating is the caller's job."""
import re
import sys

path = sys.argv[1]
label = sys.argv[2] if len(sys.argv) > 2 else "CENSUS"
log = open(path).read()
sections = re.split(r"(?m)^### (\S+)\s*$", log)
probes = {}
for i in range(1, len(sections) - 1, 2):
    probes[sections[i]] = sections[i + 1]

emit_ok = buildexe_ok = exe_ok = 0
emit_fail, build_fail, exe_fail, mismatch = [], [], [], []
for name, body in sorted(probes.items()):
    m = re.search(r"EMIT rc=(\d+)", body)
    if not m:
        emit_fail.append((name, "no EMIT line"))
        continue
    if m.group(1) == "0":
        emit_ok += 1
    else:
        emit_fail.append((name, "EMIT rc=" + m.group(1)))
        continue
    m = re.search(r"BUILD-EXE rc=(\d+)", body)
    if m and m.group(1) == "0":
        buildexe_ok += 1
    else:
        build_fail.append((name, "BUILD-EXE rc=" + (m.group(1) if m else "?")))
        continue
    me = re.search(r"EXE rc=(\d+) out=\[(.*?)\] err=", body)
    mb = re.search(r"BEAM rc=(\d+) out=\[(.*?)\] err=", body)
    if not me:
        exe_fail.append((name, "no EXE line"))
        continue
    if me.group(1) == "0":
        exe_ok += 1
    else:
        exe_fail.append((name, "EXE rc=" + me.group(1) + " out=" + me.group(2)[:80]))
        continue
    if mb and mb.group(1) == "0" and mb.group(2) != me.group(2):
        mismatch.append((name, "BEAM=" + mb.group(2)[:80], "EXE=" + me.group(2)[:80]))
print("%s probes=%d emit_ok=%d buildexe_ok=%d exe_ok=%d mismatch=%d"
      % (label, len(probes), emit_ok, buildexe_ok, exe_ok, len(mismatch)))
print("%s emit_fail=%r" % (label, emit_fail))
print("%s build_fail=%r" % (label, build_fail))
print("%s exe_fail=%r" % (label, exe_fail))
print("%s mismatch=%r" % (label, mismatch))
sys.exit(0 if probes else 2)
