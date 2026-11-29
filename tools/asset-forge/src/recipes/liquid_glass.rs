//! Liquid Glass cluster recipe (`assets/clusters/liquid_glass/`): the cluster's own glass body
//! (the capsule, the gear bubble and the pendant drop, smooth-merged exactly as the kit's
//! `Shape::Merge` does) built as a real bevelled glass slab in Blender and photographed from
//! above in a dark studio. Cycles traces what a real slab of this shape shows: the reflections
//! of fixed softboxes in its flat top and rounded rim, and their refraction (with dispersion
//! when the Principled BSDF has it) through the bevel. The studio is fixed to the car, so the
//! plate is static; the kit's real-time light, which moves with G, adds the moving highlight.
//!
//! The studio, over a black world:
//! - a ring softbox following the body's outline (offset outward and raised, so it reflects in
//!   the rim at a fixed bevel angle), brightest toward the key azimuth and falling off
//!   opposite, like the kit's rim;
//! - a long crown strip overhead, which reflects as a band across the flat top's upper third.
//!
//! Params: `views: [{name, px_w, px_h, frame: [x0, y0, x1, y1], origin, parts: [...]}]` in 4K
//! px (screen y down); `scale` is metres per px; `thick`, `bevel` (px); `ior`; `dispersion`;
//! `ring: {offset, height, radius, strength, key_deg, key_power, floor}`;
//! `crown: {y0, y1, half_w, height, strength}` (fractions of the body height from its top, and
//! of its width); `samples`.

/// The bpy body (after `recipes::PRELUDE`).
pub const REFLECTION: &str = r#"
S = ARGS['scale']

def sd_superellipse(x, y, cx, cy, a, b, n):
    ux = max(abs(x - cx) / a, 1e-6)
    uy = max(abs(y - cy) / b, 1e-6)
    r = (ux ** n + uy ** n) ** (1.0 / n)
    k = r ** (1.0 - n)
    gx = k * ux ** (n - 1.0) / a
    gy = k * uy ** (n - 1.0) / b
    return (r - 1.0) / max(math.sqrt(gx * gx + gy * gy), 1e-6)

def smin(a, b, k):
    if k <= 1e-6:
        return min(a, b)
    h = max(k - abs(a - b), 0.0) / k
    return min(a, b) - h * h * k * 0.25

def sd_parts(x, y, parts):
    d = 1e9
    for i, p in enumerate(parts):
        if p['kind'] == 'squircle':
            e = sd_superellipse(x, y, p['cx'], p['cy'], p['w'] * 0.5, p['h'] * 0.5, p['n'])
        else:
            e = math.hypot(x - p['cx'], y - p['cy']) - p['r']
        d = e if i == 0 else smin(d, e, p.get('k', 0.0))
    return d

def outline_of(parts, origin, offset=0.0, count=1440, rmax=2400.0):
    # The merged body is star-shaped about `origin`: bisect the `offset` level on each ray.
    pts = []
    for i in range(count):
        t = 2.0 * math.pi * i / count
        c, s = math.cos(t), math.sin(t)
        lo, hi = 0.0, rmax
        for _ in range(40):
            mid = 0.5 * (lo + hi)
            if sd_parts(origin[0] + c * mid, origin[1] + s * mid, parts) < offset:
                lo = mid
            else:
                hi = mid
        r = 0.5 * (lo + hi)
        # 4K px (y down) -> metres (y up).
        pts.append(((origin[0] + c * r) * S, -(origin[1] + s * r) * S))
    pts.reverse()
    return pts

def glass_material(ior, dispersion):
    m, nt = new_mat('forge_glass')
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    b.inputs['Roughness'].default_value = 0.0
    b.inputs['IOR'].default_value = ior
    for key in ('Transmission Weight', 'Transmission'):
        if key in b.inputs:
            b.inputs[key].default_value = 1.0
            break
    if 'Dispersion' in b.inputs:
        b.inputs['Dispersion'].default_value = dispersion
        log('dispersion', dispersion)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], out.inputs['Surface'])
    return m

def softbox(ob):
    # Seen only in reflections and refractions, never by the camera or as diffuse light.
    ob.visible_camera = False
    ob.visible_diffuse = False
    ob.visible_shadow = False
    ob.visible_glossy = True
    ob.visible_transmission = True

def ring_material(R, cx, cy):
    # Emission strength = floor + (1 - floor) * max(cos(angle - key), 0) ^ power, by azimuth
    # about the body centre (object space of the ring, which sits at the origin).
    m, nt = new_mat('forge_ring')
    tc = node(nt, 'ShaderNodeTexCoord')
    sep = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Object'], sep.inputs[0])
    dx = math_node(nt, 'SUBTRACT', sep.outputs[0], None, vb=cx)
    dy = math_node(nt, 'SUBTRACT', sep.outputs[1], None, vb=cy)
    ang = math_node(nt, 'ARCTAN2', dy, dx)
    rel = math_node(nt, 'SUBTRACT', ang, None, vb=math.radians(R['key_deg']))
    c = math_node(nt, 'COSINE', rel)
    c = math_node(nt, 'MAXIMUM', c, None, vb=0.0)
    c = math_node(nt, 'POWER', c, None, vb=R['key_power'])
    c = math_node(nt, 'MULTIPLY', c, None, vb=1.0 - R['floor'])
    c = math_node(nt, 'ADD', c, None, vb=R['floor'])
    c = math_node(nt, 'MULTIPLY', c, None, vb=R['strength'])
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    lk(nt, c, em.inputs['Strength'])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

