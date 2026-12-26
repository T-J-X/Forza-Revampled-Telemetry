# The prototype's own unit tests: proto_test.sh [filters]
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim"; sed 's#check_shim/snap/mod.rs#check_shim/proto/mod.rs#' harness_test.rs > harness_test_proto.rs
export OUT_DIR="$PWD/out" CARGO_MANIFEST_DIR="C:/Users/Terry/Documents/fh6-worktrees/carplay_island/crates/fh6-clusters"; LLD=$(find "$(rustc --print sysroot)" -name "rust-lld.exe" | head -1)
rustc @args_view.txt -L dependency=libs2 --test -A linker_messages -C debuginfo=0 -C opt-level=1 -C linker="$LLD" -C linker-flavor=lld-link --crate-name harness_test_proto -o harness_test_proto.exe harness_test_proto.rs; echo "compiled: $?"
cd C:/Users/Terry/Documents/fh6-worktrees/carplay_island/crates/fh6-clusters
"C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim/harness_test_proto.exe" "$@" 2>&1 | tail -80
