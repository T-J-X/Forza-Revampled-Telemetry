# IsochromaticLoadPath r3 board: the photoelastic fields. Scratch tool, not in the repo.
# Everything is a closed or tabulated solution of plane elasticity, read through the stress-optic law
#   N = t (s1 - s2) / f_sigma,   dark field I = sin^2(pi N) * [1 - sin^2(2 eps) sin^2(2 (alpha - eps))]
#  * tyre: a disc in equilibrium. The road pushes at the contact, the hub pushes back. Flamant's line
#    loads plus a uniform (isotropic) tension leave the whole free rim at zero stress, so it is black.
#  * wing: a beam between two roller pairs (four-point bending, the set-up of the CC0 reference photo).
#    Flamant at each roller plus the smooth remainder of the strip, a Fourier integral.
import math
import numpy as np

F32 = np.float32


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ Flamant (unit line load)
def flamant_tensor(X, Y, p, u):
    """Unit load at p pushing along the unit vector u into the body: sigma_r = -2 cos(phi) / (pi r)."""
    rx, ry = X - p[0], Y - p[1]
    r2 = rx * rx + ry * ry + 1e-9
    srr = -(2.0 / math.pi) * (rx * u[0] + ry * u[1]) / r2  # = -2 cos(phi)/(pi r)
    c2, s2, cs = rx * rx / r2, ry * ry / r2, rx * ry / r2
    return srr * c2, srr * s2, srr * cs


# ------------------------------------------------------------------ the tyre: a loaded disc
def disc_field(X, Y, c, D, side, lean_deg, patch_half=8.0, hub_half=46.0, patch=13, hub=33):
    """s1-s2 per unit resultant, the principal angle and the contact point.
    The road's resultant leans by lean_deg toward +y (rearward) and passes through the hub, so the disc
    is always loaded across a diameter. The road pushes over the contact patch (Hertz: a half ellipse of
    pressure, patch_half degrees each side) and the hub answers over an arc (raised cosine); both sums of
    parallel Flamant line loads are symmetric about the axis, so force and moment balance. With both
    arcs shrunk to points (0) this is the exact two-point disc, whose free rim carries no stress."""
    R = D / 2.0
    t = math.radians(lean_deg)
    f = np.array([math.cos(t) if side < 0 else -math.cos(t), math.sin(t)])
    a0 = math.atan2(-f[1], -f[0])
    loads = []
    for half, n, ang, sgn, out in ((patch_half, patch, a0, 1.0, 1.6), (hub_half, hub, a0 + math.pi, -1.0, 3.5)):
        if half <= 0:
            loads.append((ang, sgn, 0.0)); continue
        o = (np.arange(n) + 0.5) / n * 2 - 1
        w = np.sqrt(1 - o * o) if sgn > 0 else 1 + np.cos(math.pi * o)
        loads += [(ang + math.radians(half) * q, sgn * v, out) for q, v in zip(o, w / w.sum())]
    X, Y = X.astype(F32), Y.astype(F32)
    sx = np.zeros_like(X); sy = np.zeros_like(X); sxy = np.zeros_like(X)
    for ang, w, out in loads:
        rx = X - F32(c[0] + (R + out) * math.cos(ang)); ry = Y - F32(c[1] + (R + out) * math.sin(ang))
        x2 = rx * rx; y2 = ry * ry; r2 = x2 + y2 + F32(1e-6)
        k = (rx * F32(f[0]) + ry * F32(f[1])) * F32(-2.0 / math.pi * w) / (r2 * r2)
        sx += k * x2; sy += k * y2; sxy += k * rx * ry
    diff = np.sqrt((sx - sy) ** 2 + 4 * sxy ** 2)
    alpha = 0.5 * np.arctan2(2 * sxy, sx - sy)
    return diff, alpha, (c[0] + R * math.cos(a0), c[1] + R * math.sin(a0))


