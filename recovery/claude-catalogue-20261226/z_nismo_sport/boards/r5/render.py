"""Renders the states of zn_board_r5.mjs with Chrome, four at a time, and cuts the 1480 x 600 crop out of each full picture.
Chrome often writes the picture and then does not end: so this takes the picture as soon as it is whole and stops that Chrome (3 tries of 25 s).
usage: render.py OUTDIR [state ...] [key=value ...]"""
import subprocess, sys, tempfile, os, time
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__)); out = os.path.abspath(sys.argv[1]).replace('\\', '/')
opts = [a for a in sys.argv[2:] if '=' in a]; want = [a for a in sys.argv[2:] if '=' not in a]
subprocess.run(['node', f'{HERE}/zn_board_r5.mjs', out, *opts], check=True)
names = want or sorted(n[:-5] for n in os.listdir(out) if n.endswith('.html'))
CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe'; NUL = subprocess.DEVNULL
def whole(png):
    try:
        im = Image.open(png); im.load(); return im.convert('RGB')
    except Exception: return None
def one(n):
    png = f'{out}/{n}.png'
    for _ in range(3):
        if os.path.exists(png): os.remove(png)
        prof = tempfile.mkdtemp(prefix='zn_r5_')
        p = subprocess.Popen([CHROME, '--headless', '--disable-gpu', '--disable-lcd-text', '--hide-scrollbars', '--no-first-run', '--disable-extensions', '--allow-file-access-from-files', f'--user-data-dir={prof}', '--window-size=3840,2160', '--virtual-time-budget=4000', f'--screenshot={png}', f'file:///{out}/{n}.html'], stdout=NUL, stderr=NUL)
        im, t0 = None, time.time()
        while im is None and time.time()-t0 < 25: time.sleep(.3); im = whole(png)
        if p.poll() is None: subprocess.run(['taskkill', '/PID', str(p.pid), '/T', '/F'], stdout=NUL, stderr=NUL)
        if im is not None: break
    assert im is not None and im.size == (3840, 2160), n
    im.crop((1180, 1495, 2660, 2095)).save(f'{out}/{n}_crop.png'); os.remove(f'{out}/{n}.html'); return n
with ThreadPoolExecutor(4) as ex: print(*ex.map(one, names))
