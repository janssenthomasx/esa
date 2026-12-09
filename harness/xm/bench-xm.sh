#!/bin/bash
# esa compile/run bench — muse #26428 (same calibre as psa bench).
# Compile side: per-file single process .esa -> .sla emit, one timing, no warmup.
# Run side: build-exe once, then time each exe run. Native: erlc + BEAM run.
# Compile and run are listed separately, never merged.
# Writes TSV to /media/vdb/erlsa/bench/results.tsv
set -u
REPO=/media/vdb/xiaomao-g53/erlsa
BENCH=$REPO/bench
TRIAL=/media/vdb/beacon-erlang-trial
ESA=$REPO/esa/target/release/esa
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
SLA_DIR=/content/lxxii-fix/sa_plugin_sla
export PATH="/tools/zig:$PATH"
export SA_PLUGIN_DEV=1

mkdir -p "$BENCH/gen" "$BENCH/exe" "$BENCH/native" "$BENCH/beam" "$BENCH/logs"
{
  echo "bench start: $(date '+%F %T %Z')"
  uptime
  free -m
  echo "esa: $(ls -l "$ESA")"
  echo "sa: $(ls -l "$SA")"
  echo "erlc: $(command -v erlc)"
  erl -version 2>&1
} > "$BENCH/env-before.txt"

# name|src — order = esa-runner cases.rs (48 cases: 45 .esa + 3 trial .erl)
CASES="a_temp|$TRIAL/a_temp.erl
b_actor|$TRIAL/b_actor.erl
c_bits|$TRIAL/c_bits.erl
actor_msg|$REPO/exam/actor_msg/actor_msg.esa
actor_two|$REPO/exam/actor_two/actor_two.esa
binary2|$REPO/exam/binary2/binary2.esa
error_map|$REPO/exam/error_map/error_map.esa
exc_mixed|$REPO/exam/exc_mixed/exc_mixed.esa
guard|$REPO/exam/guard/guard_case.esa
list_ops|$REPO/exam/list_ops/list_ops.esa
list_bif|$REPO/exam/list_bif/list_bif.esa
match_depth|$REPO/exam/match_depth/match_depth.esa
str_bif|$REPO/exam/str_bif/str_bif.esa
try2|$REPO/exam/try2/try2.esa
tag_nested|$REPO/exam/tag_nested/tag_nested.esa
tag_two|$REPO/exam/tag_two/tag_two.esa
clauses_guard|$REPO/exam/clauses_guard/clauses_guard.esa
case_deep|$REPO/exam/case_deep/case_deep.esa
fun_lists|$REPO/exam/fun_lists/fun_lists.esa
fun_capture|$REPO/exam/fun_capture/fun_capture.esa
comp_basic|$REPO/exam/comp_basic/comp_basic.esa
comp_sum|$REPO/exam/comp_sum/comp_sum.esa
sel_multi|$REPO/exam/sel_multi/sel_multi.esa
sel_guard|$REPO/exam/sel_guard/sel_guard.esa
sel_skip|$REPO/exam/sel_skip/sel_skip.esa
sel_after|$REPO/exam/sel_after/sel_after.esa
sel_after_inf|$REPO/exam/sel_after_inf/sel_after_inf.esa
trap_exit|$REPO/exam/trap_exit/trap_exit.esa
mon_down|$REPO/exam/mon_down/mon_down.esa
unlink_demo|$REPO/exam/unlink_demo/unlink_demo.esa
after_wait_hit|$REPO/exam/after_wait_hit/after_wait_hit.esa
after_wait_timeout|$REPO/exam/after_wait_timeout/after_wait_timeout.esa
after_inf_wait|$REPO/exam/after_inf_wait/after_inf_wait.esa
after_inf_end|$REPO/exam/after_inf_end/after_inf_end.esa
fan_sum|$REPO/exam/fan_sum/fan_sum.esa
main_after_wait|$REPO/exam/main_after_wait/main_after_wait.esa
main_after_inf|$REPO/exam/main_after_inf/main_after_inf.esa
client_recv|$REPO/exam/client_recv/client_recv.esa
client_two|$REPO/exam/client_two/client_two.esa
kill_boom|$REPO/exam/kill_boom/kill_boom.esa
trap_boom|$REPO/exam/trap_boom/trap_boom.esa
link_normal|$REPO/exam/link_normal/link_normal.esa
tuple_param|$REPO/exam/tuple_param/tuple_param.esa
list_param_head|$REPO/exam/list_param_head/list_param_head.esa
list_param_sum|$REPO/exam/list_param_sum/list_param_sum.esa
tag_chain|$REPO/exam/tag_chain/tag_chain.esa
dual_float|$REPO/exam/dual_float/dual_float.esa
dual_guard_order|$REPO/exam/dual_guard_order/dual_guard_order.esa"

