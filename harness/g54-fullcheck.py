#!/usr/bin/env python3
"""G54 full corpus-hygiene check (muse #45611).

Extends the #45500 spot-check (g54-spotcheck.py, 61 probes) to the whole
corpus, probe by probe. Read-only with respect to the corpus: BEAM runs
happen in a scratch dir; no esa/sa invocation, no exam run, nothing is
written into erlsa or g37-census. Comment corrections, if any, are listed
in the report for the main session to apply; this script itself fixes
nothing.

Part A: ALL exam probes (236 dirs) -- BEAM re-derivation vs golden.txt,
  plus "Native expects" claim tokens vs live BEAM stdout.
Part B: seeds -- a_temp/b_actor/c_bits in /media/vdb/beacon-erlang-trial/.
Part C: ALL census probes (183) -- BEAM vs comment claim + recorded
  /home/ctyun/g53-census-final.log BEAM line (same logic as spot-check).
Part D: cross probes (54) -- BEAM re-derivation vs recorded
  cross/results.tsv beam_rc and cross/logs/<name>.beam.out.
Part E: negative set (65) -- neg/*.esa <-> neg/EXPECTED.md mapping and
  code format (ERLSA-NNNN). No BEAM run: these are invalid by design.
Part F: inventory -- counts, git tracking (incl. the 9 untracked exam
  dirs), plugin pin, log presence, assertion-set cross-check vs the
  spot-check's hard-coded lists.

Verdicts: PASS / FAIL / REVIEW. FAIL = BEAM ground truth contradicts a
recorded golden / claim / log (golden not from BEAM, or comment lies).
REVIEW = harness cannot decide (erlc fail, timeout, no main/0, BEAM crash
with no recorded expectation, missing recorded data).

Usage: python3 g54-fullcheck.py   (stdout -> fullcheck-20261210.log;
progress lines also appended to progress-full.txt)
Exit 0 when the check ran to completion (verdicts may still contain
FAILs); exit 2 on harness error (missing corpus paths).
"""
import os
import re
import subprocess
import sys

ERLSA = "/media/vdb/erlsa"
CENSUS_DIR = "/media/vdb/g37-census"
TRIAL = "/media/vdb/beacon-erlang-trial"
CENSUS_LOG = "/home/ctyun/g53-census-final.log"
EXAM_LOG = "/home/ctyun/g53-exam-final.log"
BASE = "/media/vdb/beacon/g54-readiness"
SCRATCH = os.path.join(BASE, "scratch-full")
PROGRESS = os.path.join(BASE, "progress-full.txt")
PIN_MD5 = "f6880394e0a624e48fac67fe488f3b5f"
PLUGIN = "/media/vdb/plugin-87b451bc/zig-out/lib/libsla.so"
KNOWN_DIVERGENT = os.path.join(ERLSA, "harness", "g54-known-divergent.txt")

SEEDS = [("a_temp", "golden-a.txt"), ("b_actor", "golden-b.txt"),
         ("c_bits", "golden-c.txt")]

# Spot-check hard-coded assertion lists, for cross-check against the
# dynamically enumerated sets (a diff of 1 was reported by the first
# worker and must be explained, not papered over).
SPOT_EXAM_ASSERTIVE = [
    "atom_literal_print", "dual_ret", "dual_ret_helper", "expr_isbinary",
    "funlit_isfunc", "guard_isbinary_helper", "guard_isbinary_mixed",
    "guard_isnum_num", "guard_isnumber", "keys_len",
    "list_nest_eq_hetero_param", "map_arg_multi", "map_arg_upd", "map_fwd",
    "map_id", "map_intkeys", "map_nested_arg", "map_ret_nested",
    "map_ret_put", "map_ret_var", "map_strkeys", "map_strtolist",
    "map_strvals", "nth_literal", "nth_param", "nth_static_rt_ok",
    "pred_num", "rec_update_nonvar", "str_tokens_idx", "tri_helper",
    "tri_param", "values_len",
]
SPOT_CENSUS_ASSERTIVE = [
    "q_dual_dual", "q_dual_eq", "q_dual_gt", "q_dual_helper",
    "q_dual_intfloat", "q_dual_lt", "q_dual_orelse", "q_dual_ret",
    "q_dual_ret_helper", "q_dual_trace", "q_guard_isbinary",
    "q_guard_isbinary_helper", "q_guard_isnumber", "q_keys_len",
    "q_tri_helper", "q_tri_param", "q_values_len",
]

