#!/bin/sh
CH="/c/Program Files/Google/Chrome/Application/chrome.exe"
for n in "$@"; do
  "$CH" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size=3840,2160 --allow-file-access-from-files --default-background-color=000000ff --virtual-time-budget=4000 --screenshot="$(cygpath -w "$PWD/frames/$n.png")" "file:///$(cygpath -m "$PWD/html/$n.html")" >/dev/null 2>&1
done
