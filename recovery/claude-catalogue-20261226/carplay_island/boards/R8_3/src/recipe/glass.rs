//! CarplayIsland's two slabs of glass (Blender, Cycles): the pane under the car and the light bar over
//! it. Both are solid, with a thick edge that rolls over into the level top, on a polished tray that
//! shows through that edge; behind them everything is black. Their corners bend without a jump, so the
//! light runs round them in one line.
//!
//! The lamps stand for these two alone. A flat dash mirrors a far lamp in every straight edge at once, as
//! one even line, which reads as an outline. So each slab has two long soft boxes of its own, a warm one
//! over its upper left corner and a cooler, fainter one over its lower right: the light is brightest
//! round that corner, dies away along both sides, and leaves the other two corners dark
//! ([`super::scene::SCENE`] holds the rest).
//!
//! Passes, all of one scene: `<slab>_<lamp>_<k>.png`, the glass under one lamp alone for each place of
//! the light, so that a new balance of the lamps needs no new render; `bar_body.png` and `bar_core.png`,
//! the light in the bar, alone: the left end of a round light guide under a rod of the same glass that is
//! long enough to show no end of its own. The first holds what the guide throws on its bed as well.

/// The pane, the bar and the bar's light.
pub const SCRIPT: &str = r#"
SHEET = glass('sheet', (0.93, 0.975, 0.985))
ROLL, DROP = float(ARGS['roll']), float(ARGS['drop'])


def pane(at, w, h, r):
    # 26 px thick: a polished side, a rolled edge, a level top.
    top, bot = 4.0, -22.0
    cut = [(3.0, bot), (0.8, bot + 2.0), (0.0, bot + 3.2), (0.0, top - DROP - 0.8)]
    cut += [(0.3 + d * (ROLL - 0.3) / ROLL, z) for d, z in rolled(top, ROLL, DROP)] + [(ROLL + 2.0, top), (ROLL + 7.0, top)]
    back = [(9.0, bot - 1.2), (8.0, bot - 1.0), (8.0, bot - 0.6), (9.0, bot - 0.4)]
    tray = [(0.8, bot - 1.2), (1.0, bot - 0.6), (1.6, bot - 0.35), (6.8, bot - 0.35), (7.4, bot - 0.5), (7.6, bot - 1.0)]
    return [slab('pane', w, h, r, cut, SHEET, at), slab('pane_back', w, h, r, back, BLACK, at),
            slab('pane_tray', w, h, r, tray, NICKEL, at, sharp=20.0)]


def rod(name, at, w, h):
    # The bar: round shoulders and round ends, 22 px thick. Its glass, its tray and the black under it.
    top, bot, r = 8.0, -14.0, h / 2
    cut = [(2.6, bot), (0.6, bot + 2.0), (0.0, bot + 3.0), (0.0, top - 12.0)]
    cut += [(0.3 + d, z) for d, z in rolled(top, 11.5, 11.0)] + [(12.6, top)]
    back = [(5.0, bot - 1.4), (4.0, bot - 1.2), (4.0, bot - 0.8), (5.0, bot - 0.6)]
    tray = [(0.6, bot - 1.4), (0.8, bot - 0.7), (1.2, bot - 0.45), (3.2, bot - 0.45), (3.6, bot - 0.6), (3.8, bot - 1.2)]
    return [slab(name, w, h, r, cut, SHEET, at), slab(name + '_tray', w, h, r, tray, NICKEL, at, sharp=20.0),
            slab(name + '_back', w, h, r, back, BLACK, at)]


# ------------------------------------------------------------------------------------- the lamps

def card(name, corner, at, el, along, up, k, tint, away=700.0):
    # A soft box that the corner facing `corner` mirrors at elevation `el` round its point `at`. It is
    # so long, `along` px to each side, that the light runs on round the bend and dies away along both
    # straight edges. When the light swings, the box goes round that point with it.
    bpy.ops.mesh.primitive_plane_add(size=1)
    ob = bpy.context.object
    ob.scale = (2 * along * U, 2 * up * U, 1.0)
    ob.rotation_mode = 'QUATERNION'

    def place(s):
        turn = math.atan2(corner[1], corner[0]) - math.radians(SWING * s)
        d, e = Vector((math.cos(turn), math.sin(turn), 0.0)), math.radians(el)
        v = d * math.cos(e) + Vector((0, 0, math.sin(e)))
        a = Vector((-d.y, d.x, 0.0))
        b = a.cross(v)
        ob.location = Vector((at[0], at[1], 0.0)) * U + v * (away * U)
        ob.rotation_quaternion = Matrix((a, b, a.cross(b))).transposed().to_quaternion()

    place(0.0)
    MOVES.append(place)
    m, nt = new_mat(name)
    xyz = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, node(nt, 'ShaderNodeTexCoord').outputs['Generated'], xyz.inputs[0])

    def soft(v, share):
        # Full in the middle, nothing at the edge: `share` of the way out it fades.
        return smooth(nt, math_node(nt, 'ABSOLUTE', math_node(nt, 'SUBTRACT', v, vb=0.5)), 0.5, 0.5 * (1.0 - share))

    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (*tint, 1.0)
    both = math_node(nt, 'MULTIPLY', soft(xyz.outputs['X'], 0.6), soft(xyz.outputs['Y'], 1.0))
    lk(nt, math_node(nt, 'MULTIPLY', both, vb=k), em.inputs['Strength'])
    shine(nt, em)
    ob.data.materials.append(m)
    ob.visible_camera = False
    ob.hide_render = True
    LAMPS.setdefault(name, []).append(ob)


