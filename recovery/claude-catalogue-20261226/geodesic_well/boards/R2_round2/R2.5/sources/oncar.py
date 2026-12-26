# The compact view at the size it has in a car: on black for the glance gate, and on a frame of the game.
import sys
from PIL import Image
S = 'C:/Users/Terry/AppData/Local/Temp/claude/s/290414211165/scratchpad/gw/r25c/'
CARS = {'gtr': ('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png', (801, 480), 0.438), 'subaru': ('D:/FH6/osd/plate-study/backdrops/subaru_legacy.png', (1922, 1771), 0.674)}
for f in ['A_rest_cruise', 'B_buildup', 'C_shift_steady', 'D1_limiter_on', 'I_corner_100']:
    full = Image.open(S + f'png/R22_K_{f}.png').convert('RGB')
    box = full.crop((1320, 1565, 2520, 2105))
    for car, (path, (cx, cy), k) in CARS.items():
        w, h = round(1200 * k), round(540 * k)
        small = box.resize((w, h), Image.LANCZOS)
        black = Image.new('RGB', (3840, 2160))
        black.paste(small, (1920 - w // 2, 1835 - h // 2))
        black.save(S + f'car/{car}_{f}_black.png')
        if f != 'I_corner_100':
            back = Image.open(path).convert('RGB')
            mask = Image.new('L', (w * 4, h * 4), 0)
            from PIL import ImageDraw
            ImageDraw.Draw(mask).rounded_rectangle((0, 0, w * 4 - 1, h * 4 - 1), radius=80 * k * 4, fill=255)
            back.paste(small, (cx - w // 2, cy - h // 2), mask.resize((w, h), Image.LANCZOS))
            back.save(S + f'car/{car}_{f}.png')
print('ok', back.size)
