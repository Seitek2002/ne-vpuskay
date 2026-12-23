//! Трассировщик для кабины: металл с шлифовкой (анизотропный GGX), выборка ламп с весами MIS, до 4 отскоков.
//! Формат выхода тот же, что у `world.rs` (Layers::save), поэтому игра читает кабину как коридоры.
//! Рендер идёт полосами: каждая команда работает ~85 с, сохраняет сделанное и выходит; повторять, пока не напишет «ГОТОВО».
use art::{figure::threads, img::*, math::*, world::{Layers, Light, Mat, View, World, EYE_H, FOC}};
use std::sync::{atomic::{AtomicUsize, Ordering::*}, Mutex};
const PI: f32 = std::f32::consts::PI;
/// Материал: рассеяние + зеркальная часть f0 с шероховатостью ax (вдоль t) и ay (поперёк)
#[derive(Clone, Copy)]
pub struct Mt { pub dif: V3, pub f0: V3, pub ax: f32, pub ay: f32, pub t: V3, pub n: V3, pub emis: V3, pub layer: usize, /// свечение уже учтено прямоугольной лампой
    pub lamp: bool }
impl Mt { pub fn new(dif: V3, n: V3) -> Mt { Mt { dif, f0: vs(0.0), ax: 0.5, ay: 0.5, t: v(1., 0., 0.), n, emis: vs(0.0), layer: 0, lamp: false } }
    pub fn sp(mut self, f0: V3, ax: f32, ay: f32) -> Mt { self.f0 = f0; self.ax = ax.max(0.03); self.ay = ay.max(0.03); self }
    pub fn tan(mut self, t: V3) -> Mt { self.t = t; self } pub fn em(mut self, e: V3, l: usize, lamp: bool) -> Mt { self.emis = e; self.layer = l; self.lamp = lamp; self } }
