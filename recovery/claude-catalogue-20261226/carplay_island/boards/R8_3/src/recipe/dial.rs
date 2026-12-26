//! CarplayIsland's dials (Blender, Cycles): each one lit scene with true heights, the way a watch is
//! built. From the outside in: a dark land, a polished foot, a turned aluminium cone and a polished
//! lip; inside them a well, 44 px deep: a turned ledge in the rim's shade, a polished edge, a wall and
//! a face of turned black metal. On the face lies a thick ring of clear glass, the scale, and in its
//! middle a shallow dome of black glass behind a hoop. A domed crystal closes the well.
//!
//! What the dash draws lies between two pictures of this scene: under the body the light in the
//! scale, over it print and figures, and over those the crystal. Passes for each dial, all of one
//! scene ([`super::scene::SCENE`] holds its lights):
//! - `<name>_metal_<k>.png`: everything but the crystal, one for each place of the light.
//! - `<name>_gleam_<k>.png`: the crystal alone, over black: what it mirrors.
//! - `<name>_print.png`: white paper where the print stands, for the shadow the rim throws on it.
//! - `<name>_light.png`: the scale's own light alone, seen through its glass.

/// The dials. Heights are pixels over the face of the panel, radii are drawn for a scale whose glass
/// ends at 204.4 and 131.6 px round the dial's axis.
pub const SCRIPT: &str = r#"
RO, RI = float(ARGS['ro']), float(ARGS['ri'])  # the outer and the inner edge of the scale's glass
DO, DI = RO - 204.4, RI - 131.6
FACE, TOP = -44.0, -30.0                     # the face, and the top of the glass that lies on it
CUT = 4.0                                    # the glass's cut edges

ALU = (0.84, 0.88, 0.95)                     # real reflectance; the exposure does the darkening
SEAT = turned('seat', ALU, 0.30, 2.3, 0.28, 0.75)
FOOT = principled('foot', Base_Color=(*ALU, 1.0), Metallic=1.0, Roughness=0.13)
LIP = principled('lip', Base_Color=(0.42, 0.44, 0.475, 1.0), Metallic=1.0, Roughness=0.13)
LAND = principled('land', Base_Color=(0.035, 0.038, 0.042, 1.0), Metallic=1.0, Roughness=0.36)
GROOVE = principled('groove', Base_Color=(0.05, 0.062, 0.072, 1.0), Metallic=1.0, Roughness=0.24)
LEDGE = turned('ledge', (0.16, 0.165, 0.18), 0.34, 2.0, 0.25, 0.85)
WALL = principled('wall', Base_Color=(0.30, 0.31, 0.33, 1.0), Metallic=1.0, Roughness=0.30)
BED = turned('bed', (0.085, 0.090, 0.098), 0.42, 2.0, 0.22, 0.90)
HOOP = turned('hoop', (0.50, 0.51, 0.53), 0.24, 2.0, 0.22, 0.90)
CORE = principled('core', Base_Color=(0.002, 0.002, 0.0025, 1.0), Roughness=0.05, IOR=1.5)
RING = glass('ring', (0.97, 0.99, 1.0))
PAPER = principled('paper', Base_Color=(0.8, 0.8, 0.8, 1.0), Roughness=1.0, Specular_IOR_Level=0.0)


def crystal_glass():
    # A thin polished crystal: it mirrors by Fresnel and lets the rest straight through.
    m, nt = new_mat('crystal')
    f = node(nt, 'ShaderNodeFresnel')
    f.inputs['IOR'].default_value = 1.76
    g = node(nt, 'ShaderNodeBsdfGlossy')
    g.inputs['Roughness'].default_value = 0.0
    mix = node(nt, 'ShaderNodeMixShader')
    lk(nt, f.outputs[0], mix.inputs[0])
    lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], mix.inputs[1])
    lk(nt, g.outputs[0], mix.inputs[2])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, mix.outputs[0], out.inputs['Surface'])
    return m


CRYSTAL = crystal_glass()


