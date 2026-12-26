"""Board r7's seven states, drawn by the dash's own draw code (sim7 reads mod.rs and tree.rs), and the limiter's difference sheet (scratch).
    PLATE_SCALE=2 python board_r7.py <plates> <fonts> <out prefix> [--bare] [state ...]     --bare: no text or logo, for Penpot's image layers
"""
import os, sys
import numpy as np
from PIL import Image
argv = [a for a in sys.argv[1:] if a != "--bare"]; bare = "--bare" in sys.argv; sys.argv = ["x"]; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sim7 as s
folder, fonts, out = argv[:3]; want = argv[3:]; c7 = s.c7; P = s.b7.Plates(folder, os.path.join(s.here, "..", "look3", "cell7.json"), s.S); hz = s.tissue(); lg = Image.open(os.path.join(fonts, "..", "logos", "porsche_dial.png")).convert("RGBA")
DO = {"1_rest": dict(x=0, throttle=0), "2_build_up": dict(x=3.45, throttle=.97), "3_near_shift": dict(x=5, buds=5), "4_shift": dict(x=5, look="shift"), "5_limiter_on": dict(x=5, look="limiter"), "6_limiter_off": dict(x=5, look="limiter"), "7_brake_corner": dict(x=2.35, throttle=0)}
keep = {}
for k, a in DO.items():
    if want and k not in want: continue
    st = c7.STATES[k]; img = s.picture(P, *s.light(P, **a), hz, {"5_limiter_on": 1.0, "6_limiter_off": 0.0}.get(k, 0)); img = c7.traces(P, img, st) if bare else s.labels(P, img, st, fonts, lg); im = c7.to8(img); im.save("%s_%s.png" % (out, k)); print(k, "brightest %.2f" % (img@c7.LUM).max(), flush=True)
    if "limiter" in k: keep[k] = im
if len(keep) == 2: print("limiter changes %d x %d picture px at scale %d" % (*c7.diff_sheet(keep["5_limiter_on"], keep["6_limiter_off"], fonts, "%s_limiter_diff.png" % out), s.S))
