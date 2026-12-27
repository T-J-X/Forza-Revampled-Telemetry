"""Sheets for the post and for R0, from the Penpot exports."""
import sys
from PIL import Image, ImageDraw
from sheet import font, REF, flat
P = 'D:/FH6/dashes/mclaren_slim_display/boards/v4/penpot/'
E, C = P + 'export/', P + 'comp/'
OUT = 'D:/FH6/dashes/mclaren_slim_display/boards/v4/'


def put(S, im, x, y, w, label, note=''):
    im = im if isinstance(im, Image.Image) else flat(im)
    k = w / im.width
    S.paste(im.resize((w, round(im.height * k)), Image.LANCZOS) if k != 1 else im, (x, y))
    d = ImageDraw.Draw(S)
    d.text((x, y - 34), label, fill='#F2F2F0', font=font(24))
    if note:
        d.text((x + d.textlength(label, font=font(24)) + 14, y - 31), note, fill='#9EA0A6', font=font(20))
    return y + round(im.height * k)


def post():
    S = Image.new('RGB', (2400, 3300), '#0B0B0D'); d = ImageDraw.Draw(S)
    d.text((40, 24), 'McLaren 720S folding display: board v4.1, from Penpot', fill='#FFFFFF', font=font(40))
    y = put(S, C + 'on_bonnet_hood_cruise.png', 40, 130, 1480, 'Hood, open', 'over a bright road and a drawn white bonnet') + 60
    put(S, C + 'on_bonnet_slim_cruise.png', 1560, 130, 800, 'Hood, folded to the slim strip')
    put(S, C + 'in_gtr_cruise.png', 1560, 506, 380, 'Compact box', 'GT-R'); put(S, C + 'in_subaru_cruise.png', 1980, 506, 380, 'Subaru')
    for i, (f, t) in enumerate((('hood_shift', 'Shift: gear white, strip full'), ('hood_limiter', 'Limiter: the lamp strobes'), ('hood_drift', 'Drift: the fan opens'))):
        put(S, E + f + '.png', 40 + i * 784, y, 752, t)
    y += 209 + 60
    for i, (f, t) in enumerate((('fold_24', 'Fold, 24 degrees'), ('fold_48', '48 degrees'), ('fold_70', '70 degrees'))):
        put(S, E + f + '.png', 40 + i * 784, y, 752, t)
    y += 209 + 60
    y = put(S, C + 'in_cockpit_cruise.png', 40, y, 1500, 'Cockpit, no wheel', 'cruise') + 0
    yy = y - round(720 * 1500 / 1920)
    for i, (f, t) in enumerate((('cockpit_shift', 'Shift'), ('cockpit_drift', 'Drift, 31 degrees'))):
        y = max(y, put(S, E + f + '.png', 1580, yy + i * 352, 780, t))
    S.crop((0, 0, 2400, y + 30)).save(OUT + 'v41_penpot_sheet.png'); print(OUT + 'v41_penpot_sheet.png', y)


def real():
    ref = Image.open(REF + '09_digitaltrends_720s_dashboard.jpg').convert('RGB')
    slim = Image.open(REF + '05_paultan_folding_display_2.jpg').convert('RGB')
    S = Image.new('RGB', (3000, 1500), '#0B0B0D'); d = ImageDraw.Draw(S)
    d.text((40, 24), 'The real display and board v4.1', fill='#FFFFFF', font=font(40))
    a = ref.crop((60, 120, 1440, 740))
    y = put(S, a, 40, 130, 1440, 'Real 720S', 'press photo 09')
    put(S, E + 'cockpit_cruise.png', 1520, 130, 1440, 'Board, cockpit', 'Penpot export, 1:1')
    put(S, slim.crop((640, 780, 2560, 1614)), 40, y + 60, 1440, 'Real 720S, folded', 'press photo 05')
    put(S, E + 'slim_cruise.png', 1520, y + 60, 1440, 'Board, slim')
    S.save(OUT + 'v41_real_vs_board.png'); print(OUT + 'v41_real_vs_board.png')


if __name__ == '__main__':
    for a in sys.argv[1:]:
        dict(post=post, real=real)[a]()
