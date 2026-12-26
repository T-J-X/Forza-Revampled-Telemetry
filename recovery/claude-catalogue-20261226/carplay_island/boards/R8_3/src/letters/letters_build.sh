cd "C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim"
free() { powershell.exe -NoProfile -Command "[int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1KB)" | tr -d '\r'; }
for i in $(seq 1 8); do f=$(free); [ "$f" -ge 1800 ] && break; sleep 10; done; echo "free MB $f"; [ "$f" -ge 1800 ] || exit 9
export OUT_DIR="$PWD/out"; LLD=$(find "$(rustc --print sysroot)" -name "rust-lld.exe" | head -1)
for v in letters proto; do
rustc @args_277.txt -L dependency=libs277 -A linker_messages -A warnings -C debuginfo=0 -C opt-level=1 -C linker="$LLD" -C linker-flavor=lld-link --crate-type bin --crate-name harness -o harness_${v}_277.exe harness_$v.rs 2>&1 | tail -20; echo "$v viewer: ${PIPESTATUS[0]}"; done; date -u +%H:%M:%S
