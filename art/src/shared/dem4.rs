//! Общие детали демонов (утопленник, безликая, крикун): ленты и пряди, кисти с фалангами, зубы, вены, поры, отладочный вид.
#![allow(dead_code)]
use art::prelude::*;
use std::f32::consts::{PI, TAU};

// ---------- ленты, пряди, водоросли, лохмотья ----------
/// Ломаная с плоским или круглым сечением: s — направление ширины, w — полуширина, t — полутолщина (для круглых w=0)
#[derive(Clone)]
pub struct Strip { pub p: Vec<V3>, pub s: Vec<V3>, pub w: Vec<f32>, pub t: Vec<f32>, pub m: u32, a: V3, b: V3, r: f32 }
impl Strip {
    pub fn new(p: Vec<V3>, side: V3, tw: f32, w: &dyn Fn(f32) -> f32, t: &dyn Fn(f32) -> f32, m: u32) -> Strip {
        let n = p.len(); let mut s = vec![]; let mut ws = vec![]; let mut ts = vec![];
        for i in 0..n { let a = p[if i > 0 { i - 1 } else { 0 }]; let b = p[(i + 1).min(n - 1)]; let d = (b - a).norm(); let k = i as f32 / (n - 1) as f32;
            let e = (side - d * side.dot(d)).norm(); let u = d.cross(e); let (sn, cs) = (tw * k).sin_cos(); s.push((e * cs + u * sn).norm()); ws.push(w(k)); ts.push(t(k)); }
        let (a, b) = (p[0], p[n - 1]); let mut r = 0.0f32; for i in 0..n { r = r.max(cap(p[i], a, b + v(0., -1e-4, 0.), 0.0) + ws[i] + ts[i]); }
        Strip { p, s, w: ws, t: ts, m, a, b: b + v(0., -1e-4, 0.), r }
    }
    #[inline] pub fn d(&self, q: V3, far: f32) -> f32 {
        let b = cap(q, self.a, self.b, self.r); if b > far { return b; } let mut d = 1e9f32;
        for i in 0..self.p.len() - 1 { let a = self.p[i]; let ba = self.p[i + 1] - a; let pa = q - a; let h = sat(pa.dot(ba) / ba.dot(ba).max(1e-9)); let e = pa - ba * h;
            let w = mix(self.w[i], self.w[i + 1], h); let t = mix(self.t[i], self.t[i + 1], h);
            let l = if w < 1e-5 { e.len() } else { let s = self.s[i].lerp(self.s[i + 1], h); let x = e.dot(s); let o = (x.abs() - w).max(0.0); (e.dot(e) - x * x + o * o).max(0.0).sqrt() }; d = d.min(l - t); }
        d
    }
}
#[derive(Clone, Default)]
pub struct Strips { pub v: Vec<Strip>, c: V3, r: f32 }
impl Strips {
    pub fn new(v: Vec<Strip>) -> Strips { let mut c = vs(0.0); let mut n = 0.0; for s in &v { for p in &s.p { c += *p; n += 1.0; } } let c = c / f32::max(n, 1.0); let mut r = 0.0f32; for s in &v { for (i, p) in s.p.iter().enumerate() { r = r.max((*p - c).len() + s.w[i] + s.t[i]); } } Strips { v, c, r } }
    pub fn map(&self, p: V3, r: &mut D) { if self.v.is_empty() { return; } let b = (p - self.c).len() - self.r; if b >= r.d { return; } if b > 0.17 { r.add(b, self.v[0].m); return; }
        for s in &self.v { let d = s.d(p, r.d.min(0.17)); r.add(d * 0.95, s.m); } }
}
/// Прядь, прилипшая к поверхности: стекает вниз по f (расстояние до тела), с провала повисает
pub fn cling(f: &dyn Fn(V3) -> f32, a: V3, dir: V3, len: f32, n: usize, off: f32, wob: f32, grav: f32, seed: f32) -> Vec<V3> {
    let st = len / n as f32; let mut p = a; let mut u = dir.norm(); let mut o = vec![];
    let g = |p: V3| { let e = 0.003; let b = f(p); v(f(p + v(e, 0., 0.)) - b, f(p + v(0., e, 0.)) - b, f(p + v(0., 0., e)) - b).norm() };
    for i in 0..=n { for _ in 0..3 { let d = f(p); if d < off + 0.6 * st { let q = g(p); p = p - q * (d - off); } } let d = f(p); if d < off + 0.6 * st { let q = g(p); u = (u - q * u.dot(q)).norm(); }
        o.push(p); let k = i as f32 * 0.7 + seed * 13.0; let w = v(noise(v(k, seed, 1.0)) - 0.5, 0.0, noise(v(k, seed, 9.0)) - 0.5) * 2.0 * wob; let gv = if d > off + 0.8 * st { grav + 0.9 } else { grav }; u = (u + v(0., -gv, 0.) + w).norm(); p = p + u * st; }
    o
}
/// Свободно висящая прядь: качание sw растёт к концу
pub fn hang(a: V3, len: f32, n: usize, sw: V3, wob: f32, seed: f32) -> Vec<V3> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; let k = t * len * 9.0 + seed * 7.0; a + v(0., -len * t, 0.) + sw * (t * t) + v(noise(v(k, seed, 2.0)) - 0.5, 0.0, noise(v(k, seed, 5.0)) - 0.5) * (2.0 * wob * t.sqrt() * len) }).collect()
}

