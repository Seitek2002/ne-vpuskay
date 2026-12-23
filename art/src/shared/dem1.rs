//! Общие детали демонов «Ползун» и «Вдова»: пряди и лоскуты (тысячи отрезков в сетке), костлявые кисти, зубы, кожа.
#![allow(dead_code)]
use art::prelude::*;
pub const TAU: f32 = 6.2831853;
pub struct Rng(pub u32);
impl Rng {
    pub fn new(s: u32) -> Rng { let mut r = Rng(s.wrapping_mul(2654435761) | 1); for _ in 0..4 { r.f(); } r }
    pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216.0 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
/// шум, бесшовный по фазе f: p — точка, r — размах изменения за цикл
#[inline] pub fn tnoise(p: V3, f: f32, r: f32) -> f32 { let (s, c) = (f * TAU).sin_cos(); noise(v(p.x + r * c, p.y + r * s, p.z)) }
/// отрезок-волос (w=0) или лоскут ткани шириной h1..h2 вдоль единичного вектора w
#[derive(Clone, Copy)] pub struct Seg { pub a: V3, pub b: V3, pub r1: f32, pub r2: f32, pub w: V3, pub h1: f32, pub h2: f32, pub m: u32, pub id: f32, pub t: f32 }
impl Seg {
    pub fn hair(a: V3, b: V3, r1: f32, r2: f32, m: u32, id: f32, t: f32) -> Seg { Seg { a, b, r1, r2, w: vs(0.0), h1: 0.0, h2: 0.0, m, id, t } }
    #[inline(always)] pub fn d(&self, p: V3) -> f32 {
        let pa = p - self.a; let ba = self.b - self.a; let t = sat(pa.dot(ba) / (ba.dot(ba) + 1e-12)); let q = pa - ba * t; let r = mix(self.r1, self.r2, t);
        if self.h1 + self.h2 > 0.0 { let h = mix(self.h1, self.h2, t); let s = q.dot(self.w).max(-h).min(h); (q - self.w * s).len() - r } else { q.len() - r }
    }
    /// вдоль и поперёк лоскута (0..1, -1..1)
    pub fn uv(&self, p: V3) -> (f32, f32) { let pa = p - self.a; let ba = self.b - self.a; let t = sat(pa.dot(ba) / (ba.dot(ba) + 1e-12)); let h = mix(self.h1, self.h2, t).max(1e-4); (t, pa.dot(self.w) / h) }
}
/// Много отрезков + равномерная сетка: запрос расстояния почти бесплатный
pub struct Strands { pub s: Vec<Seg>, lo: V3, n: [i32; 3], cs: f32, st: Vec<u32>, it: Vec<u32>, near: Vec<u32>, mg: f32 }
impl Strands {
    pub fn build(s: Vec<Seg>, cs: f32) -> Strands {
        if s.is_empty() { return Strands { s, lo: vs(0.0), n: [0; 3], cs, st: vec![], it: vec![], near: vec![], mg: 0.0 }; }
        let mg = cs * 0.8; let (mut lo, mut hi) = (vs(1e9), vs(-1e9));
        for g in &s { let e = g.r1.max(g.r2) + g.h1.max(g.h2) + mg; for p in [g.a, g.b] { lo = v(lo.x.min(p.x - e), lo.y.min(p.y - e), lo.z.min(p.z - e)); hi = v(hi.x.max(p.x + e), hi.y.max(p.y + e), hi.z.max(p.z + e)); } }
        let n = [((hi.x - lo.x) / cs) as i32 + 1, ((hi.y - lo.y) / cs) as i32 + 1, ((hi.z - lo.z) / cs) as i32 + 1]; let tot = (n[0] * n[1] * n[2]) as usize; let hd = cs * 0.866;
        let mut cells: Vec<Vec<u32>> = vec![vec![]; tot]; let ctr = |x: i32, y: i32, z: i32| lo + v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * cs;
        for (i, g) in s.iter().enumerate() { let e = g.r1.max(g.r2) + g.h1.max(g.h2) + mg; let f = |a: f32, b: f32, l: f32, k: i32| ((((a.min(b) - e - l) / cs) as i32).max(0), (((a.max(b) + e - l) / cs) as i32).min(k - 1));
            let (x0, x1) = f(g.a.x, g.b.x, lo.x, n[0]); let (y0, y1) = f(g.a.y, g.b.y, lo.y, n[1]); let (z0, z1) = f(g.a.z, g.b.z, lo.z, n[2]);
            for z in z0..=z1 { for y in y0..=y1 { for x in x0..=x1 { if g.d(ctr(x, y, z)) < hd + mg { cells[((z * n[1] + y) * n[0] + x) as usize].push(i as u32); } } } } }
        let mut near = vec![u32::MAX; tot]; let mut nd = vec![1e9f32; tot]; let mut st = Vec::with_capacity(tot + 1); let mut it = vec![];
        for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { let c = ((z * n[1] + y) * n[0] + x) as usize; st.push(it.len() as u32); for &i in &cells[c] { it.push(i); let d = s[i as usize].d(ctr(x, y, z)); if d < nd[c] { nd[c] = d; near[c] = i; } } } } } st.push(it.len() as u32);
        // распространение ближайшего отрезка в пустые клетки
        for pass in 0..4 { let rev = pass % 2 == 1; for k in 0..tot { let c = if rev { tot - 1 - k } else { k }; if st[c + 1] > st[c] { continue; } let x = c as i32 % n[0]; let y = (c as i32 / n[0]) % n[1]; let z = c as i32 / (n[0] * n[1]); let p = ctr(x, y, z);
            for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1), (1, 1, 0), (-1, -1, 0), (0, 1, 1), (0, -1, -1), (1, 0, 1), (-1, 0, -1)] { let (a, b, e) = (x + dx, y + dy, z + dz); if a < 0 || b < 0 || e < 0 || a >= n[0] || b >= n[1] || e >= n[2] { continue; }
                let i = near[((e * n[1] + b) * n[0] + a) as usize]; if i != u32::MAX && i != near[c] { let d = s[i as usize].d(p); if d < nd[c] { nd[c] = d; near[c] = i; } } } } }
        Strands { s, lo, n, cs, st, it, near, mg }
    }
    /// расстояние и номер ближайшего отрезка
    #[inline] pub fn q(&self, p: V3) -> (f32, u32) {
        if self.s.is_empty() { return (1e9, 0); }
        let q = (p - self.lo) / self.cs; let f = |a: f32, n: i32| (a as i32).max(0).min(n - 1); let c = ((f(q.z, self.n[2]) * self.n[1] + f(q.y, self.n[1])) * self.n[0] + f(q.x, self.n[0])) as usize;
        let (a, b) = (self.st[c] as usize, self.st[c + 1] as usize); let (mut d, mut i) = (1e9f32, 0u32);
        if b > a { for &k in &self.it[a..b] { let e = self.s[k as usize].d(p); if e < d { d = e; i = k; } } } else if self.near[c] != u32::MAX { i = self.near[c]; d = self.s[i as usize].d(p); }
        if d > self.mg { d = (d * 0.85).max(self.mg); } (d, i)
    }
}
/// Прядь: старт, направление, длина, радиус, упругость (0 — сразу вниз), волнистость; push — вытолкнуть точку из тела; wind — ветер в точке
pub fn strand(out: &mut Vec<Seg>, r: &mut Rng, p0: V3, d0: V3, len: f32, r0: f32, n: usize, stiff: f32, wave: f32, m: u32, push: &dyn Fn(V3) -> V3, wind: &dyn Fn(V3, f32) -> V3) {
    let id = r.f(); let sd = r.r(0.0, 90.0); let st = len / n as f32; let mut p = p0; let mut d = d0.norm();
    for i in 0..n { let t = i as f32 / n as f32; let w = v(noise(v(sd, p.y * 14.0, 1.0)) - 0.5, 0.0, noise(v(sd, p.y * 14.0, 7.0)) - 0.5) * wave * 2.0;
        d = (d * stiff + (v(0.0, -1.0, 0.0) + w + wind(p, t)) * (1.0 - stiff)).norm(); let mut e = push(p + d * st); if e.y < 0.008 { e.y = 0.008 + 0.004 * id; }
        let f = |t: f32| r0 * (1.0 - 0.80 * t * t); out.push(Seg::hair(p, e, f(t), f(t + 1.0 / n as f32), m, id, t)); d = (e - p).norm(); p = e; }
}
/// Лоскут ткани: полоса шириной w0 вдоль side, сужается и рвётся к концу
pub fn rag(out: &mut Vec<Seg>, r: &mut Rng, p0: V3, d0: V3, side: V3, len: f32, w0: f32, th: f32, n: usize, stiff: f32, wave: f32, m: u32, push: &dyn Fn(V3) -> V3, wind: &dyn Fn(V3, f32) -> V3) {
    let id = r.f(); let sd = r.r(0.0, 90.0); let st = len / n as f32; let mut p = p0; let mut d = d0.norm(); let mut s = side.norm(); let tw = r.r(-1.0, 1.0) * wave; let mut wp = w0;
    for i in 0..n { let t = (i + 1) as f32 / n as f32; let w = v(noise(v(sd, p.y * 9.0, 1.0)) - 0.5, 0.0, noise(v(sd, p.y * 9.0, 7.0)) - 0.5) * wave * 2.0;
        d = (d * stiff + (v(0.0, -1.0, 0.0) + w + wind(p, t)) * (1.0 - stiff)).norm(); let mut e = push(p + d * st); if e.y < 0.01 { e.y = 0.01; }
        d = (e - p).norm(); s = (s + d.cross(s) * tw * 0.22).norm(); let sw = (s - d * s.dot(d)).norm(); let wn = w0 * (1.0 - 0.75 * t.powf(1.6)) * (0.72 + 0.5 * noise(v(sd * 3.0, t * 5.0, 0.0)));
        out.push(Seg { a: p, b: e, r1: th, r2: th, w: sw, h1: wp, h2: wn, m, id, t }); wp = wn; s = sw; p = e; }
}

