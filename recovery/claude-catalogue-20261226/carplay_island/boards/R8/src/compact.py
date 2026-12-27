"""CarplayIsland R8, the compact layout for the wheel-delete binnacle: box 1200 x 540, corners r 80
(D:/FH6/orchestrators/scrim/compact/COMPACT-BOX.md). Everything lit ends inside the box."""
import os, sys, math, subprocess, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import ring2 as R, glass as G, r8 as B
from PIL import Image
RO, RI = 193.0, 139.0; R.FLOOR = (RI + 4.5, RO - 4.3); R.PLATES = dict(rev='mc_metal.png', speed='mc_metal.png', light='mc_light.png'); FM = (R.FLOOR[0] + R.FLOOR[1])/2
G.W, G.H = 1200, 540
CX = {'speed': 600 - 352.0, 'rev': 600 + 352.0}; CY = 308.0; IY = 32.0; PITCH, LW, LH = 80.0, 52.0, 16.0
def half(stage, g): return 88.0 if stage == 'rest' else (88.0 + 326.0*g if stage == 'build' else 414.0)

def dial(which, frac, majors, minor, zone=None, stage='rest', fuel=None):
    cx, cy = CX[which], CY; o = []; aval = B.A0 + B.SW*frac; hot = which == 'rev' and stage in ('shift', 'limiter')
    f = os.path.join(B.OUT, f'_cring_{which}_{round(frac*1e4)}_{stage}_{round(os.path.getmtime(os.path.join(B.OUT, 'mc_metal.png')))}.png')
    if not os.path.exists(f): Image.fromarray(R.srgb(R.ring(frac, zone, 23 if which == 'speed' else 11, stage if which == 'rev' else 'rest'))).save(f)
    o.append(f'<image x="{cx-250}" y="{cy-250}" width="500" height="500" style="mix-blend-mode:screen" xlink:href="{B.png_uri(f)}"/><circle cx="{cx}" cy="{cy}" r="{RI-3}" fill="#000" fill-opacity=".92"/>')
    n = majors*minor
    for i in range(n + 1):
        d = B.A0 + B.SW*i/n; on = d <= aval + .2 and frac > .004; z = zone and d >= zone[0] - .01; maj = i % minor == 0
        c = '#04070A' if on else (B.tone(.32, .13, B.VIOLET) if z else B.GREY)
        (x0, y0), (x1, y1) = B.pol(cx, cy, 160 if maj else 173, d), B.pol(cx, cy, 186, d)
        o.append(f'<line x1="{x0:.1f}" y1="{y0:.1f}" x2="{x1:.1f}" y2="{y1:.1f}" stroke="{c}" stroke-width="{7 if maj else 4.5}"/>')
    if hot: o.append(f'<circle cx="{cx}" cy="{cy}" r="126.5" fill="none" stroke="{B.tone(.50, .15, B.VIOLET)}" stroke-width="13"/>')
    else:
        o.append(f'<circle cx="{cx}" cy="{cy}" r="129" fill="none" stroke="{B.tone(.030, .07, B.BLUE)}" stroke-width="8"/>')
        if frac > .004: o.append(f'<path d="{B.arc(cx, cy, 129, B.A0, aval)}" fill="none" stroke="{B.tone(.45, .139, B.BLUE)}" stroke-width="8"/>')
    if fuel is not None:
        o.append(f'<path d="{B.arc(cx, cy, 199.5, 60, 120)}" fill="none" stroke="#070B0E" stroke-width="11"/><path d="{B.arc(cx, cy, 199.5, 120 - 60*fuel, 120)}" fill="none" stroke="{B.INK}" stroke-width="8"/>')
    return ''.join(o)

def island(stage, g, strobe=True): return B.bar(600, IY, half(stage, g) - 21, 17.0, stage, strobe, lens=(42, 19), gap=10.0)

def board(name, s):
    sp, rv, st = s['speed'], s['rpm'], s['stage']; zone = (B.A0 + B.SW*s['shift_rpm']/s['tach'], B.A0 + B.SW)
    o = ['<rect width="1200" height="540" fill="#000"/>', dial('speed', sp/220, 11, 2, fuel=s.get('fuel')), dial('rev', rv/s['tach'], int(s['tach']/1000), 2, zone, st)]
    o.append(B.text(CX['speed'], CY - 18, str(sp), 84, 650, track=-.02)); o.append(B.text(CX['speed'], CY + 62, 'MPH', 42, 600, B.LABEL, track=0))
    o.append(B.text(CX['rev'], CY, s['gear'], 172, 700, track=-.02))
    k = 304/4.62; Hc, Wc = 4.90*k, 2.30*k; cy = 296; top = cy - 152; yf, yr = top + .98*k, top + 3.60*k
    for (dx, y, l, h) in ((-1, yf, s['load'][0], s.get('hot', (0,)*4)[0]), (1, yf, s['load'][1], s.get('hot', (0,)*4)[1]), (-1, yr, s['load'][2], s.get('hot', (0,)*4)[2]), (1, yr, s['load'][3], s.get('hot', (0,)*4)[3])):
        rr = 26 + 26*l; o.append(f'<ellipse cx="{600+dx*.86*k:.1f}" cy="{y:.1f}" rx="{rr:.1f}" ry="{rr*1.3:.1f}" fill="url(#{"poolH" if h else "poolP"})" opacity="{.25+.75*l:.2f}"/>')
    o.append(f'<image x="{600-Wc/2:.2f}" y="{cy-Hc/2:.2f}" width="{Wc:.2f}" height="{Hc:.2f}" xlink:href="{B.png_uri(os.path.join(HERE, "car.png"))}"/>')
    o.append(f'<image x="480" y="{500 - 8.75}" width="240" height="17.5" xlink:href="{B.png_uri(os.path.join(B.REPO, "assets", "logos", "porsche_mono.png"))}" opacity=".44"/>')     # the car's logo zone: 240 wide at most
    gr = B.grown(s); o.append(island(st, gr)); g = os.path.join(B.OUT, f'_cglass_{st}_{round(gr*1000)}.png')
    G.save(g, [(600, IY, 2*half(st, gr), 54, 27, 13, 11.2)]); o.append(f'<image width="1200" height="540" style="mix-blend-mode:screen" xlink:href="{B.png_uri(g)}"/>')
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
    with ProcessPoolExecutor(2) as ex: list(ex.map(board, ['R8c_' + k for k in pick], [B.STATES[k] for k in pick]))
    gtr = Image.open(r'D:\FH6\orchestrators\scrim\compact\gtr_box_1to1.png').convert('RGB'); rows = []
    for k in ('B_cruise', 'E_limiter'):
        im = Image.open(os.path.join(B.OUT, f'R8c_{k}.png')).convert('RGB').resize((526, 237), Image.LANCZOS); m = Image.new('L', (526*4, 237*4), 0)
        from PIL import ImageDraw
        ImageDraw.Draw(m).rounded_rectangle((-8, -8, 526*4 + 8, 237*4 + 8), 35*4, fill=255); m = m.resize((526, 237), Image.LANCZOS)
        f = gtr.copy(); ImageDraw.Draw(f).rounded_rectangle((534, 358, 1067, 602), 38, fill=(0, 0, 0)); f.paste(im, (537, 362), m); rows.append(f.crop((400, 230, 1200, 730)))
    S = Image.new('RGB', (1620, 500), (20, 21, 24)); S.paste(rows[0], (0, 0)); S.paste(rows[1], (820, 0)); S.save(os.path.join(B.OUT, 'compact_gtr.png'))
