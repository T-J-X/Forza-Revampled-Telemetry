"""Puts the boards on a 3840 x 2160 frame and runs the tokens' glance gate on the named zones."""
import sys, os, subprocess
from PIL import Image
D = r'D:\FH6\dashes\carplay_island\boards\R8\draft'; VR = os.path.expandvars(r'%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe')
import math
def lab(cx, cy, w, cap, need, m=12): return (round(cx - w/2 - m), round(cy - cap/2 - m), round(w + 2*m), round(cap + 2*m), need)
def num(c, frac, w, cap, need=2.5): t = math.radians(139.5 + 261*frac); return lab(c + 161*math.cos(t), -30 + 161*math.sin(t), w, cap, need)
Z = {'gear': lab(472, -30, 142, 160, 7, 6), 'speed': lab(-472, -34, 170, 80, 4.5, 6), 'rev 6': num(472, 6/8, 15, 23), 'rev 7': num(472, 7/8, 14, 23), 'rev 8': num(472, 1, 16, 23), 'rev 2': num(472, 2/8, 15, 23), 'mph 160': num(-472, 160/220, 33, 18.5), 'mph 200': num(-472, 200/220, 36, 18.5), 'mph 60': num(-472, 60/220, 24, 18.5),
     'TRIP': lab(-533, 138, 62, 22, 2.5, 8), 'RPM': lab(421, 138, 62, 22, 2.5, 8), 'rpm value': lab(502, 138, 80, 22, 4.5, 8), 'MPH': lab(-472, 32, 66, 22, 2.5, 10), 'tyre': lab(-138, -143, 60, 27, 4.5, 8), 'tyre C': lab(-138, -108, 20, 22, 2.5, 8), 'G value': lab(-20, 140, 56, 24, 4.5, 8), 'G': lab(29, 140, 20, 24, 2.5, 8), 'logo': lab(0, 222, 220, 16, 2.5, 8)}
for k in sys.argv[1:]:
    f = Image.new('RGB', (3840, 2160)); f.paste(Image.open(os.path.join(D, f'R8_{k}.png')).convert('RGB').resize((1440, 560), Image.LANCZOS), (1200, 1515)); p = os.path.join(D, f'frame_{k}.png'); f.save(p)
    a = [VR, 'glance', p, '--anchor', 'cockpit', '--out', os.path.join(D, 'gate_' + k)]
    for n, (x, y, w, h, m) in Z.items(): a += ['--zone', f'{n}:{x},{y},{w},{h}:{m}']
    r = subprocess.run(a, capture_output=True, text=True); import re; print('==', k, ' | '.join(f"{m[0]} {m[1]}{'' if m[2]=='yes' else ' NO'}" for m in re.findall(r'zone (.+?) at .*?contrast ([\d.]+):1, needs [\d.]+:1: (yes|no)', r.stdout)) or r.stderr[-400:])
