"""ZNismoSport board R5: paints the housing as one object: the hood with its three pods, the metal edge, the deep wall, the screen's glass.
Pods from ref_01 (sizes in R, the ring's outer radius), housing from ref_02 (six-sided hood, satin edge, dark wall; its height pressed together
so that the pods can stand on it). Light as in TJX's film: low, from the upper left, near, so that it runs along every edge.
Static hardware: p95 <= 0.20, no pixel over 0.35 (linear). Not a repo file.  usage: zn_hw_r5.py OUT.png [black|white]   (also writes glass.png)"""
import sys, numpy as np, cv2
OUT = sys.argv[1]; FACE = sys.argv[2] if len(sys.argv) > 2 else 'black'
F = np.float32; SS = 3; X0, Y0, W, H = 1200, 1505, 1440, 570
R, CY, CX = 78.0, 1611.0, (1708.0, 1920.0, 2132.0)              # 2.72 R apart, as on ref_01
rng = np.random.default_rng(57)
norm = lambda v: v/np.maximum(np.sqrt((v*v).sum(-1, keepdims=True)), 1e-6)
sm = lambda a, b, x: (lambda t: t*t*(3-2*t))(np.clip((x-a)/(b-a), 0, 1))
edgef = lambda x: .5+.5*np.tanh(1.2*x)
blur = lambda a, s: cv2.GaussianBlur(a, (0, 0), s)

def box(r, d, wx, wy, s, gain, roll=0.):
    """a rectangular soft light in the direction d, brighter at one end, seen in the direction r"""
    d = np.array(d, F); d /= np.linalg.norm(d); a = np.cross([0, 1., 0], d); a /= np.linalg.norm(a); b = np.cross(d, a)
    a, b = (a*np.cos(roll)+b*np.sin(roll)).astype(F), (b*np.cos(roll)-a*np.sin(roll)).astype(F)
    u, v = np.arctan2(r@a, r@d), np.arcsin(np.clip(r@b, -1, 1))
    return gain*(edgef((u+wx)/s)-edgef((u-wx)/s))*(edgef((v+wy)/s)-edgef((v-wy)/s))*(1-.35*np.clip(u/wx, -1, 1))

def shade(n, albedo, f0, rough, s, dx=0., ambient=.030, fill=1., right=0.):
    """rough: how much a lamp loses; s: how wide the finish spreads it (radians)"""
    nz = np.clip(n[..., 2], 0, 1); r = np.stack([2*nz*n[..., 0], 2*nz*n[..., 1], 2*nz*nz-1], -1); k = 1/(1+3*rough)
    sp = box(r, (-.50+dx, .80, .42), .34, .15, s, 9.5*k, .22) + box(r, (.20+dx, .88, -.42), 1.1, .10, s, 2.4*k*fill) + box(r, (.90+dx, .05, .42), .10, .5, s, .55*k)
    if right: sp += box(r, (.60, .68, .42), .10, .12, s, right*k)
    sp += ambient*(.7+1.3*np.clip(r[..., 1], 0, 1))
    K = np.array([-.46+dx, .72, .52], F); K /= np.linalg.norm(K)
    df = np.clip((n@K+.18)/1.18, 0, 1)**1.6*1.7+.07+.10*np.clip(n[..., 1], 0, 1)
    return albedo*df+(f0+(1-f0)*(1-nz)**5*(1-rough)**1.5)*sp

def grain(shape, a, b, amp):
    g = blur(rng.standard_normal(shape, F), a)-blur(rng.standard_normal(shape, F), b); g /= g.std()
    return np.gradient(g, axis=1)*amp, -np.gradient(g, axis=0)*amp
tilt = lambda n, gx, gy: norm(np.stack([n[..., 0]+gx, n[..., 1]+gy, n[..., 2]], -1))

