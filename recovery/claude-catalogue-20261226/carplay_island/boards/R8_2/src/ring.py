"""CarplayIsland board R8: the dial's raster layer, a numpy stand-in for the Blender plates.
A sapphire channel filled with light up to the value (with the caustics light makes in a real
channel), the lens's bevel that folds that light into the rim, and the aluminium seat.
Board px round the dial's centre, drawn at 2x."""
import os, numpy as np
from PIL import Image
S = 2; HALF = 240; A0, SW = 139.5, 261.0
R_IN, R_OUT, LENS, SEAT = 129.0, 207.0, 222.0, 238.0
Y_EDGE, Y_TAIL, Y_TRACK = 0.80, 0.092, 0.0105
BLUE, VIOLET = 232.7, 286.0
HERE = os.path.dirname(os.path.abspath(__file__))

def oklch_lin(L, C, h):
    a, b = C*np.cos(np.radians(h)), C*np.sin(np.radians(h))
    l, m, s = (L+.3963377774*a+.2158037573*b)**3, (L-.1055613458*a-.0638541728*b)**3, (L-.0894841775*a-1.2914855480*b)**3
    return np.stack([4.0767416621*l-3.3077115913*m+.2309699292*s, -1.2684380046*l+2.6097574011*m-.3413193965*s, -.0041960863*l-.7034186147*m+1.7076147010*s], -1)
def luma(c): return c @ np.array([.2126, .7152, .0722])
def tint(C, h):
    c = np.clip(oklch_lin(np.asarray(.75), C, h), 0, None); return c / luma(c)
def smooth(x): x = np.clip(x, 0, 1); return x*x*(3-2*x)

N = 2*HALF*S
_y, _x = np.mgrid[0:N, 0:N]; X = ((_x + .5)/S - HALF).astype(np.float32); Y = ((_y + .5)/S - HALF).astype(np.float32)
RAD = np.hypot(X, Y); ANG = np.degrees(np.arctan2(Y, X)) % 360
PH = (ANG - (A0 - 99)) % 360 + (A0 - 99)
def cover(r0, r1): return np.clip((RAD - r0)*S + .5, 0, 1) * np.clip((r1 - RAD)*S + .5, 0, 1)