// ---------- кости ----------
/// Кость кисти: пальцы вдоль dir, ладонь смотрит в palm
pub fn aim(o: V3, dir: V3, palm: V3, sg: f32) -> Bone { let y = -dir.norm(); let pm = (palm - y * palm.dot(y)).norm(); let x = pm * -sg; Bone { o, x, y, z: x.cross(y) } }
#[derive(Clone, Copy)]
pub struct Hd { pub curl: [f32; 4], pub spread: f32, pub len: f32, pub fat: f32, /// большой палец: сгиб, отведение
    pub tc: f32, pub ts: f32, /// длина когтя, м
    pub nail: f32, pub sz: f32, /// костлявость суставов
    pub kn: f32 }
impl Default for Hd { fn default() -> Self { Hd { curl: [0.28, 0.32, 0.36, 0.40], spread: 0.05, len: 1.0, fat: 1.0, tc: 0.25, ts: 0.55, nail: 0.0, sz: 1.0, kn: 1.0 } } }
/// Кисть (пальцы вдоль -y, большой к +z, ладонь внутрь): (кожа, ногти)
pub fn hand2(q: V3, sg: f32, h: &Hd) -> (f32, f32) {
    let q = v(q.x * -sg, q.y, q.z) / h.sz; let rb = 0.085 + 0.095 * h.len + h.nail; let b = (q - v(0.01, -0.05 - 0.04 * h.len, 0.)).len() - rb; if b > 0.09 { return (b * h.sz, 9.0); }
    let f = h.fat; let mut nl = 9.0f32; let ex = v(1., 0., 0.);
    let mut d = bx(q, v(0.0, -0.050, -0.001), v(0.0135 * f, 0.047, 0.0375 * (0.5 + 0.5 * f)), 0.0125); d = smin(d, cone(q, v(0., 0.03, 0.), v(0., -0.015, 0.), 0.023 * f, 0.024 * f), 0.02);
    d = smin(d, ell(q, v(0.008, -0.038, 0.028), v(0.015, 0.034, 0.017) * f), 0.014); d = smin(d, ell(q, v(0.007, -0.05, -0.026), v(0.012, 0.036, 0.013) * f), 0.012);
    let ln = [0.076, 0.086, 0.079, 0.062]; let rr = [0.0092, 0.0095, 0.0090, 0.0080];
    for i in 0..4 { let z = 0.0295 - 0.0196 * i as f32; let l = ln[i] * h.len; let sp = (1.35 - i as f32) * h.spread; let d0 = v(0., -sp.cos(), sp.sin()); let c = h.curl[i]; let dr = |a: f32| d0 * a.cos() + ex * a.sin();
        let (c1, c2, c3) = (c * 1.15, c * 2.5, c * 3.3); let a0 = v(0.0, -0.092 + 0.004 * (i as f32 - 1.4).abs(), z); let a1 = a0 + dr(c1) * (l * 0.47); let a2 = a1 + dr(c2) * (l * 0.30); let a3 = a2 + dr(c3) * (l * 0.22); let r = rr[i] * f;
        let k = 1.0 + 0.16 * h.kn; let mut g = cone(q, a0, a1, r * 1.05, r * 0.93); g = smin(g, cone(q, a1, a2, r * 0.95, r * 0.84), 0.003); g = smin(g, cone(q, a2, a3, r * 0.84, r * 0.68), 0.003);
        g = smin(g, sph(q, a1 - dr(c1 + 1.57) * 0.0012, r * k * 0.97), 0.005); g = smin(g, sph(q, a2 - dr(c2 + 1.57) * 0.0010, r * k * 0.88), 0.004); d = smin(d, sph(q, a0 - ex * 0.003, r * k * 1.06), 0.010); d = smin(d, g, 0.009);
        d = smin(d, cap(q, v(-0.0125 * f, -0.02, z * 0.45), a0 - ex * 0.007 * f, 0.0026 + 0.001 * h.kn), 0.007);
        // ноготь или коготь
        let dn = dr(c3 - 0.0); let up = -dr(c3 + 1.57); let e = q - (a3 - dn * 0.004 + up * r * 0.42); let ne = ell(v(e.dot(dn), e.dot(up), (e - dn * e.dot(dn) - up * e.dot(up)).len()), vs(0.0), v(0.0068, 0.0026, 0.0055 * f)); nl = nl.min(ne);
        if h.nail > 0.0 { let b1 = a3 + dr(c3 + 0.15) * (h.nail * 0.5); let b2 = b1 + dr(c3 + 0.55) * (h.nail * 0.5); nl = nl.min(cone(q, a3, b1, r * 0.55, r * 0.40)).min(cone(q, b1, b2, r * 0.40, 0.0008)); } }
    let td = v(0.25, -(h.ts).cos(), (h.ts).sin()).norm(); let t0 = v(0.005, -0.020, 0.026); let t1 = t0 + td * 0.042 * (0.6 + 0.4 * h.len); let td2 = (td + v(0.7 * h.tc, -0.25, -0.35 * h.tc)).norm(); let t2 = t1 + td2 * 0.031 * h.len; let td3 = (td2 + v(0.6 * h.tc, -0.2, -0.3 * h.tc)).norm(); let t3 = t2 + td3 * 0.022 * h.len;
    d = smin(d, cone(q, t0, t1, 0.0135 * f, 0.0112 * f), 0.013); d = smin(d, cone(q, t1, t2, 0.0112 * f, 0.0098 * f), 0.004); d = smin(d, cone(q, t2, t3, 0.0098 * f, 0.0074 * f), 0.004);
    if h.nail > 0.0 { nl = nl.min(cone(q, t3, t3 + td3 * h.nail * 0.8, 0.005, 0.0008)); } else { nl = nl.min(ell(q - t3 + v(0.006, 0.0, 0.0), vs(0.0), v(0.003, 0.007, 0.006))); }
    (d * h.sz, nl * h.sz)
}

