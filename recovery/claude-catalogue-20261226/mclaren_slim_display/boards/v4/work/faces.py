"""Which shipped OFL face is the real display's gear and speed? N, digits and MPH at one cap height."""
import subprocess
R='C:/Users/Terry/Documents/fh6-worktrees/mclaren_slim_display'
VR='C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe'
rows=[('Michroma',400,0.75,0.0,''),('Michroma',400,0.75,0.075,''),('Michroma',400,0.75,0.10,''),('Saira',700,0.688,0,'font-stretch="125%"'),('Saira',800,0.688,0,'font-stretch="expanded"'),('Orbitron',800,0.72,0,''),('Russo One',400,0.72,0,''),('Oxanium',800,0.70,0,'')]
b=[];y=0
for i,(f,w,cr,bold,ex) in enumerate(rows):
    y=30+i*132
    cap=100; size=cap/cr
    s=f'stroke="#FF9A33" stroke-width="{bold*cap}" stroke-linejoin="miter"' if bold else ''
    s2=f'stroke="#F2F2F0" stroke-width="{bold*cap}" stroke-linejoin="miter"' if bold else ''
    b.append(f'<text x="20" y="{y+100}" font-family="{f}" font-weight="{w}" {ex} font-size="{size:.1f}" fill="#FF9A33" {s}>N347</text>')
    b.append(f'<text x="640" y="{y+100}" font-family="{f}" font-weight="{w}" {ex} font-size="{size:.1f}" fill="#F2F2F0" {s2}>0218569</text>')
    b.append(f'<text x="1440" y="{y+60}" font-family="Titillium Web" font-weight="600" font-size="22" fill="#A9ABB0">{f} {w} {ex.replace(chr(34),"")} {bold}</text>')
h=30+len(rows)*132+20
open('_faces.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="1800" height="{h}" viewBox="0 0 1800 {h}"><rect width="1800" height="{h}" fill="#000"/>{"".join(b)}</svg>')
print(subprocess.run([VR,'render-svg','D:/FH6/dashes/mclaren_slim_display/boards/v4/work/_faces.svg','--size',f'1800x{h}','--out','D:/FH6/dashes/mclaren_slim_display/boards/v4/work/_faces.png'],capture_output=True,text=True,cwd=R))