CRASH_WORDS = ("badmatch", "badarith", "undef", "case_clause",
               "function_clause", "if_clause", "badarg", "badfun",
               "system_limit", "badmap", "badkey")


def run(cmd, cwd, timeout):
    """Run cmd, return (rc, stdout_bytes, stderr_bytes); rc=-1 on timeout."""
    try:
        p = subprocess.run(cmd, cwd=cwd, stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                           timeout=timeout)
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return -1, b"", b"TIMEOUT"


def beam_run(src_path, mod, workdir):
    """Copy src (.esa or .erl) to workdir/<mod>.erl, erlc, run main/0.

    Returns (status, rc, out_bytes, err_bytes) where status is one of
    OK / ERLC-FAIL / TIMEOUT / NO-MAIN (erl rc!=0 with undef main).
    """
    os.makedirs(workdir, exist_ok=True)
    erl_path = os.path.join(workdir, mod + ".erl")
    with open(src_path, "rb") as f:
        data = f.read()
    with open(erl_path, "wb") as f:
        f.write(data)
    rc, _, err = run(["erlc", "-o", workdir, erl_path], workdir, 30)
    if rc != 0:
        return "ERLC-FAIL", rc, b"", err
    rc, out, err = run(["erl", "-noshell", "-pa", workdir, "-s", mod,
                        "main", "-s", "init", "stop"], workdir, 20)
    if rc == -1:
        return "TIMEOUT", rc, out, err
    if rc != 0 and b"undef" in err:
        return "NO-MAIN", rc, out, err
    return "OK", rc, out, err


def read_bytes(path):
    with open(path, "rb") as f:
        return f.read()


def read_text(path):
    with open(path, "r", errors="replace") as f:
        return f.read()


CLAIM_STOP = ("then",)
DOC_MARKERS = ("documented deviation", "no native golden",
               "Native: badmatch", "badmatch in Erlang", "esa extension")


def claim_info(esa_path):
    """Parse the 'Native expects ...' claim of a .esa file.

    Claim prose is loose: values may be comma- or space-separated, list
    values contain commas, a claim may be followed by a prose sentence
    ('boom. Control case ...'), a ';' remark ('8; must stay ...'), or a
    stray prose word ('1, then 1'). Returns None if the file carries no
    claim, else {"text", "items", "norm"} where items are the top-level
    values (bracket depth respected) and norm is the claim with all
    whitespace/commas stripped (for comparison against BEAM stdout with
    the same stripping). The stoplist holds the only prose word found
    inside a claim anywhere in the corpus (enumerated 2026-12-10).
    """
    for line in read_text(esa_path).splitlines():
        m = re.search(r"Native expects\s+(.+)$", line)
        if not m:
            continue
        claim = re.sub(r"\([^)]*\)", "", m.group(1))
        claim = re.split(r";|\.\s+(?=[A-Z])", claim, maxsplit=1)[0]
        claim = claim.strip().rstrip(".").strip()
        if not claim:
            return None
        for w in CLAIM_STOP:
            claim = re.sub(r"\b%s\b" % w, "", claim)
        claim = re.sub(r"\s+", " ", claim).strip()
        items, depth, cur, in_str = [], 0, "", False
        for ch in claim:
            if ch == '"':
                in_str = not in_str
                cur += ch
            elif in_str:
                cur += ch
            elif ch in "[{(":
                depth += 1
                cur += ch
            elif ch in "]})":
                depth -= 1
                cur += ch
            elif depth == 0 and ch in ", \t":
                if cur.strip():
                    items.append(cur.strip())
                cur = ""
            else:
                cur += ch
        if cur.strip():
            items.append(cur.strip())
        return {"text": claim, "items": items,
                "norm": re.sub(r"[\s,]+", "", claim)}
    return None


