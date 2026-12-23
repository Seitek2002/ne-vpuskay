"""Грязное стекло окон двери: python tools/make_glass.py -> art/out/world/glass.png (левое) и glass_r.png (правое, след ладони); RGBA 80x170, окно 67x151 + поля 6-10 px.
Сначала рисуется вчетверо крупнее, потом усредняется. Цвет — sRGB, альфа обычная (не умноженная)."""
import os,sys,subprocess,numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter as gf, map_coordinates as mc
V=int(sys.argv[1]) if len(sys.argv)>1 else -1
if V<0:
    for i in (0,1): subprocess.run([sys.executable,os.path.abspath(__file__),str(i)],check=True)
    sys.exit()
O=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','art','out','world',['glass.png','glass_r.png'][V]); W,H,S=80,170,4; w,h=W*S,H*S; R=np.random.default_rng(7+V*4)
yy,xx=np.mgrid[0:h,0:w].astype(np.float64); u=(xx/S-W/2)/33.5; v=(yy/S-H/2)/75.5   # -1..1 — видимое окно
def ns(sx,sy): a=gf(R.standard_normal((h,w)),(sy*S,sx*S),mode='wrap'); return a/a.std()
ss=lambda a,b,x:(lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1))
rgb=np.zeros((h,w,3)); al=np.zeros((h,w))
def over(c,a):
    global rgb,al
    a=np.clip(a,0,1); na=a+al*(1-a); rgb=np.where(na[...,None]>1e-6,(np.array(c)*a[...,None]+rgb*(al*(1-a))[...,None])/np.maximum(na,1e-6)[...,None],rgb); al=na
def seg(p,q,wd,sd,jk=.016):
    (x0,y0),(x1,y1)=p,q; dx,dy=x1-x0,y1-y0; L=np.hypot(dx,dy); t=np.clip(((xx/S-x0)*dx+(yy/S-y0)*dy)/L**2,0,1); jt=np.interp(t,np.linspace(0,1,5),np.random.default_rng(sd+V*50).normal(0,jk*L,5)*np.r_[0,np.ones(3),0])
    d=np.abs(-(xx/S-x0)*dy/L+(yy/S-y0)*dx/L+jt); out=(t<=0)|(t>=1); return np.where(out,0,np.clip(1.15-d/wd,0,1))*(1-.6*t)
big,mid,fin=ns(9,14),ns(3,4),ns(.5,.6); run=ns(1.0,26); run2=ns(.55,16)
# общая мутная плёнка, гуще внизу
over([.42,.44,.38],.045+.035*ss(-.6,1.6,big)+.05*ss(.1,1.1,v))
# высохшие потёки воды: светлые вертикальные дорожки, обрываются на разной высоте
cut=np.interp(xx[0]/S,np.arange(0,W+4,4),np.random.default_rng(3+V).uniform(-1.0,.95,len(np.arange(0,W+4,4))))
over([.60,.60,.52],.17*ss(.7,1.9,run)*ss(cut-.02,cut-.9,v)*(.7+.3*ss(-1,1,fin)))
over([.10,.075,.05],.30*ss(.8,2.0,run2)*ss(1.3,-.3,v)*ss(-1.0,-.6,v))
# грязь по периметру и в углах
e=np.minimum(1-np.abs(u),(1-np.abs(v))*2.2); over([.085,.065,.045],.72*ss(.24,-.03,e+.065*mid+.03*fin)); cn=np.minimum(1-np.abs(u),1.0)+np.minimum((1-np.abs(v))*2.2,1.0); over([.10,.075,.05],.60*ss(.80,.12,cn+.13*mid)*ss(-.9,.6,v*1.0+.25*big))
# брызги и точки
sp=ss(2.55,3.0,ns(.42,.42)); over([.07,.05,.035],.45*sp*ss(-.6,.6,v+.3*big)); over([.65,.63,.55],.22*ss(2.7,3.2,ns(.38,.38)))
# жирный след ладони, сползающей вниз (снаружи) — только на правом
def ell(cx,cy,rx,ry,a=0): c,s=np.cos(a),np.sin(a); X,Y=xx/S-cx,yy/S-cy; return np.sqrt(((X*c+Y*s)/rx)**2+((-X*s+Y*c)/ry)**2)
P=np.zeros((h,w)); cx,cy=47,70
for a,b,rx,ry,t in ((0,0,6.3,6.6,0),(-1.5,5,5,4.6,0),(-5.4,-11.5,1.75,4.3,-.20),(-1.7,-14.2,1.8,4.9,-.05),(2.3,-13.7,1.75,4.7,.08),(6.1,-10.4,1.55,3.8,.28),(-9.0,-1.6,1.75,4.4,-.85)): P=np.maximum(P,ss(1.12,.78,ell(cx+a,cy+b,rx,ry,t)))
P*=(.45+.55*ss(-.9,.9,mid+.6*fin)); sm=np.zeros_like(P); k=44*S
acc=np.zeros(w)
for y in range(h): acc=np.maximum(acc*np.exp(-1/(11.*S)),P[y]*.9); sm[y]=acc
sm=gf(sm,(1.2*S,.35*S))*(.5+.5*ss(-1.2,1.2,ns(.6,9))); over([.62,.60,.50],(.24*P+.12*sm*(P<.3))*V)
# царапины
SC=[[((14,30),(39,57),.42,.34),((17,27),(44,49),.34,.24),((60,96),(33,128),.36,.24),((52,18),(66,44),.34,.24),((12,76),(23,70),.34,.22),((41,133),(63,121),.36,.22)],
    [((66,22),(49,38),.38,.30),((20,96),(36,133),.42,.30),((24,94),(41,128),.34,.22),((15,40),(24,63),.34,.22),((58,140),(30,147),.36,.24)]][V]
for i,(p,q,wd,a) in enumerate(SC): over([.72,.72,.66],a*seg(p,q,wd,i+20))
# трещина из угла
CR=[[((8,14),(19,30),.46),((19,30),(22,49),.36),((19,30),(33,35),.36),((8,14),(27,19),.36)],[((73,152),(64,139),.46),((64,139),(61,120),.36),((64,139),(47,138),.36),((61,120),(64,104),.30),((73,152),(68,128),.34)]][V]
for i,(p,q,wd) in enumerate(CR): over([.03,.03,.03],.34*seg((p[0]+.55,p[1]+.4),(q[0]+.55,q[1]+.4),wd,i+60,.02)); over([.78,.78,.72],.50*seg(p,q,wd,i+60,.02))
# косой мягкий отсвет
g=u*.55+v*.9; over([.70,.68,.58],.055*(np.exp(-((g+.55)/.10)**2)+.7*np.exp(-((g+.30)/.045)**2))*(.8+.2*ss(-1,1,big)))
A=al.reshape(H,S,W,S).mean((1,3)); C=(rgb*al[...,None]).reshape(H,S,W,S,3).mean((1,3))/np.maximum(A,1e-4)[...,None]
Image.fromarray((np.dstack([np.clip(C,0,1),np.clip(A,0,1)])*255+.5).astype(np.uint8),'RGBA').save(O); print(os.path.basename(O),'alpha mean %.2f max %.2f'%(A[10:-10,7:-7].mean(),A.max()))
