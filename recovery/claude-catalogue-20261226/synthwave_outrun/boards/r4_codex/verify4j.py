from pathlib import Path
from PIL import Image
import numpy as np
import re, json
root=Path(__file__).resolve().parent
dest=root/'proof4j'
dest.mkdir(exist_ok=True)
def load_image(p,box=None):
    with Image.open(p) as im:
        if box: im=im.crop(box)
        px=np.array(im.convert('RGB'))
        s=px.astype('float64')/255
        return px,np.where(s<=.04045,s/12.92,((s+.055)/1.055)**2.4)@[.2126,.7152,.0722]
def audit():
    for view,cy,r,scale in [('cockpit',1795,168,1),('hood',1724,116,1),('compact',1795,168,1),('gtr',1795,168,526/1200)]:
        small=view in ('compact','gtr')
        gtr=view=='gtr'
        directory='ref' if gtr else 'check'
        base=root/(directory+'4j')
        rows=[]
        for v in ['idle','cruise','build','early','shift','limiter','limiter_off','brake']:
            report=(base/(view+'_'+v+'.txt')).read_text()
            lines=re.findall(r'^zone (\w+) at .*?contrast ([\d.]+):1, needs ([\d.]+):1: (yes|no)$',report,flags=re.M)
            assert len(lines)==6,(view,v,report[-540:])
            for name,value,target,passed in lines:
                assert passed=='yes',(view,v,name,value)
                rows.append([name,float(value),float(target)])
        print(view,'zones',len(rows),'pass', {k:min(v for n,v,m in rows if n==k) for k in sorted({n for n,v,m in rows})})
        yy,xx=np.ogrid[:540,:960]
        yp=(yy+.5)*4-cy
        xp=(xx+.5)*4-1920
        box=(abs(xp)<r*scale)&(yp>=-r*scale)&(yp<(-5 if small else -4)*scale)
        # Same central area and height for old and new. A change of
        # measurement rectangle cannot hide a weak steady signal.
        line=(abs(xp)<.86*r*scale)&(abs(yp-2*scale)<=max(2,7*scale))
        lift=16 if small else 0
        warning=(abs(yp+(r+4+lift+12)*scale)<=12*scale)&(abs(xp)<=19*scale)
        for version in (['4i','4j'] if small else ['4j']):
            def glance(v):
                return load_image(root/(directory+version)/'glance'/(view+'_'+v+'_glance.png'))[1]
            early,shift,on,off=[glance(v) for v in ('early','shift','limiter','limiter_off')]
            mean=lambda f,b: f[b].mean()
            a,b,c=mean(early,box),mean(shift,box),mean(off,box)
            ratio=lambda f,g,b:(mean(f,b)+.05)/(mean(g,b)+.05)
            print(version,view,'960x540, sun shift / last build %.3f, shift / steady hold %.3f. Steady line / shift %.3f (linear %.3f), cap on/off %.3f'%(b/a,b/c,ratio(off,shift,line),mean(off,line)/mean(shift,line),ratio(on,off,warning)))
            assert b>max(a,c) and ratio(on,off,warning)>4.5
        if gtr:continue
        q=root/'r4j'
        study=lambda st: q/(view+'_'+st+'.png')
        box4=(1920-900,cy-300,1920+900,cy+300)
        on,lum=load_image(study('limiter'),box4)
        off,hold=load_image(study('limiter_off'),box4)
        dy,dx=np.nonzero(np.any(on!=off,axis=2))
        delta=(int(dx.min()-900),int(dy.min()-300),int(np.ptp(dx)+1),int(np.ptp(dy)+1))
        print('warning relative to the horizon',delta,len(dx),'changed px')
        assert delta==(-19,-r-28-lift,38,24) and len(dx)==760
        # The bar interlaces with the tube's mask. Measure its width
        # on the mean of the middle 80% of the chord, away from the sun's tips.
        med=hold[:,900-int(r*.8):900+int(r*.8)].mean(axis=1)
        rows=np.where(med[294:310]>.25)[0]-6
        print('  steady rule offsets with mean Y > 0.25',rows)
        stripe=hold[:,860:940].max(axis=1)
        start=np.where(stripe[310:370]>.50)[0][0]+10
        print('  top of white gear',start,'free rows',start-(9 if small else 4))
        ref,_=load_image(root/'r4i'/(view+'_limiter_off.png'),box4)
        # Only the pearl, line and sidewall reflection may change in this proof.
        body=ref[315:515,780:1020]
        assert np.array_equal(body,off[315:515,780:1020])
        assert np.array_equal(ref[90:293,714:1086],off[90:293,714:1086])
        print('  new vs old central gear and cap/sun matched pixel for pixel')
audit()
