#!/usr/bin/env bash
set -euo pipefail
hi="$1"
record="$2"
binary="$3"
logname="$4"
mkdir -p "$hi/editable"
cd "$hi"
for phase in pack verify; do
 log="$hi/editable/$logname-$phase.log"
 test ! -e "$log"
 if ! "$binary" -b --factory-startup --disable-autoexec --python-exit-code 21 -P "$hi/studio.py" -- "$hi" "$hi/editable" Carbon "$record" "$phase" > "$log" 2>&1; then
  tail -14 "$log"
  exit 21
 fi
 tail -5 "$log"
done
test -s "$hi/editable/DriftGlass-Carbon.json"
