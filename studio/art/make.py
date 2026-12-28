"""Draws studio.ico, the icon of Alpaca Studio, and studio.png for its windows. Needs Pillow. Everything is drawn here;
coordinates are those of a 64 x 64 icon. Up to 32 x 32 there is less in it and it is larger, or nothing could be made out."""
import os
from PIL import Image, ImageDraw
S = 16; here = os.path.dirname(os.path.abspath(__file__)); L = (48, 40, 56, 255)
class C:
    def __init__(s): s.im=Image.new('RGBA',(64*S,64*S)); s.d=ImageDraw.Draw(s.im)
    def poly(s,p,c,w=1.4,line=L):
        q=[(x*S,y*S) for x,y in p]; s.d.polygon(q,fill=c)
        if w: s.d.line(q+q[:2],fill=line,width=int(w*S),joint='curve')
    def oval(s,x,y,rx,ry,c,w=1.4,line=L):
        b=lambda k:[(x-rx-k)*S,(y-ry-k)*S,(x+rx+k)*S,(y+ry+k)*S]
        if w: s.d.ellipse(b(w/2),fill=line)
        s.d.ellipse(b(-w/2 if w else 0),fill=c)
    def puffs(s,l,c,w=1.4):
        for x,y,r in l: s.d.ellipse([(x-r-w/2)*S,(y-r-w/2)*S,(x+r+w/2)*S,(y+r+w/2)*S],fill=L)
        for x,y,r in l: s.d.ellipse([(x-r+w/2)*S,(y-r+w/2)*S,(x+r-w/2)*S,(y+r-w/2)*S],fill=c)
    def round(s,x0,y0,x1,y1,r,c,w=1.4,line=L): s.d.rounded_rectangle([x0*S,y0*S,x1*S,y1*S],r*S,fill=c,outline=line if w else None,width=int(w*S))
WOOL=(250,240,222,255); SHADE=(232,214,184,255); FACE=(214,170,122,255); NOSE=(92,62,48,255); PINK=(240,190,170,255)
def head(c,cx,top,k,neck=None):
    """An alpaca from the front. top: the tips of the ears."""
    X=lambda x:cx+x*k; Y=lambda y:top+y*k
    if neck:
        n=(neck-top)/k
        c.poly([(X(-9),Y(26)),(X(9),Y(26)),(X(11),Y(n)),(X(-11),Y(n))],WOOL)
    for m in (-1,1):
        c.poly([(X(m*7),Y(13)),(X(m*10),Y(1)),(X(m*14.5),Y(0)),(X(m*15),Y(8)),(X(m*12),Y(15))],WOOL)
        c.poly([(X(m*9.5),Y(11)),(X(m*11.5),Y(3.5)),(X(m*13.2),Y(8)),(X(m*11.2),Y(12))],PINK,0)
    c.puffs([(X(x),Y(y),r*k) for x,y,r in ((-9,17,6),(9,17,6),(-10,25,6),(10,25,6),(-7,32,6),(7,32,6),(0,34,7),(-5,11,6),(5,11,6),(0,8,6.5))],WOOL)
    c.oval(X(0),Y(25),8.6*k,11*k,FACE)
    c.puffs([(X(x),Y(y),r*k) for x,y,r in ((-4.5,13,4.6),(4.5,13,4.6),(0,11.5,5.2))],WOOL,1.0)
    c.d.ellipse([X(-4.5)*S,Y(9)*S,X(4.5)*S,Y(16.5)*S],fill=WOOL)
    c.oval(X(0),Y(30),5.6*k,4.8*k,(244,222,190,255),0)
    for m in (-1,1):
        c.oval(X(m*4.8),Y(22.3),1.9*k,2.3*k,(30,24,34,255),0)
        c.oval(X(m*4.8-.6),Y(21.5),.7*k,.7*k,(255,255,255,255),0)
    c.poly([(X(-2.6),Y(27.6)),(X(2.6),Y(27.6)),(X(0),Y(30.2))],NOSE,0)
    c.d.line([(X(0)*S,Y(30)*S),(X(0)*S,Y(31.8)*S)],fill=NOSE,width=int(1*k*S))
    c.d.arc([X(-3)*S,Y(29)*S,X(3)*S,Y(33)*S],25,155,fill=NOSE,width=int(1*k*S))
def box_back(c): c.poly([(10,37),(54,37),(50,30),(14,30)],(104,68,36,255))
def box_front(c):
    c.poly([(8,38),(56,38),(53,62),(11,62)],(204,150,88,255))
    c.poly([(8,38),(2,44),(24,45),(30,38)],(230,184,124,255)); c.poly([(56,38),(62,44),(40,45),(34,38)],(230,184,124,255))
def large():
    c = C(); box_back(c); head(c, 32, 1.5, 1.0, neck=48); box_front(c); return c.im
def small(w):
    """w: the lines, as wide as about one pixel."""
    c = C()
    for m in (-1, 1): c.poly([(32+m*8, 16), (32+m*12, 1), (32+m*19, 1), (32+m*19, 18)], WOOL, w)
    c.puffs([(32+x, y, r) for x, y, r in ((-12, 22, 10), (12, 22, 10), (-11, 34, 10), (11, 34, 10), (0, 14, 11), (0, 38, 11))], WOOL, w)
    c.oval(32, 30, 11, 13, FACE, 0)
    c.puffs([(32+x, 15, 7) for x in (-5, 5)], WOOL, 0)
    for m in (-1, 1): c.oval(32+m*5.6, 27, 2.7, 3.4, (30, 24, 34, 255), 0)
    c.oval(32, 37, 4, 2.7, NOSE, 0)
    c.poly([(6, 44), (58, 44), (54, 63), (10, 63)], (204, 150, 88, 255), w)
    c.poly([(6, 43), (58, 43), (58, 49), (6, 49)], (232, 188, 128, 255), 0)
    return c.im
def at(n): return (small(4.2 if n <= 16 else 3.2 if n <= 24 else 2.6) if n <= 32 else large()).resize((n, n), Image.LANCZOS)
sizes = (16, 20, 24, 32, 40, 48, 64, 128, 256); l = [at(n) for n in sizes]
l[-1].save(os.path.join(here, 'studio.ico'), sizes=[(n, n) for n in sizes], append_images=l[:-1])
l[-1].save(os.path.join(here, 'studio.png'), optimize=True)
