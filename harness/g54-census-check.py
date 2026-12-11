#!/usr/bin/env python3
"""Collect/replay raw comparisons for G54 or the separate portable positive suite.

Run produces records.jsonl and individual raw output files. Check replays
the same gate against those artifacts and the original corpus inventory.
Exit codes: 0 pass, 1 observed regression or failed stage, 2 invalid data.
"""

import argparse
from collections import Counter
import filecmp
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys

SCHEMA = "esa.g54.census.v1"
POSITIVE_SCHEMA = "esa.portable.positives.v1"
REPO = Path(__file__).resolve().parents[1]
CASE_ID = re.compile(r"q_[a-zA-Z0-9_]+")
MODULE_ID = re.compile(r"[a-z][a-z0-9_]*")
POSITIVE_PIPELINE = "standalone_checked"
PIPELINES = {
    "host_frontend": ("beam_compile", "beam", "emit", "build", "exe"),
    "standalone_sla": ("beam_compile", "beam", "emit", "sla_build", "build", "exe"),
    POSITIVE_PIPELINE: ("beam_compile", "beam", "emit", "sla_check",
                        "sla_build", "sa_check", "build", "exe"),
}
# These are the named, existing terminal debts. Neither phase errors nor
# timeout/signal/launcher failures can be waived.
WAIVABLE = {"candidate_accepts_failure", "both_fail_divergent"}


