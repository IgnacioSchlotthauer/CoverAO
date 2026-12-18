import json,re,sys
d=json.load(open(sys.argv[1]))
C=open(sys.argv[2],encoding='utf-8').read().split('\n')
TY={'WriteByte':'Byte','WriteInteger':'Integer','WriteLong':'Long','WriteSingle':'Single','WriteBoolean':'Boolean','WriteASCIIString':'ASCIIString','WriteDouble':'Double','WriteBlock':'Block','WriteASCIIStringFixed':'Fixed',
    'ReadByte':'Byte','ReadInteger':'Integer','ReadLong':'Long','ReadSingle':'Single','ReadBoolean':'Boolean','ReadASCIIString':'ASCIIString','ReadDouble':'Double','ReadBlock':'Block'}
# client writers: find subs containing ".WriteByte(ClientPacketID.X)"
subs=[];cur=None
for i,l in enumerate(C,1):
    m=re.match(r'\s*(Public|Private)?\s*(Sub|Function) (\w+)',l)
    if m: cur={'name':m.group(3),'start':i,'lines':[]}; subs.append(cur)
    if cur: cur['lines'].append((i,l))
cw={}
for s in subs:
    pid=None;seq=[]
    for i,l in s['lines']:
        m=re.search(r'WriteByte\(ClientPacketID\.(\w+)\)',l)
        if m and pid is None: pid=m.group(1); continue
        if pid:
            for mm in re.finditer(r'\.(Write\w+)\(',l):
                if mm.group(1) in TY: seq.append(TY[mm.group(1)])
    if pid: cw.setdefault(pid,[]).append((s['name'],seq))
# client handlers (server->client): Handle* subs reading incomingData/buffer
ch={}
for s in subs:
    if not s['name'].startswith('Handle'): continue
    seq=[]
    for i,l in s['lines']:
        for mm in re.finditer(r'(?i:incomingData|buffer)\.(Read\w+)',l):
            if mm.group(1) in TY: seq.append(TY[mm.group(1)])
    ch[s['name']]=seq
# dispatch in client: Case ServerPacketID.X ... Call HandleY
disp={};last=None
for l in C:
    m=re.search(r'Case ServerPacketID\.(\w+)',l)
    if m: last=m.group(1); continue
    m=re.search(r'Call (Handle\w+)',l)
    if m and last: disp[last]=m.group(1); last=None
print('== cliente→servidor: escritura del cliente vs lectura del server')
for p in d['client']:
    sr=['Block' if f[1]=='Block' else f[1] for f in p['fields']]
    for name,seq in cw.get(p['name'],[('(sin writer)',None)]):
        if seq is None: print('  sin writer en cliente:',p['id'],p['name']); continue
        if seq[1:] if seq and seq[0]=='Byte' and False else seq!=sr:
            print(f"  {p['id']} {p['name']}: cliente {name} {seq} | server {sr}")
print('== servidor→cliente: escritura del server vs lectura del cliente')
for p in d['server']:
    h=disp.get(p['name'])
    if not h: print('  sin handler en cliente:',p['id'],p['name']); continue
    rd=ch.get(h,[])
    if rd and rd[0]=='Byte': rd=rd[1:]  # quita ReadByte del ID
    for w in p['writers']:
        ws=[f[1] for f in w['fields']]
        if ws!=rd: print(f"  {p['id']} {p['name']}: server {w['sub']} {ws} | cliente {h} {rd}")
