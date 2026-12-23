"""Упаковка графики: art/out -> game/assets. python tools/pack.py [id ...]  (без аргументов — всё, что готово)
Каждый персонаж: <id>_a.webp (цвет+прозрачность) и <id>_b.webp (отклик на свет); жильцы отдельно _back; демоны отдельно _scare."""
import re,os,sys,json,numpy as np
from concurrent.futures import ProcessPoolExecutor
from PIL import Image
from scipy import ndimage as ndi
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); O=f'{R}/art/out'; G=f'{R}/game/assets'
RES='elektrik ohrannik klerk medsestra student babushka dvornik uchitel kurier uchenyi povar malchik'.split()
DEM='polzun vdova dolgovyaz myasnik potolochnik kukla rogatyi utoplennik bezlikaya krikun'.split()
PAD=8
def load(id,c,i):
    a=np.asarray(Image.open(f'{O}/{id}/{c}_{i:02d}_a.png').convert('RGBA')); b=np.asarray(Image.open(f'{O}/{id}/{c}_{i:02d}_b.png').convert('RGB'))
    if c in('scare','dscare'): a=feather(a)
    return a,b
def feather(a):
    """крупное лицо обрезано краем рисунка: на широком экране край растворяется в темноте"""
    a=a.copy(); h,w=a.shape[:2]; al=a[...,3].astype(np.float32); ss=lambda t:np.clip(t,0,1)**2*(3-2*np.clip(t,0,1)); x=np.arange(w,dtype=np.float32); y=np.arange(h,dtype=np.float32)
    if (al[:,:3]>40).sum()>12: al*=ss(x/(w*.17))[None]
    if (al[:,-3:]>40).sum()>12: al*=ss((w-1-x)/(w*.17))[None]
    if (al[:3]>40).sum()>12: al*=ss(y/(h*.05))[:,None]
    a[...,3]=(al+.5).astype(np.uint8); return a
def bbox(m,p=1):
    ys,xs=np.where(m)
    if len(ys)==0: return (0,0,2,2)
    h,w=m.shape; return max(0,xs.min()-p),max(0,ys.min()-p),min(w,xs.max()+1+p),min(h,ys.max()+1+p)
def bleed(a,b):
    """цвет за край силуэта, чтобы не было тёмной каймы"""
    m=a[...,3]<8
    if m.all() or not m.any(): return a,b
    i=ndi.distance_transform_edt(m,return_distances=False,return_indices=True); a=a.copy(); a[...,:3]=a[...,:3][i[0],i[1]]; b=b[i[0],i[1]]; return a,b
def shelf(items):
    area=sum((w+PAD*2)*(h+PAD*2) for w,h in items); W=int(min(4096,max(max(w for w,_ in items)+PAD*2,int(area**.5*1.08)))); order=sorted(range(len(items)),key=lambda i:-items[i][1]); pos=[0]*len(items); x=y=rh=0
    for i in order:
        w,h=items[i]; w+=PAD*2; h+=PAD*2
        if x+w>W: x=0; y+=rh; rh=0
        pos[i]=(x+PAD,y+PAD); x+=w; rh=max(rh,h)
    return W,y+rh,pos
