//! Общее для «Долговязого» и «Мясника»: быстрый просмотр, кисти/стопы из костей, кожа, стежки, лохмотья.
#![allow(dead_code)]
use art::prelude::*;

/// Поворот «в мире»: rx>0 вперёд, ry — поворот, rz>0 наклон к -x
pub fn orient(o: V3, rx: f32, ry: f32, rz: f32) -> Bone { Bone { o, ..Default::default() }.child(vs(0.0), rx, ry, rz) }
/// Базис по двум направлениям: -y вдоль dir, z ближе к back
pub fn aim(o: V3, dir: V3, back: V3) -> Bone { let y = -dir.norm(); let x = y.cross(back).norm(); let z = x.cross(y); Bone { o, x, y, z } }

// ---------- кисть, собранная по суставам ----------
#[derive(Clone, Copy, Default)] pub struct Seg { pub a: V3, pub b: V3, pub r1: f32, pub rm: f32, pub r2: f32 }
#[derive(Clone)] pub struct HandG { pub seg: Vec<Seg>, pub nail: Vec<Seg>, pub palm: Bone, pub pl: f32, pub pw: f32, pub th: f32, pub c: V3, pub r: f32 }
#[derive(Clone, Copy)] pub struct HandP { /// длина пальцев, ладони, ширина ладони, толщина пальцев
    pub fl: f32, pub pl: f32, pub pw: f32, pub fr: f32, /// сгиб трёх суставов
    pub c: [f32; 3], pub spread: f32, pub claw: f32, /// беспорядок в пальцах
    pub seed: f32, pub jit: f32, pub thumb: f32, pub knob: f32 }