yy, xx = np.mgrid[0:H*SS, 0:W*SS].astype(F); xx = X0+(xx+.5)/SS; yy = Y0+(yy+.5)/SS
# ---------------------------------------------------------------- the two outlines: the metal edge and the glass, half of each, mirrored
_x = np.linspace(0, 1, 90)**.6*690; SKIN = [(x, 1860-311*max(0, 1-(x/690)**2.5)**.4) for x in _x]+[(x, 1860+211*max(0, 1-(x/690)**6)**(1/6)) for x in _x[::-1]]       # the hood's outline: one arch above, a closed belly below
EDGE = [(343, 1700), (600, 1797), (600, 2028), (415, 2067), (215, 2061)]
GLASS = [(338, 1709), (470, 1760), (470, 2034), (404, 2053), (208, 2051)]
def dist(half, rnd):
    p = [(1920+x, y) for x, y in half]+[(1920-x, y) for x, y in half[::-1]]; m = np.zeros(xx.shape, np.uint8)
    cv2.fillPoly(m, [np.round((np.array(p)-[X0, Y0])*SS*16).astype(np.int32)], 255, cv2.LINE_8, 4)
    m = (blur(m.astype(F)/255, rnd*SS) > .5).astype(np.uint8)
    d = cv2.distanceTransform(m, cv2.DIST_L2, 5)-cv2.distanceTransform(1-m, cv2.DIST_L2, 5); d = blur(d.astype(F), 1.2)/SS; g = blur(d, 4)
    gy, gx = np.gradient(g); q = np.maximum(np.hypot(gx, gy), 1e-5); return d, -gx/q, gy/q       # distance (+ inside), outward direction x, y (up)
d, ox, oy = dist(EDGE, 9.); g, gox, goy = dist(GLASS, 7.); k_, sox, soy = dist(SKIN, 4.)
near = lambda x: .5*(x-1770)/950                                      # the lamp stands near: its mirror image runs along straight edges
img = np.zeros(xx.shape+(3,), F); alpha = np.zeros_like(xx)
def put(m, c, tint=(1., .985, .965)):
    img[m] = c[:, None]*np.array(tint, F); alpha[m] = 1
