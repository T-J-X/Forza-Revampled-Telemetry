"""Writes look.py and look_*.json for one queue slot: every light on its own (16-bit, sRGB, 4 stops down), so that the balance is chosen offline.
usage: make_look.py <repo> <out folder> <layout> <tag> [scale]"""
import sys, re, json, math, os, numpy as np, cv2
REPO, OUT, LAY, TAG = sys.argv[1:5]; SC = float(sys.argv[5]) if len(sys.argv) > 5 else 2.0; sys.path.insert(0, 'D:/FH6/dashes/harmonograph_drive/boards/gen'); import hd_parts as P; PX = .01
src = open(f'{REPO}/tools/asset-forge/src/recipes/mod.rs', encoding='utf-8').read(); i = src.index('pub const PRELUDE: &str = r#"') + len('pub const PRELUDE: &str = r#"'); pre = src[i:src.index('"#;', i)]
src = open(f'{REPO}/tools/asset-forge/src/hero/bpy.rs', encoding='utf-8').read(); i = src.index('pub const HERO: &str = r#"') + len('pub const HERO: &str = r#"'); hero = src[i:src.index('"#;', i)]; hero = hero[:hero.index('sc = reset()\n')]
MAIN = r'''
def pano(sc, path, strength):
    w = bpy.data.worlds.new('pano'); sc.world = w; w.use_nodes = True; nt = w.node_tree; nt.nodes.clear()
    out = node(nt, 'ShaderNodeOutputWorld'); bg = node(nt, 'ShaderNodeBackground'); bg.inputs['Strength'].default_value = strength; lk(nt, bg.outputs[0], out.inputs['Surface'])
    if path: env = node(nt, 'ShaderNodeTexEnvironment'); env.image = bpy.data.images.load(path, check_existing=True); lk(nt, env.outputs['Color'], bg.inputs['Color'])
    else: bg.inputs['Color'].default_value = (0, 0, 0, 1); bg.inputs['Strength'].default_value = 0.0
    for a in ('camera',):
        try: setattr(w.cycles_visibility, a, False)
        except Exception: pass
sc = reset()
for d in P['materials']: MATS[d['name']] = make_mat(d)
objs = [build_part(p) for p in P['parts']]
camera(sc, P['frame']); dev = gpu_cycles(sc, samples=int(P['samples']), denoise=True, bounces=10); view(sc, 'Standard', None, P['stops'])
if dev != 'GPU' and not P.get('cpu_ok'): raise SystemExit('no GPU')
log('device', dev, 'objects', len(objs))
for g in P['groups']:
    for ob in LIGHTS: bpy.data.objects.remove(ob, do_unlink=True)
    LIGHTS.clear(); pano(sc, g.get('pano', ''), 1.0)
    for l in g.get('lights', []):
        ob = area_light(l['name'], l['loc'], l['target'], l['size'][0], l['energy'], tuple(l['color']), size_y=l['size'][1]); ob.visible_camera = False; LIGHTS.append(ob)
    sc.view_settings.exposure = P['stops']; save(sc, os.path.join(OUT, g['name'] + '.png'), depth='16')
done()
'''
open(f'{OUT}/look.py', 'w', encoding='utf-8', newline='\n').write(pre + hero + MAIN)
# ---- lights: the hero rig one by one, and a workshop by daylight as panoramas
s = 1440.0 if LAY == 'full' else 1200.0; cx, cy = 0.0, (-40.0 if LAY == 'full' else 0.0)
def light(name, az, el, dist, sx, sy, power, col=(1, 1, 1)):
    a, e = math.radians(az), math.radians(el); d = dist * PX; return dict(name=name, loc=[cx * PX + math.cos(a) * math.cos(e) * d, -cy * PX - math.sin(a) * math.cos(e) * d, math.sin(e) * d], target=[cx * PX, -cy * PX, 0], size=[sx * PX, sy * PX], energy=power * 10 * d * d, color=list(col), strip=False)
def equirect(f, name, w=2048):
    h = w // 2; u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); az = ((u - .5) * 360 + 180) % 360 - 180; el = 90 - v * 180; im = f(az, el).astype(np.float32); p = f'{OUT}/pano_{name}.hdr'; assert cv2.imwrite(p, im[..., ::-1]); return p
st = lambda x, w: np.clip(x / w + .5, 0, 1)
def window(a0, a1, e0, e1, cols, rows, bar=1.6, sky=(1.0, 1.0, 1.0), top=1.0, low=.35):
    def f(az, el):
        d = (az - (a0 + a1) / 2 + 180) % 360 - 180; hw = (a1 - a0) / 2; m = st(hw - np.abs(d), .8) * st(el - e0, .8) * st(e1 - el, .8)
        for i in range(1, cols): m = m * (1 - st(bar / 2 - np.abs(d + hw - i * 2 * hw / cols), .5))
        for i in range(1, rows): m = m * (1 - st(bar / 2 - np.abs(el - e0 - i * (e1 - e0) / rows), .5))
        g = low + (top - low) * np.clip((el - e0) / (e1 - e0), 0, 1); return (m * g)[..., None] * np.array(sky)
    return f
