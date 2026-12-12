# ESA sagrep: repeated integer-list heads in scalar function clauses

This is a search-core fix, **not a grep CLI or benchmark**. Base: janssenthomasx/esa
`f2b1b6df460bca34e395416508a1e1607a4d48ce` (P49). Original Kit fixture
`core2.esa` is byte-identical to layola13/esa
`513b63f8fb53cb13f92ccdae9440b446c0fdb9d1:sagrep/core2.esa`,
SHA-256 `3f46616104bd66049727068d03f7bafcb6ecb4a3c285660bd89f0b85ca11c775`.

## Why native output was wrong

In `prefix([A|T1], [A|T2])`, the second A must match the first one. P49
rebound A instead, testing only the two lengths. Every position with five
characters remaining in the 24-character input matched. Both generated code
and the constant evaluator made this error: the fresh native program printed
20 and its generated assertion also expected 20. Erlang/OTP printed 2.

The supported pair has two direct single-head patterns, the same named head,
independent variable tails and nonzero-capacity integer-list parameters.
The first head is bound once. Matching checks each length before comparing
the two runtime slots, before explicit guards and before tail copies or body
effects. No call argument is reevaluated. A mismatch continues to the next
clause. The evaluator separately reuses the first binding for exact matching.
The original assertion now compares with 2. Anonymous underscores remain
independent. There are no parser, shared ABI, layout or runtime edits.

## Focused results

Values below are ordered stdout lines. Each native run and OTP oracle
returned 0 with empty stderr. These are independent processes, not just
assertions about emitted text.

| Fixture | P49 native | OTP and fixed native |
| --- | --- | --- |
| core2 | 20 | 2 |
| head_pairs | 97,98,0,0,0 | 97,0,0,0,0 |
| head_guard | 10,20,10,20 | 10,20,30,30 |
| head_effect | 98,1,97,1 | 0,2,97,1 |
| head_overlap | 4,2,2,0 | 2,2,0,0 |
| head_distinct | 195,1,0 | 195,1,0 |

All six corrected generated SA tests separately ran and passed. The distinct
and wildcard control retained byte-identical SLA and SA. Six additional
OTP-valid files ending in `_boundary.esa` are explicit refusals (ERLSA-4014,
exit 2, no SLA): atom and float lists, shared named tails, third parameter,
repeated heads in one pattern and a whole parameter sharing a head. This is
not a general repeated-pattern implementation.

Two new and four existing focused Cargo tests passed. A separate 42-file
emit-only comparison over ordinary-list-head-equality, ordinary-closed-list-tail-boundaries,
ordinary-function-guard-alternatives and ordinary-private-mixed-integer-guards
preserved all 19 emitted files byte-for-byte and all 23 refusal results.
Five separate source-valid calls remain ERLSA-4010 on both frontends:
init:get_plain_arguments/0, file:read_file/1, io:get_line/1, file:list_dir/1
and os:getenv/1. No full historical suite, CLI verification or throughput run.

## Recheck

Used rustc 1.100.1, Erlang/OTP 27.3.4.1, SLA 0.1.8 and SA 0.1.11
(20e6e650). From a clean checkout with the existing SA/SLA standard
directories configured, start with a new build/output directory:

```sh
set -eu
root=$PWD
work=$(mktemp -d)
export CARGO_TARGET_DIR=$work/target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
cargo build --manifest-path esa/Cargo.toml --frozen -p esa-cli --bin esa
for filter in sagrep_repeated_heads static_list_head_equality static_closed_list_can_check proved_private_integer_functions_mix; do
  cargo test --manifest-path esa/Cargo.toml --frozen -p esa-cli --test integer_match "$filter"
done
for name in core2 head_pairs head_guard head_effect head_overlap head_distinct; do
  mkdir "$work/$name"
  cd "$work/$name"
  cp "$root/harness/probes/sagrep-head/$name.esa" "$name.erl"
  cp "$name.erl" "$name.esa"
  erlc "$name.erl"
  erl -noshell -pa . -eval "$name:main(),halt(0)." >otp.out 2>otp.err
  "$CARGO_TARGET_DIR/debug/esa" "$name.esa" -o "$name.sla"
  sla check "$name.sla"
  sla build "$name.sla" --no-cache --out "$name.sa"
  sa check "$name.sa"
  sa build-exe "$name.sa" --no-incremental -o "$name"
  "./$name" >native.out 2>native.err
  test ! -s otp.err && test ! -s native.err || exit 1
  cmp otp.out native.out
  sa test "$name.sa" --no-incremental
done
```
