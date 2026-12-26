# IsochromaticLoadPath r2 board sheet: the four states at 1:1, the benchmark (real photo and the
# same maths on a loaded disc), 4x zooms and the notes. Scratch tool, not in the repo.
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import render as R  # noqa: E402

BOARDS = os.path.normpath(os.path.join(HERE, "..", ".."))
REFS = os.path.normpath(os.path.join(BOARDS, "..", "references", "photos"))
TAG = sys.argv[1] if len(sys.argv) > 1 else "r2"
INTER = os.path.join(R.REPO, "assets", "fonts", "inter", "Inter[opsz,wght].ttf")
BG = (6, 7, 9)
INKC = (214, 222, 232)
MUTED = (128, 140, 154)


def font(px, w=500):
    f = ImageFont.truetype(INTER, px)
    try:
        f.set_variation_by_axes([14, w])
    except Exception:
        try:
            f.set_variation_by_axes([w])
        except Exception:
            pass
    return f


def disc_benchmark(size=520, n_centre=3.7):
    """A disc compressed across a diameter in a dark-field circular polariscope: two Flamant
    tensors summed in Cartesian (the uniform term is isotropic and drops out of s1 - s2)."""
    D = size * 0.86
    c = size / 2
    ys, xs = np.mgrid[0:size * 2, 0:size * 2].astype(np.float64)
    X, Y = (xs + 0.5) / 2, (ys + 0.5) / 2
    sxx = np.zeros_like(X)
    syy = np.zeros_like(X)
    sxy = np.zeros_like(X)
    for py, uy in ((c - D / 2, 1.0), (c + D / 2, -1.0)):
        rx, ry = X - c, Y - py
        r = np.hypot(rx, ry) + 1e-6
        cphi = (ry * uy) / r
        srr = -2.0 * cphi / (math.pi * r)
        ca, sa = rx / r, ry / r
        sxx += srr * ca * ca
        syy += srr * sa * sa
        sxy += srr * ca * sa
    diff = np.sqrt((sxx - syy) ** 2 + 4 * sxy ** 2)
    centre = 8.0 / (math.pi * D)  # s1 - s2 at the centre for unit load (Daniels et al. eq. 7)
    N = diff / centre * n_centre
    gy, gx = np.gradient(N)
    period = 1.0 / np.maximum(np.hypot(gx, gy) * 2, 1e-6)
    m = R.smoothstep(3.0, 5.0, period) * (1 - R.smoothstep(7.0, 8.0, N))
    I = 0.5 * (1 - m * np.cos(2 * math.pi * N))
    inside = (np.hypot(X - c, Y - c) <= D / 2).astype(np.float64)
    I *= inside
    lin = I[..., None] * R.hexlin(R.PRIMARY)[None, None, :] * 0.8
    lin = lin.reshape(size, 2, size, 2, 3).mean(axis=(1, 3))
    return Image.fromarray((R.lin_to_srgb(lin) * 255 + 0.5).astype(np.uint8), "RGB")