def group(id,clips,meta,suffix,q,src=None):
    fr=[]; info={}
    base={}
    for c in clips:
        m=meta[c]; L=[]
        for i in range(m['n']):
            a,b=load(src or id,c,i); over=None
            if c in('dbl','norm') and 'walk' in meta and meta['walk']['n']==m['n'] and base[i][0].shape==a.shape:
                w0=base[i]; d=(np.abs(a.astype(int)-w0[0].astype(int)).max(-1)>10)|(np.abs(b.astype(int)-w0[1].astype(int)).max(-1)>14); d&=(a[...,3]>8)|(w0[0][...,3]>8); d=ndi.binary_opening(d,iterations=1); bb=bbox(d,3)
                if (bb[2]-bb[0])*(bb[3]-bb[1])<.5*((a[...,3]>8).sum()*2.2): over=bb
            if c=='walk': base[i]=(a,b)
            bb=over or bbox(a[...,3]>8); L.append((len(fr),bb,over is not None)); fr.append(bleed(a[bb[1]:bb[3],bb[0]:bb[2]],b[bb[1]:bb[3],bb[0]:bb[2]]))
        gy=m['h']*m['cy']+m.get('ty',1.35)*m['ppm']; info[c]=dict(ppm=m['ppm'],h=m['h'],w=m['w'],L=L,gy=gy)
    W,H,pos=shelf([(f[0].shape[1],f[0].shape[0]) for f in fr]); A=np.zeros((H,W,4),np.uint8); B=np.zeros((H,W,3),np.uint8)
    for (a,b),(x,y) in zip(fr,pos):
        h,w=a.shape[:2]; p=PAD-1; A[y-p:y+h+p,x-p:x+w+p]=np.pad(a,((p,p),(p,p),(0,0)),'edge'); A[y-p:y,x-p:x+w+p,3]=0; A[y+h:y+h+p,x-p:x+w+p,3]=0; A[y-p:y+h+p,x-p:x,3]=0; A[y-p:y+h+p,x+w:x+w+p,3]=0; B[y-p:y+h+p,x-p:x+w+p]=np.pad(b,((p,p),(p,p),(0,0)),'edge')
    fa=f'{id}{suffix}_a.webp'; fb=f'{id}{suffix}_b.webp'; Image.fromarray(A).save(f'{G}/sprites/{fa}',quality=q,method=5,exact=True,alpha_quality=90); Image.fromarray(B).save(f'{G}/sprites/{fb}',quality=q-6,method=5)
    out={}
    for c,m in info.items():
        out[c]=dict(ppm=m['ppm'],fh=m['h'],mid=round(m['h']/2-m['gy'],1),f=[[*pos[k],int(bb[2]-bb[0]),int(bb[3]-bb[1]),round(float(bb[0]-m['w']/2),1),round(float(bb[1]-m['gy']),1)]+([1] if ov else []) for k,bb,ov in m['L']])
    return dict(a=fa,b=fb,w=W,h=H,c=out)
def lit(a,b,k=(1.0,.55,.55),e=1.7):
    c=(a[...,:3]/255.)**2.2; r=b/255.*1.7; L=.03+np.array([1,.95,.82])*r[...,0:1]*k[0]+np.array([.8,.9,1])*r[...,1:2]*k[1]+np.array([1,.88,.7])*r[...,2:3]*k[2]; em=np.clip((b.min(-1)/255.-.93)/.05,0,1)[...,None]
    c=c*L*(1-em)+c*2.4*em; c=1-np.exp(-c*e); return np.dstack([(np.clip(c,0,1)**(1/2.2)*255).astype(np.uint8),a[...,3]])
def one(id):
    p=f'{O}/{id}/meta.json'
    if not os.path.exists(p): return id,None,0
    meta=json.load(open(p)); demon=id in DEM; have=lambda c:c in meta and os.path.exists(f"{O}/{id}/{c}_{meta[c]['n']-1:02d}_b.png"); only=os.environ.get('ONLY'); old=json.load(open(f'{G}/pack.json'))['sprites'].get(id) if only=='scare' else None; r=dict(old) if old else {'main':group(id,[c for c in(['walk','norm','rage','glass'] if demon else['walk','dbl','bang']) if have(c)],meta,'',80)}
    if have('back') and not old: r['back']=group(id,['back'],meta,'_back',78)
    if have('scare'): r['scare']=group(id,['scare'],meta,'_scare',80)
    ds=f'{O}/{id}_ds/meta.json'
    if not demon and os.path.exists(ds): md=json.load(open(ds)); r.update(scare=group(id,['dscare'],md,'_scare',78,id+'_ds')) if 'dscare' in md and os.path.exists(f'{O}/{id}_ds/dscare_01_b.png') else None
    r['demon']=demon; sz=sum(os.path.getsize(f"{G}/sprites/{r[g][k]}") for g in('main','back','scare') if g in r for k in'ab'); return id,r,sz
