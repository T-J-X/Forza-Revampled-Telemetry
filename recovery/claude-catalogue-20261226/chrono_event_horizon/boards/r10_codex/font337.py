"""Extract the project's exact numeral contours, widths and cap measurements for Penpot."""
from pathlib import Path
import sys, json, hashlib
BASE=Path(__file__).resolve().parent
sys.path.insert(0,str(BASE/'packages'))
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.boundsPen import BoundsPen
fonts=Path(sys.argv[1])/'assets'/'fonts'
out={}
for role,file,weight in [('gear','saira-condensed/SairaCondensed-Bold.ttf',700),('speed','saira/Saira[wdth,wght].ttf',300),('index','chakra-petch/ChakraPetch-SemiBold.ttf',600),('label','saira/Saira[wdth,wght].ttf',600)]:
    f=fonts/file
    ft=TTFont(str(f))
    if 'fvar' in ft:ft=instantiateVariableFont(ft,{'wght':weight})
    font=ft.getGlyphSet()
    tab=ft.getBestCmap()
    glyphs={}
    for c in 'ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890 .-/':
        item=font[tab[ord(c)]]
        pen=SVGPathPen(font)
        item.draw(pen)
        bbox=BoundsPen(font)
        item.draw(bbox)
        glyphs[c]=dict(d=pen.getCommands(),box=bbox.bounds,advance=item.width)
    out[role]=dict(font=file,hash=hashlib.sha256(f.read_bytes()).hexdigest(),weight=weight,cap=ft['OS/2'].sCapHeight,glyphs=glyphs)
    print(role,'cap',out[role]['cap'],'advance 0',glyphs['0']['advance'],'shape',glyphs['0']['box'])
(BASE/'outlines337.json').write_text(json.dumps(out,separators=(',',':'))+'\n')
