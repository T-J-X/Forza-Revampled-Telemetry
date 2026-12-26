"""CarplayIsland R8, the compact layout for the wheel-delete binnacle: box 1200 x 540, corners r 80
(D:/FH6/orchestrators/scrim/compact/COMPACT-BOX.md). Everything lit ends inside the box."""
import os, sys, math, subprocess, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import ring as R, glass as G, r8 as B
from PIL import Image
R.R_IN, R.R_OUT, R.LENS, R.SEAT = 140.0, 198.0, 213.0, 228.0
G.W, G.H = 1200, 540
CX = {'speed': 600 - 352.0, 'rev': 600 + 352.0}; CY = 308.0; IY = 32.0; PITCH, LW, LH = 80.0, 52.0, 16.0
def half(stage, n): return {'rest': 88.0, 'build': (max(n, 1) - .5)*PITCH + 60, 'shift': 414.0, 'limiter': 414.0}[stage]

def dial(which, frac, majors, minor, zone=None, stage='rest', fuel=None):
    cx, cy = CX[which], CY; o = []; aval = B.A0 + B.SW*frac; hot = which == 'rev' and stage in ('shift', 'limiter')
    f = os.path.join(B.OUT, f'_cring_{which}_{round(frac*1e4)}_{stage}.png')
    if not os.path.exists(f): Image.fromarray(R.srgb(R.ring(frac, zone, 23 if which == 'speed' else 11, stage if which == 'rev' else 'rest'))).save(f)
    o.append(f'<image x="{cx-240}" y="{cy-240}" width="480" height="480" style="mix-blend-mode:screen" xlink:href="{B.png_uri(f)}"/><circle cx="{cx}" cy="{cy}" r="136" fill="#000" fill-opacity=".92"/>')
    n = majors*minor
    for i in range(n + 1):
        d = B.A0 + B.SW*i/n; on = d <= aval + .2 and frac > .004; z = zone and d >= zone[0] - .01; maj = i % minor == 0
        c = '#04070A' if on else (B.tone(.45 if hot else .20, .13, B.VIOLET) if z else B.GREY)
        (x0, y0), (x1, y1) = B.pol(cx, cy, 168 if maj else 180, d), B.pol(cx, cy, 193, d)
        o.append(f'<line x1="{x0:.1f}" y1="{y0:.1f}" x2="{x1:.1f}" y2="{y1:.1f}" stroke="{c}" stroke-width="{7 if maj else 4.5}"/>')
    if hot: o.append(f'<circle cx="{cx}" cy="{cy}" r="128" fill="none" stroke="{B.tone(.50, .15, B.VIOLET)}" stroke-width="14"/>')
    else:
        o.append(f'<circle cx="{cx}" cy="{cy}" r="130" fill="none" stroke="{B.tone(.030, .07, B.BLUE)}" stroke-width="8"/>')
        if frac > .004: o.append(f'<path d="{B.arc(cx, cy, 130, B.A0, aval)}" fill="none" stroke="{B.tone(.45, .139, B.BLUE)}" stroke-width="8"/>')
    if fuel is not None:
        o.append(f'<path d="{B.arc(cx, cy, 205.5, 60, 120)}" fill="none" stroke="#070B0E" stroke-width="11"/><path d="{B.arc(cx, cy, 205.5, 120 - 60*fuel, 120)}" fill="none" stroke="{B.INK}" stroke-width="8"/>')
    return ''.join(o)

def island(stage, n, strobe=True):
    h = half(stage, n); o = []; xs = [600 + (i - 4.5)*PITCH for i in range(10)]
    for x in xs:
        if abs(x - 600) - LW/2 > h: o.append(f'<rect x="{x-LW/2}" y="{IY-6}" width="{LW}" height="12" rx="6" fill="{B.tone(.022, .03, B.BLUE)}"/>')
    if stage == 'limiter':
        o.append(f'<rect x="206" y="{IY-20}" width="788" height="40" rx="20" fill="url(#barglow)"/>')
        for x0, x1 in ((212, 570), (630, 988)): o.append(f'<rect x="{x0}" y="{IY-9}" width="{x1-x0}" height="18" rx="9" fill="{B.tone(.60, .13, B.VIOLET)}"/><rect x="{x0+5}" y="{IY-5}" width="{x1-x0-10}" height="10" rx="5" fill="#fff"/>')
        o.append(f'<rect x="578" y="{IY-10}" width="44" height="20" rx="10" fill="{"#fff" if strobe else B.tone(.015, .05, B.VIOLET)}"/>'); return ''.join(o)
    for i, x in enumerate(xs):
        if abs(x - 600) + LW/2 > h: continue
        on = stage == 'shift' or (stage == 'build' and abs(i - 4.5) + .5 <= n); hue = B.VIOLET if stage == 'shift' else B.BLUE
        if on: o.append(f'<ellipse cx="{x}" cy="{IY}" rx="38" ry="20" fill="url(#{"haloS" if stage=="shift" else "haloP"})"/><rect x="{x-LW/2}" y="{IY-LH/2}" width="{LW}" height="{LH}" rx="8" fill="{B.tone(.60 if stage=="shift" else .45, .13, hue)}"/><rect x="{x-LW/2+5}" y="{IY-4}" width="{LW-10}" height="8" rx="4" fill="{"#fff" if stage=="shift" else B.tone(.86, .05, hue)}"/>')
        else: o.append(f'<rect x="{x-LW/2}" y="{IY-7}" width="{LW}" height="14" rx="7" fill="{B.tone(.045, .05, B.BLUE)}"/>')
    return ''.join(o)