pub trait Scene: Sync {
    /// fine=false — упрощённая геометрия для отражений и теней
    fn map(&self, p: V3, fine: bool) -> D;
    fn mat(&self, p: V3, n: V3, m: u32, fine: bool) -> Mt;
    fn lights(&self) -> &[Light];
    fn show(&self, m: u32) -> bool;
}
pub struct Rng(u32);
impl Rng { #[inline(always)] fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216.0 } }
fn trace(s: &dyn Scene, o: V3, d: V3, t0: f32, tm: f32, fine: bool) -> Option<(f32, u32)> {
    let mut t = t0; let e0 = if fine { 0.00035 } else { 0.0010 };
    for _ in 0..220 { let h = s.map(o + d * t, fine); if h.d < e0 + 0.00018 * t { return Some((t, h.m)); } t += h.d * 0.96; if t > tm { return None; } } let h = s.map(o + d * t, fine); Some((t, h.m)) }
fn vis(s: &dyn Scene, o: V3, d: V3, tm: f32) -> bool { let mut t = 0.004; for _ in 0..110 { if t > tm { return true; } let h = s.map(o + d * t, false).d; if h < 0.0006 { return false; } t += h.max(0.002); } true }
fn nrm(s: &dyn Scene, p: V3, fine: bool) -> V3 { let e = 0.0011; let k = [v(1., -1., -1.), v(-1., -1., 1.), v(-1., 1., -1.), v(1., 1., 1.)]; let mut n = vs(0.0); for q in k { n += q * s.map(p + q * e, fine).d; } n.norm() }
fn hemi(n: V3, r: &mut Rng) -> V3 { let a = r.f() * 2.0 * PI; let z = r.f() * 2.0 - 1.0; let q = (1.0 - z * z).max(0.0).sqrt(); (n + v(q * a.cos(), q * a.sin(), z) * 0.999).norm() }
/// местная система: t, b, n
struct Fr { t: V3, b: V3, n: V3 }
impl Fr { fn new(n: V3, t: V3) -> Fr { let t0 = t - n * t.dot(n); let t = if t0.len() < 1e-3 { let q = if n.x.abs() < 0.8 { v(1., 0., 0.) } else { v(0., 1., 0.) }; (q - n * q.dot(n)).norm() } else { t0.norm() }; Fr { t, b: n.cross(t), n } }
    #[inline(always)] fn l(&self, d: V3) -> V3 { v(d.dot(self.t), d.dot(self.b), d.dot(self.n)) } #[inline(always)] fn w(&self, d: V3) -> V3 { self.t * d.x + self.b * d.y + self.n * d.z } }
#[inline(always)] fn lam(d: V3, ax: f32, ay: f32) -> f32 { let a = (ax * d.x).powi(2) + (ay * d.y).powi(2); 0.5 * ((1.0 + a / (d.z * d.z).max(1e-6)).sqrt() - 1.0) }
#[inline(always)] fn dg(h: V3, ax: f32, ay: f32) -> f32 { let k = (h.x / ax).powi(2) + (h.y / ay).powi(2) + h.z * h.z; 1.0 / (PI * ax * ay * k * k).max(1e-9) }
#[inline(always)] fn fres(f0: V3, c: f32) -> V3 { let k = (1.0 - c).max(0.0).powi(5) * sat(f0.maxc() * 8.0); f0 + (vs(1.0) - f0) * k }
/// (f, pdf) зеркальной части
fn sp_eval(m: &Mt, o: V3, i: V3) -> (V3, f32) { if i.z <= 0.0 || o.z <= 0.0 { return (vs(0.0), 0.0); } let h = (o + i).norm(); let d = dg(h, m.ax, m.ay); let (lo, li) = (lam(o, m.ax, m.ay), lam(i, m.ax, m.ay)); let f = fres(m.f0, o.dot(h).max(0.0)); (f * (d / ((1.0 + lo + li) * 4.0 * o.z * i.z)), d / ((1.0 + lo) * 4.0 * o.z)) }
/// выборка направления по видимым микрограням
fn sp_sample(m: &Mt, o: V3, r: &mut Rng) -> V3 { let (ax, ay) = (m.ax, m.ay); let vh = v(ax * o.x, ay * o.y, o.z).norm(); let l2 = vh.x * vh.x + vh.y * vh.y; let t1 = if l2 > 1e-9 { v(-vh.y, vh.x, 0.0) / l2.sqrt() } else { v(1., 0., 0.) }; let t2 = vh.cross(t1);
    let q = r.f().sqrt(); let a = 2.0 * PI * r.f(); let p1 = q * a.cos(); let s = 0.5 * (1.0 + vh.z); let p2 = (1.0 - s) * (1.0 - p1 * p1).max(0.0).sqrt() + s * q * a.sin();
    let n = t1 * p1 + t2 * p2 + vh * (1.0 - p1 * p1 - p2 * p2).max(0.0).sqrt(); let h = v(ax * n.x, ay * n.y, n.z.max(1e-6)).norm(); h * (2.0 * o.dot(h)) - o }
#[inline(always)] fn area(l: &Light) -> f32 { 4.0 * l.u.len() * l.w.len() }
#[inline(always)] fn lw(l: &Light, p: V3) -> f32 { let d = l.c - p; let q = d.dot(d); let c = -d.dot(l.n) / q.sqrt().max(1e-4); if c < -0.35 { return 0.0; } l.col.lum() * area(l) * (0.15 + c.max(0.0)) / (q + 0.02) }
struct Lt<'a> { ls: &'a [Light], by: [Vec<usize>; 4] }
impl<'a> Lt<'a> { fn new(ls: &'a [Light]) -> Lt<'a> { let mut by: [Vec<usize>; 4] = Default::default(); for (i, l) in ls.iter().enumerate() { by[l.layer].push(i); } Lt { ls, by } }
    /// ореол табло: светит на панель, но сам в стекле не отражается
    fn halo(&self, k: usize, d: V3) -> bool { k == 3 && d.z > 0.2 }
    /// плотность выборки лампы i из точки p по телесному углу
    fn pdf(&self, i: usize, p: V3, t2: f32, c2: f32) -> f32 { let l = &self.ls[i]; let mut s = 0.0; for &j in &self.by[l.layer] { s += lw(&self.ls[j], p); } if s <= 0.0 { return 0.0; } lw(l, p) / s * t2 / (area(l) * c2.max(1e-4)) }
    /// по одной тени на слой: f(слой, направление, свет/плотность, плотность)
    fn nee(&self, s: &dyn Scene, p: V3, gn: V3, n: V3, r: &mut Rng, mut f: impl FnMut(usize, V3, V3, f32)) {
        for k in 0..4 { let b = &self.by[k]; if b.is_empty() { continue; } let mut w = [0.0f32; 24]; let mut sum = 0.0; for (a, &j) in b.iter().enumerate() { w[a] = lw(&self.ls[j], p); sum += w[a]; } if sum <= 0.0 { continue; }
            let mut x = r.f() * sum; let mut a = 0; while a + 1 < b.len() && x > w[a] { x -= w[a]; a += 1; } if w[a] <= 0.0 { continue; } let l = &self.ls[b[a]]; let q = l.c + l.u * (r.f() * 2.0 - 1.0) + l.w * (r.f() * 2.0 - 1.0); let d = q - p; let t2 = d.dot(d); let t = t2.sqrt(); let d = d / t; let c2 = -d.dot(l.n);
            if c2 <= 0.0 || d.dot(n) <= 0.0 || d.dot(gn) <= 0.0 { continue; } if !vis(s, p + gn * 0.0025, d, t - 0.006) { continue; } let pdf = w[a] / sum * t2 / (area(l) * c2); f(k, d, l.col / pdf, pdf); } }
    /// ближайший прямоугольник лампы на луче
    fn hit(&self, o: V3, d: V3, tm: f32) -> Option<(usize, f32, f32)> { let mut r = None; let mut tb = tm; for (i, l) in self.ls.iter().enumerate() { let c = -d.dot(l.n); if c <= 1e-4 || l.layer == 3 && l.n.z < -0.5 { continue; } let t = -(l.c - o).dot(l.n) / c; if t <= 1e-3 || t >= tb { continue; } let q = o + d * t - l.c; let (a, b) = (l.u.len(), l.w.len()); if q.dot(l.u).abs() <= a * a && q.dot(l.w).abs() <= b * b { tb = t; r = Some((i, t, c)); } } r }
}
fn fixn(n: V3, wo: V3) -> V3 { let c = n.dot(wo); if c < 0.03 { (n + wo * (0.03 - c)).norm() } else { n } }
/// яркость вдоль луча: o, d — луч; pdf — плотность, с которой выбрано направление (для MIS)
fn li(s: &dyn Scene, lt: &Lt, o: V3, d: V3, pdf: f32, r: &mut Rng, out: &mut [V3; 4], k: V3, maxd: u32) {
    let (mut o, mut d, mut pdf, mut k) = (o, d, pdf, k);
    for depth in 0..=maxd {
        let h = trace(s, o, d, 0.003, 9.0, false); let tm = h.map(|x| x.0).unwrap_or(9.0);
        if let Some((i, t, c)) = lt.hit(o, d, tm + 0.004) { let l = &lt.ls[i]; let pl = lt.pdf(i, o, t * t, c); let w = pdf / (pdf + pl); let q = k * l.col * w; let m = q.maxc(); out[l.layer] += if m > 8.0 { q * (8.0 / m) } else { q }; return; }
        let Some((t, m)) = h else { return }; let p = o + d * t; let gn = nrm(s, p, false); let gn = if gn.dot(d) > 0.0 { -gn } else { gn }; let mut mt = s.mat(p, gn, m, false); let wo = -d; mt.n = fixn(mt.n, wo);
        if mt.emis.maxc() > 0.0 && !mt.lamp { out[mt.layer] += k * mt.emis; } let fr = Fr::new(mt.n, mt.t); let lo = fr.l(wo);
        let fl = fres(mt.f0, lo.z).lum(); let dl = mt.dif.lum(); if fl + dl < 1e-3 { return; } let ps = fl / (fl + dl);
        lt.nee(s, p, gn, mt.n, r, |ly, wi, l, pl| { let i = fr.l(wi); let (fs, pq) = sp_eval(&mt, lo, i); let pb = ps * pq + (1.0 - ps) * i.z.max(0.0) / PI; let q = k * l * (mt.dif / PI + fs) * (i.z.max(0.0) * pl / (pl + pb)); let m = q.maxc(); out[ly] += if m > 5.0 { q * (5.0 / m) } else { q }; });
        if depth == maxd { return; }
        let i = if r.f() < ps { sp_sample(&mt, lo, r) } else { fr.l(hemi(mt.n, r)) }; if i.z <= 1e-3 { return; } let (fs, pq) = sp_eval(&mt, lo, i); let pb = ps * pq + (1.0 - ps) * i.z / PI; if pb < 1e-6 { return; } let wi = fr.w(i); if wi.dot(gn) <= 0.0 { return; }
        k = k * (mt.dif / PI + fs) * (i.z / pb); let km = k.maxc(); if km < 0.02 { return; } if km > 3.0 { k = k * (3.0 / km); } o = p + gn * 0.0025; d = wi; pdf = pb;
    }
}
/// сырой пиксель: 44 числа
pub const NF: usize = 44;
fn pixel(s: &dyn Scene, lt: &Lt, vw: View, x: usize, y: usize, spp: usize) -> [f32; NF] {
    let mut r = Rng(((x as u32 + 1).wrapping_mul(73856093) ^ (y as u32 + 1).wrapping_mul(19349663)).wrapping_mul(2654435761) | 1); for _ in 0..6 { r.f(); }
    let eye = v(0., EYE_H, 0.); let (mut alb, mut ir, mut sp, mut nn, mut dep, mut cov, mut msk) = (vs(0.), [vs(0.); 4], [vs(0.); 4], vs(0.), 0.0f32, 0.0f32, 0.0f32); let (mut vi, mut vp) = ([0.0f32; 4], [0.0f32; 4]); let mut ro = 0.0; let g = (spp as f32).sqrt().ceil() as usize; let mut tot = 0.0f32;
    for i in 0..spp { let jx = ((i % g) as f32 + r.f()) / g as f32; let jy = (((i / g) as f32 + r.f()) * g as f32 / spp as f32).min(1.0); tot += 1.0;
        let d = v((vw.x0 as f32 + x as f32 + jx) / FOC, -(vw.y0 as f32 + y as f32 + jy) / FOC, -1.0); let tn = vw.near * d.len(); let d = d.norm();
        let Some((t, m)) = trace(s, eye, d, tn, 9.0, true) else { continue }; if !s.show(m) { continue; } let p = eye + d * t; let gn = nrm(s, p, true); let gn = if gn.dot(d) > 0.0 { -gn } else { gn }; let mut mt = s.mat(p, gn, m, true); let wo = -d; mt.n = fixn(mt.n, wo);
        cov += 1.0; dep += t; nn += mt.n; alb += mt.dif; ro += mt.ay + mt.ax; if mt.emis.maxc() > 0.0 { sp[mt.layer] += mt.emis; }
        let fr = Fr::new(mt.n, mt.t); let lo = fr.l(wo); let mut a = [vs(0.); 4]; let mut b = [vs(0.); 4]; let hs = mt.f0.maxc() > 0.002; let hd = mt.dif.maxc() > 0.002;
        lt.nee(s, p, gn, mt.n, &mut r, |ly, wi, l, pl| { let i = fr.l(wi); let c = i.z.max(0.0); let ha = lt.halo(ly, wi) && gn.z > 0.3; a[ly] += l * (c / PI * if ha { 1.0 } else { pl / (pl + c / PI) }); if hs && !(ha && mt.ay < 0.24) { let (fs, pq) = sp_eval(&mt, lo, i); b[ly] += l * fs * (c * if ha { 1.0 } else { pl / (pl + pq) }); } });
        if hd { let wi = hemi(mt.n, &mut r); if wi.dot(gn) > 0.0 { li(s, lt, p + gn * 0.0025, wi, wi.dot(mt.n).max(0.0) / PI, &mut r, &mut a, vs(1.0), 2); } }
        if hs { let i = sp_sample(&mt, lo, &mut r); let wi = fr.w(i); if i.z > 1e-3 && wi.dot(gn) > 0.0 { let (fs, pq) = sp_eval(&mt, lo, i); if pq > 1e-6 { li(s, lt, p + gn * 0.0025, wi, pq, &mut r, &mut b, fs * (i.z / pq), 2); } } if gn.y > 0.7 { msk += fres(mt.f0, lo.z).lum(); } }
        for l in 0..4 { let q = b[l].maxc(); if q > 7.0 { b[l] = b[l] * (7.0 / q); } ir[l] += a[l]; sp[l] += b[l]; let (u, w) = (a[l].lum(), b[l].lum()); vi[l] += u * u; vp[l] += w * w; }
    }
    let f = 1.0 / tot; let c = 1.0 / cov.max(1.0); let mut o = [0.0f32; NF]; let mut k = 0; let mut put = |q: V3| { o[k] = q.x; o[k + 1] = q.y; o[k + 2] = q.z; k += 3; }; put(alb * c); for l in 0..4 { put(ir[l] * c); } for l in 0..4 { put(sp[l] * f); } put(nn.norm()); put(v(dep * c, cov * f, msk * f)); put(v(ro * c, 0., 0.));
    for l in 0..4 { let a = (ir[l] * c).lum(); let b = (sp[l] * c).lum(); o[36 + l] = ((vi[l] * c - a * a).max(0.0) * c).sqrt(); o[40 + l] = ((vp[l] * c - b * b).max(0.0) * c).sqrt(); } o
}
/// видна ли точка кадра игроку (с запасом на тряску)
fn seen(vw: View, x: usize, y: usize) -> bool { let (a, b) = (vw.x0 + x as i32, vw.y0 + y as i32); (a > -440 && a < 440 && b > -150 && b < 228) || (a > -165 && a < 258 && b > -390 && b < 460) }
fn rows(s: &dyn Scene, vw: View, y0: usize, y1: usize, spp: usize, cut: bool, stop: Option<std::time::Instant>) -> (usize, Vec<f32>) {
    let lt = Lt::new(s.lights()); let next = AtomicUsize::new(y0); let out: Vec<Mutex<Vec<f32>>> = (y0..y1).map(|_| Mutex::new(vec![])).collect();
    std::thread::scope(|sc| { for _ in 0..threads() { sc.spawn(|| loop { if let Some(t) = stop { if std::time::Instant::now() > t { break; } } let y = next.fetch_add(1, Relaxed); if y >= y1 { break; } let mut row = Vec::with_capacity(vw.w * NF); for x in 0..vw.w { let n = if !cut || seen(vw, x, y) { spp } else { (spp / 5).max(4) }; row.extend_from_slice(&pixel(s, &lt, vw, x, y, n)); } *out[y - y0].lock().unwrap() = row; }); } });
    let mut r = vec![]; let mut n = 0; for q in out { let q = q.into_inner().unwrap(); if q.is_empty() { break; } r.extend(q); n += 1; } (y0 + n, r)
}
/// сглаживание шума с оглядкой на дисперсию: тени и блики остаются резкими
fn finish(vw: View, px: &[f32]) -> Layers {
    let (w, h) = (vw.w, vw.h); let g3 = |i: usize, k: usize| v(px[i * NF + k], px[i * NF + k + 1], px[i * NF + k + 2]); let n = w * h;
    let mut o = Layers { v: vw, l: vec![vec![vs(0.); n]; 4], mask: vec![vs(0.); n], alpha: (0..n).map(|i| px[i * NF + 31]).collect() }; let nn: Vec<V3> = (0..n).map(|i| g3(i, 27)).collect(); let dp: Vec<f32> = (0..n).map(|i| px[i * NF + 30]).collect(); let ro: Vec<f32> = (0..n).map(|i| px[i * NF + 33]).collect(); let al: Vec<f32> = (0..n).map(|i| g3(i, 0).lum()).collect();
    for l in 0..4 { for part in 0..2 { let (c0, s0) = if part == 0 { (3 + l * 3, 36 + l) } else { (15 + l * 3, 40 + l) }; let mut a: Vec<V3> = (0..n).map(|i| g3(i, c0)).collect(); if a.iter().all(|c| c.maxc() < 1e-5) { continue; }
        { let b = a.clone(); for y in 1..h - 1 { for x in 1..w - 1 { let i = y * w + x; let c = b[i].lum(); if o.alpha[i] <= 0.0 || c < 0.004 { continue; } let (mut m1, mut m2) = (0.0f32, 0.0f32); for dy in 0..3 { for dx in 0..3 { if dx == 1 && dy == 1 { continue; } let q = b[i + dy * w + dx - w - 1].lum(); if q > m1 { m2 = m1; m1 = q; } else if q > m2 { m2 = q; } } } let t = m2 * 1.25 + 0.002; if c > t { a[i] = b[i] * (t / c); } } } } // одиночные искры шума
        let sd0: Vec<f32> = (0..n).map(|i| px[i * NF + s0]).collect(); let mut sd = sd0.clone(); for y in 1..h - 1 { for x in 1..w - 1 { let i = y * w + x; let mut s = 0.0; for dy in 0..3 { for dx in 0..3 { s += sd0[i + dy * w + dx - w - 1]; } } sd[i] = s / 9.0; } }
        for it in 0..if part == 0 { 4 } else { 3 } { let st = 1i32 << it; let b = a.clone(); let q = Mutex::new(&mut a); let nx = AtomicUsize::new(0); std::thread::scope(|sc| { for _ in 0..threads() { sc.spawn(|| loop { let y = nx.fetch_add(1, Relaxed); if y >= h { break; } let mut row = Vec::with_capacity(w);
            for x in 0..w { let i = y * w + x; if o.alpha[i] <= 0.0 { row.push(b[i]); continue; } let (mut s, mut wa) = (vs(0.), 0.0f32); let li = b[i].lum(); let sg = sd[i] * (if part == 0 { 2.6 } else { 2.0 }) / (1.0 + it as f32 * 0.7) + 1e-5; let pw = if part == 0 { 20 } else { 90 };
                for dy in -1..=1i32 { for dx in -1..=1i32 { let (xx, yy) = (x as i32 + dx * st, y as i32 + dy * st); if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 { continue; } let j = yy as usize * w + xx as usize; if o.alpha[j] <= 0.0 { continue; } let k = if dx == 0 && dy == 0 { 1.0 } else if dx == 0 || dy == 0 { 0.6 } else { 0.36 };
                    let mut g = k * sat(nn[i].dot(nn[j])).powi(pw) * (-(dp[i] - dp[j]).abs() / (0.02 * st as f32) - (li - b[j].lum()).abs() / sg).exp(); if part == 1 { g *= (-(ro[i] - ro[j]).abs() * 14.0 - (al[i] - al[j]).abs() * 30.0).exp(); } if i == j { g = 1.0; } s += b[j] * g; wa += g; } }
                row.push(s / wa); } let mut q = q.lock().unwrap(); q[y * w..y * w + w].copy_from_slice(&row); }); } }); }
        for i in 0..n { o.l[l][i] += if part == 0 { g3(i, 0) * a[i] } else { a[i] }; } } }
    for i in 0..n { o.mask[i] = v(sat(px[i * NF + 32]), sat(dp[i] / 30.0), 0.0); } o
}
/// обёртка, чтобы Layers::save записал список ламп
struct Sv<'a>(&'a [Light]); impl World for Sv<'_> { fn map(&self, _: V3) -> D { D::new() } fn surf(&self, _: V3, _: V3, _: u32) -> Mat { Mat::new(vs(0.)) } fn lights(&self) -> &[Light] { self.0 } }
/// `pv [spp] [x0 y0 w h] [увел]` — черновик куска; `all [spp]` — чистовик частями
pub fn run_cab(name: &str, s: &dyn Scene, vw: View) {
    let a: Vec<String> = std::env::args().skip(1).collect(); let t0 = std::time::Instant::now(); let cmd = a.get(0).map(|x| x.as_str()).unwrap_or("pv"); let num = |i: usize, d: f32| a.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(d);
    if cmd == "all" { let spp = num(1, 96.0) as usize; let dir = "target/cab/parts"; let _ = std::fs::create_dir_all(dir); let f = format!("{dir}/{name}.bin"); let g = format!("{dir}/{name}.txt"); let tag = format!("{spp} {} {}", vw.w, vw.h);
        let mut y = 0; let mut px: Vec<u8> = vec![]; if !a.iter().any(|x| x == "next") { let _ = std::fs::write(&g, "начат заново|0"); } else { if let Ok(t) = std::fs::read_to_string(&g) { let q: Vec<&str> = t.split('|').collect(); if q[0] == tag { y = q[1].trim().parse().unwrap(); px = std::fs::read(&f).unwrap(); px.truncate(y * vw.w * NF * 4); } } }
        let (y1, r) = rows(s, vw, y, vw.h, spp, vw.h > 600, Some(t0 + std::time::Duration::from_secs(80))); for q in &r { px.extend_from_slice(&q.to_le_bytes()); }
        if y1 < vw.h { std::fs::write(&f, &px).unwrap(); std::fs::write(&g, format!("{tag}|{y1}")).unwrap(); println!("{name}: {y1}/{} строк, {:.0} c", vw.h, t0.elapsed().as_secs_f32()); return; }
        let fl: Vec<f32> = px.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(); let l = finish(vw, &fl); l.save(&format!("out/world/{name}"), &Sv(s.lights())); let _ = std::fs::write(&g, "готово|0"); println!("{name}: ГОТОВО {:.0} c", t0.elapsed().as_secs_f32()); return; }
    // fix spp x0 y0 w h: пересчитать прямоугольник внутри уже накопленных строк чистовика (потом `all spp next`)
    if cmd == "fix" { let f = format!("target/cab/parts/{name}.bin"); let g = std::fs::read_to_string(format!("target/cab/parts/{name}.txt")).unwrap(); let done: usize = g.split('|').nth(1).unwrap().trim().parse().unwrap(); let mut px = std::fs::read(&f).unwrap(); let c = View { x0: num(2, 0.0) as i32, y0: num(3, 0.0) as i32, w: num(4, 8.0) as usize, h: num(5, 8.0) as usize, near: vw.near }; let (_, r) = rows(s, c, 0, c.h, num(1, 96.0) as usize, false, None);
        for y in 0..c.h { let yy = (c.y0 - vw.y0) as usize + y; if yy >= done { break; } for x in 0..c.w { let j = (yy * vw.w + (c.x0 - vw.x0) as usize + x) * NF; let i = (y * c.w + x) * NF; for k in 0..NF { px[(j + k) * 4..(j + k) * 4 + 4].copy_from_slice(&r[i + k].to_le_bytes()); } } } std::fs::write(&f, &px).unwrap(); println!("{name}: заплатка {:.0} c", t0.elapsed().as_secs_f32()); return; }
    // land/port [spp]: быстрый черновик — считается только видимая часть кадра
    if cmd == "land" || cmd == "port" { let q = if cmd == "land" { (-320, -140, 640, 360) } else { (-141, -365, 375, 811) }; let (x0, y0) = (q.0.max(vw.x0), q.1.max(vw.y0)); let (x1, y1) = ((q.0 + q.2).min(vw.x0 + vw.w as i32), (q.1 + q.3).min(vw.y0 + vw.h as i32)); let c = View { x0, y0, w: (x1 - x0) as usize, h: (y1 - y0) as usize, near: vw.near };
        let (_, r) = rows(s, c, 0, c.h, num(1, 8.0) as usize, false, None); let l = finish(c, &r); let mut o = Layers { v: vw, l: vec![vec![vs(0.); vw.w * vw.h]; 4], mask: vec![vs(0.); vw.w * vw.h], alpha: vec![1.0; vw.w * vw.h] }; for y in 0..c.h { for x in 0..c.w { let i = y * c.w + x; let j = (y + (y0 - vw.y0) as usize) * vw.w + x + (x0 - vw.x0) as usize; for k in 0..4 { o.l[k][j] = l.l[k][i]; } o.mask[j] = l.mask[i]; o.alpha[j] = l.alpha[i]; } }
        o.save(&format!("out/world/{name}"), &Sv(s.lights())); println!("{name} {cmd} {:.0} c", t0.elapsed().as_secs_f32()); return; }
    let c = View { x0: num(2, vw.x0 as f32) as i32, y0: num(3, vw.y0 as f32) as i32, w: num(4, vw.w as f32) as usize, h: num(5, vw.h as f32) as usize, near: vw.near }; let (_, r) = rows(s, c, 0, c.h, num(1, 12.0) as usize, false, None); let l = finish(c, &r); let z = num(6, 2.0) as usize;
    let tm = |k: [f32; 4]| { let mut o = Img::new(c.w, c.h, [0, 0, 0, 255]); for i in 0..o.px.len() { let mut q = vs(0.); for j in 0..4 { q += l.l[j][i] * k[j]; } let e = |x: f32| 1.0 - (-x * 1.7).exp(); o.px[i] = [g8(e(q.x)), g8(e(q.y)), g8(e(q.z)), 255]; if l.alpha[i] < 0.5 { o.px[i] = [20, 26, 40, 255]; } } o.upscale(z) };
    let k = if a.len() > 7 { [num(7, 1.0), num(8, 1.0), num(9, 1.0), num(10, 1.0)] } else { [1.0, 0.6, 0.0, 1.0] }; let p = format!("out/world/pv_{name}.png"); tm(k).save(&p); println!("{p} {:.1} c", t0.elapsed().as_secs_f32());
}
