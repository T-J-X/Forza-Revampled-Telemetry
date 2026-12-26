# The film's 3D skin slices, ported 1:1 from TJX's own recipe (tools/asset-forge/src/recipes/bugatti_tourbillon.rs, module m: housing(), bezel(), anglage(),
# bevel(), number_ring() and tone()), never invented. It replaces skins3d.py, whose guessed heat-tint film put rainbow gears on burnt titanium
# (TJX, 2026-12-17: "like idk where tf you got rainbow cogs from"). No thin film anywhere: the recipe has none.
#   apply(d, skin)        changes one material dict of the hero JSON in place (same interface as skins3d.apply)
#   parts(scene, skin)    gives the three bezels their own bezel_satin material, as the recipe does (the film's older export draws them in rev_ring)
#   JEWEL[skin]           (base, emission) of the stones, as the showcase draws them
STEEL = (0.672, 0.637, 0.585)                                   # hero::mat::metal::STEEL
HUE = {'white_ceramic': (1.62, 1.00, 0.40), 'rose_gold': (1.38, 0.90, 0.72), 'burnt_titanium': (1.16, 0.98, 0.78),
       'black_titanium': (0.66, 0.67, 0.71), 'forged_carbon': (0.80, 0.80, 0.82)}
# the movement metals the recipe passes through tone(): its own steel values
TONED = {'bridge_steel': (0.342, 0.3465, 0.36), 'rev_ring': (0.50, 0.51, 0.53), 'tick_ring': (0.16, 0.165, 0.175), 'tab_steel': (0.50, 0.508, 0.525),
         'left_carrier': (0.42, 0.428, 0.445), 'hand_steel': (0.88, 0.90, 0.94), 'skeleton': (0.46, 0.468, 0.49), 'skeleton_deep': (0.22, 0.225, 0.24),
         'hub_turned': STEEL, 'titanium_blue': (0.17, 0.20, 0.225), 'train_steel': (0.30, 0.312, 0.335)}
SKIN_CARBON = r'D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png'
SKIN_DIRECTION = r'D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_direction.png'
HOUSING = {                                                     # m::housing()
    'black_titanium': dict(color=[0.085, 0.086, 0.096], rough=0.36),
    'rose_gold': dict(color=[0.80, 0.45, 0.33], rough=0.30),
    'white_ceramic': dict(color=[0.95, 0.94, 0.91], rough=0.40, metallic=0.55, coat=1.0, coat_rough=0.05),
    'burnt_titanium': dict(color=[0.52, 0.36, 0.21], rough=0.30),
    'forged_carbon': dict(kind='carbon', texture=SKIN_CARBON, tile_px=900.0, coat=1.0, coat_rough=0.10, dark=0.0025, light=0.26, direction=SKIN_DIRECTION, aniso=0.55),
}
BEZEL = {                                                       # m::bezel(): machined_alu (bead, grain 1.2) in three skins, else the housing's metal
    'forged_carbon': dict(color=[0.13, 0.13, 0.14], rough=0.32),
    'burnt_titanium': dict(color=[0.17, 0.20, 0.40], rough=0.28),
    'white_ceramic': dict(color=[0.93, 0.66, 0.30], rough=0.28),
}
ANGLAGE = {'black_titanium': [0.24, 0.24, 0.265], 'rose_gold': [0.96, 0.60, 0.45], 'white_ceramic': [0.98, 0.72, 0.36], 'obsidian': [0.12, 0.12, 0.135],
           'burnt_titanium': [0.30, 0.36, 0.72], 'forged_carbon': [0.40, 0.40, 0.42]}
LACQUER = {'rose_gold': [0.040, 0.075, 0.190], 'burnt_titanium': [0.105, 0.060, 0.150]}
BEZEL_PARTS = ('inner_bezel', 'right_bezel')
JEWEL = {                                                       # (base, emission): ruby, ruby, sapphire, diamond (carbon and ceramic, TJX's later picks), amethyst
    'aluminium': ((.42, .004, .022), (1., .006, .005)), 'black_titanium': ((.42, .004, .022), (1., .006, .005)), 'rose_gold': ((.01, .05, .4), (.05, .22, 1.)),
    'forged_carbon': ((.55, .62, .7), (.8, .92, 1.)), 'burnt_titanium': ((.2, .03, .4), (.6, .16, 1.)), 'white_ceramic': ((.6, .66, .72), (.85, .95, 1.)),
    'obsidian': ((.02, .22, .3), (.1, .85, 1.)),
}
SKINS = tuple(HUE)


def tone(steel, skin):
    """m::tone: the skin's metal at the steel's brightness; over the cap all three channels come down together."""
    h = HUE.get(skin, (1.0, 1.0, 1.0))
    full = [steel[i] * h[i] for i in range(3)]
    over = max(0.97, *full) / 0.97
    return [v / over for v in full]


def housing(skin):
    return dict(HOUSING.get(skin, dict(color=[0.84, 0.88, 0.95], rough=0.3)))


def bezel(skin):
    if skin in BEZEL:
        return dict(BEZEL[skin], kind='metal', finish='bead', grain=1.2)
    return housing(skin)


def apply(d, skin):
    """Override the material dict d in place for the skin; materials the recipe does not change by skin stay as they are."""
    if skin not in HUE:
        return d
    n = d.get('name')
    if n in TONED:
        d['color'] = tone(TONED[n], skin)
    elif n == 'housing_satin':
        h = housing(skin)
        if h.get('kind') == 'carbon':
            for k in ('finish', 'grain', 'color'):
                d.pop(k, None)
        d.update(h)
    elif n == 'bezel_satin':
        d.update(bezel(skin))
    elif n == 'anglage_polished':
        d['color'] = list(ANGLAGE.get(skin, d['color']))
        d['rough'] = 0.15
    elif n == 'bevel_steel' and skin == 'white_ceramic':
        d['color'] = [0.62, 0.43, 0.19]
    elif n == 'number_ring':
        d['color'] = list(LACQUER.get(skin, [0.085, 0.086, 0.092]))
    for k in ('film_nm', 'film_var'):
        d.pop(k, None)
    return d


def parts(scene, skin):
    """Give the bezels their own material, as the recipe's bezel() does: adds bezel_satin to the scene's materials and points the bezel parts at it."""
    if skin not in HUE:
        return scene
    mats = scene.get('materials', [])
    rev = next((m for m in mats if isinstance(m, dict) and m.get('name') == 'rev_ring'), None)
    if not any(isinstance(m, dict) and m.get('name') == 'bezel_satin' for m in mats) and rev is not None:
        b = {k: v for k, v in rev.items() if k not in ('aniso', 'finish', 'grain')}
        b.update(name='bezel_satin', kind='metal', finish='bead', grain=1.2)
        mats.append(b)
    for p in scene.get('parts', []):
        if p.get('name') in BEZEL_PARTS:
            key = 'mats' if 'mats' in p else ('materials' if 'materials' in p else None)
            if key:
                p[key] = ['bezel_satin' if (m == 'rev_ring' or (isinstance(m, dict) and m.get('name') == 'rev_ring')) else m for m in p[key]]
            elif p.get('mat') == 'rev_ring':
                p['mat'] = 'bezel_satin'
    return scene


if __name__ == '__main__':
    import json
    for s in SKINS:
        print(s, 'train', [round(v, 3) for v in tone(TONED['train_steel'], s)], 'skeleton', [round(v, 3) for v in tone(TONED['skeleton'], s)],
              'housing', housing(s).get('color', 'carbon'), 'bezel', bezel(s).get('color', 'carbon'), 'anglage', ANGLAGE.get(s))
