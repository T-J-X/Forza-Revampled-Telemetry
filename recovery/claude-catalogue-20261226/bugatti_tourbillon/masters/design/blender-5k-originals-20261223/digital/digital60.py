import sys,os,subprocess,multiprocessing as mp
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; OUT=S+'an60_obsidian/'
def _init():
    global D
    sys.argv=['digi6']; sys.path.insert(0,S); import digi6 as D
def _one(i):
    p=OUT+f'd{i:04d}.png'
    if not os.path.exists(p): D.frame(D.film(i/2)).save(p)
    return i
if __name__=='__main__':
    os.makedirs(OUT,exist_ok=True)
    with mp.Pool(3,initializer=_init) as pool: list(pool.imap_unordered(_one,range(330),chunksize=4))
    print('digital60 encode',subprocess.run(['ffmpeg','-y','-loglevel','error','-framerate','60','-i',OUT+'d%04d.png','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+'anim60_obsidian.mp4']).returncode)
