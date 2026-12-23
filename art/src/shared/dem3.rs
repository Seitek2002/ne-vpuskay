//! Общие детали трёх демонов: цепочки звеньев, костлявые руки, кисти, зубы, вены, лохмотья.
#![allow(dead_code)]
use art::prelude::*;
pub const FAR: f32 = 0.13;
/// ось y вдоль (a←b), z ближе к fwd
pub fn frame(o: V3, y: V3, z: V3) -> Bone { let y = y.norm(); let x = y.cross(z).norm(); Bone { o, x, y, z: x.cross(y) } }
/// Цепочка конических звеньев в мировых координатах. waist<1 — кость тоньше между суставами.
pub struct Chain { pub a: Vec<V3>, pub r: Vec<f32>, pub k: f32, pub waist: f32, pub c: V3, pub br: f32, pub m: u32 }
impl Chain {
    pub fn new(a: Vec<V3>, r: Vec<f32>, k: f32, waist: f32, m: u32) -> Chain { let mut c = vs(0.0); for q in &a { c += *q; } let c = c / a.len() as f32; let mut br = 0.0f32; for i in 0..a.len() { br = br.max((a[i] - c).len() + r[i] * 1.2); } Chain { a, r, k, waist, c, br, m } }
    #[inline(always)] pub fn b(&self, p: V3) -> f32 { (p - self.c).len() - self.br }
    pub fn d(&self, p: V3) -> f32 { let mut d = 1e9f32; for i in 1..self.a.len() { let (r1, r2) = (self.r[i - 1], self.r[i]); let q = cone3(p, self.a[i - 1], self.a[i], r1, (r1 + r2) * 0.5 * self.waist, r2); d = if i == 1 { q } else { smin(d, q, self.k) }; } d }
    /// добавить в общую сцену с учётом границ
    #[inline(always)] pub fn put(&self, p: V3, r: &mut D, k: f32) { let b = self.b(p); if b > r.d + k { return; } if b > FAR { r.add(b, self.m); return; } let d = self.d(p); if k > 0.0 { r.adds(d, self.m, k) } else { r.add(d, self.m) } }
}
/// Мокрая прядь: цепочка с продольными волосками
impl Chain { pub fn hair(&self, p: V3, r: &mut D) { let b = self.b(p); if b > r.d { return; } if b > FAR { r.add(b, self.m); return; } let mut d = 1e9f32; let mut off = vs(0.0); let mut rr = 0.0;
        for i in 1..self.a.len() { let (a, e) = (self.a[i - 1], self.a[i]); let pa = p - a; let ba = e - a; let h = sat(pa.dot(ba) / ba.dot(ba)); let o = pa - ba * h; let q = mix(self.r[i - 1], self.r[i], h); let t = o.len() - q; if t < d { d = t; off = o; rr = q; } }
        if d < 0.02 { let an = off.x.atan2(off.z); d += rr * (0.42 * (noise(v(an * 2.6 + self.c.x * 50.0, p.y * 9.0, self.c.z * 40.0)) - 0.4) + 0.22 * (noise(v(an * 7.0, p.y * 16.0, self.c.x * 90.0)) - 0.5)); } r.add(d * 0.85, self.m); } }
