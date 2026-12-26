import sys,os,zlib,struct,random
stub,out,mb,damage=sys.argv[1],sys.argv[2],int(sys.argv[3]),len(sys.argv)>4
s=open('script.lua','rb').read(); r=random.Random(1); block=r.randbytes(1<<20); c=0
with open(out,'wb') as f:
    f.write(open(stub,'rb').read())
    for i in range(mb):
        b=struct.pack('>I',i)+block[4:]; c=zlib.crc32(b,c)
        if damage and i==mb//2: b=b[:500]+bytes([b[500]^1])+b[501:]
        f.write(b)
    f.write(s+b'ALPT'+struct.pack('>III',len(s),mb<<20,c))
print(out,os.path.getsize(out))
