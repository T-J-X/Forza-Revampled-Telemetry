# Builds fh6-core and fh6-kit from my worktree for the viewer: two plain rustc runs, no cargo.
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim"
W=C:/Users/Terry/Documents/fh6-worktrees/carplay_island; L="$PWD/libs"; mkdir -p libs2
free() { powershell.exe -NoProfile -Command "[int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1KB)" | tr -d '\r'; }
wait_free() { for i in $(seq 1 90); do f=$(free); [ "$f" -ge "$1" ] && break; sleep 15; done; echo "free MB $f after $i checks"; [ "$f" -ge "$1" ]; }
export CARGO_PKG_VERSION=2.0.0 CARGO_PKG_NAME=fh6-kit CARGO_MANIFEST_DIR="$W/crates/fh6-kit"
C="--edition 2021 --crate-type rlib --error-format=short -A warnings -C opt-level=2 -C debuginfo=0 -C codegen-units=4 -C metadata=view -C extra-filename=-view -L dependency=$L -L dependency=$PWD/libs2 --out-dir libs2"
wait_free 2500 || exit 9
date +%H:%M:%S
rustc $C --crate-name fh6_core $W/crates/fh6-core/src/lib.rs --extern serde=$L/libserde-9a8740bd64a02a85.rlib --extern serde_json=$L/libserde_json-f4156f44ec28888e.rlib --extern thiserror=$L/libthiserror-6b9db5bc5d20a6cc.rlib --extern arc_swap=$L/libarc_swap-29bd66dc2f9f2d37.rlib --extern tracing=$L/libtracing-aff8f5b112793ab3.rlib || exit 1
echo "core ok $(date +%H:%M:%S)"
for PNG in 6eef1fd8c3c6d05b 1f1766bcabbb8f52; do
rustc $C --crate-name fh6_kit $W/crates/fh6-kit/src/lib.rs --extern fh6_core=libs2/libfh6_core-view.rlib --extern wgpu=$L/libwgpu-3f558db7202c0ffa.rlib --extern bytemuck=$L/libbytemuck-3c3681737523f0bf.rlib --extern thiserror=$L/libthiserror-6b9db5bc5d20a6cc.rlib --extern tracing=$L/libtracing-aff8f5b112793ab3.rlib --extern serde=$L/libserde-9a8740bd64a02a85.rlib --extern serde_json=$L/libserde_json-f4156f44ec28888e.rlib --extern png=$L/libpng-$PNG.rlib --extern ttf_parser=$L/libttf_parser-db3372b511de4a78.rlib --extern fdsm=$L/libfdsm-606af306240bfe7d.rlib --extern rustybuzz=$L/librustybuzz-56f04ecdb74e1fb4.rlib --extern resvg=$L/libresvg-6e4054f77cdf53e4.rlib --extern gltf=$L/libgltf-8e303157b0eb7a29.rlib --extern ktx2=$L/libktx2-377404c04abbe8da.rlib --extern ruzstd=$L/libruzstd-b4eda6f069efb7eb.rlib --extern image=$L/libimage-998ddff11945e2fd.rlib && break
echo "png $PNG did not fit"; done
ls -la libs2; echo "kit done $(date +%H:%M:%S)"
sed -e "s#libs/libfh6_kit-7e41414fdb69ecba.rlib#libs2/libfh6_kit-view.rlib#" -e "s#libs/libfh6_core-b0b5d7d2946cb861.rlib#libs2/libfh6_core-view.rlib#" args_rel.txt > args_view.txt; grep -c libs2 args_view.txt
sed -i "s#@args_rel.txt#@args_view.txt -L dependency=libs2#" link.sh; grep -n "rustc @" link.sh | cut -c1-90