/// тонкие ветвящиеся линии 0..1 (вены, трещины)
#[inline(always)] pub fn veins(q: V3, f: f32) -> f32 { let w = v(noise(q * (f * 0.7) + vs(3.1)), noise(q * (f * 0.7) + vs(9.7)), noise(q * (f * 0.7) + vs(17.3))) * 1.3; let r = 1.0 - (noise(q * f + w) * 2.0 - 1.0).abs(); ss(0.88, 0.985, r) }
/// Звено костлявой конечности: локальная кость, длина, радиусы; сухожилия, вены, складки у суставов
#[derive(Clone, Copy)] pub struct Seg { pub b: Bone, pub l: f32, pub r: [f32; 3], pub seed: f32, pub bow: V3 }
impl Seg {
    pub fn new(a: V3, e: V3, fwd: V3, r: [f32; 3], seed: f32) -> Seg { Seg { b: limb(a, e, fwd), l: (e - a).len(), r, seed, bow: vs(0.0) } }
    /// прогиб кости: смещение середины (мир)
    pub fn bow(mut self, d: V3) -> Seg { self.bow = v(d.dot(self.b.x), 0.0, d.dot(self.b.z)); self }
    #[inline(always)] pub fn raw(&self, p: V3) -> (f32, V3, f32) { let q = self.b.l(p); let h = sat(-q.y / self.l); let q = q - self.bow * (4.0 * h * (1.0 - h)); let g = h.powf(0.75); let r = mix(self.r[0], self.r[2], h) + (self.r[1] - (self.r[0] + self.r[2]) * 0.5) * 4.0 * g * (1.0 - g); ((q + v(0., h * self.l, 0.)).len() - r, q, r) }
    pub fn d(&self, p: V3) -> f32 { let (d, q, r) = self.raw(p); if d > 0.035 { return d; }
        let an = q.x.atan2(q.z); let h = sat(-q.y / self.l); let t = (an * 2.5 + self.seed + 1.2 * h).cos().max(0.0); let mid = ss(0.0, 0.25, h) * ss(1.0, 0.8, h);
        let ten = t * t * 0.16 * r * mid + (an * 5.0 - self.seed * 2.0 + 3.0 * h).cos().max(0.0).powi(3) * 0.07 * r;
        let wr = (q.y * 420.0 + 3.0 * (an * 2.0).sin()).sin() * 0.0011 * (1.0 - ss(0.0, 0.05, (q.y).abs().min((q.y + self.l).abs())));
        (d - ten - wr - 0.0022 * veins(q + vs(self.seed), 15.0) * mid) * 0.92 }
}
/// Кисть, растопыренная по плоскости: w — запястье, dir — куда смотрят пальцы, n — нормаль плоскости к кисти, pl — точка плоскости
pub struct Hand { pub c: Vec<Chain>, pub bc: V3, pub br: f32 }
pub struct HandCfg { pub len: f32, pub spread: f32, pub lift: f32, pub r: f32, pub palm: f32, pub claw: f32, pub m: u32, pub mc: u32, pub side: f32 }
impl Default for HandCfg { fn default() -> Self { HandCfg { len: 0.17, spread: 1.0, lift: 0.05, r: 0.011, palm: 0.085, claw: 0.03, m: 40, mc: 45, side: 1.0 } } }
impl Hand {
    fn fin(mut c: Vec<Chain>) -> Hand { let mut bc = vs(0.0); for q in &c { bc += q.c; } let bc = bc / c.len() as f32; let mut br = 0.0f32; for q in &c { br = br.max((q.c - bc).len() + q.br); } c.shrink_to_fit(); Hand { c, bc, br } }
    pub fn plane(w: V3, dir: V3, n: V3, pl: V3, g: &HandCfg) -> Hand {
        let dir = (dir - n * dir.dot(n)).norm(); let s = n.cross(dir) * g.side; let mut c = vec![]; let h = |p: V3| (p - pl).dot(n);
        let kn = [-0.95f32, -0.36, 0.0, 0.33, 0.72]; let ln = [0.72f32, 0.96, 1.05, 0.98, 0.78];
        for i in 0..5 { let a = kn[i] * g.spread; let di = dir * a.cos() + s * a.sin(); let th = i == 0; let bw = if th { 0.35 } else { 1.0 };
            let base = w + dir * (g.palm * bw) + s * (kn[i] * g.palm * 0.62); let l = g.len * ln[i];
            let hb = h(base); let k1 = base + di * (l * 0.42) + n * (g.lift - 0.35 * hb.max(0.0)); let tip = base + di * l; let tip = tip - n * (h(tip) - g.r * 0.5); let k1h = h(k1); let k1 = if k1h < g.lift { k1 + n * (g.lift - k1h) } else { k1 };
            let k2 = k1.lerp(tip, 0.55) + n * (g.lift * 0.42); let r = g.r * if th { 1.12 } else { 1.0 };
            c.push(Chain::new(vec![w, base, k1, k2, tip], vec![r * 1.75, r * 1.45, r * 1.12, r * 0.98, r * 0.72], r * 0.8, 0.80, g.m));
            if g.claw > 0.0 { let e = tip + (tip - k2).norm() * (g.claw * 0.7) - n * 0.0; let e = e + n * ((g.r * 0.2) - h(e)).max(0.0); c.push(Chain::new(vec![k2.lerp(tip, 0.72) + n * (r * 0.35), tip + n * (r * 0.25), e], vec![r * 0.62, r * 0.60, 0.0012], 0.003, 1.0, g.mc)); } }
        c.push(Chain::new(vec![w, w + dir * (g.palm * 0.55), w + dir * (g.palm * 0.95)], vec![g.r * 1.9, g.r * 2.1, g.r * 1.6], 0.01, 1.0, g.m)); Hand::fin(c) }
    /// Свободная кисть: dir — направление пальцев, pn — нормаль ладони (куда сгибаются), curl 0..1.6
    pub fn free(w: V3, dir: V3, pn: V3, curl: [f32; 5], g: &HandCfg) -> Hand {
        let dir = dir.norm(); let pn = (pn - dir * pn.dot(dir)).norm(); let s = pn.cross(dir) * g.side; let mut c = vec![];
        let kn = [-1.05f32, -0.34, 0.0, 0.32, 0.64]; let ln = [0.74f32, 0.95, 1.05, 0.98, 0.78];
        for i in 0..5 { let a = kn[i] * g.spread; let d0 = dir * a.cos() + s * a.sin(); let bw = if i == 0 { 0.32 } else { 1.0 }; let base = w + dir * (g.palm * bw) + s * (kn[i] * g.palm * 0.58); let l = g.len * ln[i]; let q = curl[i];
            let b = |k: f32| (d0 * (q * k).cos() + pn * (q * k).sin()).norm(); let k1 = base + b(0.35) * (l * 0.42) - pn * (0.006 * g.len / 0.17); let k2 = k1 + b(1.0) * (l * 0.33); let tip = k2 + b(1.6) * (l * 0.27); let r = g.r * if i == 0 { 1.12 } else { 1.0 };
            c.push(Chain::new(vec![w, base, k1, k2, tip], vec![r * 1.75, r * 1.45, r * 1.12, r * 0.98, r * 0.72], r * 0.8, 0.80, g.m));
            if g.claw > 0.0 { let e = tip + b(1.95) * g.claw; c.push(Chain::new(vec![k2.lerp(tip, 0.7) - pn * (r * 0.3), tip - pn * (r * 0.2), e], vec![r * 0.62, r * 0.60, 0.0012], 0.003, 1.0, g.mc)); } }
        c.push(Chain::new(vec![w, w + dir * (g.palm * 0.55), w + dir * (g.palm * 0.95)], vec![g.r * 1.9, g.r * 2.1, g.r * 1.6], 0.01, 1.0, g.m)); Hand::fin(c) }
    pub fn put(&self, p: V3, r: &mut D, k: f32) { let b = (p - self.bc).len() - self.br; if b > r.d + 0.03 { return; } if b > FAR { r.add(b, self.c[0].m); return; } let mut h = D::new(); for c in &self.c { let b = c.b(p); if b > h.d + 0.02 { continue; } let d = c.d(p); if c.m == self.c[0].m { h.adds(d, c.m, 0.010) } else { h.add(d, c.m) } } if k > 0.0 { r.adds(h.d, h.m, k) } else { r.join(h) } }
}
/// Ряд зубов по дуге в плоскости xz вокруг точки c, радиусы rx,rz; растут от y0 к y1; da — шаг угла, amax — край дуги
pub fn teeth(q: V3, c: V3, rx: f32, rz: f32, y0: f32, y1: f32, da: f32, amax: f32, th: f32, seed: i32) -> f32 {
    let p = q - c; let a = (p.x / rx).atan2(p.z / rz); let i0 = (a / da).round(); let mut d = 1e9f32; let n = (amax / da).floor();
    for j in -1..=1 { let i = (i0 + j as f32).max(-n).min(n); let k = i as i32; let u = h3(k, seed, 5); let w = h3(k, seed, 9); let t = h3(k, seed, 13);
        let an = i * da + (w - 0.5) * da * 0.25; let b = v(rx * an.sin(), y0, rz * an.cos()); let ln = (y1 - y0) * (0.62 + 0.55 * u); let e = b + v((t - 0.5) * 0.35 * ln.abs(), ln, (w - 0.35) * 0.3 * ln.abs());
        let r = th * (0.85 + 0.35 * w); d = d.min(cone3(p, b, e, r, r * 0.95, r * 0.16)); } d
}
/// кожа: пятна, поры, вены. q — локальные метры
pub fn skin(q: V3, base: V3, dark: V3, ve: V3, dirt: f32) -> V3 {
    let a = fbm(q * 8.0, 4); let b = fbm(q * 26.0 + vs(5.0), 3); let po = noise(q * 300.0); let s = ss(0.50, 0.72, fbm(q * 15.0 + vs(31.0), 3));
    let mut c = base * (0.72 + 0.42 * a + 0.16 * (b - 0.5) + 0.14 * (po - 0.5)); c = c.lerp(ve, 0.55 * veins(q, 13.0) + 0.25 * veins(q + vs(4.0), 31.0)); c = c.lerp(dark, sat(dirt * (ss(0.46, 0.70, b) * 0.55 + s * 0.5))); c
}
/// Увеличенная копия фигуры — для крупных планов с мелкими деталями
pub struct Big { pub f: Box<dyn Figure>, pub c: V3, pub k: f32 }
impl Figure for Big { fn map(&self, p: V3) -> D { let mut r = self.f.map(self.c + (p - self.c) / self.k); r.d *= self.k; r } fn surf(&self, p: V3, n: V3, m: u32) -> Surf { self.f.surf(self.c + (p - self.c) / self.k, n, m) } }
pub fn wrapd(a: f32, c: f32) -> f32 { let mut d = (a - c).rem_euclid(1.0); if d > 0.5 { d -= 1.0; } d }
/// периодический всплеск
pub fn wb(a: f32, c: f32, w: f32) -> f32 { let t = sat(1.0 - wrapd(a, c).abs() / w); t * t * (3.0 - 2.0 * t) }
/// Рваная полоса ткани: висит вдоль -y своей кости, ширина w, длина l, ph — фаза колыхания
#[derive(Clone, Copy)] pub struct Strip { pub b: Bone, pub l: f32, pub w: f32, pub th: f32, pub seed: f32, pub ph: f32, pub amp: f32, pub m: u32 }
impl Strip { pub fn put(&self, p: V3, r: &mut D) { let q = self.b.l(p); let bd = bx(q, v(0., -self.l * 0.5, 0.), v(self.w * 0.6 + self.amp, self.l * 0.55, self.amp + 0.03), 0.0); if bd > r.d { return; } if bd > FAR { r.add(bd, self.m); return; }
        let h = sat(-q.y / self.l); let z = q.z - self.amp * h * (q.y * 9.0 + self.ph + self.seed * 7.0).sin() - 0.010 * (q.x * 60.0 + self.seed * 3.0 + q.y * 7.0).sin() * (0.4 + h); let x = q.x - self.amp * 0.5 * h * (q.y * 6.0 + self.ph * 1.0 + self.seed).sin();
        let nz = noise(v(x * 55.0 + self.seed * 13.0, q.y * 9.0, 0.0)); let hem = -self.l * (0.62 + 0.38 * nz) ; let wd = self.w * 0.5 * (1.0 - 0.35 * h) * (0.8 + 0.4 * noise(v(self.seed, q.y * 38.0, x.signum() * 3.0)));
        let ho = noise(v(x * 42.0 + self.seed, q.y * 30.0, self.seed * 5.0)); let mut d = (z.abs() - self.th * 0.5).max((x.abs() - wd) * 0.8).max((hem - q.y) * 0.45).max(q.y); d = smax(d, (ho - 0.80 + 0.12 * (1.0 - h)) * 0.02 * 1.0, 0.004); r.add(d * 0.62, self.m); } }
