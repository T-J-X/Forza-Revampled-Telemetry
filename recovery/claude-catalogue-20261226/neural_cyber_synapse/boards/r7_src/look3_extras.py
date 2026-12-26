
# ---- scratch only: the order of this look test. The dash's recipe runs the plain passes.

def left():
    return 11.5 * 60 - (time.time() - T0)

INTO = [OUT]

def shoot(name, samples):
    if left() < 40:
        log('no time for ' + name)
        return
    sc.cycles.samples = samples
    save(sc, os.path.join(INTO[0], name + '.exr'), exr=True)
    log('%s done, %.0f s left' % (name, left()))

def crop(box=None, percent=100):
    r = sc.render
    r.resolution_percentage = percent
    r.use_border = r.use_crop_to_border = box is not None
    if box:
        x, y, w, h = box
        r.border_min_x, r.border_max_x = (x - X) / W, (x + w - X) / W
        r.border_min_y, r.border_max_y = 1 - (y + h - Y) / H, 1 - (y - Y) / H

def look(tag, box, percent, samples=48):
    crop(box, percent)
    show(PARTS)
    unlit()
    rig(ARGS['keys'][0])
    shoot('look_' + tag, samples)
    crop()

def lit_look(tag, box, percent, samples=32):
    """The whole tree lit in one pass, to see how each glass carries the light."""
    crop(box, percent)
    show(PARTS)
    unlit()
    dark()
    for ob in guides.values():
        dress(ob, lamp((1, 1, 1), LOOK['lit_tree'], 0.9))
    dress(bud_ob, lamp((1, 1, 1), LOOK['lit_bud'], 0.7))
    shoot('lit_' + tag, samples)
    crop()

def milk(v):
    for n in milk_glass.node_tree.nodes:
        if n.type == 'MAP_RANGE' and n.outputs[0].links and n.outputs[0].links[0].to_socket.name == 'Density':
            n.inputs['To Max'].default_value = v
            return
    raise RuntimeError('no density node')

def lights():
    lit('light_a', ((guides[1], 'lit_tree', None), (guides[2], 'lit_tree', 2), (guides[3], 'lit_tree', 3)))
    lit('light_b', ((guides[4], 'lit_tree', 4), (guides[5], 'lit_tree', 5), (bud_ob, 'lit_bud', None)))
    lit('light_c', ((strand_ob, 'lit_strand', None), (spark_ob, 'lit_spark', None)), with_spark=True)

def whole(folder):
    INTO[0] = os.path.join(OUT, folder)
    os.makedirs(INTO[0], exist_ok=True)
    rest(0)
    lights()
    INTO[0] = OUT

def endings(j, box, percent):
    """One ending both ways. A: the branch swells to a bud, as on the board. B: the branch ends in
    a thin bare tip with a small cup, and past a dark gap of 2 px sits the bulb of another cell."""
    crop(box, percent)
    show(PARTS)
    unlit()
    rig(ARGS['keys'][0])
    shoot('end_a_rest', 64)
    dark()
    dress(guides[5], lamp(RGB[0], LOOK['lit_tree'], 0.9))
    dress(bud_ob, lamp(RGB[1], LOOK['lit_bud'], 0.7))
    shoot('end_a_lit', 48)
    p = np.array([f for f in TREE if f['level'] == 5][j]['pts'])
    d = np.array(CELL['ends'][j]['dir'])
    at, r = p[-1, :3], p[-1, 3]

    def on(k, radius):
        return (*(at + d * k), radius)

    mine = np.vstack([p, [on(4, r * .92), on(8, r * .86), on(11, r * .84), on(13, 2.6), on(14.4, 3.8), on(15.2, 4.1), on(15.8, 3.6), on(16.1, 0.8)]])
    far = [on(18.5, 0.8), on(18.8, 3.4), on(20, 4.9), on(23, 5.9), on(27, 5.8), on(31, 4.6), on(35, 2.9), on(39, 2.0)]
    q, h = at + d * 39, d.copy()
    for k in range(1, 16):
        h = h + np.array([0, -0.085, 0])
        h /= np.linalg.norm(h)
        q = q + h * 3.0
        far.append((*q, 1.95 - 0.05 * k))
    far = np.array(far)

    def core(c, share):
        c = c.copy()
        c[:, 3] = np.maximum(c[:, 3] * share, 0.3)
        return c

    skin_b = tubes('two_cells', [(mine, np.ones(len(mine))), (far, np.ones(len(far)))], 28)
    tip_b = tubes('tip', [(core(mine, LOOK['core']), np.ones(len(mine)))], 14)
    bulb_b = tubes('bulb', [(core(far, 0.62), np.clip(np.linspace(2.0, -0.4, len(far)), 0, 1))], 18)
    show([skin_b, tip_b, bulb_b])
    dress(skin_b, milk_glass)
    dress(tip_b, unlit_guide)
    dress(bulb_b, unlit_guide)
    rig(ARGS['keys'][0])
    shoot('end_b_rest', 64)
    dark()
    dress(tip_b, lamp(RGB[0], LOOK['lit_tree'], 0.9))
    dress(bulb_b, lamp(RGB[1], LOOK['lit_bud'], 0.7))
    shoot('end_b_lit', 48)
    for ob in (skin_b, tip_b, bulb_b):
        bpy.data.objects.remove(ob, do_unlink=True)
    crop()

BODY_BOX, CROWN = (-190, -110, 380, 340), (-250, -300, 420, 280)
rest(0)
lights()
rim()
look('crown', CROWN, 150)
lit_look('crown', CROWN, 150)
look('body', BODY_BOX, 150)
endings(13, (385, -292, 120, 92), 300)
for tag, v in (('milk25', 2.5), ('milk04', 0.4)):
    milk(v)
    look('crown_' + tag, CROWN, 150)
    lit_look('crown_' + tag, CROWN, 150)
unlit_guide = solid('clear_guide', LOOK['core_colour'], 0.40, 0.12)
look('crown_milk04_clear', CROWN, 150)

def to_npy(folder):
    for f in sorted(os.listdir(folder)):
        if not f.endswith('.exr'):
            continue
        im = bpy.data.images.load(os.path.join(folder, f), check_existing=False)
        w, h = im.size
        a = np.empty(w * h * 4, np.float32)
        im.pixels.foreach_get(a)
        np.save(os.path.join(folder, f[:-4] + '.npy'), a.reshape(h, w, 4)[::-1].astype(np.float16))
        bpy.data.images.remove(im)
for folder in (OUT, os.path.join(OUT, 'milk25'), os.path.join(OUT, 'milk04')):
    if os.path.isdir(folder):
        to_npy(folder)

done()
