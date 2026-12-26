# numpy preview of the sheet, and crops for the eye: prev.sh <name>
C="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad/r31"; S="D:/FH6/dashes/isochromatic_load_path/boards/src/r31"
export FH6_REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-isochromatic-load-path-43781f" ISO_CACHE="$C" ISO_LAYOUT=full PYTHONPATH="$S/sheet3d"
cd "$C" && touch car.npz && python "$S/sheet3d/pre.py" car.npz "$1" "$S" && python - "$1" <<'P'
import sys
from PIL import Image
im=Image.open(sys.argv[1]+".png"); f=lambda x0,y0,x1,y1: im.crop((int((x0+720)*2),int((y0+320)*2),int((x1+720)*2),int((y1+320)*2)))
a=Image.new("RGB",(1580,1300),(40,42,46))
for b,at in (((-548,-272,-418,-142),(10,10)),((-232,-172,-102,-42),(530,10)),((-430,-112,-300,18),(1050,10)),((180,80,310,232),(10,540)),((250,-50,380,102),(530,540)),((-330,-50,-200,102),(1050,540))):
    c=f(*b); a.paste(c.resize((c.width*2,c.height*2),Image.NEAREST),at)
a.save(sys.argv[1]+"_zoom.png")
P
