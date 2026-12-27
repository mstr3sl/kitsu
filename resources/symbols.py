"""Run with fonttools and brotli to rebuild Kitsu's small set of prompt symbols."""
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from math import cos, sin, pi
glyphs={}
def shape(*pts):
    pts=[(int(x*44-45),int((17-y)*44-90)) for x,y in pts]
    pen.moveTo(pts[0])
    for pt in pts[1:]: pen.lineTo(pt)
    pen.closePath()
def circle(x,y,r,reverse=False):
    shape(*[(x+r*cos(i*pi/10),y+r*sin(i*pi/10)) for i in (range(19,-1,-1) if reverse else range(20))])
def store(name):
    global pen
    glyphs[name]=pen.glyph()
    pen=TTGlyphPen(None)
pen=TTGlyphPen(None)
store('.notdef')
shape((2,1),(7,5),(13,5),(18,1),(17,10),(19,12),(10,19),(1,12),(3,10))
shape((4,10),(8,15),(8,11))
shape((12,11),(12,15),(16,10))
store('fox')
shape((1,5),(2,4),(8,4),(10,6),(17,6),(19,8),(19,9),(1,9))
shape((1,10),(19,10),(18,16),(17,17),(3,17),(2,16))
store('folder')
for x,y in [(5,4),(5,16),(15,5)]:
    circle(x,y,3.5);circle(x,y,1.5,True)
shape((4,7),(6,7),(6,13),(4,13))
shape((14,8),(16,8),(16,10),(14,12),(7,14),(6,12),(13,10),(14,9))
store('git')
circle(10,6,4.25)
shape((1.5,18),(2,15),(4,12.5),(7,11.5),(13,11.5),(16,12.5),(18,15),(18.5,18))
store('person')
shape((11,1),(3,12),(9,12),(7,19),(17,7),(11,7),(14,1))
store('bolt')
shape((6,3),(9,3),(16,10),(9,17),(6,17),(12,10))
store('next')
font=FontBuilder(1000,isTTF=True)
font.setupGlyphOrder(list(glyphs))
font.setupCharacterMap({0xe830+i:k for i,k in enumerate(list(glyphs)[1:])})
font.setupGlyf(glyphs)
font.setupHorizontalMetrics({k:(600,0 if k=='.notdef' else glyphs[k].xMin) for k in glyphs})
font.setupHorizontalHeader(ascent=900,descent=-250)
font.setupNameTable({'familyName':'Kitsu Symbols','styleName':'Regular','psName':'KitsuSymbols-Regular'})
font.setupOS2(sTypoAscender=900,sTypoDescender=-250,usWinAscent=900,usWinDescent=250)
font.setupPost()
font.font.flavor='woff2'
font.save('ui/art/symbols.woff2')
