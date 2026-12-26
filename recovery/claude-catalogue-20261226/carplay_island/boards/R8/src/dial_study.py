# CarplayIsland: the dial body (study). One lit scene with true heights: a turned aluminium seat, a cut
# sapphire, a sunk light channel and a polished inner lip. blender -b -P dial_study.py -- out.png pass key px spp
# pass: beauty (studio only) | light (the channel's own light only)
import bpy, sys, math, os, numpy as np
argv = sys.argv[sys.argv.index('--') + 1:]
OUT, PASS, KEY, PX, SPP = argv[0], argv[1], float(argv[2]), int(argv[3]), int(argv[4])
LEGEND = argv[5] if len(argv) > 5 else ''; FONT = argv[6] if len(argv) > 6 else ''
U = .01                                          # one 4K px
SPAN = 500                                       # the picture is 500 x 500 px round the dial's centre
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene

def principled(name, **kw):
    m = bpy.data.materials.new(name); m.use_nodes = True; n = m.node_tree.nodes['Principled BSDF']
    for k, v in kw.items(): n.inputs[k.replace('_', ' ')].default_value = v
    return m
def arc(cx, cz, r, a0, a1, n=8): return [(cx + r*math.cos(math.radians(a0 + (a1-a0)*i/n)), cz + r*math.sin(math.radians(a0 + (a1-a0)*i/n))) for i in range(n + 1)]
def lathe(name, prof, mat, seg=720, smooth=35):
    p = np.array(prof, float)*U; a = np.linspace(0, 2*math.pi, seg, endpoint=False); k = len(p)
    v = np.stack([np.outer(np.cos(a), p[:, 0]), np.outer(np.sin(a), p[:, 0]), np.tile(p[:, 1], (seg, 1))], -1).reshape(-1, 3)
    i = np.arange(seg)[:, None]*k + np.arange(k - 1)[None]; j = ((np.arange(seg) + 1) % seg)[:, None]*k + np.arange(k - 1)[None]
    f = np.stack([i, j, j + 1, i + 1], -1).reshape(-1, 4)
    me = bpy.data.meshes.new(name); me.from_pydata(v.tolist(), [], f.tolist()); me.update()
    me.polygons.foreach_set('use_smooth', np.ones(len(me.polygons), bool)); o = bpy.data.objects.new(name, me); sc.collection.objects.link(o)
    me.materials.append(mat); me.set_sharp_from_angle(angle=math.radians(smooth)); return o

def turned(name, rough, col, groove=2.3, bump=.28, aniso=.75):
    m = principled(name, Base_Color=(*col, 1), Metallic=1.0, Roughness=rough, Anisotropic=aniso); nt = m.node_tree; b = nt.nodes['Principled BSDF']
    g = nt.nodes.new('ShaderNodeNewGeometry'); v = nt.nodes.new('ShaderNodeVectorMath'); v.operation = 'MULTIPLY'; v.inputs[1].default_value = (1, 1, 0); nt.links.new(g.outputs['Position'], v.inputs[0])
    nv = nt.nodes.new('ShaderNodeVectorMath'); nv.operation = 'NORMALIZE'; nt.links.new(v.outputs[0], nv.inputs[0]); nt.links.new(nv.outputs[0], b.inputs['Tangent']); s = nt.nodes.new('ShaderNodeSeparateXYZ'); nt.links.new(g.outputs['Position'], s.inputs[0])
    x2, y2 = nt.nodes.new('ShaderNodeMath'), nt.nodes.new('ShaderNodeMath'); x2.operation = y2.operation = 'MULTIPLY'
    for n, c in ((x2, 'X'), (y2, 'Y')): nt.links.new(s.outputs[c], n.inputs[0]); nt.links.new(s.outputs[c], n.inputs[1])
    ad = nt.nodes.new('ShaderNodeMath'); nt.links.new(x2.outputs[0], ad.inputs[0]); nt.links.new(y2.outputs[0], ad.inputs[1])
    sq = nt.nodes.new('ShaderNodeMath'); sq.operation = 'SQRT'; nt.links.new(ad.outputs[0], sq.inputs[0])
    cb = nt.nodes.new('ShaderNodeCombineXYZ'); nt.links.new(sq.outputs[0], cb.inputs[0]); nz = nt.nodes.new('ShaderNodeTexNoise'); nz.inputs['Scale'].default_value = 1/(groove*U); nz.inputs['Detail'].default_value = 1.5; nt.links.new(cb.outputs[0], nz.inputs['Vector'])
    bp = nt.nodes.new('ShaderNodeBump'); bp.inputs['Strength'].default_value = bump; bp.inputs['Distance'].default_value = .5*U; nt.links.new(nz.outputs[0], bp.inputs['Height']); nt.links.new(bp.outputs[0], b.inputs['Normal'])
    mr = nt.nodes.new('ShaderNodeMapRange'); mr.inputs['From Min'].default_value = .3; mr.inputs['From Max'].default_value = .7; mr.inputs['To Min'].default_value = rough - .05; mr.inputs['To Max'].default_value = rough + .07; nt.links.new(nz.outputs[0], mr.inputs['Value']); nt.links.new(mr.outputs[0], b.inputs['Roughness']); return m
