import re,sys
def enum(path,name):
    txt=open(path,encoding='utf-8').read().split('\n')
    out=[];inside=False;val=0
    for l in txt:
        s=l.split("'")[0].strip()
        if re.match(r'(Private|Public)?\s*Enum\s+'+name+r'\b',s): inside=True;val=0;continue
        if inside:
            if s.startswith('End Enum'): break
            if not s: continue
            m=re.match(r'(\w+)\s*(=\s*(.+))?',s)
            if m.group(3): val=int(m.group(3).replace('&H','0x'),0)
            out.append((val,m.group(1)));val+=1
    return out
if __name__=='__main__':
  srv=sys.argv[1];cli=sys.argv[2]
  for n in ['ServerPacketID','ClientPacketID']:
      a=enum(srv,n);b=enum(cli,n)
      print(n,len(a),len(b))
      for i in range(max(len(a),len(b))):
          x=a[i] if i<len(a) else None;y=b[i] if i<len(b) else None
          if x!=y: print('  DIFF',x,y)
