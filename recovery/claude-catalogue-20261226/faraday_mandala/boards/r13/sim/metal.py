"""The dash's liquid metal on the CPU: the kit's standing waves, ring light, key lobe and mirrored map, line for line
(shape.wgsl sections 2, 7; optics.rs standing_waves; mod.rs shape_metal). Linear light in, linear light out."""
import numpy as np
from PIL import Image
G, RHO, SIG, H = 9.80665, 6440.0, 0.534, 0.005
CAP, METAL_R = 22.0, 203.0
SHIFT = np.array([37.0, -23.0])
def lin(a): a = np.asarray(a, float); return np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def enc(a): a = np.clip(a, 0, 1); return np.where(a <= .0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - .055)
def hexc(h): h = h.lstrip("#"); return lin(np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)]) / 255.0)
LW = np.array([.2126, .7152, .0722])
def lum(c): return np.asarray(c) @ LW
def at_lum(c, t):
    c = np.asarray(c, float); return c * min(t / lum(c), 1 / c.max())
def omega(k): return np.sqrt((G * k + SIG / RHO * k ** 3) * np.tanh(k * H))
def wavenumber(hz):
    lo, hi = np.log(1e-3), np.log(1e7); t = 2 * np.pi * hz
    for _ in range(64):
        m = (lo + hi) / 2; lo, hi = (m, hi) if omega(np.exp(m)) < t else (lo, m)
    return np.exp((lo + hi) / 2)
def lam_mm(rpm, cyl): return 2 * np.pi / wavenumber(0.5 * rpm / 60 * cyl / 2) * 1000
def screen_k(rpm, maxr, cyl): return 2 * np.pi / max(lam_mm(min(rpm, maxr), cyl) * CAP / lam_mm(maxr, cyl), CAP)
SQ, HX, TW = [1, 0, 0, 1, 0, 0], [1, 0, 1, 0, 1, 0], [1] * 6
G1 = [1.4031, 1.3968, 1.4190, 1.4472, 1.4796, 1.5150, 1.5532, 1.5942, 1.6383, 1.6871, 1.7552]
G2 = [1.7552, 1.8695, 2.0148, 2.1664, 2.3216, 2.4793, 2.6391, 2.8002, 2.9626, 3.1261, 3.2903]
def mix(rpm, idle, top, quasi=0.25):
    span = max(top - idle, 1); f = lambda b: float(np.clip((rpm - b) / min(300, span / 3) + .5, 0, 1))
    hx = f(idle + span / 3); tw = max(f(idle + 2 * span / 3), quasi * hx)
    low = np.array(SQ, float) + (np.array(HX, float) - np.array(SQ, float)) * hx; a = low + (np.array(TW, float) - low) * tw
    x = np.linspace(0, 1, 11); return a, float(np.interp(tw, x, G2) if tw > 0 else np.interp(hx, x, G1))
def tilt_of(thr, mx=12.0): e = np.clip(thr, 0, 1) - .05; return 0.0 if e <= 0 else np.radians(mx) * np.sqrt(e / .95)
N_HG, K_HG = np.array([1.87, 1.52, 1.10]), np.array([5.0, 4.6, 3.85])  # mercury near 630, 540, 460 nm (within a percent of the kit's)
def fres(ci):
    ci = np.clip(ci, 0, 1)[..., None]; s2 = 1 - ci * ci; t = N_HG ** 2 - K_HG ** 2 - s2; a2b2 = np.sqrt(t * t + 4 * N_HG ** 2 * K_HG ** 2); a = np.sqrt(np.maximum((a2b2 + t) / 2, 0))
    rs = (a2b2 + ci * ci - 2 * a * ci) / (a2b2 + ci * ci + 2 * a * ci); rp = rs * (ci * ci * a2b2 + s2 * s2 - 2 * a * ci * s2) / (ci * ci * a2b2 + s2 * s2 + 2 * a * ci * s2); return (rs + rp) / 2
