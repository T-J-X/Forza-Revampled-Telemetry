"""ZNismoSport board R5: paints the three hooded pods and the dash top they stand on.
Shapes from ref_01 (every size in R, the ring's outer radius), light as in TJX's film: low, from one side, with falloff.
Static hardware: p95 <= 0.20, no pixel over 0.35 (linear). Not a repo file.  usage: zn_hw_r5.py OUT.png [black|white]"""
import sys, numpy as np, cv2
OUT = sys.argv[1]; FACE = sys.argv[2] if len(sys.argv) > 2 else 'black'
F = np.float32; SS = 4; X0, Y0, W, H = 1400, 1505, 1040, 205    # the picture's place on the 3840 x 2160 board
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

def shade(n, albedo, f0, rough, s, dx=0., ambient=.030):
    """rough: how much a lamp loses; s: how wide the finish spreads it (radians)"""
    nz = np.clip(n[..., 2], 0, 1); r = np.stack([2*nz*n[..., 0], 2*nz*n[..., 1], 2*nz*nz-1], -1); k = 1/(1+3*rough)
    sp = box(r, (-.50+dx, .80, .42), .34, .15, s, 9.5*k, .22) + box(r, (.20+dx, .88, -.42), 1.1, .10, s, 2.4*k) + box(r, (.90+dx, .05, .42), .10, .5, s, .55*k)
    sp += ambient*(.7+1.3*np.clip(r[..., 1], 0, 1))
    K = np.array([-.46+dx, .72, .52], F); K /= np.linalg.norm(K)
    df = np.clip((n@K+.18)/1.18, 0, 1)**1.6*1.7+.07+.10*np.clip(n[..., 1], 0, 1)
    return albedo*df+(f0+(1-f0)*(1-nz)**5*(1-rough)**1.5)*sp

def grain(shape, a, b, amp):
    g = blur(rng.standard_normal(shape, F), a)-blur(rng.standard_normal(shape, F), b); g /= g.std()
    return np.gradient(g, axis=1)*amp, -np.gradient(g, axis=0)*amp
tilt = lambda n, gx, gy: norm(np.stack([n[..., 0]+gx, n[..., 1]+gy, n[..., 2]], -1))