def caustic(seed):
    """Caustics in the channel, in (u along the arc, v across it), by refracting a sheet of rays
    through a rippled surface and counting where they land. Mean 1."""
    f = os.path.join(HERE, f'caustic_{seed}.npy')
    if os.path.exists(f): return np.load(f)
    U, V = 2112, 176                                     # 2 samples a px: 1056 px round, 88 px across
    rng = np.random.default_rng(seed)
    fu, fv = np.fft.fftfreq(U, .5)[None, :], np.fft.fftfreq(V*2, .5)[:, None]
    def surf(lu, lv, s):
        g = np.random.default_rng(seed + s).standard_normal((V*2, U)); k = np.hypot(fu*lu, fv*lv)
        h = np.fft.ifft2(np.fft.fft2(g)*np.exp(-(k*1.05)**2*3)*(k > .12)).real; return h/h.std()
    h = surf(74, 40, 0) + .42*surf(34, 21, 1)
    gu, gv = np.gradient(h, axis=1)*2, np.gradient(h, axis=0)*2
    J = 7; dep = 175.; hist = np.zeros((V*2, U))
    vv, uu = np.mgrid[0:V*2, 0:U].astype(float)
    for _ in range(J):
        ju, jv = rng.random((V*2, U)), rng.random((V*2, U))
        a = (uu + ju - gu*dep) % U; b = np.clip(vv + jv - gv*dep, 0, V*2 - 1e-3)
        hist += np.histogram2d(b.ravel(), a.ravel(), bins=(V*2, U), range=((0, V*2), (0, U)))[0]
    hist /= hist.mean()
    ker = np.exp(-((fu*1.0)**2 + (fv*1.0)**2)*7.0); hist = np.fft.ifft2(np.fft.fft2(hist)*ker).real
    c = hist[V//2:V//2 + V]; c = c/c.mean(); np.save(f, c.astype(np.float32)); return c

def sample(c, along, across):
    V, U = c.shape; u = (along*2) % U; v = np.clip(across*2, 0, V - 1.001)
    u0, v0 = u.astype(int), v.astype(int); fu, fv = u - u0, v - v0; u1 = (u0 + 1) % U; v1 = np.minimum(v0 + 1, V - 1)
    return (c[v0, u0]*(1-fu) + c[v0, u1]*fu)*(1-fv) + (c[v1, u0]*(1-fu) + c[v1, u1]*fu)*fv

def ramp(y):
    """The light's colour by its own brightness: near white at the front, the palette's blue in the deep."""
    k = np.clip(np.log(np.maximum(y, .008)/.008)/np.log(.80/.008), 0, 1)[..., None]
    c = tint(.075, BLUE)*(1 - k) + tint(.016, BLUE)*k; return c/luma(c)[..., None]

def ring(frac, zone=None, seed=11, stage='rest', metal=True, light=1.0):
    aval = A0 + SW*frac; span = max(aval - A0, 8.); amp = float(smooth((aval - A0)/12.))
    ph = np.where(PH > A0 + SW, PH - 360, PH)                      # the gap belongs to the tail under the foot
    g0 = max(0., 1 - (aval - A0)/span)
    def shape(d): return Y_TAIL + (Y_EDGE - Y_TAIL)*(.62*np.clip(d, 0, 1)**1.35 + .38*np.clip(d, 0, 1)**5)
    y_on = np.where(ph >= A0, shape(1 - (aval - ph)/span), shape(np.asarray(g0))*(1 - smooth((A0 - ph)/38.)))*amp
    px = lambda d: d*np.radians(1)*RAD
    on = np.clip(px(aval - ph)*S + .5, 0, 1)
    inz = np.clip(px(ph - zone[0])*S + .5, 0, 1)*np.clip(px(zone[1] - ph)*S + .5, 0, 1) if zone else np.zeros_like(PH)
    v = (RAD - R_IN)/(R_OUT - R_IN)
    c = sample(caustic(seed), ((ANG - 40) % 360)*np.radians(1)*168, RAD - R_IN + 5) - 1
    tex = 1 + .10*np.clip(c, -.8, 1.4)*(1 - .55*np.clip(y_on/Y_EDGE, 0, 1))
    # a bent light guide: the light rides the outer wall, and both walls fall into shade
    guide = .90 + .17*smooth((v - .30)/.65) - .10*smooth((.30 - v)/.30)
    yl = y_on*tex*guide
    track = Y_TRACK*(1.15 - .45*v)
    zy = {'rest': .034, 'build': .046, 'shift': .075, 'limiter': .075}[stage]
    zr = np.clip((ph - (zone[0] if zone else 0))/max((zone[1] - zone[0]) if zone else 1, 1), 0, 1)
    vt = tint(.150, VIOLET); sel = inz[..., None]
    img = (yl*on)[..., None]*(ramp(yl)*(1 - sel) + (vt*.72 + tint(.02, VIOLET)*.28)*sel)
    img += (np.maximum(track - yl*on, 0)*(1 - inz))[..., None]*tint(.085, BLUE)
    img += (zy*(.62 + .55*zr)*(1 - on)*inz)[..., None]*vt
    ahead = np.clip(ph - aval, 0, 400)
    img += (.050*amp*np.exp(-ahead/2.4)*(1 - on))[..., None]*ramp(np.asarray(.3))
    img += (.34*amp*on*np.exp(-(px(aval - ph) - 1.4)**2/2.6))[..., None]*tint(.012, BLUE)
    wall = (1 - .66*np.exp(-np.clip(RAD - R_IN, 0, 99)/3.4))*(1 - .50*np.exp(-np.clip(R_OUT - RAD, 0, 99)/1.5))
    img *= (wall*cover(R_IN, R_OUT))[..., None]
    # the sapphire's bevel folds the outer part of the channel over into the rim
    t = np.clip((RAD - 208.5)/(LENS - 208.5), 0, 1); prof = np.exp(-((t - .24)/.13)**2) + .30*np.exp(-((t - .70)/.07)**2)
    rim = (y_on*on*.40 + .02*np.exp(-ahead/2.4)*(1 - on)*amp + zy*.5*inz*(1 - on))*prof
    img += (rim*cover(208.5, LENS))[..., None]*(ramp(np.maximum(rim, .05))*(1 - sel) + vt*sel)
    glow = y_on*on
    img += (glow*.09*np.exp(-np.clip(R_IN - RAD, 0, 99)/1.8)*cover(119., R_IN))[..., None]*tint(.07, BLUE)
    def az(cn, wd, p=2.0): d = np.abs((ANG - cn + 180) % 360 - 180); return np.exp(-(d/wd)**p)
    if metal:
        # the seat: turned aluminium lit by the studio's four soft boxes, a polished lip, a dark land
        turn = .95 + .07*np.sin(RAD*2*np.pi/1.5) + .035*np.sin(RAD*2*np.pi/.83 + 1.)
        base = .010 + .185*az(236, 30, 2.4) + .040*az(302, 13) + .090*az(48, 20, 2.4) + .032*az(128, 14)
        lipv = .012 + .330*az(231, 23, 2.4) + .10*az(304, 9) + .170*az(50, 14) + .06*az(126, 10)
        lip, flat = cover(LENS + .8, LENS + 2.8), cover(LENS + 2.8, SEAT - 1.8); land = cover(SEAT - 1.8, SEAT)
        img += (np.clip(lipv, 0, .35)*lip + base*turn*flat + .20*base*land)[..., None]*tint(.007, 245.)
        soft = y_on*smooth((aval - ph + 7)/14.)              # polished metal smears the light's front
        img += (soft*(.15*lip + .018*flat))[..., None]*tint(.07, BLUE)
    # the crystal's own edge: two hair lines that never break, and one long soft highlight
    crisp = lambda r, w: np.exp(-((RAD - r)/w)**2)
    img += ((.020 + .30*az(233, 26))*crisp(LENS - .6, .75) + (.012 + .10*az(52, 24))*crisp(209.4, .7))[..., None]*tint(.01, 240.)
    return img*light

def srgb(img, seed=5):
    a = np.clip(img, 0, 1); s = np.where(a <= .0031308, 12.92*a, 1.055*a**(1/2.4) - .055)*255
    s = s + np.random.default_rng(seed).uniform(-.5, .5, s.shape)*(a > 2e-4); return np.clip(np.round(s), 0, 255).astype(np.uint8)
if __name__ == '__main__':
    import time; t = time.time()
    a = ring(4300/8000, (A0 + SW*7250/8000, A0 + SW)); b = ring(118/220, None, seed=23)
    Image.fromarray(np.concatenate([srgb(b), srgb(a)], 1)).save(os.path.join(HERE, '..', 'draft', 'ring_test.png')); print(round(time.time() - t, 1), 's')
