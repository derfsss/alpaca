# test art: an ARGB banner for the page and a PNG for the icon
import struct,zlib
def png(name,w,h,px):
    raw=b''.join(b'\0'+bytes(c for x in range(w) for c in px(x,y)) for y in range(h))
    ch=lambda t,d: struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
    open(name,'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+ch(b'IDAT',zlib.compress(raw))+ch(b'IEND',b''))
def icon(x,y):
    if 6<=x<58 and 20<=y<56: return (200,140,70,255) if 28<=x<36 else (225,170,95,255)
    if 28<=x<36 and 4<=y<20 or 20<=y<30 and abs(x-32)<30-y: return (60,150,70,255)
    return (0,0,0,0)
png('icon.png',64,64,icon)
W,H=480,96
def ban(x,y):
    a=255
    for cx,cy in((0,0),(W-1,0),(0,H-1),(W-1,H-1)):   # rounded corners prove alpha works
        dx,dy=abs(x-cx),abs(y-cy)
        if dx<20 and dy<20 and (20-dx)**2+(20-dy)**2>400: a=0
    if (x-60)**2+(y-48)**2<900: return (a,250,220,120)
    return (a,40+x*120//W,90+y,170-x*60//W)
d=bytes(c for y in range(H) for x in range(W) for c in ban(x,y))
open('banner.h','w').write('#define BW %d\n#define BH %d\nstatic const unsigned char banner[]={%s};\n'%(W,H,','.join(map(str,d))))
