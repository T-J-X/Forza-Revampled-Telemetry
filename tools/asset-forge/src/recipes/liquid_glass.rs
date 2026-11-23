//! Liquid Glass cluster recipe (`assets/clusters/liquid_glass/`): the cluster's own glass body
//! (the capsule, the gear bubble and the pendant drop, smooth-merged exactly as the kit's
//! `Shape::Merge` does) built as a real bevelled glass slab in Blender and lit by the cluster's
//! virtual light at rest (azimuth upper left, 38° high). Cycles traces the light through the
//! glass onto a black receiver under it; the glass itself is hidden from the camera, so the
//! render is the caustic the slab throws on the plate below it. The kit draws that plate under
//! the glass, so the real-time optics lens it like any other layer.
//!
//! Params: `views: [{name, px_w, px_h, frame: [x0, y0, x1, y1], parts: [...]}]` in 4K px
//! (screen y down); `scale` is metres per px; `thick`, `bevel` (px); `ior`; `light`:
//! `{azimuth_deg, elevation_deg, size, energy}`; `samples`.

/// The bpy body (after `recipes::PRELUDE`).
pub const CAUSTIC: &str = r#"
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

def outline_of(parts, origin, count=1440, rmax=2000.0):
    # The merged body is star-shaped about `origin`: bisect the zero crossing on each ray.
    pts = []
    for i in range(count):
        t = 2.0 * math.pi * i / count
        c, s = math.cos(t), math.sin(t)
        lo, hi = 0.0, rmax
        for _ in range(40):
            mid = 0.5 * (lo + hi)
            if sd_parts(origin[0] + c * mid, origin[1] + s * mid, parts) < 0.0:
                lo = mid
            else:
                hi = mid
        r = 0.5 * (lo + hi)
        # 4K px (y down) -> metres (y up).
        pts.append(((origin[0] + c * r) * S, -(origin[1] + s * r) * S))
    pts.reverse()
    return pts

def glass_material(ior):
    m, nt = new_mat('forge_glass')
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    b.inputs['Roughness'].default_value = 0.0
    b.inputs['IOR'].default_value = ior
    for key in ('Transmission Weight', 'Transmission'):
        if key in b.inputs:
            b.inputs[key].default_value = 1.0
            break
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], out.inputs['Surface'])
    return m

def receiver_material():
    m, nt = new_mat('forge_receiver')
    d = node(nt, 'ShaderNodeBsdfDiffuse')
    d.inputs['Color'].default_value = (0.8, 0.8, 0.8, 1.0)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, d.outputs[0], out.inputs['Surface'])
    return m

L = ARGS['light']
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
    pts = outline_of(v['parts'], v['origin'])
    thick = ARGS['thick'] * S
    ob = plate_mesh('body', pts, thick, ARGS['bevel'] * S, segs=24, profile=0.5)
    ob.data.materials.append(glass_material(ARGS['ior']))
    ob.location = (0.0, 0.0, ARGS['gap'] * S)
    # Glass casts caustics but is invisible to the camera: the render is the receiver plate.
    ob.visible_camera = False
    ob.visible_diffuse = True
    ob.visible_glossy = True
    ob.visible_transmission = True
    x0, y0, x1, y1 = v['frame']
    fw, fh = (x1 - x0) * S, (y1 - y0) * S
    bpy.ops.mesh.primitive_plane_add(size=1.0, location=((x0 + x1) * 0.5 * S, -(y0 + y1) * 0.5 * S, 0.0))
    plane = bpy.context.active_object
    plane.scale = (fw * 1.6, fh * 3.0, 1.0)
    plane.data.materials.append(receiver_material())
    az = math.radians(L['azimuth_deg'])
    el = math.radians(L['elevation_deg'])
    dist = 4.0
    # Screen azimuth (y down) -> Blender (y up).
    lx = math.cos(el) * math.cos(az) * dist
    ly = -math.cos(el) * math.sin(az) * dist
    lz = math.sin(el) * dist
    cx, cy = (x0 + x1) * 0.5 * S, -(y0 + y1) * 0.5 * S
    lamp = area_light('sun_disc', (cx + lx, cy + ly, lz), (cx, cy, 0.0), L['size'], L['energy'])
    # Manifold next-event estimation (Cycles shadow caustics): sharp caustics through the
    # slab's two refracting faces instead of path-traced noise.
    def flag(target, name):
        for t in (getattr(target, 'cycles', None), target):
            if t is not None and hasattr(t, name):
                setattr(t, name, True)
                return True
        return False
    log('mnee', flag(ob, 'is_caustics_caster'), flag(plane, 'is_caustics_receiver'),
        flag(lamp.data, 'is_caustics_light'))
    resolution(sc, v['px_w'], v['px_h'])
    ortho_cam(sc, fw, center=(cx, cy), z=10.0, clip_end=50.0)
    save(sc, os.path.join(OUT, v['name'] + '.exr'), exr=True, mode='RGB')
done()
"#;
