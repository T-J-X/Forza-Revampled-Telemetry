# Builds the parameter file for the look-dev harness.
import json, math, sys, pathlib
HERE = pathlib.Path(__file__).parent
K = 820.0 / 3.0                              # model px per metre (cockpit, front pens)
STEEL = [0.672, 0.637, 0.585]
STEPS = 9
def m(kind, name, **kw): return dict(kind=kind, name=name, **kw)
SOOT = r'D:\FH6\dashes\tread_seismograph\masters\comfyui\tread_seismograph_soot_a.png'
mats = [
    m('turned', 'turned_steel', color=[0.60, 0.585, 0.56], rough=0.24, aniso=0.78, grain=0.45),
    m('turned', 'straw_axle', color=[0.74, 0.60, 0.40], rough=0.20, aniso=0.78, grain=0.35),
    m('turned', 'ground_rod', color=STEEL, rough=0.13, aniso=0.45, grain=0.30, bump=0.10),
    m('metal', 'knee', color=[0.80, 0.79, 0.77], rough=0.12, finish='polished'),
    m('turned', 'pen_alu', color=[0.86, 0.87, 0.89], rough=0.30, aniso=0.4, grain=0.35, bump=0.08),
    m('metal', 'needle', color=[0.86, 0.87, 0.89], rough=0.60, finish='bead', grain=0.5),
    m('metal', 'edge', color=[0.70, 0.70, 0.70], rough=0.16, finish='polished'),
    m('metal', 'edge_dark', color=[0.30, 0.30, 0.325], rough=0.17, finish='polished'),
    m('metal', 'bright', color=[0.72, 0.72, 0.72], rough=0.20, finish='polished'),
    m('metal', 'black_iron', color=[0.085, 0.086, 0.094], rough=0.40, finish='bead', grain=0.8),
    m('metal', 'black_box', color=[0.10, 0.101, 0.112], rough=0.36, finish='bead', grain=0.8),
    m('metal', 'cast', color=[0.46, 0.465, 0.48], rough=0.36, finish='bead', grain=0.5),
    m('metal', 'pocket', color=[0.10, 0.10, 0.11], rough=0.45, finish='bead', grain=0.9),
    m('metal', 'brushed_cover', color=[0.40, 0.405, 0.42], rough=0.32, finish='linear', aniso=0.8, grain=0.5),
    m('metal', 'spun_ring', color=[0.50, 0.505, 0.52], rough=0.24, finish='spun', aniso=0.85, grain=0.4),
    m('metal', 'ledge', color=[0.16, 0.165, 0.18], rough=0.34, finish='bead', grain=0.5),
    m('glass', 'lens', color=[1.0, 1.0, 1.0], rough=0.0, ior=1.52),
    m('emission', 'lamp_white', color=[1.0, 0.95, 0.92], emit_strength=9.0),
    m('dielectric', 'void', color=[0.0015, 0.0015, 0.0017], rough=0.8, spec=0.1),
    m('dielectric', 'paper_core', color=[0.40, 0.355, 0.285], rough=0.7, spec=0.2),
]
for i in range(4):
    mats.append(m('smoked', 'smoked%d' % i, seed=11.0 * i + 1.0, rough=0.55, spec=0.5, coat=0.35, coat_rough=0.40))
