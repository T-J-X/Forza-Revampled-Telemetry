"""The R8 proposal sheet: Apple's real display, board R8, the render R8 replaces; dials at one size; the four rev states."""
import os
from PIL import Image, ImageDraw, ImageFont
H = os.path.dirname(os.path.abspath(__file__)); D = os.path.join(H, '..', 'draft'); ROOT = r'D:\FH6\dashes\carplay_island'
F = os.path.expandvars(r'%USERPROFILE%\Documents\fh6-worktrees\carplay_island\assets\fonts\inter-tight\InterTight[wght].ttf')
def font(px, w=600):
    f = ImageFont.truetype(F, px); f.set_variation_by_axes([w]); return f
ref = Image.open(ROOT + r'\references\Apple-CarPlay-Ultra-cluster-TPMS_big_2x.jpg').convert('RGB'); w, h = ref.size; k = w*.94/1500
box = lambda a: (int(w*.03 + a[0]*k), int(h*.05 + a[1]*k), int(w*.03 + a[2]*k), int(h*.05 + a[3]*k))
r8 = {n: Image.open(os.path.join(D, f'R8_{n}.png')).convert('RGB') for n in ('A_idle', 'B_cruise', 'C_build', 'D_shift', 'E_limiter')}
r3 = Image.open(ROOT + r'\renders\2026-12-16_r3\CarplayIsland\02_mid_cruise.png').convert('RGB').crop((1200, 1515, 2640, 2075))
P, CW = 28, 940; W = P*4 + CW*3; bg = (20, 21, 24); S = Image.new('RGB', (W, 2060), bg); d = ImageDraw.Draw(S)
def put(im, x, y, cw, ch, label, sub=''):
    im = im.resize((cw, ch), Image.LANCZOS); S.paste(im, (x, y + 44)); d.text((x, y + 4), label, font=font(27, 700), fill=(236, 240, 244))
    if sub: d.text((x + d.textlength(label, font=font(27, 700)) + 14, y + 9), sub, font=font(21, 450), fill=(150, 158, 166))
y = P; ch = int(CW*560/1440)
real = ref.crop(box((268, 240, 1236, 240 + 968*560/1440)))
put(real, P, y, CW, ch, 'Apple CarPlay Ultra', 'the real display (Apple press photo)')
put(r8['B_cruise'], P*2 + CW, y, CW, ch, 'Board R8', 'cruise'); put(r3, P*3 + CW*2, y, CW, ch, 'Render r3', 'what R8 replaces')
y += ch + 44 + P
rt = ref.crop(box((897, 262, 1183, 548))); a = r8['B_cruise'].crop((int((1193.5 - 244)*2), 92, int((1193.5 + 244)*2), 92 + 976)); b = r3.crop((950, 46, 1438, 534))
for i, (im, l, s) in enumerate(((rt, 'Rev counter, real', ''), (a, 'Rev counter, R8', 'drawn at 2x'), (b, 'Rev counter, r3', ''))): put(im, P + i*(CW + P), y, CW, CW, l, s)
y += CW + 44 + P
sw = (W - P*5)//4; sh = int(sw*560/1440)
for i, (n, l, s) in enumerate((('A_idle', 'Rest', ''), ('C_build', 'Build-up', 'the glass grows seat by seat'), ('D_shift', 'Shift', 'steady; the ring closes round the gear'), ('E_limiter', 'Limiter', 'only the 36 px centre lens strobes'))): put(r8[n], P + i*(sw + P), y, sw, sh, l, s)
y += sh + 44 + P; S = S.crop((0, 0, W, y)); out = os.path.join(H, '..', 'R8_proposal_sheet.png'); S.save(out); print(S.size, os.path.getsize(out)//1024, 'KB')
S.resize((W*1500//W, y*1500//W), Image.LANCZOS).save(os.path.join(D, 'sheet_view.png'))