class Dish:
    """Slopes and their change per pixel over the dish at 4K 1:1, `ss` samples a side per pixel."""
    def __init__(s, rpm, thr, idle=900.0, shift=8265.0, maxr=8700.0, cyl=4, still=94.0, ease=None, max_tilt=12.0, quasi=.25, tilt=None, sign=1.0, ss=1, shift_px=SHIFT, pin="ease"):
        n = 2 * 210 * ss; c = (np.arange(n) + .5) / ss - 210; s.x, s.y = np.meshgrid(c, c); s.r = np.hypot(s.x, s.y); s.ss = ss
        k = screen_k(rpm, maxr, cyl); s.k = k; a, g99 = mix(rpm, idle, shift, quasi); s.tilt = tilt_of(thr, max_tilt) if tilt is None else tilt; A = np.tan(s.tilt) / (k * g99) * sign
        z = np.zeros_like(s.x); gx = z.copy(); gy = z.copy(); hxx = z.copy(); hxy = z.copy(); hyy = z.copy()
        for i, sh in enumerate(a):
            if sh == 0: continue
            th = np.pi * i / 6; ex, ey = np.cos(th), np.sin(th); ph = k * (ex * s.x + ey * s.y) - k * (ex * shift_px[0] + ey * shift_px[1]); sn, cs = np.sin(ph), np.cos(ph)
            z = z + A * sh * cs; gx = gx - ex * k * A * sh * sn; gy = gy - ey * k * A * sh * sn; h = -k * k * A * sh * cs; hxx = hxx + h * ex * ex; hxy = hxy + h * ex * ey; hyy = hyy + h * ey * ey
        lam = 2 * np.pi / k; w = np.clip(lam, 30, 90) if ease is None else (ease(lam) if callable(ease) else ease); s.lam, s.w = lam, w
        sv = np.clip((s.r - still) / max(w, 1e-3), 0, 1)
        if pin == "ease": e = sv * sv * (3 - 2 * sv); de = 6 * sv * (1 - sv) / max(w, 1e-3)
        else: e = np.sin(np.pi / 2 * sv); de = np.where(sv < 1, np.pi / 2 * np.cos(np.pi / 2 * sv) / max(w, 1e-3), 0)
        ir = 1 / np.maximum(s.r, 1e-6); s.gx = gx * e + s.x * ir * z * de; s.gy = gy * e + s.y * ir * z * de; s.hx, s.hh, s.hy = hxx * e, hxy * e, hyy * e; s.still, s.z = still, z * e
        nl = np.sqrt(s.gx ** 2 + s.gy ** 2 + 1); s.n = np.stack([-s.gx / nl, -s.gy / nl, 1 / nl], -1); s.slope = np.degrees(np.arctan(np.hypot(s.gx, s.gy)))
        nz = s.n[..., 2:]; s.R = np.concatenate([2 * nz * s.n[..., :2], 2 * nz * nz - 1], -1)
        def dn(hx, hy):
            m = np.stack([-hx / nl, -hy / nl, np.zeros_like(nl)], -1) / ss; return m - s.n * (s.n * m).sum(-1, keepdims=True)
        s.d1, s.d2 = dn(s.hx, s.hh), dn(s.hh, s.hy)
        dr = lambda d: np.concatenate([2 * (d[..., 2:] * s.n[..., :2] + nz * d[..., :2]), 4 * nz * d[..., 2:]], -1)
        s.r1, s.r2 = dr(s.d1), dr(s.d2); s.spread = np.minimum(np.maximum(np.linalg.norm(s.r1, axis=-1), np.linalg.norm(s.r2, axis=-1)), .5); s.F = fres(s.n[..., 2]); s.mask = s.r <= METAL_R
    def ring(s, alpha, width, a0, span, soft):
        """The lit arc's share and the whole band's share (shape.wgsl ring_light)."""
        al, hf, so = np.radians(alpha), np.radians(width) / 2, np.radians(soft); sm = np.maximum(np.maximum(.5 * s.spread, so), 5e-4); x = np.arccos(np.clip(s.R[..., 2], -1, 1)) - al
        band = np.maximum((np.clip(x + hf, -sm, sm) - np.clip(x - hf, -sm, sm)) / (2 * sm), 0); sa = np.minimum(sm / max(np.sin(al), 1e-3), np.pi); t = (np.arctan2(s.R[..., 1], s.R[..., 0]) - a0) % (2 * np.pi); arc = 0
        for c in (-2 * np.pi, 0, 2 * np.pi): arc = arc + np.maximum(np.minimum(t + sa, c + span) - np.maximum(t - sa, c), 0)
        return band * np.minimum(arc / (2 * sa), 1), band
    def key(s, E, az=-2.3562, el=42.0, rough=.14):
        l = np.array([np.cos(np.radians(el)) * np.cos(az), np.cos(np.radians(el)) * np.sin(az), np.sin(np.radians(el))]); nl = s.n @ l; hv = l + np.array([0, 0, 1.0001]); hv /= np.linalg.norm(hv); nh = np.maximum(s.n @ hv, 0); ci = s.n[..., 2]
        a2 = np.minimum(rough ** 2 + np.minimum(.3183099 * ((s.d1 ** 2).sum(-1) + (s.d2 ** 2).sum(-1)), .18), 1); dd = nh * nh * (a2 - 1) + 1
        L = lambda c: .5 * (np.sqrt(1 + a2 * (1 - c * c) / (c * c)) - 1); nlp = np.maximum(nl, 1e-3); dg = a2 / (np.pi * dd * dd) / (1 + L(nlp) + L(ci)); return np.where((nl > 1e-3)[..., None], fres(np.full(1, hv[2])) * E * (dg / (4 * ci))[..., None], 0)
def down(img, ss): return img if ss == 1 else img.reshape(img.shape[0] // ss, ss, img.shape[1] // ss, ss, -1).mean((1, 3))
