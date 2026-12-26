"""Whole frames from the simulated drive: python r3_live_frames.py <repo> <out> [view]"""
import sys, math, json
sys.path.insert(0, "D:/FH6/dashes/lightpainter/boards/R3/src")
view = sys.argv[3] if len(sys.argv) > 3 else "cockpit"
import numpy as np
from PIL import Image, ImageDraw, ImageFont
import r3_scene as sc, r3_road as rr, r3_live as lv, r3_board as bd
CAMS = {"cockpit": dict(pitch=15.0, head=(1012, 457), frame=(0, 70, 104, 134, 1064, 1120, 478, 552)),
        "hood": dict(pitch=9.6, head=(1210, 318), frame=(0, 70, 95, 120, 1256, 1312, 338, 394)),
        "compact": dict(pitch=15.0, head=(738, 398), frame=(14, 74, 94, 122, 784, 836, 456, 520))}
V = bd.VIEWS[view]; C = CAMS[view]; W, H = V["env"][2:]
x, y, z, s, npass = lv.road(); tel = sc.drive(x, z, s)
cam = lv.LiveCam(V["f"], V["cx"], V["cy"], *C["head"], C["pitch"], -22.0, 1.4)
want = [float(q) for q in (sys.argv[4].split(",") if len(sys.argv) > 4 else "22,38,64,92,118,150,206,262".split(","))]
GR = [0, 13, 21, 29, 38, 48, 60, 74]; frames = []; k = 0; dt = 1 / 60
for n in range(int(max(want) / dt) + 2):
    now = n * dt; i = min(max(int(np.searchsorted(tel["t"], now)), 1), len(s) - 1); cam.step(x, y, z, i, tel["v"][i], dt)
    if k < len(want) and now >= want[k]:
        k += 1; X, Y, Z = lv.local(cam, x, y, z, i, 2048); a = i + 1 - len(X); t2 = {q: (np.array(w[a:i + 1]) if q != "t" else w[a:i + 1] - w[a]) for q, w in tel.items()}
        lens = sc.Cam(V["f"], C["pitch"], V["cx"], V["cy"]); road = rr.Road(X, Y, Z, s[a:i + 1] - s[a], t2, lens, frame=C["frame"], lens=cam.D)
        v = float(tel["v"][i]); g = int(np.searchsorted(GR, v)); g = min(max(g, 1), 7); lo, hi = GR[g - 1], GR[g]; rpm = 8500 * np.clip(.62 + .37 * (v - lo) / (hi - lo), .3, .985) if tel["throttle"][i] > .2 else 8500 * (.45 + .3 * (v - lo) / (hi - lo))
        S = dict(rpm=float(rpm), gear=g, mph=int(v * 2.23694), tail="live", road=road)
        cv, m = bd.render(view, S, 2); im = Image.fromarray((np.clip(bd.enc(cv.L), 0, 1) * 255 + .5).astype(np.uint8)); im.save(f"{sys.argv[2]}/R3_live_{view}_{int(now):03d}s.png"); frames.append((now, i, im)); print(view, int(now), "s at", i, "m", m["stage"], m["caption"], flush=True)
cols = 2 if view != "hood" else 1; rows = math.ceil(len(frames) / cols); sh = Image.new("RGB", (cols * (W + 10), rows * (H + 40))); d = ImageDraw.Draw(sh); f = ImageFont.truetype("assets/fonts/titillium-web/TitilliumWeb-SemiBold.ttf", 22)
for q, (now, i, im) in enumerate(frames):
    ox, oy = (q % cols) * (W + 10), (q // cols) * (H + 40); d.text((ox + 10, oy + 6), f"simulated drive, {int(now)} s, " + ("mountain pass" if i < npass else "B-road" if i < len(s) - 2720 else "highway"), font=f, fill=(170, 172, 178)); sh.paste(im, (ox, oy + 38))
sh.save(f"{sys.argv[2]}/R3_live_{view}_sheet.png")