impl HandG {
    /// b: -y вдоль пальцев, x — поперёк ладони, z — тыльная сторона. sg — сторона большого пальца по x
    pub fn new(b: Bone, sg: f32, h: &HandP) -> HandG {
        let mut seg = vec![]; let mut nail = vec![]; let ln = [0.93, 1.0, 0.96, 0.78];
        let mut push = |o: V3, sp: f32, l: f32, c: [f32; 3], r: f32, n: usize, seg: &mut Vec<Seg>| {
            let fr = [0.44, 0.32, 0.24]; let mut p = o; let mut a = 0.0; let mut d = vs(0.0);
            for j in 0..n { a += c[j]; d = b.wd(v(sp.sin() * a.cos().max(0.2), -sp.cos() * a.cos(), -a.sin())).norm(); let q = p + d * (l * fr[j + 3 - n] * if n == 2 { 1.5 } else { 1.0 });
                let k = 1.0 - 0.13 * j as f32; seg.push(Seg { a: p, b: q, r1: r * k * h.knob, rm: r * k * 0.80, r2: r * (k - 0.13) * if j + 1 == n { 0.75 } else { h.knob } }); p = q; }
            if h.claw > 0.0 { let dd = (d - b.z * 0.25).norm(); nail.push(Seg { a: p - d * (r * 1.2) + b.z * (r * 0.25), b: p + dd * h.claw, r1: r * 0.62, rm: r * 0.52, r2: r * 0.10 }); } };
        for i in 0..4 { let t = (i as f32 - 1.5) / 1.5; let rn = |k: i32| h3((h.seed * 17.0) as i32, i as i32, k) - 0.5;
            let o = b.w(v(-sg * t * h.pw * 0.78 * -1.0 * -1.0, -h.pl + 0.012 * t * t * (h.pl / 0.1), 0.002));
            let c = [h.c[0] + h.jit * rn(1), h.c[1] + h.jit * rn(2) * 1.4, h.c[2] + h.jit * rn(3)];
            push(o, -sg * t * h.spread + h.jit * rn(4) * 0.35, h.fl * ln[i], c, h.fr, 3, &mut seg); }
        // большой палец
        push(b.w(v(sg * h.pw * 0.75, -h.pl * 0.30, -0.006)), sg * h.thumb, h.fl * 0.72, [h.c[0] * 0.5 + 0.15, h.c[1] * 0.6, 0.0], h.fr * 1.18, 2, &mut seg);
        let mut lo = vs(9.0); let mut hi = vs(-9.0); for s in seg.iter().chain(nail.iter()) { for q in [s.a, s.b] { lo = v(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z)); hi = v(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z)); } }
        for q in [b.o] { lo = v(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z)); hi = v(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z)); }
        let c = (lo + hi) * 0.5; HandG { seg, nail, palm: b, pl: h.pl, pw: h.pw, th: h.fr * 1.35, c, r: (hi - lo).len() * 0.5 + 0.03 }
    }
    /// расстояние до мяса и до ногтей; far — если дальше, вернуть грубую оценку
    pub fn map(&self, p: V3, far: f32) -> (f32, f32) {
        let b = (p - self.c).len() - self.r; if b > 0.04 && b > far.min(0.4) { return (b, b); }
        let q = self.palm.l(p); let (pl, pw) = (self.pl, self.pw);
        // ладонь: клин из пястных костей
        let ty = sat(-q.y / pl); let w = mix(pw * 0.55, pw, ty); let mut d = bx(v(q.x, q.y + pl * 0.52, q.z), vs(0.0), v(w, pl * 0.52, self.th), self.th * 0.95) * 0.9;
        if d < 0.03 { let f = (q.x / pw * 5.6 + 1.57).sin(); d -= 0.0045 * f * ss(-0.004, 0.010, q.z) * ss(0.0, 0.35, ty) * (self.th / 0.012); d += 0.006 * bell(q.x, 0.0, pw * 0.8) * bell(ty, 0.55, 0.5) * ss(0.0, -0.01, q.z); }
        for (i, s) in self.seg.iter().enumerate() { let e = cone3(p, s.a, s.b, s.r1, s.rm, s.r2); d = smin(d, e, if i % 3 == 0 || i >= 12 { s.r1 * 1.1 } else { s.r1 * 0.25 }); }
        let mut n = 9.0f32; for s in &self.nail { n = n.min(cone3(p, s.a, s.b, s.r1, s.rm, s.r2)); }
        (d, n)
    }
}
/// стежки по ломаной на развёртке: (u,v) — координаты на поверхности, h — высота над поверхностью. Возвращает (расстояние до шва, расстояние до нитки)
pub fn stitch(u: f32, w: f32, h: f32, pts: &[(f32, f32)], step: f32, len: f32, r: f32, seed: i32) -> (f32, f32) {
    let mut seam = 9.0f32; let mut th = 9.0f32; let mut acc = 0.0;
    for k in 0..pts.len() - 1 { let (a, b) = (pts[k], pts[k + 1]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt(); let (tx, ty) = (dx / l, dy / l);
        let (px, py) = (u - a.0, w - a.1); let s = px * tx + py * ty; let n = -px * ty + py * tx; let sc = s.max(0.0).min(l); let e = ((s - sc) * (s - sc) + n * n).sqrt(); seam = seam.min(e);
        if e < len * 1.6 { let i = ((s + acc) / step).floor(); let rn = |q: i32| h3(i as i32, seed, q) - 0.5; let c = (i + 0.5 + 0.35 * rn(1)) * step - acc;
            if c > 0.0 && c < l { let sl = 0.45 * rn(2) + 0.25; let (ax, ay) = (sl, 1.0f32); let al = (ax * ax + ay * ay).sqrt(); let (ax, ay) = (ax / al, ay / al); let hl = len * (0.85 + 0.6 * rn(3));
                let (qx, qy) = (s - c, n); let t = (qx * ax + qy * ay).max(-hl).min(hl); let (ex, ey) = (qx - t * ax, qy - t * ay); let z = h - r * 1.1 * (1.0 - (t / hl) * (t / hl)); th = th.min((ex * ex + ey * ey + z * z).sqrt() - r); } }
        acc += l; }
    (seam, th)
}
/// тонкие ветвящиеся вены: 0..1
pub fn veins(q: V3, f: f32) -> f32 { let w = v(noise(q * f * 1.3 + vs(3.0)), noise(q * f * 1.3 + vs(17.0)), noise(q * f * 1.3 + vs(31.0))) * 0.9; let a = 1.0 - (noise(q * f + w) * 2.0 - 1.0).abs(); let b = 1.0 - (noise(q * f * 2.1 + w * 1.7 + vs(40.0)) * 2.0 - 1.0).abs(); (ss(0.90, 0.985, a)).max(0.65 * ss(0.90, 0.985, b)) }
/// складки поперёк конечности
pub fn rings(y: f32, a: f32, step: f32) -> f32 { let t = (y / step + 0.35 * noise(v(a * 1.7, y / step * 0.6, 4.0))) * std::f32::consts::TAU; let s = 0.5 + 0.5 * t.sin(); s * s }

/// зубная дуга. q: y>0 — в десну, y<0 — к коронкам; z=0 — передний край дуги
pub fn arch(q: V3, a: f32, b: f32, sd: i32, fine: bool) -> (f32, f32) {
    let z = q.z + b; let th = (q.x / a).atan2(z / b); let ro = v(q.x / a, 0.0, z / b).len(); let ra = (ro - 1.0) * a.min(b); let rr = (a + b) * 0.5; let bnd = v(0.0, q.y, ra).len() - 0.36; if bnd > 0.1 { return (bnd, bnd); }
    let st = 0.078; let u = th * rr / st + 0.5; let i = u.floor(); let f = u - i - 0.5; let back = ss(0.8, 1.35, th.abs());
    let sc = (u * std::f32::consts::TAU).cos(); let bumps = if fine { 0.010 * (noise(q * 14.0) - 0.5) } else { 0.0 };
    let gum = v(0.0, (q.y - 0.055 + 0.012 * sc) * 0.62, ra + 0.01).len() - 0.070 * (1.0 - 0.75 * back) + 0.10 * ss(1.25, 1.5, th.abs()) + bumps - 0.007 * -sc * ss(0.10, 0.0, q.y); let mut t = 9.0f32;
    for j in [i, if f > 0.0 { i + 1.0 } else { i - 1.0 }] { if j.abs() * st / rr > 1.25 { continue; } let rn = |k: i32| h3(j as i32, sd, k); if rn(1) < 0.13 { continue; } let fr = 1.0 - (j.abs() / 6.0).min(1.0); let l = (0.105 + 0.075 * fr + 0.075 * rn(2)) * if rn(7) < 0.15 { 0.45 } else { 1.0 }; let w = st * (0.38 + 0.13 * fr + 0.05 * rn(3)); let c = j * st;
        let y = -q.y - 0.01; let p = v(th * rr - c - (rn(4) - 0.5) * 0.45 * y, y - l * 0.5, ra - (rn(5) - 0.5) * 0.05 + 0.10 * y); let tw = 1.0 - 0.28 * sat(0.5 - p.y / l) - 0.20 * ss(0.3, 0.5, p.y / l) * rn(6); t = t.min(bx(v(p.x / tw, p.y, p.z), vs(0.0), v(w, l * 0.5 + 0.02, 0.030), 0.026)); }
    (gum * 0.8, t * 0.75)
}

// ---------- быстрый просмотр ----------
/// q <клип> <кадры через запятую> [масштаб] [сглаживание] [свет 0..3] [yaw] ; meta — записать meta.json; остальное — стандартный run
pub fn go(name: &str, clips: Vec<Clip>) {
    let a: Vec<String> = std::env::args().skip(1).collect(); let t0 = std::time::Instant::now();
    match a.get(0).map(|s| s.as_str()).unwrap_or("") {
        "q" => { let c = clips.iter().find(|c| c.name == a[1]).expect("клип"); let fs: Vec<f32> = a[2].split(',').map(|s| s.parse().unwrap()).collect();
            let g = |i: usize, d: f32| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d); let k = g(3, 1.0); let aa = g(4, 2.0) as usize; let li = [[0.9, 0.55, 0.45], [1.0, 0.3, 0.1], [0.1, 1.0, 0.1], [0.12, 0.2, 1.0]][g(5, 0.0) as usize];
            let mut cc = c.cam; cc.ppm *= k; cc.w = (cc.w as f32 * k) as usize; cc.h = (cc.h as f32 * k) as usize; cc.yaw += g(6, 0.0); let mut o = Img::new(cc.w * fs.len(), cc.h, [0, 0, 0, 255]);
            for (i, f) in fs.iter().enumerate() { let fr = render(&*(c.make)(f / c.n as f32), &cc, aa); o.blit(&fr.lit(li, v(0.03, 0.032, 0.034)), i * cc.w, 0); }
            let p = format!("out/{name}/q_{}.png", c.name); o.save(&p); println!("{p} {}x{} {:.1} c", o.w, o.h, t0.elapsed().as_secs_f32()); }
        "c" => { let c = clips.iter().find(|c| c.name == a[1]).expect("клип"); let g = |i: usize, d: f32| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d); let sz = g(5, 0.5); let hh = g(6, 620.0) as usize;
            let cc = Cam::close(v(g(3, 0.0), g(4, 1.9), 0.0), sz, 3.5, hh * 3 / 4, hh).turn(g(8, 0.0), g(9, 0.0)); let f = (c.make)(g(2, 0.0) / c.n as f32); let fr = render(&*f, &cc, g(7, 1.0) as usize); let mut o = Img::new(cc.w * 2, cc.h, [0, 0, 0, 255]);
            for (i, l) in [[0.9, 0.55, 0.35], [0.10, 0.35, 1.0]].iter().enumerate() { o.blit(&fr.lit(*l, v(0.03, 0.032, 0.034)), i * cc.w, 0); } let p = format!("out/{name}/c.png"); o.save(&p); println!("{p} {:.1} c", t0.elapsed().as_secs_f32()); }
        "one" => { let c = clips.iter().find(|c| c.name == a[1]).expect("клип"); for i in a[2].split(',').map(|s| s.parse::<usize>().unwrap()) { let b = format!("out/{name}/{}_{:02}", c.name, i); render(&*(c.make)(i as f32 / c.n as f32), &c.cam, 3).save(&b); println!("{b} {:.0} c", t0.elapsed().as_secs_f32()); } }
        "meta" => { let mut js = String::from("{\n"); for c in clips.iter() { js += &format!("  \"{}\": {{\"n\":{},\"w\":{},\"h\":{},\"ppm\":{},\"cy\":{},\"ty\":{}}},\n", c.name, c.n, c.cam.w, c.cam.h, c.cam.ppm, c.cam.cy, c.cam.target.y); }
            js.pop(); js.pop(); js += "\n}\n"; let _ = std::fs::create_dir_all(format!("out/{name}")); std::fs::write(format!("out/{name}/meta.json"), js).unwrap(); println!("out/{name}/meta.json"); }
        _ => run(name, clips),
    }
}

