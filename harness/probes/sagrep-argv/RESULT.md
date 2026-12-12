# ESA: opt-in matching of one command-line argument

This is a terminal dispatch profile, **not grep or general argv support**.
Pass `--argv-match-exit` after the source path. It is mutually exclusive
with the earlier [count-only profile](../sagrep-argc/RESULT.md).
Ordinary compilation and the count-only option still refuse these text
cases. No argument is passed to another function in the Erlang source.
There is no input file, stdin, directory, network or actor operation.

## Exact profile

Use a simple ASCII source filename (letters, digits, dots, dashes and
underscores). A named module exports just a single unguarded `main/0`,
without helper functions, records or opaque attributes. Its only expression
must be a case on `init:get_plain_arguments()`, with these unguarded arms:

1. `[]` for **no** user arguments.
2. One to four distinct one-element lists, each containing a nonempty
   string literal of 1–32 printable ASCII bytes. Only escaped double quote
   and escaped backslash are accepted as backslash escapes. The conservative
   escape check covers the whole source, including comments.
3. A final `_ -> erlang:halt(2)`. All other bodies must be exactly
   `erlang:halt(0)`, `erlang:halt(1)` or `erlang:halt(2)`.

The host count includes the executable. Zero user arguments take the
first arm; two or more take the fallback. With one user argument the
decoder must also report two JSON elements before element 1 is read.
Linux can drop empty strings in its JSON view. An explicit empty string
therefore returns 2, never the no-argument arm. The profile cannot match,
reconstruct or forward an empty string. It forbids a different fallback
rather than assigning a new meaning to such sources.

The compiler emits only numeric byte arrays for patterns. Equal byte
length and an exact prefix comparison implement equality. The string
pointer is borrowed while the child is live; no text or pointer escapes
the classifier. For each acquired handle the normal code path closes
child, document and environment buffer in reverse order, including
early returns from the inner helpers. Both JSON releases check their
fallible result and payload; the buffer release checks status. Host
failure selects 2. This is not runtime fault injection or a leak test.

## Reproduce

Use the revisions and hashes in [cases.json](cases.json) with the official
Linux/amd64 CLI builds, matching SA/SLA standard libraries, OTP 27,
Zig 0.17.1, LLVM 14 and ICU 74. From the repository root, with a clean
Cargo target and trusted `sa`, `sla`, `erl` and `erlc` on PATH:

```sh
set -eu
root=$PWD
(cd esa && cargo build --offline --frozen -p esa-cli --bin esa)
(cd esa && cargo test --offline --frozen -p esa-cli --test argv_match_exit)
dir=$(mktemp -d)
cp harness/probes/sagrep-argv/*.esa "$dir/"
cd "$dir"
cp sagrep_flags.esa sagrep_flags.erl
erlc sagrep_flags.erl
"$root/esa/target/debug/esa" sagrep_flags.esa --argv-match-exit -o demo.sla
sla check demo.sla
sla build demo.sla --no-cache --out candidate.sa
sa check candidate.sa
sa build-exe candidate.sa --no-incremental -o candidate
erl -noshell -pa . -eval 'sagrep_flags:main().' -extra -F
./candidate -F
```

Both example processes exit 0 and print nothing. For the full focused
matrix, repeat the same steps for each named module and exact user argv
in the ledger. Compare exit code, stdout and stderr, preserving argument
boundaries (notably spaces and empty strings). Use the ledger status
rather than shell stop-on-error for expected nonzero codes.

**Observed:** 48/48 OTP and real native runs agreed with empty stdout and
stderr. The compiler rejected 31 excluded inputs and seven flag/default
controls without output artifacts. All 31 previous count checks were
rebuilt and rerun, and ten ordinary fixtures retained byte-identical SLA
and matched OTP in new native binaries; their ten separate SA tests
passed. Nine focused Rust tests passed. No full historical suite, formal
sagrep acceptance, or performance comparison is claimed.
