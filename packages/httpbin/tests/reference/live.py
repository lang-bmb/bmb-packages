"""live.py PROGRAM: speaks to the program over pipes, one piece at a time, and waits for each answer before the next piece."""
import sys,subprocess,os,select,time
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
def http(p):
    c=start(p);full=lambda b:b.endswith(b'}\n')
    for i in range(3):
        put(c,b'GET /get?i=%d HTTP/1.1\r\nHost: h\r\n\r\n'%i);g=get(c,full);assert b'200 OK' in g and b'"i": "%d"'%i in g,g
    put(c,b'POST /post HTTP/1.1\r\nHost: h\r\nContent-Length: 6\r\n\r\nab');time.sleep(.05);assert not select.select([c.stdout],[],[],.1)[0]
    put(c,b'cdef');g=get(c,full);assert b'"data": "abcdef"' in g,g
    put(c,b'POST /post HTTP/1.1\r\nHost: h\r\nContent-Length: 2\r\nExpect: 100-Continue\r\n\r\n')
    g=get(c,lambda b:b.endswith(b'\r\n\r\n'));assert g==b'HTTP/1.1 100 Continue\r\n\r\n',g
    put(c,b'o');put(c,b'k');g=get(c,full);assert g.startswith(b'HTTP/1.1 200') and b'"data": "ok"' in g,g
    put(c,b'GET /ip HTTP/1.1\r\nHost: h\r\nConnection: close\r\n\r\n');g=get(c,full);assert b'Connection: close' in g;assert c.wait(5)==0
    print('httpbin: ok')
http(sys.argv[1])
