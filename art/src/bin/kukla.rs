//! Кукла: фарфоровая марионетка 1.35 м. walk — 12 застывших поз, scare — лицо раскалывается на осколки.
use art::prelude::*;
#[path = "../shared/dem3.rs"] mod d3; use d3::*;
use std::f32::consts::{PI, TAU};
const PO: u32 = 40; const EY: u32 = 41; const TE: u32 = 42; const GU: u32 = 43; const HR: u32 = 44; const JO: u32 = 45; const DR: u32 = 46; const LA: u32 = 47; const RI: u32 = 48; const SH: u32 = 49; const ST: u32 = 50; const IN: u32 = 51; const SO: u32 = 52;
const HK: f32 = 0.132; const EX: f32 = 0.275; const TH: f32 = 0.075;
// ---------------------------------------------------------------- лицо
/// сплошная форма головы без отверстий
fn solid(q: V3) -> f32 {
    let m = q.mx(); let mut d = ell(q, v(0., 0.22, -0.10), v(0.70, 0.78, 0.78)); d = smin(d, ell(q, v(0., -0.24, 0.12), v(0.55, 0.62, 0.57)), 0.20);
    d = smin(d, ell(m, v(0.285, -0.28, 0.42), v(0.235, 0.22, 0.225)), 0.16); d = smin(d, sph(q, v(0., -0.72, 0.47), 0.145), 0.18); d = smin(d, ell(m, v(0.25, 0.27, 0.56), v(0.24, 0.10, 0.10)), 0.18);
    d = smax(d, -ell(m, v(EX, 0.03, 0.78), v(0.20, 0.145, 0.14)), 0.10); d = smin(d, cone(q, v(0., 0.10, 0.64), v(0., -0.13, 0.735), 0.035, 0.055), 0.10); d = smin(d, ell(m, v(0.045, -0.165, 0.70), v(0.040, 0.032, 0.045)), 0.04);
    d = smin(d, ell(m, v(0.052, -0.425 - 0.12 * m.x, 0.665), v(0.085, 0.034, 0.045)), 0.03); d = smin(d, ell(q, v(0., -0.500, 0.655), v(0.092, 0.042, 0.048)), 0.03); smax(d, -ell(q, v(0., -0.462 + 0.5 * q.x * q.x, 0.74), v(0.135, 0.008, 0.07)), 0.012)
}
fn warp(q: V3) -> V3 { q + v(noise(q * 5.0) - 0.5, noise(q * 5.0 + vs(7.0)) - 0.5, noise(q * 5.0 + vs(13.0)) - 0.5) * 0.16 }
/// дыра на месте выпавшего глаза
fn hole(q: V3) -> f32 { let p = q - v(-0.285, 0.075, 0.55); let a = p.y.atan2(p.x); let r = 0.205 + 0.055 * (a * 3.0 + 0.6).sin() + 0.045 * (a * 7.0 + 1.0).sin() + 0.08 * bell(a, 1.9, 0.5); (p.x * p.x + p.y * p.y).sqrt() - r + if q.z < 0.1 { 1.0 } else { 0.0 } }
/// трещины 0..1
fn crack(q: V3) -> f32 { let w = warp(q); let c = cell(w * 2.6 + v(5.1, 2.4, 8.2)); let h = (q - v(-0.285, 0.075, 0.60)).len(); let mk = ss(0.95, 0.35, h) + 0.8 * ss(0.55, 0.70, noise(q * 2.3 + vs(4.0))); let c2 = cell(w * 6.0); ss(0.040, 0.012, c.1) * sat(mk) + 0.6 * ss(0.06, 0.02, c2.1) * ss(0.42, 0.24, h) }
/// оболочка лица: фарфор с дырами глаз и рта; d — расстояние
fn shell(q: V3) -> f32 {
    let s = solid(q); if s > 0.15 { return s; } let m = q.mx(); let mut d = s.max(-(s + TH)); let e = v(m.x - EX, m.y - 0.03, m.z - 0.70); let e = e.rotz(-0.10); let eh = ell(e, vs(0.0), v(0.150, 0.105, 0.40));
    d = if q.x > 0.0 { smax(d, -eh, 0.02) } else { d.max(-hole(q) * 0.7) }; if d < 0.03 { d + 0.010 * crack(q) } else { d }
}
const JB: V3 = v(0., -0.845, 0.55);
fn jawbox(q: V3) -> f32 { bx(q, JB, v(0.205 - 0.05 * sat((-q.y - 0.5) * 1.5), 0.378, 0.62), 0.01) }
/// целая голова в единицах головы: jo — отпавшая челюсть
fn head(q: V3, jo: f32) -> D {
    let b = q.len() - 1.35 - jo * 0.5; if b > 0.6 { return D { d: b, m: PO }; } let mut r = D::new(); let m = q.mx();
    r.add(smax(shell(q), -(jawbox(q) - 0.010), 0.012), PO); let qj = q + v(0., jo * 0.52, -jo * 0.06); r.add(smax(shell(qj), jawbox(qj) + 0.006, 0.012), PO);
    let c = v(EX, 0.03, 0.50); if q.x > 0.0 { r.add(sph(q, c, 0.178), EY); let e = v(q.x - EX, q.y - 0.03, q.z - 0.70).rotz(-0.10); let lid = smax(sph(q, c, 0.206), -ell(e, vs(0.0), v(0.150, 0.105, 0.40)), 0.012); r.adds(lid, PO, 0.02); }
    // внутри: чернота и иглы зубов
    r.add(ell(q, v(0., 0.0, -0.12), v(0.50, 0.70, 0.45)), IN); if jo > 0.08 { r.add(teeth(q, v(0., 0., 0.28), 0.23, 0.33, -0.40, -0.40 - 0.13 - 0.16 * jo, 0.17, 1.3, 0.022, 5), TE); r.add(teeth(q, v(0., 0., 0.26), 0.20, 0.31, -0.62 - jo * 0.52, -0.46 - jo * 0.40, 0.17, 1.2, 0.020, 9), TE); r.add(cone3(q, v(0., -0.46, 0.05), v(0., -0.70 - 0.4 * jo, 0.36), 0.10, 0.10, 0.07), GU); }
    // глаз на проволоке
    let _ = m; let e0 = v(-0.27, -0.02, 0.60); let e1 = v(-0.33, -0.12, 0.80); let e2 = v(-0.335, -0.40, 0.80); r.add(bez(q, e0, e1, e2, 0.014, 0.014), JO); r.add(sph(q, v(-0.335, -0.52, 0.80), 0.150), EY); r
}
fn eye_col(n: V3, g: V3, q: V3) -> Surf { let k = n.dot(g.norm()); let ir = rgb(0x7f949a); let an = n.y.atan2(n.x); let c = if k > 0.982 { vs(0.004) } else if k > 0.845 { ir * (0.40 + 0.8 * noise(v(an * 9.0, k * 12.0, 0.0))) * (0.20 + 0.80 * ss(0.845, 0.89, k)) } else { rgb(0xb9b2a2) * (0.72 + 0.28 * ss(0.3, 0.75, k)) }; let c = c.lerp(rgb(0x3a1512), 0.6 * veins(q, 7.0) * ss(0.75, 0.5, k)); Surf::new(c).spec(1.3, 90.0) }
/// роспись и грязь фарфора; q — единицы головы (в покое), in — глубина внутрь
fn face_paint(q: V3, depth: f32) -> Surf {
    let a = q.mx(); if depth < -0.018 { return Surf::new(rgb(0x2a201a).lerp(rgb(0x8b8376), ss(-0.05, -0.02, depth)) * 0.6).spec(0.05, 8.0); }
    let n1 = fbm(q * 3.0, 4); let n2 = fbm(q * 9.0 + vs(3.0), 3); let mut c = rgb(0xd9d0c1) * (0.80 + 0.28 * n1);
    // румянец кругами
    let bl = v((a.x - 0.375) / 0.21, (q.y + 0.27) / 0.19, 0.0).len(); let fade = 0.55 + 0.45 * ss(0.35, 0.55, n2); c = c.lerp(rgb(0xb0453c), 0.72 * ss(1.0, 0.25, bl) * fade * ss(0.0, 0.2, q.z));
    // губы сердечком
    let u = (q.y + 0.425 + 0.10 * a.x + 0.25 * (a.x - 0.05).abs()) / 0.045; let lo = v(q.x / 0.115, (q.y + 0.505) / 0.050, 0.0).len(); let lip = (ss(1.15, 0.85, u.abs()) * ss(0.155, 0.13, a.x)).max(ss(1.1, 0.9, lo)) * ss(0.4, 0.5, q.z); c = c.lerp(rgb(0x6d1014), 0.92 * lip * (0.7 + 0.3 * ss(0.3, 0.5, n2)));
    // трещина-улыбка от уголков рта к ушам и щели челюсти
    let sy = -0.462 + 0.75 * a.x * a.x + 0.015 * (a.x * 40.0).sin(); let smi = ss(0.016, 0.006, (q.y - sy).abs()) * ss(0.12, 0.16, a.x) * ss(0.56, 0.50, a.x) * ss(0.1, 0.3, q.z); c = c.lerp(rgb(0x0f0707), 0.95 * smi); let js = ss(0.030, 0.008, jawbox(q).abs()) * ss(-0.45, -0.50, q.y) * ss(0.0, 0.2, q.z); c = c.lerp(rgb(0x17100d), 0.85 * js);
    // тени, ресницы и брови кистью
    let e = v(q.x - EX * q.x.signum(), q.y - 0.03, 0.0); let er = v(e.x / 0.215, e.y / 0.165, 0.0).len(); c = c.lerp(rgb(0x2a1b1f), 0.80 * ss(1.55, 0.85, er + 0.25 * (n2 - 0.5)) * ss(0.2, 0.4, q.z));
    let ea = e.y.atan2(e.x * q.x.signum()); let lash = ss(0.35, 0.75, (ea * 9.0).sin()) * ss(0.20, 0.17, e.len()) * ss(0.125, 0.14, e.len()); let lash = lash * if e.y > 0.03 { 1.0 } else if e.y < -0.05 { 0.8 } else { 0.0 }; if q.x > 0.0 { c = c.lerp(rgb(0x17110f), 0.9 * lash * ss(0.3, 0.45, q.z)); let rim = ss(1.30, 1.05, v(e.x / 0.150, e.y / 0.105, 0.0).len()); c = c.lerp(rgb(0x120c0b), 0.9 * rim); }
    let by = 0.285 + 0.055 * (1.0 - ((a.x - 0.27) / 0.18).powi(2)); let br = ss(0.022, 0.010, (q.y - by).abs()) * ss(0.46, 0.40, a.x) * ss(0.09, 0.14, a.x); c = c.lerp(rgb(0x2c1a12), 0.85 * br * ss(0.2, 0.35, q.z));
    // грязь, кракелюр, трещины, чёрные слёзы
    c = c.lerp(rgb(0x4a3a2a), sat(0.62 * ss(0.48, 0.76, n2) + 0.5 * ss(-0.55, -0.95, q.y))); let fine = cell(warp(q) * 11.0).1; c = c * (1.0 - 0.28 * ss(0.07, 0.02, fine)); let cr = crack(q); c = c.lerp(rgb(0x0d0807), 0.95 * sat(cr * 1.4));
    let h = hole(q); c = c.lerp(rgb(0x140d0b), 0.75 * ss(0.06, 0.0, h) * ss(0.2, 0.3, q.z)); let te = ss(0.05, 0.015, (q.x - 0.30 - 0.03 * noise(v(q.y * 6.0, 0., 0.))).abs()) * ss(0.0, -0.10, q.y) * ss(-0.75, -0.35, q.y) * ss(0.3, 0.5, q.z); let tl = ss(0.10, 0.03, (q.x + 0.26 + 0.05 * noise(v(q.y * 7.0, 3., 0.))).abs()) * ss(0.0, -0.10, q.y) * ss(-0.85, -0.45, q.y) * ss(0.3, 0.5, q.z);
    c = c.lerp(rgb(0x0c0808), 0.85 * te.max(tl * 0.8)); Surf::new(c).spec(0.85 * (1.0 - 0.6 * ss(0.5, 0.75, n2)), 48.0).sss(0.12)
}
fn tooth_col(q: V3, dp: f32) -> Surf { Surf::new(rgb(0xb4aa90).lerp(rgb(0x3a2618), 0.75 * ss(0.42, 0.74, fbm(q * 8.0, 3))) * dp).spec(0.7, 40.0) }
fn flesh_col(q: V3, dp: f32) -> Surf { Surf::new(rgb(0x381113).lerp(rgb(0x080203), sat(1.15 - dp)) * (0.35 + 1.0 * fbm(q * 10.0, 3))).spec(0.9, 30.0) }
// ---------------------------------------------------------------- волосы
#[derive(Clone, Copy)] struct Curl { b: Bone, l: f32, r: f32, t: f32, w: f32, ph: f32 }
impl Curl { fn put(&self, p: V3, r: &mut D) { let q = self.b.l(p); let bd = cap(q, vs(0.0), v(0., -self.l, 0.), self.r + self.t * 1.4); if bd > r.d { return; } if bd > FAR { r.add(bd, HR); return; } let h = sat(-q.y / self.l); let rr = self.r * (0.50 + 0.45 * h) * ss(1.05, 0.88, h); let a = q.y * self.w + self.ph; let mut d = 1e9f32; for k in 0..2 { let a = a + PI * k as f32; let c = v(rr * a.cos(), 0.0, rr * a.sin()); let u = v(q.x - c.x, (q.y + h * self.l) * 0.8, q.z - c.z); d = d.min(u.len() - self.t * (1.0 - 0.45 * h)); } let core = cone(q, vs(0.0), v(0., -self.l * 0.93, 0.), self.r * 0.75, self.r * 0.55); d = smin(d, core, 0.006); let s = 0.0022 * (noise(v(q.x.atan2(q.z) * 7.0, q.y * 70.0 + q.x.atan2(q.z) * 3.0, self.ph)) - 0.5); r.add((d + s) * 0.6, HR); } }
fn cap_hair(q: V3) -> f32 { let sh = ell(q, v(0., 0.27, -0.14), v(0.775, 0.80, 0.83)); let cut = ell(q, v(0., -0.36, 0.86), v(0.60, 0.94, 0.80)); let part = 0.05 * ss(0.035, 0.0, q.x.abs()) * ss(-0.3, 0.2, q.y); let an = (q.x.abs() * 0.9 + 0.1).atan2(q.y + 0.4); let s = noise(v(an * 14.0, q.z * 3.0 + q.x.signum() * 5.0, 3.0)) * 0.6 + noise(v(an * 34.0, q.z * 5.0, 9.0)) * 0.4; let bald = 0.09 * ss(0.66, 0.84, noise(q * 3.0 + vs(1.5)) + 0.25 * (s - 0.5)); smax(smax(sh, -cut, 0.05), -(q.y + 0.45), 0.1) + part + (s - 0.5) * 0.075 + bald }
// ---------------------------------------------------------------- фигура
struct Kuk { b: Body, s: Skel, jo: f32, hands: Vec<Hand>, curls: Vec<Curl>, cords: Vec<Chain>, sk: Bone, seed: f32, gaze: V3, split: f32, sh: Vec<Bone>, head_only: bool }
impl Kuk {
    fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / HK }
    /// юбка: колокол вдоль оси sk + чехлы на бёдрах; возвращает (расстояние, доля длины k, угол)
    fn skirt(&self, p: V3) -> (f32, f32, f32) {
        let e = self.sk.l(p); let l = 0.285; let k = sat((0.07 - e.y) / (l + 0.07)); let an = e.x.atan2(e.z); let r0 = (e.x * e.x + e.z * e.z).sqrt(); let tr = (k * 3.0).min(2.999); let t = tr.fract();
        let rad = 0.078 + 0.125 * k.powf(0.8) + 0.016 * t * ss(0.0, 0.3, k); let fold = (an * 11.0 + 2.5 * noise(v(an * 1.5, tr.floor() * 3.0, self.seed)) + tr.floor() * 1.7).sin(); let rad = rad + fold * (0.004 + 0.017 * k * (0.4 + 0.6 * t)) + 0.004 * (an * 37.0 + tr.floor()).sin() * t;
        let mut d = r0 - rad; for i in 0..2 { let a = self.s.thigh[i].o; let kn = self.s.thigh[i].w(v(0., -self.b.thigh * 0.80, 0.02)); d = smin(d, cone(p, a, kn, 0.075, 0.082) + 0.006 * fold, 0.07); }
        let te = noise(v(an * 2.6 + self.seed, 1.0, 5.0)); let hem = l + 0.010 * (an * 26.0).sin().abs() - 0.075 * ss(0.55, 0.85, te) - 0.018 * noise(v(an * 14.0, 3.0, self.seed)); let d2 = d; d = smax(d.max(-(d + 0.007 + 0.05 * (1.0 - k))), -(e.y + hem) , 0.004).max(e.y - 0.075);
        let ho = noise(v(an * 6.0, e.y * 22.0, self.seed + 3.0)); if d2.abs() < 0.03 { d = d.max((ho - 0.82) * 0.06); } (d * 0.62, k, an)
    }
    fn bodice(&self, p: V3) -> D {
        let mut r = D::new(); let c = self.s.chest.l(p); let e = self.s.pelvis.l(p); let s = self.s.spine.l(p); let mut d = ell(c, v(0., -0.005, 0.0), v(0.094, 0.115, 0.070)); d = smin(d, cap(c, v(-0.070, 0.082, -0.008), v(0.070, 0.082, -0.008), 0.030), 0.04); d = smin(d, ell(s, v(0., 0.02, 0.0), v(0.074, 0.10, 0.060)), 0.05); d = smin(d, ell(e, v(0., 0.02, 0.), v(0.082, 0.07, 0.066)), 0.05);
        if d < 0.03 { let f = ridge(v(c.x * 16.0 + c.y * 9.0, c.y * 26.0, c.z * 14.0), 2); d -= 0.0045 * (f - 0.4).max(0.0); let ax = c.x.abs(); if c.z > 0.0 { d -= 0.005 * ss(0.006, 0.0, (ax - 0.020 - 0.012 * sat(c.y * 10.0)).abs() - 0.004) * (0.7 + 0.3 * (c.y * 330.0).sin()); d -= 0.005 * ss(0.0065, 0.004, v(c.x, (c.y * 34.0).fract().abs() / 34.0 - 0.0147, 0.0).len()); } }
        r.add(d * 0.9, DR);
        // воротник-рюш
        let n = self.s.neck.l(p); let an = n.x.atan2(n.z); let rr = (n.x * n.x + n.z * n.z).sqrt(); let w = 0.007 * (an * 15.0).sin(); let co = v(rr - 0.052 - 0.35 * (n.y - 0.0).max(-0.02), n.y - 0.012 - w, 0.0); let co = (co.x.abs() - 0.024).max(co.y.abs() - 0.0035); r.add(co * 0.5, LA);
        // пояс-лента и бант сбоку
        let l = v(s.x / 0.083, 0.0, s.z / 0.069).len(); let sa = ((l - 1.0) * 0.069).max((s.y + 0.028 - 0.10 * s.x).abs() - 0.021) - 0.003 + 0.003 * noise(v(s.x * 20.0, s.y * 90.0, s.z * 20.0)); r.add(sa * 0.7, RI);
        let bw = s - v(0.055, -0.03, 0.068); let q = bw.mx(); r.add(smin(ell(q.rotz(-0.35), v(0.030, 0.0, 0.004), v(0.032, 0.018, 0.012)), sph(bw, vs(0.0), 0.012), 0.008), RI); r
    }
    fn limbs(&self, p: V3, r: &mut D) {
        let b = &self.b; for i in 0..2 { let u = self.s.uarm[i].l(p); let f = self.s.farm[i].l(p); let bd = (p - self.s.farm[i].o).len() - 0.24; if bd < r.d { if bd > FAR { r.add(bd, PO); } else {
            r.add(cone3(u, v(0., -0.05, 0.), v(0., -b.uarm + 0.028, 0.), 0.021, 0.022, 0.017), PO); r.add(sph(f, vs(0.0), 0.0235), JO); r.add(cone3(f, v(0., -0.028, 0.), v(0., -b.farm + 0.020, 0.), 0.020, 0.023, 0.0145), PO); r.add(sph(f, v(0., -b.farm, 0.), 0.0165), JO);
            // рукав-фонарик и манжета
            let q = v(u.x, u.y + 0.055, u.z); let an = u.x.atan2(u.z); let mut s = ell(q, vs(0.0), v(0.056, 0.072, 0.056)) + 0.0045 * (an * 9.0 + 0.7 * (u.y * 40.0).sin()).sin() * ss(0.07, 0.02, q.y.abs()); s = smax(s, -(u.y + 0.118), 0.008); r.adds(s * 0.8, DR, 0.012); let cu = v((u.x * u.x + u.z * u.z).sqrt() - 0.030 - 0.25 * (-u.y - 0.110).max(0.0), u.y + 0.125 + 0.005 * (an * 11.0).sin(), 0.0); r.add((cu.x.abs() - 0.0025).max(cu.y.abs() - 0.017) * 0.5, LA); } }
            let a = self.s.thigh[i].l(p); let k = self.s.shin[i].l(p); let bd = (p - self.s.shin[i].o).len() - 0.36; if bd < r.d { if bd > FAR { r.add(bd, PO); continue; }
                r.add(cone3(a, v(0., 0., 0.), v(0., -b.thigh + 0.035, 0.), 0.040, 0.037, 0.025), PO); r.add(sph(k, vs(0.0), 0.0315), JO); let up = cone3(k, v(0., -0.036, 0.), v(0., -b.shin + 0.02, 0.), 0.026, 0.033, 0.018); let so = -0.135 - if i == 0 { 0.055 } else { 0.0 }; r.add(up, if k.y < so { ST } else { PO }); r.add(smax(up - 0.003 - 0.0022 * (k.y * 260.0).sin(), k.y - so, 0.004), ST);
                let q = self.s.foot[i].l(p); let q = v(q.x, q.y, q.z); let mut d = ell(q, v(0., -0.052, 0.050), v(0.033, 0.026, 0.066)); d = smin(d, ell(q, v(0., -0.036, -0.012), v(0.028, 0.038, 0.034)), 0.03); d = smax(d, -ell(q, v(0., -0.016, 0.040), v(0.020, 0.026, 0.036)), 0.008); d = smax(d, -(q.y + 0.074), 0.006); r.add(d, SH); let st = v((q.y + 0.030).abs() - 0.0028, (q.z - 0.028).abs() - 0.006, 0.0); r.add(ell(q, v(0., -0.034, 0.028), v(0.030, 0.026, 0.008)).max(-9.0 + st.x), SH); r.add(bx(q, v(0., -0.078, 0.042), v(0.029, 0.007, 0.068), 0.005), SO); r.add(bx(q, v(0., -0.074, -0.022), v(0.022, 0.011, 0.020), 0.004), SO); } }
    }
    /// осколки лица: каждый кусок оболочки уезжает от центра и поворачивается
    fn shards(&self, q: V3) -> D {
        let o = self.split; let mut r = D::new(); let z0 = 0.30 + 0.34 * o; let gr = 0.42 + 0.30 * o; let c = v(0., -0.05, 0.);
        // нутро: мясо и кольца зубов
        let mw = ell(q, c + v(0., 0., z0 + 0.10), v(gr * 0.86, gr * 0.98, 0.62)); let me = smin(ell(q, c + v(0., 0., -0.05), v(0.56, 0.68, 0.55 + 0.05 * o)), { let u = q - c - v(0., 0., z0); let l = (u.x * u.x / (gr * gr) + u.y * u.y / (gr * gr * 1.25)).sqrt(); let a = u.y.atan2(u.x); let q1 = (l - 1.0) * gr; (q1 * q1 + u.z * u.z).sqrt() - 0.095 - 0.018 * (a * 13.0).sin() }, 0.12); let mut me = smax(me, -mw, 0.05); if me < 0.08 { me += 0.03 * (fbm(q * 7.0, 3) - 0.5) + 0.012 * veins(q, 4.0); } r.add(me * 0.8, GU);
        r.add(ell(q, v(0., 0., -0.36), v(0.62, 0.72, 0.32)), IN); if o > 0.05 { for i in 0..6 { let s = 1.0 - 0.145 * i as f32; r.add(ring_teeth(q, c + v(0., 0., z0 + 0.05 - 0.13 * i as f32), gr * 0.95 * s, gr * 1.08 * s, 29 - 3 * i, (0.13 + 0.15 * o) * s, 0.10 * (1.0 - 0.2 * i as f32), 0.026 * s, 60 + i), TE); } }
        for i in 0..10 { let sh = &self.sh[i]; let s = SD[i].0; let bd = (q - sh.o).len() - 0.60; if bd > r.d { continue; } let u0 = sh.l(q); let pq = u0 + s; let mut p0 = -9.0f32; for j in 0..10 { if j == i { continue; } let n = SD[j].0 - s; let l = n.len(); p0 = p0.max(u0.dot(n) / l - l * 0.5); } if p0 - 0.10 > r.d { continue; }
            let wp = warp(pq); let mut pl = -9.0f32; for j in 0..10 { if j == i { continue; } let n = SD[j].0 - s; let l = n.len(); pl = pl.max((wp - s).dot(n) / l - l * 0.5); } let pl = pl + 0.012 + 0.012 * o; if pl * 0.75 > r.d { continue; } let d = shell(pq); r.add(d.max(pl * 0.75).max(-(pq.z - 0.02)), PO + 60 + i as u32); }
        // глазное яблоко остаётся на осколке
        r.add(sph(self.sh[0].l(q) + SD[0].0, v(EX, 0.03, 0.50), 0.178), EY);
        r.d *= 0.9; r
    }
}
/// центры осколков лица и дальность разлёта
const SD: [(V3, f32); 10] = [(v(0.30, 0.10, 0.62), 1.0), (v(-0.34, 0.12, 0.55), 1.1), (v(0.02, 0.52, 0.60), 0.9), (v(0.0, -0.10, 0.76), 1.15), (v(0.36, -0.36, 0.52), 1.15), (v(-0.38, -0.32, 0.50), 1.0), (v(0.05, -0.50, 0.68), 1.2), (v(0.0, -0.80, 0.50), 1.3), (v(0.55, 0.45, 0.25), 0.7), (v(-0.52, 0.50, 0.28), 0.8)];
/// кость осколка i при раскрытии o: l() переводит точку в координаты покоя относительно центра осколка
fn shard(i: usize, o: f32) -> Bone { let (s, k) = SD[i]; let u = h3(i as i32, 4, 9) - 0.5; let w = h3(i as i32, 8, 3) - 0.5; let dir = v(s.x * 1.5, (s.y + 0.05) * 1.35, 0.0); let dir = if i == 3 { v(-0.80, 0.42, 0.0) } else { dir }; let t = dir * (o * (0.55 + 0.35 * u) * k) + v(0., 0., o * (0.42 + 0.35 * w) * k); let ax = s - v(0., -0.05, 0.);
    let r = |q: V3| q.rotx(o * (ax.y * 0.9 + 0.5 * w)).roty(-o * (ax.x * 1.1 + 0.4 * u)).rotz(o * 0.9 * u); let (a, b, c) = (r(v(1., 0., 0.)), r(v(0., 1., 0.)), r(v(0., 0., 1.))); Bone { o: s + t, x: v(a.x, b.x, c.x), y: v(a.y, b.y, c.y), z: v(a.z, b.z, c.z) } }
