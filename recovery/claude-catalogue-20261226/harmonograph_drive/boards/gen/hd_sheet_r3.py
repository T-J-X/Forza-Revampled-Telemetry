"""Board r3 sheet (scratch tool, not a repo file): python -I hd_sheet_r3.py <final dir> <r2 dir> <refs dir> <out.png>  -- PIL only, about 10 s."""
import sys, os, json
from PIL import Image, ImageDraw, ImageFont
D, R2, REF, OUT = sys.argv[1:5]; REPO = os.environ['HD_REPO']; FD = REPO + '/assets/fonts/barlow-semi-condensed/BarlowSemiCondensed-'
SC = 'D:/FH6/orchestrators/scrim/compact/'
f = lambda px, w='Medium': ImageFont.truetype(f'{FD}{w}.ttf', px)
W, H = 3840, 4900; S = Image.new('RGB', (W, H), (13, 14, 16)); d = ImageDraw.Draw(S); INK, DIM, GOLD, OK, WARN = (226, 230, 235), (150, 156, 164), (232, 186, 104), (120, 208, 150), (235, 150, 90)
def text(x, y, t, px=30, w='Medium', c=INK): d.text((x, y), t, font=f(px, w), fill=c); return x + d.textlength(t, font=f(px, w))
def pic(im, x, y, w=None, h=None, label=None, c=INK):
    im = im if isinstance(im, Image.Image) else Image.open(im); im = im.convert('RGB')
    if w or h: s = (w / im.width) if w else (h / im.height); im = im.resize((round(im.width * s), round(im.height * s)), Image.LANCZOS)
    S.paste(im, (int(x), int(y))); d.rectangle((x - 1, y - 1, x + im.width, y + im.height), outline=(52, 56, 62))
    if label: text(x + 14, y + im.height + 6, label, 27, 'Medium', c)
    return im.width, im.height
def head(y, t): text(60, y, t, 40, 'SemiBold', GOLD); d.line((60, y + 54, W - 60, y + 54), fill=(60, 56, 46), width=2); return y + 70
def wrap(x, y, w, t, px=29, lh=38, c=INK, bullet=True, wt='Medium'):
    ft = f(px, wt); x0 = x + (26 if bullet else 0)
    if bullet: d.ellipse((x + 4, y + px * .52, x + 12, y + px * .52 + 8), fill=GOLD)
    line = ''
    for wd in t.split(' '):
        if d.textlength(line + wd, font=ft) > w - 26: d.text((x0, y), line, font=ft, fill=c); y += lh; line = ''
        line += wd + ' '
    d.text((x0, y), line, font=ft, fill=c); return y + lh + 8
crop = lambda s, pre='': f'{D}/{pre}{s}_crop.png'
m = json.load(open(f'{D}/measures.json')); mc = json.load(open(f'{D}/c_measures.json'))

text(60, 34, 'HarmonographDrive', 72, 'Bold'); text(690, 58, 'board r3.3   ·   2026-12-22   ·   cockpit 1440 × 560 at (1920, 1835)   ·   2021 Porsche 911 GT3, shift 8,600, limiter 9,000 r/min', 38, 'Medium', DIM)
text(60, 124, 'Two pendulums and one pen. The left pendulum swings with the engine, the right one with the road; the pen between them draws the gear ratio.', 36)
y = head(196, 'New beside old: the shift point, 1:1')
pic(crop('s03a_shift'), 60, y, label='r3.3   figure 344 px, card 640 × 404, print 36 to 41 px, real logo, lit metal', c=OK); pic(f'{R2}/s03a_shift_crop.png', 1610, y, label='r2   HOLD: rings flashed 264 px, figure 232 px, print 1.4:1, typed logo', c=WARN)
r4 = Image.open(f'{REF}/ref_04_harmonograph_newton_co_london.jpg').crop((330, 200, 800, 780)); pic(r4, 3160, y, h=620)
r7 = Image.open(f'{REF}/ref_07_scan_harmonograph_drawing_lateral.jpg'); s = min(r7.size); 
text(3174, y + 626, 'The real one: Newton & Co., 1909', 27, 'Medium', DIM)
y += 690; y = head(y, 'The other six frames')
rows = [('s01_idle', '01 idle   850 r/min, N, pen lifted'), ('s02_cruise', '02 cruise   4,800 r/min, 4th'), ('s05_buildup', '05 build-up   8,000 r/min, 1st, rings warm to 26%'),
        ('s03b_limiter_on', '03b limiter, strobe on   rings, arcs and drawing steady at 60%'), ('s03c_limiter_off', '03c limiter, strobe off   only the two end pieces changed'), ('s04_drift', '04 wheelspin +14%   the drawing turns and leaves a trail')]
