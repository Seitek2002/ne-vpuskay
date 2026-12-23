//! Общие детали жильцов набора hum3: живое лицо с эмоцией, очки, борода, складки, рукава, брюки, обувь, позы у стекла.
#![allow(dead_code)]
use art::prelude::*;
use std::f32::consts::{PI, TAU};

pub const FRAME: u32 = 40; pub const BEARD: u32 = 41; pub const LACE: u32 = 42; pub const CUFF: u32 = 43;
pub const NB: f32 = -0.325; // основание носа
pub const MO: f32 = -0.560; // линия рта
pub fn exx(f: &Face) -> f32 { 0.268 * f.wide }

/// Эмоция и «двойник»
#[derive(Clone, Copy)]
pub struct Fx { pub dbl: bool, /// страх/усталость: брови домиком, морщины на лбу
    pub fear: f32, /// нависшее веко
    pub droop: f32, pub red: f32, pub spots: f32, /// выступ кадыка
    pub adam: f32, /// двойной подбородок, толстая шея
    pub fat: f32 }
impl Default for Fx { fn default() -> Self { Fx { dbl: false, fear: 0.6, droop: 0.0, red: 0.3, spots: 0.0, adam: 0.0, fat: 0.0 } } }

#[inline(always)] pub fn near(p: V3, c: V3, r: f32, cur: f32) -> bool { (p - c).len() - r < cur }
#[inline(always)] pub fn seg2(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let (px, py, bx, by) = (x - a.0, y - a.1, b.0 - a.0, b.1 - a.1); let h = sat((px * bx + py * by) / (bx * bx + by * by));
    let (dx, dy) = (px - bx * h, py - by * h); ((dx * dx + dy * dy).sqrt(), h)
}
/// эллипс на плоскости (приближённое расстояние)
#[inline(always)] pub fn ell2(x: f32, y: f32, a: f32, b: f32) -> f32 {
    let k0 = ((x / a) * (x / a) + (y / b) * (y / b)).sqrt(); let k1 = ((x / a / a) * (x / a / a) + (y / b / b) * (y / b / b)).sqrt();
    if k0 < 0.02 { return -a.min(b); } k0 * (k0 - 1.0) / k1
}
/// гладкое |x|
#[inline(always)] pub fn sabs(x: f32, k: f32) -> f32 { (x * x + k * k).sqrt() - k }