OUT="$BENCH/results.tsv"
printf 'name\temit_ms\temit_rc\terlc_ms\terlc_rc\tbuildexe_ms\tbuildexe_rc\texe_ms\texe_rc\tbeam_ms\tbeam_rc\n' > "$OUT"

echo "$CASES" | while IFS='|' read -r name src; do
  [ -z "$name" ] && continue
  mod=$(sed -n 's/^-module(\([A-Za-z0-9_]*\)).*/\1/p' "$src" | head -1)
  if [ -z "$mod" ]; then mod="$name"; fi
  # native .erl copy (same module name, temp file)
  cp "$src" "$BENCH/native/$mod.erl"

  # 1. esa emit: .esa/.erl -> .sla, single process
  t0=$(date +%s%N)
  "$ESA" "$src" -o "$BENCH/gen/$name.sla" >"$BENCH/logs/$name.emit.log" 2>&1 < /dev/null
  emit_rc=$?
  t1=$(date +%s%N)
  emit_ms=$(( (t1 - t0) / 1000000 ))

  # 2. native erlc compile
  t0=$(date +%s%N)
  erlc -o "$BENCH/beam" "$BENCH/native/$mod.erl" >"$BENCH/logs/$name.erlc.log" 2>&1 < /dev/null
  erlc_rc=$?
  t1=$(date +%s%N)
  erlc_ms=$(( (t1 - t0) / 1000000 ))

  # 3. sa build-exe (appendix timing; only if emit ok)
  buildexe_ms=-1; buildexe_rc=skip
  if [ "$emit_rc" -eq 0 ]; then
    t0=$(date +%s%N)
    (cd "$SLA_DIR" && "$SA" build-exe "$BENCH/gen/$name.sla" -o "$BENCH/exe/$name" >"$BENCH/logs/$name.buildexe.log" 2>&1 < /dev/null)
    buildexe_rc=$?
    t1=$(date +%s%N)
    buildexe_ms=$(( (t1 - t0) / 1000000 ))
  fi

  # 4. exe run (only if build-exe ok)
  exe_ms=-1; exe_rc=skip
  if [ "$buildexe_rc" = "0" ]; then
    t0=$(date +%s%N)
    (cd "$SLA_DIR" && timeout 30 "$BENCH/exe/$name" >"$BENCH/logs/$name.exe.out" 2>&1 < /dev/null)
    exe_rc=$?
    t1=$(date +%s%N)
    exe_ms=$(( (t1 - t0) / 1000000 ))
  fi

  # 5. native BEAM run (only if erlc ok)
  beam_ms=-1; beam_rc=skip
  if [ "$erlc_rc" -eq 0 ]; then
    t0=$(date +%s%N)
    timeout 30 erl -noshell -pa "$BENCH/beam" -s "$mod" main -s init stop >"$BENCH/logs/$name.beam.out" 2>&1 < /dev/null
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
  echo "bench end: $(date '+%F %T %Z')"
  uptime
  free -m
} > "$BENCH/env-after.txt"
echo "BENCH DONE $(date '+%F %T %Z')"
