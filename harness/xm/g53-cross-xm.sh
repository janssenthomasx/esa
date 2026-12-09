#!/bin/bash
# G53 cross sample: 9 programs, same format as G52 cross log.
# Log writes go straight to the file (>>), never through tee (muse #41164).
set -u
REPO=/media/vdb/xiaomao-g53/erlsa
CROSS=$REPO/cross
ESA=$REPO/esa/target/release/esa
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
SLA_DIR=/content/lxxii-fix/sa_plugin_sla
SCRATCH=/media/vdb/xiaomao-g53/logs
export HOME=/media/vdb/xiaomao-g53/home
export SA_PLUGIN_DEV=1
export PATH=/tools/zig:$PATH
LOG=/media/vdb/xiaomao-g53/logs/g53-cross-xm-final.log
: > "$LOG"
echo "== G53 cross sample start $(date '+%F %T %Z') ==" >> "$LOG"
echo "plugin: $(stat -c '%s %y' /media/vdb/xiaomao-g53/home/.local/share/sa_plugins/installed/sla/current/libsla.so) sha=$(sha256sum /media/vdb/xiaomao-g53/home/.local/share/sa_plugins/installed/sla/current/libsla.so | cut -d' ' -f1)" >> "$LOG"
mkdir -p "$CROSS/gen" "$CROSS/exe" "$CROSS/native" "$CROSS/beam"
fmt_out() {
  if [ ! -s "$1" ]; then echo "[]"; return; fi
  echo "[$(paste -sd'|' "$1")|]"
}
for name in x_nth_literal x_nth_param x_str_tokens_idx x_fib20 x_sum100k x_nested x_bubble x_strcat x_wordfreq; do
  echo "### $name" >> "$LOG"
  cp "$CROSS/$name.esa" "$CROSS/native/$name.erl"
  "$ESA" "$CROSS/$name.esa" -o "$CROSS/gen/$name.sla" > "$SCRATCH/cross-$name.emit.out" 2> "$SCRATCH/cross-$name.emit.err"
  emit_rc=$?
  emit_err=$(cat "$SCRATCH/cross-$name.emit.err" "$SCRATCH/cross-$name.emit.out" | tr '\n' ' ' | sed 's/  */ /g')
  echo "EMIT rc=$emit_rc err=[$emit_err]" >> "$LOG"
  erlc -o "$CROSS/beam" "$CROSS/native/$name.erl" > "$SCRATCH/cross-$name.erlc.log" 2>&1
  echo "ERLC rc=$?" >> "$LOG"
  be_err=""
  if [ "$emit_rc" -eq 0 ]; then
    (cd "$SLA_DIR" && "$SA" build-exe "$CROSS/gen/$name.sla" -o "$CROSS/exe/$name" > "$SCRATCH/cross-$name.be.log" 2>&1)
    be_rc=$?
    be_err=$(cat "$SCRATCH/cross-$name.be.log" | tr '\n' ' ' | sed 's/  */ /g')
  else
    be_rc=skip
  fi
  echo "BUILD-EXE rc=$be_rc err=[$be_err]" >> "$LOG"
  if [ "$be_rc" = "0" ]; then
    (cd "$SLA_DIR" && timeout 60 "$CROSS/exe/$name" > "$SCRATCH/cross-$name.exe.out" 2> "$SCRATCH/cross-$name.exe.err")
    echo "EXE rc=$? out=$(fmt_out "$SCRATCH/cross-$name.exe.out")" >> "$LOG"
  else
    echo "EXE rc=skip out=[]" >> "$LOG"
  fi
  timeout 60 erl -noshell -pa "$CROSS/beam" -s "$name" main -s init stop > "$SCRATCH/cross-$name.beam.out" 2> "$SCRATCH/cross-$name.beam.err"
  echo "BEAM rc=$? out=$(fmt_out "$SCRATCH/cross-$name.beam.out")" >> "$LOG"
  if [ "$be_rc" = "0" ] && cmp -s "$SCRATCH/cross-$name.exe.out" "$SCRATCH/cross-$name.beam.out"; then
    echo "STDOUT byte-identical" >> "$LOG"
  else
    echo "STDOUT DIFFERS" >> "$LOG"
  fi
done
echo "== G53 cross sample done $(date '+%F %T %Z') ==" >> "$LOG"
