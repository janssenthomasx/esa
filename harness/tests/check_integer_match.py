#!/usr/bin/env python3
"""Check observable behavior of the native literal/repeated match probes."""

import argparse
import json
from pathlib import Path

MATCH = {"q_match_equal": b"kept\n", "q_match_once": b"rhs\n1\n"}
BADMATCH = {"q_match_fail": b"", "q_match_float": b"", "q_match_guarded": b"passed\n"}
REPEATED_MATCH = {"q_rebind_exact": b"1 blue true\n"}
REPEATED_BADMATCH = {
    "q_rebind_bad": b"",
    "q_rebind_wrong_number_kind": b"",
    "q_rebind_signed_zero": b"",
    "q_rebind_rhs_once": b"rhs\nmatched\nrhs\n",
}

FLOAT_MATCH = {
    "q_rebind_float_equal": b"rhs\n2.5\nrhs\n-1.25\n",
    "q_rebind_float_nonzero_literal": b"matched\n2.5\n",
    "q_rebind_float_same_zero": b"0.0 -0.0\n",
}
FLOAT_BADMATCH = {
    "q_rebind_float_literal": b"matched\n",
    "q_rebind_float_mixed_zero": b"",
    "q_rebind_float_unequal": b"rhs\nmatched\nrhs\n",
}
SUITES = {
    "integer-match": (MATCH, BADMATCH),
    "repeated-match": (REPEATED_MATCH, REPEATED_BADMATCH),
    "repeated-float": (FLOAT_MATCH, FLOAT_BADMATCH),
}


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    parser.add_argument("--suite", choices=SUITES, default="integer-match")
    args = parser.parse_args()
    artifacts = args.artifacts
    good, bad = SUITES[args.suite]
    rows = [json.loads(line) for line in (artifacts / "records.jsonl").read_text().splitlines()]
    require(len(rows) == len(good) + len(bad), "wrong record count")
    require({row["id"] for row in rows} == good.keys() | bad.keys(), "wrong probe IDs")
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
            if name in good:
                require(status["code"] == 0, f"{name}: {side} was not successful")
            else:
                require(status["code"] != 0, f"{name}: {side} silently accepted badmatch")
        if name in good:
            require(beam_stdout == exe_stdout == good[name] and beam_stderr == exe_stderr == b"",
                    f"{name}: stdout/stderr mismatch")
        else:
            require(b"badmatch" in beam_stdout + beam_stderr, f"{name}: BEAM did not raise badmatch")
            require(b"PANIC" in exe_stdout + exe_stderr, f"{name}: target did not panic")
            require(exe_stdout == bad[name] and beam_stdout.startswith(bad[name])
                    and b"continued" not in beam_stdout,
                    f"{name}: wrong effects before or after badmatch")
        print(f"PASS {name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
