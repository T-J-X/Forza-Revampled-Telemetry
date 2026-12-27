# seq2.py <states.json> <out dir> limiter|upshifts : 60 fps frames of the board's own pictures for the flash audit (mix8, gears change with the shift)
import sys, json, os, shutil, importlib.util
from concurrent.futures import ProcessPoolExecutor
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); spec = importlib.util.spec_from_file_location('mix', H + '/mix8.py'); mix = importlib.util.module_from_spec(spec); sys.modules['mix'] = mix; spec.loader.exec_module(mix)
def job(a): return mix.state(*a)
if __name__ == '__main__':
    CFG = json.load(open(sys.argv[1], encoding='utf-8')); out, kind = sys.argv[2:4]; os.makedirs(out + '/work', exist_ok=True); CFG = {**CFG, 'out': out + '/work', 'size': [1440, 560]}; com, st = CFG['common'], CFG['states']; LIM, SH = com['limiter'], com['shift']; cell = lambda g: os.path.dirname(com['plates']) + '/c%d' % g
    for f in os.listdir(out):
        if f.startswith('frame_'): os.remove(out + '/' + f)
    if kind == 'limiter':          # 6 frames of shift, then 24 at the limiter: 10 Hz, 50% duty, lit on the first frame
        b = {**com, **st['05_limiter']}; jobs = [(CFG, 'on', b), (CFG, 'off', {**b, 'strobe_off': True}), (CFG, 'pre', {**com, **st['04_shift'], 'speed': b['speed']})]; order = ['pre'] * 6 + [('on' if (i // 3) % 2 == 0 else 'off') for i in range(24)]
    else:                          # quick upshifts 3-4-5: 30 frames per gear, the revs fall in 3 frames and the numeral changes on the first of them
        b = {**com, **st['04_shift']}; jobs, order, seen, sh = [], [], set(), False
        for f in range(90):
            g, i = 3 + f // 30, f % 30
            rpm = 8560 - (i + 1) * 780 if f >= 30 and i < 3 else 6200 + (8560 - 6200) * (i - (2 if f >= 30 else 0)) / (29 - (2 if f >= 30 else 0))
            sh = False if f >= 30 and i == 0 else (rpm >= SH if not sh else rpm > SH - 120); rpm = round(max(rpm, 6200) / 20) * 20; nm = 'g%d_%05d_%d' % (g, rpm, bool(sh)); order.append(nm)
            if nm not in seen: seen.add(nm); jobs.append((CFG, nm, {**b, 'rpm': rpm, 'is_shift': bool(sh), 'cell': cell(g), 'prev': str(g - 1), 'next': str(g + 1)}))
    with ProcessPoolExecutor(int(os.environ.get('PROCS', 3))) as ex: list(ex.map(job, jobs))
    for i, n in enumerate(order): shutil.copyfile(f'{out}/work/{n}.png', f'{out}/frame_{i:03d}.png')
    print(kind, len(order), 'frames from', len(jobs), 'pictures')
