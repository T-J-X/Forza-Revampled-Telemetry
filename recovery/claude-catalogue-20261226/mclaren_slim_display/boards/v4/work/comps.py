"""Puts the Penpot exports where they are seen: the game's cockpit, a road over the bonnet, the GT-R and the Subaru. 1:1 screen px."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet import lin, enc, WT
ROOT = 'D:/FH6/dashes/mclaren_slim_display/boards/v4/penpot/'
E = ROOT + 'export/'
O = ROOT + 'comp/'
os.makedirs(O, exist_ok=True)


def black(bg, box, r, blur):
    m = Image.new('L', bg.size, 0); ImageDraw.Draw(m).rounded_rectangle(box, r, fill=255)
    return Image.composite(Image.new('RGB', bg.size), bg, m.filter(ImageFilter.GaussianBlur(blur)))


def put(bg, im, x, y):
    a = lin(bg); f = lin(im); h, w = f.shape[:2]
    a[y:y + h, x:x + w] += f
    return enc(a)


def cockpit(state):
    bg = Image.open(WT + 'mockups/MclarenSlimDisplay/02_mid_cruise_cockpit.png').convert('RGB')
    b = black(bg, (1186, 1540, 2654, 2080), 70, 9)
    im = put(b, Image.open(E + f'cockpit_{state}.png').convert('RGB'), 1200, 1515)
    im.save(O + f'in_cockpit_{state}_4k.png')
    im.crop((960, 1440, 2880, 2160)).save(O + f'in_cockpit_{state}.png')


def gtr(state):
    bg = Image.open('C:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png').convert('RGB')
    b = black(bg, (534, 358, 1067, 602), 38, 1)
    f = Image.open(E + f'compact_{state}.png').convert('RGB').resize((526, 237), Image.LANCZOS)
    put(b, f, 538, 362).crop((160, 90, 1440, 810)).save(O + f'in_gtr_{state}.png')


def subaru(state):
    bg = Image.open('D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/fill100lip_plate.png').convert('RGB')
    w, h = round(1200 * 0.674), round(540 * 0.674)
    x, y = 964 - w // 2, 768 - h // 2
    b = black(bg, (x - 8, y - 8, x + w + 8, y + h + 8), 56, 1)
    f = Image.open(E + f'compact_{state}.png').convert('RGB').resize((w, h), Image.LANCZOS)
    put(b, f, x, y).crop((240, 300, 1690, 1116)).save(O + f'in_subaru_{state}.png')


def bonnet(state, kind='hood'):
    """The hood unit over a bright road and a drawn white bonnet (a stand-in, not a game frame)."""
    road = Image.open('D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/fill100lip_plate.png').convert('RGB').crop((500, 0, 1500, 236)).resize((1920, 453), Image.BICUBIC).filter(ImageFilter.GaussianBlur(1.6))
    S = Image.new('RGB', (1920, 760)); S.paste(road.resize((1920, 470)), (0, 0))
    Y, X = np.mgrid[0:760, 0:1920].astype(np.float32)
    edge = 300 + 90 * np.abs((X - 960) / 960) ** 2.2
    v = np.clip(0.50 + 0.30 * np.exp(-((Y - edge - 40) / 60) ** 2) - 0.00042 * (Y - edge) - 0.16 * np.abs((X - 960) / 960) ** 2, 0, 1)
    v += 0.05 * np.exp(-(((X - 640) / 26) ** 2)) + 0.05 * np.exp(-(((X - 1280) / 26) ** 2))
    m = np.clip((Y - edge) / 2.0, 0, 1)[..., None]
    a = lin(S) * (1 - m) + m * v[..., None] * np.array([0.95, 0.98, 1.0], np.float32)
    f = Image.open(ROOT + f'../draft/v41_{kind}_{state}.png').convert('RGBA')
    al = np.asarray(f, np.float32)[..., 3:] / 255; c = lin(f.convert('RGB'))
    y0, x0 = 300, 220
    a[y0:y0 + 412, x0:x0 + 1480] = a[y0:y0 + 412, x0:x0 + 1480] * (1 - al) + c * al
    enc(a).save(O + f'on_bonnet_{kind}_{state}.png')


if __name__ == '__main__':
    for a in sys.argv[1:]:
        k, s = a.split(':')
        dict(cockpit=cockpit, gtr=gtr, subaru=subaru, bonnet=bonnet, slimbonnet=lambda s: bonnet(s, 'slim'))[k](s); print(a, flush=True)