# the hood's skin: grained, rolls over into the metal edge
q = -d; ax = np.abs(xx-1920); m = (d < 0) & (k_ > -.4); back = np.exp(-np.clip(k_[m], 0, None)/9.)           # back: it curves away at its far edge
an = np.radians(np.interp(q[m], [0, 2.5, 9, 22, 60, 150], [-24, 0, 33, 45, 52, 60])).astype(F); an = an+(np.radians(84)-an)*back
mx, my = ox[m]*(1-back)+sox[m]*back, oy[m]*(1-back)+soy[m]*back
n = norm(np.stack([np.sin(an)*mx+near(xx[m])*.55, np.sin(an)*my, np.cos(an)], -1)); gx, gy = grain(xx.shape, 1.15, 3.3, .40); hx, hy = grain(xx.shape, 3.8, 10.5, .28); n = tilt(n, (gx+hx)[m]*(1-.7*back), (gy+hy)[m]*.8*(1-.7*back))
pool = .17+.98*np.exp(-((xx-1790)/255.)**2)*np.exp(-np.clip(yy-1720, 0, None)/170.); far = .30+.70*sm(0, 70, k_)
c = (shade(n, .034, .036, .55, .60)+shade(n, 0., .034, .25, .22, fill=.4))*pool[m]*far[m]*(.18+.82*sm(0, 2.6, q[m])); put(m, c)
# the metal edge: satin, tilted outwards, a fine chamfer on each side
T = 7.4; m = (d >= 0) & (d < T); t = d[m]; an = np.radians(np.interp(t, [0, .9, 1.7, 5.6, 6.4, T], [70, 52, 36, 27, -20, -48])).astype(F)
n = norm(np.stack([np.sin(an)*ox[m]+.62*(xx[m]-1745)/950, np.sin(an)*oy[m], np.cos(an)], -1)); br = blur(rng.standard_normal(xx.shape, F), .9)[m]*.05; n = tilt(n, br*oy[m], -br*ox[m])
c = shade(n, .010, .50, .16, .17, fill=.30, right=2.6)*(.35+.65*sm(0, .8, t))*(1-.75*sm(T-.9, T, t)); X_ = xx[m]
gl = .13+.95*np.exp(-((X_-1588)/150)**2)+.55*np.exp(-((X_-2272)/62)**2)+.14*np.exp(-((X_-1920)/420)**2); c = c*gl+.0016
up_ = np.clip(oy[m]*.8-ox[m]*.35, 0, 1); c += .17*np.exp(-((t-1.35)/.62)**2)*up_*(.42+.9*np.exp(-((X_-1640)/300)**2)+.5*np.exp(-((X_-2280)/110)**2)); put(m, c, (1., .985, .955))
# the dark band and the wall down to the glass: satin black, deep, in the hood's shade at the top
m = (d >= T) & (g < 0); t = (d-T)/np.maximum(d-T-g, 1e-3); band = np.clip((d-T)/11., 0, 1); an = np.radians(np.where(band < 1, 8-26*band, -40-16*t)).astype(F)
mx, my = blur(np.where(m, ox*(1-t)+gox*t, 0), 20), blur(np.where(m, oy*(1-t)+goy*t, 0), 20); q_ = np.maximum(np.hypot(mx, my), 1e-4); mx, my = mx/q_, my/q_; n = norm(np.stack([np.sin(an)*mx+near(xx)*.4, np.sin(an)*my, np.cos(an)], -1)[m]); gx, gy = grain(xx.shape, 1.0, 2.6, .075); n = tilt(n, gx[m], gy[m])
brow = 1700+.379*np.clip(ax-343, 0, None); shade_top = .10+.90*sm(6, 190, yy-brow)
c = shade(n, .019, .050, .34, .30)*(shade_top*(1-.72*sm(.55, 1., t)))[m]; line = np.exp(-((d-T-11.)/.8)**2)*(g < -6)*.020*(shade_top*(.35+.65*np.clip(-ox*.45+oy*.6+.5, 0, 1))); put(m, c+line[m], (1., .99, .98))
# the ring's light on the metal beside it: a little pink on the lower edge, the wall and the upper edge
spill = (np.exp(-((xx-1920)/118)**2)*np.exp(-np.clip(np.hypot(xx-1920, yy-1893)-148, 0, None)/11.)*.060+np.exp(-((yy-1893)/70)**2)*np.exp(-np.abs(ax-470)/60)*.0022)*((g < 0) & (d > 0))
# the glass: black, with a polished edge that has thickness
m = g >= 0; e = g[m]; c = np.interp(e, [0, .7, 1.2, 2.2, 3.0], [0, .15, 1., .55, 0]).astype(F); fx, fy = gox[m], goy[m]
c *= (.010+.085*np.clip(fx*.62-fy*.62, 0, 1)**1.5+.050*np.clip(-fx*.55+fy*.75, 0, 1)**2)*np.exp(-((xx[m]-np.where(fx > .4, 2390, 1700))/520)**2); put(m, c, (.97, .99, 1.))
# ---------------------------------------------------------------- the pods, each in its own patch
DK, NR, AMB, FIL, GA = .42, .66, .007, .22, 1.12        # measured against ref_01: one gleam, the rest near black
def pod(cx, dx):
    i0, i1 = int((cx-1.45*R-X0)*SS), int((cx+1.45*R-X0)*SS); j1 = int((1800-Y0)*SS); sl = np.s_[:j1, i0:i1]; X, Yp = xx[sl], yy[sl]
    x = (X-cx)/R; y = -(Yp-CY)/R; r = np.hypot(x, y); ex, ey = x/np.maximum(r, 1e-4), y/np.maximum(r, 1e-4)
    im, al = img[sl], alpha[sl]
    sh = (1-.94*np.exp(-np.clip(r-1.055, 0, None)/.07))*(1-.78*np.exp(-np.clip(np.hypot(x-.13, y+.06)-1.06, 0, None)**2/.035)); im *= np.where(Yp < 1700, np.clip(sh, .02, 1), 1)[..., None]
    s = np.zeros_like(r); alb = np.full_like(r, .010); f0 = np.full_like(r, .04); ro = np.full_like(r, .55); sp = np.full_like(r, .6); oc = np.ones_like(r)
    def zone(a, b, sa, sb, al_, f, rg, spread, o=1.):
        q = (r >= a) & (r < b); t = np.clip((r-a)/(b-a), 0, 1)[q]
        s[q] = sa+(sb-sa)*t; alb[q] = al_; f0[q] = f; ro[q] = rg; sp[q] = spread; oc[q] = o
    zone(1.0, 1.055, -2.2, -4.5, .008, .04, .40, .4, .6)
    zone(.950, 1.0, -.55, -.95, .034, .26, .30, .52, 4.6)
    zone(.926, .950, .62, -.55, .024, .60, .05, .34, 2.6)       # the turned edge: one thin line of light
    zone(.812, .926, .76, .62, .012, .215, .30, .26, .85)            # satin funnel
    zone(.792, .812, 0, 0, .001, .0, .6, .6, .02)               # black groove
    zone(.774, .792, -1.6, -.9, .010, .05, .30, .3)
    zone(.754, .774, -.7, .75, .012, .085, .10, .30, 1.7)       # thin light on the step's lip
    zone(.668, .754, .95, .80, .016, .070, .40, .36, .50)            # step, stippled dark plastic
    zone(.652, .668, 1.9, 1.2, .006, .04, .45, .4, .3)
    rh = .216; q = r < rh; s[q] = (-(r/rh)**4.5*2.4-.03*r/rh)[q]; alb[q] = .008; f0[q] = .050; ro[q] = .30; sp[q] = .34
    nn = norm(np.stack([-s*ex, -s*ey, np.ones_like(r)], -1))
    gx, gy = grain(r.shape, .85, 2.0, .10); w = np.where((r > .668) & (r < .754), 3.2, np.where((r > rh) & (r < .652), .35, 0)).astype(F); nn = tilt(nn, gx*w, gy*w)
    lathe = blur(rng.standard_normal((1, 4096), F), 1.1)[0][np.clip((r*2600).astype(int), 0, 4095)]*.13*((r > .812) & (r < 1.0))
    c = shade(nn, alb*DK, f0, ro, sp*NR, dx, ambient=AMB, fill=FIL)*(1+lathe)*oc*GA
    lip = .935*np.clip(1-np.abs(np.clip(x, -1.039, 1.039)/1.04)**2.35, 0, 1)**(1/2.35)     # what the hood keeps the light from
    depth = np.where(r > .81, .60, np.where(r > .66, .74, .86)); vis = .05+.95*sm(.20, 1.18, (lip-y)/depth)
    wall = 1-.6*np.exp(-np.clip(.660-r, 0, None)/.05)*(r < .66)
    hub = 1-.82*np.exp(-np.clip(np.hypot(x-.05, y+.06)-rh, 0, None)**2/.0045)*((r >= rh) & (r < .652))
    c *= vis*wall*hub; col = np.repeat(c[..., None], 3, 2)*np.where(((r > .81) & (r < 1.0))[..., None], np.array([1., .985, .955], F), np.array([1., .99, .985], F))
    if FACE == 'white':
        m = ((r < .652) & (r >= rh))[..., None]; col = np.where(m, (.138*(.35+.65*vis)*wall*(.45+.55*hub))[..., None]*np.array([1., .985, .95], F), col)
    a = sm(1.061, 1.049, r)[..., None]; im[:] = im*(1-a)+col*a; al[:] = np.maximum(al, a[..., 0])
    yc = np.clip(y, 1e-4, None); fi = np.abs(x/1.04)**2.35+(yc/.935)**2.35; fo = np.abs(x/1.12)**1.85+(yc/1.20)**1.85       # the pod's own hood
    di, do = np.clip(fi-1, 0, None), np.clip(1-fo, 0, None); t = di/(di+do*1.9+1e-5)
    gX, gY = np.sign(x)*np.abs(x/1.08)**1.1/1.08, (yc/1.06)**1.1/1.06; g_ = np.maximum(np.hypot(gX, gY), 1e-4); hx_, hy_ = gX/g_, gY/g_
    an = np.radians(np.interp(t, [0, .05, .12, .24, .42, .72, 1.], [-65, -30, 0, 27, 44, 60, 80])).astype(F)
    hn = norm(np.stack([np.sin(an)*hx_, np.sin(an)*hy_, np.cos(an)], -1)); gx, gy = grain(r.shape, .8, 2.1, .21); hn = tilt(hn, gx, gy)
    hc = shade(hn, .021, .105, .34, .42, dx); end = .285+.02*np.sign(x); hc *= .62+.38*sm(end-.03, end+.42, y)
    ha = sm(.986, 1.014, fi)*sm(1.014, .986, fo)*sm(end-.022, end+.022, y+.10*np.clip(t-.5, 0, 1)); a = ha[..., None]
    im[:] = im*(1-a)+hc[..., None]*np.array([1., .985, .965], F)*a; al[:] = np.maximum(al, ha)