def guide():
    # The light guide under the scale: even across the band but for the fine lines of the face, a touch
    # brighter towards its two edges.
    m, strength = glowing('guide')
    nt = m.node_tree
    level = node(nt, 'ShaderNodeVectorMath', operation='MULTIPLY')
    level.inputs[1].default_value = (1.0, 1.0, 0.0)
    lk(nt, node(nt, 'ShaderNodeTexCoord').outputs['Object'], level.inputs[0])
    flat = node(nt, 'ShaderNodeVectorMath', operation='LENGTH')
    lk(nt, level.outputs[0], flat.inputs[0])
    r = math_node(nt, 'DIVIDE', flat.outputs['Value'], vb=U)
    outer = math_node(nt, 'EXPONENT', math_node(nt, 'DIVIDE', math_node(nt, 'SUBTRACT', r, vb=RO - 1.4), vb=8.0))
    inner = math_node(nt, 'EXPONENT', math_node(nt, 'DIVIDE', math_node(nt, 'SUBTRACT', None, r, va=RI + 1.4), vb=6.0))
    e = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', outer, vb=0.24), math_node(nt, 'MULTIPLY', inner, vb=0.16))
    lines = node(nt, 'ShaderNodeTexNoise', noise_dimensions='1D')
    lines.inputs['Scale'].default_value, lines.inputs['Detail'].default_value = 1.0, 1.0
    lk(nt, math_node(nt, 'MULTIPLY', r, vb=0.42), lines.inputs['W'])
    fine = math_node(nt, 'MULTIPLY', math_node(nt, 'SUBTRACT', lines.outputs[0], vb=0.5), vb=0.16)
    lk(nt, math_node(nt, 'ADD', math_node(nt, 'ADD', e, vb=0.76), fine), strength)
    return m


GUIDE = guide()
GROUND, edge = glowing('ground')             # the ground edges of the glass, where its light comes out
edge.default_value = float(ARGS['edge_light'])


def dial(at):
    # The parts of one dial: its body, what the crystal needs, the paper, and what glows.
    o = lambda profile: [(r + DO, z) for r, z in profile]
    i = lambda profile: [(r + DI, z) for r, z in profile]
    body = [
        lathe('land', o([(244.2, -40), (243.6, -40), (243.0, -4.2)] + fillet(242.2, -4.0, 0.8, 0, 80, 4)), LAND, at),
        lathe('foot', o([(242.2, -3.2)] + fillet(241.0, -2.9, 1.3, 0, 78) + [(240.6, -1.7)]), FOOT, at),
        # The cone: 32 degrees at its foot, 22 at its crown, so the key and the kick land on it.
        lathe('seat', o([(240.6, -1.7), (236.6, 0.75), (232.6, 2.95), (228.4, 5.0), (224.6, 6.55)]), SEAT, at),
        lathe('groove', o([(224.6, 6.55), (224.3, 5.7), (223.9, 5.7)]), GROOVE, at),
        # The lip: a rounded crest and, inside it, a polished bevel of 51 degrees that looks down
        # into the well.
        lathe('lip', o([(224.1, 5.7)] + fillet(223.5, 6.0, 0.55, 0, 141, 8) + [(223.0, 6.26), (221.38, 4.26)]
                       + fillet(221.65, 3.87, 0.45, 141, 180, 4) + [(221.2, -8)]), LIP, at),
        lathe('ledge', o([(221.2, -8.0), (215.2, -9.2)]), LEDGE, at),
        lathe('ledge_edge', o([(215.2, -9.2)] + fillet(214.4, -10.2, 1.0, 82, 172, 8)), NICKEL, at),
        lathe('wall', o([(213.4, -10.4), (206.6, FACE)]), WALL, at),
        lathe('bed', o([(206.8, FACE)]) + i([(126.0, FACE)]), BED, at),
        lathe('hoop', i([(131.0, FACE)] + fillet(129.4, TOP + 5.0, 1.3, 0, 80) + fillet(127.6, TOP + 5.0, 1.3, 100, 180)
                        + [(126.3, FACE + 6.0)]), HOOP, at),
    ]
    b = CUT
    ring = [(RI + 1.0, FACE + 0.5), (RI, FACE + 1.5), (RI, TOP - b), (RI + 0.3, TOP - b + 0.5), (RI + b - 0.4, TOP - 0.3),
            (RI + b + 0.4, TOP), (RO - b - 0.4, TOP), (RO - b + 0.4, TOP - 0.3), (RO - 0.3, TOP - b + 0.5),
            (RO, TOP - b), (RO, FACE + 1.5), (RO - 1.0, FACE + 0.5), (RI + 1.0, FACE + 0.5)]
    body.append(lathe('ring', ring[::-1], RING, at, sharp=20.0))
    R = 126.3 + DI
    body.append(lathe('core', [(R * t, FACE + 6.0 + 7.0 * (1.0 - t * t)) for t in np.linspace(1.0, 0.0, 25)], CORE, at))
    # A shallow watch glass with a polished chamfer in the rim's seat, and black right under it.
    R = 217.6 + DO
    dome = o([(220.9, -1.0), (220.6, 0.0), (217.6, 2.6)])
    dome += [(R * t, 2.8 + 9.0 * (1.0 - t * t)) for t in np.linspace(0.998, 0.0, 40)]
    crystal = [lathe('crystal', dome, CRYSTAL, at, sharp=12.0),
               lathe('under_it', o([(222.0, -14.0)]) + [(0.0, -14.0)], BLACK, at)]
    paper = [lathe('paper', [(RO + 1.6, TOP + 0.6), (0.0, TOP + 0.6)], PAPER, at)]
    glow = [lathe('guide', [(RO - 1.4, FACE + 0.25), (RI + 1.4, FACE + 0.25)], GUIDE, at),
            lathe('edge_out', [(RO + 0.1, TOP - b), (RO - b + 0.5, TOP - 0.2), (RO - b, TOP + 0.1)], GROUND, at, sharp=60.0),
            lathe('edge_in', [(RI + b, TOP + 0.1), (RI + b - 0.5, TOP - 0.2), (RI - 0.1, TOP - b)], GROUND, at, sharp=60.0)]
    return body, crystal, paper, glow