// ---------- лента ткани: ломаная с шириной и нормалью ----------
#[derive(Clone)] pub struct Strip { pub p: Vec<V3>, pub w: Vec<f32>, pub n: V3, pub c: V3, pub c2: V3, pub r: f32, pub seed: f32 }
impl Strip {
    pub fn new(p: Vec<V3>, w: Vec<f32>, n: V3, seed: f32) -> Strip { let c = p[0]; let c2 = p[p.len() - 1]; let mut e = 0.0f32; for q in &p { e = e.max(cap(*q, c, c2, 0.0)); } let m = w.iter().cloned().fold(0.0, f32::max); Strip { c, c2, r: e + m * 1.4 + 0.01, p, w, n, seed } }
    pub fn map(&self, p: V3, far: f32) -> f32 {
        let b = cap(p, self.c, self.c2, self.r); if b > 0.0 && b > far.min(0.3) { return b.max(0.004); } if b > 0.03 { return b; } let mut d = 9.0f32; let k = self.p.len() - 1; let mut acc = 0.0;
        for i in 0..k { let (a, b) = (self.p[i], self.p[i + 1]); let ba = b - a; let l = ba.len(); let t = sat((p - a).dot(ba) / (l * l)); let y = ba / l; let x = y.cross(self.n).norm(); let z = x.cross(y); let q = p - (a + ba * t); let s = acc + t * l; let u = q.dot(x);
            let wn = 0.62 + 0.45 * noise(v(s * 14.0, u.signum() * 2.0 + 5.0, self.seed)) + 0.35 * noise(v(s * 60.0, u.signum() * 2.0 + 5.0, self.seed)); let w = mix(self.w[i], self.w[i + 1], t) * wn; let cu = 0.35 * (u / w.max(0.004)).clamp(-1.0, 1.0); let h = q.dot(z) + w * (cu * cu * 2.0 - 0.1) * (noise(v(s * 7.0, 1.0, self.seed + 9.0)) * 2.0 - 1.0) + 0.0040 * (noise(v(u * 90.0, s * 6.0, self.seed)) - 0.5) + 0.010 * (noise(v(u * 14.0, s * 5.0, self.seed + 3.0)) - 0.5);
            let e = (u.abs() - w).max(0.0); let hh = (h.abs() - 0.0025).max(0.0); let yy = q.dot(y).abs(); d = d.min((e * e + hh * hh + yy * yy).sqrt() - 0.0022); acc += l; } d * 0.72
    }
}
/// свободно висящая лента: от точки a длиной l; sway(t) — смещение на доле t; push — вытолкнуть из тела
pub fn hang(a: V3, l: f32, w: f32, n: V3, seed: f32, sway: &dyn Fn(f32) -> V3, push: &dyn Fn(V3) -> f32) -> Strip {
    let k = 5; let mut p = vec![]; let mut ws = vec![]; for i in 0..=k { let t = i as f32 / k as f32; let mut q = a + v(0.0, -l * t, 0.0) + sway(t) * t; for _ in 0..6 { let e = push(q); if e < 0.012 && i > 0 { q += n * (0.014 - e).max(0.002); } } p.push(q); ws.push(w * (1.0 - 0.80 * t * t * t) * (0.7 + 0.6 * h3(i, (seed * 7.0) as i32, 3))); } Strip::new(p, ws, n, seed)
}
