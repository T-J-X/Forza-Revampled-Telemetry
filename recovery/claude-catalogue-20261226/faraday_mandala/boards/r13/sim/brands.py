"""Each brand's primary against the family's shift orange and the alarm red, in OKLCH hue."""
import json, numpy as np
J = json.load(open("assets/car_brands/car_brands.json", encoding="utf-8")); B = J.get("BrandPalettes") or J["brandPalettes"]
def hx(s): s = s.lstrip("#"); return np.array([int(s[i:i + 2], 16) / 255 for i in (0, 2, 4)])
def lin(c): return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
def oklch(c):
    r, g, b = lin(c); l = np.cbrt(.4122214708 * r + .5363325363 * g + .0514459 * b); m = np.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b); s = np.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b)
    a = 1.9779984951 * l - 2.428592205 * m + .4505937099 * s; bb = .0259040371 * l + .7827717662 * m - .808675766 * s; return .2104542553 * l + .793617785 * m - .0040720468 * s, float(np.hypot(a, bb)), float(np.degrees(np.arctan2(bb, a)) % 360)
def get(v, k): return next((v[x] for x in v if k in x.lower()), None)
sh, al = oklch(hx("#FF5A1F")), oklch(hx("#FF3B30")); dh = lambda a, b: abs((a - b + 180) % 360 - 180); rows = []
for k, v in B.items():
    if not isinstance(v, dict): print("skip", k, v); continue
    p = get(v, "primary"); 
    if p is None: print("no primary", k, v); continue
    L, C, h = oklch(hx(p)); rows.append((dh(h, sh[2]) if C > .04 else 999, k, p, L, C, h, float(lin(hx(p)) @ [.2126, .7152, .0722]), get(v, "shift")))
for r in sorted(rows): print("%-14s %s  L %.2f C %.2f h %3.0f  Y %.2f  to orange %3.0f  shift %s" % (r[1], r[2], r[3], r[4], r[5], r[6], r[0], r[7]))
print(len(rows), "shift h %.0f alarm h %.0f" % (sh[2], al[2]))
