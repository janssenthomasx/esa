#!/usr/bin/env python3
"""G54 census check: parse one census log, apply the FULL-COMPARISON rule
(muse #43748 ruling 1; G54 exam plan section 1.1).

Usage: g54-census-check.py <census-log> [label]
Classes per probe (BEAM vs EXE, both sides read from the same log):
- exe_ok: BEAM rc=0 AND EXE rc=0 AND stdout byte-identical.
- mismatch: rc equal AND stdout differs (dual-rc=0 stdout diffs, and
  same-nonzero-rc stdout diffs).
- silent_accept: exactly one side rc=0 (BEAM crashes / exe succeeds, or
  vice versa). Listed separately; never counted in exe_ok or mismatch.
- both_fail_divergent: both rc!=0 AND rc differs.
- both_fail_same: both rc!=0 AND rc equal AND stdout identical
  (consistent refusal; neither exe_ok nor mismatch).
- emit_fail / build_fail: EMIT / BUILD-EXE rc!=0 (or missing lines).
- beam_fail / exe_fail: missing BEAM / EXE line (e.g. erlc FAIL).
Exits 0 when the log parses (gating is the caller's job, same contract
as g52-census-check.py); exits 2 when the log has no probe sections.
Note: the log's out=[...] field is the producer's 300-byte truncated
rendering (head -c 300, newlines joined as |); comparison is over that
rendering, identical on both sides.
"""
import re
import sys

path = sys.argv[1]
label = sys.argv[2] if len(sys.argv) > 2 else "G54"
log = open(path).read()
sections = re.split(r"(?m)^### (\S+)\s*$", log)
probes = {}
for i in range(1, len(sections) - 1, 2):
    probes[sections[i]] = sections[i + 1]

emit_ok = buildexe_ok = exe_ok = 0
emit_fail, build_fail, beam_fail, exe_fail = [], [], [], []
mismatch, silent_accept, both_div, both_same = [], [], [], []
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
    me = re.search(r"EXE rc=(\d+) out=\[(.*?)\] err=", body, re.S)
    mb = re.search(r"BEAM rc=(\d+) out=\[(.*?)\] err=", body, re.S)
    if not me:
        exe_fail.append((name, "no EXE line"))
        continue
    if not mb:
        beam_fail.append((name, "no BEAM line"))
        continue
    brc, bout = int(mb.group(1)), mb.group(2)
    erc, eout = int(me.group(1)), me.group(2)
    if brc == 0 and erc == 0:
        if bout == eout:
            exe_ok += 1
        else:
            mismatch.append((name, "BEAM=" + bout[:80], "EXE=" + eout[:80]))
    elif brc == 0 or erc == 0:
        silent_accept.append((name, "BEAM rc=%d EXE rc=%d" % (brc, erc)))
    elif brc != erc:
        both_div.append((name, "BEAM rc=%d EXE rc=%d" % (brc, erc)))
    elif bout == eout:
        both_same.append((name, "rc=%d" % brc))
    else:
        mismatch.append((name, "BEAM=" + bout[:80], "EXE=" + eout[:80]))
print("%s probes=%d emit_ok=%d buildexe_ok=%d exe_ok=%d mismatch=%d "
      "silent_accept=%d both_fail_divergent=%d both_fail_same=%d"
      % (label, len(probes), emit_ok, buildexe_ok, exe_ok, len(mismatch),
         len(silent_accept), len(both_div), len(both_same)))
print("%s emit_fail=%r" % (label, emit_fail))
print("%s build_fail=%r" % (label, build_fail))
print("%s beam_fail=%r" % (label, beam_fail))
print("%s exe_fail=%r" % (label, exe_fail))
print("%s mismatch=%r" % (label, mismatch))
print("%s silent_accept=%r" % (label, silent_accept))
print("%s both_fail_divergent=%r" % (label, both_div))
print("%s both_fail_same=%r" % (label, both_same))
sys.exit(0 if probes else 2)
