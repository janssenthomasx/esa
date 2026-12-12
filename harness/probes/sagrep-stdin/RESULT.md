# ESA: first-line literal search on borrowed stdin

This opt-in status-only profile is **not a grep CLI**. It accepts the
terminal program in [lineprobe.esa](lineprobe.esa) with a fixed 1–8 byte
printable ASCII needle and consistently renamed input and predicate
variables. There is no general input value, output of matched text,
CLI pattern, file, directory, network access or speed result.

## Admission and behavior

Use `--stdin-line-exit` after the source filename, without either argv
option. The simple source basename can contain ASCII letters, digits,
underscore, dash or dot. Only quote and backslash escapes are accepted
as backslash escapes; this conservative source check includes comments.
The named module must export only the single, unguarded `main/0`, with
no other functions, records or opaque attributes.

The compiler checks the complete terminal case, including the exact
empty prompt, variable bindings, length guard, ASCII predicate, call to
`string:str/2`, and exit arms. In particular, it does **not** impose
silent limits on an unbounded Erlang program.

- 0: the first line contains the exact literal. No case folding.
- 1: no match, blank first line or EOF before any input.
- 2: error, more than 64 characters including a normalized line ending,
  NUL, or a non-ASCII character. The source explicitly requests each
  rejection. Errors and invalid input take precedence over a match.

The measurement is for Linux, OTP 27 with `LC_ALL=C`, and finite,
closed synthetic input pipes. OTP returns a list containing LF for a
blank line, normalizes CRLF to LF, and retains a standalone CR. Neither
CR nor LF is allowed in the needle. The generated code therefore
counts a CRLF pair once, without removing embedded CR or joining the
bytes on either side of it. A final line needs no line ending.

## Stream and arithmetic

The standard `sa_std/io/io.sai` contract defines stdin as borrowed. The
program calls `sla_io_stdin` once. Each `sla_io_read` uses a one-byte
stack destination, capacity 1 and a separate u64 count. The status and
count are checked before any byte is used. There is no close, owned
read buffer, `read_line` handle, argv lookup or new authority. The byte
reader distinguishes EOF from a blank line; the line-handle API does
not preserve those distinctions or standalone CR for this profile.

The loop consumes the first line through LF or EOF, including on an
early match or invalid byte, **except** that an over-limit line stops
at the overflow decision. It makes at most 65 read calls. In that last
case more bytes of the same line may remain unread; this is not a
stream-position compatibility guarantee for arbitrary Erlang readers.
A wrapped read failure or an impossible count above 1 would return 2;
neither path was fault-injected.

For a width `w` the comparison uses the exact base-256 suffix,
`(window % 256^(w-1))*256 + byte`. The divisor is nonzero and at most
2^56. Every byte in the window is checked ASCII. The product plus the
next byte fits u64. There is no hash collision or source interpolation:
the compiler writes only the three decimal constants for the width,
divisor and key. No line buffer or second-line lookahead is needed.

## Replay

[Cases and tool identities](cases.json) record raw input in hex,
actual OTP/native triples, the separate pipe-tail checks and hashes.
Use the pinned SCI and SLA revisions with their matching standard
libraries, Linux/amd64, Zig 0.17.1, LLVM 14 and ICU 74. With those tools
on PATH, OTP 27 and a fresh default Cargo target, start at repo root:

```sh
set -eu
export LC_ALL=C TZ=UTC
root=$PWD
(cd esa && cargo build --offline --frozen -p esa-cli --bin esa)
(cd esa && cargo test --offline --frozen -p esa-cli --test stdin_line_exit)
d=$(mktemp -d)
cd "$d"
cp "$root/harness/probes/sagrep-stdin/lineprobe.esa" .
cp lineprobe.esa lineprobe.erl
erlc lineprobe.erl
"$root/esa/target/debug/esa" lineprobe.esa --stdin-line-exit -o source.sla
sla check source.sla
sla build source.sla --no-cache --out trial.sa
sa check trial.sa
sa build-exe trial.sa --no-incremental -o trial
printf 'needle\nrest\n' | erl -noshell -pa . -eval 'lineprobe:main().' -extra
printf 'needle\nrest\n' | ./trial
```

Both example commands exit 0 without output. For all rows, repeat with
each matching basename in an isolated directory. Send the exact decoded
`stdin_hex` without appending LF; compare exit, stdout and stderr,
including expected 1 and 2. For a pipe-tail check, keep the parent read
end of an anonymous pipe, pass its read end as the program's stdin,
close the writer after sending the finite bytes and compare the unread
tail after the process exits. Artifact hashes identify measured builds;
compiler paths and build settings may affect byte reproducibility.

## Observed scope

- All 57 OTP/native pairs agreed: 26 hits, 22 misses or EOFs, 9 status-2
  results. Ten separate native-only pipe checks preserved the exact
  unread tail. No stdin/file combination or performance suite ran.
- 44 unsupported source/filename shapes were refused without an output
  file; 7 incompatible or unknown option lists were rejected. Ordinary,
  count-only and argument-match modes retained their original refusals.
- 18 existing source files emitted identical SLA to the parent. New
  executables matched OTP in 10 ordinary cases (including `core2`, which
  printed 2), 31 count-only and 48 argv-match runs. Ten separate SA
  assertion tests passed. Thirteen focused Rust tests passed including
  four new admission/emission tests, not the entire historical suite.