PX, PY, PW, PH, PR = ARGS['pane']
BX, BY, BW, BH = ARGS['bar']
for name, x, y, in_x, in_y in (('pane', PX, PY, PW / 2 - 17, PH / 2 - 17), ('bar', BX, BY, BW / 2 - 6, BH / 2 - 6)):
    for kind, up, k in (('soft', 300.0, 60.0), ('line', 100.0, 110.0)):
        card('%s_%s_w' % (name, kind), (-1, 1), (x - in_x, y + in_y), 34, 1000, up, 1.1 * k, (1.0, 0.97, 0.92))
        card('%s_%s_c' % (name, kind), (1, -1), (x + in_x, y - in_y), 28, 900, up, 0.7 * k, (0.85, 0.93, 1.0))
lamp('key', -135, 38, 2.2, .35, .35, 1.6, (1, .97, .92))
lamp('sky', -115, 76, 2.0, 1.6, 1.6, .14)
lamp('sky', 45, 64, 2.2, .6, .6, .06, (.9, .95, 1))
for az in (-90, 0, 90, 180):
    lamp('wall', az, 30, 2.2, 1.3, 1.3, .30)
ceiling('ceiling', 1.0, lower=(-20, 300), upper=(420, 520), reach=PW / 2)
cabin(1.0)

# What each picture is lit by; '%s' is the slab.
LIGHTS = {'soft_w': ['%s_soft_w'], 'soft_c': ['%s_soft_c'], 'line_w': ['%s_line_w'], 'line_c': ['%s_line_c'],
          'key': ['key'], 'room': ['sky', 'wall'], 'ceiling': ['ceiling'], 'cabin': ['cabin']}
SLABS = (('pane', PX, PY, ARGS['pane_px'], pane((PX, PY), PW, PH, PR)),
         ('bar', BX, BY, ARGS['bar_px'], rod('bar', (BX, BY), BW, BH)))
view(sc, 'Standard', exposure=float(ARGS['exposure']))
for k, degrees in enumerate(ARGS['swings']):
    swing(degrees)
    for name, x, y, size, parts in SLABS:
        look_at(x, y, *size)
        for light, moves in ARGS['lights']:
            if moves or k == 0:
                shoot('%s_%s_%d' % (name, light, k), parts, [n.replace('%s', name) for n in LIGHTS[light]], world)
swing(0.0)


# ------------------------------------------------------------------------------- the light in the bar

def light_guide(name, hw, h, wide, floor):
    # A round light guide `h` px thick from -hw to the right: brightest along its middle line, `wide` px
    # across, with the same fall-off in every direction round its end.
    m, strength = glowing(name)
    nt = m.node_tree
    xyz = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, node(nt, 'ShaderNodeTexCoord').outputs['Object'], xyz.inputs[0])
    x, y = xyz.outputs['X'], xyz.outputs['Y']
    past = math_node(nt, 'MAXIMUM', math_node(nt, 'SUBTRACT', math_node(nt, 'ABSOLUTE', x), vb=(hw - h / 2) * U), vb=0.0)
    d2 = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', past, past), math_node(nt, 'MULTIPLY', y, y))
    core = math_node(nt, 'EXPONENT', math_node(nt, 'MULTIPLY', d2, vb=-1.0 / (wide * U) ** 2))
    lk(nt, math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', core, vb=0.94 - floor), vb=floor), strength)
    return m


# Its left end stands `inset` px inside the rod's place, but the rod runs on.
LONG, INSET, LH = 1200.0, float(ARGS['inset']), float(ARGS['light'])
ROD_GLASS, ROD_TRAY, ROD_BACK = rod('rod', (0, 0), LONG, BH)
hw = LONG / 2 - 200.0
face = [(1.0, -14.5), (0.0, -14.45), (0.0, -14.35), (1.0, -14.3)]
# The guide shines out of its sides too, on a satin bed under the glass: that is the light round it.
SIDE, strength = glowing('guide_side')
strength.default_value = float(ARGS['side'])
SATIN = principled('satin', Base_Color=(0.55, 0.55, 0.55, 1.0), Roughness=0.6, Specular_IOR_Level=0.2)
ROUND = [slab('guide_side', 2 * hw, LH, LH / 2, [(2.0, -19.6), (0.3, -19.0), (0.3, -15.2), (2.0, -14.7)], SIDE, (0, 0)),
         slab('bed', LONG, BH, BH / 2, [(5.0, -20.6), (4.0, -20.4), (4.0, -20.0), (5.0, -19.8)], SATIN, (0, 0))]
view(sc, 'Standard', exposure=0.0)
w, h = ARGS['light_px']
look_at(-hw - float(ARGS['light_out']) + w / 2, 0.0, w, h)
for name, wide, floor, under in (('body', 0.267 * LH, 0.28, ROUND), ('core', 0.16 * LH, 0.0, [ROD_BACK])):
    guide = slab('guide_' + name, 2 * hw, LH, LH / 2, face, light_guide(name, hw, LH, wide, floor), (0, 0))
    shoot('bar_' + name, [ROD_GLASS, ROD_TRAY, guide] + under, [], world, 2.0)
done()
"#;