da = lambda a, b: (a - b + 180) % 360 - 180
arc = lambda a0, a1, e0, e1, sa=6, se=3: lambda az, el: st(da(az, a0), sa) * st(-da(az, a1), sa) * st(el - e0, se) * st(e1 - el, se)
def blob(a, e, s_, col, p=1.0): return lambda az, el: (np.exp(-((da(az, a) * np.cos(np.radians(el))) ** 2 + (el - e) ** 2) / (2 * s_ * s_)) * p)[..., None] * np.array(col)
E = dict(win_top=window(-128, -58, 38, 60, 4, 3, sky=(.93, .97, 1.0)), win_left=window(-214, -152, 38, 60, 4, 3, sky=(.93, .97, 1.0)), win_right=window(-26, 10, 34, 50, 2, 3, sky=(.80, .90, 1.0)), lamp=blob(62, 30, 3.2, (1, .62, .30), 6),
         room=lambda az, el: np.where(el > 0, .04 + .16 * np.clip(el / 90, 0, 1) ** 1.6 * (1 - .45 * np.clip(np.cos(np.radians(da(az, 60))), 0, 1)), .03 * np.exp(el / 20))[..., None] * np.array((1.2, .766, .414)),
         roof=blob(-112, 72, 9, (1.007, .953, .86)), rim=lambda az, el: arc(0, 95, 7, 19)(az, el)[..., None] * np.array((.85, .93, 1.0)))
G = [dict(name=n, pano=equirect(f, n)) for n, f in E.items()] + [dict(name='key', lights=[light('key', -135, 38, s * 2.2, s * .35, s * .35, 1.0, (1, .97, .92))]),
     dict(name='surround', lights=[light(f'sur{a}', a, 30, s * 2.2, s * 1.3, s * 1.3, .3) for a in (-90, 0, 90, 180)])]   # the panoramas are the ones my CPU preview chose (scratch env1.py); key and surround stay as the hero rig's comparison
def mats(rb, rs):
    metal = lambda n, c, r, fin='polished', **k: dict(dict(name=n, kind='metal', finish=fin, color=c, rough=r), **k); BR = [.90, .648, .252]
    return [metal('brass', BR, rb), metal('brass_satin', BR, rs), metal('steel', [.24, .245, .26], .11), metal('steel_dark', [.17, .175, .19], .20), dict(name='iron', kind='dielectric', color=[.012, .012, .013], rough=.42, coat=1.0, coat_rough=.16), dict(name='black', kind='emission', color=[0, 0, 0], emit_strength=0.0),
            dict(name='enamel', kind='dielectric', color=[.002, .002, .0025], rough=.45, spec=0.0, coat=.3, coat_rough=.12), dict(name='lacquer', kind='dielectric', color=[.004, .004, .005], rough=.45, spec=0.0, coat=.3, coat_rough=.08), dict(name='opal', kind='dielectric', color=[.13, .122, .108], rough=.35, spec=0.0, coat=1.0, coat_rough=.03),
            dict(name='pipe', kind='dielectric', color=[.006, .006, .007], rough=.1, spec=0.0, coat=1.0, coat_rough=.02), dict(name='glass_edge', kind='dielectric', color=[.010, .013, .014], rough=.05, spec=0.0, coat=1.0, coat_rough=.0)]
L = json.load(open(f'{OUT}/layout_{LAY}.json')); parts = json.load(open(f'{OUT}/mesh_{LAY}.json')); W_ = json.load(open(f'{OUT}/mesh_weight.json')); k = 2.992   # the meshes come from the recipe's own Rust
for w_, sd, y in (('l', -1, 113 / k), ('r', 1, 113)) if LAY == 'full' else ():
    for q in W_: parts.append(dict(q, name=q['name'] + '_' + w_, at=(sd * L['bobs'] + q['at'][0], L['rail']['y'] + y + q['at'][1])))
r3 = lambda v: round(v * PX, 6)
J = [dict(type='mesh', name=p['name'], loc=[r3(p['at'][0]), r3(-p['at'][1]), r3(p['z'])], rot=-math.radians(p['rot']), mats=p['mats'], verts=[[r3(v[0]), r3(-v[1]), r3(v[2])] for v in p['mesh']['verts']], faces=p['mesh']['faces'], fmats=p['mesh']['mats'], smooth=True) for p in parts]
fx, fy, fw, fh = (-720, -320, 1440, 560) if LAY == 'full' else (-600, -270, 1200, 540); os.makedirs(f'{OUT}/{TAG}', exist_ok=True)
for name, rb, rs in (('a', .07, .24), ('b', .15, .32)):
    d = f'{OUT}/{TAG}/{name}'; g = G if name == 'a' else [x for x in G if x['name'] in ('win_top', 'win_left', 'room', 'lamp')]
    json.dump(dict(out=d, seed=1, frame=dict(type='ORTHO', res=[int(fw * SC), int(fh * SC)], centre=[(fx + fw / 2) * PX, -(fy + fh / 2) * PX], ortho_scale=fw * PX), samples=128, stops=-4.0, materials=mats(rb, rs), parts=J, groups=g), open(f'{OUT}/look_{TAG}_{name}.json', 'w'))
print('written', TAG, len(J), 'parts', sum(len(p['faces']) for p in J), 'faces', len(G) + 4, 'passes')