/// Сдвиг фигуры: точка o оказывается в начале координат
pub struct Shift { pub f: Box<dyn Figure>, pub o: V3 }
impl Figure for Shift { fn map(&self, p: V3) -> D { self.f.map(p + self.o) } fn surf(&self, p: V3, n: V3, m: u32) -> Surf { self.f.surf(p + self.o, n, m) } }
/// Кольцо зубов вокруг пасти (плоскость xy), остриями внутрь и к зрителю
pub fn ring_teeth(q: V3, c: V3, rx: f32, ry: f32, n: i32, len: f32, fwd: f32, th: f32, seed: i32) -> f32 {
    let p = q - c; let da = std::f32::consts::TAU / n as f32; let a = (p.y / ry).atan2(p.x / rx); let i0 = (a / da).round() as i32; let mut d = 1e9f32;
    for j in -1..=1 { let i = i0 + j; let k = i.rem_euclid(n); let t = h3(k, seed, 13); let u = h3(k, seed, 5); let w = h3(k, seed, 9); let an = i as f32 * da + (w - 0.5) * da * 0.3; let b = v(rx * an.cos(), ry * an.sin(), (u - 0.5) * 0.04); let inn = v(-an.cos(), -an.sin(), 0.0); let l = len * (0.6 + 0.6 * u); let e = b + inn * l + v(0., 0., fwd * (0.7 + 0.6 * w)); let r = th * (0.8 + 0.4 * w); let me = b.lerp(e, 0.5) + v((t - 0.5) * 0.15 * l, (w - 0.5) * 0.15 * l, 0.12 * l); d = d.min(smin(cone(p, b, me, r * 1.3, r * 0.72), cone(p, me, e, r * 0.72, r * 0.06), r * 0.3)); } d
}