// ------------------------------------------------------------------ лицо
/// бровь: расстояние в плоскости лица и положение вдоль (0 у переносицы — 1 у виска)
fn brow2(m: V3, f: &Face, fx: &Fx) -> (f32, f32) {
    let fr = fx.fear; let ex = exx(f); let up = 0.03 * ss(0.3, 1.0, f.mouth);
    let a = (0.082, 0.196 + 0.078 * fr + up); let b = (ex + 0.03, 0.262 + 0.025 * fr + up); let c = (ex + 0.205, 0.165 - 0.030 * fr + up);
    let (d1, t1) = seg2(m.x, m.y, a, b); let (d2, t2) = seg2(m.x, m.y, b, c); let t = if d1 < d2 { t1 * 0.55 } else { 0.55 + t2 * 0.45 };
    let th = 0.036 * f.browk * (1.0 - 0.62 * ss(0.55, 1.0, t)) * (0.72 + 0.28 * ss(0.0, 0.18, t)); (smin(d1, d2, 0.05) - th, t)
}
/// разрез глаза в плоскости: <0 — внутри
fn slit(m: V3, f: &Face, fx: &Fx) -> f32 {
    let ex = exx(f); let hw = 0.142 * f.eye; let u = (m.x - ex) / hw; let c = (1.0 - u * u).max(0.0); let ti = (m.x - ex) * (0.10 - 0.16 * fx.droop);
    let o = f.open * f.eye * if fx.dbl { 1.60 } else { 1.0 };
    let yu = 0.030 + ti + 0.062 * o * c.powf(0.62) - 0.022 * fx.droop * ss(-0.2, 1.0, u); let yl = 0.022 + ti - 0.040 * o * c.powf(0.8);
    ((m.y - yu).max(yl - m.y) * 0.80).max((u.abs() - 1.0) * hw)
}
pub fn lipx(f: &Face) -> f32 { 0.202 * (1.0 - 0.10 * f.fem) }
pub fn face3(q: V3, f: &Face, fx: &Fx) -> D {
    let bound = q.len() - 1.5; if bound > 0.4 { return D { d: bound, m: SKIN }; }
    let mut r = D::new(); let m = q.mx(); let w = f.wide; let fe = f.fem; let op = f.mouth * 0.40; let ex = exx(f);
    // череп и лицевая часть
    let mut d = ell(q, v(0., 0.265, -0.13), v(0.655 * w, 0.740, 0.80));
    d = smin(d, ell(q, v(0., -0.15, 0.14), v(0.515 * w * (1.0 - 0.05 * fe), 0.645, 0.535)), 0.16);
    // челюсть, подбородок
    d = smin(d, cone(m, v(0.415 * w * f.jaw, -0.40 - op * 0.3, -0.05), v(0.140 * f.jaw * (1.0 - 0.12 * fe), -0.835 - op, 0.40), 0.115, 0.105 - 0.012 * fe), 0.20);
    d = smin(d, ell(q, v(0., -0.850 - op, 0.45), v(0.165 * f.jaw * (1.0 - 0.22 * fe), 0.110, 0.125 * f.chin)), 0.14);
    if fx.fat > 0.0 { d = smin(d, ell(q, v(0., -0.86 - op * 0.8, 0.10), v(0.30 * w, 0.15, 0.28) * (0.62 + 0.50 * fx.fat)), 0.18); d = smin(d, ell(m, v(0.31 * w, -0.44 - op * 0.2, 0.26), v(0.20, 0.25, 0.25) * (0.75 + 0.32 * fx.fat)), 0.18); }
    // скулы, надбровье
    d = smin(d, ell(m, v(0.355 * w, -0.13, 0.40), v(0.175, 0.125, 0.170) * f.cheek), 0.16);
    d = smin(d, cone(m, v(0.09, 0.205, 0.625), v(0.42 * w, 0.185, 0.41), 0.070 * f.brow, 0.055), 0.13);
    d = smax(d, -ell(m, v(0.86 * w, 0.18, 0.44), v(0.19, 0.32, 0.28)), 0.16);
    d = smax(d, -ell(m, v(0.57 * w, -0.38, 0.62), v(0.14, 0.24, 0.17) * (0.35 + 0.8 * f.age) * (1.0 - 0.8 * fx.fat) * (1.0 - 0.6 * fe)), 0.24);
    // глазницы
    d = smax(d, -ell(m, v(ex - 0.01, 0.035, 0.75), v(0.185, 0.120, 0.165)), 0.12);
    // рот
    d = smin(d, ell(q, v(0., -0.555 - op * 0.45, 0.44 - op * 0.06), v(0.265, 0.21 + op * 0.45, 0.200)), 0.17);
    let base = d; // до прорезей
    if fx.dbl {
        // неестественно широкая улыбка: дуга почти до скул, зубы идут по изгибу лица
        let hw = 0.40 * w; let u = m.x / hw; let yc = MO - 0.03 + 0.20 * u * u; let hh = 0.092 * (1.0 - u * u).max(0.0).powf(0.55);
        let sl = ((q.y - yc).abs() - hh) * 0.75; let sl = sl.max((u - 1.0) * hw); let lim = -(q.z - 0.10);
        let ring = (sl * sl + (base * base).min(9.0)).sqrt() - 0.026; d = smin(d, ring.max(lim), 0.030);
        // щёки собраны складкой
        let fo = cone(m, v(0.17, NB + 0.03, 0.63), v(hw + 0.045, MO + 0.20, 0.38), 0.012, 0.012); d = smax(d, -(fo - 0.012), 0.05);
        let bg = cone(m, v(hw + 0.045, MO + 0.20, 0.38), v(hw + 0.01, MO - 0.10, 0.36), 0.01, 0.006); d = smax(d, -(bg - 0.004), 0.05);
        d = smax(d, -(sl.max(lim)).max(-(base + 0.17)), 0.018);
        let tooth = { let x = m.x + 0.026; let per = 0.052 - 0.010 * u; let k = ((x / per).fract() - 0.5).abs() * 2.0; 0.010 * ss(0.72, 1.0, k) + 0.012 * ss(0.012, 0.0, (q.y - yc - 0.006).abs()) };
        r.add((base + 0.050 + tooth).max(sl - 0.010).max(lim) * 0.8, TEETH);
    } else {
        let sm = f.smile * 0.10; let u = (m.x / lipx(f)).min(1.35); let yy = q.y - MO - sm * u * u; let b = 0.026 + op * 0.50; let a = lipx(f) * (1.0 - 0.22 * f.mouth);
        let cy = -op * 0.50; let e = ell2(q.x, yy - cy + 0.012 * bell(q.x, 0.0, 0.055) * ss(0.0, 0.02, yy - cy), a - 0.022, b);
        let th = 0.036 * f.lips * (1.0 - 0.45 * u * u).max(0.3) * (0.9 + 0.25 * ss(0.01, -0.02, yy - cy));
        let bb = base + 0.004; let ring = ((e * e + bb * bb).sqrt() - th).max(0.25 - q.z); d = smin(d, ring, 0.040);
        if f.mouth > 0.02 { let c = ell2(q.x, yy - cy, a - 0.030, (b - 0.022).max(0.008)); let c = c.max(0.20 - q.z); d = smax(d, -c, 0.022); }
        else { let c = (yy + 0.002).abs() - 0.0075; d = smax(d, -c.max((u - 0.98) * lipx(f)).max(0.58 - q.z), 0.016); }
        // ямка под губой, уголки
        d = smax(d, -ell(q, v(0., MO - 0.130 - op * 0.95, 0.70), v(0.11, 0.035, 0.07)), 0.05);
    }
    // нос
    let nl = f.nose; let nw = f.nosew; let zt = 0.800 + 0.055 * nl;
    d = smin(d, cone(q, v(0., 0.10, 0.625), v(0., NB + 0.075, zt - 0.015), 0.050 * nw, 0.066 * nw), 0.085);
    d = smin(d, sph(q, v(0., NB + 0.062, zt), 0.072 * nw), 0.05);
    d = smin(d, ell(m, v(0.092 * nw, NB + 0.035, 0.725), v(0.055, 0.050, 0.070)), 0.042);
    d = smax(d, -ell(m, v(0.046 * nw, NB - 0.012, 0.765), v(0.027, 0.026, 0.045)), 0.02);
    // морщины и складки
    let fo = cone(m, v(0.135, NB + 0.03, 0.660), v(0.262, MO - 0.015, 0.485), 0.012, 0.012); d = smax(d, -(fo - 0.012 * f.age * (1.0 - 0.6 * fe) + 0.034 * (0.55 - f.age).max(0.0)), 0.045 + 0.022 * f.age * (1.0 - 0.7 * fe));
    if d.abs() < 0.09 {
        let k = (0.4 * f.age + 0.75 * fx.fear).min(1.0); let y = q.y + 0.05 * (m.x * 5.0).cos() * fx.fear; let fh = bell(q.y, 0.47, 0.24) * bell(m.x, 0.0, 0.46) * (0.5 + 0.5 * (y * 58.0 + 1.5 * noise(q * 6.0)).sin());
        d += 0.013 * k * fh * fh; let ver = bell(q.y, 0.20, 0.13) * bell(m.x, 0.052, 0.022) * ss(0.4, 0.5, q.z); d += 0.010 * ver * (0.3 + 0.7 * fx.fear) * (1.0 - 0.6 * fe);
        let bag = cone(m, v(ex - 0.11, -0.125, 0.565), v(ex + 0.11, -0.105, 0.50), 0.020, 0.018); d = smin(d, bag + 0.010 - 0.008 * f.age, 0.05 * (0.3 + 0.7 * f.age));
        if f.age > 0.4 { d += 0.011 * f.age * (fbm(q * 9.0, 2) - 0.5); let cr = bell(m.x, ex + 0.23, 0.08) * bell(q.y, 0.03, 0.12) * (0.5 + 0.5 * ((q.y - 0.03) / (m.x - 0.25).max(0.05) * 14.0).sin()); d += 0.007 * f.age * cr * ss(0.0, 0.2, q.z); }
    }
    // уши
    let e = (m - v(0.650 * w, -0.02, -0.10)).roty(-0.45).rotz(-0.10);
    let ear = smax(ell(e, vs(0.0), v(0.055, 0.185, 0.115)), -ell(e, v(0.055, 0.01, 0.015), v(0.045, 0.125, 0.07)), 0.03); let ear = smin(ear, sph(e, v(0.0, -0.165, 0.03), 0.045), 0.04); d = smin(d, ear, 0.05);
    // бровь — чуть рельефа
    let (bd, _) = brow2(m, f, fx); d -= 0.012 * f.browk.min(1.4) * ss(0.02, -0.02, bd) * ss(0.2, 0.35, q.z);
    r.add(d, SKIN);
    // глаза и веки
    if !f.noeyes {
        let c = v(ex, 0.030, 0.445); let er = 0.158; let ball = sph(m, c, er); let sl = slit(m, f, fx); let hole = sl.max(0.35 - q.z);
        let lid = smax(sph(m, c, er + 0.026), -hole, 0.010); let mut l2 = smin(d, lid, 0.045);
        // складка верхнего века
        let u = (m.x - ex) / (0.150 * f.eye); let yf = 0.030 + 0.062 * f.open * f.eye + 0.045 - 0.055 * u * u - 0.03 * fx.droop * u; l2 += 0.010 * bell(q.y, yf, 0.022) * ss(1.1, 0.7, u.abs()) * ss(0.35, 0.45, q.z);
        l2 = smax(l2, -hole, 0.012); if l2 < r.d || r.m == SKIN { r = if r.m == SKIN { D { d: l2, m: SKIN } } else { let mut o = r; o.add(l2, SKIN); o } }
        r.add(ball, EYE);
    }
    if !fx.dbl && f.mouth > 0.25 { let a = lipx(f) * (1.0 - 0.22 * f.mouth) - 0.045; let t = smax(ell(q, v(0., MO + 0.010, 0.44), v(a, 0.050, 0.135)), -(q.z - 0.40), 0.02); r.add(t, TEETH);
        let tl = smax(ell(q, v(0., MO - 0.01 - op * 0.93, 0.38), v(a * 0.9, 0.040, 0.125)), -(q.z - 0.38), 0.02); r.add(tl, TEETH);
        r.add(ell(q, v(0., MO - 0.05 - op * 0.80, 0.34), v(a * 0.75, 0.05 + 0.03 * f.mouth, 0.16)), MOUTH); }
    r
}
pub fn face3_surf(q: V3, f: &Face, fx: &Fx, m: u32) -> Surf {
    let a = q.mx(); let ex = exx(f);
    if m == EYE {
        let s = if q.x < 0.0 { -1.0 } else { 1.0 }; let n = (q - v(s * ex, 0.030, 0.445)).norm(); let k = n.dot(f.gaze.norm()); let gl = n.dot(v(-0.22, 0.24, 0.94).norm());
        if fx.dbl { let g2 = n.dot(v(0.30, -0.12, 0.93).norm()); let c = vs(0.004).lerp(vs(0.55), ss(0.982, 0.992, gl)).lerp(rgb(0x3a4346), 0.40 * ss(0.965, 0.988, g2)); return Surf::new(c).spec(1.5, 60.0); }
        let c = if k > 0.976 { vs(0.004) } else if k > 0.880 { f.iris * (0.35 + 1.0 * ss(0.885, 0.93, k)) * (0.8 + 0.4 * noise(n * 40.0)) } else { let red = ss(0.75, 0.35, k) * 0.5 + 0.1; rgb(0xd6cbbd).lerp(rgb(0xb77f70), red * f.tired * 0.7) * (0.62 + 0.38 * ss(0.115, 0.02, q.y)) };
        let c = c.lerp(vs(0.80), ss(0.987, 0.994, gl)); return Surf::new(c).spec(1.1, 70.0);
    }
    if m == TEETH { let dk = if fx.dbl { 0.62 + 0.38 * ss(0.34, 0.05, a.x) } else { 0.9 }; return Surf::new(rgb(if fx.dbl { 0xc4b994 } else { 0xb9ad92 }) * dk).spec(0.35, 30.0); }
    if m == MOUTH { return Surf::new(rgb(0x5a2622)).spec(0.3, 20.0); }
    let n1 = fbm(q * 5.0, 3); let n2 = noise(q * 26.0); let mut c = f.skin * (0.86 + 0.20 * n1 + 0.09 * n2);
    if q.z < 0.02 && a.x < 0.56 { if fx.dbl { c = vs(c.lum()).lerp(c, 0.10) * v(0.80, 0.86, 0.84); } return Surf::new(c * v(0.97, 0.88, 0.84)).spec(0.12, 14.0).sss(0.5); } // затылок и шея сзади
    let warm = bell(a.x, 0.36, 0.28) * bell(q.y, -0.22, 0.28) * (0.35 + fx.red) + bell(q.x, 0.0, 0.17) * bell(q.y, NB + 0.05, 0.17) * (0.45 + fx.red) + ss(0.60, 0.70, a.x) * 0.5 + bell(q.y, -0.92, 0.2) * 0.2;
    c = c.lerp(c * v(1.10, 0.76, 0.68), sat(warm));
    let te = bell(a.x, ex - 0.02, 0.22) * bell(q.y, -0.055, 0.16) * ss(0.2, 0.45, q.z); c = c.lerp(c * v(0.60, 0.48, 0.52), sat(te * f.tired * 1.15));
    let so = bell(a.x, ex, 0.24) * bell(q.y, 0.115, 0.10) * ss(0.2, 0.45, q.z); c = c * (1.0 - 0.28 * so);
    if fx.spots > 0.0 { let s = ss(0.70, 0.80, noise(q * 9.0 + vs(4.0))) * ss(-0.1, 0.3, q.y); c = c.lerp(c * v(0.68, 0.55, 0.45), s * fx.spots); }
    if fx.dbl { let g = c.lum(); c = vs(g).lerp(c, 0.10) * v(0.80, 0.86, 0.84); let ve = ss(0.80, 0.93, ridge(q * 3.6 + vs(2.0), 2)); c = c.lerp(c * v(0.55, 0.58, 0.66), ve * 0.55); let soc = bell(a.x, ex, 0.27) * bell(q.y, 0.02, 0.24) * ss(0.2, 0.45, q.z); c = c * (1.0 - 0.55 * soc); }
    // линия ресниц
    let sl = slit(a, f, fx); if q.z > 0.4 { let l = ss(0.030 + 0.012 * f.fem, 0.004, sl) * (0.30 + 0.70 * ss(0.015, 0.045, q.y)); c = c * (1.0 - (0.62 + 0.25 * f.fem) * l); }
    if f.stubble > 0.0 { let s = ss(-0.28, -0.46, q.y) * ss(-0.08, 0.12, q.z) + bell(q.x, 0.0, 0.22) * bell(q.y, MO + 0.11, 0.08) * 0.8; let s = sat(s) * (0.55 + 0.45 * noise(q * 60.0)); c = c.lerp(c * v(0.42, 0.43, 0.47), sat(s * f.stubble)); }
    if fx.dbl { let hw = 0.40 * f.wide; let u = a.x / hw; let yc = MO - 0.03 + 0.20 * u * u; let hh = 0.092 * (1.0 - u * u).max(0.0).powf(0.55); let s = ((q.y - yc).abs() - hh).max((u - 1.0) * hw); let k = ss(0.05, 0.005, s) * ss(0.05, 0.2, q.z); c = c.lerp(rgb(0x2a1a1c), k * 0.85); }
    else {
        let op = f.mouth * 0.40; let u = a.x / lipx(f); let yy = q.y - MO - f.smile * 0.10 * u * u; let e = ell2(q.x, yy + op * 0.5, lipx(f) * (1.0 - 0.22 * f.mouth) - 0.022, 0.026 + op * 0.5);
        let lp = ss(0.046 * f.lips, 0.022 * f.lips, e.abs()) * ss(1.12, 0.8, u) * ss(0.40, 0.50, q.z); c = c.lerp(f.lip * (0.85 + 0.3 * n2), sat(lp * (0.62 + 0.38 * f.fem)));
        if f.mouth <= 0.02 { c = c * (1.0 - 0.72 * ss(0.016, 0.004, (yy + 0.002).abs()) * ss(1.08, 0.95, u) * ss(0.4, 0.5, q.z)); }
        else { let i = ell2(q.x, yy + op * 0.5, lipx(f) * (1.0 - 0.22 * f.mouth) - 0.030, (0.006 + op * 0.5).max(0.010)); let dz = ss(0.62, 0.52, q.z); if i < 0.012 { c = c.lerp(rgb(0x1a0506), sat(ss(0.012, -0.008, i) * (0.35 + dz))); } }
    }
    let (bd, _) = brow2(a, f, fx); if !f.noeyes { let b = ss(0.016, -0.014, bd + 0.022 * (noise(v(q.x * 34.0 + q.y * 30.0, q.y * 12.0, 1.0)) - 0.5)) * ss(0.2, 0.35, q.z); c = c.lerp(f.browc * (0.7 + 0.6 * noise(v(a.x * 60.0 + q.y * 40.0, q.y * 20.0, 4.0))), sat(b) * sat(0.55 + 0.4 * f.browk)); }
    Surf::new(c).spec(if fx.dbl { 0.24 } else { 0.15 }, 14.0).sss(if fx.dbl { 0.25 } else { 0.55 })
}
/// голова и шея (без волос)
pub fn head3(h: &Human, fx: &Fx, p: V3) -> D {
    let k = HU * h.b.head; let q = h.hq(p); let mut r = face3(q, &h.f, fx); r.d *= k; let n = h.s.neck.l(p); let l = (1.0 - 0.20 * h.f.fem) * (1.0 + 0.18 * fx.fat); let a = h.b.neck;
    let mut nk = cone(n, v(0., -0.07, -0.012), v(0., a + 0.05, -0.038), 0.062 * l, 0.052 * l);
    let m = n.mx(); nk = smin(nk, cone(m, v(0.012, -0.030, 0.044 * l), v(0.050 * l, a + 0.05, -0.040), 0.010, 0.012), 0.018); // кивательные мышцы
    nk = smax(nk, -sph(n, v(0., -0.030, 0.066 * l), 0.012), 0.03); if fx.adam > 0.0 { nk = smin(nk, ell(n, v(0., 0.050, 0.034 * l), v(0.010, 0.017, 0.012) * fx.adam), 0.018); }
    r.adds(nk, SKIN, 0.020); r
}
pub fn neck3(h: &Human, p: V3) -> f32 { let n = h.s.neck.l(p); let l = 1.0 - 0.20 * h.f.fem; cone(n, v(0., -0.07, -0.012), v(0., h.b.neck + 0.05, -0.038), 0.062 * l, 0.052 * l) }

