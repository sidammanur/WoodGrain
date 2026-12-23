// min TV(psi) s.t. |grad psi|<=cap, psi fixed on border. PDHG. mode 0 = plain Laplace (harmonic)
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>
int main(int c,char**v){int W=atoi(v[1]),H=atoi(v[2]),mode=atoi(v[3]),it=atoi(v[4]);double pitch=atof(v[5]);
 int n=W*H;float*u=malloc(4*n),*b=malloc(4*n),*px=calloc(n,4),*py=calloc(n,4),*u0=malloc(4*n);unsigned char*ob=malloc(n);
 FILE*f=fopen(v[6],"rb");fread(u,4,n,f);fread(ob,1,n,f);fclose(f);memcpy(b,u,4*n);
 float cap=1.0f/pitch;double tau=0.35*0.25*10,sig=0.35/0.25/10*1.0; // tau*sig*8<1
 for(int k=0;k<it;k++){double ch=0;
  if(k==0)memcpy(b,u,4*n);
  for(int y=0;y<H-1;y++)for(int x=0;x<W-1;x++){int i=y*W+x;
   float gx=b[i+1]-b[i],gy=b[i+W]-b[i];float qx=px[i]+sig*gx,qy=py[i]+sig*gy;
   int o=ob[i]||ob[i+1]||ob[i+W];
   if(o){px[i]=qx;py[i]=qy;continue;}
   if(mode==0){px[i]=qx/(1+sig);py[i]=qy/(1+sig);continue;}
   float zx=qx/sig,zy=qy/sig,m=sqrtf(zx*zx+zy*zy)+1e-12f,t=m-1.0f/sig;if(t<0)t=0;if(t>cap)t=cap;
   px[i]=qx-sig*zx*t/m;py[i]=qy-sig*zy*t/m;}
  for(int y=1;y<H-1;y++)for(int x=1;x<W-1;x++){int i=y*W+x;
   float d=px[i]-px[i-1]+py[i]-py[i-W];float nu=u[i]+tau*d;b[i]=2*nu-u[i];ch+=fabsf(nu-u[i]);u[i]=nu;}
  if(k%5000==4999)fprintf(stderr,"it %d change %.3g\n",k+1,ch/n);}
 f=fopen(v[7],"wb");fwrite(u,4,n,f);fclose(f);}
