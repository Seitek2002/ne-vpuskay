"""склейка кадров: python tools/test/sheet.py out.png ширина файл файл ..."""
import sys,os
from PIL import Image
o=os.path.join(os.path.dirname(os.path.abspath(__file__)),'out'); w=int(sys.argv[2]); ims=[Image.open(f'{o}/{f}.png').convert('RGB') for f in sys.argv[3:] if os.path.exists(f'{o}/{f}.png') or print('нет',f)]; ims=[i.resize((w,round(i.height*w/i.width)),Image.LANCZOS) for i in ims]; n=max(1,min(len(ims),int(os.environ.get('COLS','2')))); r=(len(ims)+n-1)//n; h=max(i.height for i in ims); s=Image.new('RGB',(w*n+6*(n-1),h*r+6*(r-1)),(80,0,80))
for k,i in enumerate(ims): s.paste(i,(k%n*(w+6),k//n*(h+6)))
s.save(f'{o}/{sys.argv[1]}')
