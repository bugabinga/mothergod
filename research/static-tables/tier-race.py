# tier-race.py <list> <files> <rounds>: the list's first files of 4 MiB or more outside dotnet.
# whole files as processes, stdin to stdout, one at a time; encode and decode the quicker of N rounds, order alternating
import subprocess,sys,time,os
B=os.path.join(os.path.dirname(os.path.abspath(__file__)),'target/release/static-tables')
fs=[p for p in open(sys.argv[1]).read().split('\n') if p and '/dotnet/' not in p and os.path.getsize(p)>=4<<20][:int(sys.argv[2])]
N=int(sys.argv[3])
T={'T1 none':([B,'c','f14','fast','n','1024','64','4'],[B,'d','4']),'T1 fixed':([B,'c','f14','fast','s','1024','64','4'],[B,'d','4']),'T1 pick':([B,'c','f14','fast','y','1024','64','4'],[B,'d','4']),'gzip -1':(['gzip','-1'],['gzip','-d']),'zstd -1':(['zstd','-1','-c','-q'],['zstd','-d','-c','-q']),'xz -0':(['xz','-0','-c'],['xz','-d','-c'])}
def run(c,d):
    t=time.perf_counter(); o=subprocess.run(c,input=d,stdout=subprocess.PIPE,check=True).stdout; return o,time.perf_counter()-t
D=[open(f,'rb').read() for f in fs]; n=sum(map(len,D)); print(len(fs),'files',n,'bytes')
e={k:[1e9]*len(D) for k in T}; u={k:[1e9]*len(D) for k in T}; z={k:0 for k in T}
for r in range(N):
    ks=list(T)[::1 if r%2==0 else -1]
    for i,d in enumerate(D):
        for k in ks:
            if r and k=='T1 pick': continue
            o,t=run(T[k][0],d); e[k][i]=min(e[k][i],t)
            if r==0: z[k]+=len(o)
            x,t=run(T[k][1],o); u[k][i]=min(u[k][i],t); assert x==d,(k,fs[i])
for k in T: print(f'{k:<9} {z[k]:>10} {8*z[k]/n:.6f} b/B  encode {n/1e6/sum(e[k]):8.1f}  decode {n/1e6/sum(u[k]):8.1f} MB/s')
