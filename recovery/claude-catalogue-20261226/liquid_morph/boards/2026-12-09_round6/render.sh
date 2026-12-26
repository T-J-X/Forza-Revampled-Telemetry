D=D:/FH6/dashes/liquid_morph/boards/2026-12-09_round6
for s in "$@"; do
"C:/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --disable-gpu --hide-scrollbars --window-size=3840,2160 --force-device-scale-factor=1 --allow-file-access-from-files --virtual-time-budget=60000 --user-data-dir=C:/Users/Terry/AppData/Local/Temp/lm6-chrome --screenshot=$D/lm6_${s}_4k.png "file:///$D/liquid_morph_v6.html?s=$s${Q}" >/dev/null 2>&1
done
