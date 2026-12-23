"""Пробный кадр кабины «как в игре»: python tools/look_cabin.py [-door 0..1] [-fig proto0:walk:3:3.0:0.1 ...] [-k l0,l1,l2,l3] [-kc слои коридора] [-size land|port|all] [-zoom 2] [-glass] [-text] [-corr tech] -o out.png
Порядок слоёв: коридор, фигуры, (стекло), створки, кабина. Тонмаппинг и дизеринг те же, что в look.py. -door: 0 закрыто, 1 открыто."""
import sys,os,json,numpy as np
from PIL import Image,ImageDraw,ImageFont
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..'); A=os.path.join(R,'art','out')
def opt(n,d,m=1):
    if n not in sys.argv: return d
    i=sys.argv.index(n)
    if m==1: return sys.argv[i+1]
    r=[]
    for a in sys.argv[i+1:]:
        if a.startswith('-'): break
        r.append(a)
    return r
def lin(p,m='RGBA'): return np.asarray(Image.open(p).convert(m)).astype(np.float32)/255
K=[float(x) for x in opt('-k','1,1,0,1').split(',')]; KC=[float(x) for x in opt('-kc','1,1,1,1').split(',')]; door=float(opt('-door','0')); out=opt('-o','look_cabin.png'); Z=int(opt('-zoom','2')); corr=opt('-corr','tech')
X0,Y0,W,H={'land':(-320,-140,640,360),'port':(-141,-365,375,811),'all':(-500,-440,1000,900)}[opt('-size','land')]
img=np.zeros((H,W,3),np.float32)
def layers(name,k):
    j=json.load(open(f'{A}/world/{name}.json')); s=None
    for l in range(4):
        p=f'{A}/world/{name}_l{l}.png'
        if os.path.exists(p):
            q=lin(p); s=np.zeros(q.shape[:2]+(4,),np.float32) if s is None else s; s[...,:3]+=q[...,:3]**2.2*2*k[l]; s[...,3]=q[...,3]
    return j,s
def put(j,s,dx=0,opaque=False):
    x0,y0=j['x0']-X0+dx,j['y0']-Y0; h,w=s.shape[:2]; a0,a1=max(0,x0),min(W,x0+w); b0,b1=max(0,y0),min(H,y0+h)
    if a1<=a0 or b1<=b0: return
    q=s[b0-y0:b1-y0,a0-x0:a1-x0]; a=1 if opaque else q[...,3:]; img[b0:b1,a0:a1]=img[b0:b1,a0:a1]*(1-a)+q[...,:3]*a
j,s=layers(corr,KC); put(j,s,0,True); mask=lin(f'{A}/world/{corr}_m.png')
for a in sorted(opt('-fig',[],9),key=lambda q:-float(q.split(':')[3])):
    n,c,f,z,x=a.split(':'); z=float(z); x=float(x); m=json.load(open(f'{A}/{n}/meta.json'))[c]; sc=250/z/m['ppm']; sz=(max(1,round(m['w']*sc)),max(1,round(m['h']*sc)))
    A4=lin(f'{A}/{n}/{c}_{int(f):02d}_a.png').copy(); A4[...,:3]=A4[...,:3]**2.2*A4[...,3:]; B3=lin(f'{A}/{n}/{c}_{int(f):02d}_b.png','RGB')
    rs=lambda q:np.stack([np.asarray(Image.fromarray(q[...,i].copy()).resize(sz,Image.BOX if sc<1 else Image.BILINEAR)) for i in range(q.shape[2])],-1)
    a4=rs(A4); b=rs(B3); col=a4[...,:3]*.02
    for L in j['lights']:
        lx,ly,lz,la,r,g,bb=L; d=np.array([lx-x,ly-1.2,-lz-z]); q=(d**2).sum()+.6; pw=np.array([r,g,bb])*KC[int(la)]/q*.42; t=1/(1+np.exp(d[2]*2.0))
        col=col+a4[...,:3]*1.7*(b[...,2:3]*pw*.8 if la==3 else (b[...,0:1]*t+b[...,1:2]*(1-t))*pw)
    em=np.clip((b.min(-1)-.93)/.05,0,1)[...,None]; col=(col*(1-em)+a4[...,:3]*2.5*em)*np.exp(-z*.05)
    ox=round(250*x/z-X0-sz[0]/2); oy=round(-Y0-m['h']*m['cy']*sc+(1.35-m.get('ty',1.35))*250/z); x0,x1=max(0,ox),min(W,ox+sz[0]); y0,y1=max(0,oy),min(H,oy+sz[1])
    if y1>y0 and x1>x0: q=a4[y0-oy:y1-oy,x0-ox:x1-ox]; img[y0:y1,x0:x1]=img[y0:y1,x0:x1]*(1-q[...,3:])+col[y0-oy:y1-oy,x0-ox:x1-ox]
if door<1:
    sh=round(door*121)
    if '-glass' in sys.argv:
        for sg,n in ((-1,'glass'),(1,'glass_r')): g=lin(f'{A}/world/{n}.png'); g[...,:3]=g[...,:3]**2.2*(.05+.30*K[0]); h,w=g.shape[:2]; put({'x0':round(sg*60.6-w/2),'y0':round(-15.2-h/2)},g,sg*sh)
    for n,sg in (('door_l',-1),('door_r',1)): put(*layers(n,K),sg*sh)
put(*layers('cabin',K))
if '-text' in sys.argv: # грубая проба: так ляжет текст игры
    def tx(x,y,t,n): im=Image.new('L',(W,H),0); ImageDraw.Draw(im).text((x-X0,y-Y0),t,fill=255,anchor='mm',font=ImageFont.load_default(n)); return (np.asarray(im)/255.)[...,None]
    img=img+tx(180,-55,'27',22)*np.array([3.,1.1,.15]); a=tx(180,55,'CLOSE',13); img=img*(1-a)+a*np.array([.6,.48,.32])
    for i,(x,y) in enumerate([(162.5,-20),(196.9,-20),(162.5,0),(196.9,0),(162.5,20),(196.9,20)]): a=tx(x,y,str(i+1),10); img=img*(1-a)+a*.01
g=(img*[.3,.59,.11]).sum(-1,keepdims=True); c=g+(img-g)*.88; c=1-np.exp(-c*1.7); c=np.clip(c,0,1)**(1/2.2); c=np.clip((c-.035)*1.06,0,1)
B=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])/16-.47; yy,xx=np.mgrid[0:H,0:W]; c=np.floor(c*34+B[yy%4,xx%4][...,None]*.7+.5)/34
Image.fromarray((np.clip(c,0,1)*255).astype(np.uint8)).resize((W*Z,H*Z),0).save(out); print(out)
