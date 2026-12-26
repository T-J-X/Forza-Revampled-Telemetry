"""Board R8.3 from the prototype: python r83.py draw|red|cut <plates folder da_x>
draw: every state at 2x (check_shim/r83/2x); red: build-up, shift and limiter in Porsche's colours (check_shim/r83/2x_red);
cut: logo in, cut to the board's frame (2880x1120, compact 2400x1080) -> boards/R8_3/png, and 1x crops -> check_shim/r83/1x"""
import sys,os,subprocess,cv2,numpy as np
os.chdir('C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim'); P=sys.argv[2]; n=P[3:]; B='D:/FH6/dashes/carplay_island/boards/R8_3/png/'
# board name -> what the viewer is asked for, the file it writes
S={'A_idle':('01_idle',0),'B_cruise':('race_02_mid',0),'C_build':('seq=24-26','seq8700/frame_24.png'),'C_last':(None,'seq8700/frame_26.png'),'D_shift':('h1_shift',0),'E_limiter_lit':('held=50-53','held8700/frame_50.png'),'E_limiter_dark':(None,'held8700/frame_53.png'),
   'F_braking':('race_04_drift',0),'G_gear10':('g10_h2_limiter',0),
   'compact_B_cruise':('compact_race_02_mid',0),'compact_C_build':('compact_seq=24-26','compact_seq8700/frame_24.png'),'compact_C_last':(None,'compact_seq8700/frame_26.png'),'compact_D_shift':('compact_h1_shift',0),'compact_E_limiter_lit':('compact_held=50-53','compact_held8700/frame_50.png'),
   'compact_E_limiter_dark':(None,'compact_held8700/frame_53.png'),'compact_F_braking':('compact_race_04_drift',0),'compact_G_gear10':('compact_g10_h2_limiter',0)}
R={'H_porsche_build':('seq=26-26','seq8700/frame_26.png'),'H_porsche_shift':('h1_shift',0),'H_porsche_limiter':('held=50-50','held8700/frame_50.png'),'H_porsche_cruise':('race_02_mid',0),'H_porsche_braking':('race_04_drift',0)}
file=lambda s: s[1] or f'{n}{s[0]}.png'
only=sys.argv[3] if len(sys.argv)>3 else ''
def draw(what,out,**env):
    what={k:s for k,s in what.items() if only in k}
    os.makedirs(out,exist_ok=True); print(subprocess.run(['./harness_proto.exe',P,out]+[f'{n}:{s}' for s,_ in what.values() if s],env={**os.environ,'ZOOM':'2',**env},capture_output=True,text=True).stdout[-700:])
if sys.argv[1]=='draw': draw(S,'r83/2x')
elif sys.argv[1]=='red': draw(R,'r83/2x_red',BRAND='PORSCHE')
else:
    os.makedirs('r83/1x',exist_ok=True); os.makedirs(B,exist_ok=True)
    for src,what in (('r83/2x/',S),('r83/2x_red/',R)):
        for k,s in what.items():
            if only not in k: continue
            f=src+file(s); c='compact' in k; t=f'r83/1x/p_{k}.png'
            if not os.path.exists(f): print('missing',f); continue
            subprocess.run([sys.executable,'../pearl.py',f,t]+(['compact'] if c else []),check=True,capture_output=True)
            a=cv2.imread(t); cv2.imwrite(f'r83/1x/{k}.png',cv2.resize(a,None,fx=.5,fy=.5,interpolation=cv2.INTER_AREA)); os.remove(t)
            x0,y0,x1,y1=(168,98,1368,638) if c else (48,48,1488,608); cv2.imwrite(f'{B}R8_3_{k}.png',a[2*y0:2*y1,2*x0:2*x1]); out=a.copy(); out[2*y0:2*y1,2*x0:2*x1]=0; print(k,'outside the frame, brightest:',int(out.max()))
