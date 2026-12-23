//! Рогатый: козлиный череп, витые рога, тлеющие глаза, лохматые ноги с копытами, рваная мантия и цепи.
use art::prelude::*;
#[path = "../shared/dem3.rs"] mod d3; use d3::*;
use std::f32::consts::{PI, TAU};
const BO: u32 = 40; const EY: u32 = 41; const TE: u32 = 42; const GU: u32 = 43; const FU: u32 = 44; const HO: u32 = 45; const SK: u32 = 46; const CK: u32 = 47; const CH: u32 = 48; const LE: u32 = 49; const RG: u32 = 50; const EM: u32 = 51; const CL: u32 = 52;
const HK: f32 = 0.205;
const HINGE: V3 = v(0., -0.02, -0.40);
// ---------------------------------------------------------------- череп (лоб вверх, морда вниз -1.35, зритель +z)
fn skull(q: V3) -> f32 {
    let m = q.mx(); let mut d = ell(q, v(0., 0.30, -0.26), v(0.45, 0.42, 0.50)); d = smin(d, ell(q, v(0., 0.24, 0.02), v(0.42, 0.40, 0.24)), 0.16);
    // переносица и верхняя челюсть
    let br = { let h = sat((0.12 - q.y) / 1.20); let w = mix(0.27, 0.105, h); let zc = 0.10 + 0.10 * h - 0.10 * h * h; let u = v(q.x / w, 0.0, (q.z - zc) / (0.17 - 0.05 * h)); let r = (u.len() - 1.0) * (0.13 - 0.04 * h); r.max(-(q.y + 1.12)).max(q.y - 0.25) }; d = smin(d, br, 0.12);
    d = smin(d, ell(m, v(0.215, -0.42, -0.08), v(0.135, 0.42, 0.22)), 0.12); d = smin(d, cone(m, v(0.40, -0.10, 0.02), v(0.22, -0.55, 0.06), 0.060, 0.030), 0.09); // скуловой гребень
    d = smin(d, cone(m, v(0.115, -0.72, 0.06), v(0.060, -1.28, 0.10), 0.080, 0.050), 0.07); // межчелюстные отростки
    // глазницы с приподнятым краем
    let e = m - v(0.40, 0.03, 0.10); let ax = v(0.62, 0.02, 0.78); let along = e.dot(ax); let rad = (e - ax * along).len(); let ring = ((rad - 0.205).powi(2) + (along + 0.01).powi(2)).sqrt() - 0.052; d = smin(d, ring, 0.07); d = smax(d, -ell(m, v(0.42, 0.03, 0.14), v(0.180, 0.170, 0.24)), 0.03);
    // носовая полость, острые носовые кости
    let nc = ell(q, v(0., -0.90, 0.26), v(0.100 - 0.05 * ss(-0.95, -0.62, q.y), 0.30, 0.22)); d = smax(d, -nc, 0.03); d = smin(d, cone(m, v(0.055, -0.42, 0.215), v(0.018, -0.80, 0.265), 0.045, 0.014), 0.03);
    // виски, швы, трещины
    d = smax(d, -ell(m, v(0.62, 0.36, -0.14), v(0.14, 0.20, 0.30)), 0.10);
    if d.abs() < 0.06 { d += 0.010 * (fbm(q * 9.0, 3) - 0.5); d += 0.014 * ss(0.92, 0.99, 1.0 - (q.x + 0.012 * (q.y * 60.0).sin()).abs() * 6.0) * ss(-0.35, -0.1, q.y); d += 0.012 * veins(q + v(5.3, 1.1, 7.7), 3.0); d += 0.010 * ss(0.62, 0.78, noise(q * 17.0)); } d
}
/// нижняя челюсть в покое
fn mandible(q: V3) -> f32 { let m = q.mx(); let mut d = cone(m, v(0.33, 0.06, -0.40), v(0.30, -0.34, -0.42), 0.085, 0.105); d = smin(d, cone(m, v(0.30, -0.34, -0.42), v(0.075, -1.16, -0.16), 0.095, 0.070), 0.10); d = smin(d, ell(q, v(0., -1.20, -0.13), v(0.125, 0.085, 0.075)), 0.06); if d.abs() < 0.06 { d += 0.012 * (fbm(q * 9.0, 3) - 0.5) + 0.010 * veins(q, 3.6); } d }
/// зубы вдоль челюстей: ряд от заднего (y0) к переднему (y1) по обе стороны; dz — направление роста
fn jaw_teeth(q: V3, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, n: f32, len: f32, dz: f32, th: f32, seed: i32) -> f32 {
    let m = q.mx(); let t = (q.y - y0) / (y1 - y0); let i0 = (t * n).round(); let mut d = 1e9f32; for j in -1..=1 { let i = (i0 + j as f32).max(0.0).min(n); let h = i / n; let k = i as i32 + if q.x < 0.0 { 50 } else { 0 }; let u = h3(k, seed, 1); let w = h3(k, seed, 2) - 0.5; let b = v(mix(x0, x1, h), mix(y0, y1, h), mix(z0, z1, h)); let l = len * (0.55 + 0.7 * u) * (0.7 + 0.6 * h); let e = b + v(w * 0.03 - 0.01, -0.10 * l + w * 0.05, dz * l); let r = th * (0.85 + 0.3 * u); d = d.min(cone3(m, b, e, r, r * 0.8, r * 0.10)); } d }