// ---------- зубы ----------
/// Человеческий зубной ряд по дуге: c — центр дуги, a — полуширина (x), b — глубина (z вперёд), n — число зубов, dir +1 растут вверх
pub fn teeth_row(q: V3, c: V3, a: f32, b: f32, n: i32, len: f32, dir: f32, seed: i32, bad: f32) -> f32 {
    let p = q - c; let bb = v(p.x, p.y - dir * len * 0.5, p.z).len() - a.max(b) - len; if bb > 0.3 { return bb; }
    let st = PI * 0.96 / n as f32; let an = (p.x / a).atan2(p.z / b); let hf = (n - 1) as f32 * 0.5; let id = (an / st + hf).round().max(0.0).min((n - 1) as f32); let mut d = 9.0f32;
    let i2 = if an / st + hf > id { id + 1.0 } else { id - 1.0 };
    for k in [id, i2] { if k < 0.0 || k > (n - 1) as f32 { continue; } let (r1, r2, r3) = (h3(k as i32, seed, 3), h3(k as i32, seed, 8), h3(k as i32, seed, 15)); if r3 < bad * 0.30 { continue; }
        let t = (k - hf) * st; let ce = v(a * t.sin(), 0.0, b * t.cos()); let tn = v(a * t.cos(), 0.0, -b * t.sin()); let w = tn.len() * st * 0.5; let tn = tn.norm(); let nn = v(-tn.z, 0.0, tn.x); let nn = if nn.z < 0.0 { -nn } else { nn };
        let l = p - ce; let tilt = (r1 - 0.5) * 0.7 * bad; let mut e = v(l.dot(tn), l.y * dir, l.dot(nn)); e.x += e.y * tilt; e.z += e.y * (r2 - 0.5) * 0.5 * bad; let ln = len * (1.0 - 0.45 * bad * r2); let side = (t.abs() / 1.5).powi(2);
        let tp = 1.0 - 0.22 * ss(ln * 0.4, -0.2 * ln, e.y); let wx = w * (0.93 - 0.10 * bad * r1); let mut g = bx(v(e.x / tp, e.y, e.z), v(0.0, ln * 0.40, 0.0), v(wx, ln * 0.60, (0.045 + 0.05 * side) * (w / 0.05).min(1.4)), wx * 0.55);
        if r3 > 1.0 - bad * 0.35 { g = smax(g, e.y - ln * (0.45 + 0.4 * r1) - e.x * 1.4, 0.01); } d = d.min(g * 0.9); }
    d
}
/// Кольцо клыков. Ось z — наружу. lean 0 — остриём к центру, 1 — вперёд, на зрителя
pub fn fang_ring(p: V3, r: f32, n: i32, len: f32, lean: f32, th: f32, seed: i32) -> f32 {
    let b = (p.x * p.x + p.y * p.y).sqrt() - r; let b = (b.max(0.0).powi(2) + (p.z.abs() - len).max(0.0).powi(2)).sqrt() - th; if b > 0.25 { return b; }
    let st = TAU / n as f32; let a = p.y.atan2(p.x); let id = (a / st).floor() as i32; let mut d = 9.0f32;
    for k in [id, id + 1] { let kk = k.rem_euclid(n); let (r1, r2, r3) = (h3(kk, seed, 1), h3(kk, seed, 2), h3(kk, seed, 4)); let t = (k as f32 + (r1 - 0.5) * 0.45) * st; let (s, c) = t.sin_cos(); let q = v(p.x * c + p.y * s, -p.x * s + p.y * c, p.z);
        let l = len * (0.62 + 0.55 * r2); let le = lean * 1.5708 + (r3 - 0.5) * 0.35; let (ls, lc) = le.sin_cos(); let b0 = v(r + 0.02, 0.0, 0.0); let m = v(r - l * 0.5 * (lc * 0.75), (r3 - 0.5) * l * 0.10, l * 0.55 * (ls + 0.12)); let e = v(r - l * lc, (r3 - 0.5) * l * 0.28, l * ls * 0.92); let w = th * (0.8 + 0.45 * r1);
        let m2 = m.lerp(e, 0.5) + v(0.0, 0.0, -l * 0.05); d = d.min(smin(smin(cone(q, b0, m, w * 1.25, w * 0.82), cone(q, m, m2, w * 0.82, w * 0.46), w * 0.2), cone(q, m2, e, w * 0.46, w * 0.04), w * 0.15)); }
    d
}