lights = [
    # Hard key, upper left, in front: chamfers, flange rims, the shadows.
    dict(name='key', at=[-1500, -1500, 1500], size=[420, 420], power=1.5, color=[1.0, 0.97, 0.92]),
    # A long strip over the row: the line of light on every rod, drum and rim. It ends on the rod.
    dict(name='strip', at=[-250, -1150, 520], size=[2300, 90], power=1.06, color=[1.0, 0.99, 0.97]),
    # Overhead sky: the body of every top and shoulder.
    dict(name='sky', at=[0, -1500, 100], size=[3600, 1100], power=0.54, color=[0.97, 0.98, 1.0]),
    # Behind the far end, over the horizon: top faces and the paper's sheen.
    dict(name='back', at=[0, -760, -2700], aim=[0, 206, -300], size=[3000, 330], power=1.0, color=[0.90, 0.95, 1.0]),
    # Surround: broad soft cards left, right and in front, 30 degrees up, for the flat faces.
    dict(name='front', at=[-300, -900, 2000], size=[2600, 1100], power=0.63),
    dict(name='left', at=[-2300, -900, 500], size=[1500, 1100], power=0.2, color=[0.95, 0.97, 1.0]),
    dict(name='right', at=[2300, -900, 500], size=[1500, 1100], power=0.23, color=[0.95, 0.97, 1.0]),
    # Cool strip low on the right: the far side of every edge.
    dict(name='rim', at=[1700, 120, 700], size=[90, 1300], power=1.54, color=[0.82, 0.91, 1.0]),
    # Low front strip: the underside of the drums, as a light table would.
    dict(name='under', at=[200, 1000, 900], size=[2400, 90], power=0.91, color=[0.85, 0.92, 1.0]),
]
GROUND, AXLE_Y, ROD_Y = 206.0, 217.0, 171.0
LANE, WHEELBASE = {'front': 2.0 * K, 'rear': 0.9 * K}, 2.6 * K
HOOD_Z = 3.15                                # hood: the front pens sit 3.15 m away, so the row fits its envelope
views = {
    'cockpit': dict(x=-720, y=-320, w=1440, h=560, f=820.0, yh=-122.0, eye_px=1.2 * K, dist_px=3.0 * K),
    'hood': dict(x=-880, y=-220, w=1760, h=400, f=900.0, yh=-112.0, eye_px=0.9 * K, dist_px=HOOD_Z * K),
    # The binnacle box: the cockpit's machine at COMPACT of its size, so only the rail is its own.
    'compact': dict(x=-600, y=-270, w=1200, h=540, f=820.0 * 0.88, yh=-62.0, eye_px=1.2 * K, dist_px=3.0 * K),
}
rpm = {'cockpit': dict(x0=-612.0, x1=-96.0, line=-206.0, rail=-188.0, u=1.0, stop_h=40.0, head_h=30.0, steps=STEPS),
       'hood': dict(x0=-760.0, x1=-78.0, line=-164.0, rail=-150.0, u=1.0, stop_h=32.0, head_h=26.0, steps=STEPS),
       'compact': dict(x0=-556.0, x1=-128.0, line=-183.0, rail=-154.0, u=1.6, stop_h=34.0, head_h=26.0, steps=STEPS)}
def proj(v, x, y, z):
    V = views[v]; d = V['dist_px'] - z
    return V['f'] * x / d, V['yh'] + V['f'] * (y - (GROUND - V['eye_px'])) / d
def rect(v, xs, ys, zs, pad=3):
    """The even screen rect round a box in the model, kept inside the view's envelope."""
    import itertools
    q = [proj(v, *c) for c in itertools.product(xs, ys, zs)]
    V = views[v]
    x0 = max(math.floor(min(c[0] for c in q)) - pad, V['x']); x1 = min(math.ceil(max(c[0] for c in q)) + pad, V['x'] + V['w'])
    y0 = max(math.floor(min(c[1] for c in q)) - pad, V['y']); y1 = min(math.ceil(max(c[1] for c in q)) + pad, V['y'] + V['h'])
    return [x0, y0, x1 - x0, y1 - y0]
