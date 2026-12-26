"""draws pen/plate_with_print.html and pen/name_chrome.html to pictures with a clear ground (Chrome, stopped by its own process id)"""
import subprocess, tempfile, os, time
from PIL import Image
H='D:/FH6/dashes/z_nismo_sport/boards/r5/pen/'; NUL=subprocess.DEVNULL
for n in ('plate_with_print','name_print','emblem_chrome'):
    png=f'{H}{n}.png'
    if os.path.exists(png): os.remove(png)
    p=subprocess.Popen(['C:/Program Files/Google/Chrome/Application/chrome.exe','--headless','--disable-gpu','--disable-lcd-text','--hide-scrollbars','--no-first-run','--disable-extensions','--allow-file-access-from-files','--default-background-color=00000000',f'--user-data-dir={tempfile.mkdtemp(prefix="zn_r5_")}','--window-size=1480,600','--virtual-time-budget=4000',f'--screenshot={png}',f'file:///{H}{n}.html'],stdout=NUL,stderr=NUL); t0=time.time(); im=None
    while im is None and time.time()-t0<25:
        time.sleep(.3)
        try: im=Image.open(png); im.load()
        except Exception: im=None
    if p.poll() is None: subprocess.run(['taskkill','/PID',str(p.pid),'/T','/F'],stdout=NUL,stderr=NUL)
    os.remove(f'{H}{n}.html'); print(n,im.size,im.mode,im.getbbox())
