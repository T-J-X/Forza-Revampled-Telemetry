# One hold of the card: SDXL restyles two carbon layouts (five pictures, no upscale), then one Blender launch of 13 variants (look9.mjs).
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto || exit 1
P=C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto; Q=$P/ply4; CD=/c/Users/Terry/Documents/Dash_Tools/ComfyUI_windows_portable
curl -s -m 5 http://127.0.0.1:8188/system_stats > /dev/null || { echo "ComfyUI is not running: start it"; "$CD/python_embeded/python.exe" -s "$CD/ComfyUI/main.py" --windows-standalone-build --listen 127.0.0.1 --port 8188 > $P/comfy9.log 2>&1 & for i in $(seq 1 90); do sleep 2; curl -s -m 3 http://127.0.0.1:8188/system_stats > /dev/null && break; done; }
PR='flat scan of matte black layered carbon fibre composite, broad smooth overlapping layers in two dark grey tones, soft edges between the layers, very fine even fibre grain inside each layer, flat top-down, even diffuse light, monochrome material scan, highly detailed'
NG='wood, wood grain, slate, stone, marble, engraving, carved relief, embossed, bevelled, drop shadow, shadows, highlights, thin lines, streaks, scratches, outlines, cracks, torn edges, text, watermark, logo, frame, border, vignette, perspective, blurry, colour, brown, woven twill, glossy, liquid'
one() { node comfy.mjs $Q/$1/layout.png $Q/$1 cockpit "[{\"denoise\":$2,\"seed\":50031,\"cs\":$3,\"prompt\":\"$PR\",\"neg\":\"$NG\"}]" && mkdir -p $Q/$1${2#0.} && node ply2.mjs $Q/$1${2#0.} "$4" $Q/$1/sdxl_cockpit_d${2#0.}_s50031.png; }
one d2 0.35 0.5 "$(cat $Q/d2/variant.json)"
curl -s -m 10 -X POST http://127.0.0.1:8188/free -H 'Content-Type: application/json' -d '{"unload_models":true,"free_memory":true}' > /dev/null; node look9.mjs $P/t9 $Q; echo "EXIT $?"; ls $P/t9
