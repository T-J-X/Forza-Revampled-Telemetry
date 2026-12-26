"""Six moments of the review sequence (preview-export's 60 frames), with the numbers the dash's own
motion.rs gives for them, drawn with the board: the light, and the glass that closes behind it."""
import csv, os, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import r8 as B, glass as G
from PIL import Image, ImageDraw, ImageFont
ROWS = {int(r['frame']): r for r in csv.DictReader(open(sys.argv[1]))}
PICK = [(16, 'Rest'), (24, 'Build-up'), (27, 'Shift point: steady'), (30, 'Limiter: centre lit'), (32, 'Limiter: centre dark'), (44, 'Upshift: light gone at once, glass closing')]
def one(i):
    r = ROWS[i]; st = r['stage'].lower(); light, open_ = float(r['light']), float(r['open']); front = float(r['front']); top = 9000.
    zone = (B.A0 + B.SW*float(r['shift'])/top, B.A0 + B.SW*8700/top); name = f'_strip_{i}'
    half = lambda k: 92. + 308.*k
    o = ['<rect width="1440" height="560" fill="#000"/>', B.dial('rev', front/top, 9, (1, 9), 10, zone=zone, stage=st)]
    o.append(B.text(B.CX['rev'], B.CY, r['gear'], 160, 700, track=-.02))
    o.append(B.text(B.CX['rev'] - 20, B.CY + 168, 'RPM', 22, 560, B.LABEL, anchor='end', track=.02) + B.text(B.CX['rev'] - 10, B.CY + 168, f"{round(float(r['rpm'])/50)*50:,}", 22, 600, B.INK, anchor='start'))
    o.append(B.bar(720, 30., half(light) - 16, 12., st, r['strobe'] == '1'))
    f = os.path.join(B.OUT, f'_glass_strip_{i}.png'); G.save(f, [(720, 30, 2*half(open_), 40, 20, 10, 8.6)])
    o.append(f'<image x="0" y="0" width="1440" height="560" style="mix-blend-mode:screen" xlink:href="{B.png_uri(f)}"/>')
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1440" height="560" viewBox="0 0 1440 560" style="display:block"><defs>{B.DEFS}</defs>{"".join(o)}</svg>'
    html, png = os.path.join(B.OUT, name + '.html'), os.path.join(B.OUT, name + '.png')
    open(html, 'w', encoding='utf-8').write(f'<!doctype html><html><head><meta charset="utf-8"><style>{B.css()}body{{margin:0;background:#000}}</style></head><body>{svg}</body></html>')
    if os.path.exists(png): os.remove(png)
    subprocess.run([B.EDGE, '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', '--window-size=1440,560', '--allow-file-access-from-files', '--virtual-time-budget=4000',
                    '--user-data-dir=' + os.path.join(os.environ['TEMP'], 'r8_edge' + name), '--screenshot=' + png, 'file:///' + html.replace('\\', '/').replace(' ', '%20')], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
    last = -1
    for _ in range(80):
        z = os.path.getsize(png) if os.path.exists(png) else -1
        if z > 0 and z == last: break
        last = z; time.sleep(.25)
    return png
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(3) as ex: pics = list(ex.map(one, [i for i, _ in PICK]))
    W, H, LAB = 1140, 560, 46; S = Image.new('RGB', (3*W + 40, 2*(H + LAB) + 20), (18, 19, 22)); d = ImageDraw.Draw(S)
    f = ImageFont.truetype(os.path.join(B.FONT, 'inter', 'Inter[opsz,wght].ttf'), 28)
    for n, (png, (i, lab)) in enumerate(zip(pics, PICK)):
        x, y = (n % 3)*(W + 20), (n//3)*(H + LAB + 20); S.paste(Image.open(png).convert('RGB').crop((300, 0, 1440, 560)), (x, y + LAB)); d.text((x + 6, y + 5), f'{i*1000/60:.0f} ms   {lab}', font=f, fill=(225, 230, 236))
    S.save(os.path.join(B.OUT, 'motion_strip.png')); print(S.size)
