# layers.py <st8.json> <st8c.json>: only the live layers (texts and lines) of every state for the Penpot plugin; no mixing
import sys, json, os, subprocess, shutil, re
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); B = H + '/../board'; src = open(H + '/mix8.py', encoding='utf-8').read()
TS = json.loads(re.search(r"g_\('t_stage', (\[[^\]]+\])\)", src).group(1).replace('[.', '[0.').replace(', .', ', 0.')); hs = float(re.search(r"g_\('head_step', ([.\d]+)\)", src).group(1)); man = []
for f, tag in ((sys.argv[1], ''), (sys.argv[2], 'c_')):
    c = json.load(open(f, encoding='utf-8')); os.makedirs(f'{B}/{tag}mix', exist_ok=True)
    for n, s in c['states'].items():
        s = {**c.get('common', {}), **s}; q = s['rpm'] / s['shift']; T = TS[0] if q < .75 else TS[1] if q < .85 else TS[2] if q < .93 else TS[3]; o = f'{B}/{tag}mix/{n}'
        json.dump({**s, 'T': T, 'Hd': T + hs, 'q': q, 'shift_on': bool(s.get('is_shift', q >= 1)), 'lim_on': bool(s.get('is_limiter', False)), 'N': c.get('channels', 60), 'ringplate': True, 'rods': c.get('rods', True)}, open(o + '.json', 'w'))
        subprocess.run(['node', H + '/' + c['gen'], o + '.json', o], check=True); shutil.copyfile(o + '_shapes.svg', f'{B}/shapes_{tag}{n}.svg'); shutil.copyfile(o + '_texts.json', f'{B}/texts_{tag}{n}.json')
        tx = json.load(open(o + '_texts.json')); man.append((tag + n, len(tx), os.path.getsize(o + '_shapes.svg')))
print(man)
