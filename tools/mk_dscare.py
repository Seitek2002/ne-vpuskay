"""Крупное лицо двойника для каждого жильца: берёт программу жильца, меняет только main -> art/src/bin/ds_<id>.rs, результат art/out/<id>_ds. python tools/mk_dscare.py id ..."""
import re,sys,io
for i in sys.argv[1:]:
    s=io.open(f'art/src/bin/{i}.rs',encoding='utf8').read(); m=re.search(r'^fn main\(\) \{.*\}\s*$',s,re.M); b=m.group(0)
    if 'hum1::' in s: hc=re.search(r'let hc = (.*?); go\(',b).group(1); mk='Box::new(move |f| Box::new(mk(Md::Dbl, f)))'; fs=.40
    elif 'hum2::' in s: q=re.search(r'clips\(mk, [\d.]+, (v\(.*?\)), ([\d.]+)\)',b); hc=q.group(1); fs=float(q.group(2)); mk='Box::new(move |f| mk(f, Mode::Dbl))'
    else: q=re.search(r'resident\("\w+", [\d.]+, [\d.]+, ([\d.]+), (-?[\d.]+), mk, (v\(.*?\))\)',b); hc=f'{q.group(3)} + v(0.0, {q.group(2)}, 0.0)'; fs=float(q.group(1)); mk='Box::new(move |f| mk(f, 1))'
    n=f'''fn main() {{ let hc: V3 = {hc}; let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr {{ Cam::close(t, 1.0, 0.95, 100, 100) }} else {{ Cam::close(t, {fs*.80:.3f}, 0.95, 384, 384) }};
    run("{i}_ds", vec![Clip {{ name: if pr {{ "probe" }} else {{ "dscare" }}, n: if pr {{ 1 }} else {{ 2 }}, cam, make: {mk} }}]); }}
'''
    io.open(f'art/src/bin/ds_{i}.rs','w',encoding='utf8',newline='\n').write(s[:m.start()]+n+s[m.end():]); print(i,hc)
