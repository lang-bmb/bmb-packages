"""compare.py PROGRAM COUNT SEED [OUT]: sends COUNT requests drawn at random to the
program and to httpbin (Python, `pip install httpbin==0.10.4`) and compares the code
and, of an answer 200, every byte of the body. Answers that differ only in the ways
that ORIGIN.md tells are counted by themselves. With OUT, writes the requests whose
answers are the same to a file of cases."""
import sys,random,json,subprocess,io,logging,warnings
from urllib.parse import unquote_to_bytes
logging.disable(50)
from httpbin import app
app.json.ensure_ascii=False
sys.stdout.reconfigure(errors='surrogateescape')
def origin(m,target,hs,body):
    path,_,q=target.partition('?')
    env={'REQUEST_METHOD':m,'SCRIPT_NAME':'','PATH_INFO':unquote_to_bytes(path).decode('latin1'),'QUERY_STRING':q,'SERVER_NAME':'x','SERVER_PORT':'80','SERVER_PROTOCOL':'HTTP/1.1','wsgi.version':(1,0),'wsgi.url_scheme':'http','wsgi.input':io.BytesIO(body),'wsgi.errors':sys.stderr,'wsgi.multithread':False,'wsgi.multiprocess':False,'wsgi.run_once':False,'REMOTE_ADDR':'','REQUEST_URI':target,'RAW_URI':target}
    for k,v in hs:
        n=k.upper().replace('-','_'); n=n if n in('CONTENT_TYPE','CONTENT_LENGTH') else 'HTTP_'+n
        env[n]=env[n]+', '+v if n in env and n!='CONTENT_LENGTH' else v
    st=[]
    b=b''.join(app.wsgi_app(env,lambda s,h,e=None: st.append((s,h))))
    return int(st[0][0][:3]),b
r=random.Random(int(sys.argv[3])); C=r.choice
W=['a','b','B','a b','x','é','한','"','\\','\t','','q=1','&','%','+','😀','/']
def word(): return ''.join(C(W) for _ in range(C([1,1,2])))
from urllib.parse import quote,quote_plus
def form(): return '&'.join(C(['%s=%s','%s=%s','%s=%s','%s'])%((quote_plus(word()),quote_plus(word()))) if 0 else quote_plus(word())+C(['=','=','=',''])+quote_plus(word()) for _ in range(r.randint(0,4)))
def js(d=0):
    k=r.randint(0,9 if d<3 else 5)
    if k<2: return json.dumps(word(),ensure_ascii=C([True,False]))
    if k==2: return C(['true','false','null'])
    if k<6: return C(['0','-1','12','2.5','100000','-0.25'])
    s=C([',',' , ',',\n'])
    if k<8: return '['+s.join(js(d+1) for _ in range(r.randint(0,3)))+']'
    return '{'+s.join(json.dumps(C('abcé'))+C([':',' : '])+js(d+1) for _ in range(r.randint(0,4)))+'}'
def multipart():
    o=b''
    for _ in range(r.randint(0,3)):
        o+=b'--Bx\r\nContent-Disposition: form-data; name="'+C(['a','b','a b','é']).encode()+b'"'
        f=r.random()<.5
        if f: o+=b'; filename="t.x"'
        o+=b'\r\n'
        if f and r.random()<.6: o+=b'Content-Type: '+C([b'text/plain',b'image/png'])+b'\r\n'
        o+=b'\r\n'+C([b'',b'hi',b'\xff\x00',b'l1\r\nl2','é'.encode()])+b'\r\n'
    return o+b'--Bx--\r\n'
def one():
    m=C(['GET']*4+['POST']*5+['PUT','PATCH','DELETE'])
    p=C(['/'+m.lower()]*8+['/anything','/anything/x/y','/headers','/cookies','/ip','/user-agent','/nope','/get','/post'])
    q='?'+form() if r.random()<.5 else ''
    h=[('Host',C(['h','example.org:8080'])),('User-Agent','t/1')]; b=b''
    if p=='/cookies' or r.random()<.1: h.append(('Cookie',C(['a=1','b=1; a=2; a=3','a="1"; c=x=y','a=1;b=2','']))) 
    if r.random()<.2: h.append((C(['X-one','x-TWO','X-Forwarded-For']),C(['1','a, b','"q"'])))
    if r.random()<.1: h+= [('X-Dup','1'),('x-dup','2')]
    if m!='GET':
        k=r.random()
        if k<.3: h.append(('Content-Type',C(['application/x-www-form-urlencoded','application/x-www-form-urlencoded; charset=utf-8'])));b=form().encode()
        elif k<.6: h.append(('Content-Type','application/json'));b=js().encode()
        elif k<.9: h.append(('Content-Type','multipart/form-data; boundary=Bx'));b=multipart()
        else: b=C([b'',b'text','é'.encode(),b'\xff\xfe',b'{',b'[1,2'])
        h.append(('Content-Length',str(len(b))))
    return m,p+q,h,b
rows=[one() for _ in range(int(sys.argv[2]))]
def request(m,t,h,b): return ('%s %s HTTP/1.1\r\n'%(m,t)).encode()+b''.join(('%s: %s\r\n'%x).encode() for x in h)+b'\r\n'+b
raw=b''.join(request(*x) for x in rows)
if __name__=='__main__':
    out=subprocess.run([sys.argv[1]],input=raw,capture_output=True).stdout
    import re,collections
    K=collections.Counter()
    def known(t,h,b):
        s=set(); H=dict(h)
        if '%' in t or t.endswith('?'): s.add('url')
        if '"' in H.get('Cookie',''): s.add('cookies')
        if 'X-Forwarded-For' in H: s.add('headers')
        n=re.findall(rb'name="([^"]*)"; filename',b)
        if len(n)!=len(set(n)): s.add('files')
        return s
    i=0;bad=0;cases=[];why=collections.Counter()
    for m,t,h,b in rows:
        e=out.find(b'\r\n\r\n',i)
        if e<0: print('no answer',m,t,h,b); break
        head=out[i:e].decode(); n=int(head.split('Content-Length: ')[1].split('\r\n')[0]); body=out[e+4:e+4+n]; at=i; i=e+4+n
        code=int(head[9:12]); oc,ob=origin(m,t,h,b)
        same=code==oc and (code!=200 or body==ob)
        if not same and code==oc==200:
            try:
                x,y=json.loads(body),json.loads(ob); d=[k for k in {**x,**y} if x.get(k,0)!=y.get(k,0)] or ['layout']
            except Exception as ex: d=['nojson']
        else: d=['code']
        if same: cases.append((m,t,h,b,out[at:i]))
        if not same and set(d)<=known(t,h,b): K[tuple(sorted(d))]+=1; continue
        if not same:
            bad+=1; why[tuple(sorted(d))]+=1
            if why[tuple(sorted(d))]<=2: print(m,t,h[2:],b[:200],'\n  ',code,oc,d,[(x.get(k),y.get(k)) for k in d] if d[0] not in('code','layout','nojson') else (body[-300:],ob[-300:]))
    print(len(rows),'differ',bad,why,'known',K)
    if len(sys.argv)>4:
        def esc(b): return ''.join(chr(c) if 32<=c<127 and c not in(92,124) else '\\n' if c==10 else '\\x%02x'%c for c in b)
        with open(sys.argv[4],'w') as f:
            f.write('# Requests drawn at random; the code and the body are what httpbin answers.\n')
            for m,t,h,b,o in cases:
                f.write('|%s|%s\n'%(esc(request(m,t,h,b)),esc(o)))