ALU = (.84, .88, .95)
seat, lip = turned('seat', .30, ALU), principled('lip', Base_Color=(*ALU, 1), Metallic=1.0, Roughness=.13)
land = principled('land', Base_Color=(.035, .038, .042, 1), Metallic=1.0, Roughness=.36)
wall = principled('wall', Base_Color=(.05, .062, .072, 1), Metallic=1.0, Roughness=.24)
wallm = principled('wallm', Base_Color=(.60, .63, .67, 1), Metallic=1.0, Roughness=.20)
black = principled('black', Base_Color=(0, 0, 0, 1), Roughness=1.0, Specular_IOR_Level=0.0)
glass = principled('glass', Base_Color=(1, 1, 1, 1), Roughness=0.0, IOR=1.768, Transmission_Weight=1.0)
floor = principled('floor', Base_Color=(.0035, .0100, .0150, 1), Roughness=.20, Coat_Weight=1.0, Coat_Roughness=.03, IOR=1.6)

def caustic(seed=18):
    """Light through a rippled sheet, counted where the rays land: 1056 x 88 px, mean 1."""
    Uu, V = 2112, 352; rng = np.random.default_rng(seed); fu, fv = np.fft.fftfreq(Uu, .5)[None, :], np.fft.fftfreq(V, .5)[:, None]
    def surf(lu, lv, s):
        g = np.random.default_rng(seed + s).standard_normal((V, Uu)); k = np.hypot(fu*lu, fv*lv); h = np.fft.ifft2(np.fft.fft2(g)*np.exp(-(k*1.05)**2*3)*(k > .12)).real; return h/h.std()
    h = surf(74, 40, 0) + .42*surf(34, 21, 1); gu, gv = np.gradient(h, axis=1)*2, np.gradient(h, axis=0)*2; hist = np.zeros((V, Uu)); vv, uu = np.mgrid[0:V, 0:Uu].astype(float)
    for _ in range(9):
        a = (uu + rng.random((V, Uu)) - gu*150) % Uu; b = np.clip(vv + rng.random((V, Uu)) - gv*150, 0, V - 1e-3); hist += np.histogram2d(b.ravel(), a.ravel(), bins=(V, Uu), range=((0, V), (0, Uu)))[0]
    hist = np.fft.ifft2(np.fft.fft2(hist/hist.mean())*np.exp(-(fu**2 + fv**2)*14)).real; c = hist[V//4:V//4 + 176]; return (c/c.mean()).astype(np.float32)
if PASS == 'light':
    c = caustic(); h, w = c.shape; im = bpy.data.images.new('caustic', w, h, float_buffer=True, is_data=True); im.pixels.foreach_set(np.stack([c, c, c, np.ones_like(c)], -1).astype(np.float32).ravel())
    m = bpy.data.materials.new('floor_light'); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); L = nt.links.new; N = nt.nodes.new
    def math_(op, a, b=None, c=None):
        n = N('ShaderNodeMath'); n.operation = op
        for i, v in enumerate((a, b, c)):
            if v is None: continue
            if isinstance(v, (int, float)): n.inputs[i].default_value = v
            else: L(v, n.inputs[i])
        return n.outputs[0]
    g = N('ShaderNodeNewGeometry'); s = N('ShaderNodeSeparateXYZ'); L(g.outputs['Position'], s.inputs[0]); x, y = s.outputs['X'], s.outputs['Y']
    r = math_('SQRT', math_('ADD', math_('MULTIPLY', x, x), math_('MULTIPLY', y, y))); ang = math_('DIVIDE', math_('ARCTAN2', y, x), 2*math.pi); v = math_('DIVIDE', math_('SUBTRACT', r, (132.4 + float(os.environ.get('RI', 127.9)) - 127.9)*U), (71.2 + float(os.environ.get('RO', 207.9)) - float(os.environ.get('RI', 127.9)) - 80.0)*U)
    uv = N('ShaderNodeCombineXYZ'); L(ang, uv.inputs[0]); L(v, uv.inputs[1]); t = N('ShaderNodeTexImage'); t.image = im; t.extension = 'REPEAT'; L(uv.outputs[0], t.inputs[0])
    k = math_('ADD', math_('MULTIPLY', math_('SUBTRACT', t.outputs[0], 1.0), .045), 1.0)                    # caustics, held well under the print
    guide = math_('ADD', .80, math_('MULTIPLY', math_('SMOOTH_MIN', v, 1.0, .2), .34))                      # a bent guide is brightest along its outer wall
    e = N('ShaderNodeEmission'); L(math_('MULTIPLY', math_('MULTIPLY', k, guide), .62), e.inputs[1]); o = N('ShaderNodeOutputMaterial'); L(e.outputs[0], o.inputs[0]); floor = m