// ------------------------------------------------------------------ ускорение: оболочки частей тела
pub const G_HEAD: usize = 0; pub const G_BODY: usize = 1; pub const G_LEGS: usize = 2; pub const G_HANDS: usize = 3; pub const G_ITEM: usize = 4;
/// по группе — список капсул, внутри которых гарантированно лежит вся деталь (нижняя оценка расстояния)
#[derive(Default)] pub struct Hull { pub g: [Vec<(V3, V3, f32)>; 5] }
impl Hull {
    #[inline(always)] pub fn b(&self, p: V3) -> [f32; 5] { let mut o = [9.0f32; 5]; for (i, l) in self.g.iter().enumerate() { for &(a, b, r) in l { o[i] = o[i].min(cap(p, a, b, r)); } } o }
    /// rh — голова (центр в осях головы, радиус), rt — торс, ra — рукава, rl — ноги
    pub fn new(h: &Human, hc: V3, rh: f32, rt: f32, ra: f32, rl: f32) -> Hull {
        let s = &h.s; let mut k = Hull::default(); let hc = s.head.w(hc); k.g[0] = vec![(hc, hc, rh), (s.neck.w(v(0., -0.05, 0.)), s.neck.w(v(0., 0.10, -0.02)), 0.134)]; k.g[2].push((s.pelvis.w(v(0., 0.03, 0.)), s.pelvis.w(v(0., -0.06, 0.)), h.b.pelv + 0.065 + h.b.belly * 0.2));
        k.g[1] = vec![(s.pelvis.w(v(0., 0.0, 0.)), s.chest.w(v(0., 0.02, 0.01)), rt), (s.chest.w(v(-0.09, 0.10, 0.)), s.chest.w(v(0.09, 0.10, 0.)), 0.165)];
        for i in 0..2 { let ha = s.hand[i]; k.g[1].push((s.uarm[i].o, s.farm[i].o, ra)); k.g[1].push((s.farm[i].o, ha.o, ra)); k.g[3].push((s.farm[i].o, ha.o, 0.065 * h.b.limb.max(1.0))); let c = ha.w(v(0., -0.085, 0.)); k.g[3].push((c, c, 0.135 * h.b.limb.max(1.0)));
            k.g[2].push((s.thigh[i].o, s.shin[i].o, rl)); k.g[2].push((s.shin[i].o, s.foot[i].o, rl * 0.85)); let f = s.foot[i].w(v(0., -0.03, 0.045)); k.g[2].push((f, f, 0.150 * h.b.limb.max(1.0) + 0.014)); } k.g[1].push((s.neck.w(v(0., -0.05, 0.)), s.neck.w(v(0., 0.14, -0.02)), 0.120)); k
    }
    /// собрать фигуру из частей: сначала ближайшая группа, остальные — только если могут быть ближе
    #[inline] pub fn map(&self, p: V3, part: impl Fn(usize, V3) -> D) -> D {
        let b = self.b(p); let mn = b.iter().fold(9.0f32, |a, &x| a.min(x)); if mn > 0.10 { return D { d: mn, m: 0 }; }
        let mut r = D::new(); let mut done = [false; 5]; for _ in 0..5 { let mut j = 9; let mut bb = 8.9f32; for i in 0..5 { if !done[i] && b[i] < bb { bb = b[i]; j = i; } } if j == 9 || bb >= r.d { break; } done[j] = true; r.join(part(j, p)); } r
    }
    /// проверка (CHECK=1): насколько оболочка «врёт» относительно честного расстояния
    pub fn check(&self, part: impl Fn(usize, V3) -> D) { let mut w = [(-9.0f32, V3::default()); 5]; for x in -40..=40 { for y in -2..=112 { for z in -28..=32 { let p = v(x as f32 * 0.02, y as f32 * 0.02, z as f32 * 0.02); let b = self.b(p); for i in 0..5 { if b[i] < 0.20 && b[i] > w[i].0.max(0.0) && part(i, p).d < 0.006 { w[i] = (b[i], p); } } } } } for i in 0..5 { if w[i].0 > 0.0 { println!("группа {i}: торчит на {:.3} в {:?}", w[i].0, w[i].1); } } std::process::exit(0); }
}
/// цвет кожи: лицо, шея, кисти
pub fn skin3(h: &Human, fx: &Fx, p: V3, m: u32) -> Surf {
    let q = h.hq(p); let l = q.len(); if m != SKIN || l < 1.32 { return face3_surf(q, &h.f, fx, m); }
    let nz = fbm(p * 40.0, 2); let mut c = h.f.skin * (0.78 + 0.25 * nz) * v(1.0, 0.90, 0.85); if l < 1.8 { let f2 = Fx { ..*fx }; let g = face3_surf(q, &Face { stubble: h.f.stubble * 0.5, ..h.f }, &f2, SKIN).alb; c = c.lerp(g, ss(1.75, 1.32, l)); }
    else { for i in 0..2 { let e = h.s.hand[i].l(p); let kn = bell(e.y, -0.092, 0.018) + 0.7 * bell(e.y, -0.128, 0.012); if e.len() < 0.25 { c = c.lerp(c * v(1.05, 0.74, 0.68), sat(kn) * 0.6); let na = ss(-0.158, -0.166, e.y); c = c.lerp(c * v(1.15, 1.05, 1.02), na * 0.5); } } }
    Surf::new(c).spec(0.12, 14.0).sss(0.5)
}

