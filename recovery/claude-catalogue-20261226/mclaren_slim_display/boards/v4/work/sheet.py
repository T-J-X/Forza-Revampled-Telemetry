"""Composites and the proposal sheet for board v4."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
ROOT = 'D:/FH6/dashes/mclaren_slim_display/'
D = ROOT + 'boards/v4/draft/'
WT = 'C:/Users/Terry/Documents/fh6-worktrees/mclaren_slim_display/'
REF = ROOT + 'research/references/'
def font(sz, wt=600):
    import glob
    c = [p for p in glob.glob(WT + 'assets/fonts/**/*.ttf', recursive=True) if 'TitilliumWeb-SemiBold' in p.replace('_', '-')]
    return ImageFont.truetype(c[0], sz) if c else ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', sz)

def lin(a): a = np.asarray(a, np.float32) / 255; return np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def enc(a): a = np.clip(a, 0, 1); return Image.fromarray((np.where(a <= .0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - .055) * 255 + .5).astype(np.uint8))

def in_cockpit(frame, out):
    """The cockpit frame at 1:1 in the game's cockpit photo, on the black dome (the housing is orch-scrim's)."""
    bg = Image.open(WT + 'mockups/MclarenSlimDisplay/02_mid_cruise_cockpit.png').convert('RGB')
    f = Image.open(frame).convert('RGB')
    m = Image.new('L', bg.size, 0); ImageDraw.Draw(m).rounded_rectangle((1212, 1560, 2628, 2070), 60, fill=255)
    m = m.filter(ImageFilter.GaussianBlur(10))
    b = Image.composite(Image.new('RGB', bg.size), bg, m)
    a = lin(b); a[1515:2075, 1200:2640] += lin(f)
    enc(a).save(out)

def in_gtr(frame, out):
    """The compact frame at 0.438x in the GT-R's opening, 1:1 screen px."""
    bg = Image.open('C:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png').convert('RGB')
    f = Image.open(frame).convert('RGB').resize((526, 237), Image.LANCZOS)
    m = Image.new('L', bg.size, 0); ImageDraw.Draw(m).rounded_rectangle((534, 358, 1067, 602), 38, fill=255)
    b = Image.composite(Image.new('RGB', bg.size), bg, m.filter(ImageFilter.GaussianBlur(1)))
    a = lin(b); a[362:599, 538:1064] += lin(f)
    enc(a).crop((160, 90, 1440, 810)).save(out)

def panel(S, im, box, label, note=None):
    x, y, w, h = box
    k = min(w / im.width, h / im.height)
    t = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)
    S.paste(t, (x + (w - t.width) // 2, y + (h - t.height) // 2))
    d = ImageDraw.Draw(S)
    d.text((x, y - 34), label, fill='#F2F2F0', font=font(24))
    if note: d.text((x + d.textlength(label, font=font(24)) + 14, y - 31), note, fill='#9EA0A6', font=font(20))

def flat(p):
    im = Image.open(p)
    if im.mode == 'RGBA':
        b = Image.new('RGBA', im.size, '#0B0B0D'); b.alpha_composite(im); im = b
    return im.convert('RGB')

if __name__ == '__main__':
    in_cockpit(D + 'cockpit_cruise.png', D + 'in_cockpit_cruise.png')
    in_cockpit(D + 'cockpit_shift.png', D + 'in_cockpit_shift.png')
    in_gtr(D + 'compact_cruise.png', D + 'in_gtr_cruise.png')
    in_gtr(D + 'compact_shift.png', D + 'in_gtr_shift.png')
    S = Image.new('RGB', (2400, 2360), '#0B0B0D'); d = ImageDraw.Draw(S)
    d.text((40, 24), 'McLaren 720S folding display: board v4 proposal', fill='#FFFFFF', font=font(40))
    ref = Image.open(REF + '09_digitaltrends_720s_dashboard.jpg').convert('RGB')
    slim = Image.open(REF + '05_paultan_folding_display_2.jpg').convert('RGB')
    print(ref.size, slim.size)
    old = Image.open(WT + 'mockups/MclarenSlimDisplay/02_mid_cruise_crop.png').convert('RGB')
    panel(S, ref.crop((60, 120, 1440, 740)), (40, 130, 760, 330), 'The real display', 'press photo 09')
    panel(S, slim.crop((640, 780, 2560, 1614)), (820, 130, 760, 330), 'The real slim position', 'press photo 05')
    panel(S, old, (1600, 130, 760, 330), 'My first build', 'the look I am rejecting')
    panel(S, flat(D + 'cockpit_cruise.png'), (40, 530, 1440, 560), 'v4 cockpit', '1440 x 560, shown 1:1')
    panel(S, flat(D + 'in_gtr_cruise.png'), (1520, 530, 840, 472), 'v4 compact', 'on the GT-R')
    panel(S, flat(D + 'hood_cruise.png'), (40, 1160, 1480, 412), 'v4 hood', 'carbon shell with the slim strip in its brow, full display below, shown 1:1')
    panel(S, Image.open(D + 'in_cockpit_cruise.png').crop((900, 1080, 2940, 2160)), (1560, 1160, 800, 424), 'In the cockpit view')
    y = 1660
    for i, (n, t) in enumerate((('build', 'Build-up: the band swells'), ('shift', 'Shift: gear white, lamp on'), ('limiter', 'Limiter: only the lamp strobes'), ('brake', 'Braking'))):
        panel(S, flat(D + f'cockpit_{n}.png'), (40 + i * 584, y, 568, 221), t)
    for i, (f, t) in enumerate((('hood_build', 'Hood, build-up'), ('hood_shift', 'Hood, shift'), ('slim_cruise', 'Hood, folded to slim'), ('slim_shift', 'Slim, shift'))):
        panel(S, flat(D + f + '.png'), (40 + i * 584, y + 290, 568, 158), t)
    d.text((40, 2150), 'The metal and carbon here are CPU stand-ins for the Blender plates. The housing around the cockpit frame is not drawn: it belongs to Orchestrator · Scrim.', fill='#9EA0A6', font=font(22))
    S.crop((0, 0, 2400, 2206)).save(ROOT + 'boards/v4/v4_proposal_sheet.png')