def fit(im, w, h):
    im = im.copy()
    im.thumbnail((w, h), Image.LANCZOS)
    out = Image.new("RGB", (w, h), (0, 0, 0))
    out.paste(im, ((w - im.width) // 2, (h - im.height) // 2))
    return out


def zoom(path, rel_box, k=4):
    """rel_box in dash coords (x0, y0, x1, y1); nearest-neighbour k x."""
    im = Image.open(path)
    x0, y0, x1, y1 = rel_box
    box = (int(R.AX + x0), int(R.AY + y0), int(R.AX + x1), int(R.AY + y1))
    c = im.crop(box)
    return c.resize((c.width * k, c.height * k), Image.NEAREST)


def label(d, xy, text, px=26, w=600, fill=INKC):
    d.text(xy, text, font=font(px, w), fill=fill)


def main():
    sheet = Image.new("RGB", (3840, 2160), BG)
    d = ImageDraw.Draw(sheet)
    label(d, (40, 26), f"07 · IsochromaticLoadPath · board {TAG} · cockpit · the four review states at 1:1 (1440 x 560 envelope, anchor 1920,1835)", 34, 650)
    names = [s["name"] for s in R.STATES]
    pos = [(40, 110), (1520, 110), (40, 740), (1520, 740)]
    for (x, y), n in zip(pos, names):
        im = Image.open(os.path.join(BOARDS, "r2", f"{TAG}_{n}_env.png"))
        sheet.paste(im, (x, y + 34))
        label(d, (x, y), n.replace("_", " "), 26, 600)
    # right column: notes
    nx = 3000
    notes = [
        ("What r2 fixes (R1 open items)", True),
        ("1  The car is one laser-cut polycarbonate", False),
        ("   plate (Blender, n 1.585): nose, wing,", False),
        ("   tub + halo pylon, sidepods, wishbones,", False),
        ("   engine cover, rear wing. Only polished", False),
        ("   bevels catch light; rims <= 0.19 lum.", False),
        ("2  Fringes are a shaded sin2(pi N) field,", False),
        ("   computed per pixel (Flamant), not arcs.", False),
        ("3  Wing numerals cap 21 px, #6F7D8C:", False),
        ("   4.98:1 on black, above the wing, clear", False),
        ("   of the tub.", False),
        ("4  13 domed lens cells cut into the flap.", False),
        ("5  States 01, 02, 03, 04 drawn.", False),
        ("6  Blender plate in every state; 04 uses", False),
        ("   the G-swung light (key turned 28 deg).", False),
        ("", False),
        ("Rev limiter in the form (RL1, RL4, RL20)", True),
        ("rest: puck + fan only, flap lenses dark", False),
        ("build-up: lens pairs outside-in at", False),
        ("   0.70..0.95 x shift (4 primary, 2 white)", False),
        ("shift: all 13 lenses, the wing fan and", False),
        ("   the halo (cockpit rim round the gear)", False),
        ("   go steady shift tint; fan freezes", False),
        ("limiter: only the 13 lenses strobe 10 Hz", False),
        ("   (2 Hz breath reduced-flash); 03 = on", False),
        ("Red zone shift..limiter on the leading", False),
        ("   edge, limiter mark at EngineMaxRpm.", False),
        ("", False),
        ("Physics", True),
        ("N = d1 |cos phi| / r per contact; tyre", False),
        ("   d1 = 90 px x F_i (MODEL 4.4); wing", False),
        ("   d1 = 6 x chord x rpm/shift.", False),
        ("I = sin2(pi N) [1 - sin2 2e sin2 2(a-e)],", False),
        ("   e = 45 deg x g_lat/1.2: black stays", False),
        ("   black (04: e = -36 deg, dark rays).", False),
        ("N capped at 8; fringes < 3 px fade.", False),
        ("04: FR 1.59 (6 loops), RL 0.47 (knot).", False),
        ("", False),
        ("Motion", True),
        ("Loads on fast spring, 2% deadband:", False),
        ("   idle is a still image. Gear change:", False),
        ("   puck jumps, fan collapses to the", False),
        ("   contact and re-forms on snap.", False),
    ]
    y = 110
    for t, head in notes:
        label(d, (nx, y), t, 22 if not head else 24, 700 if head else 450, INKC if head else MUTED if t.startswith("   ") else INKC)
        y += 31 if not head else 36
    # bottom row: benchmark and zooms
    by = 1530
    label(d, (40, by - 40), "Benchmark: real (Wikimedia, CC) | the same maths on a loaded disc | r2 zooms 4x", 28, 650)
    tiles = []
    try:
        tiles.append((fit(Image.open(os.path.join(REFS, "Isochromatics_in_polariscope.JPG")).convert("RGB"), 560, 560), "real: beam, two point loads (CC0)"))
    except FileNotFoundError:
        pass
    try:
        tiles.append((fit(Image.open(os.path.join(REFS, "Isochromatic.jpg")).convert("RGB"), 560, 560), "real: holed disc, white light (CC BY-SA)"))
    except FileNotFoundError:
        pass
    tiles.append((fit(disc_benchmark(520), 560, 560), "computed: disc across a diameter, N=3.7"))
    st4 = os.path.join(BOARDS, "r2", f"{TAG}_04_drift_braking.png")
    st3 = os.path.join(BOARDS, "r2", f"{TAG}_03_redline_strobe.png")
    st2 = os.path.join(BOARDS, "r2", f"{TAG}_02_mid_cruise.png")
    tiles.append((fit(zoom(st4, (380, -170, 545, -10), 4), 560, 560), "04 FR outside front, 4x (1.59 load)"))
    tiles.append((fit(zoom(st3, (350, -300, 545, -160), 4), 560, 560), "03 wing fan + lenses at limiter, 4x"))
    tiles.append((fit(zoom(st2, (-90, -318, 90, -200), 4), 560, 560), "02 numerals + puck zone, 4x"))
    x = 40
    for im, cap in tiles[:6]:
        sheet.paste(im, (x, by + 10))
        label(d, (x, by + 580), cap, 22, 500, MUTED)
        x += 600
    out = os.path.join(BOARDS, f"{TAG}_sheet.png")
    sheet.save(out)
    print("wrote", out)


if __name__ == "__main__":
    main()