def digest(path):
    h = sha256()
    with path.open("rb") as raw:
        for chunk in iter(lambda: raw.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def inventory(corpus, count):
    files = {}
    for path in sorted(corpus.glob("q_*.esa")):
        name = path.stem
        if not CASE_ID.fullmatch(name) or not path.is_file():
            raise ValueError(f"invalid corpus entry: {path.name}")
        files[name] = (path, digest(path))
    return bounded_inventory(files, count)


def bounded_inventory(files, count):
    if not files or (count is not None and len(files) != count):
        raise ValueError(f"corpus has {len(files)} probes; expected {count or 'at least one'}")
    return files


def pinned_inventory(manifest, root, count):
    document = json.loads(manifest.read_text(encoding="utf-8"), object_pairs_hook=unique_object)
    if (not isinstance(document, dict) or set(document) != {"schema", "cases"}
            or document["schema"] != POSITIVE_SCHEMA or not isinstance(document["cases"], list)):
        raise ValueError("invalid portable positive manifest")
    files = {}
    for case in document["cases"]:
        if not isinstance(case, dict) or set(case) != {"id", "source", "sha256"}:
            raise ValueError("each positive case needs id, source and sha256")
        name, source, source_sha = case["id"], case["source"], case["sha256"]
        if not isinstance(name, str) or not MODULE_ID.fullmatch(name) or name in files:
            raise ValueError(f"invalid or duplicate positive case ID: {name!r}")
        if not isinstance(source, str) or Path(source).is_absolute():
            raise ValueError(f"{name}: expected a repo-relative .esa source")
        path = (root / source).resolve()
        # Canonical file names must agree with unique module IDs. Do not
        # allow two aliases for the same program or copies outside the repo.
        if (not path.is_relative_to(root) or source != path.relative_to(root).as_posix()
                or path.name != f"{name}.esa" or not path.is_file()):
            raise ValueError(f"{name}: expected a repo-local {name}.esa source")
        if (not isinstance(source_sha, str) or not re.fullmatch(r"[0-9a-f]{64}", source_sha)
                or digest(path) != source_sha):
            raise ValueError(f"{name}: source SHA-256 does not match positive inventory")
        files[name] = (path, source_sha)
    return bounded_inventory(files, count)


def selected_inventory(args):
    if args.positive_manifest is not None:
        return pinned_inventory(args.positive_manifest, REPO, args.expected_count)
    return inventory(args.corpus, args.expected_count)


def executable(command):
    located = shutil.which(command)
    if located is None:
        raise ValueError(f"executable not found: {command}")
    return str(Path(located).absolute())


def path_for(case_dir, phase, stream):
    return case_dir / f"{phase}.{stream}"


def capture(case_dir, phase, command, cwd, timeout):
    stdout = path_for(case_dir, phase, "stdout")
    stderr = path_for(case_dir, phase, "stderr")
    with stdout.open("wb") as out, stderr.open("wb") as err:
        try:
            with subprocess.Popen(
                command, cwd=cwd, env={**os.environ, "ERL_CRASH_DUMP": os.devnull},
                stdin=subprocess.DEVNULL, stdout=out, stderr=err, start_new_session=True,
            ) as child:
                try:
                    rc = child.wait(timeout=timeout)
                    status = {"state": "exited", "code": rc} if rc >= 0 else {
                        "state": "signal", "code": -rc
                    }
                except subprocess.TimeoutExpired:
                    try:
                        os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    child.wait()
                    status = {"state": "timeout"}
        except OSError as exc:
            err.write(str(exc).encode("utf-8", errors="replace"))
            status = {"state": "launch_error"}
    return {**status, "stdout_sha256": digest(stdout), "stderr_sha256": digest(stderr)}


def success(status):
    return status.get("state") == "exited" and status.get("code") == 0


def collect(args, files, directory):
    erlc, erl, esa, sa = map(executable, (args.erlc, args.erl, args.esa, args.sa))
    sla_bin = executable(args.sla_bin) if args.sla_bin else None
    positive = args.positive_manifest is not None
    pipeline = POSITIVE_PIPELINE if positive else ("standalone_sla" if sla_bin else "host_frontend")
    sla_dir = args.sla_dir.resolve() if args.sla_dir else None
    if sla_dir is not None and not sla_dir.is_dir():
        raise ValueError(f"invalid SLA workdir: {sla_dir}")
    directory.mkdir(parents=True, exist_ok=False)
    with (directory / "records.jsonl").open("x", encoding="utf-8") as records:
        for name, (src, source_sha) in files.items():
            case_dir = directory / "cases" / name
            case_dir.mkdir(parents=True)
            # Both sides start with the same bytes, even if the supplied
            # source directory changes while the census is running.
            local = case_dir / src.name
            shutil.copyfile(src, local)
            if digest(local) != source_sha:
                raise ValueError(f"source changed since inventory: {name}")
            erl_src = case_dir / f"{name}.erl"
            shutil.copyfile(local, erl_src)
            sla = case_dir / f"{name}.sla"
            exe = case_dir / f"{name}.exe"
            stages = {}

            def observe(phase, command, cwd=case_dir, timeout=120):
                result = capture(case_dir, phase, command, cwd, args.timeout or timeout)
                stages[phase] = result
                return success(result)

            if observe("beam_compile", [erlc, "-o", str(case_dir), str(erl_src)], timeout=30):
                observe("beam", [erl, "-noshell", "-noinput", "-pa", str(case_dir),
                                 "-s", name, "main", "-s", "init", "stop"], timeout=20)
            if observe("emit", [esa, str(local), "-o", str(sla)]):
                build_input = sla
                ready = True
                if sla_bin:
                    build_input = sla.with_suffix(".sa")
                    ready = not positive or observe("sla_check", [sla_bin, "check", str(sla)],
                                                    cwd=sla_dir or case_dir)
                    if ready:
                        ready = observe("sla_build", [sla_bin, "build", str(sla), "--out",
                                                       str(build_input)], cwd=sla_dir or case_dir)
                    if ready and positive:
                        ready = observe("sa_check", [sa, "check", str(build_input)],
                                        cwd=sla_dir or case_dir)
                build_cmd = [sa, "build-exe", str(build_input)]
                if positive:
                    build_cmd.append("--no-incremental")
                if ready and observe("build", [*build_cmd, "-o", str(exe)],
                                     cwd=sla_dir or case_dir, timeout=180):
                    observe("exe", [str(exe)], timeout=30)
            row = {"schema": SCHEMA, "id": name, "source_sha256": source_sha,
                   "pipeline": pipeline, "stages": stages}
            records.write(json.dumps(row, sort_keys=True) + "\n")
            records.flush()
    # Catch additions/deletions (including while the early cases were running).
    if selected_inventory(args) != files:
        raise ValueError("corpus changed while collecting observations")


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def load(directory, files, positive):
    rows = {}
    with (directory / "records.jsonl").open(encoding="utf-8") as records:
        for no, line in enumerate(records, 1):
            try:
                row = json.loads(line, object_pairs_hook=unique_object)
            except ValueError as exc:
                raise ValueError(f"record line {no}: {exc}") from exc
            if not isinstance(row, dict) or row.get("schema") != SCHEMA:
                raise ValueError(f"record line {no}: unsupported schema")
            name = row.get("id")
            if not isinstance(name, str) or name not in files or name in rows:
                raise ValueError(f"record line {no}: unknown or duplicate probe ID {name!r}")
            if row.get("source_sha256") != files[name][1]:
                raise ValueError(f"{name}: corpus source digest differs from record")
            pipeline = row.get("pipeline")
            if (not isinstance(pipeline, str) or pipeline not in PIPELINES
                    or (pipeline == POSITIVE_PIPELINE) != positive):
                raise ValueError(f"{name}: wrong pipeline for this census mode")
            stages = row.get("stages")
            if not isinstance(stages, dict) or stages.keys() - set(PIPELINES[pipeline]):
                raise ValueError(f"{name}: invalid stage map")
            if positive:
                for suffix in (".esa", ".erl"):
                    snapshot = directory / "cases" / name / (name + suffix)
                    if not snapshot.is_file() or digest(snapshot) != files[name][1]:
                        raise ValueError(f"{name}: missing or altered {suffix} source snapshot")
            rows[name] = row
    missing = sorted(files.keys() - rows.keys())
    if missing:
        raise ValueError("missing probe IDs: " + ", ".join(missing))
    return rows


def allowances(path, files):
    known = {}
    if path is None:
        return known
    for no, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(maxsplit=4)
        if len(parts) != 5:
            raise ValueError(f"{path.name}:{no}: expected ID class BEAM_RC EXE_RC reason")
        name, kind, raw_brc, raw_erc, _ = parts
        brc, erc = int(raw_brc), int(raw_erc)
        valid = (kind == "candidate_accepts_failure" and brc > 0 and erc == 0) or (
            kind == "both_fail_divergent" and min(brc, erc) > 0 and brc != erc
        )
        if name not in files or name in known or kind not in WAIVABLE or not valid:
            raise ValueError(f"{path.name}:{no}: invalid, duplicate or unknown allowance")
        known[name] = (kind, brc, erc)
    return known


def validate_capture(case_dir, name, phase, status):
    if not isinstance(status, dict):
        raise ValueError(f"{name} {phase}: invalid stage status")
    state, code = status.get("state"), status.get("code")
    if state == "exited" and type(code) is int and 0 <= code <= 255:
        pass
    elif state == "signal" and type(code) is int and code > 0:
        pass
    elif state in ("timeout", "launch_error") and "code" not in status:
        pass
    else:
        raise ValueError(f"{name} {phase}: invalid termination record")
    for stream in ("stdout", "stderr"):
        path = path_for(case_dir, phase, stream)
        if not path.is_file() or digest(path) != status.get(f"{stream}_sha256"):
            raise ValueError(f"{name} {phase}: missing or altered raw {stream}")


def raw_equal(case_dir, stream):
    return filecmp.cmp(path_for(case_dir, "beam", stream),
                       path_for(case_dir, "exe", stream), shallow=False)


def classify(directory, name, row):
    phases = row["stages"]
    case_dir = directory / "cases" / name
    for phase, status in phases.items():
        validate_capture(case_dir, name, phase, status)
    for phase in PIPELINES[row["pipeline"]]:
        status = phases.get(phase)
        if status is None:
            return f"{phase}_missing", None, None, "required phase missing"
        if status["state"] != "exited":
            return f"{phase}_{status['state']}", None, None, str(status.get("code", ""))
        if phase not in {"beam", "exe"} and not success(status):
            return f"{phase}_failed", None, None, f"exit {status['code']}"
    brc, erc = phases["beam"]["code"], phases["exe"]["code"]
    same_out, same_err = raw_equal(case_dir, "stdout"), raw_equal(case_dir, "stderr")
    detail = f"beam={brc} exe={erc} stdout={'same' if same_out else 'different'} stderr={'same' if same_err else 'different'}"
    if brc == erc == 0:
        kind = "match" if same_out and same_err else "output_mismatch"
    elif brc and not erc:
        kind = "candidate_accepts_failure"
    elif erc and not brc:
        kind = "candidate_runtime_failure"
    elif brc != erc:
        kind = "both_fail_divergent"
    else:
        # Same numeric exit and even identical bytes are not an independent
        # language-error equivalence assertion. Do not certify as a pass.
        kind = "both_fail_unverified"
    return kind, brc, erc, detail


def gate(args, directory, files, known):
    positive = args.positive_manifest is not None
    rows = load(directory, files, positive)
    counts = Counter()
    failures = 0
    for name, row in sorted(rows.items()):
        kind, brc, erc, detail = classify(directory, name, row)
        counts[kind] += 1
        if kind == "match":
            if name in known:
                print(f"{args.label} RESOLVED {name}: remove stale allowance")
        elif known.get(name) == (kind, brc, erc):
            # Retain the raw files and explicitly show byte differences for
            # registered legacy runtime divergences. Never count them as match.
            print(f"{args.label} KNOWN {name} {kind}: {detail}")
        else:
            failures += 1
            print(f"{args.label} FAIL {name} {kind}: {detail}")
    if positive:
        passed = Counter(phase for row in rows.values() for phase, status in row["stages"].items()
                         if success(status))
        print(f"{args.label} stage-exit-zero " + " ".join(
            f"{phase}={passed[phase]}/{len(rows)}" for phase in PIPELINES[POSITIVE_PIPELINE]))
    print(f"{args.label} probes={len(rows)} unexpected={failures} " +
          " ".join(f"{key}={n}" for key, n in sorted(counts.items())))
    return int(failures > 0)


def parse():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    runner = sub.add_parser("run", help="write a fresh artifact directory, then gate it")
    checker = sub.add_parser("check", help="replay the gate from raw artifacts")
    for mode in (runner, checker):
        selection = mode.add_mutually_exclusive_group(required=True)
        selection.add_argument("--corpus", type=Path, help="legacy q_*.esa census directory")
        selection.add_argument("--positive-manifest", type=Path,
                               help="trusted, hash-pinned positive inventory (requires standalone SLA)")
        mode.add_argument("--out", type=Path, required=True, help="census artifact directory")
        mode.add_argument("--expected-count", type=int)
        mode.add_argument("--known", type=Path, help="exact legacy termination exceptions")
        mode.add_argument("--label", help="display only; never parsed")
    runner.add_argument("--esa", required=True)
    runner.add_argument("--sa", default="sa")
    runner.add_argument("--sla-bin", help="standalone SLA CLI for hosts without the plugin")
    runner.add_argument("--sla-dir", type=Path, help="optional toolchain working directory")
    runner.add_argument("--erl", default="erl")
    runner.add_argument("--erlc", default="erlc")
    runner.add_argument("--timeout", type=float, help="test override in seconds for each phase")
    args = parser.parse_args()
    if args.positive_manifest is not None:
        if args.known is not None:
            parser.error("--positive-manifest does not allow --known")
        if args.command == "run" and not args.sla_bin:
            parser.error("--positive-manifest run requires --sla-bin")
    if args.label is None:
        args.label = "ESA-POSITIVE" if args.positive_manifest is not None else "G54"
    if args.expected_count is not None and args.expected_count < 1:
        parser.error("--expected-count must be positive")
    if args.command == "run" and args.timeout is not None:
        if not 0 < args.timeout < float("inf"):
            parser.error("--timeout must be positive and finite")
    return args


def main():
    args = parse()
    try:
        files = selected_inventory(args)
        directory = args.out.resolve()
        known = allowances(args.known, files)
        if args.command == "run":
            collect(args, files, directory)
        return gate(args, directory, files, known)
    except (OSError, ValueError) as exc:
        print(f"{args.label} INVALID census: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
