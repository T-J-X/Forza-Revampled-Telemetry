"""CarplayIsland board R8: the clear sapphire pieces (pane and island) as real optics in numpy:
a cut bevel (superellipse exponent near 1), exact Fresnel at n 1.768, a studio of soft boxes and
the light that crosses the body to the far rim. The flat face returns no light at all. It stands
in for fh6_kit::OpticalGlass with Profile { thickness, bevel, exponent }."""
import numpy as np
W, H, S = 1440, 560, 2

def unit(v): v = np.array(v, np.float32); return v/np.linalg.norm(v)
def soft(r, c, u, a, b, e):
    c = unit(c); u = unit(np.array(u) - np.dot(u, c)*c); v = np.cross(c, u)
    p = r @ c; q = np.maximum(p, 1e-2); s, t = np.abs(r @ u)/q, np.abs(r @ v)/q
    f = lambda z, k: 1/(1 + np.exp(np.clip((z - k)/e, -40, 40))); return f(s, a)*f(t, b)*(p > 0)
def studio(r):                                          # x right, y up, z to the driver
    return (1.00*soft(r, (-.62, .74, .28), (1, .4, 0), .95, .20, .05) + .40*soft(r, (.95, .16, .28), (0, 1, 0), .80, .16, .05)
            + .11*soft(r, (-.97, -.30, .28), (0, 1, 0), .6, .16, .05) + .17*soft(r, (.35, -.90, .28), (1, 0, 0), .90, .16, .05))
def fresnel(c, n=1.768):
    ct = np.sqrt(np.maximum(1 - (1 - c*c)/(n*n), 0)); a, b = (c - n*ct)/(c + n*ct), (n*c - ct)/(n*c + ct); return .5*(a*a + b*b)

def glass(cx, cy, w, h, rad, bevel, thick, gain=1.15, e=1.55, swing=0.0):
    """The piece's box in the picture (x0, y0) and its linear luminance."""
    x0, y0 = int((cx - w/2 - 3)*S), int((cy - h/2 - 3)*S); nx, ny = int((w + 6)*S), int((h + 6)*S)
    yy, xx = np.mgrid[y0:y0 + ny, x0:x0 + nx].astype(np.float32); X, Y = (xx + .5)/S - cx, (yy + .5)/S - cy
    qx, qy = np.abs(X) - (w/2 - rad), np.abs(Y) - (h/2 - rad); ox, oy = np.maximum(qx, 0), np.maximum(qy, 0)
    sd = np.hypot(ox, oy) + np.minimum(np.maximum(qx, qy), 0) - rad
    m = (sd < .5) & (sd > -bevel - .5); d = np.maximum(-sd[m], 0)
    k = np.hypot(ox, oy)[m]; gx = np.where(k > 0, ox[m]/np.maximum(k, 1e-6), (qx > qy)[m]); gy = np.where(k > 0, oy[m]/np.maximum(k, 1e-6), (qy >= qx)[m])
    gx, gy = gx*np.sign(X[m]), gy*np.sign(Y[m])
    u = np.clip(1 - d/bevel, 1e-4, .9995); slope = thick/bevel*u**(e - 1)*(1 - u**e)**(1/e - 1)
    nz = 1/np.sqrt(1 + slope**2); sl = slope*nz; n = np.stack([gx*sl, -gy*sl, nz], -1)
    r = 2*nz[:, None]*n; r[:, 2] -= 1; F = fresnel(nz)
    c, s = np.cos(swing), np.sin(swing); rot = np.array([[c, s, 0], [-s, c, 0], [0, 0, 1]], np.float32)
    refl = F*studio(r @ rot)*2.9
    n2 = np.stack([-gx*.60, gy*.60, np.full_like(gx, .80)], -1); r2 = 2*.80*n2; r2[:, 2] -= 1
    body = (1 - F)**2*studio(r2 @ rot)*(.15*np.exp(-((u - .80)/.10)**2) + .035*np.exp(-((u - .30)/.16)**2))
    y = (refl + body + .012*np.exp(-((d - .7)/.6)**2))*np.clip(.5 - sd[m]*S, 0, 1)*np.clip((bevel + sd[m])*S + .5, 0, 1)*gain
    out = np.zeros_like(sd); out[m] = y; return x0, y0, out

def srgb(y, tint=(.965, .995, 1.035), cap=.45):
    a = np.clip(np.minimum(y, cap)[..., None]*np.array(tint, np.float32), 0, 1)
    s = np.where(a <= .0031308, 12.92*a, 1.055*a**(1/2.4) - .055)*255
    s += np.random.default_rng(3).uniform(-.5, .5, s.shape)*(a > 2e-4); return np.clip(np.round(s), 0, 255).astype(np.uint8)
def save(path, pieces, swing=0.0):
    """pieces: (cx, cy, w, h, corner, bevel, thickness, gain). One screen layer for the whole board."""
    from PIL import Image
    out = np.zeros((H*S, W*S), np.float32)
    for p in pieces: x0, y0, y = glass(*p, swing=swing); v = out[y0:y0 + y.shape[0], x0:x0 + y.shape[1]]; np.maximum(v, y, out=v)
    Image.fromarray(srgb(out)).save(path)
if __name__ == '__main__':
    import os, time; t = time.time()
    save(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'draft', 'glass_test.png'), [(720, 302, 430, 396, 58, 15, 13.), (720, 30, 184, 40, 20, 10, 8.6)]); print(round(time.time() - t, 1), 's')
