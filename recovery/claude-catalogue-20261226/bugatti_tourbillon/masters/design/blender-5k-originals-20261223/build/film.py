"""film.py JOB.json: runs the film's own scene file as it is (read only on E:), then takes the shots named in the job. Every shot is linear EXR; the film's picture is that times 2^-3."""
import bpy, sys, json, os, math, time
JOB = json.load(open(sys.argv[sys.argv.index('--') + 1], encoding='utf-8')); OUTDIR = JOB['out']; os.makedirs(OUTDIR, exist_ok=True)
SRC = 'E:/SimDash-r05-Finish/r05F/pipeline/source/'
ns = {'__name__': '__main__'}; t0 = time.time()
exec(compile(open(SRC + 'scene_geometry.py', 'rb').read(), 'scene_geometry.py', 'exec'), ns)
sc, cam, LAYER, RUBY = ns['sc'], ns['cam'], ns['LAYER'], ns['RUBY']; print('[film] scene built in', round(time.time() - t0, 1), 's', flush=True)
em = [n for n in ns['fig'].data.materials[0].node_tree.nodes if n.type == 'EMISSION'][0]
# The ninth stone, on the cock at 12 o'clock: the film's own stone in magenta, as al-0900 shows it.
seat = [p for p in ns['EX'][3]['parts'] if p['name'] == 'jewel12_seat'][0]
before = set(LAYER[4].children); ns['ruby']((seat['loc'][0], seat['loc'][1]), JOB.get('r12', 6.6), seat['loc'][2] + JOB.get('up12', .03)); top = [o for o in LAYER[4].children if o not in before]
b12 = RUBY.pop(); ns['setin'](b12, 'Base Color', (.42, .004, .13)); ns['setin'](b12, 'Emission Color', (1., .006, .30))
# The four small needles of the left dial: `hand_sub` of our recipe of that day (ec65a6fa): a faceted blade with a cream tip and a polished dome.
MT = ns['MATS']; lume, _, lb = ns['principled']('lume'); ns['setin'](lb, 'Base Color', (.95, .90, .78)); ns['setin'](lb, 'Roughness', .55); MT['lume'] = lume; MT['needle_wall'] = MT.get('wall') or MT['gunmetal']
def blade(base, tip, hw, widest, ridge):
    at = lambda q: (base + (tip - base) * q) * .01; w = min(max(widest, .05), .9); yw, ys = at(w), at(w * .35); hw *= .01; ridge *= .01
    v = [(0, at(1), 0), (-hw, yw, 0), (0, yw, ridge), (hw, yw, 0), (0, at(0), 0), (-hw * .75, ys, 0), (hw * .75, ys, 0), (0, ys, ridge * .8)]
    return dict(verts=v, faces=[[0, 2, 1], [0, 3, 2], [1, 2, 7, 5], [2, 3, 6, 7], [5, 7, 4], [7, 6, 4], [0, 1, 5, 4, 6, 3]], fmats=[0, 0, 0, 0, 0, 0, 2], smooth=False, type='mesh', rot=0.)
sub = 57.; ln, tl, wd = .8 * sub, .12 * sub, 3.5; rg = max(wd * .3, .8); cr, ch = max(wd * .9, 3.), 1.5; RS = (cr * cr + ch * ch) / (2 * ch)
NEEDLE = [dict(blade(-tl, ln, wd * .5, .18, rg), name='sub_blade', loc=[0, 0, .02], mats=['hand_steel', 'lume', 'needle_wall']),
          dict(blade(.5 * sub, ln - 1., wd * .36, .1, rg * .5), name='sub_tip', loc=[0, 0, .02 + rg * .006], mats=['lume', 'lume', 'needle_wall']),
          dict(type='lathe', name='sub_cap', loc=[0, 0, .02 + rg * .01], rot=0., segs=96, mats=['anglage_polished', 'anglage_polished'],
               profile=[[cr * .01 * q / 12, (math.sqrt(RS * RS - (cr * q / 12) ** 2) - (RS - ch)) * .01, 0, False] for q in range(13)] + [[cr * .01, -.01, 1, True]])]
ns['SP']['needle'] = {'parts': NEEDLE}
SUB = {}; faces = {p['name']: p for p in ns['EX'][2]['parts']}
for n, i in (('front', 0), ('rear', 0), ('boost', 1), ('fuel', 2)):
    l = faces['sub%d_face' % i]['loc']; SUB[n] = ns['sprite']('needle', (l[0], l[1]), l[2] + (.05 if n == 'rear' else .035), 6)
