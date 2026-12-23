"""Смотр персонажей: python tools/lineup.py out.png id:клип:кадр ... (высота 460)"""
import sys,os,numpy as np; from PIL import Image
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from pack import lit,O
ims=[]
for s in sys.argv[2:]:
    i,c,k=s.split(':'); p=f'{O}/{i}/{c}_{int(k):02d}'
    if not os.path.exists(p+'_b.png'): print('нет',s); continue
    a=np.asarray(Image.open(p+'_a.png').convert('RGBA')); b=np.asarray(Image.open(p+'_b.png').convert('RGB')); im=Image.fromarray(lit(a,b)); bg=Image.new('RGBA',im.size,(26,27,27,255)); bg.alpha_composite(im); h=int(os.environ.get('H','460')); ims.append(bg.convert('RGB').resize((round(im.width*h/im.height),h),Image.LANCZOS))
n=int(os.environ.get('COLS','99')); rows=[ims[i:i+n] for i in range(0,len(ims),n)]; W=max(sum(i.width+4 for i in r) for r in rows); H=sum(r[0].height+4 for r in rows); S=Image.new('RGB',(W,H),(90,0,90)); y=0
for r in rows:
    x=0
    for i in r: S.paste(i,(x,y)); x+=i.width+4
    y+=r[0].height+4
S.save(sys.argv[1]); print(S.size)
