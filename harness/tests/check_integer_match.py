#!/usr/bin/env python3
"""Check the expected outcome of the five real integer-match census probes."""

import argparse
import json
from pathlib import Path

MATCH = {"q_match_equal": b"kept\n", "q_match_once": b"rhs\n1\n"}
BADMATCH = {"q_match_fail": b"", "q_match_float": b"", "q_match_guarded": b"passed\n"}


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    artifacts = parser.parse_args().artifacts
    rows = [json.loads(line) for line in (artifacts / "records.jsonl").read_text().splitlines()]
    require(len(rows) == len(MATCH) + len(BADMATCH), "wrong record count")
    require({row["id"] for row in rows} == MATCH.keys() | BADMATCH.keys(), "wrong probe IDs")
    for row in rows:
        name = row["id"]
        directory = artifacts / "cases" / name
        stages = row["stages"]
        for phase in ("beam_compile", "emit", "build"):
            status = stages.get(phase, {})
            require(status.get("state") == "exited" and status.get("code") == 0,
                    f"{name}: {phase} did not pass")
        if row["pipeline"] == "standalone_sla":
            status = stages.get("sla_build", {})
            require(status.get("state") == "exited" and status.get("code") == 0,
                    f"{name}: sla_build did not pass")
        beam_stdout = (directory / "beam.stdout").read_bytes()
        beam_stderr = (directory / "beam.stderr").read_bytes()
        exe_stdout = (directory / "exe.stdout").read_bytes()
        exe_stderr = (directory / "exe.stderr").read_bytes()
        for side in ("beam", "exe"):
            status = stages.get(side, {})
            require(status.get("state") == "exited", f"{name}: {side} did not exit")
            if name in MATCH:
                require(status["code"] == 0, f"{name}: {side} was not successful")
            else:
                require(status["code"] != 0, f"{name}: {side} silently accepted badmatch")
        if name in MATCH:
            require(beam_stdout == exe_stdout == MATCH[name] and beam_stderr == exe_stderr == b"",
                    f"{name}: stdout/stderr mismatch")
        else:
            require(b"badmatch" in beam_stdout + beam_stderr, f"{name}: BEAM did not raise badmatch")
            require(b"PANIC" in exe_stdout + exe_stderr, f"{name}: target did not panic")
            require(exe_stdout == BADMATCH[name] and b"continued" not in beam_stdout,
                    f"{name}: wrong effects before or after badmatch")
        print(f"PASS {name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
