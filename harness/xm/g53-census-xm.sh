#!/bin/bash
# G52 census: per probe — native golden, esa emit, sa sla test, build-exe, exe run.
# Adapted from g51-run.sh (G51 census 142 probes); G52 adds 41 probes (31 passed + 10 fix), 142 -> 183.
# Change vs G50: log writes go straight to the file (>>), never through
# tee — muse #41164: output lands on disk first, then pipes, so a dead
# SSH pipe cannot SIGPIPE the log away (G50 §4). Log format is identical
# to G50's. Usage: bash g52-run.sh [log-path]
cd /media/vdb/xiaomao-g53/census || exit 1
ESA=/media/vdb/xiaomao-g53/erlsa/esa/target/release/esa
SA=/media/vdb/r3base-008e66ff/zig-out/bin/sa
SLA_DIR=/content/lxxii-fix/sa_plugin_sla
export HOME=/media/vdb/xiaomao-g53/home
export SA_PLUGIN_DEV=1
export PATH=/tools/zig:$PATH
LOG="${1:-/media/vdb/xiaomao-g53/logs/g53-census.log}"
: > "$LOG"
echo "== census start $(date "+%F %T %Z") ==" >> "$LOG"
echo "plugin: $(stat -c "%s %y" /media/vdb/xiaomao-g53/home/.local/share/sa_plugins/installed/sla/current/libsla.so) sha=$(sha256sum /media/vdb/xiaomao-g53/home/.local/share/sa_plugins/installed/sla/current/libsla.so | cut -d" " -f1)" >> "$LOG"
for f in q_*.esa; do
  b="${f%.esa}"
  echo "### $b" >> "$LOG"
  cp "$f" "$b.erl"
  if erlc -o . "$b.erl" >"$b.erlc.err" 2>&1; then
    timeout 20 erl -noshell -pa . -s "$b" main -s init stop < /dev/null > "$b.beam.out" 2>"$b.beam.err"
    echo "BEAM rc=$? out=[$(head -c 300 "$b.beam.out" | tr "\n" "|")] err=[$(head -c 200 "$b.beam.err" | tr "\n" "|")]" >> "$LOG"
  else
    echo "BEAM erlc FAIL: $(head -c 300 "$b.erlc.err" | tr "\n" "|")" >> "$LOG"
  fi
  S=$(date +%s%N)
  timeout 120 "$ESA" "$f" -o "$b.sla" > "$b.emit.out" 2>"$b.emit.err"
  ERC=$?
  EMS=$(( ($(date +%s%N) - S) / 1000000 ))
  echo "EMIT rc=$ERC ${EMS}ms err=[$(tail -2 "$b.emit.err" | tr "\n" "|")]" >> "$LOG"
  if [ $ERC -eq 0 ]; then
    (cd "$SLA_DIR" && timeout 120 "$SA" sla test "/media/vdb/xiaomao-g53/census/$b.sla" > "/media/vdb/xiaomao-g53/census/$b.test.out" 2>"/media/vdb/xiaomao-g53/census/$b.test.err")
    echo "SLA-TEST rc=$? out=[$(tail -2 "$b.test.out" | tr "\n" "|")]" >> "$LOG"
    S=$(date +%s%N)
    (cd "$SLA_DIR" && timeout 180 "$SA" build-exe "/media/vdb/xiaomao-g53/census/$b.sla" -o "/media/vdb/xiaomao-g53/census/$b.exe" > "/media/vdb/xiaomao-g53/census/$b.build.out" 2>"/media/vdb/xiaomao-g53/census/$b.build.err")
    BRC=$?
    BMS=$(( ($(date +%s%N) - S) / 1000000 ))
    echo "BUILD-EXE rc=$BRC ${BMS}ms err=[$(tail -2 "/media/vdb/xiaomao-g53/census/$b.build.err" | tr "\n" "|")]" >> "$LOG"
    if [ $BRC -eq 0 ]; then
      timeout 30 "/media/vdb/xiaomao-g53/census/$b.exe" < /dev/null > "$b.exe.out" 2>"$b.exe.err"
      echo "EXE rc=$? out=[$(head -c 300 "$b.exe.out" | tr "\n" "|")] err=[$(head -c 200 "$b.exe.err" | tr "\n" "|")]" >> "$LOG"
    fi
  fi
done
echo "== census end $(date "+%F %T %Z") ==" >> "$LOG"
