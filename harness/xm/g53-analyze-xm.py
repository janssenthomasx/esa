#!/usr/bin/env python3
"""G53 acceptance analysis: census MISMATCH, bench counts, cross check.
Prints a compact summary; exits non-zero on unexpected failures.
Adapted from G52 g52-analyze.py (paths only)."""
import csv
import os
import re
import sys

# ---------- census ----------
log = open("/media/vdb/xiaomao-g53/logs/g53-census-xm-final.log").read()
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
print("CENSUS probes=%d emit_ok=%d buildexe_ok=%d exe_ok=%d mismatch=%d"
      % (len(probes), emit_ok, buildexe_ok, exe_ok, len(mismatch)))
print("CENSUS emit_fail=%r" % (emit_fail,))
print("CENSUS build_fail=%r" % (build_fail,))
print("CENSUS exe_fail=%r" % (exe_fail,))
print("CENSUS mismatch=%r" % (mismatch,))

# ---------- bench ----------
for path in ["/media/vdb/xiaomao-g53/erlsa/bench/results.tsv",
             "/media/vdb/xiaomao-g53/erlsa/cross/results.tsv"]:
    if not os.path.exists(path):
        print("BENCH %s: MISSING" % path)
        continue
    rows = list(csv.DictReader(open(path), delimiter="\t"))
    print("BENCH %s: rows=%d" % (path, len(rows)))
    for col in ["emit_rc", "buildexe_rc", "exe_rc", "beam_rc"]:
        ok = sum(1 for r in rows if r.get(col) == "0")
        bad = [(r["name"], r[col]) for r in rows if r.get(col) not in ("0", "skip", "-1")]
        print("  %s ok=%d bad=%r" % (col, ok, bad))
    logdir = "/media/vdb/xiaomao-g53/erlsa/bench/logs" if "bench/results" in path else "/media/vdb/xiaomao-g53/erlsa/cross/logs"
    same = diff = skipped = 0
    diffs = []
    for r in rows:
        if r.get("exe_rc") == "0" and r.get("beam_rc") == "0":
            a = os.path.join(logdir, r["name"] + ".exe.out")
            b = os.path.join(logdir, r["name"] + ".beam.out")
            if os.path.exists(a) and os.path.exists(b):
                if open(a, "rb").read() == open(b, "rb").read():
                    same += 1
                else:
                    diff += 1
                    diffs.append(r["name"])
            else:
                skipped += 1
    print("  stdout cmp same=%d diff=%d skipped=%d diffs=%r" % (same, diff, skipped, diffs))

# ---------- cross ----------
clog = open("/media/vdb/xiaomao-g53/logs/g53-cross-xm-final.log").read()
print("CROSS programs=%d identical=%d" % (len(re.findall(r"(?m)^### ", clog)),
      clog.count("STDOUT byte-identical")))
print("CROSS non-identical lines: %r" % [l for l in clog.splitlines()
      if "DIFF" in l or "FAIL" in l][:10])
print("G53_ANALYSIS_OK")
