"""ZNismoSport board R5: the light on the screen, measured on ref_15 after squaring it up (D = radius of the dark disc).
ring.png: the ring's light, 1.01 D brightest, half at 1.035 D (1.055 at the sides), gone at 1.13 D, weakest at 6 o'clock, with its fine hairs.
flare.png: the light line and the pink floor behind the emblem, at most 0.19 (it never changes)."""
import numpy as np, cv2
F = np.float32; SS = 3; D = 148.; rng = np.random.default_rng(15)
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 1e-9, None)**(1/2.4)-.055)
def save(name, lin, w, h):
    lin = cv2.resize(np.clip(lin, 0, 1).astype(F), (w, h), interpolation=cv2.INTER_AREA); s = enc(lin); a = s.max(2); c = s/np.maximum(a, 1e-4)[..., None]
    q = a*255+rng.uniform(-.5, .5, a.shape); cv2.imwrite(name, np.clip(np.dstack([c[..., ::-1]*255, q]), 0, 255).round().astype(np.uint8))
    print(name, w, h, 'max luminance %.3f' % float((lin@np.array([.2126, .7152, .0722], F)).max()))
# ring, 400 x 400
n = 400; y, x = np.mgrid[0:n*SS, 0:n*SS].astype(F); x = ((x+.5)/SS-n/2)/D; y = ((y+.5)/SS-n/2)/D; r = np.hypot(x, y); th = np.degrees(np.arctan2(x, -y)) % 360
side = np.exp(-(np.minimum(np.abs(th-90), np.abs(th-270))/26.)**2); low = np.exp(-((th-180)/30.)**2)
lam = .0255+.0185*side; lvl = 1-.55*low
g = np.where(r > 1.004, np.exp(-np.clip(r-1.012, 0, None)/lam), 0)*np.clip((1.150-r)/.05, 0, 1); g *= np.clip((r-1.000)/.010, 0, 1)
hair = np.interp(th, np.arange(0, 360, .1), np.clip(1+.09*np.sin(np.radians(np.arange(0, 360, .1)*210))+.09*rng.standard_normal(3600), .4, 1.5)).astype(F)
mesh = 1+.035*np.sin(r*D*2*np.pi/3.4); g = g*np.where(r > 1.02, hair*mesh, 1)*lvl
core = np.clip(1-np.abs(r-1.016)/.012, 0, 1)*lvl
save('ring.png', (g[..., None]*np.array([1.0, .016, .105], F)+core[..., None]*np.array([0., .070, .110], F)), n, n)
# flare and floor, 900 x 300
w, h = 900, 300; y, x = np.mgrid[0:h*SS, 0:w*SS].astype(F); x = ((x+.5)/SS-w/2)/D; y = ((y+.5)/SS-h/2)/D; r = np.hypot(x, y); inside = np.clip((.985-r)/.02, 0, 1)
ax = np.abs(x); line = np.exp(-(y/(.0085+.021*np.exp(-ax/.22)))**2); fall = np.exp(-ax/.46)+.13*np.exp(-(ax/1.9)**2)
red = np.array([.55, .010, .060], F); hot = np.array([.36, .20, .25], F)
out = (line*fall*1.0)[..., None]*red+(line*np.exp(-(ax/.40)**2)*.40)[..., None]*hot
halo = np.exp(-((x/.27)**2+((y+.035)/.085)**2))*.36; out += halo[..., None]*np.array([.46, .24, .30], F); halo = np.exp(-((x/.42)**2+((y+.03)/.20)**2))*.17; out += halo[..., None]*np.array([.62, .035, .13], F)
band = np.exp(-(y/.26)**2)*np.exp(-(x/.80)**2)*.075+np.exp(-(y/.13)**2)*np.exp(-(ax/1.6)**2)*.045; out += band[..., None]*np.array([.80, .012, .10], F)
fl = np.clip((y-.05)/.10, 0, 1)*np.exp(-np.clip(y-.05, 0, None)/.20)*np.exp(-(x/(.42+.9*np.clip(y, 0, None)))**2)*inside
tex = cv2.GaussianBlur(rng.standard_normal(x.shape, F), (0, 0), 1.6); tex = 1+.10*tex/tex.std(); out += (fl*tex*.17)[..., None]*np.array([.62, .055, .19], F)
out *= np.where(r < 1.16, 1, .62)[..., None]*np.clip((2.80-ax)/.5, 0, 1)[..., None]
save('flare.png', out, w, h)