def doc_note(esa_path):
    """Documented-divergence markers in the source comment, if any."""
    text = read_text(esa_path)
    return [mk for mk in DOC_MARKERS if mk in text]


def matches_beam_line(esa_path):
    """Return the full comment line carrying 'matches BEAM', or None."""
    for line in read_text(esa_path).splitlines():
        if "matches BEAM" in line:
            return line.strip()
    return None


def parse_census_log(log_text):
    """Single-pass split of the census log into {probe: section}."""
    parts = re.split(r"(?m)^### (\S+)\s*$", log_text)
    out = {}
    for i in range(1, len(parts) - 1, 2):
        out[parts[i]] = parts[i + 1]
    return out


def parse_beam_line(section):
    """Parse 'BEAM rc=N out=[...] err=[...]' from a census section."""
    if section is None:
        return None
    m = re.search(r"BEAM rc=(\d+) out=\[(.*?)\] err=", section, re.S)
    if not m:
        return None
    return int(m.group(1)), m.group(2)


def progress(msg):
    line = "PROGRESS %s" % msg
    print(line, flush=True)
    with open(PROGRESS, "a") as f:
        f.write(line + "\n")


def main():
    results = {"pass": 0, "fail": 0, "review": 0}
    failures = []
    part_results = {}

    def verdict(name, ok, detail):
        tag = "PASS" if ok else ("REVIEW" if detail.startswith("REVIEW") else "FAIL")
        print("[%s] %s %s" % (tag, name, detail), flush=True)
        if tag == "PASS":
            results["pass"] += 1
        elif tag == "FAIL":
            results["fail"] += 1
            failures.append(name)
        else:
            results["review"] += 1
            failures.append(name + " (review)")

    def part_start(name, total):
        part_results[name] = dict(results)
        print("== %s (%d probes) ==" % (name, total), flush=True)
        progress("%s start total=%d" % (name, total))

    def part_end(name, done):
        d = {k: results[k] - part_results[name][k] for k in results}
        print("== %s done: pass=%d fail=%d review=%d =="
              % (name, d["pass"], d["fail"], d["review"]), flush=True)
        progress("%s done %d/%d pass=%d fail=%d review=%d"
                 % (name, done, done, d["pass"], d["fail"], d["review"]))

    print("== G54 fullcheck start ==", flush=True)
    for p in (ERLSA, CENSUS_DIR, TRIAL):
        if not os.path.isdir(p):
            print("HARNESS-ERROR missing dir: %s" % p, flush=True)
            return 2
    os.makedirs(SCRATCH, exist_ok=True)
    with open(PROGRESS, "w") as f:
        f.write("G54 fullcheck start\n")

    # ---- Part F: inventory (recorded first, so a later BEAM failure
    # ---- cannot hide a count drift)
    print("== Part F: inventory ==", flush=True)
    exam_dirs = sorted(d for d in os.listdir(os.path.join(ERLSA, "exam"))
                       if os.path.isdir(os.path.join(ERLSA, "exam", d)))
    ok_dirs = 0
    multi_esa = []
    for d in exam_dirs:
        dd = os.path.join(ERLSA, "exam", d)
        esas = [f for f in os.listdir(dd) if f.endswith(".esa")]
        if len(esas) != 1:
            multi_esa.append((d, len(esas)))
        if esas and os.path.exists(os.path.join(dd, "golden.txt")):
            ok_dirs += 1
    print("exam probe dirs=%d with .esa+golden.txt=%d multi-esa dirs=%s"
          % (len(exam_dirs), ok_dirs, multi_esa), flush=True)
    rc, out, _ = run(["git", "ls-files", "exam"], ERLSA, 15)
    tracked_dirs = set(l.split("/")[1] for l in out.decode().splitlines()
                       if l.startswith("exam/") and "/" in l[5:])
    untracked_dirs = [d for d in exam_dirs if d not in tracked_dirs]
    print("exam tracked dirs=%d untracked dirs=%d %s"
          % (len(tracked_dirs), len(untracked_dirs), untracked_dirs), flush=True)
    exam_log = read_text(EXAM_LOG)
    pass_lines = len(re.findall(r"(?m)^\S+ +PASS ", exam_log))
    fail_lines = re.findall(r"(?m)^(\S+) +FAIL ", exam_log)
    print("exam final log: PASS lines=%d FAIL lines=%d %s"
          % (pass_lines, len(fail_lines), fail_lines), flush=True)
    neg_files = sorted(f for f in os.listdir(os.path.join(ERLSA, "neg"))
                       if f.endswith(".esa"))
    exp_text = read_text(os.path.join(ERLSA, "neg", "EXPECTED.md"))
    exp_map = {}
    exp_bad = []
    for line in exp_text.splitlines():
        # Only "- " bullet lines are entry candidates. EXPECTED.md entries
        # span multiple lines: continuation prose may itself contain "->"
        # (e.g. 'receive -> 4011 ("...")') and must not be read as an
        # entry. Likewise "- " note lines about REPURPOSED probes carry
        # no ".esa ->" and are prose, not entries.
        if not line.startswith("- "):
            continue
        m = re.match(r"^- (\S+\.esa) -> (ERLSA-\d+)\b", line)
        if m:
            if m.group(1) in exp_map:
                exp_bad.append("dup " + m.group(1))
            exp_map[m.group(1)] = m.group(2)
        elif ".esa ->" in line:
            exp_bad.append("malformed: " + line.strip()[:100])
    print("neg .esa=%d EXPECTED entries=%d malformed/dup=%s"
          % (len(neg_files), len(exp_map), exp_bad), flush=True)
    print("neg set diff: files-without-entry=%s entries-without-file=%s"
          % (sorted(set(neg_files) - set(exp_map)),
             sorted(set(exp_map) - set(neg_files))), flush=True)
    census_q = sorted(f for f in os.listdir(CENSUS_DIR)
                      if f.startswith("q_") and f.endswith(".esa"))
    print("census q_*.esa=%d" % len(census_q), flush=True)
    cross_disk = sorted(f[:-4] for f in os.listdir(os.path.join(ERLSA, "cross"))
                        if f.startswith("x_") and f.endswith(".esa"))
    rc, out, _ = run(["git", "ls-files", "cross"], ERLSA, 15)
    cross_tracked = sorted(l.split("/")[1][:-4] for l in out.decode().splitlines()
                           if l.startswith("cross/x_") and l.endswith(".esa"))
    tsv = read_text(os.path.join(ERLSA, "cross", "results.tsv")).splitlines()
    tsv_names = sorted(l.split("\t")[0] for l in tsv[1:] if l.strip())
    beam_outs = sorted(f[:-9] for f in os.listdir(os.path.join(ERLSA, "cross", "logs"))
                       if f.endswith(".beam.out"))
    print("cross disk=%d tracked=%d results.tsv=%d beam.out=%d "
          "disk==tsv=%s disk==beamout=%s"
          % (len(cross_disk), len(cross_tracked), len(tsv_names),
             len(beam_outs), cross_disk == tsv_names,
             cross_disk == beam_outs), flush=True)
    rc, out, _ = run(["md5sum", PLUGIN], "/", 15)
    pin = out.decode().split()[0] if rc == 0 else "?"
    print("plugin md5=%s expected=%s match=%s" % (pin, PIN_MD5, pin == PIN_MD5), flush=True)
    rc, out, _ = run(["git", "status", "--short", "exam/", "neg/", "cross/"], ERLSA, 15)
    tracked_dirty = [l for l in out.decode().splitlines()
                     if l and not l.startswith("??")]
    print("tracked corpus files modified=%d %s"
          % (len(tracked_dirty), tracked_dirty[:10]), flush=True)
    for logp in (CENSUS_LOG, EXAM_LOG, "/home/ctyun/g53-bench48.log",
                 "/home/ctyun/g53-bench54.log"):
        print("log present=%s %s" % (os.path.exists(logp), logp), flush=True)
    # Dynamic assertion sets vs the spot-check hard-coded lists.
    def first_esa(dd):
        return sorted(f for f in os.listdir(dd) if f.endswith(".esa"))[0]

    exam_assert = sorted(
        d for d in exam_dirs
        if claim_info(os.path.join(ERLSA, "exam", d, first_esa(os.path.join(ERLSA, "exam", d)))) is not None
        or matches_beam_line(os.path.join(ERLSA, "exam", d, first_esa(os.path.join(ERLSA, "exam", d)))) is not None)
    census_assert = sorted(
        p[:-4] for p in census_q
        if claim_info(os.path.join(CENSUS_DIR, p)) is not None
        or matches_beam_line(os.path.join(CENSUS_DIR, p)) is not None)
    print("assertive exam: dynamic=%d spot-list=%d diff=%s"
          % (len(exam_assert), len(SPOT_EXAM_ASSERTIVE),
             sorted(set(exam_assert) ^ set(SPOT_EXAM_ASSERTIVE))), flush=True)
    print("assertive census: dynamic=%d spot-list=%d diff=%s"
          % (len(census_assert), len(SPOT_CENSUS_ASSERTIVE),
             sorted(set(census_assert) ^ set(SPOT_CENSUS_ASSERTIVE))), flush=True)
    print("exam Native-expects=%d matches-BEAM=%d; census Native-expects=%d matches-BEAM=%d"
          % (sum(1 for d in exam_dirs if claim_info(os.path.join(
              ERLSA, "exam", d, first_esa(os.path.join(ERLSA, "exam", d)))) is not None),
             sum(1 for d in exam_dirs if matches_beam_line(os.path.join(
              ERLSA, "exam", d, first_esa(os.path.join(ERLSA, "exam", d)))) is not None),
             sum(1 for p in census_q if claim_info(os.path.join(CENSUS_DIR, p)) is not None),
             sum(1 for p in census_q if matches_beam_line(os.path.join(CENSUS_DIR, p)) is not None)), flush=True)

    # ---- Part A: ALL exam probes, BEAM re-derivation of golden.txt
    part_start("Part A: exam BEAM re-derivation", len(exam_dirs))
    for i, probe in enumerate(exam_dirs):
        d = os.path.join(ERLSA, "exam", probe)
        esas = sorted(f for f in os.listdir(d) if f.endswith(".esa"))
        if len(esas) != 1:
            verdict("exam/" + probe, False,
                    "REVIEW: %d .esa files in dir" % len(esas))
            continue
        mod = esas[0][:-4]
        status, rc, outb, errb = beam_run(os.path.join(d, esas[0]), mod,
                                          os.path.join(SCRATCH, "exam-" + probe))
        golden = read_bytes(os.path.join(d, "golden.txt"))
        err_txt = errb.decode(errors="replace")
        markers = doc_note(os.path.join(d, esas[0]))
        if status == "ERLC-FAIL":
            verdict("exam/" + probe, False,
                    "REVIEW: erlc failed: " + err_txt[:160].replace("\n", "|"))
        elif status == "TIMEOUT":
            verdict("exam/" + probe, False, "REVIEW: erl timed out")
        elif status == "NO-MAIN":
            verdict("exam/" + probe, False,
                    "REVIEW: no main/0: " + err_txt[:160].replace("\n", "|"))
        elif rc != 0:
            verdict("exam/" + probe, False,
                    "REVIEW: BEAM rc=%d err=%s%s"
                    % (rc, err_txt[:160].replace("\n", "|"),
                       (" documented: " + ";".join(markers)) if markers else ""))
        elif outb != golden:
            if markers:
                verdict("exam/" + probe, False,
                        "REVIEW: documented divergence (%s); BEAM=%r golden=%r"
                        % (";".join(markers), outb[:120], golden[:120]))
            else:
                verdict("exam/" + probe, False,
                        "BEAM stdout != golden.txt: beam=%r golden=%r"
                        % (outb[:120], golden[:120]))
        else:
            info = claim_info(os.path.join(d, esas[0]))
            if info is None:
                verdict("exam/" + probe, True,
                        "BEAM stdout == golden.txt (%d bytes)" % len(golden))
            else:
                live_lines = [t for t in outb.decode(errors="replace").split("\n") if t != ""]
                live_norm = re.sub(r"[\s,]+", "", outb.decode(errors="replace"))
                if len(info["items"]) == len(live_lines) and info["norm"] == live_norm:
                    verdict("exam/" + probe, True,
                            "BEAM stdout == golden.txt; claim %r == live" % (info["text"],))
                else:
                    verdict("exam/" + probe, False,
                            "claim %r (items=%d) != live BEAM %r (lines=%d, golden matches BEAM)"
                            % (info["text"], len(info["items"]), live_lines, len(live_lines)))
        if (i + 1) % 25 == 0:
            progress("Part A %d/%d pass=%d fail=%d review=%d"
                     % (i + 1, len(exam_dirs), results["pass"],
                        results["fail"], results["review"]))
    part_end("Part A: exam BEAM re-derivation", len(exam_dirs))

    # ---- Part B: seeds
    part_start("Part B: trial seeds", len(SEEDS))
    for name, golden_name in SEEDS:
        status, rc, outb, errb = beam_run(
            os.path.join(TRIAL, name + ".erl"), name,
            os.path.join(SCRATCH, "seed-" + name))
        golden = read_bytes(os.path.join(TRIAL, golden_name))
        if status != "OK" or rc != 0:
            verdict("seed/" + name, False,
                    "REVIEW: status=%s rc=%s err=%s" % (status, rc, errb.decode(errors="replace")[:120].replace("\n", "|")))
        elif outb == golden:
            verdict("seed/" + name, True, "BEAM stdout == %s" % golden_name)
        else:
            verdict("seed/" + name, False,
                    "BEAM stdout != %s: beam=%r golden=%r" % (golden_name, outb[:120], golden[:120]))
    part_end("Part B: trial seeds", len(SEEDS))

    # ---- Part C: ALL census probes, BEAM vs claim + recorded log
    part_start("Part C: census BEAM vs claim + recorded log", len(census_q))
    log_text = read_text(CENSUS_LOG)
    sections = parse_census_log(log_text)
    for i, fname in enumerate(census_q):
        probe = fname[:-4]
        src = os.path.join(CENSUS_DIR, fname)
        status, rc, outb, errb = beam_run(src, probe, os.path.join(SCRATCH, "census-" + probe))
        section = sections.get(probe)
        rec = parse_beam_line(section)
        if rec is None:
            verdict("census/" + probe, False, "REVIEW: no BEAM line in recorded log")
            continue
        rec_rc, rec_out = rec
        live_out = outb.decode(errors="replace").replace("\n", "|")
        err_txt = errb.decode(errors="replace")
        info = claim_info(src)
        markers = doc_note(src)
        if status == "ERLC-FAIL":
            verdict("census/" + probe, False,
                    "REVIEW: erlc failed: " + err_txt[:120].replace("\n", "|"))
            continue
        if status == "TIMEOUT":
            verdict("census/" + probe, False, "REVIEW: erl timed out")
            continue
        if rec_rc != 0:
            # Crash / no-main probes: assert rc and error kind reproduce,
            # and a comment must not assert plain outputs for a crash.
            if info is not None:
                low = info["text"].lower()
                if not any(w in low for w in CRASH_WORDS):
                    verdict("census/" + probe, False,
                            "comment asserts %r but live BEAM rc=%d (crash); recorded rc=%d"
                            % (info["text"], rc, rec_rc))
                    continue
            if ("undef" in err_txt and "undef" in section
                    and rc == rec_rc):
                verdict("census/" + probe, True,
                        "no main/0 (undef) reproduces recorded log rc=%d%s"
                        % (rc, (" documented: " + ";".join(markers)) if markers else ""))
                continue
            kind = ("badmatch" if "badmatch" in err_txt else
                    "badarith" if "badarith" in err_txt else "?")
            rec_kind = ("badmatch" if "badmatch" in section else
                        "badarith" if "badarith" in section else "?")
            if rc == rec_rc and kind == rec_kind and kind != "?":
                verdict("census/" + probe, True,
                        "BEAM rc=%d %s reproduces recorded log%s"
                        % (rc, kind, (" documented: " + ";".join(markers)) if markers else ""))
            else:
                verdict("census/" + probe, False,
                        "BEAM rc=%d(%s) vs recorded rc=%d(%s)" % (rc, kind, rec_rc, rec_kind))
            continue
        if rc != 0:
            verdict("census/" + probe, False,
                    "REVIEW: live BEAM rc=%d but recorded rc=0 err=%s" % (rc, err_txt[:120].replace("\n", "|")))
            continue
        live_lines = [t for t in outb.decode(errors="replace").split("\n") if t != ""]
        live_norm = re.sub(r"[\s,]+", "", outb.decode(errors="replace"))
        claim_ok = (info is None) or (
            len(info["items"]) == len(live_lines) and info["norm"] == live_norm)
        log_ok = (live_out == rec_out)
        if claim_ok and log_ok:
            verdict("census/" + probe, True,
                    "claim %r == live BEAM == recorded log" % (info["text"] if info else None,))
        else:
            verdict("census/" + probe, False,
                    "claim_ok=%s log_ok=%s claim=%r live=%r recorded=%r"
                    % (claim_ok, log_ok, info["text"] if info else None, live_out[:120], rec_out[:120]))
        if (i + 1) % 25 == 0:
            progress("Part C %d/%d pass=%d fail=%d review=%d"
                     % (i + 1, len(census_q), results["pass"],
                        results["fail"], results["review"]))
    part_end("Part C: census BEAM vs claim + recorded log", len(census_q))

    # ---- Part D: cross probes, BEAM vs recorded results.tsv + .beam.out
    part_start("Part D: cross BEAM vs recorded results", len(cross_disk))
    tsv_rows = {}
    for line in tsv[1:]:
        if not line.strip():
            continue
        cols = line.split("\t")
        tsv_rows[cols[0]] = cols
    for i, name in enumerate(cross_disk):
        src = os.path.join(ERLSA, "cross", name + ".esa")
        status, rc, outb, errb = beam_run(src, name, os.path.join(SCRATCH, "cross-" + name))
        row = tsv_rows.get(name)
        beam_out_path = os.path.join(ERLSA, "cross", "logs", name + ".beam.out")
        if row is None or not os.path.exists(beam_out_path):
            verdict("cross/" + name, False, "REVIEW: no recorded row/beam.out")
            continue
        try:
            rec_rc = int(row[10])
        except (IndexError, ValueError):
            verdict("cross/" + name, False, "REVIEW: results.tsv row unparsable: %r" % (row,))
            continue
        rec_out = read_bytes(beam_out_path)
        err_txt = errb.decode(errors="replace")
        if status == "ERLC-FAIL":
            verdict("cross/" + name, False,
                    "REVIEW: erlc failed: " + err_txt[:120].replace("\n", "|"))
        elif status == "TIMEOUT":
            verdict("cross/" + name, False, "REVIEW: erl timed out")
        elif rc != rec_rc:
            verdict("cross/" + name, False,
                    "live BEAM rc=%d vs recorded beam_rc=%d" % (rc, rec_rc))
        elif outb != rec_out:
            verdict("cross/" + name, False,
                    "live BEAM stdout != recorded .beam.out: beam=%r recorded=%r"
                    % (outb[:120], rec_out[:120]))
        else:
            verdict("cross/" + name, True,
                    "BEAM rc=%d stdout == recorded .beam.out (%d bytes)" % (rc, len(rec_out)))
        if (i + 1) % 25 == 0:
            progress("Part D %d/%d pass=%d fail=%d review=%d"
                     % (i + 1, len(cross_disk), results["pass"],
                        results["fail"], results["review"]))
    part_end("Part D: cross BEAM vs recorded results", len(cross_disk))

    # ---- Part E: negative set mapping (no BEAM run)
    part_start("Part E: negative mapping", len(neg_files))
    for f in neg_files:
        if f in exp_map:
            verdict("neg/" + f, True, "mapped to %s" % exp_map[f])
        else:
            verdict("neg/" + f, False, "no EXPECTED.md entry")
    for f in sorted(set(exp_map) - set(neg_files)):
        verdict("neg/" + f, False, "EXPECTED entry without file")
    for bad in exp_bad:
        print("[FAIL] neg/EXPECTED.md %s" % bad, flush=True)
        results["fail"] += 1
        failures.append("neg/EXPECTED.md (" + bad[:60] + ")")
    part_end("Part E: negative mapping", len(neg_files))

    # ---- Observations: "matches BEAM" comments (esa-side claims, not
    # ---- BEAM-verifiable; checked against recorded data where possible)
    print("== Observations: matches-BEAM comments ==", flush=True)
    mb_exam = matches_beam_line(os.path.join(
        ERLSA, "exam", "list_nest_eq_hetero_param",
        "list_nest_eq_hetero_param.esa"))
    print("OBS exam/list_nest_eq_hetero_param: %r (esa-side claim, "
          "not BEAM-verifiable; golden==BEAM verified in Part A)"
          % (mb_exam,), flush=True)
    mb_census = matches_beam_line(os.path.join(CENSUS_DIR, "q_dual_orelse.esa"))
    print("OBS census/q_dual_orelse: %r" % (mb_census,), flush=True)
    m = re.search(r"exe rc=(\d+).*?BEAM rc=(\d+)", mb_census or "")
    if m:
        div_text = read_text(KNOWN_DIVERGENT)
        ok_exe = ("q_dual_orelse" in div_text and m.group(1) in div_text)
        ok_beam = sections.get("q_dual_orelse") is not None and (
            "BEAM rc=%s" % m.group(2)) in sections["q_dual_orelse"]
        print("OBS q_dual_orelse comment rc numbers vs records: "
              "exe rc=%s in known-divergent=%s; BEAM rc=%s in recorded log=%s"
              % (m.group(1), ok_exe, m.group(2), ok_beam), flush=True)
        if not (ok_exe and ok_beam):
            verdict("census/q_dual_orelse-comment", False,
                    "comment rc numbers contradict records")

    print("== SUMMARY pass=%d fail=%d review=%d ==" % (
        results["pass"], results["fail"], results["review"]), flush=True)
    if failures:
        print("non-pass: %s" % "; ".join(failures), flush=True)
    print("== G54 fullcheck end ==", flush=True)
    progress("fullcheck end pass=%d fail=%d review=%d"
             % (results["pass"], results["fail"], results["review"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