# ---- the parts, from the outside in (r, z in px; z 0 is the panel) ----
AMB = .10 if PASS == 'beauty' else 0.0
RO, RI = float(os.environ.get('RO', 207.9)), float(os.environ.get('RI', 127.9)); DO, DI = RO - 207.9, RI - 127.9
def sh(prof, d): return [(max(r + d, .01), z) for r, z in prof]
GLASS = os.environ.get('GLASS')                  # the live glass is the kit's; it is drawn here only to look at
lathe('land', sh([(244.2, -16), (243.6, -16), (243.0, -4.2)] + arc(242.2, -4.0, .8, 0, 80, 4), DO), land)
lathe('foot', sh([(242.2, -3.2)] + arc(241.0, -2.9, 1.3, 0, 78, 8) + [(240.6, -1.7)], DO), lip)
CONE = [(240.6, -1.7), (236.6, .75), (232.6, 2.95), (228.4, 5.0), (224.6, 6.55)]             # turned: 32 degrees at the foot, 22 at the crown
lathe('seat', sh(CONE, DO), seat)
lathe('groove', sh([(224.6, 6.55), (224.3, 5.7), (223.9, 5.7)], DO), wall)
lathe('lip', sh([(223.9, 5.7)] + arc(222.5, 5.9, 1.4, 20, 176, 14) + [(221.0, 2.5), (220.9, -4)], DO), lip)
lathe('gap', sh([(220.9, -4), (208.6, -4)], DO), black)
if GLASS: lathe('sapphire', sh([(220.6, -3.4), (220.6, -.4)] + arc(219.8, -.4, .8, 0, 50, 5) + [(217.0, 1.6), (213.4, 3.6), (210.4, 4.6), (208.9, 4.8), (208.7, -3.4), (220.6, -3.4)], DO), glass, smooth=20)
lathe('outer_wall', sh([(208.6, -4), (208.6, .4)] + arc(207.9, .4, .7, 0, 116, 8) + [(203.6, -8.2)], DO), wallm)      # leaning walls: they mirror the lit floor, so the channel reads as deep
lathe('floor', [(203.6 + DO, -8.2), (200 + DO, -8.7), (190 + DO, -9.0), (168 + (DO + DI)/2, -9.2), (146 + DI, -9.0), (136 + DI, -8.7), (132.4 + DI, -8.2)], floor)
lathe('inner_wall', sh([(132.4, -8.2)] + arc(127.9, .4, .7, 64, 180, 8) + [(127.0, -6)], DI), wallm)
lathe('well_rim', sh([(127.0, -6), (124.6, -6)] , DI), black)
lathe('well', sh([(124.6, -6), (.01, -6)], DI), black)

if LEGEND and FONT:                                # filled engraving on the turned cone, where Apple's own legend curves
    from mathutils import Matrix, Vector
    ink = principled('ink', Base_Color=(.80, .83, .86, 1), Roughness=.55, Specular_IOR_Level=.2, Emission_Color=(.80, .84, .88, 1), Emission_Strength=1.35); cut = principled('cut', Base_Color=(.004, .004, .005, 1), Roughness=.6, Specular_IOR_Level=.1)
    f = bpy.data.fonts.load(FONT); R, zc, slope = 232.6*U, 2.95*U, math.radians(27); size = 12.0/.727*U; gap = 1.7*U; glyphs = []; total = -gap
    for ch in LEGEND:
        pair = []
        for off, mt in ((.0050, cut), (-.0004, ink)):
            cu = bpy.data.curves.new('g', 'FONT'); cu.body = ch; cu.font = f; cu.size = size; cu.offset = off + (.0032 if mt is ink else 0); cu.resolution_u = 6; o = bpy.data.objects.new('g', cu); sc.collection.objects.link(o); o.data.materials.append(mt); pair.append(o)
        bpy.context.view_layer.update(); xs = [c[0] for c in pair[1].bound_box]; w = (max(xs) - min(xs)) if ch != ' ' else .30*size; glyphs.append((pair, w, min(xs) if ch != ' ' else 0)); total += w + gap
    a = math.radians(-141) - total/2/R            # centred 141 degrees clockwise from 3 o'clock, letters standing on the outer edge
    for pair, w, x0 in glyphs:
        th = a + w/2/R; rad = Vector((math.cos(th), math.sin(th), 0)); X = Vector((-math.sin(th), math.cos(th), 0)); Y = -rad*math.cos(slope) + Vector((0, 0, math.sin(slope))); N = X.cross(Y)
        for i, o in enumerate(pair):
            p = rad*R + Vector((0, 0, zc)) - X*(w/2 + x0) - Y*(.727*size/2) + N*((.30 + .12*i)*U); o.matrix_world = Matrix(((X.x, Y.x, N.x, p.x), (X.y, Y.y, N.y, p.y), (X.z, Y.z, N.z, p.z), (0, 0, 0, 1)))
        a += (w + gap)/R

