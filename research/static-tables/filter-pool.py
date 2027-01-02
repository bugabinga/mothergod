# filter-pool.py <dir>: writes <dir>/tune and <dir>/check, S2-A233's two halves.
# regular files 64 KiB to <16 MiB, roots as S2-A227, order of sha256(path), content-deduped
import os,hashlib,sys,glob
roots=['/etc','/usr/include','/usr/share','/usr/bin']+sorted(glob.glob('/usr/lib/python3*'))
fs=[]
for r in roots:
    for d,_,n in os.walk(r):
        for f in n:
            p=os.path.join(d,f)
            if os.path.islink(p) or not os.path.isfile(p): continue
            s=os.stat(p).st_size
            if 65536<=s<(16<<20) and os.access(p,os.R_OK): fs.append((hashlib.sha256(p.encode()).hexdigest(),p,s))
fs.sort(); seen=set(); out=[]
for h,p,s in fs:
    c=hashlib.sha256(open(p,'rb').read()).digest()
    if c in seen: continue
    seen.add(c); out.append((p,s))
dn=[x for x in out if '/dotnet/' in x[0]]; nd=[x for x in out if '/dotnet/' not in x[0]]
print(len(fs),len(out),len(dn),len(nd),sum(s for _,s in nd),file=sys.stderr)
# all outside dotnet and the first 400 inside it, alternating into the halves
a=nd; b=dn[:400]
t=a[0::2]+b[0::2]; c=a[1::2]+b[1::2]
open(sys.argv[1]+'/tune','w').write('\n'.join(p for p,_ in t)); open(sys.argv[1]+'/check','w').write('\n'.join(p for p,_ in c))
print(sum(s for _,s in t),sum(s for _,s in c),file=sys.stderr)