# ------------------------------------------------------------------ the wing: a strip between roller pairs
class Strip:
    """Head of the beam: roller on the leading edge at x = 0, support on the trailing edge at x = s,
    unit bending moment for x -> -inf, nothing for x -> +inf. Table of sxx, syy, sxy on (y, x)."""

    def __init__(self, chord, s, ss=2, x0=-420.0, x1=260.0, L=1600.0):
        self.c, self.s, self.b = chord, s, chord / 2.0
        b = self.b
        nx = int(round((x1 - x0) * ss)); ny = int(round(chord * ss))
        xs = x0 + (np.arange(nx) + 0.5) / ss
        ys = b - (np.arange(ny) + 0.5) / ss  # +b = leading edge
        self.x0, self.ss, self.nx, self.ny = x0, ss, nx, ny
        # symmetric beam: tops at +-A, bottoms at +-(A + s); the right head is at x = A
        A = L / 2.0
        k = (np.arange(0, 2600) + 0.5) * 4.0e-4  # up to 1.04 / px
        dk = 4.0e-4
        P = 1.0 / s  # so that the bending moment P * s is 1
        qt = 2 * P * np.cos(k * A); qb = 2 * P * np.cos(k * (A + s))
        qs, qa = 0.5 * (qt + qb), 0.5 * (qt - qb)
        kb = k * b
        Y = ys[:, None]; ky = Y * k[None, :]
        E = np.exp
        # scaled hyperbolics (divide by e^{kb}) keep everything finite
        chy = 0.5 * (E(ky - kb) + E(-ky - kb)); shy = 0.5 * (E(ky - kb) - E(-ky - kb))
        chb = 0.5 * (1 + E(-2 * kb)); shb = 0.5 * (1 - E(-2 * kb))
        s2 = np.where(kb < 0.02, (4.0 / 3.0) * kb ** 3 * (1 + kb ** 2 / 5 * 1.0), 0.5 * (E(2 * kb) - E(-2 * kb)) - 2 * kb)
        s2p = 0.5 * (E(2 * kb) - E(-2 * kb)) + 2 * kb
        e2 = E(2 * kb)
        # symmetric: f = As ch + Bs ky sh
        Bs = -(qs / k ** 2) * 2 * shb * e2 / s2p
        As = -Bs * (1 + kb * chb / shb)
        # antisymmetric: f = Ca sh + Da ky ch
        Da = -(qa / k ** 2) * 2 * chb * e2 / s2
        Ca = -Da * (1 + kb * shb / chb)
        f = As * chy + Bs * ky * shy + Ca * shy + Da * ky * chy
        f1 = k * (As * shy + Bs * (shy + ky * chy) + Ca * chy + Da * (chy + ky * shy))
        f2 = k ** 2 * (As * chy + Bs * (2 * chy + ky * shy) + Ca * shy + Da * (2 * shy + ky * chy))
        # minus the half-plane (Flamant) part of each load, added back in closed form below
        ut = k * (b - Y); ub = k * (b + Y)
        gt, gb = E(-ut), E(-ub)
        ht = qt / k ** 2 * gt; hb = qb / k ** 2 * gb
        f -= ht * (1 + ut) + hb * (1 + ub)
        f1 -= ht * k * ut + hb * k * (-ub)
        f2 -= ht * k ** 2 * (ut - 1) + hb * k ** 2 * (ub - 1)
        X = xs + A
        C = np.cos(np.outer(k, X)); S = np.sin(np.outer(k, X))
        w = dk / math.pi
        sxx = (f2 * w) @ C
        syy = (-(k ** 2) * f * w) @ C
        sxy = (k * f1 * w) @ S
        XX, YY = np.meshgrid(xs, ys)
        for (px, py, uy) in ((0.0, b, -1.0), (s, -b, 1.0), (-2 * A, b, -1.0), (-2 * A - s, -b, 1.0)):
            a, bb, q = flamant_tensor(XX, YY, (px, py), (0.0, uy))
            sxx += P * a; syy += P * bb; sxy += P * q
        self.sxx, self.syy, self.sxy = sxx, syy, sxy
        self.edge = 1.0 * b / ((2 * b) ** 3 / 12.0)  # |sxx| at the outer fibre in pure bending
        self.ys, self.xs = ys, xs

    def bend(self, ys):
        return -ys / self.b * self.edge  # top fibre in compression for the unit moment


def strip_selftest():
    st = Strip(82.0, 44.0, ss=1)
    i = np.searchsorted(st.xs, -330.0)
    col = st.sxx[:, i]
    exp = st.bend(st.ys)
    far = np.abs(st.sxx[:, -5:]).max() / st.edge
    print("pure bending, worst |sxx - My/I| / edge:", float(np.abs(col - exp).max() / st.edge))
    print("beyond the support, |sxx| / edge:", float(far))
    print("free edge |syy| / edge away from the loads:", float(np.abs(st.syy[0, : i]).max() / st.edge))
    # vertical force balance across a cut between the rollers: integral of sxy = P
    j = np.searchsorted(st.xs, 22.0)
    print("shear through the cut / P:", float(abs(st.sxy[:, j].sum()) * st.s))


