"""One Blender launch for the look tests: runs the recipe's own scenes small. Usage: blender -b --factory-startup -P look.py
It reads the scenes from the Rust recipe when it starts, so an edit made while the job waits in the queue counts."""
import json, os, re, sys, time, traceback
WT = 'C:/Users/Terry/Documents/fh6-worktrees/carplay_island/tools/asset-forge/src/recipes/'
OUT = 'D:/FH6/dashes/carplay_island/boards/R8/draft/look1'
FONT = 'C:/Users/Terry/Documents/fh6-worktrees/carplay_island/assets/fonts/inter-tight/InterTight[wght].ttf'
raw = lambda f, name: re.search(r'const %s: &str = r#"(.*?)"#;' % name, open(WT + f, encoding='utf-8').read(), re.S).group(1)
PRELUDE = raw('mod.rs', 'PRELUDE')
# The recipe's own sizes (the pictures the dash gets, before they are shrunk), at 96 samples instead of 512.
SCENES = [
    ('speed', 'carplay_island/dial.rs', dict(name='speed', size=2000, span=500, samples=96, ro=207.9, ri=127.9, swings=[0, -25, 25], legend='', font=FONT, light=True, seed=18411)),
    ('rev', 'carplay_island/dial.rs', dict(name='rev', size=2000, span=500, samples=96, ro=207.9, ri=127.9, swings=[0, -25, 25], legend='RPM \u00d7 1000', font=FONT, light=False, seed=18411)),
    ('car', 'carplay_island/car.rs', dict(size=[146 * 8, 310 * 8], view=[2.308, 4.90], samples=96, swings=[0, -.35, .35], seed=18401)),
    ('compact', 'carplay_island/dial.rs', dict(name='compact', size=2000, span=500, samples=96, ro=193.0, ri=139.0, swings=[0, -25, 25], legend='', font=FONT, light=True, seed=18411)),
]
only = os.environ.get('LOOK', '').split(',') if os.environ.get('LOOK') else None
bad = 0
for tag, file, args in SCENES:
    if only and tag not in only:
        continue
    t = time.time()
    args['out'] = OUT
    p = os.path.join(OUT, tag + '.json')
    json.dump(args, open(p, 'w', encoding='utf-8'))
    sys.argv = ['blender', '--', p]
    try:
        exec(compile(PRELUDE + raw(file, 'SCRIPT'), file, 'exec'), {'__name__': '__main__'})
        print('[look]', tag, 'ok in %.0f s' % (time.time() - t), flush=True)
    except Exception:
        bad += 1
        print('[look]', tag, 'FAILED', flush=True)
        traceback.print_exc()
sys.exit(bad)