// ---------- кожа ----------
/// ветвящиеся сосуды 0..1 (p в метрах, k — частота)
pub fn vein(p: V3, k: f32) -> f32 { let w = v(fbm(p * k * 0.9 + vs(3.0), 2) - 0.5, fbm(p * k * 0.9 + vs(17.0), 2) - 0.5, fbm(p * k * 0.9 + vs(31.0), 2) - 0.5); let q = p * k + w * 2.2; let a = 1.0 - (noise(q) * 2.0 - 1.0).abs(); let b = 1.0 - (noise(q * 2.3 + vs(5.0)) * 2.0 - 1.0).abs(); sat(ss(0.90, 0.995, a) + 0.6 * ss(0.93, 0.995, b) * ss(0.5, 0.9, a)) }
/// ямки-поры, глубина 0..1
pub fn pore(p: V3, k: f32) -> f32 { let c = cell(p * k); ss(0.34, 0.05, c.0) }
/// мокрые складки ткани: острые гребни (м)
pub fn folds(q: V3, f: V3, k: f32) -> f32 { let w = noise(q * 4.0 + vs(2.0)); let a = ridge(v(q.x * f.x + w * 1.4, q.y * f.y, q.z * f.z + w), 2); let a = (a - 0.32).max(0.0); -(a * a * 1.7 + a * 0.35) * k }