impl Figure for Kuk {
    fn map(&self, p: V3) -> D {
        let q = self.hq(p); let mut r = if self.split > 0.0 { self.shards(q) } else { head(q, self.jo) }; r.d *= HK * 0.92;
        let hb = (q.len() - 1.5) * HK; if hb < r.d { if hb > FAR { r.add(hb, HR); } else { let mut h = cap_hair(q); if self.split > 0.0 { h = h.max(-(ell(q, v(0., 0., 0.75), v(0.62 + 0.3 * self.split, 0.72 + 0.3 * self.split, 0.8)))); } r.add(h * HK * 0.75, HR);
            // бант
            let b = q - v(0.0, 1.02, 0.12); let a = b.mx(); let w = a.rotz(-0.30); let bow = smin(ell(w, v(0.27, 0.02, 0.0), v(0.28, 0.17, 0.10)) + 0.015 * (w.y * 34.0).sin(), ell(b, vs(0.0), v(0.085, 0.10, 0.10)), 0.04); let bow = smax(bow, -ell(w, v(0.36, 0.02, 0.05), v(0.17, 0.08, 0.14)), 0.03); r.add(bow * HK * 0.7, RI); let tl = bx(v(a.x - 0.20 - 0.35 * (0.0 - b.y).max(0.0), b.y + 0.16, b.z + 0.05 + 0.04 * (b.y * 16.0).sin()), vs(0.0), v(0.055, 0.18, 0.012), 0.005); r.add(tl * HK * 0.6, RI); } }
        for c in &self.curls { c.put(p, &mut r); }
        if self.head_only { let n = self.s.neck.l(p); r.add(cone(n, v(0., -0.03, 0.), v(0., 0.06, 0.), 0.030, 0.027), PO); }
        let bd = (p - self.s.spine.o).len() - 0.33; if bd < r.d { if bd > FAR { r.add(bd, DR); } else { r.join(self.bodice(p)); let n = self.s.neck.l(p); r.add(cone(n, v(0., -0.03, 0.), v(0., 0.030, 0.), 0.028, 0.025), PO); r.add(sph(n, v(0., 0.045, 0.), 0.031), JO); } }
        let bd = (p - self.sk.w(v(0., -0.12, 0.05))).len() - 0.42; if bd < r.d { if bd > FAR { r.add(bd, DR); } else { let (d, _, _) = self.skirt(p); r.add(d, DR); } }
        self.limbs(p, &mut r); for h in &self.hands { h.put(p, &mut r, 0.0); } for c in &self.cords { c.put(p, &mut r, 0.0); } r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let q = self.hq(p); if m >= 100 { let i = (m - 100) as usize; let r = (self.sh[i].l(q) + SD[i].0); return face_paint(r, solid(r)); }
        match m {
            EY => { if self.split > 0.0 { let r = self.sh[0].l(q) + SD[0].0; return eye_col((r - v(EX, 0.03, 0.50)).norm(), v(-0.10, -0.02, 1.0), r); } if q.x > 0.0 { eye_col((q - v(EX, 0.03, 0.50)).norm(), self.gaze, q) } else { eye_col((q - v(-0.335, -0.52, 0.80)).norm(), v(0.45, -0.55, 0.9), q) } }
            TE => tooth_col(q, if self.split > 0.0 { 0.10 + 0.90 * ss(-0.15, 0.55, q.z) } else { ss(0.2, 0.5, q.z) * 0.8 + 0.2 }), GU => flesh_col(q, if self.split > 0.0 { ss(-0.1, 0.65, q.z) } else { 0.3 }), IN => Surf::new(rgb(0x0a0605)),
            HR => { let s = noise(v(p.x * 160.0, p.y * 34.0, p.z * 160.0)); let g = fbm(p * 14.0, 2); Surf::new(rgb(0x37251a) * (0.35 + 1.1 * s) * (0.50 + 0.8 * g)).spec(0.30 * (0.3 + s), 18.0) }
            RI => { let g = fbm(p * 24.0, 3); Surf::new(rgb(0x5a0f12).lerp(rgb(0x1d0d0b), ss(0.42, 0.70, g)) * (0.8 + 0.3 * noise(p * 300.0))).spec(0.22, 14.0) }
            JO => { let g = fbm(p * 60.0, 2); Surf::new(rgb(0x6e6353) * (0.35 + 0.6 * g)).spec(0.5, 30.0) } SH => Surf::new(rgb(0x1b1413) * (0.7 + 0.6 * fbm(p * 40.0, 2))).spec(0.75, 34.0), SO => Surf::new(rgb(0x120e0c)),
            ST => { let g = fbm(p * 22.0, 3); Surf::new(rgb(0x8d8675).lerp(rgb(0x33271d), ss(0.40, 0.66, g + 0.15 * ss(0.22, 0.10, p.y))) * (0.8 + 0.3 * noise(p * 260.0))) }
            DR | LA => { let (k, an) = { let e = self.sk.l(p); (sat((0.07 - e.y) / 0.355), e.x.atan2(e.z)) }; let ins = (p - self.s.chest.o).len() < 0.135 && self.sk.l(p).y > 0.02; let lq = if ins { self.s.chest.l(p) } else { self.sk.l(p) }; let st = fbm(lq * 9.0 + vs(self.seed * 0.0), 4); let fi = fbm(lq * 34.0, 2); let tr = k * 3.0; let t = tr.fract(); let mut c = rgb(0xa39b88) * (0.62 + 0.55 * fi);
                let low = if ins || m == LA { 0.0 } else { ss(0.25, 1.0, k) }; c = c.lerp(rgb(0x3d2e20), sat(0.85 * ss(0.62, 0.38, st - 0.0) * 0.55 + low * 0.60 * (0.6 + 0.8 * st))); c = c.lerp(rgb(0x1c1512), 0.8 * ss(0.62, 0.75, st + 0.10 * low)); c = c.lerp(rgb(0x3f0d0c), 0.8 * ss(0.60, 0.70, fbm(lq * 6.0 + vs(21.0), 3)) * if ins { 0.9 } else { 0.4 });
                if m == DR && !ins && t > 0.62 && k > 0.05 { let u = (an * 30.0).sin(); let w = ((t - 0.62) * 26.0).sin(); c = c * (1.0 - 0.60 * ss(0.25, 0.7, u * w)) * 1.12; } if m == DR && !ins { c = c * (0.45 + 0.55 * ss(0.0, 0.16, t)); } if m == LA { c = c * 1.15 * (0.7 + 0.5 * noise(p * 330.0)); } Surf::new(c * (0.88 + 0.22 * noise(p * 280.0))).spec(0.06, 8.0) }
            ST_CORD => Surf::new(rgb(0x5d5341) * 0.8),
            _ => { // фарфор тела: голова или конечности
                if self.split > 0.0 || (q.len() < 1.5 + self.jo && head(q, self.jo).d < 0.03) { let jq = q + v(0., self.jo * 0.52, -self.jo * 0.06); let r = if self.jo > 0.0 && jawbox(jq) < 0.0 && jawbox(q) > -0.02 + 0.0 && q.y < -0.47 - self.jo * 0.4 { jq } else if jawbox(jq) < 0.0 && self.jo > 0.0 { jq } else { q }; return face_paint(r, solid(r)); }
                let mut lq = p; let mut bd = 1e9f32; for i in 0..2 { for b in [&self.s.farm[i], &self.s.uarm[i], &self.s.shin[i], &self.s.thigh[i], &self.s.hand[i]] { let u = b.l(p); let l = v(u.x, 0.0, u.z).len() + if u.y > 0.03 { 1.0 } else { 0.0 } + (-u.y - 0.28).max(0.0); if l < bd { bd = l; lq = u + vs(i as f32); } } }
                let c = cell(warp(lq * 6.0) * 2.4); let g = fbm(lq * 26.0, 3); let mut c1 = rgb(0xcdc4b4) * (0.72 + 0.35 * g); c1 = c1.lerp(rgb(0x4a3826), 0.75 * ss(0.44, 0.70, fbm(lq * 13.0 + vs(2.0), 3))); c1 = c1.lerp(rgb(0x0f0a08), 0.9 * ss(0.06, 0.02, c.1)); Surf::new(c1).spec(0.75, 44.0).sss(0.1) }
        }
    }
}
#[allow(non_upper_case_globals)] const ST_CORD: u32 = 53;
/// Поза-кадр: высота таза, корпус, голова, челюсть, цели кистей и стоп
#[derive(Clone, Copy)] struct K { py: f32, x: f32, z: f32, lean: f32, hunch: f32, tw: f32, roll: f32, nk: f32, hy: f32, hr: f32, hp: f32, jaw: f32, h: [V3; 2], hp2: [V3; 2], f: [V3; 2], kp: [V3; 2], cu: [f32; 2], fd: [V3; 2], back: bool, off: bool, up: f32 }
fn base() -> K { K { py: 0.625, x: 0.0, z: 0.0, lean: 0.02, hunch: 0.03, tw: 0.0, roll: 0.0, nk: 0.05, hy: 0.0, hr: 0.0, hp: 0.0, jaw: 0.0, h: [v(-0.185, 0.645, 0.05), v(0.185, 0.645, 0.05)], hp2: [v(-0.6, 0., -1.), v(0.6, 0., -1.)], f: [v(-0.055, 0.085, 0.0), v(0.055, 0.085, 0.0)], kp: [v(0.15, 0., 1.), v(-0.15, 0., 1.)], cu: [0.25, 0.25], fd: [v(0., -1., 0.15); 2], back: false, off: false, up: 0.0 } }
fn pose(i: usize) -> K { let b = base(); match i {
    0 => K { hp: 0.06, ..b },
    1 => K { hr: 0.62, hp: 0.05, hy: -0.08, roll: 0.05, h: [v(-0.20, 0.65, 0.04), v(0.175, 0.645, 0.06)], ..b },
    2 => K { hr: -0.18, hy: 0.30, nk: 0.02, h: [v(-0.30, 1.13, 0.10), b.h[1]], hp2: [v(-1.0, -0.6, -0.3), b.hp2[1]], fd: [v(-0.1, 1.0, 0.1), b.fd[1]], cu: [0.12, 0.3], ..b },
    3 => K { py: 0.600, x: 0.02, roll: -0.12, nk: 0.55, hp: 0.10, hr: -0.35, h: [v(-0.325, 0.80, 0.05), v(0.335, 0.86, 0.05)], hp2: [v(-0.5, 1.0, -0.1), v(0.5, 1.0, -0.1)], cu: [0.5, 0.5], f: [v(-0.09, 0.085, 0.03), v(0.10, 0.085, -0.02)], kp: [v(0.75, 0., 1.), v(-0.75, 0., 1.)], ..b },
    4 => K { back: true, hr: 0.22, hp: 0.05, h: [v(-0.20, 0.65, 0.02), v(0.19, 0.645, 0.02)], ..b },
    5 => K { off: true, x: 0.0, roll: 0.08, h: [v(-0.335, 0.86, 0.17), v(0.19, 0.645, 0.05)], hp2: [v(-1., -0.5, -0.5), b.hp2[1]], fd: [v(0.25, 0.75, 0.2), b.fd[1]], cu: [0.35, 0.3], hr: -0.30, hy: 0.12, ..b },
    6 => K { py: 0.34, z: -0.10, lean: 1.00, hunch: 0.25, nk: -0.55, hp: -0.65, hr: 0.30, jaw: 0.15, h: [v(-0.25, 0.095, 0.27), v(0.23, 0.095, 0.30)], hp2: [v(-1.0, 0.9, -0.2), v(1.0, 0.9, -0.2)], fd: [v(-0.3, 0., 1.), v(0.3, 0., 1.)], cu: [0.1, 0.1], f: [v(-0.21, 0.085, -0.10), v(0.22, 0.085, -0.16)], kp: [v(-1.2, 0.7, 0.8), v(1.2, 0.7, 0.8)], ..b },
    7 => K { py: 0.50, lean: 0.60, hunch: 0.30, tw: 0.25, nk: -0.30, hp: -0.50, hr: -0.55, jaw: 0.30, h: [v(-0.12, 0.88, 0.45), v(0.30, 0.42, 0.18)], hp2: [v(-1., 0.2, -0.2), v(1.0, 0.5, -0.3)], fd: [v(0.1, 0.5, 0.9), v(0.1, -1., 0.3)], cu: [0.35, 0.8], f: [v(-0.12, 0.085, 0.10), v(0.14, 0.085, -0.20)], kp: [v(-0.5, 0., 1.), v(0.5, 0., 1.)], ..b },
    8 => K { py: 0.60, lean: -0.28, hunch: -0.20, nk: 0.35, hp: 0.25, hr: 0.50, jaw: 0.45, h: [v(-0.33, 1.26, 0.02), v(0.35, 1.20, 0.02)], hp2: [v(-1., -0.2, -0.5), v(1., -0.2, -0.5)], fd: [v(-0.25, 0.7, 0.5), v(0.25, 0.7, 0.5)], cu: [0.9, 0.9], f: [v(-0.10, 0.085, 0.04), v(0.10, 0.085, 0.0)], kp: [v(-0.4, 0., 1.), v(0.4, 0., 1.)], ..b },
    9 => K { py: 0.60, lean: 0.22, hunch: 0.12, nk: -0.05, hp: -0.20, hr: -0.42, jaw: 0.60, h: [v(-0.14, 0.99, 0.34), v(0.15, 0.95, 0.35)], hp2: [v(-1., -0.5, 0.), v(1., -0.5, 0.)], fd: [v(-0.05, 0.75, 0.7), v(0.05, 0.75, 0.7)], cu: [0.35, 0.35], f: [v(-0.07, 0.085, 0.10), v(0.08, 0.085, -0.10)], ..b },
    10 => K { py: 0.53, z: 0.05, lean: 0.50, hunch: 0.25, tw: -0.2, nk: -0.30, hp: -0.42, hr: 0.34, jaw: 0.85, h: [v(-0.22, 0.86, 0.42), v(0.20, 1.06, 0.40)], hp2: [v(-1., 0.3, 0.), v(1., 0.3, 0.)], fd: [v(-0.1, 0.65, 0.8), v(0.1, 0.75, 0.7)], cu: [0.6, 0.45], f: [v(-0.11, 0.085, 0.22), v(0.12, 0.16, -0.26)], kp: [v(-0.3, 0., 1.), v(0.3, 0., 1.)], ..b },
    _ => K { py: 0.72, z: 0.10, up: 0.10, lean: 0.36, hunch: 0.22, nk: -0.25, hp: -0.38, hr: -0.30, jaw: 1.0, h: [v(-0.30, 1.26, 0.34), v(0.31, 1.32, 0.32)], hp2: [v(-1., -0.4, -0.2), v(1., -0.4, -0.2)], fd: [v(-0.15, 0.6, 0.8), v(0.15, 0.6, 0.8)], cu: [0.75, 0.75], f: [v(-0.14, 0.30, 0.08), v(0.15, 0.22, -0.20)], kp: [v(-0.7, 0.2, 1.), v(0.7, 0.2, 1.)], ..b },
} }
fn doll(k: K, seed: f32, wind: V3, glass: bool) -> Kuk {
    let b = Body { sh: 0.095, hip: 0.050, thigh: 0.26, shin: 0.26, uarm: 0.180, farm: 0.170, torso: 0.32, neck: 0.075, ..Body::woman() };
    let mut p = Pose { lean: k.lean, hunch: k.hunch, twist: k.tw, ptwist: -k.tw * 0.3, roll: k.roll, sway: k.x, neck: k.nk, hy: k.hy, hr: k.hr, hp: k.hp, free: true, py: k.py, ..Pose::default() }; for i in 0..2 { p.leg[i].tw = -0.18; }
    let mut s = skel(&b, &p); s.shift(v(0., 0., k.z)); if k.back { let hd = s.head; for q in [&mut s.pelvis, &mut s.spine, &mut s.chest, &mut s.neck] { q.x = -q.x; q.z = -q.z; } for i in 0..2 { let sw = |q: &mut Bone| { q.o = v(-q.o.x, q.o.y, -q.o.z); q.x = -q.x; q.z = -q.z; }; sw(&mut s.uarm[i]); sw(&mut s.farm[i]); sw(&mut s.hand[i]); sw(&mut s.thigh[i]); sw(&mut s.shin[i]); sw(&mut s.foot[i]); } s.head = hd; }
    let mut hands = vec![]; let g = HandCfg { len: 0.092, palm: 0.043, r: 0.0068, claw: 0.014, lift: 0.018, spread: 1.0, m: PO, mc: PO, side: 1.0 };
    for i in 0..2 { let (mut t, mut hp, mut f, mut kp) = (k.h[i], k.hp2[i], k.f[i], k.kp[i]); if k.back { let fl = |q: V3| v(-q.x, q.y, -q.z); t = fl(t); hp = fl(hp); f = fl(f); kp = fl(kp); }
        s.reach(i, t, hp, &b); s.stand(i, f, kp, &b); let w = s.hand[i].o; let sg = SG[i]; let c = k.cu[i];
        let cfg = HandCfg { side: sg, ..HandCfg { ..HandCfg { len: g.len, palm: g.palm, r: g.r, claw: g.claw, lift: g.lift, spread: g.spread, m: PO, mc: PO, side: 1.0 } } };
        hands.push(if glass { Hand::plane(w, k.fd[i], v(0., 0., -1.), v(0., 0., 0.20), &cfg) } else if w.y < 0.12 { Hand::plane(w, k.fd[i], v(0., 1., 0.), vs(0.0), &cfg) } else { let pn = if k.fd[i].y < -0.5 { v(-sg * 0.8, 0.0, 0.3) } else { v(-sg * 0.15, -0.30, 0.9) }; let pn = if k.back { v(-pn.x, pn.y, -pn.z) } else { pn }; Hand::free(w, k.fd[i], pn, [c, c * 1.05, c * 0.9, c, c * 1.15], &cfg) }); }
    if k.off { let h = s.hand[0].o; s.head = Bone::default().child(h + v(0.02, 0.205, 0.0), 0.0, k.hy, k.hr); }
    let hb = s.head; let mut curls = vec![]; for i in 0..13 { let a = if i < 12 { (i as f32 - 5.5) * 0.385 } else { 0.0 }; let r1 = h3(i, 41, 2); let r2 = h3(i, 43, 5); let an = PI + a; // вокруг затылка от виска до виска
        let o = hb.w(v(0.70 * an.sin(), 0.16 + 0.22 * r1, 0.62 * an.cos() + 0.10) * HK); let out = hb.wd(v(an.sin(), 0., an.cos())); let dn = v(0., -1., 0.) + wind * (0.6 + 0.8 * r2) + v(out.x, 0.0, out.z) * 0.12; curls.push(Curl { b: frame(o, -dn, v(0.2, 0., 1.)), l: 0.20 + 0.085 * r2, r: 0.0125 + 0.004 * r1, t: 0.0125, w: 105.0 + 40.0 * r2, ph: i as f32 * 1.9 + seed }); }
    let mut cords = vec![]; for i in 0..2 { let w = s.hand[i].o; let sg = SG[i]; cords.push(Chain::new(vec![w + v(sg * 0.012, 0.004, 0.012), w + v(sg * 0.03, -0.09, 0.02) + wind * 0.02, w + v(sg * 0.015, -0.17 - 0.06 * i as f32, 0.03) + wind * 0.06], vec![0.0030, 0.0028, 0.0026], 0.002, 1.0, ST_CORD)); let e = s.farm[i].o; cords.push(Chain::new(vec![e, e + v(sg * 0.02, -0.05, 0.015), e + v(sg * 0.01, -0.13, 0.02) + wind * 0.05], vec![0.0030, 0.0028, 0.0025], 0.002, 1.0, ST_CORD)); }
    let cords: Vec<Chain> = cords.into_iter().map(|c| { let n = c.a.len(); let a: Vec<V3> = c.a.iter().enumerate().map(|(i, q)| if q.y < 0.006 { v(q.x + 0.03 * (i as f32 / n as f32), 0.006, q.z + 0.04 * i as f32) } else { *q }).collect(); Chain::new(a, c.r, c.k, 1.0, ST_CORD) }).collect();
    let kn = (s.shin[0].o + s.shin[1].o) * 0.5; let po = s.pelvis.o; let ax = (po - kn).norm() + v(0., 0.9, 0.) - wind * 0.35; let sk = frame(po, ax.norm() + s.pelvis.y * 0.35, s.pelvis.z);
    Kuk { b, s, jo: k.jaw, hands, curls, cords, sk, seed: 1.7, gaze: hb.l(hb.o + v(-hb.o.x * 0.4, 0.05, 3.0)).norm(), split: 0.0, sh: vec![], head_only: false }
}
fn rage(f: f32) -> Kuk {
    let n = (f * 8.0 + 0.5) as i32 % 8; let r = |k: i32| h3(n, k, 71) - 0.5; let w = walk(f, &Gait { step: 0.62, knee: 1.25, ..Default::default() }); let c = (f * TAU).cos(); let s = (f * TAU).sin();
    let mut k = K { py: 0.56 + 0.03 * (f * TAU * 2.0).cos(), x: -0.02 * s, z: 0.05, lean: 0.42, hunch: 0.22, tw: 0.22 * c, roll: 0.10 * s, nk: -0.30 + 0.15 * r(1), hp: -0.38, hy: 0.35 * r(2), hr: 0.95 * r(3), jaw: 0.70 + 0.55 * r(4), h: [v(-0.16 - 0.05 * s, 0.98 + 0.10 * c, 0.40 + 0.05 * s), v(0.16 - 0.05 * s, 0.98 - 0.10 * c, 0.40 - 0.05 * s)], hp2: [v(-1., -0.3, 0.), v(1., -0.3, 0.)], fd: [v(-0.1 + 0.3 * r(5), 0.65, 0.8), v(0.1 + 0.3 * r(6), 0.65, 0.8)], cu: [0.45 + 0.4 * r(7), 0.45 + 0.4 * r(8)], ..base() };
    for i in 0..2 { let l = w.leg[i]; let a = l.fl; let kn = v(0., -0.26 * a.cos(), 0.26 * a.sin()); let an = kn + v(0., -0.26 * (a - l.kn).cos(), 0.26 * (a - l.kn).sin()); k.f[i] = v(SG[i] * 0.065, k.py - 0.03 + an.y, k.z + an.z); } let m = k.f[0].y.min(k.f[1].y); for i in 0..2 { k.f[i].y += 0.085 - m; } k.py += 0.085 - m; doll(k, f * 0.0, v(0.10 * s, 0.10, -0.45), false)
}
fn glass(f: f32) -> Kuk {
    let n = (f * 4.0 + 0.5) as usize % 4; let j = [0.0f32, 1.0, -0.5, 0.35][n]; let up = 0.46;
    let k = K { py: 0.625 + up, z: -0.02, x: 0.006 * j, lean: 0.08, hunch: 0.10, nk: 0.0, hp: -0.05, hr: [0.14, 0.42, -0.10, 0.30][n], hy: 0.05 * j, jaw: [0.0, 0.42, 0.12, 0.65][n], h: [v(-0.225, 1.52 + 0.02 * j, 0.165), v(0.215, 1.30 - 0.03 * j, 0.165)], hp2: [v(-1., -0.7, -0.4), v(1., -0.8, -0.4)], fd: [v(0.05 - 0.1 * j, 1., 0.), v(-0.12 + 0.15 * j, 1., 0.)], f: [v(-0.07, 0.085 + up + 0.02, -0.05), v(0.06, 0.085 + up - 0.01, -0.02)], ..base() }; doll(k, 0.0, v(0.02 * j, 0., 0.), true)
}
fn main() {
    let walk = Cam::walk(1.2, 1.75, false); let hc = v(0.0, 1.150, 0.0);
    run("kukla", vec![
        Clip { name: "walk", n: 12, cam: walk, make: Box::new(|f| Box::new(doll(pose((f * 12.0 + 0.5) as usize), 0.0, vs(0.0), false))) }, Clip { name: "rage", n: 8, cam: walk, make: Box::new(|f| Box::new(rage(f))) }, Clip { name: "glass", n: 4, cam: Cam::walk(1.2, 2.2, false), make: Box::new(|f| Box::new(glass(f))) },
        Clip { name: "scare", n: 4, cam: Cam::close(vs(0.0), 1.0, 1.7, 480, 480), make: Box::new(|f| { let i = (f * 4.0 + 0.5) as usize % 4; let mut g = doll(K { hr: [0.20, -0.06, 0.05, 0.0][i], hp: -0.03, ..base() }, 0.0, vs(0.0), false); g.split = [0.015, 0.16, 0.50, 0.92][i]; g.sh = (0..10).map(|j| shard(j, g.split)).collect(); let c = g.s.head.w(v(0., -0.02, 0.25) * HK); let k = [3.45f32, 3.55, 3.45, 3.4][i]; Box::new(Shift { f: Box::new(Big { f: Box::new(g), c, k }), o: c }) }) },
        Clip { name: "face", n: 1, cam: Cam::close(hc + v(0., -0.01, 0.), 0.42, 3.0, 96, 112), make: Box::new(|_| Box::new(doll(K { hr: 0.12, ..base() }, 0.0, vs(0.0), false))) },
    ]);
}
