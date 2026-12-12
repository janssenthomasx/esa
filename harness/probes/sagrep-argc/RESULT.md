# ESA: opt-in count-only CLI exit

This is an input and exit-status milestone, **not a grep executable**. It
does not recover argument contents, read files or stdin, list directories,
or measure performance. The previous [search core](../sagrep-head/RESULT.md)
is a separate static application. No actor, layout, runtime or permission
change is part of this patch.

Pass `--argc-exit` explicitly **after** the source path. Ordinary compilation
keeps the existing unsupported-call diagnostics. The profile accepts only
a named module exporting just a single unguarded `main/0`, without records,
opaque attributes or helpers. Its sole expression is a terminal case whose
scrutinee is `length(init:get_plain_arguments())` or the qualified
`erlang:length` equivalent. There must be one to eight distinct unguarded
count literals from 0 through 63 and then a wildcard. Every body is exactly
`erlang:halt(0)`, `erlang:halt(1)`, or `erlang:halt(2)`. This is not general
support for the list returned by `init`, process termination, or effects.

The compiler checks this complete shape before inference. It emits one
`sa_env_argc()` from the standard environment interface. The host's zero
error sentinel returns 2 before subtraction. Otherwise the count excludes
the executable. A true empty argument still counts. A larger count than any
literal takes the source wildcard; counts are not clamped. Each terminal
branch returns its status from native main. It is not simulated as a print
or forced to success. There is no static main-value assertion for this
process-dependent input. The actual CLI, not generated constants, is the
test. The host-error sentinel was reviewed in emitted code, not injected.

## Evidence

[Case IDs, arguments, statuses and build hashes](cases.json). Input: OTP
27 `-extra` versus the matching ordinary command line. Output route:
ESA to [SLA a274cb8a](https://github.com/layola13/sa_plugin_sla/commit/a274cb8a2dbd431acf975f80865814011b26330a)
to [SA ca28dc0f](https://github.com/layola13/sci/commit/ca28dc0f160e1bc2211a0badae6b26ecb5deff2c)
to a fresh native executable.

- Three status mappings and seven argv vectors: 21/21 exact OTP versus
  native exit status, stdout and stderr. The empty string counts as one;
  a missing argument counts as zero.
- Separate full eight-arm input: 10/10, including 63 operands returning
  2 and 64 falling through to 0. These are counts, not file reads.
- Twelve compile-only unsupported shapes rejected with ERLSA-4010 and no
  output artifact. Twelve option/default controls, including the unchanged
  normal diagnostic, an environment-only attempt, duplicate flag and
  `--no-cache` refusal. Three new and three prior focused Rust tests passed.
- In ordinary mode, six prior search-head fixtures (including the original
  core) and four signed arithmetic fixtures emitted byte-identical SLA to
  the previous fork. All ten also matched OTP natively and passed their
  separate generated SA tests. This is not the whole historical suite.

## Recheck

Use the pinned tools and their matching standard libraries, a trusted OTP
installation, and a new scratch directory. From the repository root:

```sh
set -eu
: "${ESA:?}" "${SLA:?}" "${SA:?}" "${OUT:?}"
cargo test --frozen --manifest-path esa/Cargo.toml -p esa-cli --test argc_exit
cargo test --frozen --manifest-path esa/Cargo.toml -p esa-cli --test integer_match sagrep_repeated_heads
cargo test --frozen --manifest-path esa/Cargo.toml -p esa-cli --test integer_match generated_signed_integer_arithmetic_assertions
for name in sagrep_count sagrep_two sagrep_order sagrep_boundary; do
  src="harness/probes/sagrep-argc/$name.esa"
  cp "$src" "$OUT/$name.erl"
  erlc -o "$OUT" "$OUT/$name.erl"
  "$ESA" "$src" --argc-exit -o "$OUT/$name.sla"
  "$SLA" check "$OUT/$name.sla"
  "$SLA" build "$OUT/$name.sla" --no-cache --out "$OUT/$name.sa"
  "$SA" check "$OUT/$name.sa"
  "$SA" build-exe "$OUT/$name.sa" --no-incremental -o "$OUT/$name"
done
```

Run the same argument vector in each half. For example, both commands here
must return **1** with no output, so capture status rather than relying on
a shell's normal success rule:

```sh
set +e
erl -noshell -pa "$OUT" -eval 'sagrep_count:main().' -extra ''
echo "OTP status: $?"
"$OUT/sagrep_count" ''
echo "Native status: $?"
```
