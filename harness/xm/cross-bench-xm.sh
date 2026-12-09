#!/bin/bash
# Four-end cross eval, esa side — muse #26483 (same calibre as BENCH-esa #26428).
# 42 programs in cross/*.esa (6 original + 6 G12 extension + 13 G13 + 17 G14);
# G15 adds 12 (5 K11 locks + 7 implementation mirrors) -> 54 programs.
# per-file single process, single timing, no warmup.
# Stages: esa emit, erlc compile, sa build-exe, exe run, BEAM run.
# Writes TSV to /media/vdb/erlsa/cross/results.tsv
set -u
REPO=/media/vdb/xiaomao-g53/erlsa
CROSS=$REPO/cross
ESA=$REPO/esa/target/release/esa
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
SLA_DIR=/content/lxxii-fix/sa_plugin_sla
export PATH="/tools/zig:$PATH"
export SA_PLUGIN_DEV=1

mkdir -p "$CROSS/gen" "$CROSS/exe" "$CROSS/native" "$CROSS/beam" "$CROSS/logs"

{
  echo "cross start: $(date '+%F %T %Z')"
  uptime
  free -m
  echo "esa: $(ls -l "$ESA")"
  echo "sa: $(ls -l "$SA")"
  echo "erlc: $(command -v erlc)"
  erl -version 2>&1
  echo "--- sources ---"
  for f in "$CROSS"/x_*.esa; do
    echo "$(basename "$f"): $(wc -l < "$f") lines, $(wc -c < "$f") bytes"
  done
} > "$CROSS/env-before.txt"

CASES="x_fib20
x_sum100k
x_nested
x_bubble
x_strcat
x_wordfreq
x_listrec_len
x_str_ops
x_map_value_type
x_mb_g3
x_pid_print
x_link_client
x_conv
x_num_bifs
x_tuple_bifs
x_list_bifs
x_str_tokens
x_guard_bifs
x_fmt_sw
x_fun_capture
x_try_of
x_spawn_link
x_maps_basic
x_maps_literal
x_maps_nested
x_recv_bind
x_recv_tuple
x_recv_multi
x_link_client_ret
x_unlink_client
x_monitor_client
x_rec_basic
x_rec_default
x_rec_update
x_rec_match
x_rec_age
x_rec_fn
x_case_expr
x_case_catchall_mid
x_pred_expr
x_maps_empty
x_maps_nested_ismap
x_atom_literal_print
x_map_intkeys
x_map_strtolist
x_rec_print
x_rec_update_nonvar
x_nth_literal
x_nth_param
x_str_tokens_idx
x_map_strkeys
x_map_strvals
x_pred_num
x_funlit_isfunc"

OUT="$CROSS/results.tsv"
printf 'name\temit_ms\temit_rc\terlc_ms\terlc_rc\tbuildexe_ms\tbuildexe_rc\texe_ms\texe_rc\tbeam_ms\tbeam_rc\n' > "$OUT"

for name in $CASES; do
  src="$CROSS/$name.esa"
  mod="$name"

  # native .erl copy (same module name)
  cp "$src" "$CROSS/native/$mod.erl"

  # 1. esa emit: .esa -> .sla, single process
  t0=$(date +%s%N)
  "$ESA" "$src" -o "$CROSS/gen/$name.sla" >"$CROSS/logs/$name.emit.log" 2>&1 < /dev/null
  emit_rc=$?
  t1=$(date +%s%N)
  emit_ms=$(( (t1 - t0) / 1000000 ))

  # 2. native erlc compile
  t0=$(date +%s%N)
  erlc -o "$CROSS/beam" "$CROSS/native/$mod.erl" >"$CROSS/logs/$name.erlc.log" 2>&1 < /dev/null
  erlc_rc=$?
  t1=$(date +%s%N)
  erlc_ms=$(( (t1 - t0) / 1000000 ))

  # 3. sa build-exe (only if emit ok)
  buildexe_ms=-1; buildexe_rc=skip
  if [ "$emit_rc" -eq 0 ]; then
    t0=$(date +%s%N)
    (cd "$SLA_DIR" && "$SA" build-exe "$CROSS/gen/$name.sla" -o "$CROSS/exe/$name" >"$CROSS/logs/$name.buildexe.log" 2>&1 < /dev/null)
    buildexe_rc=$?
    t1=$(date +%s%N)
    buildexe_ms=$(( (t1 - t0) / 1000000 ))
  fi

  # 4. exe run (only if build-exe ok)
  exe_ms=-1; exe_rc=skip
  if [ "$buildexe_rc" = "0" ]; then
    t0=$(date +%s%N)
    (cd "$SLA_DIR" && timeout 60 "$CROSS/exe/$name" >"$CROSS/logs/$name.exe.out" 2>&1 < /dev/null)
    exe_rc=$?
    t1=$(date +%s%N)
    exe_ms=$(( (t1 - t0) / 1000000 ))
  fi

  # 5. native BEAM run (only if erlc ok)
  beam_ms=-1; beam_rc=skip
  if [ "$erlc_rc" -eq 0 ]; then
    t0=$(date +%s%N)
    timeout 60 erl -noshell -pa "$CROSS/beam" -s "$mod" main -s init stop >"$CROSS/logs/$name.beam.out" 2>&1 < /dev/null
    beam_rc=$?
    t1=$(date +%s%N)
    beam_ms=$(( (t1 - t0) / 1000000 ))
  fi

  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$name" "$emit_ms" "$emit_rc" "$erlc_ms" "$erlc_rc" \
    "$buildexe_ms" "$buildexe_rc" "$exe_ms" "$exe_rc" "$beam_ms" "$beam_rc" >> "$OUT"
  echo "done $name emit=${emit_ms}ms/${emit_rc} erlc=${erlc_ms}ms/${erlc_rc} buildexe=${buildexe_ms}ms/${buildexe_rc} exe=${exe_ms}ms/${exe_rc} beam=${beam_ms}ms/${beam_rc}"
done

{
  echo "cross end: $(date '+%F %T %Z')"
  uptime
  free -m
} > "$CROSS/env-after.txt"
echo "CROSS DONE $(date '+%F %T %Z')"