for i, cx in enumerate(CX): pod(cx, (.10, 0., -.10)[i])
# ---------------------------------------------------------------- a soft shoulder that ends at 0.34, then sRGB
img = np.clip(img, 0, None)*1.7; knee, topv = .17, .34; img = np.where(img > knee, knee+(topv-knee)*(1-np.exp(-(img-knee)/(topv-knee))), img)
small = cv2.resize(img.astype(F), (W, H), interpolation=cv2.INTER_AREA); al = cv2.resize(alpha.astype(F), (W, H), interpolation=cv2.INTER_AREA)
Y = small@np.array([.2126, .7152, .0722], F); gs = cv2.resize((g < 0).astype(F), (W, H), interpolation=cv2.INTER_AREA); lit = Y[(al > .5) & (gs > .5)]
print('lit parts: median %.3f  p95 %.3f  max %.3f' % (np.median(lit), np.percentile(lit, 95), lit.max()))
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 1e-9, None)**(1/2.4)-.055); un = small/np.maximum(al, 1e-3)[..., None]
cv2.imwrite(OUT, np.clip(np.dstack([enc(np.clip(un, 0, 1))[..., ::-1]*255+rng.uniform(-.5, .5, un.shape), al*255]), 0, 255).round().astype(np.uint8))
if FACE == 'black':    # what the cover glass mirrors: a soft window high on the left that fades out, cut off by the hood's shade
    X, Yv = np.meshgrid(X0+np.arange(W)+.5, Y0+np.arange(H)+.5); gi = cv2.resize(np.clip(g/2., 0, 1), (W, H), interpolation=cv2.INTER_AREA); sh = sm(16, 62, Yv-(1700+.379*np.clip(np.abs(X-1920)-343, 0, None)))
    s = X+.42*(Yv-1700); L = (.0125*np.exp(-((s-1580)/120)**2)*(1-sm(1800, 2010, Yv))+.0050*np.exp(-((s-1800)/70)**2)*(1-sm(1760, 1930, Yv))+.0035*np.exp(-((s-2420)/90)**2)*(1-sm(1800, 1990, Yv)))*sh*gi
    v = enc(L); cv2.imwrite('glass.png', np.dstack([np.full((H, W, 3), (255, 247, 238), np.uint8), np.clip(v*255+rng.uniform(-.5, .5, v.shape), 0, 255).round().astype(np.uint8)]))

    sp = cv2.resize((spill*1.7).astype(F), (W, H), interpolation=cv2.INTER_AREA); v = np.clip(enc(sp)*255+rng.uniform(-.5, .5, sp.shape), 0, 255).round().astype(np.uint8)
    for lamp, rgb in dict(pink=(255, 62, 114), white=(255, 250, 244), amber=(255, 150, 40)).items(): cv2.imwrite(f'spill_{lamp}.png', np.dstack([np.full((H, W, 3), rgb[::-1], np.uint8), v]))     # live in the game: follows the ring's level and colour