// ---------------- костлявая кисть -----------------
/// Кисть задаётся запястьем w, направлением ладони dir, нормалью тыльной стороны nrm. sg=+1 — большой палец со стороны dir×nrm
#[derive(Clone, Copy)] pub struct HandP { pub w: V3, pub dir: V3, pub nrm: V3, pub sg: f32, pub sz: f32, pub flen: f32, pub spread: f32, pub palm: f32,
    /// сгиб трёх суставов каждого пальца (+ к ладони)
    pub c: [[f32; 3]; 4], pub th: [f32; 3], pub thin: f32, pub nail: f32 }
impl Default for HandP { fn default() -> Self { HandP { w: vs(0.0), dir: v(0., -1., 0.), nrm: v(0., 0., 1.), sg: 1.0, sz: 1.0, flen: 1.0, spread: 0.12, palm: 1.0, c: [[0.2, 0.3, 0.2]; 4], th: [0.7, 0.2, 0.2], thin: 1.0, nail: 1.0 } } }
#[derive(Clone)] pub struct HandG { pub c: V3, pub rad: f32, pub k: f32, meta: [(V3, V3, f32, f32); 5], fing: Vec<[V3; 4]>, fr: f32, nails: Vec<Bone>, nl: f32, pub tips: [V3; 5], pub wrist: V3, pub nrm: V3, tend: [(V3, V3); 4] }
pub fn mkhand(h: &HandP) -> HandG {
    let n = (h.nrm - h.dir.norm() * h.nrm.dot(h.dir.norm())).norm(); let d = h.dir.norm(); let s = d.cross(n) * h.sg; let k = h.sz; let pl = 0.098 * h.palm * k;
    let ln = [0.080f32, 0.092, 0.086, 0.066]; let mut fing = vec![]; let mut nails = vec![]; let mut meta = [(vs(0.), vs(0.), 0.0, 0.0); 5]; let mut tend = [(vs(0.), vs(0.)); 4]; let mut tips = [vs(0.0); 5];
    for i in 0..4 { let u = 1.5 - i as f32; let kn = h.w + d * (pl * (1.0 - 0.045 * (i as f32 - 1.0).abs() - 0.02 * i as f32)) + s * (u * 0.0215 * k) + n * (0.004 * k * (1.0 - (u * u) * 0.35)); let a0 = h.w + s * (u * 0.0115 * k);
        meta[i] = (a0, kn, 0.0125 * k * h.thin, 0.0128 * k * h.thin); tend[i] = (a0 + n * (0.010 * k), kn + n * (0.0115 * k * h.thin));
        let an = u * h.spread; let fd = d * an.cos() + s * an.sin(); let l = ln[i] * h.flen * k; let mut a = 0.0; let mut p = kn; let mut q = [kn; 4]; for j in 0..3 { a += h.c[i][j]; let dd = fd * a.cos() - n * a.sin(); let e = p + dd * (l * [0.46, 0.32, 0.25][j]); q[j + 1] = e; if j == 2 { let nn = fd * a.sin() + n * a.cos(); nails.push(Bone { o: e, x: dd.cross(nn), y: dd, z: nn }); } p = e; } tips[i] = p; fing.push(q); }
    { let a = h.w + d * (0.018 * k) + s * (0.020 * k); let td = (d * h.th[0].cos() + s * h.th[0].sin() - n * 0.25).norm(); let b = a + td * (0.046 * k * h.palm); meta[4] = (a, b, 0.0165 * k * h.thin, 0.0130 * k * h.thin); let l = 0.066 * k * (0.4 + 0.6 * h.flen);
      let mut an = h.th[0]; let mut p = b; let mut q = [b; 4]; let mut last = td; for j in 0..2 { an -= h.th[j + 1]; let dd = (d * an.cos() + s * an.sin() - n * (0.25 + 0.25 * j as f32)).norm(); let e = p + dd * (l * [0.55, 0.45][j]); q[j + 1] = e; p = e; last = dd; } q[3] = q[2]; let nn = (n - last * n.dot(last)).norm(); nails.push(Bone { o: p, x: last.cross(nn), y: last, z: nn }); tips[4] = p; fing.push(q); }
    let mut c = vs(0.0); for t in &tips { c += *t; } c = (c / 5.0).lerp(h.w, 0.42); let mut rad = (h.w - c).len(); for f in &fing { for p in f { rad = rad.max((*p - c).len()); } } HandG { c, rad: rad + 0.03 * k, k, meta, fing, fr: h.thin, nails, nl: h.nail, tips, wrist: h.w, nrm: n, tend }
}
impl HandG {
    #[inline] pub fn bound(&self, p: V3) -> f32 { (p - self.c).len() - self.rad }
    /// кожа кисти
    pub fn d(&self, p: V3) -> f32 {
        let k = self.k; let mut d = 1e9f32; for m in &self.meta { d = smin(d, cone(p, m.0, m.1, m.2, m.3), 0.020 * k); }
        // сухожилия на тыльной стороне
        for t in &self.tend { d = smin(d, cap(p, t.0, t.1, 0.0036 * k), 0.008 * k); }
        let r = k * self.fr; for (i, f) in self.fing.iter().enumerate() { let q = if i == 4 { 1.18 } else { 1.0 - 0.05 * (i as f32 - 1.0).abs() } * r;
            let mut e = cone3(p, f[0], f[1], 0.0112 * q, 0.0082 * q, 0.0092 * q); e = smin(e, cone3(p, f[1], f[2], 0.0092 * q, 0.0073 * q, 0.0077 * q), 0.004 * k); if i < 4 { e = smin(e, cone(p, f[2], f[3], 0.0080 * q, 0.0062 * q), 0.004 * k); }
            e = smin(e, sph(p, f[1] + self.nrm * (0.0012 * k), 0.0102 * q), 0.006 * k); if i < 4 { e = smin(e, sph(p, f[2] + self.nrm * (0.0008 * k), 0.0084 * q), 0.005 * k); e = smin(e, sph(p, f[0] + self.nrm * (0.003 * k), 0.0140 * q), 0.010 * k); }
            // складки на суставах
            for j in 1..3 { let x = (p - f[j]).len(); if x < 0.02 * k && i < 4 { let u = (p - f[j]).dot((f[j + 1] - f[j - 1]).norm()); e += 0.00045 * k * (u / k * 900.0).sin() * (1.0 - x / (0.02 * k)); } }
            d = smin(d, e, 0.009 * k); }
        d
    }
    /// ногти: жёлтые, отросшие
    pub fn nail(&self, p: V3) -> f32 { let k = self.k; let mut d = 1e9f32; for b in &self.nails { let q = b.l(p) / k; let a = v(0.0, -0.006, 0.0045); let l = 0.016 * self.nl; let e = v(0.0, 0.002 + l, 0.0030 - 0.30 * l); let ba = e - a; let t = sat((q - a).dot(ba) / ba.dot(ba)); let c = q - a - ba * t; let w = mix(0.0062, 0.0012, t * t); let e = v(c.x / (w / 0.0030), c.y, c.z).len() - 0.0030 * (1.0 - 0.55 * t); d = d.min(e * 0.75 * k); } d }
    /// суставы (для раскраски): 0..1
    pub fn joint(&self, p: V3) -> f32 { let mut s = 0.0f32; for f in &self.fing { for j in 0..3 { s = s.max(1.0 - (p - f[j]).len() / (0.022 * self.k)); } } sat(s) }
    pub fn tip(&self, p: V3) -> f32 { let mut s = 0.0f32; for f in &self.tips { s = s.max(1.0 - (p - *f).len() / (0.045 * self.k)); } sat(s) }
}
/// Ряд человеческих зубов по дуге (в единицах головы). y0 — край десны, dir — куда растут по y, arc=(радиус x, центр z, радиус z)
pub fn teeth(q: V3, y0: f32, dir: f32, len: f32, arc: V3, da: f32, amax: f32, seed: i32) -> f32 {
    let a = (q.x / arc.x).atan2((q.z - arc.y) / arc.z); let i = (a / da - 0.5).round() as i32; let mut d = 1e9f32;
    let b = ((q.x / arc.x).powi(2) + ((q.z - arc.y) / arc.z).powi(2)).sqrt(); let b = (b - 1.0).abs() * arc.x.min(arc.z) - 0.10; let yb = ((q.y - y0) * dir - len * 0.6).abs() - len * 0.9; if b.max(yb) > 0.12 { return b.max(yb); }
    for j in i - 1..=i + 1 { let ac = (j as f32 + 0.5) * da + (h3(j, seed, 3) - 0.5) * da * 0.22; if ac.abs() > amax || h3(j, seed, 9) > 0.93 { continue; } let (s, c) = ac.sin_cos(); let o = v(arc.x * s, y0, arc.y + arc.z * c); let t = v(arc.x * c, 0.0, -arc.z * s); let tl = t.len(); let t = t / tl; let n = v(-t.z, 0.0, t.x);
        let e = q - o; let ly = e.y * dir; let l = len * (0.78 + 0.5 * h3(j, seed, 5)) * (1.0 + 0.30 * bell(ac.abs(), 2.4 * da, 0.8 * da)); let til = (h3(j, seed, 6) - 0.5) * 0.35; let lx = e.dot(t) + ly * til; let lz = e.dot(n) - ly * (h3(j, seed, 7) - 0.5) * 0.4;
        let w = tl * da * 0.46 * (0.82 + 0.25 * h3(j, seed, 8)); let tp = mix(1.0, 0.80, sat(ly / l)) * ss(-0.12, 0.05, ly); let u = v(lx, ly - l * 0.5 + 0.02, lz); d = d.min(bx(u, vs(0.0), v(w * tp.max(0.2), l * 0.5 + 0.02, 0.030), 0.016) * 0.85); }
    d.min(1.0)
}
/// Мертвенная кожа: пятна, вены, поры, грязь. p — локальная точка в метрах, dirt 0..1
pub fn skin(p: V3, base: V3, dirt: f32) -> V3 {
    let big = fbm(p * 9.0, 3); let mid = fbm(p * 34.0 + vs(5.0), 2); let fine = noise(p * 420.0); let mut c = base * (0.70 + 0.42 * mid + 0.18 * fine);
    c = c.lerp(c * v(0.80, 0.62, 0.70), ss(0.50, 0.72, big)); c = c.lerp(c * v(0.72, 0.80, 0.60), ss(0.52, 0.30, big) * 0.8);
    let ve = vein(p); c = c.lerp(c * v(0.42, 0.44, 0.58), ve * 0.75);
    let g = fbm(p * 21.0 + vs(31.0), 3); c = c.lerp(rgb(0x1f1812), ss(0.60 - 0.25 * dirt, 0.80 - 0.15 * dirt, g) * 0.75 * dirt.min(1.0)); c
}
/// сеть вен 0..1
pub fn vein(p: V3) -> f32 { let w = v(noise(p * 17.0), noise(p * 17.0 + vs(9.0)), noise(p * 17.0 + vs(21.0))) * 0.55; let q = p * 11.0 + w; let r = 1.0 - (noise(q) * 2.0 - 1.0).abs(); let r2 = 1.0 - (noise(q * 2.1 + vs(3.0)) * 2.0 - 1.0).abs(); sat(ss(0.90, 0.985, r) + 0.6 * ss(0.92, 0.99, r2)) }
/// рельеф старой кожи, м: мелкие морщины и вены (вычитать из расстояния)
pub fn skin_rel(p: V3, k: f32) -> f32 { let a = ridge(v(p.x * 60.0, p.y * 95.0, p.z * 60.0), 2); (0.0014 * (a - 0.5) + 0.0011 * vein(p) + 0.0007 * (noise(p * 230.0) - 0.5)) * k }
/// Увеличенная копия фигуры — у скримеров даёт резкие мелкие детали
pub struct Big<F: Figure> { pub f: F, pub k: f32 }
impl<F: Figure> Figure for Big<F> { fn map(&self, p: V3) -> D { let r = self.f.map(p / self.k); D { d: r.d * self.k, m: r.m } } fn surf(&self, p: V3, n: V3, m: u32) -> Surf { self.f.surf(p / self.k, n, m) } }
/// Свой чистовик: `fin <клип> [сглаживание] [с] [по]` — кадры одного клипа, `meta` — только meta.json (формат как у `run`).
pub fn run2(name: &str, clips: Vec<Clip>) {
    let a: Vec<String> = std::env::args().skip(1).collect(); let f = |i: usize, d: usize| a.get(i).and_then(|s| s.parse::<usize>().ok()).unwrap_or(d);
    match a.get(0).map(|s| s.as_str()).unwrap_or("") {
        "fin" => { let c = clips.iter().find(|c| Some(c.name) == a.get(1).map(|s| s.as_str())).expect("нет такого клипа"); let t0 = std::time::Instant::now();
            for i in f(3, 0)..f(4, c.n).min(c.n) { render(&*(c.make)(i as f32 / c.n as f32), &c.cam, f(2, 3)).save(&format!("out/{name}/{}_{:02}", c.name, i)); println!("{} {i} {:.0} c", c.name, t0.elapsed().as_secs_f32()); } }
        "meta" => { let l: Vec<String> = clips.iter().map(|c| format!("  \"{}\": {{\"n\":{},\"w\":{},\"h\":{},\"ppm\":{},\"cy\":{},\"ty\":{}}}", c.name, c.n, c.cam.w, c.cam.h, c.cam.ppm, c.cam.cy, c.cam.target.y)).collect(); std::fs::write(format!("out/{name}/meta.json"), format!("{{\n{}\n}}\n", l.join(",\n"))).unwrap(); }
        _ => run(name, clips),
    }
}