// ------------------------------------------------------------------ очки, борода
/// оправа в единицах головы; pw — «квадратность» (2 — круг, 4 — почти прямоугольник)
pub fn glasses(q: V3, f: &Face, rx: f32, ry: f32, pw: f32, t: f32, cat: f32) -> f32 {
    let m = q.mx(); let b = (q - v(0., 0., 0.35)).len() - 0.95; if b > 0.4 { return b; } let ex = exx(f) + 0.012; let y0 = 0.018;
    let z0 = 0.775 - 0.55 * m.x * m.x; let ang = (m.y - y0) + cat * (m.x - ex) * 0.22; let (x, y) = ((m.x - ex) / rx, ang / ry); let l = (x.abs().powf(pw) + y.abs().powf(pw)).powf(1.0 / pw);
    let e = (l - 1.0) * rx.min(ry); let tt = t * (1.0 + 0.7 * cat * ss(-0.2, 0.9, y)); let mut d = (e * e + (q.z - z0) * (q.z - z0)).sqrt() - tt;
    let xi = ex - rx; d = smin(d, bez(m, v(0., 0.075, 0.800), v(xi * 0.5, 0.085, 0.80), v(xi + 0.01, 0.045, 0.765), t * 0.9, t * 0.9), 0.02);
    let zo = 0.775 - 0.55 * (ex + rx) * (ex + rx); d = d.min(cone(m, v(ex + rx, 0.055 , zo), v(0.665 * f.wide, 0.07, -0.02), t * 0.95, t * 0.85)); d = d.min(cone(m, v(0.665 * f.wide, 0.07, -0.02), v(0.675 * f.wide, -0.05, -0.20), t * 0.85, t * 0.8)); d * 0.9
}
/// борода как «шерсть» поверх лица: fd — расстояние до лица в единицах головы
pub fn beard(q: V3, fd: f32, f: &Face, fx: &Fx, len: f32, thick: f32) -> f32 {
    if fd > 0.45 { return fd - 0.25; } let m = q.mx(); let op = f.mouth * 0.40; let w = f.wide;
    // граница: от бакенбардов вниз по скуле к усам
    let top = mix(MO + 0.02, -0.10, ss(0.22, 0.60 * w, m.x)); let lipw = lipx(f) * 1.12; let below = if fx.dbl { grin2(q, f) } else { ell2(q.x, q.y - MO + op * 0.5, lipw, 0.070 + op * 0.5) };
    let st = noise(v(q.x * 13.0 + 2.0 * noise(q * 5.0), q.y * 3.5, q.z * 13.0)) * 0.65 + noise(v(q.x * 31.0, q.y * 8.0, q.z * 31.0)) * 0.35;
    let mask = ss(top + 0.10, top - 0.18, q.y + 0.16 * (st - 0.5)) * ss(-0.22, 0.02, q.z) * ss(-0.01, 0.07, below) * ss(-1.12 - op - len, -0.98 - op, q.y);
    let mut d = fd - thick * mask * (0.35 + 1.1 * st) + 0.012 * (1.0 - mask);
    if len > 0.0 { let t = ell(q, v(0., -0.89 - op, 0.42), v(0.30 * f.jaw, 0.17 + len, 0.20)); d = smin(d, t + 0.09 * (0.5 - st) + 0.02, 0.10); d = smax(d, -below, 0.03); } d * 0.75
}
/// область широкой улыбки двойника на плоскости лица: <0 — внутри
pub fn grin2(q: V3, f: &Face) -> f32 { let hw = 0.40 * f.wide; let u = q.x.abs() / hw; let yc = MO - 0.03 + 0.20 * u * u; let hh = 0.092 * (1.0 - u * u).max(0.0).powf(0.55); ((q.y - yc).abs() - hh - 0.012).max((u - 1.0) * hw) }
/// усы: две пряди от носа к уголкам; k — размах, dn — опускание концов
pub fn mous(q: V3, k: f32, dn: f32, th: f32) -> f32 {
    let m = q.mx(); let b = (q - v(0., MO + 0.10, 0.66)).len() - 0.55; if b > 0.3 { return b; }
    let a = v(0.015, NB - 0.045, 0.745); let c = v(0.17 * k, MO + 0.085, 0.715); let e = v(0.33 * k, MO + 0.075 - dn, 0.545); let mut d = smin(cone(m, a, c, 0.050 * th, 0.072 * th), cone(m, c, e, 0.072 * th, 0.022 * th), 0.05);
    let s = noise(v(m.x * 22.0 - m.y * 30.0, m.y * 10.0 + m.x * 8.0, 2.0)); d += (s - 0.5) * 0.030; d * 0.85
}
/// окраска волос с сединой; dir — поперёк пряди
pub fn hair3_surf(u: f32, w: f32, col: V3, grey: f32, seed: f32) -> Surf {
    let s = 0.55 * noise(v(u, w, seed)) + 0.45 * noise(v(u * 2.7, w * 2.0, seed + 5.0)); let g = sat(grey * (0.35 + 1.3 * noise(v(u * 0.6, w * 0.5, seed + 9.0)))); let c = col.lerp(rgb(0xa8a49c), g); Surf::new(c * (0.45 + 0.95 * s)).spec(0.22 * (0.3 + s), 14.0)
}

