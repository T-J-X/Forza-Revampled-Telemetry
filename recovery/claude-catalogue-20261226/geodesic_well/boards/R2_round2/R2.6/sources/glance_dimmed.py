# the dash with its ground over the two dimmed test cars, whole 4K pictures for the glance check
import numpy as np, sys
from PIL import Image
d = Image.open('dim_dash.png')
for c in ('alpine_a110', 'subaru_legacy'):
    b = Image.open(f'D:/FH6/orchestrators/reviewers/dimmed/{c}_dimmed_73.png').convert('RGBA'); b.alpha_composite(d); b.convert('RGB').save(f'dim_{c}.png', compress_level=1)
