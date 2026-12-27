from pathlib import Path
from hashlib import sha256
import re
root=Path(__file__).resolve().parent
out=root/'proof4j'
out.mkdir(exist_ok=True)
def digest(name):
    return sha256(name.read_bytes()).hexdigest()
checked=0
reports=[]
images=[]
for face,source,left,right in [('cockpit','r4','check4','plain'),('hood','r4','check4','plain'),('compact','r4','check4','plain'),('gtr','ref4','ref4','plain'),('hood','ref4','ref4','white')]:
    white=right=='white'
    if white:
        zones=(root/(left+'k')/'bright.txt').read_text()
    for state in ['idle','cruise','build','early','shift','limiter','limiter_off','brake']:
        name=face+'_'+state
        stem=name+('_white' if white else '')
        png=root/(source+'k')/(stem+'.png')
        previous=root/(source+'j')/(stem+'.png')
        if face in ('compact','gtr') and state.startswith('limiter'):
            previous=root/'compact_rule'/(stem+'_85.png')
        a=digest(png)
        b=digest(previous)
        assert a==b,(stem,a,b)
        images.append(f'{a}  {png.relative_to(root).as_posix()}')
        if not white:
            zones=(root/(left+'k')/(stem+'.txt')).read_text()
            assert len(re.findall(r'^zone ',zones,re.M))==6,(stem,zones[:320])
        assert ': no' not in zones,stem
        checked+=6
    if white:
        assert len(re.findall(r'^zone ',zones,re.M))==48
    if source=='r4':
        verdict=(root/'check4k'/(face+'_preflight.txt')).read_text()
        print(face,verdict[:400])
        assert 'yes board' in verdict and 'FAIL' not in verdict.upper()
    reports.append(f'| {face} {right} | 8/8 | 48/48 |')
assert (len(images),checked)==(40,240)
(out/'frames4k.txt').write_text('\n'.join(images)+'\n')
text="""# R4k · Final drive on the R4i drawing

The 24 full board frames, 8 white bonnet fits and 8 GT-R fits were regenerated independently. Each was compared byte for byte with its approved source. Four compact limiter frames use the 85 percent white comparison as the source. The others use the later pearl at 0.60. The GT-R is 526 px across. The two larger views retain their 8 px white band. The two flashing bars cover 760 px before fitting.

| View | Byte matches | Glance checks |
|---|---:|---:|
"""+'\n'.join(reports)+"""

The earlier central 64-pixel GT-R sample measured 0.3660 against 0.1376. The shift led the whole frame by 7491.57 to 7462.07. Keep the brighter shift in the kit and rerun on the actual glass. At 0.90 drive the fitted frame lost the lead.

The distance and lap checks in measureLap9.log report the scaled and fixed-size surrounds separately. At 0.430 and 0.448 the lap read 4.3 and 4.2 with the scaled box. Over the same images a nine-pixel surround reads 5.1 and 5.2. The minimum over seven nine-pixel surrounds is 5.1. Keep both trials for the hardware check.

Only the drawing is approved in #217 and #276 with the agreed follow-ups. Compact implementation comes after the merge. The release, hardware and on-road checks are still separate.
"""
(out/'verification.md').write_text(text,encoding='utf8')
print('PNG matches',len(images),'glance checks',checked)