// ------------------------------------------------------------------ ткань
#[inline(always)] pub fn fw(u: f32) -> f32 { let s = 0.5 + 0.5 * u.sin(); s * (0.35 + 0.65 * s) }
/// мягкие складки 0..1; g — направление поперёк складок, рад/м
#[inline(always)] pub fn fold(q: V3, g: V3, s: f32) -> f32 {
    let w = noise(v(q.x * 6.0 + s, q.y * 6.0, q.z * 6.0 + s * 1.7)); let k = ss(0.28, 0.66, noise(v(q.x * 4.3 - s, q.y * 5.0 + s, q.z * 4.3))); fw(q.dot(g) + 7.5 * w) * (0.12 + 0.88 * k)
}
/// раскраска ткани в координатах кости (чтобы узор не «плыл»)
pub fn cloth(q: V3, base: V3, dirt: f32) -> V3 { let g = fbm(q * 7.0 + vs(3.1), 3); let b = fbm(q * 2.4 + vs(9.0), 2); let w = noise(q * 170.0); base * (0.94 + 0.12 * w) * (0.86 + 0.28 * b) * (1.0 - dirt * 0.5 * ss(0.45, 0.75, g)) }
/// «перёд-зад» и «лево-право» тела с учётом наклона: у груди — оси груди, ниже талии — оси таза
pub fn mid(c: V3, e: V3) -> (f32, f32) { let t = ss(0.22, 0.02, e.y); (mix(c.x, e.x, t), mix(c.z, e.z, t)) }
/// рукав: end — доля предплечья (отрицательное: обрезан на плече)
pub fn sleeve(h: &Human, i: usize, p: V3, th: f32, end: f32, wide: f32, amp: f32) -> f32 {
    let b = &h.b; let l = b.limb; let a = h.s.uarm[i].l(p); let f = h.s.farm[i].l(p); let sd = 3.1 * i as f32;
    let mut s = cone3(a, vs(0.0), v(0., -b.uarm, 0.), 0.051 * l + th, 0.046 * l + th, 0.039 * l + th * 1.1); let mut cut = 0.0; let mut up = s;
    if end > 0.0 { s = smin(s, cone(f, vs(0.0), v(0., -b.farm * end, 0.), 0.039 * l + th * 1.1, 0.029 * l + th * wide), 0.03); cut = -(f.y + b.farm * end); }
    if s < 0.05 && amp > 0.0 { let en = bell(f.y, 0.01, 0.14); let wr = if end > 0.0 { bell(f.y, -b.farm * end + 0.02, 0.10) } else { 0.0 };
        let k = amp * (0.0085 * en * fold(v(a.x, f.y, f.z), v(20., 82., 30.), sd) + 0.0075 * wr * fold(f, v(18., 110., -25.), sd + 5.) + 0.0050 * fold(a, v(38., 55., 22.), sd + 9.) - 0.004); s -= k; up -= k; }
    // короткий рукав: плоскость манжеты не должна срезать плечо, когда локоть согнут круче прямого угла
    if end > 0.6 { smax(s, cut, 0.008) } else if end > 0.0 { smax(s, cut, 0.008).min(smax(up, -(a.y + b.uarm - 0.035), 0.01)) } else { smax(s, -(a.y + b.uarm * (1.0 + end)), 0.008) }
}
/// тело одежды: торс + подол-труба до hem ниже таза; толкается ногами и качается
pub struct Coat { pub th: f32, pub hem: f32, pub flare: f32, pub sway: V3, pub amp: f32, pub legs: f32, pub seed: f32 }
pub fn coat(h: &Human, p: V3, k: &Coat) -> f32 {
    let b = &h.b; let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let mut d = h.torso(p) - k.th;
    let y0 = 0.12; let y1 = -k.hem; let t = sat((y0 - e.y) / (y0 - y1)); let (sx, sz) = (k.sway.x * t * t, k.sway.z * t * t); let q = v(e.x - sx, e.y, e.z - sz); let an = q.x.atan2(q.z);
    if k.hem > 0.0 {
        let rx = b.pelv + k.th + k.flare * t; let rz = 0.116 + b.belly * 0.45 + k.th + k.flare * t; let mut el = (v(q.x / rx, 0.0, q.z / rz).len() - 1.0) * rx.min(rz);
        if k.legs > 0.0 { let l = b.limb.max(0.9); let mut g = 9.0f32; for i in 0..2 { let a = &h.s.thigh[i]; let s = &h.s.shin[i]; g = g.min(cone(p, a.o, s.o, 0.085 * l + k.legs, 0.068 * l + k.legs * 1.2)); g = g.min(cone(p, s.o, s.w(v(0., -b.shin * 0.5, 0.02)), 0.068 * l + k.legs * 1.2, 0.06 * l + k.legs * 1.6)); } el = smin(el, g, 0.10); }
        let dr = (an * 5.0 + 5.0 * noise(v(an.sin() * 1.6 + k.seed, e.y * 3.0, an.cos() * 1.6))).sin(); el -= 0.013 * t * k.amp * dr; d = smin(d, smax(el, (e.y - 0.5 * (y0 + y1)).abs() - 0.5 * (y0 - y1), 0.012), 0.07);
    }
    if d < 0.06 && k.amp > 0.0 { let lo = ss(0.16, 0.02, c.y); let x = sabs(c.x, 0.03); d -= k.amp * (0.0085 * lo * fold(c, v(16., 78., 14.), k.seed) + 0.0050 * (0.4 + 0.6 * lo) * fold(v(x, c.y, c.z), v(62., -48., 20.), k.seed + 4.0) - 0.004); }
    d.max(y1 - e.y + 0.006 * (an * 3.0 + k.seed).sin())
}
/// брюки: t — запас ткани, len — длина голени (1 — до щиколотки), wide — ширина низа
pub fn pants(h: &Human, p: V3, t: f32, len: f32, wide: f32, amp: f32) -> f32 {
    let b = &h.b; let l = b.limb.max(0.9); let e = h.s.pelvis.l(p); let mut d = ell(e, v(0., -0.02, -0.006 + b.belly * 0.2), v(b.pelv + 0.004, 0.13, 0.114 + b.belly * 0.3)) - t * 0.6;
    for i in 0..2 { let a = h.s.thigh[i].l(p); let k = h.s.shin[i].l(p); let sd = 2.7 * i as f32 + 20.0;
        let mut s = cone3(a, vs(0.0), v(0., -b.thigh, 0.), 0.080 * l + t, 0.074 * l + t, 0.056 * l + t); s = smin(s, cone3(k, vs(0.0), v(0., -b.shin * 0.98 * len, 0.), 0.056 * l + t, 0.054 * l + t, 0.040 * l + t * wide), 0.03);
        if s < 0.05 { let kn = bell(k.y, 0.0, 0.14); let an = bell(k.y, -b.shin * len + 0.02, 0.15); s -= amp * (0.0105 * kn * fold(k, v(24., 78., -30.), sd) + 0.0130 * an * fold(k, v(14., 105., 26.), sd + 3.) + 0.0055 * fold(a, v(48., 50., 12.), sd + 6.) - 0.004); s -= 0.0035 * ss(0.007, 0.0, k.x.abs()) * ss(0.0, 0.03, k.z); }
        s = smax(s, -(k.y + b.shin * len), 0.008); d = smin(d, s, if i == 0 { 0.05 } else { 0.030 }); }
    d
}
/// обувь: 0 — туфли, 1 — кроссовки, 2 — сабо. Возвращает верх и подошву
pub fn shoes(h: &Human, p: V3, kind: u32, heel: f32) -> D {
    let mut r = D::new(); let l = h.b.limb.max(0.86).min(1.08);
    for i in 0..2 { let q0 = h.s.foot[i].l(p); let bd = (q0 - v(0., -0.03, 0.05)).len() - 0.21; if bd > r.d.min(0.35) { r.add(bd.max(0.05), SHOE); continue; } let q = q0 / l; let sx = SG[i] * -0.006 * ss(0.02, 0.15, q.z); let q = v(q.x - sx, q.y, q.z);
        let mut d; let sole;
        match kind {
            1 => { d = ell(q, v(0., -0.042, 0.088), v(0.050, 0.041, 0.100)); d = smin(d, ell(q, v(0., -0.020, -0.020), v(0.043, 0.060, 0.056)), 0.05); d = smin(d, cone(q, v(0., 0.030, -0.010), v(0., -0.022, 0.055), 0.047, 0.038), 0.03); d = smax(d, (q.y - 0.034).abs().min(9.0) * 0.0 + (q.y - 0.040), 0.010);
                sole = smax(ell(v(q.x, 0.0, q.z), v(0., 0., 0.044), v(0.056, 1.0, 0.158)), (q.y + 0.069 - 0.10 * (q.z - 0.10).max(0.0)).abs() - 0.0165, 0.008); }
            2 => { d = ell(q, v(0., -0.034, 0.080), v(0.054, 0.048, 0.106)); d = smin(d, ell(q, v(0., -0.030, -0.020), v(0.044, 0.048, 0.058)), 0.05); sole = smax(ell(v(q.x, 0.0, q.z), v(0., 0., 0.042), v(0.054, 1.0, 0.154)), (q.y + 0.072).abs() - 0.013, 0.005); }
            _ => { d = ell(q, v(0., -0.047, 0.086), v(0.046, 0.034, 0.104)); d = smin(d, ell(q, v(0., -0.024, -0.022), v(0.039, 0.050, 0.054)), 0.05); d = smin(d, cone(q, v(0., 0.00, -0.010), v(0., -0.036, 0.05), 0.040, 0.034), 0.04);
                sole = smax(ell(v(q.x, 0.0, q.z), v(0., 0., 0.045), v(0.049, 1.0, 0.152)), (q.y + 0.078 - heel * 0.5 * ss(0.0, -0.03, q.z)).abs() - 0.0075 - heel * 0.5 * ss(0.0, -0.03, q.z), 0.004); }
        }
        d = smax(d, -(q.y + 0.078), 0.006); r.add(d * l, SHOE); r.add(sole * l, SOLE); }
    r
}
/// юбка: sk — длина ниже таза, fl — расклёшенность, складки-заглаженности pleat
pub fn skirt(h: &Human, p: V3, sk: f32, fl: f32, pleat: f32, sway: V3) -> f32 {
    let b = &h.b; let l = b.limb.max(0.9); let e = h.s.pelvis.l(p); let k = sat((0.08 - e.y) / (sk + 0.08)); let e = v(e.x - sway.x * k * k, e.y, e.z - sway.z * k * k); let an = e.x.atan2(e.z);
    let mut leg = 9.0f32; for i in 0..2 { let a = h.s.thigh[i].w(v(0., -b.thigh * 0.45, 0.)); let kn = h.s.shin[i].o; let e2 = h.s.shin[i].w(v(0., -b.shin * 0.8, 0.)); leg = leg.min(smin(cone(p, a, kn, 0.10 * l, 0.088 * l + 0.4 * fl), cone(p, kn, e2, 0.088 * l + 0.4 * fl, 0.074 * l + 0.8 * fl), 0.05)); }
    let rx = b.pelv + 0.012 + fl * k; let rz = 0.120 + b.belly * 0.5 + fl * k; let mut d = (v(e.x / rx, 0.0, e.z / rz).len() - 1.0) * rx.min(rz) * 0.9; d = smin(d, leg, 0.12);
    d -= 0.014 * k * (an * 7.0 + 4.0 * noise(v(an.sin() * 1.5, e.y * 2.0, an.cos() * 1.5 + 7.0))).sin() * pleat + 0.004 * fold(e, v(30., 60., 12.), 31.0) * bell(e.y, -0.02, 0.2); smax(d, (e.y - 0.08).max(-sk - e.y - 0.008 * (an * 4.0).sin()), 0.012) * 0.85
}

