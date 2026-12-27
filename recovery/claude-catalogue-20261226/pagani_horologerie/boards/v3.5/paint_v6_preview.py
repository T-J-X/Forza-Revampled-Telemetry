# Board v3.5: plate v6 preview painted over plate v5.1 (Lead · Design R3 ruling), the spec for the Blender render.
# Satin-black chapter ring (no clous), polished domed silver centre, diagonal crescent fluting (3.5 px) with an
# anisotropic highlight that moves with the key, a binnacle lobe that carries the LIFTER button. Highlights capped
# like img::cap_highlights(0.1, 0.195). Also writes the needle's lit core sprite (DGM1/OOP5).
import sys, shutil, numpy as np
from PIL import Image, ImageDraw, ImageFont
SRC, OUT, FONT = sys.argv[1], sys.argv[2], sys.argv[3]
def lin(c): c = c / 255.0; return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
def srgb(l): l = np.clip(l, 0, 1); return np.where(l <= 0.0031308, l * 12.92, 1.055 * l ** (1 / 2.4) - 0.055) * 255
def cap(l, knee=0.1, top=0.195):
    y = 0.2126 * l[..., 0] + 0.7152 * l[..., 1] + 0.0722 * l[..., 2]
    over = y > knee
    yn = np.where(over, knee + (top - knee) * (1 - np.exp(-(y - knee) / (top - knee))), y)
    k = np.where(y > 1e-6, yn / np.maximum(y, 1e-6), 1)
    return l * k[..., None]
