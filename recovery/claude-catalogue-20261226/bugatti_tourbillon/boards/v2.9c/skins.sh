cd "/c/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f"; S=/c/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad; L=$S/skins.log; : > $L; export CARGO_BUILD_JOBS=4
until grep -qE "exit assets|exit release [1-9]" $S/build7.log; do sleep 3; done; sleep 25
cargo build --release -p asset-forge >> $L 2>&1; b=$?; echo "exit release $b" >> $L; [ $b = 0 ] || { grep -A8 "^error" $L; exit 3; }
for k in black_titanium rose_gold forged_carbon burnt_titanium; do BUGATTI_SKIN=$k "$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --thread BugattiTourbillon --job "housing skin $k (TJX)" --lane local --priority merge --minutes 15 --wait-minutes 60 -- target/release/asset-forge.exe build --set bugatti_tourbillon >> $L 2>&1; echo "exit $k $?" >> $L; done
git checkout -- assets/ASSETS.md assets/assets.json assets/contact-sheet.html assets/forge.lock.json; grep "^exit" $L; git status --short | head