// ------------------------------------------------------------------ руки и позы
/// кисть: o — запястье, fd — куда смотрят пальцы, pn — куда смотрит ладонь
/// кулак в тех же осях, что и hand()
pub fn fist(q: V3, sg: f32, sz: f32) -> f32 {
    let q = v(q.x * -sg, q.y, q.z) / sz; let b = (q - v(0.01, -0.06, 0.)).len() - 0.075; if b > 0.05 { return b * sz; }
    let mut d = bx(q, v(0.004, -0.052, 0.0), v(0.019, 0.040, 0.037), 0.016); d = smin(d, cap(q, v(0., 0.02, 0.), v(0., -0.02, 0.), 0.024), 0.02);
    for i in 0..4 { let z = 0.030 - 0.0208 * i as f32; let k = 1.0 - 0.10 * (i as f32 - 1.2).abs(); let a = v(-0.010, -0.092 * k, z); let e = v(0.030, -0.096 * k, z); let g = v(0.036, -0.062, z); let t = v(0.018, -0.056, z); d = smin(d, cap(q, a, e, 0.0112), 0.004); d = smin(d, cap(q, e, g, 0.0104), 0.002); d = smin(d, cap(q, g, t, 0.0095), 0.002); }
    let j = v(0.022, -0.052, 0.050); d = smin(d, cone(q, v(0.002, -0.016, 0.028), j, 0.0145, 0.0125), 0.012); d = smin(d, cone(q, j, v(0.049, -0.072, 0.022), 0.0125, 0.0100), 0.005); d * sz
}
/// кисть клипа bang: кулак у бьющей руки, ладонь у другой
pub fn bang_hand(q: V3, f: f32, i: usize, sz: f32) -> f32 { let fr = (f * 4.0).round() as i32; if (fr < 2) == (i == 1) { fist(q, SG[i], sz * 1.04) } else { hand(q, SG[i], 0.05, 1.0, sz) } }
/// запястье: чтобы кисть не отрывалась от рукава
pub fn wrist(h: &Human, i: usize, p: V3) -> f32 { let f = &h.s.farm[i]; let l = h.b.limb; let o = h.s.hand[i].o; smin(cone(p, f.w(v(0., -h.b.farm * 0.35, 0.)), o, 0.036 * l, 0.026 * l), cone(p, o, h.s.hand[i].w(v(0., -0.03, 0.)), 0.026 * l, 0.022 * l), 0.02) }
pub fn hand_at(o: V3, fd: V3, pn: V3, sg: f32) -> Bone { let y = -fd.norm(); let x0 = pn * -sg; let x = (x0 - y * x0.dot(y)).norm(); Bone { o, x, y, z: x.cross(y) } }
/// сжатие кисти i в клипе bang
pub fn bang_curl(f: f32, i: usize) -> f32 { let fr = (f * 4.0).round() as i32; if (fr < 2) == (i == 1) { 1.45 } else { 0.06 } }
/// клип bang: стоит у стекла и колотит. Стекло в плоскости z = GLASS
pub const GLASS: f32 = 0.42;
/// f — фаза 0..1 (кадры 0,1 — левая рука персонажа, 2,3 — правая); y — высота ударов, sp — разнос рук
pub fn bang(b: &Body, f: f32, y: f32, sp: f32, lean: f32) -> Skel {
    let fr = (f * 4.0).round() as i32; let act = if fr < 2 { 1usize } else { 0 }; let hit = fr % 2 == 1; let s = SG[act]; let mut p = Pose::default(); p.lean = lean + if hit { 0.05 } else { 0.0 }; p.hunch = 0.10; p.twist = s * if hit { -0.10 } else { 0.10 }; p.neck = 0.06; p.hp = -0.10 - lean * 0.7; p.hr = s * 0.05; p.roll = s * 0.03; p.sway = s * -0.012;
    p.leg = [Leg { fl: 0.10, ab: 0.05, kn: 0.16, ft: 0.0, tw: 0.16 }, Leg { fl: -0.02, ab: 0.05, kn: 0.10, ft: 0.0, tw: 0.16 }]; let mut k = skel(b, &p);
    for i in 0..2 { let g = SG[i]; // бьющая рука — кулак ребром к стеклу, вторая прижата ладонью
        let (t, fd, pn) = if i == act { if hit { (v(g * sp, y + 0.02, GLASS - 0.10), v(g * -0.10, 0.75, 0.70), v(-g, 0.0, 0.0)) } else { (v(g * (sp + 0.06), y + 0.16, GLASS - 0.26), v(g * -0.10, 1.0, -0.05), v(-g, 0.0, 0.1)) } }
            else { (v(g * (sp + 0.03), y - 0.12, GLASS - 0.040), v(g * 0.28, 1.0, 0.12), v(0., -0.12, 1.0)) };
        k.reach(i, t, v(g * 0.50, -0.8, -0.15), b); let o = k.hand[i].o; k.hand[i] = hand_at(o, fd, pn, g); }
    k
}
pub fn torso_front(h: &Human, x: f32, y: f32, th: f32) -> V3 { let c = &h.s.chest; let mut z = 0.40; for _ in 0..60 { let d = h.torso(c.w(v(x, y, z))) - th; if d < 0.0008 { break; } z -= d * 0.9; if z < -0.1 { break; } } v(x, y, z) }
pub fn ph(f: f32) -> f32 { f * TAU }
pub const BACK: f32 = PI;
/// стандартный набор клипов жильца. mk(фаза, клип): 0 walk, 1 dbl, 2 bang, 3 face
pub fn resident(id: &'static str, w: f32, hh: f32, fs: f32, fy: f32, mk: fn(f32, u32) -> Box<dyn Figure>, head: V3) {
    let mut c = vec![
        Clip { name: "walk", n: 12, cam: Cam::walk(w, hh, false), make: Box::new(move |f| mk(f, 0)) }, Clip { name: "back", n: 12, cam: Cam::walk(w, hh, true), make: Box::new(move |f| mk(f, 0)) },
        Clip { name: "dbl", n: 12, cam: Cam::walk(w, hh, false), make: Box::new(move |f| mk(f, 1)) }, Clip { name: "bang", n: 4, cam: Cam::walk(w, hh, false), make: Box::new(move |f| mk(f, 2)) },
        Clip { name: "face", n: 1, cam: Cam::close(head + v(0., fy, 0.), fs, 3.0, 96, 112), make: Box::new(move |f| mk(f, 3)) }];
    // только для проверки глазами: PREV=<вид> подменяет первый клип (команды head и pv)
    if let Some(k) = std::env::var("PREV").ok().and_then(|s| s.parse::<u32>().ok()) { c = vec![Clip { name: "prev", n: 1, cam: Cam::close(head + v(0., fy, 0.), fs, 3.0, 96, 112), make: Box::new(move |_| mk(0.0, k)) }]; }
    run(id, c);
}