def soft(name, az, el, dist, size, power, fall=2.4, col=(1, 1, 1)):
    """A soft box in the direction (az clockwise from 3 o'clock on screen, el above the panel), facing the dial."""
    from mathutils import Vector
    d = Vector((math.cos(math.radians(el))*math.cos(math.radians(-az)), math.cos(math.radians(el))*math.sin(math.radians(-az)), math.sin(math.radians(el))))
    bpy.ops.mesh.primitive_plane_add(size=1, location=d*dist); o = bpy.context.object; o.scale = (size[0], size[1], 1); o.rotation_mode = 'QUATERNION'; o.rotation_quaternion = (-d).to_track_quat('Z', 'Y')
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); N, L = nt.nodes.new, nt.links.new
    tc = N('ShaderNodeTexCoord'); gr = N('ShaderNodeVectorMath'); gr.operation = 'SUBTRACT'; gr.inputs[1].default_value = (.5, .5, .5); L(tc.outputs['Generated'], gr.inputs[0]); ln = N('ShaderNodeVectorMath'); ln.operation = 'LENGTH'; L(gr.outputs[0], ln.inputs[0])
    a = N('ShaderNodeMath'); a.operation = 'MULTIPLY_ADD'; a.inputs[1].default_value = -2.0; a.inputs[2].default_value = 1.0; a.use_clamp = True; L(ln.outputs['Value'], a.inputs[0]); b = N('ShaderNodeMath'); b.operation = 'POWER'; b.inputs[1].default_value = 1/fall; L(a.outputs[0], b.inputs[0])
    c = N('ShaderNodeMath'); c.operation = 'MULTIPLY'; c.inputs[1].default_value = power; L(b.outputs[0], c.inputs[0]); e = N('ShaderNodeEmission'); e.inputs[0].default_value = (*col, 1); L(c.outputs[0], e.inputs[1]); out = N('ShaderNodeOutputMaterial'); L(e.outputs[0], out.inputs[0])
    o.data.materials.append(m); o.visible_camera = False; return o
if PASS == 'beauty':
    k = KEY*26
    soft('key', 238 + k, 38, 9, (12.5, 5.0), 6.2, fall=1.7); soft('kick', 60 + k, 30, 9, (9.0, 3.6), 3.5, fall=1.7, col=(.84, .92, 1)); soft('side', 326 + k, 32, 9, (5.0, 2.8), 2.4); soft('low', 146 + k, 30, 9, (5.0, 2.8), 1.9, col=(.84, .92, 1))
    soft('strip', 262 + k, 58, 9, (5.2, .30), 16.0, fall=1.4)                              # the thin line in the polished lips and the sapphire
sc.world = bpy.data.worlds.new('w'); sc.world.use_nodes = True; sc.world.node_tree.nodes['Background'].inputs[1].default_value = AMB; sc.world.node_tree.nodes['Background'].inputs[0].default_value = (.92, .96, 1, 1)
cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(cam); sc.camera = cam; cam.data.type = 'ORTHO'; cam.location = (0, 0, 20); cam.data.ortho_scale = SPAN*U; cam.data.clip_end = 60
sc.render.engine = 'CYCLES'; CPU = bool(os.environ.get('CAR_CPU'))
if not CPU:
    pr = bpy.context.preferences.addons['cycles'].preferences
    for t in ('OPTIX', 'CUDA'):
        try: pr.compute_device_type = t; pr.get_devices(); break
        except Exception: pass
    for d in pr.devices: d.use = d.type != 'CPU'
sc.cycles.device = 'CPU' if CPU else 'GPU'; sc.cycles.samples = SPP; sc.cycles.use_denoising = True; sc.cycles.max_bounces = 10; sc.cycles.transmission_bounces = 8; sc.cycles.seed = 18411; sc.cycles.caustics_refractive = True; sc.cycles.caustics_reflective = True
sc.render.resolution_x = sc.render.resolution_y = PX; sc.render.threads_mode = 'AUTO'; sc.render.film_transparent = True; sc.view_settings.view_transform = 'Standard'; sc.view_settings.exposure = -3.0 if PASS == 'beauty' else 0.0
sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGB'; sc.render.image_settings.color_depth = '16'; sc.render.filepath = OUT; bpy.ops.render.render(write_still=True); print('WROTE', OUT)
