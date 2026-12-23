"""Надпись на створках лифта: процарапана по краске до металла, в несколько проходов. python tools/title.py"""
import os,math,random
from PIL import Image,ImageDraw,ImageFilter,ImageChops
import numpy as np
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); W,H,K=242,100,6
def arc(cx,cy,rx,ry,a,b,n=9): return [(cx+rx*math.cos(math.radians(a+(b-a)*i/n)),cy+ry*math.sin(math.radians(a+(b-a)*i/n))) for i in range(n+1)]
G={'Н':[[(0,0),(0.02,1)],[(.72,-.02),(.7,1.02)],[(0,.5),(.72,.46)]],'Е':[[(.02,0),(0,1)],[(0,.01),(.66,-.03)],[(0,.49),(.56,.46)],[(0,1),(.68,.97)]],
'В':[[(0,0),(.02,1)],[(0,.02)]+arc(.28,.24,.3,.24,-90,90)+[(0,.48)],[(0,.48)]+arc(.32,.74,.34,.26,-90,90)+[(.02,1)]],'П':[[(.02,0),(0,1)],[(0,.02),(.72,-.02)],[(.72,-.02),(.74,1.03)]],
'У':[[(0,0),(.36,.58)],[(.74,-.03),(.42,.72),(.24,.97),(.03,1)]],'С':[arc(.42,.5,.42,.5,-48,-312,14)],'К':[[(0,0),(.02,1)],[(.7,-.02),(.04,.52)],[(.2,.44),(.74,1.02)]],
'А':[[(.38,-.02),(0,1)],[(.38,-.02),(.76,1.03)],[(.13,.64),(.64,.61)]],'Й':[[(0,0),(.02,1)],[(.02,1),(.72,.02)],[(.72,0),(.74,1.02)],[(.2,-.24),(.36,-.14),(.54,-.26)]],
'K':[[(0,0),(.02,1)],[(.7,-.02),(.04,.52)],[(.2,.44),(.74,1.02)]],'E':[[(.02,0),(0,1)],[(0,.01),(.66,-.03)],[(0,.49),(.56,.46)],[(0,1),(.68,.97)]],'P':[[(0,0),(.02,1.02)],[(0,.02)]+arc(.32,.27,.36,.27,-90,90)+[(0,.55)]],
'T':[[(0,.02),(.78,-.02)],[(.39,0),(.37,1.02)]],'H':[[(0,0),(0.02,1)],[(.72,-.02),(.7,1.02)],[(0,.5),(.72,.46)]],'M':[[(.04,0),(0,1)],[(.04,0),(.42,.62)],[(.42,.62),(.8,-.02)],[(.8,-.02),(.84,1.03)]],
'O':[arc(.42,.5,.42,.52,-100,262,18)],'U':[[(0,0),(.03,.66)]+arc(.38,.68,.35,.33,178,2,8)+[(.74,-.02)]]}
def make(name,lines,seed):
    rnd=random.Random(seed); core=Image.new('L',(W*K,H*K),0); thin=Image.new('L',(W*K,H*K),0); dc=ImageDraw.Draw(core); dt=ImageDraw.Draw(thin)
    for txt,x0,y0,lw,lh,adv in lines:
        x=x0
        for ch in txt:
            if ch==' ': x+=adv*.55; continue
            oy=rnd.uniform(-1.5,1.5); rot=rnd.uniform(-.075,.075); s0=rnd.uniform(.9,1.1)
            for st in G[ch]:
                for ps in range(9):
                    main=ps<5; j=1.05 if main else 2.3; ox,o2=rnd.gauss(0,j),rnd.gauss(0,j); pts=[]
                    P=list(st)
                    if len(P)>1 and rnd.random()<.6: # штрих проскочил дальше буквы
                        (ax,ay),(bx,by)=P[-2],P[-1]; d=math.hypot(bx-ax,by-ay)+1e-6; e=rnd.uniform(.02,.10 if main else .24); P=P+[(bx+(bx-ax)/d*e,by+(by-ay)/d*e)]
                    for i in range(len(P)-1):
                        (ax,ay),(bx,by)=P[i],P[i+1]; n=6
                        for q in range(n+(i==len(P)-2)):
                            t=q/n; px=(ax+(bx-ax)*t)*lw; py=(ay+(by-ay)*t)*lh*s0; pts.append(((x+px-py*rot+ox+rnd.gauss(0,.18))*K,(y0+oy+py+px*rot+o2+rnd.gauss(0,.18))*K))
                    d=dc if main else dt; wd=(rnd.uniform(1.1,2.3) if main else rnd.uniform(.6,1.1))*K
                    for i in range(len(pts)-1):
                        f=1-.55*max(0,(i/len(pts)-.7)/.3); d.line([pts[i],pts[i+1]],fill=255 if main else int(rnd.uniform(110,200)),width=max(1,int(wd*f)),joint='curve')
            x+=adv
    lo=lambda im:np.asarray(im.resize((W,H),Image.BOX)).astype(float)/255
    c,t=lo(core),lo(thin); rng=np.random.default_rng(seed); n=np.asarray(Image.fromarray((rng.random((H//2,W//2))*255).astype(np.uint8)).resize((W,H),Image.BICUBIC))/255.
    c=np.clip(c*(0.72+.62*n),0,1); m=np.clip(c+t*.5,0,1)
    dark=np.asarray(core.filter(ImageFilter.GaussianBlur(K*1.1)).resize((W,H),Image.BOX)).astype(float)/255; sh=np.roll(np.roll(dark,1,0),1,1)
    al=np.clip(m+(1-m)*sh*.75,0,1); hi=np.array([222,212,186.])*(0.78+.34*n[...,None]); lowc=np.array([20,14,10.]); w=(m/np.maximum(al,1e-3))[...,None]; rgb=hi*w+lowc*(1-w)
    out=np.dstack([np.clip(rgb,0,255),al*255]).astype(np.uint8); os.makedirs(f'{R}/art/out/world',exist_ok=True); Image.fromarray(out).save(f'{R}/art/out/world/title_{name}.png')
    bg=Image.new('RGBA',(W,H),(54,66,56,255)); bg.alpha_composite(Image.fromarray(out)); return bg
a=make('ru',[('НЕ',78,4,34,33,51),('ВПУСКАЙ',14,53,28,40,31.5)],4); b=make('en',[('KEEP',38,4,30,34,44),('THEM',10,53,20,41,26.5),('OUT',134,53,26,41,33)],8)
s=Image.new('RGB',(W*2+10,H)); s.paste(a.convert('RGB'),(0,0)); s.paste(b.convert('RGB'),(W+10,0)); s.resize((s.width*3,s.height*3),Image.NEAREST).save(f'{R}/art/out/title_look.png')
