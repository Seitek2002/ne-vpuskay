"""навести камеру на голову и отрендерить: python tools/run_dscare.py id ... (очередь по одному)"""
import sys,os,subprocess,time,numpy as np
from PIL import Image
os.chdir('art')
for i in sys.argv[1:]:
    t=time.time(); e={**os.environ,'ART_THREADS':os.environ.get('ART_THREADS','5')}; x=os.path.abspath(f'target/ds/release/ds_{i}.exe')
    subprocess.run([x,'all'],env={**e,'PROBE':'1'},capture_output=True); a=np.asarray(Image.open(f'out/{i}_ds/probe_00_a.png'))[...,3]>100
    ys=np.where(a.sum(1)>3)[0]; top=ys[0]; band=a[top+4:top+22]; cx=np.mean(np.where(band)[1]); hh=float(os.environ.get('HH','15')); dx=(cx-49.5)/100; dy=-((top+hh)-49.5)/100
    subprocess.run([x,'all'],env={**e,'DC':f'{dx:.3f},{dy:.3f}'},capture_output=True); print(i,'макушка',top,'сдвиг',round(dx,3),round(dy,3),'за',round(time.time()-t),'с',flush=True)
