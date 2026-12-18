import struct,os,sys
files={f.lower():f for f in os.listdir('.')}
def parse(m,verbose=False):
    b=open(files[f'mapa{m}.csm'],'rb').read();p=0
    def rd(fmt,n=1):
        nonlocal p;sz=struct.calcsize('<'+fmt);out=[struct.unpack_from('<'+fmt,b,p+i*sz) for i in range(n)];p+=sz*n;return out
    h=rd('10i')[0];nb,l2,l3,l4,nt,nl,npart,nnpc,nobj,nte=h
    xmax,xmin,ymax,ymin=rd('4h')[0]
    p+=182
    p+=(xmax-xmin+1)*(ymax-ymin+1)*4
    secs=[('bloq','2h',nb),('l2','2hi',l2),('l3','2hi',l3),('l4','2hi',l4),('trig','3h',nt),('part','2hi',npart),('luces','2hiB',nl),('objs','4h',nobj),('npcs','3h',nnpc),('te','5h',nte)]
    res={}
    for name,fmt,n in secs:
        st=p;v=rd(fmt,n);res[name]=v
        badc=[x for x in v if not(1<=x[0]<=100 and 1<=x[1]<=100)]
        if verbose or badc: print(m,name,n,'start',st,'bad',len(badc), v[:3], badc[:3])
    return p,len(b),res
if __name__=='__main__':
    for m in map(int,sys.argv[1:]):
        print(parse(m,True)[:2])