struct Horn { ck: Vec<(V3, f32)>, p: Vec<V3>, r: Vec<f32>, b: Vec<Bone>, c: V3, br: f32, tw: f32, ring: f32 }
impl Horn {
    fn new(k: &[V3], r: &[f32], hb: &Bone, sg: f32, tw: f32, ring: f32, o: f32) -> Horn { let k: Vec<V3> = k.iter().map(|q| if o > 0.0 { (*q - SH).roty(SA * o) + SH + ST * o } else { *q }).collect(); let n = k.len(); let g = |i: i32| k[i.max(0).min(n as i32 - 1) as usize]; let mut p = vec![]; let mut rr = vec![]; let sub = 3; for i in 0..n - 1 { for j in 0..sub { let t = j as f32 / sub as f32; let (a, b, c, d) = (g(i as i32 - 1), g(i as i32), g(i as i32 + 1), g(i as i32 + 2)); let q = (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5; p.push(q); rr.push(mix(r[i], r[i + 1], t)); } } p.push(k[n - 1]); rr.push(r[n - 1]);
        let p: Vec<V3> = p.iter().map(|q| hb.w(v(q.x * sg, q.y, q.z) * HK)).collect(); let r: Vec<f32> = rr.iter().map(|q| q * HK).collect(); let mut b = vec![]; let mut z = hb.z; for i in 0..p.len() - 1 { let f = frame(p[i], p[i] - p[i + 1], z); z = f.z; b.push(f); } let mut c = vs(0.0); for q in &p { c += *q; } let c = c / p.len() as f32; let br = p.iter().zip(&r).map(|(q, r)| (*q - c).len() + r * 1.4).fold(0.0f32, f32::max); let ck = (0..(p.len() - 1 + 5) / 6).map(|i| { let a = &p[i * 6..(i * 6 + 7).min(p.len())]; let mut c = vs(0.0); for q in a { c += *q; } let c = c / a.len() as f32; (c, a.iter().map(|q| (*q - c).len()).fold(0.0f32, f32::max) + r[i * 6] * 1.05) }).collect(); Horn { ck, p, r, b, c, br, tw: tw * sg, ring } }
    fn put(&self, p: V3, r: &mut D) { let bd = (p - self.c).len() - self.br; if bd > r.d { return; } if bd > FAR { r.add(bd, HO); return; } let n = self.p.len(); let mut skip = false; let mut best = (1e9f32, 0usize, 0.0f32); for i in 1..n { if (i - 1) % 6 == 0 { let c = self.ck[(i - 1) / 6]; skip = (p - c.0).len() - c.1 > best.0.min(r.d); } if skip { continue; } let (a, e) = (self.p[i - 1], self.p[i]); let pa = p - a; let ba = e - a; let h = sat(pa.dot(ba) / ba.dot(ba)); let d = (pa - ba * h).len() - mix(self.r[i - 1], self.r[i], h); if d < best.0 { best = (d, i - 1, h); } }
        if best.0 > 1e8 { return; } let mut d = best.0; if d < 0.03 { let q = self.b[best.1].l(p); let t = (best.1 as f32 + best.2) / (n - 1) as f32; let rr = mix(self.r[best.1], self.r[best.1 + 1], best.2); let a = q.x.atan2(q.z) + self.tw * t; let rg = (t * self.ring + 0.10 * (a * 2.0).sin()).fract(); let rg = 1.0 - (rg * 2.0 - 1.0).abs(); d -= rr * (0.20 * (a * 2.0).cos() + 0.15 * (rg - 0.4) * ss(1.0, 0.75, t) + 0.10 * (noise(v(a * 5.0, t * 40.0, 2.0)) - 0.5)); } r.add(d * 0.72, HO); }
}
/// звено цепи
/// петля половины черепа, сдвиг и угол раскрытия
const SH: V3 = v(0.36, 0.0, -0.42); const ST: V3 = v(0.34, 0.0, 0.10); const SA: f32 = 0.46;
fn tunnel(w: V3, o: f32) -> f32 { ell(w, v(0., -0.34, -0.20), v(0.08 + 0.36 * o, 0.58 + 0.20 * o, 0.62)) }
#[derive(Clone, Copy)] struct Link { b: Bone, l: f32, r: f32, t: f32 }
impl Link { fn d(&self, p: V3) -> f32 { let q = self.b.l(p); let y = (q.y.abs() - self.l).max(0.0); let a = (q.x * q.x + y * y).sqrt() - self.r; (a * a + q.z * q.z).sqrt() - self.t } }
struct Links { v: Vec<Link>, ck: Vec<(V3, f32)>, c: V3, br: f32 }
impl Links {
    fn along(pts: &[V3], s: f32) -> Links { let step = 0.036 * s; let mut l = vec![]; let mut carry = 0.0f32; let mut k = 0; let mut side = v(0.3, 0.1, 1.0).norm(); for i in 1..pts.len() { let (a, b) = (pts[i - 1], pts[i]); let n = (b - a).len(); let u = (b - a) / n.max(1e-5); let mut t = carry; while t < n { let f = frame(a + u * t, u, side); side = f.z; let f = if k % 2 == 1 { Bone { o: f.o, x: f.z, y: f.y, z: -f.x } } else { f }; l.push(Link { b: f, l: 0.011 * s, r: 0.0115 * s, t: 0.0046 * s }); t += step; k += 1; } carry = t - n; }
        let mut c = vs(0.0); for q in &l { c += q.b.o; } let c = c / l.len().max(1) as f32; let br = l.iter().map(|q| (q.b.o - c).len()).fold(0.0f32, f32::max) + 0.03 * s; let ck = l.chunks(6).map(|a| { let mut c = vs(0.0); for q in a { c += q.b.o; } let c = c / a.len() as f32; (c, a.iter().map(|q| (q.b.o - c).len()).fold(0.0f32, f32::max) + 0.03 * s) }).collect(); Links { v: l, ck, c, br } }
    fn put(&self, p: V3, r: &mut D) { let b = (p - self.c).len() - self.br; if b > r.d { return; } if b > FAR { r.add(b, CH); return; } for (i, a) in self.v.chunks(6).enumerate() { let c = self.ck[i]; let b = (p - c.0).len() - c.1; if b > r.d { continue; } if b > 0.06 { r.add(b, CH); continue; } for l in a { let q = (p - l.b.o).len() - 0.034; if q > r.d { continue; } r.add(if q > 0.05 { q } else { l.d(p) }, CH); } } }
}
/// шерсть: выпуклость прядей; an — угол, y — вдоль роста, s — зерно
fn fur(an: f32, y: f32, s: f32) -> f32 { let a = noise(v(an * 3.2, y * 5.0 + s, s)); let b = noise(v(an * 9.0 + s, y * 9.0, s + 3.0)); let c = noise(v(an * 24.0, y * 16.0 + a * 2.0, s + 6.0)); let t = (-y * 6.5 + a * 1.6 + b * 0.5).rem_euclid(1.0); 0.020 * a + 0.016 * b + 0.007 * c + 0.016 * t * t }
const SCARS: [(f32, f32, f32, f32, f32); 11] = [(-0.17, 0.13, 0.04, -0.09, 0.008), (-0.13, 0.17, 0.09, -0.06, 0.007), (0.19, 0.06, 0.05, -0.20, 0.008), (0.15, 0.16, 0.12, 0.00, 0.005), (-0.16, -0.02, -0.06, -0.10, 0.006), (-0.17, -0.06, -0.07, -0.14, 0.006), (-0.17, -0.10, -0.08, -0.18, 0.006), (0.00, 0.19, 0.01, -0.36, 0.006), (0.04, -0.24, 0.12, -0.31, 0.006), (-0.10, -0.26, -0.02, -0.33, 0.006), (0.20, 0.13, 0.13, 0.18, 0.005)];
fn scar(c: V3) -> f32 { let mut s = 0.0f32; for &(ax, ay, bx, by, w) in &SCARS { let p = v(c.x + 0.006 * (c.y * 70.0).sin(), c.y, 0.0); let (a, b) = (v(ax, ay, 0.), v(bx, by, 0.)); let ba = b - a; let h = sat((p - a).dot(ba) / ba.dot(ba)); let d = (p - a - ba * h).len() / (w * (0.4 + 2.4 * h * (1.0 - h))); s = s.max(ss(2.2, 0.0, d)); } s }
struct Rog { ch: Bone, pe: Bone, nk: V3, hb: Bone, jo: f32, arm: [[Seg; 2]; 2], hands: Vec<Hand>, leg: [[V3; 4]; 2], horns: Vec<Horn>, links: Vec<Links>, beard: Vec<Chain>, rag: Vec<Strip>, cl: Bone, ph: f32, blow: f32, lag: f32, throat: f32, only_head: bool, split: f32 }
impl Rog {
    fn hq(&self, p: V3) -> V3 { self.hb.l(p) / HK }
    fn jq(&self, q: V3) -> V3 { (q - HINGE).rotx(-self.jo) + HINGE }
    /// координаты покоя: череп может раскрыться вдоль шва, половины уходят в стороны
    fn rest(&self, q: V3) -> V3 { if self.split <= 0.0 { return q; } let o = self.split; let r = (v(q.x.abs(), q.y, q.z) - SH - ST * o).roty(-SA * o) + SH; v(r.x * q.x.signum(), r.y, r.z) }
    fn head(&self, w: V3) -> D {
        let o = self.split; let b = (w - v(0., -0.35, 0.)).len() - 1.35 - 0.35 * o; if b > 0.7 { return D { d: b, m: BO }; } let mut r = D::new(); let q = self.rest(w); let mut s = skull(q); let j = self.jq(q); let mut md = mandible(j); let m = q.mx(); let mr = v(q.x * w.x.signum(), q.y, q.z); let mut cut = -9.0f32;
        if o > 0.0 { cut = 0.012 + 0.030 * noise(v(q.y * 7.0, 1.0, 3.0)) + 0.014 * noise(v(q.y * 23.0, 1.0, 3.0)) - mr.x; s = s.max(-(s + 0.085)).max(cut); md = md.max(cut); self.maw(w, mr, &mut r); }
        r.add(s, BO); r.add(md, BO);
        // клочья кожи на костях
        if s < 0.12 { let n = fbm(q * 2.6 + vs(4.0), 3) + 0.20 * ss(0.25, 0.60, q.y) + 0.14 * ss(0.0, -0.35, q.z) - 0.16 * bell(q.x, 0.0, 0.30) - 0.03; let tt = 0.022 + 0.012 * noise(v(q.x * 30.0, q.y * 8.0, q.z * 30.0)); r.add(smax(s - tt, (0.575 - n) * 0.35, 0.012).max(cut), LE); }
        if md < 0.12 { let n = fbm(j * 2.8 + vs(9.0), 3) + 0.16 * ss(-0.7, 0.0, j.y); r.add(smax(md - 0.024, (0.55 - n) * 0.35, 0.012).max(cut), LE); }
        if o < 0.2 { // зубы: клыки спереди, ряды по бокам
        r.add(jaw_teeth(q, 0.225, 0.095, -0.30, -1.10, -0.18, 0.00, 9.0, 0.17, -1.0, 0.040, 3), TE); r.add(jaw_teeth(j, 0.235, 0.085, -0.38, -1.08, -0.33, -0.16, 9.0, 0.15, 1.0, 0.036, 7), TE);
        for (x, y, l) in [(0.055f32, -1.27f32, 0.24f32), (0.10, -1.14, 0.36)] { r.add(cone3(m, v(x, y, 0.09), v(x * 1.15, y - 0.05, 0.09 - l), 0.038, 0.030, 0.003), TE); } for (x, y, l) in [(0.035f32, -1.25f32, 0.15f32), (0.095, -1.20, 0.30)] { r.add(cone3(j.mx(), v(x, y, -0.12), v(x * 1.3, y - 0.06, -0.12 + l), 0.034, 0.028, 0.003), TE); } }
        // глаза-угли, язык и глотка
        if mr.x > 0.0 || o <= 0.0 { let e = m - v(0.385, 0.025, 0.045); let e = e.rotz(-0.30); r.add(ell(e, vs(0.0), v(0.082, 0.056, 0.06)) + 0.010 * (noise(q * 30.0) - 0.5), EY); }
        if self.jo > 0.15 && o <= 0.0 { let t0 = v(0., -0.30, -0.42); let t2 = v(0., -1.02, -0.22 + 0.04 * (self.ph * TAU).sin()); let tn = bez(v(j.x * 0.75, j.y, j.z), t0, v(0., -0.72, -0.50), t2, 0.115, 0.040); let gr = 0.02 * ss(0.03, 0.0, j.x.abs()); r.add(tn + gr + 0.012 * (fbm(j * 12.0, 2) - 0.5), GU); let w = smax(ell(q, v(0., -0.25, -0.42), v(0.27, 0.42, 0.30)), -ell(q, v(0., -0.62, -0.30), v(0.22, 0.46, 0.26 + 0.1 * self.jo)), 0.04); r.add(w + 0.016 * (q.y * 40.0).sin(), GU); if self.throat > 0.0 { r.add(ell(q, v(0., -0.16, -0.40), v(0.17, 0.14, 0.17)) + 0.05 * (noise(q * 9.0) - 0.5), EM); } }
        // уши
        let e = m - v(0.50, 0.12, -0.34); let e = e.rotz(0.55).roty(0.35); let ear = ell(e, v(0.33, 0., 0.), v(0.36, 0.135, 0.050)); let ear = smax(ear, -ell(e, v(0.36, 0., 0.06), v(0.28, 0.085, 0.055)), 0.02); let ear = ear.max((noise(v(e.x * 9.0, e.y * 14.0, q.x.signum() * 4.0)) - 0.80 + 0.25 * ss(0.4, 0.7, e.x)) * 0.10); if mr.x > 0.0 || o <= 0.0 { r.add(ear * 0.8, LE); } r
    }
    /// нутро расколотого черепа: зубы по краям шва, мясо, жилы и тлеющая глотка. w — голова, r — половина в покое (x>0)
    fn maw(&self, w: V3, r: V3, out: &mut D) {
        let o = self.split; let g = ss(0.02, 0.35, o); let ze = |y: f32| 0.215 - 0.10 * sat((y - 0.05) * 1.6) - 0.05 * sat(-y - 0.55);
        for k in 0..3 { let kf = k as f32; let st = 0.118 + 0.012 * kf; let y0 = 0.46 - 0.05 * kf; let i0 = ((y0 - r.y) / st).round(); for j in -1..=1 { let i = (i0 + j as f32).max(0.0).min(13.0); let c = i as i32 + 20 * k + if w.x < 0.0 { 100 } else { 0 }; let u = h3(c, 5, 1); let t = h3(c, 5, 2) - 0.5; let y = y0 - i * st + t * 0.03; let l = (0.17 + 0.17 * u) * (1.0 - 0.20 * kf) * g; let b = v(0.030, y, ze(y) - 0.045 - 0.125 * kf); let mi = b + v(-0.55 * l, t * 0.10 * l, 0.30 * l); let e = b + v(-l, t * 0.35 * l - 0.10 * l, 0.36 * l); let th = 0.030 * (0.8 + 0.5 * u) * g.max(0.3); let d = smin(cone(r, b, mi, th * 1.25, th * 0.72), cone(r, mi, e, th * 0.72, 0.002), 0.01); out.add(d, TE); } }
        // десны по краю
        let zz = ze(r.y); let gm = v(r.x - 0.040, 0.0, r.z - zz + 0.120); let ga = (v(gm.x / 0.050, 0.0, gm.z / 0.100).len() - 1.0) * 0.050 + 0.010 * (r.y * 26.0).sin(); out.add(ga.max(r.y - 0.52).max(-1.25 - r.y) * 0.8, GU);
        // глотка
        let rx = 0.08 + 0.36 * o; let ry = 0.58 + 0.20 * o; let c = v(0., -0.34, -0.30); let bo = ell(w, c + v(0., 0., -0.24), v(0.18 + 0.42 * o, 0.66 + 0.30 * o, 0.36)); let ho = tunnel(w, o); let mut wl = smax(bo, -ho, 0.06); if wl < 0.08 { wl += 0.030 * (fbm(w * 7.0, 3) - 0.5) + 0.014 * veins(w, 4.0); } out.add(wl * 0.8, GU);
        if o > 0.12 { for i in 0..4 { let s = 1.0 - 0.17 * i as f32; out.add(ring_teeth(w, c + v(0., 0., 0.12 - 0.13 * i as f32), rx * s * 1.04, ry * s * 1.02, 27 - 4 * i, (0.16 + 0.16 * o) * g * s, 0.05, 0.0175 * s, 70 + i), TE); } out.add(ell(w, c + v(0., 0., -0.46), v(rx * 0.42, ry * 0.46, 0.08)) + 0.08 * (noise(w * 8.0) - 0.5), EM);
            // жилы между половинами
            for i in 0..8 { let (a, b, t) = (h3(i, 91, 1), h3(i, 92, 2), h3(i, 93, 3)); let y = 0.36 - 0.205 * i as f32; let f = |sg: f32, y: f32| { let z = ze(y) - 0.10 - 0.10 * t; let p = (v(0.05, y, z) - SH).roty(SA * o) + SH + ST * o; v(p.x * sg, p.y, p.z) }; let (p, q) = (f(-1.0, y + 0.12 * (a - 0.5)), f(1.0, y + 0.12 * (b - 0.5))); let mi = p.lerp(q, 0.3 + 0.4 * a) + v(0., -0.05 - 0.10 * b, 0.02); if o > 0.55 + 0.6 * t { let hang = p.lerp(q, 0.18) + v(0., -0.16 - 0.1 * a, 0.0); out.add(cone(w, p, hang, 0.028, 0.006), GU); continue; } let th = 0.017 * (1.15 - 0.7 * o); out.add(smin(cone3(w, p, mi, th * 2.2, th * 0.8, th * 0.7), cone3(w, mi, q, th * 0.7, th * 0.8, th * 2.2), 0.01), GU); } }
    }
    fn torso(&self, p: V3) -> f32 {
        let c = self.ch.l(p); let e = self.pe.l(p); let m = c.mx(); let mut d = ell(c, v(0., 0.0, -0.01), v(0.200, 0.250, 0.140)); let an = m.x.atan2(c.z); let mk = ss(0.02, -0.05, c.y) * ss(-0.25, -0.19, c.y) * ss(0.05, 0.10, m.x); let rs = 0.5 + 0.5 * ((c.y + 0.07 * an) * TAU / 0.056).sin(); d -= 0.010 * rs * rs * mk;
        d = smin(d, ell(m, v(0.090, 0.060, 0.090), v(0.100, 0.075, 0.052)), 0.035); d = smin(d, ell(m, v(0.245, 0.150, -0.005), v(0.090, 0.100, 0.088)), 0.05); d = smin(d, cone(m, v(0.02, 0.185, 0.075), v(0.235, 0.205, 0.015), 0.016, 0.016), 0.02); d = smin(d, cone(m, v(0.03, 0.31, -0.03), v(0.22, 0.19, -0.03), 0.060, 0.050), 0.08);
        let t = e.y; let bl = { let w0 = self.ch.w(v(0., -0.15, -0.01)); cone3(p, w0, self.pe.w(v(0., 0.02, 0.0)), 0.145, 0.108, 0.130) }; let ab = (0.5 + 0.5 * ((t - 0.02) * TAU / 0.082).cos()) * ss(0.075, 0.03, e.x.abs()) * ss(0.02, 0.06, e.z) * ss(0.06, 0.12, t); let bl = bl - 0.008 * ab + 0.010 * ss(0.010, 0.0, e.x.abs()) * ss(0.02, 0.06, e.z); d = smin(d, bl, 0.05);
        // шея с жилами
        let sk = self.hb.w(v(0., -0.05, -0.62) * HK); let mut n = cone3(p, self.nk - self.ch.y * 0.04, sk, 0.088, 0.066, 0.062); for s in SG { n = smin(n, cone3(p, self.ch.w(v(s * 0.035, 0.20, 0.07)), self.hb.w(v(s * 0.30, -0.05, -0.50) * HK), 0.020, 0.016, 0.018), 0.02); } d = smin(d, n, 0.04);
        if d < 0.03 { if c.z > 0.0 { let s = scar(c); d += 0.007 * ss(0.45, 0.85, s) - 0.0045 * bell(s, 0.30, 0.28); } d -= 0.0035 * veins(c, 9.0); d += 0.005 * (fbm(c * 14.0, 2) - 0.5); } d * 0.85
    }
    fn legs(&self, p: V3, r: &mut D) {
        let e = self.pe.l(p); let hip = ell(e, v(0., -0.05, -0.01), v(0.165, 0.125, 0.125)); let mut fd = hip; let mut key = (e.x.atan2(e.z), e.y, 1.0f32); let mut hem = 9.0f32;
        for i in 0..2 { let [h, k, a, f] = self.leg[i]; let b1 = limb(h, k, v(0., 0., 1.)); let q = b1.l(p); let l1 = (k - h).len(); let d1 = cone3(p, h, k, 0.108, 0.098, 0.062); let b2 = limb(k, a, v(0., 0., 1.)); let q2 = b2.l(p); let l2 = (a - k).len(); let d2 = cone3(p, k, a, 0.064, 0.060, 0.040); let ds = smin(d1, d2, 0.05); if ds < fd { let ax = if d1 < d2 { h.lerp(k, sat(-q.y / l1)) } else { k.lerp(a, sat(-q2.y / l2)) }; let o = p - ax; key = (o.x.atan2(o.z + 0.02), (p.y - k.y) * 1.0, 3.0 + i as f32); } fd = smin(fd, ds, 0.05); let _ = l2; hem = hem.min(d2);
            // плюсна, бабка, копыто
            let bd = (p - a.lerp(f, 0.5)).len() - 0.30; if bd > r.d { continue; } if bd > FAR { r.add(bd, SK); continue; } let mut c = cone3(p, a, f, 0.044, 0.030, 0.038); c = smin(c, sph(p, a - v(0., 0., 0.018), 0.040), 0.03); r.adds(c * 0.95, SK, 0.02); let u = p - f; let up = (a - f).norm(); let tl = v(0.0, 0.0, 1.0); let hz = up.z; let hf = Bone { o: f, x: v(1., 0., 0.), y: v(0., 1., 0.), z: tl }.child(vs(0.0), 0.9 * (-0.36 - hz).max(-0.2).min(0.9) * -1.0 * if f.y > 0.095 { 1.0 } else { 0.0 }, 0.0, 0.0); let w = hf.l(p); let _ = u;
            let wm = v((w.x).abs(), w.y, w.z); let mut o = ell(wm, v(0.030, -0.060, 0.050), v(0.036, 0.070, 0.088)); o = smax(o, -(w.y + 0.078), 0.004); o = smax(o, w.y - 0.012 + 0.45 * (w.z - 0.02), 0.01); o = smax(o, -(wm.x - 0.004 - 0.10 * (w.z - 0.05).max(0.0)), 0.004); r.add(o - 0.0012 * (w.y * 330.0).sin(), HO);
            // чёлка над копытом
            let an = w.x.atan2(w.z); let tuft = cone(w, v(0., 0.050, -0.005), v(0., -0.030, 0.010), 0.036, 0.060); let tuft = if tuft < 0.08 { tuft - fur(an, w.y, 9.0 + i as f32) * 0.9 + 0.012 } else { tuft - 0.025 }; let tuft = tuft.max(-(w.y + 0.030 + 0.030 * noise(v(an * 6.0, 1.0, i as f32)))); r.add(tuft * 0.6, FU); }
        if fd < 0.10 { let f = fur(key.0, key.1, key.2); fd -= f * 1.15; }
        // рваный нижний край шерсти у скакательного сустава
        if fd < 0.16 { for i in 0..2 { let [_, k, a, _] = self.leg[i]; let b2 = limb(k, a, v(0., 0., 1.)); let q = b2.l(p); let l = (a - k).len(); let ax = k.lerp(a, sat(-q.y / l)); let an = (p.x - ax.x).atan2(p.z - ax.z + 0.02); let sk = cone(q, v(0., -l * 0.45, 0.), v(0., -l - 0.05, 0.0), 0.046, 0.072); if sk > 0.10 { fd = smin(fd, sk - 0.03, 0.02); continue; } let sk = sk - fur(an, p.y - k.y, 5.0 + i as f32) * 1.2 + 0.010; let sk = sk.max(-(q.y + l - 0.05 + 0.085 * noise(v(an * 5.0, 2.0, i as f32)))); fd = smin(fd, sk, 0.02); } }
        r.adds(fd * 0.62, FU, 0.02);
    }
    fn cloak(&self, p: V3) -> f32 {
        let q = self.cl.l(p); let y = q.y; if y > 0.12 { return 0.1 + (y - 0.12); } let len = 1.62; let k = sat(-y / len); let x = q.x - self.lag * k * k * 0.16; let z = q.z + self.blow * k * k; let (rx, rz) = (0.350 + 0.30 * k.powf(0.8), 0.175 + 0.17 * k); let l = v(x / rx, 0., z / rz).len(); let d0 = ((l - 1.0) * rz.min(rx)).abs().max(z + 0.0) - 0.075; if d0 > 0.05 { return d0 * 0.8; } let an = x.atan2(-z); // 0 — спина
        let fo = (an * 8.0 + 1.6 * noise(v(an * 1.5, y * 0.7, 3.0)) + self.ph * TAU * 0.0).sin() * 0.030 * k.powf(0.7) + (an * 19.0 + 2.0 * noise(v(an, y * 1.5, 7.0))).sin() * 0.010 * k + 0.018 * k * (self.ph * TAU + an * 2.0 + k * 3.0).sin(); let mut d = ((l - 1.0) * rz.min(rx) - fo).abs() - 0.005;
        // разрез спереди, подол в клочьях, прорехи
        d = d.max((z + 0.035 + 0.045 * noise(v(y * 6.0, x.signum() * 3.0, 2.0)) * (0.3 + k) + 0.014 * noise(v(y * 26.0, x.signum() * 5.0, 2.0)) * k) * 0.8); let hem = -len + 0.46 * ss(0.40, 0.80, noise(v(an * 4.0, 5.0, 1.0))) + 0.16 * noise(v(an * 17.0, 2.0, 4.0)); d = d.max(hem - y); let sl = noise(v(an * 11.0, 1.3, 11.0)); d = d.max((sl - 0.95 + 0.36 * k * k) * 0.10); let ho = noise(v(an * 7.0, y * 9.0, 17.0)); d = d.max((ho - 0.90 + 0.03 * k) * 0.10); d = d.max(y - 0.10); d * 0.55
    }
}
impl Figure for Rog {
    fn map(&self, p: V3) -> D {
        let q = self.hq(p); let mut r = self.head(q); r.d *= HK * 0.85;
        for h in &self.horns { h.put(p, &mut r); }
        let bd = (p - self.ch.w(v(0., -0.06, 0.))).len() - 0.50; if bd < r.d { if bd > FAR { r.add(bd, SK); } else { let mut t = self.torso(p); if self.split > 0.0 { t = t.max(-tunnel(q, self.split) * HK * 0.7); } r.add(t, SK);
            // меховой ворот
            let c = self.ch.l(p); let an = c.x.atan2(c.z); let u = v(c.x, c.y - 0.215 + 0.10 * ss(-0.05, 0.12, c.z), c.z + 0.035); let co = ell(u, vs(0.0), v(0.315, 0.100, 0.185)); if co < 0.12 { let hole = ell(c, v(0., 0.22, 0.14), v(0.120, 0.18, 0.12)); let f = fur(an * 1.6, c.y * 1.2 - 0.9 * (c.x.abs()), 21.0); let co = smax(co, -hole, 0.05) - f * 1.7 + 0.02; r.add(co * 0.55, FU); } else { r.add(co - 0.05, FU); } } }
        if self.only_head { for h in &self.beard { h.hair(p, &mut r); } return r; }
        for i in 0..2 { let mid = self.arm[i][1].b.o; let bd = (p - mid).len() - 0.46; if bd > r.d { continue; } if bd > FAR { r.add(bd, SK); continue; } let a = self.arm[i][0].d(p); let f = self.arm[i][1].d(p); let q = self.arm[i][1].b.l(p); let mut d = smin(a, f, 0.03); let u = self.arm[i][0].b.l(p); d = smin(d, ell(u, v(0., -0.15, 0.030), v(0.040, 0.10, 0.035)), 0.03); r.adds(d, SK, 0.04);
            let l = self.arm[i][1].l; let an = q.x.atan2(q.z); let ff = cone3(q, v(0., -0.05, -0.012), v(0., -l * 0.78, -0.006), 0.036, 0.050, 0.030) ; let ff = if ff < 0.06 { ff - fur(an, q.y, 30.0 + i as f32) * 0.8 + 0.010 } else { ff - 0.03 }; let ff = ff.max(-(q.y + l * 0.80 - 0.05 * noise(v(an * 6.0, 1., 1.)))); r.add(ff.max(if q.z > 0.0 { -9.0 } else { -9.0 }) * 0.6, FU);
            let cu = v((q.x * q.x + q.z * q.z).sqrt() - 0.040, q.y + l - 0.025, 0.0); r.add((cu.x.abs() - 0.0055).max(cu.y.abs() - 0.021) - 0.0015, CH); }
        for h in &self.hands { h.put(p, &mut r, 0.012); }
        let bd = (p - v(self.pe.o.x, 0.60, self.pe.o.z)).len() - 0.78; if bd < r.d { if bd > FAR { r.add(bd, FU); } else { self.legs(p, &mut r); } }
        let c = self.cl.l(p); let bd = bx(c, v(0., -0.78, 0.), v(0.76, 0.90, 0.52), 0.05); if bd < r.d { r.add(if bd > FAR { bd } else { self.cloak(p) }, CK); }
        for s in &self.rag { s.put(p, &mut r); } for l in &self.links { l.put(p, &mut r); } for h in &self.beard { h.hair(p, &mut r); }
        let e = self.pe.l(p); let l = v(e.x / 0.172, 0., e.z / 0.135).len(); let be = ((l - 1.0) * 0.135).abs() - 0.010; r.add(be.max((e.y - 0.035).abs() - 0.024) * 0.7, LE); r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let q = self.hq(p); let _ = n; match m {
            BO => { let q = self.rest(q); let sk0 = skull(q); let j = self.jq(q); let deep = if self.split > 0.0 && sk0 < -0.020 && mandible(j) > 0.01 { ss(-0.015, -0.05, sk0) } else { 0.0 }; let q = if mandible(j) < skull(q) { j } else { q }; let a = fbm(q * 4.0, 4); let b = fbm(q * 13.0 + vs(6.0), 3); let mut c = rgb(0xcfc09c) * (0.62 + 0.55 * a); c = c.lerp(rgb(0x5a4128), 0.62 * ss(0.48, 0.74, b)); let e = q.mx() - v(0.40, 0.03, 0.12); let es = e.len(); c = c.lerp(rgb(0x140b07), 0.92 * ss(0.30, 0.18, es)); c = c.lerp(rgb(0x5a1d08), 0.6 * ss(0.185, 0.12, es)); c = c.lerp(rgb(0x120c08), 0.85 * ss(0.12, 0.02, ell(q, v(0., -0.90, 0.24), v(0.085, 0.28, 0.17)))); c = c.lerp(rgb(0x1c120b), 0.85 * veins(q + v(5.3, 1.1, 7.7), 3.0) + 0.4 * veins(q, 8.0)); c = c.lerp(rgb(0x2a1a10), 0.7 * ss(-0.02, -0.22, q.z)); c = c * (0.90 + 0.2 * noise(q * 60.0)); c = c.lerp(rgb(0x3a1110) * (0.5 + 0.8 * a), deep); Surf::new(c).spec(0.22 + 0.5 * deep, 16.0).sss(0.08) }
            EY | EM => { let g = noise(q * 13.0); let c = rgb(0xff5a08).lerp(rgb(0xffc040), ss(0.40, 0.75, g)); let e = (self.rest(q).mx() - v(0.385, 0.025, 0.045)).rotz(-0.30); let c = c.lerp(rgb(0x7a1002), ss(0.45, 1.0, v(e.x / 0.082, e.y / 0.056, 0.0).len() + 0.4 * (g - 0.5))); let c = if m == EM { rgb(0xc02a02).lerp(rgb(0xffa020), ss(0.45, 0.80, fbm(q * 9.0, 3))) * (0.35 + 0.9 * g) } else { c }; Surf::new(c).emis(1.0) }
            TE => Surf::new(rgb(0xb2a37c).lerp(rgb(0x3a2412), 0.85 * ss(0.38, 0.72, fbm(q * 9.0, 3))) * (0.75 + 0.3 * noise(v(q.x * 40.0, q.y * 40.0, q.z * 8.0))) * if self.split > 0.0 { 0.10 + 0.90 * ss(-0.48, 0.02, q.z) } else { 1.0 }).spec(0.6, 36.0), GU => { let g = fbm(q * 9.0, 3); let em = if self.split > 0.0 { ss(0.50, 0.10, { let u = q - v(0., -0.34, -0.72); v(u.x, u.y * 0.55, u.z).len() }) } else { 0.0 }; Surf::new((rgb(0x2c0d0c).lerp(rgb(0x4a1812), ss(0.5, 0.75, g)) * (0.5 + 0.8 * g)).lerp(rgb(0xb83c08) * (0.4 + 0.9 * g), em)).spec(1.0, 30.0) }
            LE => { let g = fbm(q * 7.0, 3); let h = noise(v(q.x * 40.0, q.y * 9.0, q.z * 40.0)); Surf::new(rgb(0x3d2f26) * (0.45 + 0.7 * g + 0.5 * (h - 0.5))).spec(0.25, 14.0) }
            HO | CL => { let g = fbm(p * 30.0, 3); let h = noise(v(q.x * 9.0, q.y * 9.0, q.z * 9.0)); let tip = ss(1.6, 2.7, q.y); Surf::new(rgb(0x4a4034).lerp(rgb(0x14100d), ss(0.35, 0.70, g) * 0.8 + 0.4 * tip) * (0.6 + 0.7 * h)).spec(0.42, 22.0) }
            FU => { let s = noise(v(p.x * 150.0, p.y * 26.0, p.z * 150.0)); let g = fbm(p * 9.0, 2); let dk = if self.only_head && self.ch.l(p).y < 0.32 { 0.30 } else { 1.0 }; Surf::new(rgb(0x2b221c) * (0.30 + 1.15 * s) * (0.55 + 0.8 * g) * dk).spec(0.18 * (0.3 + s) * dk, 12.0) }
            CK => { let c = self.cl.l(p); let g = fbm(c * 7.0, 4); let f = noise(v(c.x * 240.0, c.y * 240.0, c.z * 240.0)); let k = sat(-c.y / 1.62); let mut a = rgb(0x3d1311) * (0.45 + 0.8 * g) * (0.8 + 0.35 * f); a = a.lerp(rgb(0x1a1210), sat(0.75 * ss(0.42, 0.68, fbm(c * 3.0 + vs(8.0), 3)) + 0.55 * ss(0.5, 1.0, k))); a = a.lerp(rgb(0x4f4436), 0.45 * ss(0.80, 1.0, k + 0.12 * (g - 0.5)) * g); Surf::new(a).spec(0.05, 7.0) }
            RG => { let g = fbm(p * 16.0, 3); let f = noise(p * 260.0); Surf::new(rgb(0x5a4a38).lerp(rgb(0x24100c), ss(0.40, 0.68, g)) * (0.65 + 0.5 * f)).spec(0.05, 7.0) }
            CH => { let g = fbm(p * 60.0, 3); Surf::new(rgb(0x4d4a46).lerp(rgb(0x3a2014), ss(0.40, 0.66, g)) * (0.50 + 0.6 * g)).spec(0.35 * ss(0.62, 0.35, g) + 0.08, 22.0) }
            _ => { let c = self.ch.l(p); let near = (p - self.ch.o).len() < 0.42 && self.hands.iter().all(|h| (p - h.bc).len() > h.br) && self.arm.iter().all(|a| a[0].raw(p).0 > 0.012); let mut lq = c; let mut hd = 0.0f32; if !near { let mut b = 0.05f32; for i in 0..2 { for k in 0..2 { let (d, q, _) = self.arm[i][k].raw(p); if d < b { b = d; lq = q + vs(i as f32 * 2.0 + k as f32); if k == 1 { hd = 0.7 * ss(0.3, 1.0, sat(-q.y / self.arm[i][1].l)); } } } } for h in &self.hands { hd = hd.max(ss(0.03, -0.02, (p - h.bc).len() - h.br)); } if p.y < 0.6 { hd = 0.8; } }
                let mut a = skin(lq, rgb(0x75675a), rgb(0x261e19), rgb(0x382f36), 1.0); a = a.lerp(rgb(0x231a17), sat(0.55 * ss(0.45, 0.70, fbm(lq * 5.0 + vs(3.0), 3)) + 0.85 * hd)); if near && c.z > 0.0 { let s = scar(c); a = a.lerp(rgb(0x9c7a6c), 0.55 * bell(s, 0.35, 0.3)); a = a.lerp(rgb(0x3f0c0a), 0.92 * ss(0.45, 0.8, s)); } if self.only_head { a = a * 0.22; } Surf::new(a).spec(if self.only_head { 0.08 } else { 0.30 }, 18.0).sss(0.22 * (1.0 - hd)) }
        }
    }
}
/// режимы: 0 ход, 1 бросок, 2 у стекла, 3 скример, 4 портрет
fn rog(f: f32, mode: u8) -> Rog {
    let s = (f * TAU).sin(); let c = (f * TAU).cos(); let c2 = (f * TAU * 2.0).cos(); let j4 = [0.0f32, 1.0, -0.6, 0.4][(f * 4.0 + 0.5) as usize % 4]; let run = mode == 1;
    let (mut po, mut lean, mut yaw, mut jo) = (v(-0.030 * s, 1.110 + 0.014 * c2, 0.0), 0.10f32, 0.10 * c, 0.10 + 0.05 * c2); let mut hp = v(0.10 + 0.03 * c2, -0.06 * c, -0.04 * s); let mut ho = v(0.0, 0.135, 0.175);
    if run { po = v(-0.03 * s, 1.03 + 0.045 * c2, -0.10); lean = 0.62; yaw = 0.16 * c; jo = 0.30 + 0.12 * (f * TAU * 2.0).sin(); hp = v(0.40 + 0.06 * c2, 0.07 * s, 0.09 * s); ho = v(0.0, 0.165, 0.245); }
    if mode == 2 { po = v(0.006 * j4, 1.02, -0.28); lean = 0.52; yaw = 0.05; jo = 0.12 + 0.10 * j4.max(0.0); hp = v(0.12 + 0.05 * j4, 0.05 * j4, 0.12 + 0.10 * j4); ho = v(0.0, 0.10, 0.215); }
    let mut t3 = 0.0; let mut split = if run { 0.44 + 0.10 * (f * TAU * 2.0).sin() } else if mode == 2 { [0.0, 0.16, 0.03, 0.34][(f * 4.0 + 0.5) as usize % 4] } else { 0.0 }; if mode == 3 { t3 = f * 4.0 / 3.0; let i = (f * 4.0 + 0.5) as usize % 4; split = [0.03, 0.23, 0.47, 0.72][i]; jo = [0.08, 0.16, 0.22, 0.26][i]; hp = v(-0.06 - 0.05 * t3, [0.10, -0.03, 0.02, 0.0][i], [0.14, -0.07, 0.04, 0.0][i]); ho = v(0., 0.22, 0.20); } if mode == 4 { hp = v(0.02, 0.14, 0.05); }
    let pe = Bone { o: po, ..Default::default() }.child(vs(0.0), lean * 0.45, -yaw * 0.8, 0.02 * s); let ch = pe.child(v(0.0, 0.40, 0.0), lean * 0.55, yaw * 1.6, -0.03 * s); let nk = ch.w(v(0., 0.235, -0.01)); let hb = Bone { o: ch.o + ch.y * 0.235 + v(ch.y.x * 0.2, ho.y, ho.z), ..Default::default() }.child(vs(0.0), hp.x, hp.y, hp.z);
    let mut horns = vec![]; for sg in SG { horns.push(Horn::new(&[v(0.23, 0.42, -0.10), v(0.36, 0.92, -0.20), v(0.66, 1.30, -0.34), v(1.10, 1.46, -0.44), v(1.56, 1.50, -0.42), v(1.92, 1.66, -0.28), v(2.10, 1.96, -0.08), v(2.04, 2.30, 0.08), v(1.84, 2.52, 0.14)], &[0.285, 0.275, 0.245, 0.215, 0.18, 0.145, 0.105, 0.060, 0.010], &hb, sg, 7.5, 24.0, split));
        horns.push(Horn::new(&[v(0.40, 0.26, -0.34), v(0.74, 0.34, -0.56), v(1.06, 0.12, -0.62), v(1.18, -0.28, -0.44), v(1.06, -0.62, -0.10), v(0.84, -0.72, 0.22), v(0.72, -0.56, 0.44)], &[0.175, 0.165, 0.145, 0.120, 0.090, 0.055, 0.010], &hb, sg, 4.0, 17.0, split)); }
    // руки
    let mut arm = vec![]; let mut hands = vec![]; let mut links = vec![]; for i in 0..2 { let sg = SG[i]; let sh = ch.w(v(sg * 0.262, 0.150, -0.005)); let (l1, l2) = (0.37, 0.35); let sw = -sg * c; // противоход ногам
        let (mut t, mut pole) = (v(sg * (0.440 + 0.015 * c2) + po.x, 0.975, 0.12 + 0.17 * sw), v(sg * 0.75, 0.0, -1.0)); let mut dir = v(-sg * 0.06, -1.0, 0.22 + 0.2 * sw); let mut pn = v(-sg * 0.75, 0.1, 0.45); let mut cu = [0.40, 0.42, 0.34, 0.40, 0.52]; let mut hand = None;
        let g = HandCfg { len: 0.150, palm: 0.105, r: 0.0150, claw: 0.075, spread: 0.85, m: SK, mc: CL, side: sg, ..Default::default() };
        if run { let a = (f * TAU + if i == 0 { 0.0 } else { PI }).sin(); t = v(sg * (0.62 - 0.08 * a), 1.32 + 0.16 * a, 0.42 + 0.16 * a); pole = v(sg * 1.0, 0.15, -0.8); dir = v(-sg * 0.10, 0.62, 0.62); pn = v(-sg * 0.45, -0.35, 0.8); let k = 0.62 - 0.2 * a; cu = [k; 5]; }
        if mode == 2 { let j = j4 * if i == 0 { 1.0 } else { -0.6 }; let up = i == 1; t = v(sg * if up { 0.33 } else { 0.27 }, if up { 1.56 } else { 1.17 } + 0.03 * j, 0.10); pole = v(sg * 1.0, -0.8, -0.3); hand = Some(Hand::plane(t, v(-sg * 0.25 + 0.08 * j, 1.0, 0.0), v(0., 0., -1.), v(0., 0., 0.17), &HandCfg { lift: 0.034, spread: 0.95, ..g })); }
        let (e, w) = ik(sh, t, l1, l2, pole); let fw = v(0., 0.1, 1.); let up = Seg::new(sh, e, fw, [0.070, 0.066, 0.046], 1.0 + i as f32); let lo = Seg::new(e, w, fw, [0.052, 0.050, 0.030], 3.0 + i as f32); arm.push([up, lo]); hands.push(hand.unwrap_or_else(|| Hand::free(w, dir, pn, cu, &g)));
        // обрывок цепи на запястье
        let u = (e - w).norm(); let a0 = w + u * 0.025 + v(sg * 0.045, 0., 0.); let ln = if i == 0 { 0.52 } else { 0.34 }; let sx = 0.05 * (f * TAU - 0.9).sin(); let pts: Vec<V3> = (0..7).map(|k| { let h = k as f32 / 6.0; let q = a0 + v(sg * 0.02 * h + sx * h * h * if run { 2.4 } else { 1.0 }, -ln * h, -0.03 * h - if run { 0.30 * h * h } else { 0.05 * h * h * sw }); v(q.x, q.y.max(0.02), q.z) }).collect(); links.push(Links::along(&pts, 1.35)); }
    // цепь через грудь и пояс
    { let a = ch.w(v(-0.235, 0.215, 0.085)); let b = ch.w(v(0.235, 0.215, 0.085)); for k in 0..2 { let dp = 0.17 + 0.13 * k as f32; let pts: Vec<V3> = (0..13).map(|i| { let h = i as f32 / 12.0; let u = 4.0 * h * (1.0 - h); let o = ch.l(a.lerp(b, h)); let y = o.y - dp * u.powf(0.9) + 0.012 * s * u; let x = o.x; let yy = y / 0.250; let xx = x / 0.200; let z = 0.150 * (1.0 - (yy * yy + xx * xx) * 0.75).max(0.12).sqrt() + 0.012 + 0.016 * bell(x.abs(), 0.09, 0.09) * bell(y, 0.06, 0.12); ch.w(v(x, y, z)) }).collect(); links.push(Links::along(&pts, 1.55)); }
      let pts: Vec<V3> = (0..13).map(|i| { let a = (i as f32 / 12.0 - 0.5) * 2.7; pe.w(v(0.190 * a.sin(), 0.015 - 0.055 * a.cos().max(0.0).powi(2), 0.158 * a.cos())) }).collect(); links.push(Links::along(&pts, 1.45)); }
    // ноги: бедро, голень, плюсна, копыто
    let mut leg = [[vs(0.0); 4]; 2]; for i in 0..2 { let sg = SG[i]; let q = (f + 0.5 * i as f32).rem_euclid(1.0); let (st, sl, up) = if run { (0.50, 0.40, 0.24) } else { (0.62, 0.23, 0.11) }; let (z, l) = if mode >= 2 { (if i == 0 { 0.06 } else { -0.10 }, 0.0) } else if q < st { (mix(sl, -sl, q / st), 0.0) } else { let t = (q - st) / (1.0 - st); (mix(-sl, sl, ss(0.0, 1.0, t)), (t * PI).sin()) }; let push = if q < st && mode < 2 { ss(0.45, 1.0, q / st) } else { 0.0 };
        let h = pe.w(v(sg * 0.105, -0.05, 0.)); let ft = v(sg * (0.120 - 0.02 * l) + po.x * 0.3, 0.080 + up * l + 0.05 * push * push, po.z * 0.6 + z); let d = v(0.0, 1.0, -0.42 - 0.75 * l - 0.35 * push).norm(); let a = ft + d * 0.31; let (k, a2) = ik(h, a, 0.49, 0.45, v(sg * 0.22, 0.0, 1.0)); let ft = ft + (a2 - a); leg[i] = [h, k, a2, ft]; }
    // борода и пряди гривы
    let mut beard = vec![]; { let j = |q: V3| hb.w(((q - HINGE).rotx(jo) + HINGE) * HK); for i in 0..14 { let r1 = h3(i, 61, 1); let r2 = h3(i, 62, 2) - 0.5; let r3 = h3(i, 63, 3); let y = -0.55 - 0.65 * r1; let b = j(v(r2 * 0.30 * (1.3 + y), y, -0.28 - 0.18 * (1.0 + y / 1.2) - 0.05)); let l = 0.13 + 0.13 * r3; let sx = 0.03 * (f * TAU - 0.8).sin(); beard.push(Chain::new(vec![b, b + v(r2 * 0.02, -l * 0.45, 0.012), b + v(r2 * 0.05 + sx, -l, 0.02 - if run { 0.05 } else { 0.0 })], vec![0.011, 0.009, 0.0012], 0.01, 1.0, FU)); }
      for i in 0..26 { let a = (i as f32 - 12.5) * 0.155; let r1 = h3(i, 71, 1); let r2 = h3(i, 72, 2) - 0.5; let b = ch.w(v(0.225 * a.sin(), 0.195 + 0.02 * r1 - 0.05 * a.cos(), 0.135 * a.cos() - 0.01)); let o = ch.wd(v(a.sin(), 0., a.cos())); let l = (0.10 + 0.13 * r1) * mix(0.45, 1.0, ss(0.5, 1.2, a.abs())); beard.push(Chain::new(vec![b, b + o * 0.022 + v(r2 * 0.02, -l * 0.5, 0.), b + o * 0.014 + v(r2 * 0.05 + 0.012 * s, -l, 0.)], vec![0.017, 0.014, 0.0015], 0.01, 1.0, FU)); } }
    if mode == 3 { links.clear(); beard.truncate(14); }
    let mut rag = vec![]; for i in 0..5 { let a = (i as f32 - 2.0) * 0.36; let r1 = h3(i, 81, 1); let o = pe.w(v(0.190 * a.sin(), 0.02, 0.175 * a.cos())); let n = pe.wd(v(a.sin(), 0., a.cos())); let kick = if run { 0.35 } else { 0.10 }; let b = frame(o, v(0.03 * s, 1.0, -kick - 0.12 * a.cos()), v(n.x * 0.6, 0., n.z.abs() + 0.2)); rag.push(Strip { b, l: 0.52 + 0.22 * r1 - 0.28 * a.abs(), w: 0.115 + 0.03 * r1, th: 0.007, seed: 3.0 + i as f32 * 1.7, ph: f * TAU, amp: 0.035, m: RG }); }
    let cl = Bone { o: ch.w(v(0., 0.17, -0.02)), ..Default::default() }.child(vs(0.0), if run { 0.30 } else if mode == 2 { 0.12 } else { 0.03 }, yaw * 0.4, 0.0);
    Rog { ch, pe, nk, hb, jo, arm: [arm[0], arm[1]], hands, leg, horns, links, beard, rag, cl, ph: f, blow: if run { 0.42 } else { 0.10 + 0.03 * c2 }, lag: (f * TAU - 1.0).sin(), only_head: mode == 3, split, throat: if mode == 3 { t3 } else if run { 1.0 } else { 0.0 } }
}
fn main() {
    let walk = Cam::walk(1.9, 2.7, false);
    run("rogatyi", vec![
        Clip { name: "walk", n: 12, cam: walk, make: Box::new(|f| Box::new(rog(f, 0))) }, Clip { name: "rage", n: 8, cam: walk, make: Box::new(|f| Box::new(rog(f, 1))) }, Clip { name: "glass", n: 4, cam: walk, make: Box::new(|f| Box::new(rog(f, 2))) },
        Clip { name: "scare", n: 4, cam: Cam::close(vs(0.0), 1.0, 1.7, 480, 480), make: Box::new(|f| { let t = f * 4.0 / 3.0; let g = rog(f, 3); let c = g.hb.w(v(0., -0.33, 0.0) * HK); let k = 2.45 - 0.12 * t; Box::new(Shift { f: Box::new(Big { f: Box::new(g), c, k }), o: c }) }) },
        Clip { name: "face", n: 1, cam: Cam::close(v(0.0, 1.95, 0.15), 0.62, 3.0, 96, 112), make: Box::new(|_| Box::new(rog(0.0, 4))) },
    ]);
}
