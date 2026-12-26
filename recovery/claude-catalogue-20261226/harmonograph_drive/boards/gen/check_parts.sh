#!/bin/bash
# the recipe's geometry without cargo: format, unit tests, and a mesh dump for the previews and look tests. usage: check_parts.sh <worktree> <harness folder> <out folder>
W="$1"; S="$2"; O="$3"; F="$W/tools/asset-forge/src/recipes/harmonograph_drive/parts.rs"; rustfmt --edition 2021 --config-path "$W" "$F"; cd "$S" || exit 1
(rustc --edition 2021 -C opt-level=1 --test h.rs -o t.exe 2>&1 | grep -A9 "^error" | head -30; ./t.exe 2>&1 | grep -v " ok$" | tail -n 14) & (rustc --edition 2021 -C opt-level=1 h.rs -o m.exe 2>/dev/null; ./m.exe "$(cygpath -m "$S")") & wait
for n in full compact weight; do cp "$n.json" "$O/mesh_$n.json"; done; ls -la "$O"/mesh_*.json | cut -c25-
