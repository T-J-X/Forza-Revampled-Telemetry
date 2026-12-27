#!/usr/bin/env bash
# the skin on the CPU (meshing, no render): run_skin.sh <args.json>
B="$USERPROFILE/Documents/Dash_Tools/blender-5.3.0-windows-x64"; export BL_ROOT="$(cygpath -w "$B")"; cd "$(dirname "$0")"
job="skin_job_${1%.json}.py"; cat grow.py body.py mesh.py > "$job"
time "$B/5.3/python/bin/python.exe" "$job" "$1"
