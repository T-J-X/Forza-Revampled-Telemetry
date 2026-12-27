# The cell body: a pyramidal soma. Its flanks run up straight, hollow, into the trunk, and its corners
# are drawn out into the roots. Half widths of its
# outline (left, right) against y, and the five roots joined to it as round cones
# ((x, y, r) to (x, y, r)).
BODY_Y = [-112, -100, -88, -76, -64, -52, -40, -28, -14, 0, 20, 44, 70, 100, 130, 156, 178, 192, 200, 204]
BODY_L = [21.4, 21.5, 22.4, 24.6, 28.2, 33.0, 39.0, 46.0, 55.0, 64.5, 78, 92, 106, 120, 131, 134, 124, 96, 58, 0]
BODY_R = [21.4, 21.5, 22.2, 24.2, 27.6, 32.2, 38.0, 45.0, 54.0, 63.5, 77, 91, 104, 117, 127, 131, 122, 96, 58, 0]
ROOTS = [
    ((-80, 150, 38), (-168, 191, 19.5)),  # lower left corner
    ((-88, 86, 20), (-128, 68, 10.5)),    # left flank
    ((84, 152, 34), (156, 181, 14.5)),    # lower right corner: the axon hillock
    ((86, 68, 19), (122, 45, 9.5)),       # right flank
    ((-28, 176, 22), (-50, 208, 11)),     # under
]


def axis(y):
    """The middle line: straight up through the body, then along the trunk to its fork."""
    t = max(0.0, min(1.0, (y + 60) / 90))
    t = t * t * (3 - 2 * t)
    u = max(0.0, min(1.0, (-56 - y) / 56))
    return -7.0 * (1 - t) - 6.0 * u * u * (3 - 2 * u) * 0.35 - 6.0 * u * 0.65


def table(widths):
    """The outline every half px, smoothed three times, its two ends kept."""
    ys = [BODY_Y[0] + 0.5 * i for i in range(int((BODY_Y[-1] - BODY_Y[0]) * 2) + 1)]
    out = []
    for y in ys:
        k = max(i for i in range(len(BODY_Y) - 1) if BODY_Y[i] <= y) if y < BODY_Y[-1] else len(BODY_Y) - 2
        t = (y - BODY_Y[k]) / (BODY_Y[k + 1] - BODY_Y[k])
        out.append(widths[k] + (widths[k + 1] - widths[k]) * t)
    for _ in range(3):
        s = out[:]
        for i in range(1, len(out) - 1):
            r = min(10, i, len(out) - 1 - i)
            s[i] = sum(out[i - r:i + r + 1]) / (2 * r + 1)
        out = s
    return ys, out


TAB_Y, TAB_L = table(BODY_L)
_, TAB_R = table(BODY_R)


def half_width(y, left):
    """Half width of the body at `y` (px)."""
    tab = TAB_L if left else TAB_R
    i = (y - TAB_Y[0]) * 2
    if i <= 0:
        return tab[0]
    if i >= len(tab) - 1:
        return 0.01
    k = int(i)
    return max(0.01, tab[k] + (tab[k + 1] - tab[k]) * (i - k))
