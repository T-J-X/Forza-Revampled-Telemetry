# Blur-gate legibility of the compact layout at the smallest car's size (0.438x). Zones hold a margin of each readout's own background.
import subprocess,os,sys,re
VR=os.path.expanduser("~/Documents/Dash_Tools/bin/visual-review.exe");D="D:/FH6/dashes/koenigsegg_gyro/boards/v5c/check"
k=526/1200;cx,cy=1657+263,962+118.5
Z={"gear":(-108,-256,216,192,7),"rpm":(-140,-32,280,64,4.5),"speed":(-139,96,278,102,4.5),"mph":(-90,196,180,56,2.5),"power":(-535,108,250,84,2.5),"boost":(285,108,250,84,2.5)}
args=[];
for n,(x,y,w,h,m) in Z.items(): args+=["--zone",f"{n}:{cx+x*k:.0f},{cy+y*k:.0f},{w*k:.0f},{h*k:.0f}:{m}"]
for s in sorted(f[6:-4] for f in os.listdir(D) if f.startswith("gtr4k_") and f.endswith(".png") and "glance" not in f and "squint" not in f):
    o=subprocess.run([VR,"glance",f"{D}/gtr4k_{s}.png",*args,"--out",D],capture_output=True,text=True).stdout
    print(f"{s:18}"," ".join(f"{a} {b}{'' if c=='yes' else ' NO'}" for a,b,c in re.findall(r"zone (\w+) at .*?contrast ([\d.]+):1.*?: (yes|no)",o)))