GROUP = {'subs': list(SUB.values()), 'front': [SUB['front']], 'rear': [SUB['rear']], 'boost': [SUB['boost']], 'fuel': [SUB['fuel']], 'hands': [LAYER[6]], 'figures': [LAYER[7]], 'wheels': ns['WHEELS'] + [ns['CW']] + ns['WR'], 'speed': [ns['H_SPD']], 'rpm': [ns['H_RPM']], 'power': [ns['H_PW']], 'torque': [ns['H_TQ']],
         'hub': [e for e in LAYER[6].children if e.name.startswith('hub_cap')], 'stone12': top, 'rubies': [o for o in LAYER[4].children_recursive if o.name.startswith('ruby')]}
for i in range(6): GROUP['layer%d' % i] = [LAYER[i]]
def meshes(names):
    s = set()
    for n in names:
        for e in GROUP[n]:
            for o in [e] + list(e.children_recursive):
                if o.type == 'MESH': s.add(o)
    return s
ALL = [o for o in sc.objects if o.type == 'MESH']
# The lamps: `lamps` of a shot names each lamp's share of its stock energy (absent = off, no `lamps` = all as they stand); `near` takes them at the recipe's own distance and size (a 2.2nd).
LAMP = {o.name: o for o in sc.objects if o.type == 'LIGHT'}; STOCK = {n: (tuple(o.location), o.data.energy, o.data.size, getattr(o.data, 'size_y', 0.)) for n, o in LAMP.items()}
AIM = {l['name']: l['target'] for l in ns['r']['lights']}; BG = [n for n in sc.world.node_tree.nodes if n.type == 'BACKGROUND']; SKY = [n.inputs['Strength'].default_value for n in BG]
print('[film] lamps', {n: (round(v[1]), round(v[2], 1)) for n, v in STOCK.items()}, 'sky', SKY, flush=True)
MAT0 = {n: o.matrix_world.copy() for n, o in LAMP.items()} if not bpy.context.view_layer.update() else {}
def turned(n, az=None, el=None):
    """the stock lamp `n` swung round what it lights: to azimuth `az` (degrees clockwise from 12 o'clock) and height `el`, at its own distance"""
    V, R = ns['Vector'], ns['Matrix'].Rotation; g = V(AIM.get(n, (0, 0, 0))); v = MAT0[n].translation - g; a0, e0 = math.atan2(v.x, v.y), math.atan2(v.z, math.hypot(v.x, v.y))
    a1 = a0 if az is None else math.radians(az); e1 = e0 if el is None else math.radians(el); side = V((math.cos(a0), -math.sin(a0), 0)); T = ns['Matrix'].Translation
    return T(g) @ R(-(a1 - a0), 4, 'Z') @ R(e1 - e0, 4, side) @ T(-g) @ MAT0[n]
DOME = None
def dome(p):
    """one soft square lamp at azimuth `az` (degrees clockwise from 12 o'clock, as on the screen) and height `el`, `dist` away, `size` wide"""
    global DOME
    if DOME is None:
        ns['area_light']('dome', (0, 0, 60), (0, 0, 0), 20., 1.); DOME = [o for o in sc.objects if o.type == 'LIGHT' and o.name not in STOCK][0]
    DOME.hide_render = p is None
    if p is None: return
    a, e, D = math.radians(p['az']), math.radians(p['el']), p.get('dist', 62.); v = ns['Vector']((math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e))); DOME.location = ns['Vector']((0, .4, 0)) + v * D
    DOME.rotation_euler = (-v).to_track_quat('-Z', 'Y').to_euler(); DOME.data.size = p.get('size', 22.); DOME.data.energy = p.get('energy', 14573.)
    if hasattr(DOME.data, 'size_y'): DOME.data.size_y = DOME.data.size
def light(d):
    if DOME is not None or d.get('dome'): dome(d.get('dome'))
    turn = d.get('turn', JOB.get('turn', 0.)); swing = dict(d.get('swing', JOB.get('swing', {})))
    if turn: swing = {n: [math.degrees(math.atan2(MAT0[n].translation.x - AIM[n][0], MAT0[n].translation.y - AIM[n][1])) + turn] for n in LAMP}
    m = d.get('lamps', JOB.get('lamps')); near = d.get('near', JOB.get('near', []))
    for n, o in LAMP.items():
        loc, e, s, sy = STOCK[n]; k = 1 / 2.2 if n in near else 1.; g = AIM.get(n, (0, 0, 0)); o.location = [g[i] + (loc[i] - g[i]) * k for i in range(3)]; o.data.size = s * k
        if sy: o.data.size_y = sy * k
        if n in swing: o.matrix_world = turned(n, *swing[n])
        else: o.rotation_euler = MAT0[n].to_euler()
        w = 1. if m is None else m.get(n, 0.); o.data.energy = e * k * k * w; o.hide_render = w == 0
    for n, s in zip(BG, SKY): n.inputs['Strength'].default_value = s * (1. if m is None else m.get('world', 0.))
