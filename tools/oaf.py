import struct,sys,os,collections,mmap
G=r"D:/SteamLibrary/steamapps/common/South Park - The Stick of Truth/"
def load(a):
    f=open(G+a,'rb'); m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
    magic,v1,v2,v3,toc,n=struct.unpack_from('<4sHHIQI',m,0)
    E=[struct.unpack_from('<IQQ',m,0x18+20*i) for i in range(n)]
    names=m[toc:].split(b'\0')
    return m,toc,n,E,[x.decode('latin1') for x in names[:n]]
m,toc,n,E,N=load('data_archive.oaf')
D={x:(o,s) for x,(h,o,s) in zip(N,E)}
def get(x): return m[D[x][0]:D[x][0]+D[x][1]]
def amxtab(b):
    size,magic,fv,av,flags,defsize=struct.unpack_from('<iHBBhh',b,0)
    cod,dat,hea,stp,cip,pub,nat,lib,pv,tags,nt=struct.unpack_from('<11i',b,12)
    def tab(a,z):
        r=[]
        for o in range(a,z,defsize):
            no=struct.unpack_from('<I',b,o+defsize-4)[0]
            r.append(b[no:b.index(b'\0',no)].decode('latin1'))
        return r
    return tab(pub,nat),tab(nat,lib)
def amxdata(b):
    size,magic,fv,av,flags,defsize=struct.unpack_from('<iHBBhh',b,0)
    cod,dat,hea=struct.unpack_from('<3i',b,12)
    body=b[cod:size]
    if flags&4:
        out=[];v=None
        for c in body:
            if v is None: v=-1 if c&0x40 else 0
            v=(v<<7)|(c&0x7f)
            if not c&0x80: out.append(v&(2**64-1)); v=None
        raw=struct.pack('<%dQ'%len(out),*out)
    else: raw=body
    return raw[dat-cod:hea-cod], (flags,len(raw),hea-cod)
def pstr(d,o):
    r=b''
    while o+8<=len(d):
        c=struct.unpack_from('<Q',d,o)[0]
        if not c: break
        p=c.to_bytes(8,'big') if c>255 else bytes([c])
        r+=p.split(b'\0')[0]
        if b'\0' in p and c>255: break
        o+=8
    return r.decode('latin1')
import re
def amxstrings(d):
    # napisy spakowane: 8 znaków na komórkę, big-endian
    out=[];o=0
    while o+8<=len(d):
        s=b'';p=o
        while p+8<=len(d):
            c=d[p:p+8][::-1]; z=c.find(b'\0')
            s+=c if z<0 else c[:z]; p+=8
            if z>=0: break
        if len(s)>1 and all(32<=ch<127 for ch in s): out.append(s.decode()); o=p
        else: o+=8
    return out
