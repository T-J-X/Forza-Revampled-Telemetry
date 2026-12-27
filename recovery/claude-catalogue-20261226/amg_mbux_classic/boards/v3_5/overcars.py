from PIL import Image, ImageDraw
B='D:/FH6/orchestrators/scrim/compact/'
def comp(car,k,st):
    if car=='gtr': fr=Image.open(B+'gtr_box_1to1.png').convert('RGB'); c=(801,480)
    else: fr=Image.open(B+'COMPACT_BOX_sheet.png').convert('RGB').crop((0,480,800,960)).resize((1600,960),Image.LANCZOS); c=(800,571)
    fr=fr.copy(); w,h=round(1200*k),round(540*k)
    d=Image.open(f'r/c_{car}_{st}_crop.png').convert('RGB'); d=d.resize((w,h)) if d.size!=(w,h) else d
    S=4
    def mask(w,h,r):
        m=Image.new('L',(w*S,h*S),0); ImageDraw.Draw(m).rounded_rectangle((0,0,w*S-1,h*S-1),r*S,fill=255); return m.resize((w,h),Image.LANCZOS)
    x,y=c[0]-w//2,c[1]-h//2; p=5
    fr.paste(Image.new('RGB',(w+2*p,h+2*p),(9,10,11)),(x-p,y-p),mask(w+2*p,h+2*p,80*k+p)); fr.paste(d,(x,y),mask(w,h,80*k))
    if car=='gtr': ImageDraw.Draw(fr).rectangle((0,0,1040,80),fill=(12,13,15))
    return fr
if __name__=='__main__':
    import os; os.makedirs('cars',exist_ok=True)
    for car,k,sts in (('gtr',.438,('02_cruise','04_shift','05_limiter_on')),('subaru',.674,('02_cruise','04_shift'))):
        for st in sts: im=comp(car,k,st); im.save(f'cars/{car}_{st}.png'); print(car,st,im.size)
