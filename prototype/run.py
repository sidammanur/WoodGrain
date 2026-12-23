import numpy as np,subprocess,sys,time,contourpy
from shapely.geometry import LineString
from shapely import STRtree
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
def case(name,W,H,N,pin,pitch,offs,obs,iters):
    yy,xx=np.mgrid[0:H,0:W]
    ob=np.zeros((H,W),np.uint8)
    for o in obs:
        if o[0]=='c': ob|=((xx-o[1])**2+(yy-o[2])**2<=o[3]**2).astype(np.uint8)
        else: ob|=((abs(xx-o[1])<=o[3])&(abs(yy-o[2])<=o[4])).astype(np.uint8)
    y0=(H-N*pin)/2
    ramp=lambda o:np.clip((np.arange(H)-(y0+o))/pin,0,N)
    L,Rr=ramp(-offs/2),ramp(offs/2)
    u=L[:,None]*(1-xx/(W-1))+Rr[:,None]*(xx/(W-1)); u[0]=0;u[-1]=N
    open('in.bin','wb').write(u.astype(np.float32).tobytes()+ob.tobytes())
    res={};paths={}
    for mode,lab in((0,'harmonic'),(1,'capped TV')):
        t=time.time();subprocess.run(['./field',str(W),str(H),str(mode),str(iters),str(pitch),'in.bin','out.bin'],check=True,stderr=subprocess.DEVNULL);t=time.time()-t
        s=np.fromfile('out.bin',np.float32).reshape(H,W)
        cg=contourpy.contour_generator(z=s);ls=[]
        for k in range(N):
            c=cg.lines(k+.5);c=[l for l in c if len(l)>5]
            ls.append(LineString(max(c,key=len)))
            if len(c)>1: print('  multi-piece level',k,[len(l) for l in c])
        paths[lab]=ls;g=np.hypot(np.diff(s,axis=1)[:-1],np.diff(s,axis=0)[:,:-1])
        res[lab]=(sum(l.length for l in ls),N,min(ls[i].distance(ls[i+1]) for i in range(N-1)),t)
    mid=N/2
    pins=[(int(round(y0-offs/2+(k+.5)*pin)),int(round(y0+offs/2+(k+.5)*pin)),k) for k in range(N)]
    best=None
    for lab,key in(('top-down',lambda k:k),('bottom-up',lambda k:-k),('centre-out',lambda k:abs(k+.5-mid)),('outside-in',lambda k:-abs(k+.5-mid))):
        o=sorted(pins,key=lambda p:key(p[2]))
        open('a.bin','wb').write(ob.tobytes()+np.int32(N).tobytes()+np.array(o,np.int32).tobytes())
        t=time.time();out=subprocess.run(['./astar',str(W),str(H),str(pitch),'a.bin'],capture_output=True,text=True).stdout;t=time.time()-t
        ls={}
        for l in out.splitlines():
            w=l.split()
            if w[1]=='1':ls[int(w[0])]=(float(w[2]),LineString([(int(i)%W,int(i)//W) for i in w[3:]]))
        r=(sum(a for a,_ in ls.values()),len(ls),lab,t,ls)
        print('  A*45',lab,'routed',r[1],'/',N,'len %.0f'%r[0],'%.1fs'%t)
        if best is None or(r[1],-r[0])>(best[1],-best[0]):best=r
    ks=sorted(best[4]);md=min((best[4][a][1].distance(best[4][b][1]) for a,b in zip(ks,ks[1:])),default=0)
    print(name,{k:tuple(round(x,2) for x in v) for k,v in res.items()},'best45',best[2],round(best[0]),best[1],round(md,2))
    # same-net comparison
    sub=sum(paths['capped TV'][k].length for k in ks);print('  same nets: TV %.0f vs 45 %.0f  (%.1f%%)'%(sub,best[0],100*(1-sub/best[0])))
    fig,ax=plt.subplots(1,3,figsize=(21,7*H/W+1))
    for a,(lab,ls) in zip(ax,[*paths.items(),('45 A*',[best[4][k][1] for k in ks])]):
        a.imshow(ob,cmap='Greys',vmax=3);[a.plot(*l.xy,lw=.8,c='#a35') for l in ls];a.set_title(f'{name}: {lab}')
    plt.tight_layout();plt.savefig(name+'.png',dpi=60);plt.close()
case('A',600,440,50,6,4,0,[('c',300,220,50)],15000)
case('B',600,440,50,6,4,60,[('c',300,220,50)],15000)
case('C',600,400,50,5,4,0,[('r',300,200,40,85)],15000)
