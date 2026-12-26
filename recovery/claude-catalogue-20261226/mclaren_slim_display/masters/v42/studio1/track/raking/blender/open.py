
import bpy, gc, json, os, sys, traceback
HEAD = sys.argv[:sys.argv.index('--') + 1]
try:
    cycles = bpy.context.preferences.addons['cycles'].preferences
    cycles.compute_device_type = 'OPTIX'
    cycles.get_devices()
except Exception as e:
    print('[forge] cards', e, flush=True)
CARD = []
@bpy.app.handlers.persistent
def turn(*_):
    while not CARD:
        line = sys.stdin.readline()
        if not line:
            os._exit(1)
        CARD.extend(line.split())
bpy.app.handlers.render_init.append(turn)
for line in iter(sys.stdin.readline, ''):
    if line.split() == ['go']:
        CARD.append('go')
        continue
    job = json.loads(line)
    sys.argv = HEAD + [job['args']]
    end = 'ok'
    try:
        with open(job['script'], encoding='utf-8') as f:
            code = compile(f.read(), job['script'], 'exec')
        exec(code, {'__name__': '__main__', '__file__': job['script']})
    except BaseException:
        traceback.print_exc()
        end = 'failed'
    code = None
    bpy.ops.wm.read_factory_settings(use_empty=True)
    gc.collect()
    for s in (sys.stdout, sys.stderr):
        print('\nFORGE-END', end, file=s, flush=True)
