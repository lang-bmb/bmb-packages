"""compare.py DRIVER REFERENCE COUNT SEED: COUNT streams of frames drawn at random, given to tests/driver.bmb
and to the origin (Cargo.toml here); what they send is compared. Where the origin ends with an error and says
nothing, the driver may say one Close more."""
import collections,random,struct,subprocess,sys
D,R,N,S=sys.argv[1:];r=random.Random(int(S));C=r.choice
def frame(b0,b,mask=True,wide=0):
    k=r.randbytes(4);n=len(b);w=wide or (1 if n<126 else 2 if n<65536 else 3)
    h=bytes([b0])+(bytes([mask*128|n]) if w==1 else bytes([mask*128|126])+struct.pack('>H',n) if w==2 else bytes([mask*128|127])+struct.pack('>Q',n))
    return h+(k+bytes(x^k[i%4] for i,x in enumerate(b)) if mask else b)
def body(): return C([b'',b'a','é한'.encode(),b'\xff',r.randbytes(r.randint(0,9)),b'x'*C([125,126,127,300,600,1000,1001])]) if r.random()<.6 else b'hello'
def one():
    o=b''
    for _ in range(r.randint(1,6)):
        q=r.random()
        if q<.45: o+=frame(C([129,130]),body())
        elif q<.7: o+=frame(C([1,2]),body())+b''.join(frame(0,body()) for _ in range(r.randint(0,2)))+frame(128,body())
        elif q<.85: o+=frame(C([137,138]),body()[:125])
        elif q<.93: o+=frame(136,C([b'',struct.pack('>H',C([1000,1001,1005,1006,1016,999,3000,4999,5000]))+body()[:123]]))
        else: o+=frame(C([129,0,128,131,193,9,136]),body(),r.random()<.7,C([0,0,2]))
    return o if r.random()<.8 else o[:r.randint(0,len(o))]
def frames(x):
    i=0
    while len(x)>=i+4:
        n=x[i+1]&127;j=i+2
        if n==126: n=x[i+2]*256+x[i+3];j+=2
        yield x[i:];i=j+n+4*(x[i+1]>>7)
WORDS='881403ea'+b'Protocol violation'.hex()
X=[one() for _ in range(int(N))];t=''.join(f'echo {x.hex() or "."}\n' for x in X).encode()
a,b=(subprocess.run([p],input=t,capture_output=True,check=True).stdout.decode().splitlines() for p in (D,R))
assert len(a)==len(b)==len(X);n=collections.Counter();shown=0
for x,p,q in zip(X,a,b):
    if p==q: n['same']+=1;continue
    u,v=p.split()[0].strip('.'),q.split()[0].strip('.')
    if q.endswith(' wrong') and p.endswith(' end') and u.startswith(v) and len(u)-len(v)==8 and u[-8:] in('880203ea','880203ef','880203f1'): n['same, and a Close']+=1;continue
    if q.endswith(' end') and v[-44:]==WORDS and u==v[:-44]+'880203ea': n['same, and the origin has words in its Close']+=1;continue
    if q.endswith(' wrong') and u.startswith(v) and any(f[0]&15==1 or f[0]&15==0 for f in frames(x)): n['the origin ends in the middle of a text']+=1;continue
    if any(f[1]&127==126 and f[2]*256+f[3]<126 for f in frames(x)) and p.endswith('880203ea end') and v.startswith(u[:-8]): n['a length written too long']+=1;continue
    if ' ' not in q and p.endswith(' end') and u.startswith(v) and len(u)-len(v)==8: n['wrong before the frame is whole']+=1;continue
    n['other']+=1
    if shown<12: shown+=1;print(x.hex()[:160],p[:120],'| origin',q[:120],sep='\n  ')
print(dict(n))
