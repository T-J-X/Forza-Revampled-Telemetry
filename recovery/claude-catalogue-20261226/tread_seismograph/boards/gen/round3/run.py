# Look-dev harness (scratch only): PRELUDE + the hero library's materials + body.py, run in Blender.
# usage: python run.py <params.json> [--cpu]   (call it through gpu-lock, local lane)
import json, re, subprocess, sys, os, pathlib
WT = pathlib.Path(r'C:\Users\Terry\Documents\FOV and Dash digtal clusters\.claude\worktrees\dash-tread-seismograph-82d52e')
HERE = pathlib.Path(__file__).parent
def raw(path, name):
    s = (WT / path).read_text(encoding='utf-8')
    m = re.search(r'pub const ' + name + r': &str = r#"(.*?)"#;', s, re.S)
    return m.group(1)
prelude = raw('tools/asset-forge/src/recipes/mod.rs', 'PRELUDE')
hero = raw('tools/asset-forge/src/hero/bpy.rs', 'HERO')
lib = hero.split('\nsc = reset()')[0]
body = (HERE / 'body.py').read_text(encoding='utf-8')
script = HERE / 'scene.py'
script.write_text(prelude + '\n' + lib + '\n' + body, encoding='utf-8')
params = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding='utf-8'))
os.makedirs(params['out'], exist_ok=True)
jp = HERE / 'scene.json'
jp.write_text(json.dumps(params), encoding='utf-8')
blender = r'C:\Users\Terry\Documents\Dash_Tools\blender-5.3.0-windows-x64\blender.exe'
if not os.path.isfile(blender):
    c = list(pathlib.Path(r'C:\Users\Terry\Documents\Dash_Tools\blender-5.3.0-windows-x64').rglob('blender.exe'))
    blender = str(c[0])
r = subprocess.run([blender, '-b', '--factory-startup', '--python-exit-code', '3', '-P', str(script), '--', str(jp)],
                   capture_output=True, text=True, encoding='utf-8', errors='replace')
(HERE / 'blender.log').write_text(r.stdout + '\n--- stderr\n' + r.stderr, encoding='utf-8')
ok = 'FORGE-OK' in r.stdout and r.returncode == 0
lines = [l for l in (r.stdout + '\n' + r.stderr).splitlines() if '[forge]' in l or 'Error' in l or 'Traceback' in l or 'line ' in l or 'Time:' in l]
print('\n'.join(lines[-30:]))
print('OK' if ok else 'FAILED')
sys.exit(0 if ok else 1)
