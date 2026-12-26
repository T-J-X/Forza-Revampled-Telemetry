"""The board's smaller pictures: rig beside the film, edges at 3x, brand crops, glance crops."""
from PIL import Image
F = "D:/FH6/shared/references/film-bar_2026-12-21/"; L = Image.LANCZOS; O = "pan/"
z = lambda im, box, size: im.crop(box).resize(size, L)
st = Image.open("st_rest.png").convert("RGB"); f3 = Image.open(F + "03-black-titanium-G04621.png").convert("RGB")
z(st, (505, 105, 739, 252), (702, 441)).save(O + "rig_lip.png"); z(f3, (430, 484, 802, 718), (702, 441)).save(O + "film_rim.png"); z(st, (72, 240, 306, 387), (702, 441)).save(O + "rig_pod.png"); z(f3, (300, 60, 534, 207), (702, 441)).save(O + "film_house.png")
for k in "AB": im = Image.open(O + "edge_%s.png" % k).convert("RGB"); im.resize((1290, 780), L).save(O + "edge3_%s.png" % k)
for k, f in dict(bmw="br_BMW_M", lambo="br_LAMBORGHINI", amg="br_MERCEDES_AMG", benz="br_MERCEDES_BENZ", porsche="st_cruise").items(): Image.open(f + ".png").convert("RGB").crop((420, 0, 980, 560)).save(O + "brand_%s.png" % k)
for k in ("cruise", "full", "drift", "shift"): z(Image.open("pre/glance_%s/%s_glance.png" % (k, k)).convert("RGB"), (305, 379, 655, 519), (700, 280)).save(O + "glance_%s.png" % k)
s = Image.new("RGB", (1420, 900), (30, 30, 30)); [s.paste(Image.open(O + n + ".png"), (x, y)) for n, x, y in (("rig_lip", 0, 0), ("film_rim", 712, 0), ("rig_pod", 0, 451), ("film_house", 712, 451))]; s.save(O + "rig_all.png")
