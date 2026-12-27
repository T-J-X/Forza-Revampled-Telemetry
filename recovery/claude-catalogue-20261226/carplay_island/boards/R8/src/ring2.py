"""CarplayIsland board R8, second pass: the dial's raster layer from the Blender passes.
metal: the turned seat, the lips and the glass edge under the studio lights; light: the scale's own light
on the channel, its leaning walls, the glass edge and the seat's lip. The stencil opens the light up to the value."""
import os, numpy as np
from PIL import Image
S = 2; HALF = 250; A0, SW = 139.5, 261.0
FLOOR = (132.4, 203.6)
Y_EDGE, Y_TAIL, Y_TRACK = 0.70, 0.092, 0.0105
HERE = os.path.dirname(os.path.abspath(__file__)); D = os.path.join(HERE, '..', 'draft')
from ring import tint, luma, smooth, ramp, BLUE, VIOLET, srgb
N = 2*HALF*S
_y, _x = np.mgrid[0:N, 0:N]; X = ((_x + .5)/S - HALF).astype(np.float32); Y = ((_y + .5)/S - HALF).astype(np.float32)
RAD = np.hypot(X, Y); ANG = np.degrees(np.arctan2(Y, X)) % 360; PH = (ANG - (A0 - 99)) % 360 + (A0 - 99)
def load(n):
    a = np.asarray(Image.open(os.path.join(D, n)).convert('RGB')).astype(np.float32)/255; a = np.where(a <= .04045, a/12.92, ((a + .055)/1.055)**2.4); return a
def knee(c, gain=.78, k=.12, top=.35):
    """Exposure, then a soft roll-off from k to top, on the luminance so that no colour shifts."""
    c = c*gain; y = np.maximum(luma(c), 1e-6); o = np.where(y > k, k + (top - k)*(1 - np.exp(-(y - k)/(top - k))), y); return c*(o/y)[..., None]
PLATES = dict(rev='m_rev.png', speed='m_speed.png', light='m_light.png')
_M = {}
def ring(frac, zone=None, seed=11, stage='rest', metal=True):
    which = 'speed' if seed == 23 else 'rev'
    if not _M:
        for k in ('speed', 'rev'): _M[k] = knee(load(PLATES[k]))
        lt = luma(load(PLATES['light'])); fl = (RAD > FLOOR[0] + 8) & (RAD < FLOOR[1] - 4); _M['light'] = lt/np.median(lt[fl])
    lt = _M['light']; aval = A0 + SW*frac; span = max(aval - A0, 8.); amp = float(smooth((aval - A0)/12.))
    ph = np.where(PH > A0 + SW, PH - 360, PH); g0 = max(0., 1 - (aval - A0)/span)
    def shape(d): return Y_TAIL + (Y_EDGE - Y_TAIL)*(.62*np.clip(d, 0, 1)**1.35 + .38*np.clip(d, 0, 1)**5)
    y_on = np.where(ph >= A0, shape(1 - (aval - ph)/span), shape(np.asarray(g0))*(1 - smooth((A0 - ph)/38.)))*amp
    px = lambda d: d*np.radians(1)*RAD; on = np.clip(px(aval - ph)*S + .5, 0, 1)
    inz = np.clip(px(ph - zone[0])*S + .5, 0, 1)*np.clip(px(zone[1] - ph)*S + .5, 0, 1) if zone else np.zeros_like(PH)
    zy = {'rest': .034, 'build': .046, 'shift': .075, 'limiter': .075}[stage]; zr = np.clip((ph - (zone[0] if zone else 0))/max((zone[1] - zone[0]) if zone else 1, 1), 0, 1)
    vt = tint(.150, VIOLET); sel = inz[..., None]; yl = y_on*lt
    img = (yl*on)[..., None]*(ramp(yl)*(1 - sel) + (vt*.72 + tint(.02, VIOLET)*.28)*sel)
    body = np.clip((RAD - FLOOR[0])*S + .5, 0, 1)*np.clip((FLOOR[1] - RAD)*S + .5, 0, 1); v = (RAD - FLOOR[0])/(FLOOR[1] - FLOOR[0])
    img += (np.maximum(Y_TRACK*(1.15 - .45*v)*lt - yl*on, 0)*(1 - inz))[..., None]*tint(.085, BLUE)
    img += (zy*(.62 + .55*zr)*lt*(1 - on)*inz)[..., None]*vt
    ahead = np.clip(ph - aval, 0, 400)
    img += (.050*amp*np.exp(-ahead/2.4)*(1 - on)*lt)[..., None]*ramp(np.asarray(.3))
    img += (.12*amp*on*body*np.exp(-(px(aval - ph) - 1.4)**2/2.6))[..., None]*tint(.012, BLUE)
    y = np.maximum(luma(img), 1e-6); img *= (np.minimum(y, .75)/y)[..., None]          # the front holds .75 at most, always
    return img + (_M[which] if metal else 0)
