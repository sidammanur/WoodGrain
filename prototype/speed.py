import numpy as np,subprocess,time,contourpy
from shapely.geometry import LineString
def go(s,iters,capm=1.0,kind='C',tall=None):
    W,H=600//s,(400 if kind=='C' else 440)//s;N=50;pin=(5 if kind=='C' else 6)/s;p=4/s
    yy,xx=np.mgrid[0:H,0:W]
    if kind=='C': ob=((abs(xx-300/s)<=40/s)&(abs(yy-200/s)<=(tall or 85)/s)).astype(np.uint8)
    else: ob=((xx-300/s)**2+(yy-220/s)**2<=(50/s)**2).astype(np.uint8)
    y0=(H-N*pin)/2;r=np.clip((np.arange(H)-y0)/pin,0,N);u=np.repeat(r[:,None],W,1);u[0]=0;u[-1]=N
    open('s.bin','wb').write(u.astype(np.float32).tobytes()+ob.tobytes())
    t=time.time();subprocess.run(['./field',str(W),str(H),'1',str(iters),str(p*capm),'s.bin','so.bin'],stderr=subprocess.DEVNULL,check=True);t=time.time()-t
    z=np.fromfile('so.bin',np.float32).reshape(H,W);g=contourpy.contour_generator(z=z)
    ls=[LineString(max(g.lines(k+.5),key=len)) for k in range(N)]
    gm=np.hypot(np.diff(z,axis=1)[:-1],np.diff(z,axis=0)[:,:-1])[~(ob[:-1,:-1]|ob[1:,:-1]|ob[:-1,1:]).astype(bool)].max()
    print(f'{kind} tall={tall} scale1/{s} {W}x{H} it={iters} capx{capm} len={sum(l.length for l in ls)*s:.0f} minspace={min(a.distance(b) for a,b in zip(ls,ls[1:]))*s:.2f} (need 4) maxgrad/cap={gm*p:.3f} t={t*1000:.0f}ms',flush=True)
for a in((4,500),(4,1500),(4,4000),(2,1500),(2,4000)): go(*a)
for m in(1.03,1.06): go(2,6000,m)
# room beside the block: (200-tall)*2 units; 50 wires need about 50*4=200 -> limit near tall=100
for t in(95,105,120): go(2,8000,1.0,'C',t)