# ------------------------------------------------------------------ the tyres: a rounded block, plane-stress FEM
def block_table(w, h, r, patch, root, yc_max, k=5, nu=0.37):
    """Stress in a w x h block (rounded corners r) of 1 px elements. The road pushes over a Hertz patch on the
    outer face (u = w) at v = yc, the suspension blade answers on the inner face (u = 0, +-root), both along the
    line that joins them, so force and moment balance and every other face is free. k contact positions from
    0 to yc_max; returns sxx, syy, sxy [k, ny, nx] per unit force and the largest free-face traction."""
    import scipy.sparse as sp
    from scipy.sparse.linalg import splu
    nx, ny = int(round(w)), int(round(h))
    X, Y = np.meshgrid(np.arange(nx) + .5, np.arange(ny) + .5)
    qx, qy = np.maximum(np.abs(X - nx / 2) - (nx / 2 - r), 0), np.maximum(np.abs(Y - ny / 2) - (ny / 2 - r), 0)
    solid = np.hypot(qx, qy) <= r
    D = np.array([[1, nu, 0], [nu, 1, 0], [0, 0, (1 - nu) / 2]]) / (1 - nu * nu)
    def B(s, t):
        dn = np.array([[-(1 - t), 1 - t, 1 + t, -(1 + t)], [-(1 - s), -(1 + s), 1 + s, 1 - s]]) / 4 * 2
        b = np.zeros((3, 8)); b[0, 0::2] = dn[0]; b[1, 1::2] = dn[1]; b[2, 0::2] = dn[1]; b[2, 1::2] = dn[0]
        return b
    g = 1 / math.sqrt(3)
    ke = sum(B(s, t).T @ D @ B(s, t) / 4 for s in (-g, g) for t in (-g, g))
    ey, ex = np.nonzero(solid)
    n0 = ey * (nx + 1) + ex
    en = np.stack([n0, n0 + 1, n0 + nx + 2, n0 + nx + 1], 1)
    dof = np.stack([2 * en, 2 * en + 1], -1).reshape(len(en), 8)
    used = np.unique(dof); ren = np.full(2 * (nx + 1) * (ny + 1), -1); ren[used] = np.arange(len(used))
    d = ren[dof]
    K = sp.csc_matrix((np.tile(ke.ravel(), len(d)), (np.repeat(d, 8, 1).ravel(), np.tile(d, (1, 8)).ravel())), shape=(len(used),) * 2)
    a, b = ren[2 * (ny // 2 * (nx + 1) + nx // 2)], ren[2 * (ny // 2 * (nx + 1) + nx // 2 + 20)]
    fix = np.array([a, a + 1, b + 1]); free = np.setdiff1d(np.arange(len(used)), fix)     # no rigid motion, no reaction
    lu = splu(K[free][:, free], permc_spec="MMD_AT_PLUS_A", options=dict(SymmetricMode=True))
    yn = np.arange(ny + 1) - ny / 2.0
    out = []
    for yc in np.linspace(0, yc_max, k):
        L = math.hypot(nx, yc); f = np.array([-nx / L, -yc / L])
        p = np.sqrt(np.clip(1 - ((yn - yc) / patch) ** 2, 0, None)); p /= p.sum()
        q = 1 + np.cos(math.pi * np.clip(yn / root, -1, 1)); q /= q.sum()
        p += -(((p * yn).sum() - yc)) * (yn - yc) * (p > 0) / max(((yn - yc) ** 2 * (p > 0)).sum(), 1e-9)   # its resultant sits at yc
        F = np.zeros(len(used)); no = np.arange(ny + 1) * (nx + 1)
        assert (ren[2 * (no + nx)][p != 0] >= 0).all() and (ren[2 * no][q > 1e-12] >= 0).all(), 'a patch runs into a corner'
        for c in (0, 1):
            i = ren[2 * (no + nx) + c]; F[i[p != 0]] += (p * f[c])[p != 0]
            i = ren[2 * no + c]; F[i[q > 1e-12]] -= (q * f[c])[q > 1e-12]
        u = np.zeros(len(used)); u[free] = lu.solve(F[free])
        res = np.abs((K @ u - F)[fix]).max()
        s = np.zeros((3, ny, nx), F32); s[:, ey, ex] = (D @ B(0, 0) @ u[d].T)
        cut = s[0][:, nx // 2].sum()
        out.append(s); print(f"block {nx}x{ny}, contact at {yc:5.1f}: reaction at the pins {res:.1e}, force through the middle {-cut:.4f} (wants {nx / L:.4f}), s1-s2 at the centre x w {float(np.sqrt((s[0]-s[1])**2+4*s[2]**2)[ny//2, nx//2])*nx:.3f}")
    return np.stack(out, 1), solid


# ------------------------------------------------------------------ light
def cie(lam):
    """Wyman, Sloan, Shirley 2013, multi-lobe fit of the CIE 1931 2-degree functions."""
    def g(x, a, m, s1, s2):
        s = np.where(x < m, s1, s2)
        return a * np.exp(-0.5 * ((x - m) * s) ** 2)
    x = g(lam, 0.362, 442.0, 0.0624, 0.0374) + g(lam, 1.056, 599.8, 0.0264, 0.0323) + g(lam, -0.065, 501.1, 0.0490, 0.0382)
    y = g(lam, 0.821, 568.8, 0.0213, 0.0247) + g(lam, 0.286, 530.9, 0.0613, 0.0322)
    z = g(lam, 1.217, 437.0, 0.0845, 0.0278) + g(lam, 0.681, 459.0, 0.0385, 0.0725)
    return x, y, z


M_XYZ = np.array([[3.2404542, -1.5371385, -0.4985314], [-0.9692660, 1.8760108, 0.0415560], [0.0556434, -0.2040259, 1.0572252]])
LUM = np.array([0.2126, 0.7152, 0.0722])


def white_table(nmax=8.0, n=4096, ref=577.0):
    """Linear sRGB of sin^2(pi R / lambda) under a flat white, R = N * 577 nm."""
    lam = np.arange(380.0, 781.0, 5.0)
    xyz = np.stack(cie(lam))
    R = np.linspace(0.0, nmax, n) * ref
    I = np.sin(math.pi * R[:, None] / lam[None, :]) ** 2
    rgb = (I @ xyz.T) @ M_XYZ.T
    w = xyz.sum(1) @ M_XYZ.T
    rgb = rgb / w
    # out-of-gamut colours keep their luminance and lose just enough saturation
    y = rgb @ LUM
    mn = rgb.min(1)
    t = np.where(mn < 0, y / np.maximum(y - mn, 1e-9), 1.0)
    rgb = y[:, None] + (rgb - y[:, None]) * t[:, None]
    return np.clip(rgb, 0, None)


def led_table(bands=((455, 9), (530, 14), (625, 8)), nmax=8.0, n=4096, ref=577.0):
    """White from an LED light box (three bands, balanced to a neutral open field), summed per nm."""
    lam = np.arange(380.0, 781.0, 1.0)
    xyz = np.stack(cie(lam))
    B = np.stack([(xyz * np.exp(-.5 * ((lam - l) / w) ** 2)).sum(1) for l, w in bands], 1)
    k = np.linalg.solve(M_XYZ @ B, np.ones(3))
    S = sum(kk * np.exp(-.5 * ((lam - l) / w) ** 2) for kk, (l, w) in zip(k, bands))
    R = np.linspace(0.0, nmax, n) * ref
    rgb = (np.sin(math.pi * R[:, None] / lam[None, :]) ** 2 * S) @ xyz.T @ M_XYZ.T
    y = rgb @ LUM
    mn = rgb.min(1)
    t = np.where(mn < 0, y / np.maximum(y - mn, 1e-9), 1.0)
    rgb = np.clip(y[:, None] + (rgb - y[:, None]) * t[:, None], 0, None)
    return rgb / (rgb @ LUM).max()


if __name__ == "__main__":
    strip_selftest()
    t = white_table()
    def hx(nm):
        c = t[int(round(nm / 577.0 / 8.0 * 4095))]
        c = np.clip(c, 0, 1)
        s = np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)
        return "#" + "".join(f"{int(v * 255 + .5):02X}" for v in s)
    for nm, want in ((160, "#B7D1EB"), (260, "#F6FFF7"), (345, "#FFE8A7"), (460, "#D37F00"), (520, "#941888"), (575, "#152BD1"), (700, "#00D0FD"), (1150, "#2177F9"), (1730, "#4CADA7")):
        print(nm, "nm", hx(nm), "RESEARCH", want)
    # the disc: rim stress must vanish, centre of the two-point disc must be 8/(pi D)
    D = 140.0
    th = np.radians(np.arange(0, 360, 3.0) + 1.5)
    for patch, hub, tilt in ((0.0, 0.0, 0.0), (8.0, 46.0, 0.0), (8.0, 46.0, 35.0)):
        # the free rim: 20 degrees clear of the contact and 60 of the hub's middle
        rel = (th - math.radians(tilt) + math.pi) % (2 * math.pi) - math.pi
        ang = th[(np.abs(rel) < math.radians(160)) & (np.abs(rel) > math.radians(60))]
        X, Y = 0.499 * D * np.cos(ang), 0.499 * D * np.sin(ang)
        d, _, _ = disc_field(X, Y, (0.0, 0.0), D, -1, tilt, patch, hub)
        c, _, _ = disc_field(np.zeros(1), np.zeros(1), (0.0, 0.0), D, -1, tilt, patch, hub)
        s = 8 / (math.pi * D)
        print(f"disc patch +-{patch} hub +-{hub} lean {tilt}: centre / (8/piD) = {float(c[0]) / s:.4f}; free rim, worst / centre = {float(d.max() / c[0]):.4f}, light there at the static load {float(np.sin(math.pi * 2.0 * d.max() / s) ** 2):.3f}")
