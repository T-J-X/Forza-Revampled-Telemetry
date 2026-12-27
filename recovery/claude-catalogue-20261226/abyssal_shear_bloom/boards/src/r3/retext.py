# AbyssalShearBloom board r3: lay the live text over the finished pictures again (no water is drawn). usage: python retext.py
import os
from PIL import Image
import gen_r3 as g
logo = g.logo_layer(); logo.save(os.path.join(g.OUT, 'layers', 'logo_tjx.png'))
for n, st in g.STATES.items():
    p = os.path.join(g.OUT, 'layers', n + '_picture.png')
    if not os.path.exists(p):
        continue
    env = Image.open(p).convert('RGB'); txt = g.text_layer(st)
    env.paste(txt, (0, 0), txt); env.paste(logo, (0, 0), logo)
    txt.save(os.path.join(g.OUT, 'layers', n + '_text.png')); env.save(os.path.join(g.OUT, n + '_env.png'))
    full = Image.new('RGB', (3840, 2160)); full.paste(env, (g.AX + g.X0, g.AY + g.Y0)); full.save(os.path.join(g.OUT, n + '.png'))
    print('text', n)
