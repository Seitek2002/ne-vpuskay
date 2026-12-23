//! Рендер окружения (коридоры, кабина) трассировкой путей. Камера игрока стоит в кабине: глаз (0,1.35,0), смотрит в -z,
//! плоскость дверей z=-1.6, проём x∈[-0.8,0.8], y∈[0,2.15]. Фокус 250 пикселей: x_px = 250*x/(-z), y_px = 250*(1.35-y)/(-z).
//! Свет раскладывается по слоям (до 4), игра складывает слои с разной яркостью — лампы мигают по-настоящему.
use crate::{figure::threads, img::*, math::*};
use std::sync::atomic::{AtomicUsize, Ordering::*};
pub const EYE_H: f32 = 1.35; pub const FOC: f32 = 250.0; pub const DOOR_Z: f32 = -1.6;
#[derive(Clone, Copy)]
pub struct Mat { pub alb: V3, /// сила зеркала 0..1 (мокрый пол 0.3-0.9)
    pub spec: f32, /// шероховатость 0 зеркало .. 1 матовое
    pub rough: f32, pub emis: V3, /// слой, к которому относится собственное свечение
    pub layer: usize }
impl Mat { pub fn new(alb: V3) -> Mat { Mat { alb, spec: 0.0, rough: 1.0, emis: vs(0.0), layer: 0 } } pub fn spec(mut self, s: f32, r: f32) -> Mat { self.spec = s; self.rough = r; self } pub fn emis(mut self, e: V3, l: usize) -> Mat { self.emis = e; self.layer = l; self } }
/// Прямоугольная лампа: центр, полуоси u и w, цвет*яркость, слой. Светит в сторону u×w (задайте n).
#[derive(Clone, Copy)] pub struct Light { pub c: V3, pub u: V3, pub w: V3, pub n: V3, pub col: V3, pub layer: usize }
pub trait World: Sync {
    fn map(&self, p: V3) -> D;
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat;
    fn lights(&self) -> &[Light];
    /// добавка к нормали (мелкий рельеф), мировой вектор ~0..0.5
    fn bump(&self, _p: V3, _n: V3, _m: u32) -> V3 { vs(0.0) }
    /// дымка: доля света, доходящая с расстояния t
    fn fog(&self, t: f32) -> f32 { (-t * 0.02).exp() }
    fn far(&self) -> f32 { 32.0 }
    /// какие материалы попадают в картинку (остальные только влияют на свет)
    fn show(&self, _m: u32) -> bool { true }
}
/// Область кадра в пикселях относительно точки схода: x вправо, y вниз
#[derive(Clone, Copy)] pub struct View { pub x0: i32, pub y0: i32, pub w: usize, pub h: usize, pub near: f32 }
/// стандартная область коридора: проём двери + запас на тряску
pub const CORR: View = View { x0: -152, y0: -150, w: 304, h: 396, near: 1.6 };
struct Rng(u32);
impl Rng { fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216.0 } }
fn nrm(w: &dyn World, p: V3, e: f32) -> V3 { let k = [v(1., -1., -1.), v(-1., -1., 1.), v(-1., 1., -1.), v(1., 1., 1.)]; let mut n = vs(0.0); for q in k { n += q * w.map(p + q * e).d; } n.norm() }
fn trace(w: &dyn World, o: V3, d: V3, t0: f32, tm: f32) -> Option<(f32, u32)> { let mut t = t0; for _ in 0..180 { let h = w.map(o + d * t); if h.d < 0.0006 + 0.0002 * t { return Some((t, h.m)); } t += h.d * 0.9; if t > tm { return None; } } None }
fn vis(w: &dyn World, o: V3, d: V3, tm: f32) -> bool { let mut t = 0.01; for _ in 0..90 { let h = w.map(o + d * t).d; if h < 0.0006 { return false; } t += h.max(0.004) * 0.95; if t > tm { return true; } } true }
fn direct(w: &dyn World, p: V3, n: V3, r: &mut Rng, out: &mut [V3; 4], k: V3, spread: usize) {
    let ls = w.lights(); if ls.is_empty() { return; } let mut wt = [0.0f32; 48]; let mut sum = 0.0; let c = ls.len().min(48);
    for i in 0..c { let l = &ls[i]; let d = l.c - p; let q = l.col.lum() * l.u.len() * l.w.len() / (d.dot(d) + 0.15) * (if (-d).dot(l.n) > -0.3 { 1.0 } else { 0.02 }) + 1e-7; wt[i] = q; sum += q; }
    for _ in 0..spread { let mut x = r.f() * sum; let mut i = 0; while i + 1 < c && x > wt[i] { x -= wt[i]; i += 1; } let l = &ls[i]; let pdf = wt[i] / sum;
        let q = l.c + l.u * (r.f() * 2.0 - 1.0) + l.w * (r.f() * 2.0 - 1.0); let d = q - p; let t2 = d.dot(d); let t = t2.sqrt(); let d = d / t; let c1 = n.dot(d); let c2 = -d.dot(l.n); if c1 <= 0.0 || c2 <= 0.0 { continue; }
        if !vis(w, p + n * 0.004, d, t - 0.03) { continue; } let g = c1 * c2 * 4.0 * l.u.len() * l.w.len() / (t2 * std::f32::consts::PI) / pdf / spread as f32; out[l.layer] += k * l.col * g.min(30.0) * w.fog(t); }
}
fn hemi(n: V3, r: &mut Rng) -> V3 { let a = r.f() * 6.28318; let z = r.f() * 2.0 - 1.0; let s = (1.0 - z * z).sqrt(); (n + v(s * a.cos(), s * a.sin(), z) * 0.999).norm() }
fn sn(w: &dyn World, p: V3, m: u32) -> V3 { let n = nrm(w, p, 0.0015); (n + w.bump(p, n, m)).norm() }
/// яркость, приходящая по лучу (для отскоков)
fn radi(w: &dyn World, o: V3, d: V3, r: &mut Rng, out: &mut [V3; 4], k: V3, depth: u32, emi: bool) {
    let Some((t, m)) = trace(w, o, d, 0.012, w.far()) else { return }; let p = o + d * t; let n = sn(w, p, m); let s = w.surf(p, n, m); let fg = w.fog(t);
    if emi { out[s.layer] += k * s.emis * fg; } if s.emis.maxc() > 0.5 { return; } direct(w, p, n, r, out, k * s.alb * fg, 1);
    if depth > 0 { let q = k * s.alb * fg; if q.maxc() > 0.01 { let h = hemi(n, r); radi(w, p + n * 0.004, h, r, out, q, depth - 1, false); } }
}
pub struct Layers { pub v: View, pub l: Vec<Vec<V3>>, pub mask: Vec<V3>, pub alpha: Vec<f32> }
/// spp — лучей на пиксель (16 черновик, 96+ чистовик)
pub fn render_world(w: &dyn World, vw: View, spp: usize) -> Layers {
    let (ww, hh) = (vw.w, vw.h); let next = AtomicUsize::new(0); type P = (V3, [V3; 4], [V3; 4], V3, f32, f32, V3);
    let rows: Vec<std::sync::Mutex<Vec<P>>> = (0..hh).map(|_| std::sync::Mutex::new(vec![])).collect(); let eye = v(0., EYE_H, 0.);
    std::thread::scope(|sc| { for _ in 0..threads() { sc.spawn(|| loop { let y = next.fetch_add(1, Relaxed); if y >= hh { break; } let mut row = Vec::with_capacity(ww);
        for x in 0..ww { let mut r = Rng((x as u32 + 1).wrapping_mul(73856093) ^ (y as u32 + 1).wrapping_mul(19349663) | 1); for _ in 0..4 { r.f(); }
            let (mut alb, mut irr, mut spc, mut nn, mut dep, mut cov, mut msk) = (vs(0.), [vs(0.); 4], [vs(0.); 4], vs(0.), 0.0f32, 0.0f32, vs(0.));
            for i in 0..spp { let g = (spp as f32).sqrt().ceil() as usize; let jx = ((i % g) as f32 + r.f()) / g as f32; let jy = ((i / g) as f32 + r.f()) / g as f32; let jy = jy.min(1.0);
                let d = v((vw.x0 as f32 + x as f32 + jx) / FOC, -(vw.y0 as f32 + y as f32 + jy) / FOC, -1.0); let tn = vw.near * d.len(); let d = d.norm();
                let Some((t, m)) = trace(w, eye, d, tn, w.far()) else { dep += w.far(); continue }; if !w.show(m) { continue; } let p = eye + d * t; let n = sn(w, p, m); let s = w.surf(p, n, m); let fg = w.fog(t); cov += 1.0; dep += t; nn += n; alb += s.alb;
                if s.emis.maxc() > 0.0 { spc[s.layer] += s.emis * fg; } if s.emis.maxc() > 0.5 { continue; }
                let mut o = [vs(0.); 4]; direct(w, p, n, &mut r, &mut o, vs(1.0), 2); let h = hemi(n, &mut r); radi(w, p + n * 0.004, h, &mut r, &mut o, vs(1.0), 1, false); for j in 0..4 { irr[j] += o[j] * fg; }
                if s.spec > 0.003 { let cs = sat(-n.dot(d)); let fr = s.spec * (0.12 + 0.88 * (1.0 - cs).powi(4)); let rf = d - n * (2.0 * d.dot(n)); let rr = s.rough * s.rough; let rf = (rf + (hemi(n, &mut r) - n * 0.3) * rr * 0.9).norm(); let mut o = [vs(0.); 4]; if rf.dot(n) > 0.0 { radi(w, p + n * 0.004, rf, &mut r, &mut o, vs(fr), 0, true); } for j in 0..4 { let q = o[j]; let l = q.maxc(); spc[j] += (if l > 3.0 { q * (3.0 / l) } else { q }) * fg; }
                    if n.y > 0.7 { msk.x += fr.min(1.0); } }
            }
            let f = 1.0 / spp as f32; let c = 1.0 / cov.max(1.0); let sc4 = |a: [V3; 4], k: f32| [a[0] * k, a[1] * k, a[2] * k, a[3] * k]; row.push((alb * c, sc4(irr, c), sc4(spc, f), nn.norm(), dep * f, cov * f, msk * f)); }
        *rows[y].lock().unwrap() = row; }); } });
    let px: Vec<P> = rows.into_iter().flat_map(|r| r.into_inner().unwrap()).collect();
    // шумоподавление: освещённость сглаживается по поверхности, цвет материала остаётся резким
    let mut ir: Vec<[V3; 4]> = px.iter().map(|p| p.1).collect(); let mut sp: Vec<[V3; 4]> = px.iter().map(|p| p.2).collect();
    for it in 0..4 { let st = 1i32 << it; let (a, b) = (ir.clone(), sp.clone()); for y in 0..hh as i32 { for x in 0..ww as i32 { let i = (y * ww as i32 + x) as usize; let c = &px[i]; let mut s = [vs(0.); 4]; let mut q = [vs(0.); 4]; let (mut wa, mut wb) = (0.0f32, 0.0f32);
        for dy in -1..=1 { for dx in -1..=1 { let (xx, yy) = (x + dx * st, y + dy * st); if xx < 0 || yy < 0 || xx >= ww as i32 || yy >= hh as i32 { continue; } let j = (yy * ww as i32 + xx) as usize; let e = &px[j]; let k = if dx == 0 && dy == 0 { 1.0 } else if dx == 0 || dy == 0 { 0.6 } else { 0.36 };
            let g = k * sat(c.3.dot(e.3)).powi(24) * (-(c.4 - e.4).abs() / (0.03 * c.4 + 0.02 * st as f32 * c.4)).exp() + if i == j { 1e-4 } else { 0.0 }; wa += g; for l in 0..4 { s[l] += a[j][l] * g; }
            if it < 1 { let g2 = g * 0.5 + if i == j { 0.5 } else { 0.0 }; wb += g2; for l in 0..4 { q[l] += b[j][l] * g2; } } } }
        for l in 0..4 { ir[i][l] = s[l] / wa; if it < 1 { sp[i][l] = q[l] / wb; } } } } }
    let mut o = Layers { v: vw, l: vec![vec![vs(0.); ww * hh]; 4], mask: vec![vs(0.); ww * hh], alpha: px.iter().map(|p| p.5).collect() };
    for i in 0..ww * hh { for l in 0..4 { o.l[l][i] = px[i].0 * ir[i][l] + sp[i][l]; } o.mask[i] = v(px[i].6.x, sat(px[i].4 / 30.0), 0.0); } o
}
impl Layers {
    /// PNG слоёв: яркость L кодируется как (L/2)^(1/2.2); `_m` — маска (R — отражение пола, G — глубина/30 м), альфа — покрытие
    pub fn save(&self, base: &str, w3: &dyn World) { let (w, h) = (self.v.w, self.v.h);
        for l in 0..4 { if self.l[l].iter().all(|c| c.maxc() < 1e-4) { continue; } let mut im = Img::new(w, h, [0; 4]); for i in 0..w * h { let c = self.l[l][i] * 0.5; im.px[i] = [g8(c.x), g8(c.y), g8(c.z), l8(self.alpha[i])]; } im.save(&format!("{base}_l{l}.png")); }
        let mut im = Img::new(w, h, [0, 0, 0, 255]); for i in 0..w * h { let c = self.mask[i]; im.px[i] = [l8(c.x), l8(c.y), l8(self.alpha[i]), 255]; } im.save(&format!("{base}_m.png"));
        let ls: Vec<String> = w3.lights().iter().map(|l| { let a = l.u.len() * l.w.len() * 4.0; format!("[{:.2},{:.2},{:.2},{},{:.3},{:.3},{:.3}]", l.c.x, l.c.y, l.c.z, l.layer, l.col.x * a, l.col.y * a, l.col.z * a) }).collect();
        std::fs::write(format!("{base}.json"), format!("{{\"x0\":{},\"y0\":{},\"w\":{},\"h\":{},\"lights\":[{}]}}", self.v.x0, self.v.y0, w, h, ls.join(","))).unwrap(); }
    /// как в игре: k — яркости слоёв
    pub fn lit(&self, k: [f32; 4]) -> Img { let mut o = Img::new(self.v.w, self.v.h, [0, 0, 0, 255]); for i in 0..o.px.len() { let mut c = vs(0.); for l in 0..4 { c += self.l[l][i] * k[l]; } let q = v(1.0 - (-c.x * 1.5).exp(), 1.0 - (-c.y * 1.5).exp(), 1.0 - (-c.z * 1.5).exp()); o.px[i] = [g8(q.x), g8(q.y), g8(q.z), 255]; } o }
}
/// Точка входа для бинарника окружения: `prog pv [spp]` — все слои вместе и по отдельности; `prog all [spp]` — чистовик в out/world/<имя>_*.png
pub fn run_world(name: &str, w: &dyn World, vw: View) {
    let a: Vec<String> = std::env::args().skip(1).collect(); let t0 = std::time::Instant::now(); let cmd = a.get(0).map(|s| s.as_str()).unwrap_or("pv"); let spp = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(if cmd == "all" { 144 } else { 16 });
    let l = render_world(w, vw, spp); if cmd == "all" { l.save(&format!("out/world/{name}"), w); }
    let mut o = Img::new(vw.w * 3 + 0, vw.h * 2, [0, 0, 0, 255]); let one = |i: usize| { let mut k = [0.0; 4]; k[i] = 1.0; k };
    let im = l.lit([1.0; 4]).upscale(2); o.blit(&im, 0, 0); for i in 0..2 { o.blit(&l.lit(one(i)), vw.w * 2, vw.h * i); } let p = format!("out/world/pv_{name}.png"); o.save(&p); println!("{p}  {:.1} c", t0.elapsed().as_secs_f32());
}