SPIN = dict(speed=[ns['H_SPD']], rpm=[ns['H_RPM']], power=[ns['H_PW']], torque=[ns['H_TQ']], sub=[SUB['boost']], wheel24=[ns['WHEELS'][0]], wheel40=[ns['CW']], wheel18=[ns['WR'][0]], none=[])
GROUP.update({'w24': [ns['WHEELS'][0]], 'w40': [ns['CW']], 'w18': [ns['WR'][0]]})
# Flat discs at the wheels' height: what the bridge throws on them.
bm = ns['bmesh'].new()
for at, r, z in ((ns['CC'], 98., .06), (ns['RR'], 58., .055)):
    v = [bm.verts.new((at[0] * .01 + r * .01 * math.cos(k * math.pi / 48), -at[1] * .01 + r * .01 * math.sin(k * math.pi / 48), z)) for k in range(96)]; bm.faces.new(v)
disc = ns['mesh_obj']('shade_discs', bm); mt, _, bs = ns['principled']('shade_disc'); ns['setin'](bs, 'Base Color', (.5, .5, .5)); ns['setin'](bs, 'Roughness', .9); disc.data.materials.append(mt); GROUP['discs'] = [disc]; ALL.append(disc); JOB['cam0'] = 1
def shot(d):
    hide = meshes(d.get('hide', [])) | (set() if d.get('discs') else {disc}); ghost = meshes(d.get('ghost', [])); only = meshes(d['only']) - meshes(d.get('but', [])) if 'only' in d else None
    for o in ALL: o.hide_render = o in hide; o.visible_camera = o not in ghost and (only is None or o in only)
    for n, k in (('speed', 'H_SPD'), ('rpm', 'H_RPM'), ('power', 'H_PW'), ('torque', 'H_TQ')):
        if n in d.get('at', JOB.get('at', {})): ns[k].rotation_euler.z = -math.radians(d.get('at', JOB.get('at'))[n])
    for n, e in SUB.items(): e.rotation_euler.z = -math.radians(d.get('at', JOB.get('at', {})).get(n, 0.))
    light(d)
    for b in RUBY: b.inputs['Emission Strength'].default_value = d.get('ruby', 3.2)
    b12.inputs['Emission Strength'].default_value = d.get('ruby12', d.get('ruby', 3.2))
    em.inputs['Strength'].default_value = d.get('print', 8.0)
    c = d.get('cam', JOB['cam']); w = d.get('res', JOB['res']); sc.render.resolution_x, sc.render.resolution_y = w
    cam.data.dof.use_dof = False; cam.data.shift_x = cam.data.shift_y = 0.; cam.rotation_euler = (0, 0, 0); cam.location = (c.get('x', 0.), c['y'], c['dist'])
    if 'ortho' in c: cam.data.type = 'ORTHO'; cam.data.ortho_scale = c['ortho']
    else: cam.data.type = 'PERSP'; cam.data.lens = c.get('lens', 85.)
    if 'spin' in d:
        q = d['spin']; g = -math.radians(q['deg']); w0, lo, hi = q['box']; k = q.get('k', 4); mid = (lo + hi) / 2
        for e in SPIN[q['part']]: e.rotation_euler.z = g + math.radians(q.get('rest', 0.))
        bpy.context.view_layer.update(); px, py = SPIN[q['part']][0].matrix_world.translation[:2]; cam.data.type = 'ORTHO'; cam.data.sensor_fit = 'HORIZONTAL'; cam.data.ortho_scale = w0 * .01
        cam.rotation_euler = (0, 0, g); cam.location = (px - math.sin(g) * mid * .01, py + math.cos(g) * mid * .01, c['dist']); sc.render.resolution_x, sc.render.resolution_y = round(w0 * k), round((hi - lo) * k)
    sc.cycles.sample_clamp_direct = d.get('clamp', JOB.get('clamp', 0.))
    sc.cycles.samples = d.get('samples', JOB.get('samples', 40)); sc.cycles.use_adaptive_sampling = d.get('adaptive', JOB.get('adaptive', True))
    bpy.context.view_layer.update(); t = time.time(); ns['save'](sc, os.path.join(OUTDIR, d['name'] + '.exr'), exr=True); print('[film]', d['name'], round(time.time() - t, 2), 's', flush=True)
for d in JOB['shots']:
    try: shot(d)
    except Exception as e: print('[film] ERROR in', d['name'], e, flush=True)
print('FILM-OK', round(time.time() - t0, 1), 's', flush=True)
