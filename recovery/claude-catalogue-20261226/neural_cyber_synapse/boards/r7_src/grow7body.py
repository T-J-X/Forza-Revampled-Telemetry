"""The cell body: a pyramidal soma whose flanks run up, hollow, into the trunk (scratch).

Half widths of the outline against y (local px, y down), left and right, and the depth. The
roots are round cones joined to it smoothly.
"""
import math
YS = [-112, -100, -88, -76, -64, -52, -40, -28, -14, 0, 20, 44, 70, 100, 130, 156, 178, 196, 208, 214]
WL = [11.2, 11.0, 11.2, 12.0, 14.0, 17.8, 24, 34, 51, 70, 92, 110, 122, 131, 134, 127, 109, 80, 45, 0]
WR = [11.2, 11.0, 11.2, 12.0, 13.8, 17.2, 23, 32, 47, 65, 88, 107, 121, 129, 131, 126, 112, 86, 50, 0]
CORE = (0.0, 112.0, 134.0, 102.0)
CONES = [((-84, 142, 22), (-128, 158, 12.5)),   # lower left root
         ((-100, 96, 16), (-131, 88, 8.6)),     # left root
         ((86, 146, 20), (113, 166, 10.0)),     # axon hillock, lower right
         ((98, 84, 15), (122, 66, 7.6)),        # right root
         ((-50, 176, 18), (-67, 201, 8.6))]     # under root
def axis(y):
    """The middle line: straight up through the body, then along the trunk to its fork."""
    t = max(0.0, min(1.0, (y+60)/90)); t = t*t*(3-2*t); u = max(0.0, min(1.0, (-56-y)/56))
    return -7.0*(1-t)-6.0*u*u*(3-2*u)*.35-6.0*u*.65
def _tab(W):
    n = [YS[0]+.5*i for i in range(int((YS[-1]-YS[0])*2)+1)]; out = []
    for y in n:
        k = max(i for i in range(len(YS)-1) if YS[i] <= y) if y < YS[-1] else len(YS)-2
        t = (y-YS[k])/(YS[k+1]-YS[k]); out.append(W[k]+(W[k+1]-W[k])*t)
    # smooth, keeping the two ends
    for _ in range(3):
        s = out[:]
        for i in range(1, len(out)-1):
            r = min(10, i, len(out)-1-i); s[i] = sum(out[i-r:i+r+1])/(2*r+1)
        out = s
    return n, out
TY, TL = _tab(WL); _, TR = _tab(WR)
def width(y, left):
    T = TL if left else TR; i = (y-TY[0])*2
    if i <= 0: return T[0]
    if i >= len(T)-1: return 0.01
    k = int(i); return max(.01, T[k]+(T[k+1]-T[k])*(i-k))
def smin(a, b, k):
    h = max(k-abs(a-b), 0.0)/k
    return min(a, b) - h*h*k*.25
def cone(px, py, a, b):
    ax, ay, ra = a; bx, by, rb = b
    vx, vy = bx-ax, by-ay; L2 = vx*vx+vy*vy
    t = max(0.0, min(1.0, ((px-ax)*vx+(py-ay)*vy)/L2))
    return math.hypot(px-(ax+vx*t), py-(ay+vy*t)) - (ra+(rb-ra)*t)
def sdf(x, y):
    """Signed distance to the outline, good near the edge."""
    c = axis(y); left = x < c; e = 1.0
    w = width(y, left); s = (width(y+e, left)-width(y-e, left))/(2*e)
    d = (abs(x-c)-w)/math.sqrt(1+s*s)
    if y > TY[-1]: d = max(d, math.hypot(x, y-TY[-1]))
    if y < TY[0]: d = math.hypot(x-c, y-TY[0])-TL[0]
    for a, b in CONES: d = smin(d, cone(x, y, a, b), 20.0)
    return d
def outline(step=2.0):
    """The body's edge from the trunk down the right side and up the left (roots left out)."""
    r = []; l = []; y = -62.0
    while y < TY[-1]-.2:
        r.append((axis(y)+width(y, False), y)); l.append((axis(y)-width(y, True), y)); y += step if y < 196 else .5
    return r+[(axis(TY[-1]), TY[-1])]+l[::-1]
