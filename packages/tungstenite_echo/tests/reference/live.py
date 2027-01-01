"""live.py ECHO: speaks to the program `echo` over pipes, one piece at a time, and waits for each answer before the next piece."""
import sys,subprocess,os,struct,base64,hashlib,select,time
def start(p): return subprocess.Popen([p],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def get(c,want,t=5):
    b=b'';end=time.time()+t
    while not want(b):
        if not select.select([c.stdout],[],[],max(0,end-time.time()))[0]: raise SystemExit(f'no answer in time: {b[:200]!r}')
        d=os.read(c.stdout.fileno(),1<<16)
        if not d: return b
        b+=d
    return b
def put(c,b): os.write(c.stdin.fileno(),b) if len(b)<65536 else (c.stdin.write(b),c.stdin.flush())
def frame(k,b,last=True):
    m=b'\x01\x02\x03\x04';n=len(b)
    h=bytes([(128 if last else 0)|k])+(bytes([128|n]) if n<126 else b'\xfe'+struct.pack('>H',n) if n<65536 else b'\xff'+struct.pack('>Q',n))
    return h+m+bytes(x^m[i%4] for i,x in enumerate(b))
def plain(k,b):
    n=len(b);return bytes([128|k])+(bytes([n]) if n<126 else b'\x7e'+struct.pack('>H',n) if n<65536 else b'\x7f'+struct.pack('>Q',n))+b
def ws(p):
    c=start(p);key=base64.b64encode(b'0123456789abcdef')
    ask=b'GET / HTTP/1.1\r\nHost: h\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: '+key+b'\r\n\r\n'
    put(c,ask[:30]);time.sleep(.05);put(c,ask[30:])
    a=get(c,lambda b:b.endswith(b'\r\n\r\n'))
    assert a.startswith(b'HTTP/1.1 101 ') and base64.b64encode(hashlib.sha1(key+b'258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest()) in a,a
    def say(x,y):
        put(c,x);g=get(c,lambda b:len(b)>=len(y));assert g==y,(x[:20],g[:40],y[:40])
    say(frame(1,'안녕'.encode()),plain(1,'안녕'.encode()))
    say(frame(2,b'\xff\x00'*100),plain(2,b'\xff\x00'*100))
    put(c,frame(1,b'ab',False));say(frame(9,b'hi'),plain(10,b'hi'));say(frame(0,b'cd'),plain(1,b'abcd'))
    say(frame(1,b'x')+frame(1,b'')+frame(2,b'y'),plain(1,b'x')+plain(1,b'')+plain(2,b'y'))
    big=os.urandom(3000000);say(frame(2,big),plain(2,big))
    f=frame(1,b'slow')
    for x in f[:-1]: put(c,bytes([x]))
    say(f[-1:],plain(1,b'slow'))
    say(frame(8,struct.pack('>H',1000)+b'bye'),plain(8,struct.pack('>H',1000)+b'bye'));assert c.wait(5)==0
    for bad,n in ((b'\x81\x01a',1002),(frame(1,b'\xff'),1007),(frame(0,b'a'),1002),(frame(8,struct.pack('>H',1005)),1002)):
        c=start(p);put(c,ask);get(c,lambda b:b.endswith(b'\r\n\r\n'));put(c,bad);g=get(c,lambda b:len(b)>=4);assert g==plain(8,struct.pack('>H',n)),(bad,g);assert c.wait(5)==0
    c=start(p);put(c,b'GET / HTTP/1.1\r\nHost: h\r\n\r\n');g=get(c,lambda b:False);assert g.startswith(b'HTTP/1.1 400 '),g
    print('echo: ok')
ws(sys.argv[1])
