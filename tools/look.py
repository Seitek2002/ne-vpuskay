"""Пробный кадр «как в игре»: python tools/look.py <коридор> <фигура>:<клип>:<кадр>:<z метров>:<x метров> ... [-o out.png] [-k l0,l1,l2,l3] [-zoom 3]
Повторяет шейдер игры: слои света, фигуры под лампами, отражение в мокром полу, туман, пиксели и дизеринг. Дверь на z=1.6, дальний конец ~20."""
import sys,numpy as np,json,os
from PIL import Image
A=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','art','out')
def lin(p,m='RGBA'): return np.asarray(Image.open(p).convert(m)).astype(np.float32)/255
args=sys.argv[1:]; opt={'-o':'look.png','-k':'1,1,1,1','-zoom':'3'}
for o in list(opt):
    if o in args: i=args.index(o); opt[o]=args[i+1]; del args[i:i+2]
k=[float(x) for x in opt['-k'].split(',')]
J=json.load(open(f'{A}/world/{args[0]}.json')); W,H=J['w'],J['h']; img=np.zeros((H,W,3),np.float32)
for l in range(4):
    p=f'{A}/world/{args[0]}_l{l}.png'
    if os.path.exists(p): img+=lin(p)[...,:3]**2.2*2*k[l]
mask=lin(f'{A}/world/{args[0]}_m.png'); hz=-J['y0']; cx=-J['x0']
for a in sorted(args[1:],key=lambda s:-float(s.split(':')[3])):
    n,c,f,z,x=a.split(':'); z=float(z);x=float(x); m=json.load(open(f'{A}/{n}/meta.json'))[c]
    s=250/z/m['ppm']; sz=(max(1,round(m['w']*s)),max(1,round(m['h']*s)))
    A4=lin(f'{A}/{n}/{c}_{int(f):02d}_a.png').copy(); A4[...,:3]=A4[...,:3]**2.2*A4[...,3:]; B3=lin(f'{A}/{n}/{c}_{int(f):02d}_b.png','RGB')
    rs=lambda q:np.stack([np.asarray(Image.fromarray(q[...,i].copy()).resize(sz,Image.BOX if s<1 else Image.BILINEAR)) for i in range(q.shape[2])],-1)
    a4=rs(A4); b=rs(B3); col=a4[...,:3]*.02
    for L in J['lights']:
        lx,ly,lz,la,r,g,bb=L; d=np.array([lx-x,ly-1.2,-lz-z]); q=(d**2).sum()+.6; pw=np.array([r,g,bb])*k[int(la)]/q*.42; t=1/(1+np.exp(d[2]*2.0))
        if la==3: col=col+a4[...,:3]*1.7*b[...,2:3]*pw*.8
        else: col=col+a4[...,:3]*1.7*(b[...,0:1]*t+b[...,1:2]*(1-t))*pw
    em=np.clip((b.min(-1)-.93)/.05,0,1)[...,None]; col=(col*(1-em)+a4[...,:3]*2.5*em)*np.exp(-z*.05)
    ox=round(250*x/z+cx-sz[0]/2); oy=round(hz-m['h']*m['cy']*s+(1.35-m.get('ty',1.35))*250/z); fy=round(hz+250*1.35/z)
    for yy in range(sz[1]):
        Y=2*fy-(oy+yy)
        if 0<=Y<H and Y>=fy-2:
            x0,x1=max(0,ox),min(W,ox+sz[0]); q=a4[yy,x0-ox:x1-ox,3:]; r=np.clip(mask[Y,x0:x1,0:1]*2.4,0,1)*max(0,1-abs(Y-fy)/(250/z*1.3))*q; img[Y,x0:x1]=img[Y,x0:x1]*(1-r*.7)+col[yy,x0-ox:x1-ox]*r*.7
    y0,y1=max(0,oy),min(H,oy+sz[1]); x0,x1=max(0,ox),min(W,ox+sz[0])
    if y1>y0 and x1>x0: q=a4[y0-oy:y1-oy,x0-ox:x1-ox]; img[y0:y1,x0:x1]=img[y0:y1,x0:x1]*(1-q[...,3:])+col[y0-oy:y1-oy,x0-ox:x1-ox]
g=(img*[.3,.59,.11]).sum(-1,keepdims=True); c=g+(img-g)*.88; c=1-np.exp(-c*1.7); c=np.clip(c,0,1)**(1/2.2); c=np.clip((c-.035)*1.06,0,1)
B=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])/16-.47; yy,xx=np.mgrid[0:H,0:W]; c=np.floor(c*34+B[yy%4,xx%4][...,None]*.7+.5)/34
Z=int(opt['-zoom']); Image.fromarray((np.clip(c,0,1)*255).astype(np.uint8)[10:-34]).resize((W*Z,(H-44)*Z),0).save(opt['-o']); print(opt['-o'])