H, W = 560, 1440
yy, xx = np.mgrid[0:H, 0:W].astype(float)
DIALS = [(261, 337), (1179, 337)]
REST, SWING = -135.0, 25.0
rng = np.random.default_rng(7)
for key, az in [(0, REST), (1, REST - SWING), (2, REST + SWING)]:
    im = np.asarray(Image.open(f'{SRC}/plate_cockpit_k{key}.png')).astype(float)
    rgb, A = lin(im[..., :3]), im[..., 3]
    orig = rgb.copy()
    la = np.radians(az)
    L2 = np.array([np.cos(la), np.sin(la)])          # light direction on screen (y down)
    # --- crescent: fluting + moving anisotropic band (before the dials, which overwrite their own area)
    m = A > 250
    for cx, cy in DIALS: m &= np.hypot(xx - cx, yy - cy) > 207
    m &= ~((xx > 486) & (xx < 954) & (yy > 16) & (yy < 448))
    m &= ~(((xx - 720) / 88) ** 2 + ((yy - 470) / 28) ** 2 < 1)
    lum = rgb.mean(-1); m &= lum > 0.03
    u = (xx + yy) / np.sqrt(2)                          # across the flutes (flutes run "/" at 45 degrees)
    s = (xx - yy) / np.sqrt(2)                          # along the flutes
    ph = 2 * np.pi * (xx + yy) / 5.0                 # lattice-locked: 3.54 px pitch, no beat
    tilt = np.sin(ph)                                   # flute side facing +u or -u
    across = np.array([1, 1]) / np.sqrt(2)
    facing = float(-(L2 @ across))
    shade = 1 + 0.07 * tilt * facing + 0.025 * np.cos(ph)
    s0 = float(L2 @ (np.array([1, -1]) / np.sqrt(2))) * -520 + (720 - 0) / np.sqrt(2) * 0
    sc = s - (720 - 300) / np.sqrt(2)
    band = np.exp(-((sc - s0) / 150) ** 2) * (0.5 + 0.5 * np.cos(ph)) ** 2
    f = rgb * shade[..., None] + 0.035 * band[..., None] * np.array([1.0, 1.0, 1.02])
    rgb = np.where(m[..., None], f, rgb)
    # --- LIFTER lobe: the binnacle outline grows a filleted lobe that carries the button (ref_01)
    bx, by = 114, 507
    from PIL import ImageFilter
    base_m = Image.fromarray(((A > 128) * 255).astype(np.uint8))
    dd = ImageDraw.Draw(base_m)
    dd.ellipse([bx - 6 - 42, by + 4 - 42, bx - 6 + 42, by + 4 + 42], fill=255)
    sm = np.asarray(base_m.filter(ImageFilter.GaussianBlur(7))).astype(float) / 255
    smooth = np.clip((sm - 0.5) * 6 + 0.5, 0, 1)             # filleted union, soft 1-2 px edge
    grown = (smooth > 0.02) & (A < 250)
    edge_d = np.clip((sm - 0.5) * 12, 0, 1)                  # 0 at the outline, 1 a few px inside
    crescent_col = np.median(orig[m], axis=0)
    lf = crescent_col[None, None, :] * shade[..., None] + 0.035 * band[..., None]
    lf = lf * (0.55 + 0.45 * edge_d[..., None])              # the outline's rolled edge falls off
    boss = np.hypot(xx - bx, yy - by) < 26
    fill = grown & ~boss
    w_new = smooth * 255
    keep_a = A / 255
    mix = np.where(fill, 1 - keep_a, 0)[..., None]
    rgb = rgb * (1 - mix) + lf * mix
    A = np.where(fill, np.maximum(A, w_new), A)
    # --- dials
    for cx, cy in DIALS:
        dx, dy = xx - cx, yy - cy
        r = np.hypot(dx, dy); th = np.arctan2(dy, dx)
        port = np.hypot(xx - cx, yy - (cy + 112)) < 58
        plaque = ((dx / 38) ** 2 + ((dy + 62) / 12) ** 2) < 1     # raised 19 px: clear of the 0.17 hub dome
        # satin-black chapter ring 112..167 with circular brushing: radial streaks toward and away from the light
        ring = (r >= 111.5) & (r < 167.5) & ~port
        dth = np.angle(np.exp(1j * (th - la)))
        sheen = 0.030 * np.exp(-(dth / np.radians(16)) ** 2) + 0.012 * np.exp(-((np.abs(dth) - np.pi) / np.radians(16)) ** 2)
        grain = rng.normal(0, 0.0012, (H, W))
        edge = np.clip((r - 111.5) / 4, 0, 1) * np.clip((167.5 - r) / 4, 0, 1)
        ring_l = (0.008 + sheen * (0.6 + 0.4 * edge) + grain) * edge + 0.003
        rgb = np.where(ring[..., None], np.stack([ring_l, ring_l, ring_l * 1.04], -1), rgb)
        # polished domed silver centre, r < 111
        dome = (r < 111.5) & ~port & ~plaque
        k = 0.55
        nx, ny = dx / 111 * k, dy / 111 * k
        nz = np.sqrt(np.clip(1 - nx ** 2 - ny ** 2, 0.05, 1))
        Lv = np.array([np.cos(la) * 0.6, np.sin(la) * 0.6, 0.8]); Lv /= np.linalg.norm(Lv)
        ndl = (nx * Lv[0] + ny * Lv[1] + nz * Lv[2])
        hv = np.array([Lv[0], Lv[1], Lv[2] + 1]); hv /= np.linalg.norm(hv)
        ndh = np.clip(nx * hv[0] + ny * hv[1] + nz * hv[2], 0, 1)
        spec = ndh ** 160 * 2.0 + ndh ** 24 * 0.06
        # the studio's softbox reflected as a bright arc on the light's side of the dome
        rr = r / 111
        side = np.cos(th - la)
        arc = np.exp(-((rr - 0.62) / 0.13) ** 2) * np.clip(side, 0, 1) ** 3 * 0.09
        env = 0.010 + 0.016 * np.clip(ndl, 0, 1) + arc
        turned = 1 + 0.10 * np.sin(r * 2 * np.pi / 2.0)
        rim_dark = np.clip((111.5 - r) / 8, 0.2, 1)
        silver = (env + spec) * turned * rim_dark
        col = np.stack([silver * 0.97, silver * 0.99, silver * 1.03], -1)
        rgb = np.where(dome[..., None], col, rgb)
        moved = np.roll(orig, -19, axis=0)                 # the engraved plaque, lifted from 43 to 62 px above the pivot
        rgb = np.where(plaque[..., None], moved, rgb)
    rgb = np.where((A > 0)[..., None], cap(rgb), rgb)
    out = np.dstack([srgb(rgb), A]).round().clip(0, 255).astype(np.uint8)
    o = Image.fromarray(out, 'RGBA')
    dr = ImageDraw.Draw(o)
    fnt = ImageFont.truetype(FONT, 11)
    dr.text((bx - 8, by + 36), 'LIFTER', font=fnt, fill=(40, 40, 42, 255), anchor='mm')   # engraved: darker than the face
    o.save(f'{OUT}/plate_cockpit_k{key}.png')
for f in ['needle', 'hub', 'crown_wheel', 'port_bridge']:
    for k in range(3): shutil.copy(f'{SRC}/{f}_k{k}.png', f'{OUT}/{f}_k{k}.png')
# the needle's lit core: a tapered cream-white lume bar, pivot at the frame centre, pointing up
n = np.asarray(Image.open(f'{SRC}/needle_k0.png'))[..., 3]
rows = np.where(n.max(1) > 40)[0]; print('needle alpha rows', rows.min(), rows.max(), 'frame', n.shape)
S = 4; N = 325
img = Image.new('L', (N * S, N * S), 0); d = ImageDraw.Draw(img)
c = N / 2; r0, r1 = 34, c - rows.min() - 8
w0, w1 = 3.6, 1.6
d.polygon([((c - w0) * S, (c - r0) * S), ((c + w0) * S, (c - r0) * S), ((c + w1) * S, (c - r1) * S), ((c - w1) * S, (c - r1) * S)], fill=255)
a = np.asarray(img.resize((N, N), Image.LANCZOS))
lume = np.zeros((N, N, 4), np.uint8); lume[..., 0], lume[..., 1], lume[..., 2], lume[..., 3] = 246, 240, 226, a
Image.fromarray(lume, 'RGBA').save(f'{OUT}/needle_lume.png')
print('ok', r1)
