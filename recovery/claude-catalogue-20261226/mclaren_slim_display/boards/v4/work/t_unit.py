import time
from hw import *; from parts import *
t=time.time(); c=Canvas(-740,-206,1480,412); unit(c); save('t_unit.png',down(c.rgb)); print(time.time()-t)
from PIL import Image
im=Image.open('t_unit.png'); im.crop((20,0,560,200)).resize((1620,600),Image.LANCZOS).save('t_unit3x.png')
