cd "C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim"
free() { powershell.exe -NoProfile -Command "[int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1KB)" | tr -d '\r'; }
for i in $(seq 1 8); do f=$(free); [ "$f" -ge 1800 ] && break; sleep 10; done; echo "free MB $f"; [ "$f" -ge 1800 ] || exit 9
export OUT_DIR="$PWD/out"; LLD=$(find "$(rustc --print sysroot)" -name "rust-lld.exe" | head -1)
rustc @args_view.txt -L dependency=libs2 -A linker_messages -C debuginfo=0 -C opt-level=1 -C linker="$LLD" -C linker-flavor=lld-link --crate-type bin --crate-name harness -o harness_proto.exe harness_proto.rs; echo "proto viewer: $?"