def faces():
    ids=RES+DEM; S=Image.new('RGBA',(96*8,112*3))
    for n,id in enumerate(ids):
        try: a,b=load(id,'face',0)
        except Exception: continue
        im=Image.fromarray(lit(a,b)).resize((96,112),Image.LANCZOS); S.paste(im,(n%8*96,n//8*112))
    S.save(f'{G}/faces.webp',quality=88,method=5)
def despeckle(im,h0=150):
    """убрать искры трассировки в бликах на полу: где мелкий шум сильнее рисунка, свет собирается в мягкую полосу"""
    a=(np.asarray(im.convert('RGB')).astype(np.float32)/255.)**2.2
    for it in range(3):
        L=a.mean(-1); med=ndi.percentile_filter(L,42,size=5); k=np.clip(1-med*1.06/(L+1e-6),0,1); k[L-med<.004]=0; den=ndi.gaussian_filter((k>.18).astype(np.float32),3.2); k*=np.clip((den-.05)/.06,0,1); k[:h0+20]=0
        e=a*k[...,None]; a=a-e+np.dstack([ndi.gaussian_filter(e[...,c],(5.0,2.1)) for c in range(3)])
    return Image.fromarray((np.clip(a,0,1)**(1/2.2)*255+.5).astype(np.uint8))
def world():
    m={}; os.makedirs(f'{G}/world',exist_ok=True); W=f'{O}/world'
    for f in sorted(os.listdir(W)):
        if not f.endswith('.json'): continue
        if f=='tech.json': continue  # серый пробный этаж в игру не идёт
        n=f[:-5]; j=json.load(open(f'{W}/{f}')); ls=[]
        for l in range(4):
            p=f'{W}/{n}_l{l}.png'
            if not os.path.exists(p): continue
            im=Image.open(p).convert('RGBA'); al=np.asarray(im)[...,3]; opaque=al.min()>250 or n in CORR; im=im.convert('RGB') if (opaque or l) else im; im=despeckle(im) if n in CORR else im; im.save(f'{G}/world/{n}_l{l}.webp',quality=86,method=5,exact=True); ls.append(l)
        if n in CORR: Image.open(f'{W}/{n}_m.png').convert('RGB').save(f'{G}/world/{n}_m.webp',quality=82,method=5)
        j['layers']=ls; m[n]=j
    for e in('glass','title_ru','title_en'):
        if os.path.exists(f'{W}/{e}.png'): Image.open(f'{W}/{e}.png').save(f'{G}/world/{e}.webp',quality=90,method=5)
    return m
CORR='tech tech2 office hotel hospital archive flats lobby hell'.split()
if __name__=='__main__':
    os.makedirs(f'{G}/sprites',exist_ok=True); mf=f'{G}/pack.json'; M=json.load(open(mf)) if os.path.exists(mf) else {'sprites':{}}
    only=sys.argv[1:]; ids=[i for i in only if i!='world'] or ([] if only else RES+DEM); tot=0
    with ProcessPoolExecutor(int(os.environ.get('POOL','3'))) as ex:
        for id,r,sz in ex.map(one,ids):
            if r: M['sprites'][id]=r; tot+=sz; print(id,sz//1024,'КБ',[f"{g}:{r[g]['w']}x{r[g]['h']}" for g in('main','back','scare') if g in r])
            else: print(id,'— нет')
    for k in [k for k in M['sprites'] if k.startswith('proto')]: del M['sprites'][k]  # старые заглушки в игру не идут
    M['world']=world(); faces()
    files=[]
    for d,_,fs in os.walk(G):
        for f in fs:
            if f!='pack.json' and not f.startswith('proto') and not re.match(r'tech_',f): p=os.path.join(d,f); files.append([os.path.relpath(p,G).replace('\\','/'),os.path.getsize(p)])
    ix=f'{G}/audio/index.json'; M['dur']={k:v['d'] for k,v in (json.load(open(ix,encoding='utf8')) if os.path.exists(ix) else {}).items() if v.get('loop')}
    M['files']=sorted(files); json.dump(M,open(mf,'w'),separators=(',',':')); print('всего',sum(s for _,s in files)//1024,'КБ, файлов',len(files))
