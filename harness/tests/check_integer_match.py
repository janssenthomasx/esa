#!/usr/bin/env python3
"""Check native match or format probes, including intentional badmatch."""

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
FORMAT_MATCH = {
    "q_fmt_atom_call": b"number(3)\natom\nvalue: 3 blue\n",
    "q_fmt_tuple_call": b"build(8)\nvalue: {8,9}\n",
    "q_format_folded_predicate": b"eval(1)\neval(2)\ntype: true 2\n",
    "q_format_binding": b"eval(3)\nbetween\neval(4)\nbound: 4 3 3\n",
    "q_format_direct": b"eval(1)\neval(2)\nouter: 1, 12\n",
    "q_format_float": b"rhs\nrhs\n2.5 -1.25\n",
    "q_format_late_prelude": b"eval(2)\nlist(5)\nvalues: 2 [5,6]\n",
    "q_format_nested": b"eval(1)\neval(2)\neval(3)\neval(4)\nnested: {1,2} 34\n",
    "q_format_static_chars": b'char 65\nchar 66\nchar 67\ntext\nAB | "C" | done\n',
}
FORMAT_BADMATCH = {"q_format_failed_arg": b"eval(1)\n"}
ATOM_MATCH = {
    "q_atom_match_literal_ok": b"kept\n",
    "q_bool_match_return": b"rhs=4\nmatch=true\n",
}
ATOM_BADMATCH = {
    "q_atom_match_bool_class": b"",
    "q_atom_match_literal_fail": b"",
    "q_atom_match_numeric_class": b"rhs\n",
    "q_bool_match_atom_class": b"",
    "q_bool_match_literal_fail": b"",
    "q_bool_match_rhs_order": b"rhs=1\nchecked\nrhs=0\n",
}
ATOM_BADMATCH_TERM = {
    "q_atom_match_bool_class": b"false",
    "q_atom_match_literal_fail": b"pending",
    "q_atom_match_numeric_class": b"1",
    "q_bool_match_atom_class": b"pending",
    "q_bool_match_literal_fail": b"false",
    "q_bool_match_rhs_order": b"false",
}
BARE_FLOAT_MATCH = {
    "q_bare_float_literal_ok": b"before\nafter\n",
    "q_bare_float_literal_once": b"rhs\nvalue=-0.0\n",
    "q_bare_float_literal_zero_same": b"signed\n",
}
BARE_FLOAT_BADMATCH = {
    "q_bare_float_literal_atom": b"before\n",
    "q_bare_float_literal_bad": b"before\n",
    "q_bare_float_literal_bool": b"before\n",
    "q_bare_float_literal_integer": b"before\nrhs\n",
    "q_bare_float_literal_once_bad": b"rhs\nchecked\nrhs\n",
    "q_bare_float_literal_zero_other": b"before\n",
}
SUITES = {
    "bare-float-match": (BARE_FLOAT_MATCH, BARE_FLOAT_BADMATCH),
    "atom-match": (ATOM_MATCH, ATOM_BADMATCH),
    "format-order": (FORMAT_MATCH, FORMAT_BADMATCH),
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
            if name in ATOM_BADMATCH_TERM:
                expected = b"{badmatch," + ATOM_BADMATCH_TERM[name] + b"}"
                require(expected in beam_stdout + beam_stderr, f"{name}: wrong BEAM badmatch term")
            require(exe_stdout == bad[name] and beam_stdout.startswith(bad[name])
                    and b"continued" not in beam_stdout and b"outer:" not in beam_stdout,
                    f"{name}: wrong effects before or after badmatch")
        print(f"PASS {name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
