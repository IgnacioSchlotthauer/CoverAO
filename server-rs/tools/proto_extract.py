import re,sys,json
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0])
from enums import enum
path=sys.argv[1]
L=open(path,encoding='utf-8').read().split('\n')
cp=enum(path,'ClientPacketID'); sp=enum(path,'ServerPacketID')
# subs
subs={};cur=None
for i,l in enumerate(L,1):
    m=re.match(r'\s*(Public |Private )?(Sub|Function)\s+(\w+)',l)
    if m: cur=m.group(3);subs[cur]={'start':i,'lines':[]};continue
    if re.match(r'\s*End (Sub|Function)',l): 
        if cur: subs[cur]['end']=i
        cur=None;continue
    if cur: subs[cur]['lines'].append((i,l))
# dispatch
disp={};last=None
for i,l in enumerate(L,1):
    m=re.search(r'Case ClientPacketID\.(\w+)',l)
    if m: last=m.group(1);continue
    m=re.search(r'Call (Han\w+)\(',l)
    if m and last and i<1300: disp[last]=m.group(1);last=None
RD=re.compile(r'\.(Read|Peek)(Byte|Integer|Long|Single|Double|Boolean|ASCIIStringFixed|ASCIIString|UnicodeString|Block)\b')
WR=re.compile(r'\.Write(Byte|Integer|Long|Single|Double|Boolean|ASCIIStringFixed|ASCIIString|UnicodeString|Block)\((.*)\)\s*$')
out={'client':[],'server':[]}
for v,n in cp:
    h=disp.get(n); rec={'id':v,'name':n,'handler':h,'fields':[],'start':None}
    if h and h in subs:
        rec['start']=subs[h]['start']
        first=True
        for i,l in subs[h]['lines']:
            s=l.split("'")[0]
            m=RD.search(s)
            if m and m.group(1)=='Read':
                if first and m.group(2)=='Byte': first=False; continue
                first=False
                lhs=s.split('=')[0].strip() if '=' in s.split('.Read')[0] else '(descartado)'
                rec['fields'].append((i,m.group(2),lhs,s.strip()))
    out['client'].append(rec)
# server writers
spn={n:v for v,n in sp}
writers={}
for name,sb in subs.items():
    pid=None;fields=[]
    for i,l in sb['lines']:
        s=l.split("'")[0]
        m=re.search(r'WriteByte\(ServerPacketID\.(\w+)\)',s)
        if m and pid is None: pid=m.group(1); continue
        if pid:
            m=WR.search(s)
            if m: fields.append((i,m.group(1),m.group(2).strip()))
    if pid: writers.setdefault(pid,[]).append({'sub':name,'start':sb['start'],'fields':fields})
for v,n in sp:
    out['server'].append({'id':v,'name':n,'writers':writers.get(n,[])})
json.dump(out,open(sys.argv[2],'w'),ensure_ascii=False,indent=1)
print('client handlers',sum(1 for r in out['client'] if r['handler']),'/',len(cp))
print('server with writers',sum(1 for r in out['server'] if r['writers']),'/',len(sp))
print('no handler:',[r['name'] for r in out['client'] if not r['handler']])
print('no writer:',[r['name'] for r in out['server'] if not r['writers']])

def depth_map(lines):
    d=0;res={}
    for i,l in lines:
        s=l.split("'")[0].strip()
        res[i]=d
        if re.match(r'(If|ElseIf)\b.*\bThen$',s) and not s.startswith('ElseIf'): d+=1
        elif re.match(r'End If\b',s): d-=1
        elif re.match(r'For\b',s): d+=1
        elif re.match(r'Next\b',s): d-=1
        elif re.match(r'Do\b',s): d+=1
        elif re.match(r'Loop\b',s): d-=1
        elif re.match(r'Select Case\b',s): d+=1
        elif re.match(r'End Select\b',s): d-=1
        elif re.match(r'(Else|ElseIf|Case)\b',s): pass
        res[i]=min(res[i],d) if False else res[i]
    return res
def minlen(sb):
    for i,l in sb['lines'][:15]:
        m=re.search(r'incomingData\.length\s*<\s*(\d+)',l)
        if m: return int(m.group(1))
    return None
TY={'Byte':'u8','Integer':'i16','Long':'i32','Single':'f32','Double':'f64','Boolean':'bool(u8)','ASCIIString':'str16','ASCIIStringFixed':'strFixed','UnicodeString':'ustr16','Block':'bloque'}
md=[]
md.append('## Cliente → Servidor (`ClientPacketID`)\n')
md.append('Formato: `[u8 id][campos...]`. "len mín" = chequeo `incomingData.length < N` del handler (si existe). Campos marcados con ⚠ se leen dentro de un `If`/`For`/`Select` (condicionales o repetidos; ver código).\n')
for r in out['client']:
    h=r['handler'];sb=subs.get(h)
    dm=depth_map(sb['lines']) if sb else {}
    ml=minlen(sb) if sb else None
    md.append(f"### {r['id']} `{r['name']}` → `{h}` (Protocol.bas:{r['start']})" + (f" — len mín {ml}" if ml else ''))
    if not r['fields']: md.append('Sin campos.\n'); continue
    md.append('| # | tipo | variable | línea |'); md.append('|---|---|---|---|')
    for k,(i,t,v,src) in enumerate(r['fields'],1):
        flag=' ⚠' if dm.get(i,0)>0 else ''
        md.append(f"| {k} | {TY[t]}{flag} | `{v}` | {i} |")
    md.append('')
md.append('\n## Servidor → Cliente (`ServerPacketID`)\n')
md.append('Formato: `[u8 id][campos...]`. Se listan todas las rutinas que emiten el paquete (`Write*` escribe al buffer del usuario, `PrepareMessage*` arma un string para `SendData`).\n')
for r in out['server']:
    md.append(f"### {r['id']} `{r['name']}`")
    for w in r['writers']:
        sb=subs[w['sub']];dm=depth_map(sb['lines'])
        md.append(f"- `{w['sub']}` (Protocol.bas:{w['start']})")
        if w['fields']:
            md.append('\n  | # | tipo | expresión | línea |\n  |---|---|---|---|')
            for k,(i,t,e) in enumerate(w['fields'],1):
                flag=' ⚠' if dm.get(i,0)>0 else ''
                e=e.replace('|','\\|')
                md.append(f"  | {k} | {TY[t]}{flag} | `{e}` | {i} |")
    md.append('')
open(sys.argv[3],'w').write('\n'.join(md))
