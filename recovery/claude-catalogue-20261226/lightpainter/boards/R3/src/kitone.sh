# kitone.sh <view> <states with +> ... : draws and compares, two at a time
cd "$REPO" && export PYTHONIOENCODING=utf-8; R=D:/FH6/dashes/lightpainter/boards/R3; O=$R/kit32
python $R/src/r3_kit.py . $O cockpit drift 2>&1; (python $R/src/r3_kit.py . $O cockpit pull 2>&1; python $R/src/r3_cmp.py $O cockpit pull) & (python $R/src/r3_cmp.py $O cockpit drift; python $R/src/r3_walls.py $O cockpit drift) & wait
cd $O && python - <<'PY'
from PIL import Image
def pair(src,box,z,name):
    im=Image.open(src).convert('RGB'); off=568
    a=im.crop(box).resize(((box[2]-box[0])*z,(box[3]-box[1])*z),Image.NEAREST); b=im.crop((box[0],box[1]+off,box[2],box[3]+off)).resize(a.size,Image.NEAREST)
    s=Image.new('RGB',(a.width,a.height*2+8),(80,80,80)); s.paste(a,(0,0)); s.paste(b,(0,a.height+8)); s.save(name)
pair('kit3_cockpit_drift.png',(180,340,700,460),3,'cmp_inner.png'); pair('kit3_cockpit_drift.png',(20,300,300,520),4,'cmp_bend.png'); pair('kit3_cockpit_pull.png',(660,160,1090,480),3,'cmp_new.png'); pair('kit3_cockpit_pull.png',(40,230,320,530),4,'cmp_left.png')
PY