for i, (s, l) in enumerate(rows): pic(crop(s), 60 + (i % 3) * 1250, y + (i // 3) * 556, w=1220, label=l)
y += 1130; y = head(y, 'Rev limiter: four different stills, one small strobe')
for i, (s, l) in enumerate([('s02_cruise', 'rest'), ('s05_buildup', 'build-up'), ('s03a_shift', 'shift: brightest'), ('s03b_limiter_on', 'limiter')]):
    g = Image.open(f'{D}/glance/{s}/{s}_glance.png').convert('RGB').crop((288, 366, 672, 528)); pic(g, 60 + i * 560, y, w=540, label=f'{l}   (960 × 540 glance view)')
for i, (s, l) in enumerate([('s03b_limiter_on', 'on'), ('s03c_limiter_off', 'off')]):
    c = Image.open(crop(s)).convert('RGB').crop((150, 160, 262, 236)); c = c.resize((c.width * 3, c.height * 3), Image.LANCZOS); q = ImageDraw.Draw(c); q.rectangle((3 * 36, 3 * 23, 3 * 36 + 126, 3 * 23 + 126), outline=(120, 208, 150), width=2); pic(c, 2310 + i * 360, y, label=f'strobe {l}, 3×')
text(3050, y + 4, 'Green box: the 42 px limit.', 29, 'SemiBold', OK)
wy = wrap(3050, y + 48, 720, f'The piece with its glow is {m["strobe_left"][0]} × {m["strobe_left"][1]} px. 10 Hz, half on, lit on the first limiter frame.', bullet=False); wrap(3050, wy, 720, 'It is the last 14 to 24 px of the arc before the limiter mark, so it stays inside the box on every car.', bullet=False)
y += 330; y = head(y, 'What each gear draws (Toyota GR86 ratios), the brand zone, and the scale on other cars')
g = Image.open(f'{D}/gears.png'); gw = 2330; pic(g, 60, y, w=gw); cw = gw / 7
for i, l in enumerate(['1st  1 : 4.96', '2nd  1 : 2.99', '3rd  1 : 2.11', '4th  1 : 1.66', '5th  1 : 1.37', '6th  1 : 1.05', 'R  1 : 4.70, same way round']): text(60 + i * cw + 14, y + 340, l, 27, 'Medium', DIM)
pl = Image.open(f'{D}/plates.png'); pic(pl.crop((0, 0, 430, 588)), 2430, y, h=470, label='any badge fits, or the name'); 
for i, (n, l) in enumerate([('low', '4,500 limiter'), ('high', '20,000 limiter')]): pic(f'{D}/car_{n}.png', 2820 + i * 480, y, h=470, label=l)
yy = wrap(60, y + 392, 2300, 'The turns keep an even spacing because the pen rubs (dry friction) as well as the air. Near a whole ratio, such as 2nd, fewer turns are kept so the lines stay apart. The open eye is where the ink runs out. The frames use these ratios as examples too; the real dash learns each car’s own.', bullet=False)
y += 540; y = head(y, 'Compact layout, box 1200 × 540, and in the two cars at 1:1')
pic(crop('s02_cruise', 'c_'), 60, y, w=1080, label='cruise'); pic(crop('s03b_limiter_on', 'c_'), 1160, y, w=1080, label=f'limiter, strobe {mc["strobe_left"][0]} × {mc["strobe_left"][1]} px')
def car(frame, cx, cy, k, box, s):
    im = frame.copy(); c = Image.open(crop(s, 'c_')).convert('RGB').resize((round(1200 * k), round(540 * k)), Image.LANCZOS); w, h = c.size
    def rr(w, h, r): q = Image.new('L', (w * 4, h * 4), 0); ImageDraw.Draw(q).rounded_rectangle((0, 0, w * 4 - 1, h * 4 - 1), r * 4, fill=255); return q.resize((w, h), Image.LANCZOS)
    im.paste((9, 10, 11), (cx - w // 2 - 5, cy - h // 2 - 5), rr(w + 10, h + 10, 80 * k + 5)); im.paste(c, (cx - w // 2, cy - h // 2), rr(w, h, 80 * k)); return im.crop(box)
gtr = Image.open(SC + 'gtr_box_1to1.png').convert('RGB'); sub = Image.open(SC + 'COMPACT_BOX_sheet.png').convert('RGB').crop((0, 480, 800, 960)).resize((1600, 960), Image.LANCZOS)
a = car(gtr, 801, 480, .438, (441, 230, 1161, 716), 's02_cruise'); b = car(sub, 800, 571, .674, (300, 330, 1300, 816), 's03a_shift'); a.save(f'{D}/c_on_gtr.png'); b.save(f'{D}/c_on_subaru.png')
pic(a, 2262, y, label='Nissan GT-R, 0.438×'); pic(b, 3000, y, w=780, label='Subaru, 0.674×')
y += 556; y = head(y, 'Answers to the r2 findings, measures and motion')
c1 = y
for t in ['Rings may not flash: they are steady now, 100% at the shift point and 60% on the limiter. Only the two end pieces flash, white-hot.',
          'The drawing is the dash: it is the largest object. Card 640 × 404, figure 344 px, and it hangs straight from the maker’s plate.',
          'Print larger, not brighter: numerals 41 px, MPH 36, r/min 39, ratio and state word 38, bold and semi-bold cuts of one face.',
          'Real logo: the plate shows the car’s own logo file, never set type.',
          'After R0: the glow of the pen ends inside the card, the dark half of the flash is the lens as it was before the limiter, the card is plain dark glass, and the brass is polished, without grain.',
          'Metal is lit, not painted: the brass and iron colours are sampled on the Newton & Co. photo; the steel is my own choice. One studio lights them all. The plates still decide it.',
          'The weight on the left rod slides with the gear, to 1 ÷ ratio of the right one; level weights mean 1 : 1. A real pendulum’s length would follow 1 ÷ ratio², which would leave 1st to 3rd looking the same. 1st and reverse stop at the top of the rod.']: c1 = wrap(60, c1, 1180, t)
t3 = Image.open(f'{D}/throttle.png').convert('RGB'); q3 = t3.width // 4; c1 += 16
for i, l in enumerate(['lift', 'half throttle', 'full throttle']): pic(t3.crop((q3 * 2, q3 * i, q3 * 3, q3 * (i + 1))), 60 + i * 392, c1, w=376, label=f'4th gear, {l}')
c1 += 430
tx = 1290; cols = [('01', 's01_idle'), ('02', 's02_cruise'), ('05', 's05_buildup'), ('03a', 's03a_shift'), ('03b', 's03b_limiter_on'), ('04', 's04_drift')]
def table(ty, title, rows, g):
    text(tx, ty, title, 29, 'SemiBold', DIM); [text(tx + 420 + i * 122, ty, c[0], 29, 'SemiBold', DIM) for i, c in enumerate(cols)]; ty += 42
    for name, need, fn in rows:
        text(tx, ty, name, 29); text(tx + 300, ty, need, 29, 'Medium', DIM)
        for i, (_, s) in enumerate(cols):
            v = fn(g, s); ok = v is None or not need or float(v) >= float(need.split(':')[0]); text(tx + 420 + i * 122, ty, '–' if v is None else str(v), 29, 'Medium', (OK if need else INK) if ok else WARN)
        ty += 38
    return ty + 16
q = lambda *n: (lambda g, s: (lambda v: min(v, key=float) if v else None)([g['glance'][s][k] for k in n if k in g['glance'][s]]))
ty = table(y, 'Glance contrast', [('gear', '7:1', q('gear')), ('speed', '4.5:1', q('speed')), ('live ratio', '4.5:1', q('ratio')), ('state word', '4.5:1', q('word')), ('numerals 0, 4, 8', '2.5:1', q('n0', 'n4', 'n8')), ('MPH, r/min', '2.5:1', q('mph', 'unit')), ('light, thousands', '', lambda g, s: g['light_sum_k'][s])], m)
ty = table(ty, 'Compact, at GT-R size', [('gear', '7:1', q('gear')), ('speed', '4.5:1', q('speed')), ('MPH, in place', '2.5:1', q('mph')), ('  digits painted out', '', q('mph_blanked')), ('logo', '2.5:1', q('logo')), ('light, thousands', '', lambda g, s: g['light_sum_k'][s])], mc)
ty = wrap(tx, ty, 1180, 'Two compact misses, in orange. MPH: the digits above and the ring around it lift its ground; a wider gap did not help. The logo: siblings aim for 2.5. The compact rules set no contrast limit for either, only 42 px of height: MPH has 57, the wordmark 42.', bullet=False, c=WARN)
ty = wrap(tx, ty, 1180, f'Still parts, by visual-review: 95% at or under 0.198, highest glint 0.349, on the left bob’s rim (limits 0.20 and 0.35). Nothing lit outside the envelope or the box in any frame. The full layout’s logo reads {m["glance"]["s02_cruise"]["logo"]}:1 (r2’s 1.9 was accepted).', bullet=False)
c3 = y
for t in ['Rest: blue fill at 0.46 or less, rings off. Build-up: from 80% of the shift point the rings warm from 0 to 40%.',
          'Shift: on its own telemetry frame the rings go to 100% and the arcs and drawing turn amber. Steady.',
          'Limiter: that look drops to 60% and holds 0.5 s after the last limiter frame; an upshift ends it at once. Release 120 r/min under the threshold.',
          'Reduced flash: the end pieces breathe at 2 Hz, 40% deep. Steady mode: they are simply lit.',
          'No-shift-cue cars and EVs: no build-up and no shift cue, but the limiter still shows in its end pieces.',
          'Slip turns the drawing: 2π s ÷ 0.10, one lobe a second at 10%, backwards under lock-up, with five fading ghosts behind it. The figures and the gear never move.',
          'Throttle opens the eye: the ink runs in to 15% of the swing at lift and stops at 45% at full throttle, on the slow spring.',
          'The pen rides the outer turn; older turns shrink and fade inward. On paper a pen starts outside and ends at the centre. Here the engine keeps the pendulums swinging, so the pen stays out where it can be seen.',
          'New gear: the digit changes on its frame, the old ink fades in 80 ms, the new figure is drawn from the outside in over 200 ms, and the weight slides.']: c3 = wrap(2560, c3, 1230, t)
S = S.crop((0, 0, W, max(c1, ty, c3) + 30)); S.save(OUT, compress_level=6); print(S.size)
