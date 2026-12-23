"""Один файл для отправки в мессенджере: python tools/build_single.py -> dist/Не впускай.html (работает без интернета)."""
import os,re,json,base64
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); G=f'{R}/game'; rd=lambda p:open(f'{G}/{p}',encoding='utf8').read()
h=rd('index.html'); h=re.sub(r'<link rel="preconnect"[^>]*>','',h); h=re.sub(r'<link rel="stylesheet" href="(https://fonts[^"]*)"[^>]*>',lambda m:f'''<link rel="stylesheet" href="{m.group(1)}" media="print" onload="this.media='all'">''',h); assert 'media="print"' in h; h=h.replace('<link rel="stylesheet" href="css/game.css">',lambda m:'' if 0 else '') if 0 else h.replace('<link rel="stylesheet" href="css/game.css">','<style>'+rd('css/game.css')+'</style>')
P=json.load(open(f'{G}/assets/pack.json')); mime={'webp':'image/webp','mp3':'audio/mpeg'}; E={}
for f,_ in P['files']:
    x=f.rsplit('.',1)[1]
    if x in mime: E[f]=f'data:{mime[x]};base64,'+base64.b64encode(open(f'{G}/assets/{f}','rb').read()).decode()
def js(m):
    s=rd(m.group(1)).replace('</script','<\\/script'); return '<script>\n'+s+'\n</script>'
first='<script>var NV=globalThis.NV=globalThis.NV||{};NV.PACK='+json.dumps(P,separators=(',',':'))+';NV.EMBED='+json.dumps(E,separators=(',',':'))+';</script>\n'
i=h.index('<script src='); h=h[:i]+first+re.sub(r'<script src="([^"]+)"></script>',js,h[i:]); assert 'src="js/' not in h
os.makedirs(f'{R}/dist',exist_ok=True); p=f'{R}/dist/Не впускай.html'; open(p,'w',encoding='utf8',newline='\n').write(h); print('готово',round(os.path.getsize(p)/1e6,1),'МБ')