def strip_material(strength):
    # A soft window: a band brightest about a third of the way down (v = 0 is its upper edge
    # once flipped), fading to both long edges ((4 w (1 - w))^1.5 with w = v^0.7) and toward
    # both ends (1 - |2u - 1|^2.5), so its reflection is a sheen with no hard edge.
    m, nt = new_mat('forge_strip')
    tc = node(nt, 'ShaderNodeTexCoord')
    sep = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Generated'], sep.inputs[0])
    w = math_node(nt, 'MAXIMUM', sep.outputs[1], None, vb=0.0)
    w = math_node(nt, 'POWER', w, None, vb=0.7)
    inv = math_node(nt, 'SUBTRACT', None, w, va=1.0)
    fall = math_node(nt, 'MULTIPLY', w, inv)
    fall = math_node(nt, 'MULTIPLY', fall, None, vb=4.0)
    fall = math_node(nt, 'MAXIMUM', fall, None, vb=0.0)
    fall = math_node(nt, 'POWER', fall, None, vb=1.5)
    u = math_node(nt, 'MULTIPLY', sep.outputs[0], None, vb=2.0)
    u = math_node(nt, 'SUBTRACT', u, None, vb=1.0)
    u = math_node(nt, 'ABSOLUTE', u)
    u = math_node(nt, 'POWER', u, None, vb=2.5)
    ends = math_node(nt, 'SUBTRACT', None, u, va=1.0)
    s = math_node(nt, 'MULTIPLY', fall, ends)
    s = math_node(nt, 'MULTIPLY', s, None, vb=strength)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    lk(nt, s, em.inputs['Strength'])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

R = ARGS['ring']
C = ARGS['crown']
for v in ARGS['views']:
    sc = reset()
    gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=16)
    sc.render.film_transparent = False
    view(sc, 'Standard')
    w = bpy.data.worlds.new('black')
    sc.world = w
    try:
        w.use_nodes = True
        w.node_tree.nodes['Background'].inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    except Exception:
        w.color = (0.0, 0.0, 0.0)
    parts = v['parts']
    pts = outline_of(parts, v['origin'])
    ob = plate_mesh('body', pts, ARGS['thick'] * S, ARGS['bevel'] * S, segs=24, profile=0.5)
    ob.data.materials.append(glass_material(ARGS['ior'], ARGS['dispersion']))

    # The ring softbox: the outline offset outward, raised, as a round tube.
    ring_pts = outline_of(parts, v['origin'], offset=R['offset'], count=720)
    cu = bpy.data.curves.new('ring', 'CURVE')
    cu.dimensions = '3D'
    sp = cu.splines.new('POLY')
    sp.points.add(len(ring_pts) - 1)
    z = R['height'] * S
    for p, (x, y) in zip(sp.points, ring_pts):
        p.co = (x, y, z, 1.0)
    sp.use_cyclic_u = True
    cu.bevel_depth = R['radius'] * S
    cu.bevel_resolution = 4
    ring = bpy.data.objects.new('ring', cu)
    link(ring)
    body = parts[0]
    cx, cy = body['cx'] * S, -body['cy'] * S
    ring.data.materials.append(ring_material(R, cx, cy))
    softbox(ring)

    # The crown strip, overhead: a band across the top face's upper third.
    top = body['cy'] - body['h'] * 0.5
    y0 = top + C['y0'] * body['h']
    y1 = top + C['y1'] * body['h']
    hw = C['half_w'] * body['w'] * 0.5
    bpy.ops.mesh.primitive_plane_add(size=1.0, location=(cx, -(y0 + y1) * 0.5 * S, C['height'] * S))
    strip = bpy.context.active_object
    strip.scale = (hw * 2.0 * S, (y1 - y0) * S, 1.0)
    strip.rotation_euler = (math.pi, 0.0, 0.0)
    strip.data.materials.append(strip_material(C['strength']))
    softbox(strip)

    x0, y0f, x1, y1f = v['frame']
    fw = (x1 - x0) * S
    resolution(sc, v['px_w'], v['px_h'])
    ortho_cam(sc, fw, center=((x0 + x1) * 0.5 * S, -(y0f + y1f) * 0.5 * S), z=10.0, clip_end=50.0)
    save(sc, os.path.join(OUT, v['name'] + '.exr'), exr=True, mode='RGB')
done()
"#;
