// sequential 45-degree A* router; spacing disc blocked around routed wires
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>
typedef struct{float f;int i;}N;static N*h;static int hn;
static void push(float f,int i){int k=hn++;while(k&&h[(k-1)/2].f>f){h[k]=h[(k-1)/2];k=(k-1)/2;}h[k]=(N){f,i};}
static N pop(){N r=h[0],l=h[--hn];int k=0;for(;;){int c=2*k+1;if(c>=hn)break;if(c+1<hn&&h[c+1].f<h[c].f)c++;if(h[c].f>=l.f)break;h[k]=h[c];k=c;}h[k]=l;return r;}
int main(int c,char**v){int W=atoi(v[1]),H=atoi(v[2]),nn;float p=atof(v[3]);int n=W*H;unsigned char*ob=malloc(n);float*g=malloc(4*n);int*pr=malloc(4*n);h=malloc(sizeof(N)*n*9);
 FILE*f=fopen(v[4],"rb");fread(ob,1,n,f);fread(&nn,4,1,f);int*q=malloc(12*nn);fread(q,12,nn,f);fclose(f);
 short*own=calloc(n,2);int R=ceil(p);
 // reserve pin neighbourhoods
 #define D(ax,id) for(int dy=-R;dy<=R;dy++)for(int dx=-R;dx<=R;dx++){int X=(ax)%W+dx,Y=(ax)/W+dy;if(X>=0&&X<W&&Y>=0&&Y<H&&dx*dx+dy*dy<p*p-1e-3){short*o=&own[Y*W+X];*o=(*o==0||*o==(id))?(id):-1;}}
 for(int k=0;k<nn;k++){D(q[3*k]*W,q[3*k+2]+1);D(q[3*k+1]*W+W-1,q[3*k+2]+1);}
 int dx[]={1,1,1,0,0,-1,-1,-1},dy[]={0,1,-1,1,-1,0,1,-1};
 for(int k=0;k<nn;k++){int s=q[3*k]*W,t=q[3*k+1]*W+W-1,id=q[3*k+2]+1;for(int i=0;i<n;i++)g[i]=1e9;hn=0;g[s]=0;pr[s]=-1;push(0,s);int ok=0;
  while(hn){N a=pop();int i=a.i;if(i==t){ok=1;break;}int x=i%W,y=i/W;float hh;{float ax=W-1-x,ay=abs(t/W-y);hh=ax>ay?ax+.41421356f*ay:ay+.41421356f*ax;}if(a.f>g[i]+hh+1e-2)continue;
   for(int d=0;d<8;d++){int X=x+dx[d],Y=y+dy[d];if(X<0||X>=W||Y<0||Y>=H)continue;int j=Y*W+X;if(ob[j]||(own[j]&&own[j]!=id&&j!=t))continue;float ng=g[i]+(d==0||d==3||d==4||d==5?1:1.41421356f);if(ng<g[j]-1e-4){g[j]=ng;pr[j]=i;float ax=W-1-X,ay=abs(t/W-Y);push(ng+(ax>ay?ax+.41421356f*ay:ay+.41421356f*ax),j);}}}
  printf("%d %d %.2f",id-1,ok,ok?g[t]:0);if(ok)for(int i=t;i>=0;i=pr[i]){printf(" %d",i);D(i,id);}printf("\n");}
}
