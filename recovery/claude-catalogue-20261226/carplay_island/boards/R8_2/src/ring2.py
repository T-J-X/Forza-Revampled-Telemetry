"""CarplayIsland board R8.2: the dial's raster layer from the Blender passes.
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
# The light as Apple's three photos measure it (0 mph, 60 mph, 4,400 rpm; medians across the band): in the
# display's own encoding it rises evenly from the scale's end (40.5 deg) through the foot to the head, and the
# head itself grows from a fifth at zero to full at half of the scale.
START = A0 - 99; Y_HEAD = 0.75/1.10                      # the picture of the channel is white at 1.10 x its median
def level(frac): return .20 + .80*(1 - (1 - min(2*max(frac, 0.), 1.))**2)
def enc(v): v = np.clip(v, 0, None); return np.where(v <= .0031308, 12.92*v, 1.055*v**(1/2.4) - .055)
def dec(v): return np.where(v <= .04045, v/12.92, ((np.maximum(v, 0) + .055)/1.055)**2.4)
SMOKE = tint(.085, BLUE)*Y_TRACK; HEAD = tint(.007, BLUE)*Y_HEAD
def ring(frac, zone=None, seed=11, stage='rest', metal=True):
    which = 'speed' if seed == 23 else 'rev'
    if not _M:
        for k in ('speed', 'rev'): _M[k] = knee(load(PLATES[k]))
        lt = luma(load(PLATES['light'])); fl = (RAD > FLOOR[0] + 8) & (RAD < FLOOR[1] - 4); lt = lt/np.median(lt[fl])
        # one even brightness across the band, as Apple's is, a touch brighter towards the outer wall
        v = np.clip((RAD - FLOOR[0])/(FLOOR[1] - FLOOR[0]), 0, 1); k = np.arange(0, 1.0001, .04)
        m = np.array([np.median(lt[(np.abs(v - x) < .03) & (RAD > FLOOR[0]) & (RAD < FLOOR[1])]) for x in k])
        inside = np.clip((RAD - FLOOR[0])*S + .5, 0, 1)*np.clip((FLOOR[1] - RAD)*S + .5, 0, 1)
        lt = lt*(1 - inside) + np.minimum(lt/np.interp(v, k, m)*(.96 + .07*v), 1.10)*inside
        # the polished bevel inside the metal's lip mirrors the floor across the gap: 51 degrees, 2.4 px wide
        r0 = FLOOR[1] + 17.6; bev = np.clip((RAD - r0)*S + .5, 0, 1)*np.clip((r0 + 2.4 - RAD)*S + .5, 0, 1)
        _M['light'] = lt + .34*bev*(.35 + .65*np.clip((RAD - r0)/2.4, 0, 1))
    lt = _M['light']; aval = A0 + SW*frac; ph = PH
    px = lambda d: d*np.radians(1)*RAD; on = np.clip(px(aval - ph)*S + .5, 0, 1)
    inz = np.clip(px(ph - zone[0])*S + .5, 0, 1)*np.clip(px(zone[1] - ph)*S + .5, 0, 1) if zone else np.zeros_like(PH)
    zy = {'rest': .034, 'build': .046, 'shift': .075, 'limiter': .075}[stage]; zr = np.clip((ph - (zone[0] if zone else 0))/max((zone[1] - zone[0]) if zone else 1, 1), 0, 1)
    vt = tint(.150, VIOLET); sel = inz[..., None]
    t = (np.clip((ph - START)/(aval - START), 0, 1)*level(frac))[..., None]
    add = dec(enc(SMOKE)*(1 - t) + enc(HEAD)*t) - SMOKE               # what the light adds to the smoked floor
    y = luma(add)[..., None]; viol = y*(vt*.72 + tint(.02, VIOLET)*.28)
    body = np.clip((RAD - FLOOR[0])*S + .5, 0, 1)*np.clip((FLOOR[1] - RAD)*S + .5, 0, 1); v = (RAD - FLOOR[0])/(FLOOR[1] - FLOOR[0])
    img = ((add*(1 - sel) + viol*sel)*on[..., None]
           + (np.clip(1.15 - .45*v, .70, 1.15)*(1 - inz*(1 - on)))[..., None]*SMOKE
           + (zy*(.62 + .55*zr)*(1 - on)*inz)[..., None]*vt)*lt[..., None]
    y = np.maximum(luma(img), 1e-6); img *= (np.minimum(y, .75)/y)[..., None]          # the head holds .75 at most
    return img + (_M[which] if metal else 0)