# ---------------------------------------------------------------- the dash top the pods stand on (seen a little from above)
yy, xx = np.mgrid[0:H*SS, 0:W*SS].astype(F); xx = X0+(xx+.5)/SS; yy = Y0+(yy+.5)/SS
top, front = CY-.80*R+78*((xx-1920)/480)**2, 1688.0; v = np.clip((yy-top)/(front-top), 0, 1.6)
ang = np.radians(60-16*v-30*sm(.84, 1.0, v)-58*sm(1.0, 1.12, v))
n = np.stack([np.zeros_like(xx), np.sin(ang), np.cos(ang)], -1).astype(F)
gx, gy = grain(xx.shape, 1.5, 4.4, .42); hx, hy = grain(xx.shape, 5., 14., .30); per = .35+.65*v
n = tilt(n, gx+hx, (gy+hy)*per)
pad = shade(n, .038, .040, .55, .60)*(1+.10*blur(rng.standard_normal(xx.shape, F), 60)*150)
ends = sm(1410, 1690, xx)*sm(2430, 2150, xx); light = (.16+.99*np.exp(-((xx-1800)/235.)**2))*(.02+.98*sm(top, top+66, yy))
pad *= light*ends*(1-.97*sm(front+2, front+11, yy)); A = sm(front+14, front+8, yy)*ends*sm(top, top+26, yy)
img = np.repeat((pad*A)[..., None], 3, 2)*np.array([1.0, .985, .965], F); alpha = A.copy()
# ---------------------------------------------------------------- the pods, each in its own patch
def pod(cx, dx):
    i0, i1 = int((cx-1.45*R-X0)*SS), int((cx+1.45*R-X0)*SS); sl = np.s_[:, i0:i1]; X, Yp = xx[sl], yy[sl]
    x = (X-cx)/R; y = -(Yp-CY)/R; r = np.hypot(x, y); ex, ey = x/np.maximum(r, 1e-4), y/np.maximum(r, 1e-4)
    im, al = img[sl], alpha[sl]
    # its shadow on the dash top: tight where they touch, wide to the lower right, away from the key
    sh = (1-.94*np.exp(-np.clip(r-1.055, 0, None)/.07))*(1-.78*np.exp(-np.clip(np.hypot(x-.13, y+.06)-1.06, 0, None)**2/.035))
    im *= np.clip(sh, .02, 1)[..., None]
    s = np.zeros_like(r); alb = np.full_like(r, .010); f0 = np.full_like(r, .04); ro = np.full_like(r, .55); sp = np.full_like(r, .6); oc = np.ones_like(r)
    def zone(a, b, sa, sb, al_, f, rg, spread, o=1.):
        q = (r >= a) & (r < b); t = np.clip((r-a)/(b-a), 0, 1)[q]
        s[q] = sa+(sb-sa)*t; alb[q] = al_; f0[q] = f; ro[q] = rg; sp[q] = spread; oc[q] = o
    zone(1.0, 1.055, -2.2, -4.5, .008, .04, .40, .4, .6)
    zone(.950, 1.0, -.55, -.95, .016, .26, .30, .30)
    zone(.926, .950, .62, -.55, .024, .60, .05, .34, 2.6)       # the turned edge: one thin line of light
    zone(.812, .926, .76, .62, .016, .215, .30, .26)            # satin funnel
    zone(.792, .812, 0, 0, .001, .0, .6, .6, .02)               # black groove
    zone(.774, .792, -1.6, -.9, .010, .05, .30, .3)
    zone(.754, .774, -.7, .75, .012, .085, .10, .30, 1.7)       # thin light on the step's lip
    zone(.668, .754, .95, .80, .016, .070, .40, .36)            # step, stippled dark plastic
    zone(.652, .668, 1.9, 1.2, .006, .04, .45, .4, .3)
    rh = .216; q = r < rh; s[q] = (-(r/rh)**4.5*2.4-.03*r/rh)[q]; alb[q] = .008; f0[q] = .050; ro[q] = .30; sp[q] = .34
    nn = norm(np.stack([-s*ex, -s*ey, np.ones_like(r)], -1))
    gx, gy = grain(r.shape, 1.1, 2.6, .10); w = np.where((r > .668) & (r < .754), 3.2, np.where((r > rh) & (r < .652), .35, 0)).astype(F); nn = tilt(nn, gx*w, gy*w)
    lathe = blur(rng.standard_normal((1, 4096), F), 1.1)[0][np.clip((r*2600).astype(int), 0, 4095)]*.13*((r > .812) & (r < 1.0))
    c = shade(nn, alb, f0, ro, sp, dx)*(1+lathe)*oc
    # what the hood keeps the light from: strong on the deep face and the step, weaker on the ring
    lip = .935*np.clip(1-np.abs(np.clip(x, -1.039, 1.039)/1.04)**2.35, 0, 1)**(1/2.35)
    depth = np.where(r > .81, .60, np.where(r > .66, .74, .86)); vis = .05+.95*sm(.20, 1.18, (lip-y)/depth)
    wall = 1-.6*np.exp(-np.clip(.660-r, 0, None)/.05)*(r < .66)
    hub = 1-.82*np.exp(-np.clip(np.hypot(x-.05, y+.06)-rh, 0, None)**2/.0045)*((r >= rh) & (r < .652))
    c *= vis*wall*hub; col = np.repeat(c[..., None], 3, 2)*np.where(((r > .81) & (r < 1.0))[..., None], np.array([1., .985, .955], F), np.array([1., .99, .985], F))
    if FACE == 'white':
        m = ((r < .652) & (r >= rh))[..., None]; col = np.where(m, (.165*(.35+.65*vis)*wall*(.45+.55*hub))[..., None]*np.array([1., .985, .95], F), col)
    a = sm(1.061, 1.049, r)[..., None]; im[:] = im*(1-a)+col*a; al[:] = np.maximum(al, a[..., 0])
    # the hood: a thick shell, open below, ending at 9:30 and 2:30
    yc = np.clip(y, 1e-4, None); fi = np.abs(x/1.04)**2.35+(yc/.935)**2.35; fo = np.abs(x/1.12)**1.85+(yc/1.20)**1.85
    di, do = np.clip(fi-1, 0, None), np.clip(1-fo, 0, None); t = di/(di+do*1.9+1e-5)
    gX, gY = np.sign(x)*np.abs(x/1.08)**1.1/1.08, (yc/1.06)**1.1/1.06; g = np.maximum(np.hypot(gX, gY), 1e-4); ox, oy = gX/g, gY/g
    an = np.radians(np.interp(t, [0, .05, .12, .24, .42, .72, 1.], [-65, -30, 0, 27, 44, 60, 80])).astype(F)
    hn = norm(np.stack([np.sin(an)*ox, np.sin(an)*oy, np.cos(an)], -1)); gx, gy = grain(r.shape, 1.0, 2.7, .21); hn = tilt(hn, gx, gy)
    hc = shade(hn, .021, .105, .34, .42, dx); end = .285+.02*np.sign(x); hc *= .22+.78*sm(end-.03, end+.42, y)
    ha = sm(.988, 1.012, fi)*sm(1.012, .988, fo)*sm(end-.022, end+.022, y+.10*np.clip(t-.5, 0, 1)); a = ha[..., None]
    im[:] = im*(1-a)+hc[..., None]*np.array([1., .985, .965], F)*a; al[:] = np.maximum(al, ha)
for i, cx in enumerate(CX): pod(cx, (.10, 0., -.10)[i])
# ---------------------------------------------------------------- a soft shoulder that ends at 0.34, then sRGB
img = np.clip(img, 0, None); knee, topv = .17, .34; img = np.where(img > knee, knee+(topv-knee)*(1-np.exp(-(img-knee)/(topv-knee))), img)
small = cv2.resize(img.astype(F), (W, H), interpolation=cv2.INTER_AREA); al = cv2.resize(alpha.astype(F), (W, H), interpolation=cv2.INTER_AREA)
Y = small@np.array([.2126, .7152, .0722], F); lit = Y[al > .5]; print('lit parts: median %.3f  p95 %.3f  max %.3f' % (np.median(lit), np.percentile(lit, 95), lit.max()))
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 1e-9, None)**(1/2.4)-.055); un = small/np.maximum(al, 1e-3)[..., None]
cv2.imwrite(OUT, np.clip(np.dstack([enc(np.clip(un, 0, 1))[..., ::-1]*255+rng.uniform(-.5, .5, un.shape), al*255]), 0, 255).round().astype(np.uint8))