def board(name, s):
    sp, rv, st = s['speed'], s['rpm'], s['stage']; zone = (B.A0 + B.SW*s['shift_rpm']/s['tach'], B.A0 + B.SW)
    o = ['<rect width="1200" height="540" fill="#000"/>', dial('speed', sp/220, 11, 2, fuel=s.get('fuel')), dial('rev', rv/s['tach'], int(s['tach']/1000), 2, zone, st)]
    o.append(B.text(CX['speed'], CY - 18, str(sp), 84, 650, track=-.02)); o.append(B.text(CX['speed'], CY + 62, 'MPH', 42, 600, B.GREY, track=0))
    o.append(B.text(CX['rev'], CY, s['gear'], 172, 700, track=-.02))
    k = 304/4.62; Hc, Wc = 4.90*k, 2.30*k; cy = 318; top = cy - 152; yf, yr = top + .98*k, top + 3.60*k
    for (dx, y, l, h) in ((-1, yf, s['load'][0], s.get('hot', (0,)*4)[0]), (1, yf, s['load'][1], s.get('hot', (0,)*4)[1]), (-1, yr, s['load'][2], s.get('hot', (0,)*4)[2]), (1, yr, s['load'][3], s.get('hot', (0,)*4)[3])):
        rr = 26 + 26*l; o.append(f'<ellipse cx="{600+dx*.86*k:.1f}" cy="{y:.1f}" rx="{rr:.1f}" ry="{rr*1.3:.1f}" fill="url(#{"poolH" if h else "poolP"})" opacity="{.25+.75*l:.2f}"/>')
    o.append(f'<image x="{600-Wc/2:.2f}" y="{cy-Hc/2:.2f}" width="{Wc:.2f}" height="{Hc:.2f}" xlink:href="{B.png_uri(os.path.join(HERE, "car.png"))}"/>')
    o.append(island(st, s.get('lit', 0))); g = os.path.join(B.OUT, f'_cglass_{st}_{s.get("lit", 0)}.png')
    G.save(g, [(600, IY, 2*half(st, s.get('lit', 0)), 54, 27, 13, 11.2)]); o.append(f'<image width="1200" height="540" style="mix-blend-mode:screen" xlink:href="{B.png_uri(g)}"/>')
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1200" height="540" viewBox="0 0 1200 540" style="display:block"><defs>{B.DEFS}<clipPath id="box"><rect width="1200" height="540" rx="80"/></clipPath></defs><g clip-path="url(#box)">{"".join(o)}</g></svg>'
    html, png = os.path.join(B.OUT, name + '.html'), os.path.join(B.OUT, name + '.png')
    open(html, 'w', encoding='utf-8').write(f'<!doctype html><html><head><meta charset="utf-8"><style>{B.css()}body{{margin:0;background:#000}}</style></head><body>{svg}</body></html>')
    if os.path.exists(png): os.remove(png)
    subprocess.run([B.EDGE, '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=2', '--window-size=1200,540', '--allow-file-access-from-files', '--virtual-time-budget=4000',
                    '--user-data-dir=' + os.path.join(os.environ['TEMP'], 'r8_edge_' + name), '--screenshot=' + png, 'file:///' + html.replace('\\', '/').replace(' ', '%20')], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
    last = -1
    for _ in range(80):
        z = os.path.getsize(png) if os.path.exists(png) else -1
        if z > 0 and z == last: break
        last = z; time.sleep(.25)
    print(name, z)
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor
    pick = ['B_cruise', 'C_build', 'D_shift', 'E_limiter']
    with ProcessPoolExecutor(3) as ex: list(ex.map(board, ['R8c_' + k for k in pick], [B.STATES[k] for k in pick]))
    gtr = Image.open(r'D:\FH6\orchestrators\scrim\compact\gtr_box_1to1.png').convert('RGB'); rows = []
    for k in ('B_cruise', 'E_limiter'):
        im = Image.open(os.path.join(B.OUT, f'R8c_{k}.png')).convert('RGB').resize((526, 237), Image.LANCZOS); m = Image.new('L', (526*4, 237*4), 0)
        from PIL import ImageDraw
        ImageDraw.Draw(m).rounded_rectangle((-8, -8, 526*4 + 8, 237*4 + 8), 35*4, fill=255); m = m.resize((526, 237), Image.LANCZOS)
        f = gtr.copy(); ImageDraw.Draw(f).rounded_rectangle((534, 358, 1067, 602), 38, fill=(0, 0, 0)); f.paste(im, (537, 362), m); rows.append(f.crop((400, 230, 1200, 730)))
    S = Image.new('RGB', (1620, 500), (20, 21, 24)); S.paste(rows[0], (0, 0)); S.paste(rows[1], (820, 0)); S.save(os.path.join(B.OUT, 'compact_gtr.png'))