lamp('key', -135, 38, 2.2, .35, .35, 1.6 * 1.1, (1, .97, .92))
lamp('sky', -115, 76, 2.0, 1.6, 1.6, .14 * 0.3)
lamp('sky', 45, 64, 2.2, .6, .6, .06 * 0.3, (.9, .95, 1))
lamp('rim', 45, 14, 1.8, 1.4, .08, 1.2 * 1.5, (.85, .93, 1), True)
lamp('kick', -40, 18, 1.8, 1.0, .08, .6 * 1.4, (1, .9, .8), True)
for az in (-90, 0, 90, 180):
    lamp('wall', az, 30, 2.2, 1.3, 1.3, .30 * 0.3)
D = ARGS['dials'][0][2] - 30.0               # the sheen lies on a crystal where it does on the full dash
ceiling('ceiling', 1.3, lower=(20 + D, 190 + D), upper=(205 + D, 225 + D), reach=500)
cabin(1.0)
ROOM = studio(2.0)
STUDIO = ['key', 'sky', 'rim', 'kick', 'wall', 'ceiling']

lit = False
for name, x, y in ARGS['dials']:
    body, crystal, paper, glow = dial((x, y))
    look_at(x, y, ARGS['span'], ARGS['span'])
    view(sc, 'Standard', exposure=float(ARGS['exposure']))
    for k, degrees in enumerate(ARGS['swings']):
        swing(degrees)
        shoot('%s_metal_%d' % (name, k), body, STUDIO, ROOM)
        # The key stays out of the crystal: its rim would show it as one short hard line, like a scratch.
        shoot('%s_gleam_%d' % (name, k), crystal, [g for g in STUDIO if g != 'key'] + ['cabin'], ROOM, 0.3)
    swing(0.0)
    shoot(name + '_print', body + paper, STUDIO, ROOM, 0.4)
    if not lit:                              # the scales are alike, and so is their light
        view(sc, 'Standard', exposure=0.0)
        shoot('%s_light' % ARGS['light'], body + glow, [], world, 0.7)
        lit = True
done()
"#;
