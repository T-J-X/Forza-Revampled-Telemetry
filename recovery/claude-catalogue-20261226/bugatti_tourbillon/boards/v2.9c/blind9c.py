import subprocess,os,shutil,glob
from PIL import Image
W="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/"; B="D:/FH6/dashes/bugatti_tourbillon/boards/v2.9c/"; O="D:/FH6/dashes/bugatti_tourbillon/review/v2.9c/svg/"; P=W+"mockups/blind/2919/"
os.makedirs(O,exist_ok=True); os.makedirs(P,exist_ok=True)
for q in glob.glob(W+'mockups/blind/2917/R[1-4]*'): shutil.copy(q,P)
subprocess.run(["node",B+"gen_blind.mjs",O,W+"assets/fonts",W+"assets/clusters/bugatti_tourbillon/plate_cockpit_k1.png"],check=True)
for i in range(1,9):
    g=f"{O}g{i:02d}"; subprocess.run(["C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe","--headless=new","--disable-gpu","--hide-scrollbars","--window-size=3840,2160",f"--screenshot={g}.png",f"file:///{g}.svg"],capture_output=True,timeout=120)
    im=Image.open(g+".png").convert("RGB"); im.paste((46,47,49),(1526,1767,1616,1789)); im.paste((0,0,0),(1868,1916,1972,1933))
    if i==7: im.crop((1200,1515,2640,2075)).save(P+"A.png")
    im.resize((1430,804),Image.LANCZOS).save(f"{P}glance_{i:02d}.png")
print("packet ok")