PENS = ['front_pen*', 'rear_pen*']
RPM = ['rpm_*', 'stylus_*']
def machine(v, s, swing, poses):
    js = []
    far = -34000.0
    w = LANE['front'] + 61.0
    js.append(dict(s, name='belts_' + v, layers=['belts', 'lip'], hide=PENS + RPM, rect=rect(v, (-w, w), (GROUND,), (5.0, far))))
    for r, z in (('rear', -WHEELBASE), ('front', 0.0)):
        e = LANE[r] + 95.0
        js.append(dict(s, name='row_%s_%s' % (r, v), layers=[r, r + '_wrap', r + '_flangeL', r + '_flangeR'], hide=PENS + RPM + ['lip'],
                       rect=rect(v, (-e, e), (ROD_Y - 10.0, AXLE_Y + 13.0), (z - 13.0, z + 16.0)), swing=list(swing)))
    for r, z in (('rear', -WHEELBASE), ('front', 0.0)):
        for side, sg in (('L', -1.0), ('R', 1.0)):
            X = sg * LANE[r]
            js.append(dict(s, name='spun_%s%s_%s' % (r, side, v), layers=[r + '_flange' + side], hide=PENS + RPM + ['lip'], spin=True,
                           rect=rect(v, (X - sg * 60.0, X - sg * 72.0), (AXLE_Y - 13.4, AXLE_Y + 13.4), (z - 13.4, z + 13.4))))
            n = r + '_pen' + side
            for i in poses:
                bars = [n + '_bar%d' % j for j in range(3) if j != i]
                js.append(dict(s, name='pen_%s%s_%d_%s' % (r, side, i, v), layers=[n, n + '_bar%d' % i], hide=[q for q in ('front_penL*', 'front_penR*', 'rear_penL*', 'rear_penR*') if q[:-1] != n] + bars + RPM + ['lip'],
                               rect=rect(v, (X - 21.5, X + 21.5), (ROD_Y - 26.0, GROUND + 1.0), (z - 14.0, z + 16.0))))
    return js
def jobs(scale=2, swing=(0.0,), views_=('cockpit',), poses=(0, 1, 2)):
    js = []
    for v in views_:
        s = dict(view=v, scale=scale, swing=[0.0])
        if v != 'compact':
            js += machine(v, s, swing, poses)
        R, u = rpm[v], rpm[v]['u']
        px = lambda n: math.ceil(n * u)
        top = math.floor(R['line'] - R['stop_h'] * u / 2) - 4
        r = [math.floor(R['x0'] - 22 * u), top, math.ceil(R['x1'] - R['x0']) + px(48), math.ceil(R['rail'] + 14 * u) - top]
        js.append(dict(s, name='rpm_' + v, layers=['rpm_' + v, 'rpm_%s_lens' % v], hide=['stylus_*', 'rpm_%s_lamp' % v] + PENS, rect=r))
        js.append(dict(s, name='stop_lit_' + v, layers=['rpm_' + v, 'rpm_%s_lens' % v, 'rpm_%s_lamp' % v], hide=['stylus_*'] + PENS,
                       rect=[math.floor(R['x1'] + 2 * u), top, px(24), px(R['stop_h']) + 8], lamps=True))
        for i in range(STEPS):
            x = R['x0'] + (R['x1'] - R['x0']) * i / (STEPS - 1)
            n = 'stylus_%s_%d' % (v, i)
            t = math.floor(R['line'] - R['head_h'] * u / 2) - 5
            q = [round(x) - px(24), t, 2 * px(24), math.ceil(R['rail'] + 14 * u) - t]
            js.append(dict(s, name=n, layers=[n, n + '_glass'], hide=['stylus_*', 'rpm_*'] + PENS, rect=q))
            if i == STEPS // 2:
                js.append(dict(s, name='head_lit_' + v, layers=[n, n + '_glass', n + '_lamp'], hide=['stylus_*', 'rpm_*'] + PENS, rect=q, lamps=True))
    return js
p = dict(out=str(HERE / 'out'), seed=0, samples=384, denoise=False, groups_exr=True, exposure=-3.0, hdri=0.07, hdri_rot=-135.0,
         rpm=rpm, wheelbase_px=WHEELBASE, lane_front_px=LANE['front'], lane_rear_px=LANE['rear'],
         materials=mats, lights=lights, views=views, jobs=jobs(views_=('cockpit', 'hood', 'compact'), poses=(0, 1, 2)))
if __name__ == '__main__':
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / 'p.json'
    out.write_text(json.dumps(p, indent=1), encoding='utf-8')
    print(out)