// ---------- отладка ----------
/// `v <клип> <кадр> [yaw] [y] [размер, м] [x] [z] [px] [pitch]` — любой ракурс крупно, свет как в игре; остальное — обычный run
pub fn go(name: &str, clips: Vec<Clip>) {
    let a: Vec<String> = std::env::args().skip(1).collect(); if a.get(0).map(|s| s.as_str()) != Some("v") { run(name, clips); return; }
    let f = |i: usize, d: f32| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d); let c = clips.iter().find(|c| Some(c.name) == a.get(1).map(|s| s.as_str())).unwrap(); let px = f(8, 640.0) as usize;
    let cm = Cam::close(v(f(6, 0.0), f(4, 1.0), f(7, 0.0)), f(5, 2.1), 3.0, px, px).turn(f(3, 0.0), f(9, 0.0)); let fr = render(&*(c.make)(f(2, 0.0) / c.n as f32), &cm, 2); let bg = v(0.012, 0.013, 0.014);
    let mut o = Img::new(px * 2, px, [0, 0, 0, 255]); o.blit(&fr.lit([1.0, 0.45, 0.25], bg), 0, 0); o.blit(&fr.lit([0.12, 0.35, 0.9], bg), px, 0); let p = format!("out/{name}/v.png"); o.save(&p); println!("{p}");
}

// ---------- общие куски одежды подменышей ----------
/// знаковое расстояние до треугольника на плоскости (внутри минус)
pub fn tri2(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let e = |p: (f32, f32), a: (f32, f32), b: (f32, f32)| { let (px, py) = (p.0 - a.0, p.1 - a.1); let (bx, by) = (b.0 - a.0, b.1 - a.1); let h = sat((px * bx + py * by) / (bx * bx + by * by)); let (dx, dy) = (px - bx * h, py - by * h); ((dx * dx + dy * dy).sqrt(), px * by - py * bx) };
    let (d1, s1) = e(p, a, b); let (d2, s2) = e(p, b, c); let (d3, s3) = e(p, c, a); let d = d1.min(d2).min(d3); if (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0) { -d } else { d }
}
pub fn el2(x: f32, y: f32, a: f32, b: f32) -> f32 { let (u, w) = (x / a, y / b); let k = (u * u + w * w).sqrt(); if k < 0.05 { return -a.min(b); } let g = ((u / a).powi(2) + (w / b).powi(2)).sqrt(); k * (k - 1.0) / g }
/// ботинок/туфля в кости стопы: (верх, подошва). heel — каблук, top — высота голенища по кости голени k
pub fn shoe(q: V3, k: V3, shin: f32, l: f32, heel: f32, top: f32, thick: f32) -> (f32, f32) {
    if (q - v(0., 0.0, 0.05)).len() > 0.50 { let b = (q - v(0., 0.0, 0.05)).len() - 0.40; return (b, b); } let q = q / l;
    let mut d = ell(q, v(0., -0.045, 0.085), v(0.047 + thick, 0.036 + thick * 0.6, 0.105)); d = smin(d, ell(q, v(0., -0.022, -0.022), v(0.040 + thick, 0.052, 0.055 + thick)), 0.05); d = smin(d, cone(q, v(0., 0.00, -0.008), v(0., -0.035, 0.05), 0.042 + thick, 0.036 + thick), 0.04);
    if top > 0.0 { d = smin(d, cone(k, v(0., -shin + top, -0.004), v(0., -shin, 0.0), 0.050 * l + thick, 0.043 * l + thick) / l, 0.03); d = smax(d, (k.y + shin - top) / l, 0.006); }
    d = smax(d, -(q.y + 0.078), 0.008); let s = smax(ell(v(q.x, 0.0, q.z), v(0., 0., 0.045), v(0.050 + thick, 1.0, 0.152 + thick)), (q.y + 0.078).abs() - 0.0075 - heel * ss(0.0, -0.03, q.z), 0.004); (d * l, s * l)
}
/// координата ткани: на рукавах — по кости руки, иначе по тазу (узор не «плавает» при ходьбе)
pub fn cloth_loc(s: &Skel, p: V3, w: f32) -> V3 { for i in 0..2 { let k = 3.0 + i as f32; if cap(p, s.farm[i].o, s.hand[i].o, w) < 0.0 { return s.farm[i].l(p) + v(k, 1.0, 0.0); } if cap(p, s.uarm[i].o.lerp(s.farm[i].o, 0.30), s.farm[i].o, w) < 0.0 { return s.uarm[i].l(p) + v(k, 0.0, 0.0); } } s.pelvis.l(p) }
