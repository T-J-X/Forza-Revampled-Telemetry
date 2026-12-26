D=D:/FH6/dashes/liquid_morph/boards/2026-12-09_round5
for s in "$@"; do
"C:/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --disable-gpu --hide-scrollbars --window-size=3840,2160 --force-device-scale-factor=1 --allow-file-access-from-files --virtual-time-budget=60000 --user-data-dir=C:/Users/Terry/AppData/Local/Temp/lm5-chrome --screenshot=$D/lm5_${s}_4k.png "file:///$D/liquid_morph_v5.html?s=$s" >/dev/null 2>&1
done
