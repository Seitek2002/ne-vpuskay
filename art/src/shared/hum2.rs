//! Общие детали жильцов student / babushka / dvornik / malchik: лицо, кисти, складки, позы, клипы.
#![allow(dead_code)]
use art::prelude::*;
use std::f32::consts::{PI, TAU};

// ---------- материалы ----------
pub const BROW: u32 = 30;
pub const DARK: u32 = 31;

// ---------- лицо ----------
#[derive(Clone, Copy)]
pub struct F2 {
    pub wide: f32, pub len: f32, pub jaw: f32, pub chinw: f32, pub chinz: f32, pub bone: f32, pub chub: f32, pub hollow: f32, pub brow: f32,
    pub nose: f32, pub nosew: f32, pub nosel: f32, pub tip: f32, pub lips: f32, pub lipw: f32, pub lipc: f32,
    pub eye: f32, pub ex: f32, pub open: f32, pub tilt: f32, pub lid: f32,
    pub age: f32, pub jowl: f32, pub mouth: f32, pub fear: f32, pub browy: f32, pub browk: f32, pub gaze: V3,
    pub skin: V3, pub lip: V3, pub iris: V3, pub browc: V3, pub stub: f32, pub tired: f32, pub fem: f32, pub blush: f32, pub redn: f32, pub freck: f32,
    pub dbl: bool, pub neckr: f32, pub ear: f32, pub gy: f32,
}
impl Default for F2 { fn default() -> F2 { F2 {
    wide: 1.0, len: 1.0, jaw: 1.0, chinw: 1.0, chinz: 0.0, bone: 1.0, chub: 0.0, hollow: 0.5, brow: 1.0,
    nose: 1.0, nosew: 1.0, nosel: 1.0, tip: 1.0, lips: 1.0, lipw: 1.0, lipc: 0.0,
    eye: 1.0, ex: 0.262, open: 1.0, tilt: 0.0, lid: 0.0,
    age: 0.0, jowl: 0.0, mouth: 0.0, fear: 0.0, browy: 0.0, browk: 1.0, gaze: v(0., 0., 1.),
    skin: rgb(0xc9a58c), lip: rgb(0x9c6a5c), iris: rgb(0x4a3a2a), browc: rgb(0x2a201a), stub: 0.0, tired: 0.4, fem: 0.0, blush: 0.5, redn: 0.3, freck: 0.0,
    dbl: false, neckr: 1.0, ear: 1.0, gy: -0.475 } } }

fn brow_y(ax: f32, f: &F2) -> f32 {
    let t = sat((ax - 0.07) / 0.42); let fe = if f.dbl { -0.4 } else { f.fear };
    0.235 + f.browy + 0.045 * bell(ax, f.ex * f.wide + 0.06, 0.26) - 0.06 * ss(0.38, 0.54, ax) + fe * (0.095 * (1.0 - t) * (1.0 - t) - 0.03 * t)
}
fn op2(mo: f32) -> f32 { mo * 0.34 }
/// честное 2D-расстояние до эллипса
#[inline] pub fn ell2(x: f32, y: f32, a: f32, b: f32) -> f32 { let k0 = v(x / a, y / b, 0.0).len(); if k0 < 0.02 { return -a.min(b); } let k1 = v(x / (a * a), y / (b * b), 0.0).len(); k0 * (k0 - 1.0) / k1 }
/// линия улыбки двойника и полуширина щели
fn grin(x: f32) -> (f32, f32) { let u = (x / 0.43).abs(); (-0.50 + 0.20 * u * u, 0.092 * (1.0 - u * u).max(0.0).sqrt()) }

pub fn face2(q: V3, f: &F2) -> D {
    let bound = q.len() - 1.42; if bound > 0.45 { return D { d: bound, m: SKIN }; }
    let mut r = D::new(); let m = q.mx(); let w = f.wide; let ln = f.len;
    let mo = if f.dbl { 0.0 } else { f.mouth };
    let op = mo * 0.34; let jy = -op;
    let mut d = ell(q, v(0., 0.25, -0.14), v(0.655 * w, 0.75, 0.80));
    d = smin(d, ell(q, v(0., -0.08, 0.20), v(0.46 * w, 0.62, 0.46)), 0.24);
    d = smin(d, cone(m, v(0.375 * w * f.jaw, -0.42 + jy * 0.3, -0.06), v(0.10 * f.chinw, -0.835 * ln + jy, 0.385), 0.12, 0.105), 0.24);
    d = smin(d, ell(q, v(0., -0.84 * ln + jy, 0.44 + f.chinz), v(0.165 * f.chinw, 0.125, 0.125)), 0.18);
    d = smin(d, ell(q, v(0., -0.50 + jy * 0.6, 0.18), v(0.36 * w * f.jaw, 0.36, 0.40)), 0.16);
    // скулы, мягкие щёки, брыли
    d = smin(d, ell(m, v(0.36 * w, -0.12, 0.38), v(0.165, 0.115, 0.17) * f.bone), 0.18);
    if f.chub > 0.0 { d = smin(d, ell(m, v(0.33 * w, -0.33, 0.33), v(0.19, 0.20, 0.19) * f.chub), 0.20); }
    if f.jowl > 0.0 { d = smin(d, ell(m, v(0.36 * w * f.jaw, -0.66 + jy * 0.6, 0.16), v(0.13, 0.17, 0.17) * f.jowl), 0.16); }
    // надбровье
    d = smin(d, cone(m, v(0.09, 0.20, 0.625), v(0.42 * w, 0.19, 0.42), 0.070 * f.brow, 0.055), 0.14);
    d = smax(d, -ell(m, v(0.86 * w, 0.14, 0.42), v(0.20, 0.34, 0.30)), 0.18);
    d = smax(d, -ell(m, v(0.56 * w, -0.44, 0.60), v(0.15, 0.24, 0.17) * (0.5 + 0.8 * f.hollow)), 0.24);
    // глазницы
    let ex = f.ex * w;
    d = smax(d, -ell(m, v(ex, 0.035, 0.745), v(0.180, 0.120, 0.165)), 0.13);
    // рот
    let my = f.gy; let hw = 0.175 * f.lipw;
    d = smin(d, ell(q, v(0., my + jy * 0.3, 0.45), v(0.24, 0.20, 0.185)), 0.18);
    let zs = 0.625 - 1.5 * m.x * m.x; let lc = f.lipc * 0.09; let bend = lc * (m.x / hw) * (m.x / hw);
    let d0;
    if f.dbl {
        d0 = d; let (gy, gh) = grin(q.x); let g = ((q.y - gy).abs() - gh) * 0.72;
        let lipr = smax((q.y - gy).abs() - gh - 0.030, d0 - 0.022, 0.02); let lipr = smax(lipr, q.x.abs() - 0.42, 0.03); d = smin(d, lipr, 0.03);
        d = smax(d, -smax(g, -(d0 + 0.10), 0.02), 0.014);
    } else if mo < 0.35 {
        let up = ell(q, v(0., my + 0.030 + bend, zs), v(hw * 1.02, 0.038 * f.lips, 0.045));
        let lo = ell(q, v(0., my - 0.043 + jy * 0.9 + bend, zs - 0.012), v(hw * 0.84, 0.047 * f.lips, 0.050));
        d = smin(d, up.min(lo), 0.035); d0 = d;
        d = smax(d, -ell(q, v(0., my - 0.004 + bend + jy * 0.45, 0.70), v(hw * 0.97, 0.009 + op * 0.5, 0.10)), 0.014);
    } else {
        let cy = my + jy * 0.46; let hh = 0.012 + op * 0.60; let rx = hw * (0.96 - 0.22 * mo);
        let ed = ell2(q.x, q.y - cy - bend, rx, hh.max(0.02));
        let ring = (ed * ed + (q.z - zs + 0.012) * (q.z - zs + 0.012)).sqrt() - 0.040 * f.lips; d = smin(d, ring, 0.05); d0 = d;
        d = smax(d, -smax(ed * 0.8, 0.30 - q.z, 0.03), 0.030);
    }
    // нос
    let nl = f.nose; let nw = f.nosew; let ny = -0.235 * f.nosel;
    d = smin(d, cone(q, v(0., 0.12, 0.605), v(0., ny + 0.02, 0.775 + 0.05 * nl), 0.050 * nw, 0.062 * nw), 0.095);
    d = smin(d, sph(q, v(0., ny - 0.01, 0.795 + 0.055 * nl), 0.068 * nw * f.tip), 0.06);
    d = smin(d, ell(m, v(0.078 * nw, ny - 0.028, 0.705), v(0.050 * nw, 0.042, 0.066)), 0.065);
    d = smax(d, -ell(m, v(0.045 * nw, ny - 0.085, 0.765), v(0.024 * nw, 0.026, 0.045)), 0.022);
    // носогубная складка
    let fold = cone(m, v(0.13, ny - 0.02, 0.66), v(0.25 + 0.03 * f.jowl, -0.52 + jy * 0.3, 0.49), 0.012, 0.012);
    if f.age > 0.15 { d = smax(d, -(fold - 0.012 * f.age), 0.045 + 0.028 * f.age); }
    if d.abs() < 0.10 {
        let k = f.age;
        // густые брови чуть выступают
        let by = brow_y(m.x, f); d -= 0.016 * f.browk * ss(0.055, 0.0, (q.y - by).abs()) * ss(0.05, 0.12, m.x) * ss(0.52, 0.40, m.x) * ss(0.2, 0.35, q.z);
        // складка верхнего века
        d += 0.012 * bell(q.y, 0.125 + 0.02 * f.open, 0.028) * bell(m.x, ex, 0.17) * ss(0.35, 0.5, q.z);
        if k > 0.05 || f.fear > 0.05 {
            let fk = k.max(0.35 * f.fear); let fh = bell(q.y, 0.50, 0.26) * bell(m.x, 0.0, 0.50) * ss(0.2, 0.45, q.z) * (0.5 + 0.5 * ((q.y + 0.03 * (m.x * 7.0).cos() + 0.015 * noise(q * 6.0)) * 58.0).sin());
            d += 0.020 * fk * fh * fh;
        }
        if k > 0.05 {
            let bag = cone(m, v(ex - 0.10, -0.130, 0.56), v(ex + 0.10, -0.110, 0.50), 0.02, 0.018); d = smin(d, bag + 0.004, 0.05 * k + 0.001);
            // гусиные лапки
            let a = v(m.x - ex - 0.13, q.y - 0.02, 0.0); let rr = a.len(); let an = a.y.atan2(a.x); d += 0.020 * k * bell(rr, 0.12, 0.13) * ss(1.4, 0.8, an.abs()) * (0.5 + 0.5 * (an * 11.0).cos()).powi(2);
            // щёчные и губные морщины (у двойника не лезут на оскал)
            let gm = if f.dbl { let (gy, gh) = grin(q.x); ss(0.05, 0.14, (q.y - gy).abs() - gh) } else { 1.0 };
            let cw = ridge(v(m.x * 5.0 + q.y * 2.0, q.y * 2.2 - m.x * 2.0, 1.0), 2); d += 0.022 * gm * k * k * ss(0.55, 0.9, cw) * bell(m.x, 0.42, 0.24) * bell(q.y, -0.40, 0.42); let am = ((m.x - 0.17) * 26.0 + 3.0 * (q.y + 0.45) * (q.y + 0.45) * 8.0 + noise(q * 5.0) * 2.0).sin(); d += 0.010 * gm * k * k * (0.5 + 0.5 * am).powi(2) * bell(m.x, 0.36, 0.17) * bell(q.y, -0.44, 0.26);
            d += 0.012 * gm * k * k * bell(q.y, my, 0.17) * ss(0.09, 0.03, (q.y - my).abs() * 0.2) * bell(m.x, 0.0, 0.24) * (0.5 + 0.5 * (q.x * 75.0).sin()) * ss(0.04, 0.09, (q.y - my).abs());
            d += 0.012 * k * (fbm(q * 9.0, 2) - 0.5);
        }
    }
    // уши
    let e = m - v(0.640 * w, -0.01, -0.10); let e = e.roty(-0.42).rotz(-0.10) / f.ear;
    let ear = smax(ell(e, vs(0.0), v(0.052, 0.180, 0.112)), -ell(e, v(0.055, 0.01, 0.015), v(0.045, 0.125, 0.07)), 0.03) * f.ear; d = smin(d, ear, 0.05);
    r.add(d, SKIN);
    // глаза и веки
    let c = v(ex, 0.030, 0.475); let er = 0.150 * f.eye; let ball = sph(m, c, er);
    let lid = sph(m, c, er + 0.022); let (flid, ftl) = if f.dbl { (0.0, f.tilt.max(0.0)) } else { (f.lid, f.tilt) }; let tilt = (m.x - ex) * (0.08 + 0.35 * ftl); let opn = if f.dbl { f.open.max(1.0) * 1.12 } else { f.open };
    let ho = v(m.x - ex, q.y - (0.022 + tilt - 0.02 * flid), 0.0); let oy = if ho.y > 0.0 { 0.056 - 0.022 * flid } else { 0.046 } * opn * f.eye;
    let hole = smax(ell(v(ho.x, ho.y, q.z), v(0., 0., 0.70), v(0.140 * f.eye, oy, 0.28)), 0.3 - q.z, 0.01);
    let lid = smax(lid, -hole, 0.012); let mut l2 = smin(r.d, lid, 0.045); l2 = smax(l2, -hole, 0.014); r.d = l2; r.add(ball, EYE);
    if f.dbl {
        let (gy, gh) = grin(q.x); let g = (q.y - gy).abs() - gh - 0.02; let u = (q.x / 0.066 + 0.5).rem_euclid(1.0) - 0.5;
        let gap = 0.030 * ss(0.36, 0.5, u.abs()) + 0.030 * ss(0.014, 0.0, (q.y - gy).abs()); let t = smax(d0 + 0.030 + gap, g * 0.8, 0.01); r.add(t * 0.8, TEETH);
    } else if mo >= 0.35 {
        let cy = my + jy * 0.46; let hh = 0.012 + op * 0.60;
        { let t = smax(ell(q, v(0., cy + hh * 0.86, 0.49), v(0.128 * f.lipw, 0.042, 0.085)), -(q.z - 0.38), 0.02); r.add(t, TEETH);
            let to = ell(q, v(0., cy - hh * 0.95, 0.44), v(0.10 * f.lipw, 0.05 + hh * 0.25, 0.12)); r.add(to, MOUTH); }
    }
    r
}
pub fn fsurf(q: V3, f: &F2, m: u32) -> Surf {
    let a = q.mx(); let ex = f.ex * f.wide; let mo = if f.dbl { 0.0 } else { f.mouth };
    if m == EYE {
        let side = if q.x < 0.0 { -1.0 } else { 1.0 }; let n = (q - v(side * ex, 0.030, 0.475)).norm(); let gl = ss(0.984, 0.994, n.dot(v(-0.26, 0.24, 0.935).norm()));
        if f.dbl { let g2 = ss(0.90, 1.0, n.dot(v(0.45, -0.35, 0.82).norm())) * 0.05; let g3 = ss(0.9905, 0.998, n.dot(v(-0.26, 0.30, 0.920).norm())); return Surf::new(vs(0.003 + g2 * 0.6).lerp(vs(0.60), g3)).spec(0.6, 40.0); } let g = f.gaze.norm(); let k = n.dot(g);
        let c = if k > 0.978 { vs(0.006) } else if k > 0.900 { f.iris * (0.55 + 1.1 * ss(0.975, 0.91, k)) } else { rgb(0xd2c7ba) * (0.72 + 0.25 * ss(0.4, 0.8, k)) };
        let c = c.lerp(rgb(0xa8685c), 0.25 * ss(0.85, 0.5, k) * (0.4 + f.tired)); return Surf::new(c.lerp(vs(0.80), gl)).spec(0.9, 60.0); }
    if m == TEETH { let c = if f.dbl { let (gy, _) = grin(q.x); let u = (q.x / 0.066 + 0.5).rem_euclid(1.0) - 0.5; let g = ss(0.36, 0.48, u.abs()).max(ss(0.013, 0.002, (q.y - gy).abs())); rgb(0xd6ccb0).lerp(rgb(0x140b08), g) } else { rgb(0xb9ad92) }; return Surf::new(c).spec(0.35, 30.0); }
    if m == MOUTH { return Surf::new(rgb(0x6a2a2a)).spec(0.3, 20.0); }
    let skin = if f.dbl { let l = f.skin.lum(); f.skin.lerp(v(l * 0.98, l * 1.02, l * 1.0), 0.93) * 0.66 } else { f.skin };
    let mut c = skin; let n1 = fbm(q * 5.0, 3); let n2 = noise(q * 26.0);
    c = c * (0.86 + 0.22 * n1 + 0.08 * n2);
    let live = if f.dbl { 0.12 } else { 1.0 };
    let warm = bell(a.x, 0.37, 0.30) * bell(q.y, -0.20, 0.30) * f.blush + ss(0.60, 0.70, a.x) * 0.5; c = c.lerp(c * v(1.14, 0.76, 0.70), sat(warm) * live);
    let rn = bell(q.x, 0.0, 0.17 * f.nosew) * bell(q.y, -0.24 * f.nosel, 0.19) * ss(0.55, 0.72, q.z) * f.redn; c = c.lerp(c * v(1.12, 0.52, 0.48), sat(rn) * live);
    if f.freck > 0.0 { let fr = ss(0.62, 0.78, noise(q * 44.0)) * bell(a.x, 0.20, 0.36) * bell(q.y, -0.13, 0.22); c = c.lerp(c * v(0.72, 0.52, 0.40), sat(fr * f.freck) * live); }
    // круги под глазами
    let te = bell(a.x, ex, 0.21) * bell(q.y, -0.06, 0.16) * ss(0.2, 0.45, q.z); let tk = if f.dbl { 0.9 } else { f.tired }; c = c.lerp(c * if f.dbl { v(0.45, 0.44, 0.48) } else { v(0.62, 0.50, 0.54) }, sat(te * tk * 1.1));
    if f.dbl { let se = bell(a.x, ex, 0.24) * bell(q.y, 0.05, 0.20) * ss(0.2, 0.45, q.z); c = c * (1.0 - 0.45 * se); }
    // ресницы и веко
    let lt = 0.022 + (a.x - ex) * (0.08 + 0.35 * f.tilt) + 0.054 * f.open * f.eye * (1.0 - ((a.x - ex) / (0.150 * f.eye)).powi(2)).max(0.0).sqrt();
    let up = bell(q.y, lt + 0.010, 0.026 + 0.010 * f.fem) * ss(0.175, 0.14, (a.x - ex).abs()) * ss(0.45, 0.55, q.z); c = c * (1.0 - (0.42 + 0.45 * f.fem) * sat(up * 1.4));
    if f.age > 0.3 { let k = f.age; let sp = ss(0.70, 0.80, noise(q * 9.0 + vs(5.0))) * k * 0.5; c = c.lerp(c * v(0.70, 0.55, 0.45), sp); }
    if f.stub > 0.0 { let s = ss(-0.30, -0.45, q.y) * ss(-0.05, 0.12, q.z) + bell(q.x, 0.0, 0.2) * bell(q.y, -0.38, 0.07) * 0.8; let s = sat(s) * (0.55 + 0.45 * noise(q * 60.0)); c = c.lerp(c * v(0.52, 0.53, 0.56), sat(s * f.stub)); }
    // губы
    let my = f.gy; let hw = 0.175 * f.lipw; let jy = -mo * 0.34; let lc = f.lipc * 0.09 * (a.x / hw).powi(2);
    let lm = if f.dbl { let (gy, gh) = grin(q.x); ss(0.035, 0.0, (q.y - gy).abs() - gh) * ss(0.45, 0.35, a.x) * 0.8 }
        else if mo < 0.35 { let u = sat(a.x / (hw * 1.04)); let hu = 0.030 + 0.046 * f.lips * (1.0 - u * u); ss(hu + 0.018, hu - 0.026, (q.y - my + 0.006 - lc - jy * 0.42).abs() - op2(mo) * 0.5) * ss(hw * 1.12, hw * 0.86, a.x) }
        else { let cy = my + jy * 0.46; let hh = 0.012 + mo * 0.34 * 0.60; let rx = hw * (0.96 - 0.22 * mo); ss(0.062, 0.040, ell2(q.x, q.y - cy - lc, rx, hh.max(0.02))) } * ss(0.40, 0.50, q.z);
    let lipc = if f.dbl { rgb(0x4a3c3c) } else { f.lip }; c = c.lerp(lipc * (0.85 + 0.3 * n2), sat(lm * (0.62 + 0.38 * f.fem)));
    if mo >= 0.05 && mo < 0.35 { let e = ell2(q.x, q.y - (my - 0.004 + lc + jy * 0.45), hw * 0.97, 0.009 + mo * 0.17); if q.z > 0.3 { c = c.lerp(rgb(0x1c0607), ss(0.006, -0.012, e) * ss(0.62, 0.57, q.z + 1.5 * a.x * a.x)); } }
    if mo >= 0.35 { let cy = my + jy * 0.46; let hh = 0.012 + mo * 0.34 * 0.60; let rx = hw * (0.96 - 0.22 * mo); let e = ell2(q.x, q.y - cy - lc, rx, hh.max(0.02)); if q.z < 0.66 && q.z > 0.25 { c = c.lerp(rgb(0x1c0607), ss(0.004, -0.018, e) * ss(0.60, 0.545, q.z).max(ss(0.0, -0.03, e))); } }
    // брови
    let by = brow_y(a.x, f); let bw = 0.050 * f.browk * (1.0 - 0.45 * ss(0.30, 0.48, a.x));
    let b = ss(bw, bw * 0.35, (q.y - by).abs()) * ss(0.06, 0.12, a.x) * ss(0.53, 0.42, a.x) * ss(0.2, 0.35, q.z); let b = b * (0.62 + 0.38 * noise(v(q.x * 40.0 + q.y * 30.0, q.y * 14.0, 0.0)));
    c = c.lerp(f.browc, sat(b * 1.35) * sat(f.browk * 1.6));
    // глубина морщин
    if f.age > 0.05 { let fold = cone(a, v(0.13, -0.27, 0.66), v(0.25 + 0.03 * f.jowl, -0.52, 0.49), 0.0, 0.0); c = c * (1.0 - 0.38 * f.age * ss(0.075, 0.01, fold)); }
    if f.age > 0.3 { let k = f.age; let a2 = v(a.x - ex - 0.13, q.y - 0.02, 0.0); let an = a2.y.atan2(a2.x); let cf = bell(a2.len(), 0.12, 0.13) * ss(1.4, 0.8, an.abs()) * (0.5 + 0.5 * (an * 11.0).cos()).powi(3);
        let fh = bell(q.y, 0.50, 0.26) * bell(a.x, 0.0, 0.50) * (0.5 + 0.5 * ((q.y + 0.03 * (a.x * 7.0).cos() + 0.015 * noise(q * 6.0)) * 58.0).sin()).powi(3);
        let am = ((a.x - 0.17) * 26.0 + 3.0 * (q.y + 0.45) * (q.y + 0.45) * 8.0 + noise(q * 5.0) * 2.0).sin(); let ch = (0.5 + 0.5 * am).powi(3) * bell(a.x, 0.36, 0.17) * bell(q.y, -0.44, 0.26);
        let li = bell(q.y, f.gy, 0.17) * bell(a.x, 0.0, 0.24) * (0.5 + 0.5 * (q.x * 75.0).sin()).powi(3) * ss(0.05, 0.09, (q.y - f.gy).abs()); let mk = if f.dbl { let (gy, gh) = grin(q.x); ss(0.05, 0.14, (q.y - gy).abs() - gh) } else { 1.0 }; c = c.lerp(c * v(0.52, 0.42, 0.38), sat((cf + fh * 0.7 + (ch * 0.8 + li * 0.6) * mk) * k * k * 0.75)); }
    Surf::new(c).spec(if f.dbl { 0.30 } else { 0.16 }, 14.0).sss(if f.dbl { 0.2 } else { 0.55 })
}
pub fn neck2(s: &Skel, b: &Body, p: V3, k: f32, age: f32) -> f32 {
    let n = s.neck.l(p); let mut d = cone(n, v(0., -0.07, -0.008), v(0., b.neck + 0.05, -0.014), 0.058 * k, 0.047 * k);
    if age > 0.3 && d < 0.05 { d = smin(d, cone(n.mx(), v(0.012, -0.05, 0.045 * k), v(0.030, b.neck + 0.03, 0.030 * k), 0.006, 0.008), 0.02); d += 0.0025 * age * ridge(v(n.x * 20.0, n.y * 55.0, n.z * 20.0), 2); } d
}
pub fn skin_body(f: &F2, q: V3) -> Surf { let nz = fbm(q * 40.0, 2); Surf::new(f.skin * (0.80 + 0.25 * nz) * v(1.0, 0.91, 0.87)).spec(0.12, 14.0).sss(0.5) }

// ---------- волосы ----------
/// пряди: шум вдоль направления роста. c — координата поперёк пряди, y — вдоль
#[inline] pub fn strands(c: V3, y: f32) -> f32 { 0.55 * noise(v(c.x * 7.0, c.y * 7.0 + c.z * 7.0, y * 1.2)) + 0.30 * noise(v(c.x * 19.0, c.y * 19.0 + c.z * 19.0, y * 2.0 + 4.0)) + 0.15 * noise(v(c.x * 46.0, c.y * 46.0 + c.z * 46.0, y * 3.0 + 9.0)) }

// ---------- ткань ----------
/// мягкая складка 0..1 (гребень по нулевой линии шума, без острых «вен»)
#[inline] pub fn soft(q: V3) -> f32 { let w = noise(q * 0.6 + v(3.1, 7.7, 1.9)); let a = noise(v(q.x + w * 1.3, q.y + w * 1.6, q.z)) * 2.0 - 1.0; 1.0 - (a * a * 1.8 + 0.02).sqrt().min(1.0) }
/// заломы на сгибе: q — координаты кости, у которой сгиб в y=0
#[inline] pub fn bend(q: V3, w: f32, fr: f32) -> f32 { let a = q.x.atan2(q.z); let s = ((q.y + 0.012 * (a * 2.0).sin() + 0.02 * noise(v(a * 1.5, q.y * 12.0, 2.0))) * fr).sin(); (0.5 + 0.5 * s) * bell(q.y, 0.0, w) }
/// эллиптический цилиндр вдоль y в локальных координатах: полуоси rx, rz
#[inline] pub fn oval(e: V3, rx: f32, rz: f32) -> f32 { (v(e.x / rx, 0.0, e.z / rz).len() - 1.0) * rx.min(rz) }
#[inline] pub fn slab(y: f32, y0: f32, y1: f32) -> f32 { (y - 0.5 * (y0 + y1)).abs() - 0.5 * (y1 - y0) }
/// 2D прямоугольник со скруглением
#[inline] pub fn r2(x: f32, y: f32, hx: f32, hy: f32, r: f32) -> f32 { let a = x.abs() - hx + r; let b = y.abs() - hy + r; (a.max(0.0) * a.max(0.0) + b.max(0.0) * b.max(0.0)).sqrt() + a.max(b).min(0.0) - r }
#[inline] pub fn line(x: f32, w: f32) -> f32 { ss(w, w * 0.4, x.abs()) }
/// ткань: плетение + грязь, q — локальные координаты кости (чтобы рисунок не плыл)
pub fn fab(c: V3, q: V3, dirt: f32) -> V3 { let wv = 0.90 + 0.20 * noise(q * 240.0); let g = ss(0.42, 0.72, fbm(q * 7.0 + vs(4.0), 3)); c * wv * (1.0 - 0.5 * dirt * g) * (0.86 + 0.28 * fbm(q * 2.6 + vs(9.0), 2)) }

// ---------- кисти и позы ----------
pub fn palm(o: V3, i: usize, tilt: f32, pitch: f32) -> Bone { let up = v(-SG[i] * tilt.sin(), tilt.cos(), 0.0).rotx(pitch); let fw = v(0., 0., 1.).rotx(pitch); let y = -up; let x = fw * -SG[i]; Bone { o, x, y, z: x.cross(y) } }
/// кулак «молотком»: ребро ладони к стеклу
pub fn fist(o: V3, i: usize, tilt: f32) -> Bone { let up = v(-SG[i] * tilt.sin(), tilt.cos(), 0.0); let y = -up; let z = v(0., 0., -1.); Bone { o, x: y.cross(z), y, z } }
/// Поза «колотит в стекло»: fr 0..3; удар в кадрах 0 (рука i1) и 2 (рука i0). zg — плоскость стекла
pub fn bang_pose(b: &Body, fr: usize, lean: f32, hunch: f32, hit: [V3; 2], back: V3, fists: bool, zg: f32) -> Skel {
    let k = [1.0f32, 0.35, 1.0, 0.35][fr]; let sd = if fr < 2 { 1usize } else { 0 };
    let mut p = Pose::default(); p.lean = lean + 0.025 * k; p.hunch = hunch; p.hp = -0.75 * (lean + hunch) + 0.05 * k; p.twist = -SG[sd] * 0.10 * k; p.roll = SG[sd] * 0.03 * k; p.hr = SG[sd] * 0.05; p.hy = -SG[sd] * 0.05;
    p.leg[0] = Leg { fl: 0.16, ab: 0.05, kn: 0.12, ft: 0.0, tw: 0.12 }; p.leg[1] = Leg { fl: -0.12, ab: 0.05, kn: 0.10, ft: 0.0, tw: 0.16 };
    let mut s = skel(b, &p);
    for i in 0..2 {
        let q = if i == sd { k } else { [0.0f32, 0.25, 0.0, 0.25][fr] }; let h = hit[i]; let t = v(h.x, h.y, zg).lerp(v(h.x + back.x * SG[i], h.y + back.y, zg + back.z), 1.0 - q);
        s.reach(i, t, v(SG[i] * 0.42, -1.0, -0.10), b); let o = s.hand[i].o; let ti = 0.10 + 0.12 * (1.0 - q);
        s.hand[i] = if fists { fist(o, i, ti) } else { palm(o, i, ti, -0.25 * (1.0 - q)) };
    }
    s
}
pub fn hand2(s: &Skel, i: usize, p: V3, curl: f32, k: f32, sz: f32) -> f32 { hand(s.hand[i].l(p), SG[i], curl, k, sz) }

/// цветы: вектор до ближайшего центра, расстояние, случайное число
pub fn flw(p: V3) -> (V3, f32, f32) { let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32); let mut b = (vs(0.0), 9.0f32, 0.0f32);
    for i in -1..=1 { for j in -1..=1 { for k in -1..=1 { let (a, c, e) = (x + i, y + j, z + k); let q = v(a as f32 + 0.2 + 0.6 * h3(a, c, e), c as f32 + 0.2 + 0.6 * h3(a + 57, c, e), e as f32 + 0.2 + 0.6 * h3(a, c + 113, e)); let r = p - q; let l = r.len(); if l < b.1 { b = (r, l, h3(a, c, e + 7)); } } } } b }
/// юбка с длиной len, тянется за ногами
pub fn skirt(s: &Skel, b: &Body, p: V3, len: f32, flare: f32, fold: f32) -> f32 {
    let e = s.pelvis.l(p); let k = sat((0.08 - e.y) / (len + 0.08)); let an = e.x.atan2(e.z); let mut leg = 9.0f32;
    for i in 0..2 { let a = s.thigh[i].w(v(0., -b.thigh * 0.45, 0.)); let kn = s.shin[i].o; let e2 = s.shin[i].w(v(0., -b.shin * 0.8, 0.)); leg = leg.min(smin(cone(p, a, kn, 0.095, 0.085 + 0.4 * flare), cone(p, kn, e2, 0.085 + 0.4 * flare, 0.07 + 0.8 * flare), 0.05)); }
    let rx = b.pelv + 0.012 + flare * k; let rz = 0.120 + b.belly * 0.5 + flare * k; let mut d = oval(e, rx, rz) * 0.9; d = smin(d, leg, 0.10);
    if d < 0.06 { let w = (an * 8.0 + 2.2 * noise(v(an.sin() * 2.0, e.y * 2.5, an.cos() * 2.0))).sin(); d += (0.014 * k * k * w + 0.004 * k * (an * 19.0 + 1.0).sin() - 0.008 * soft(v(e.x * 7.0, e.y * 8.0, e.z * 7.0)) * (1.0 - k)) * fold; }
    smax(d, (e.y - 0.08).max(-len - e.y - 0.012 * (an * 5.0).sin()), 0.012) * 0.85
}
/// кожа: голова и шея без шва, иначе кисть
pub fn skin_at(s: &Skel, b: &Body, f: &F2, p: V3, m: u32) -> Surf { let q = s.head.l(p) / (HU * b.head); if m != SKIN || q.len() < 2.3 { fsurf(q, f, m) } else { let i = if (p - s.hand[0].o).len() < (p - s.hand[1].o).len() { 0 } else { 1 }; skin_body(f, s.hand[i].l(p)) } }

// ---------- клипы и отладка ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Walk, Dbl, Bang(usize), Face }
pub type Make = fn(f32, Mode) -> Box<dyn Figure>;
/// Ускоритель: вдали от поверхности расстояние берётся из заранее посчитанной сетки (3 см), вблизи — точная форма.
struct Fast { f: Box<dyn Figure>, g: Vec<f32> }
const GH: f32 = 0.03; const GN: [usize; 3] = [46, 76, 54]; const G0: V3 = v(-0.675, -0.12, -0.80); const GCUT: f32 = 0.055;
impl Fast {
    fn new(f: Box<dyn Figure>) -> Fast { let nx = std::sync::atomic::AtomicUsize::new(0); let rows: Vec<std::sync::Mutex<Vec<f32>>> = (0..GN[1]).map(|_| std::sync::Mutex::new(vec![])).collect();
        std::thread::scope(|s| { for _ in 0..threads() { s.spawn(|| loop { let y = nx.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if y >= GN[1] { break; } let mut r = Vec::with_capacity(GN[0] * GN[2]);
            for z in 0..GN[2] { for x in 0..GN[0] { r.push(f.map(G0 + v(x as f32, y as f32, z as f32) * GH).d); } } *rows[y].lock().unwrap() = r; }); } });
        Fast { f, g: rows.into_iter().flat_map(|r| r.into_inner().unwrap()).collect() } }
}
impl Figure for Fast {
    fn map(&self, p: V3) -> D {
        let q = (p - G0) / GH; let c = |a: f32, n: usize| a.max(0.0).min(n as f32 - 1.001); let e = v(c(q.x, GN[0]), c(q.y, GN[1]), c(q.z, GN[2])); let o = (q - e).len() * GH;
        let (x, y, z) = (e.x as usize, e.y as usize, e.z as usize); let (u, w, t) = (e.x - x as f32, e.y - y as f32, e.z - z as f32); let i = x + GN[0] * (z + GN[2] * y); let (dz, dy) = (GN[0], GN[0] * GN[2]); let g = &self.g;
        let l = |k: usize| mix(mix(g[k], g[k + 1], u), mix(g[k + dz], g[k + dz + 1], u), t); let d = mix(l(i), l(i + dy), w);
        if d > GCUT { return D { d: if o > 0.001 { (d * d + o * o).sqrt() } else { d } * 0.98, m: 0 }; } self.f.map(p)
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf { self.f.surf(p, n, m) }
}
pub fn clips(mk0: Make, w: f32, face: V3, fsz: f32) -> Vec<Clip<'static>> {
    let mk = move |f: f32, m: Mode| -> Box<dyn Figure> { let g = mk0(f, m); if std::env::var("SLOW").is_ok() { g } else { Box::new(Fast::new(g)) } };
    let c = Cam::walk(w, 2.05, false); let b = Cam::walk(w, 2.05, true);
    vec![
        Clip { name: "walk", n: 12, cam: c, make: Box::new(move |f| mk(f, Mode::Walk)) },
        Clip { name: "back", n: 12, cam: b, make: Box::new(move |f| mk(f, Mode::Walk)) },
        Clip { name: "dbl", n: 12, cam: c, make: Box::new(move |f| mk(f, Mode::Dbl)) },
        Clip { name: "bang", n: 4, cam: c, make: Box::new(move |f| mk(0.0, Mode::Bang((f * 4.0).round() as usize % 4))) },
        Clip { name: "face", n: 1, cam: Cam::close(face, fsz, 3.0, 96, 112), make: Box::new(move |f| mk(f, Mode::Face)) },
    ]
}
pub fn dev(name: &str, mk0: Make, cl: Vec<Clip>) {
    let mk = move |f: f32, m: Mode| -> Box<dyn Figure> { Box::new(Fast::new(mk0(f, m))) };
    let a: Vec<String> = std::env::args().skip(1).collect(); let f = |i: usize, d: f32| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d); let bg = v(0.012, 0.013, 0.014); let t0 = std::time::Instant::now();
    let md = |s: &str, i: usize| match s { "dbl" => Mode::Dbl, "bang" => Mode::Bang(i), "face" => Mode::Face, _ => Mode::Walk };
    match a.get(0).map(|s| s.as_str()).unwrap_or("") {
        // heads <клип> [y] [size]: портрет с 4 сторон
        "heads" => { let m = a.get(1).cloned().unwrap_or("face".into()); let fg = mk(0.0, md(&m, 0)); let (y, sz) = (f(2, 1.62), f(3, 0.40)); let mut o = Img::new(300 * 4, 360, [0, 0, 0, 255]);
            for (i, yaw) in [0.0f32, 0.65, 1.57, PI].iter().enumerate() { let cm = Cam::close(v(0., y, f(4, 0.0)), sz, 3.0, 300, 360).turn(*yaw, 0.0); o.blit(&render(&*fg, &cm, 2).lit([0.95, 0.45, 0.35], bg), i * 300, 0); }
            let p = format!("out/{name}/dev_heads.png"); o.save(&p); println!("{p}"); }
        // close <клип> [y] [size]: крупно анфас и три четверти
        "close" => { let m = a.get(1).cloned().unwrap_or("face".into()); let fg = mk(0.0, md(&m, f(4, 0.0) as usize)); let (y, sz) = (f(2, 1.62), f(3, 0.30)); let mut o = Img::new(480 * 2, 540, [0, 0, 0, 255]);
            for (i, yaw) in [0.0f32, 0.75].iter().enumerate() { let cm = Cam::close(v(0., y, 0.0), sz, 3.0, 480, 540).turn(*yaw, 0.0); o.blit(&render(&*fg, &cm, 1).lit([0.95, 0.45, 0.35], bg), i * 480, 0); }
            let p = format!("out/{name}/dev_close.png"); o.save(&p); println!("{p}"); }
        // probe <клип> <фаза> <x> <y>: что видит луч в точке мира (отладка)
        "probe" => { let m = a.get(1).cloned().unwrap_or("walk".into()); let fg = mk0(f(2, 0.0), md(&m, 0)); let (x, y) = (f(3, 0.0), f(4, 1.35)); for dy in -3..=3 { for dx in -3..=3 { let p0 = v(x + dx as f32 * 0.003, y + dy as f32 * 0.004, 0.0); let e = v(0., 1.35, 5.0); let rd = (p0 - e).norm(); let mut t = 3.4; let mut o = (0u32, 0.0f32); for _ in 0..200 { let d = fg.map(e + rd * t); if d.d < 0.0007 { o = (d.m, (e + rd * t).z); break; } t += d.d * 0.82; if t > 6.8 { break; } } print!("{}:{:.3} ", o.0, o.1); } println!(); } }
        // views <клип> [фаза 0..1 или кадр bang]: фигура с 5 сторон
        "views" => { let m = a.get(1).cloned().unwrap_or("walk".into()); let ph = f(2, 0.0); let fg = mk(ph, md(&m, ph as usize)); let (w, h) = (330, 560); let mut o = Img::new(w * 5, h, [0, 0, 0, 255]);
            for (i, yaw) in [0.0f32, 0.7, 1.57, 2.45, PI].iter().enumerate() { let mut cm = Cam::walk(1.2, 2.05, false).turn(*yaw, 0.0); cm.ppm = 273.0; cm.w = w; cm.h = h; o.blit(&render(&*fg, &cm, 2).lit([0.95, 0.45, 0.35], bg), i * w, 0); }
            let p = format!("out/{name}/dev_views.png"); o.save(&p); println!("{p}"); }
        // mini: все клипы в размере игры (60 и 120 пикселей)
        "strip" => { let m = a.get(1).cloned().unwrap_or("walk".into()); let mut o: Option<Img> = None; for i in 0..12 { let ph = i as f32 / 12.0; let mut cm = Cam::walk(f(2, 1.2), 2.05, f(3, 0.0) > 0.0); cm.ppm *= 0.5; cm.w /= 2; cm.h /= 2; let im = render(&*mk(ph, md(&m, i % 4)), &cm, 2).lit([0.95, 0.45, 0.35], bg); let o = o.get_or_insert_with(|| Img::new(im.w * 12, im.h, [0, 0, 0, 255])); o.blit(&im, i * im.w, 0); }
            let p = format!("out/{name}/dev_strip.png"); o.unwrap().save(&p); println!("{p}"); }
        _ => { run(name, cl); return; }
    }
    println!("{:.1} c", t0.elapsed().as_secs_f32());
}
pub fn tau(f: f32) -> f32 { f * TAU }

// ---------- общие части одежды ----------
/// рукав: r — радиусы у плеча, локтя, середины предплечья, запястья; end — доля предплечья
pub fn sleeve(s: &Skel, b: &Body, p: V3, i: usize, r: [f32; 4], end: f32, fold: f32) -> f32 {
    let a = s.uarm[i].l(p); let f = s.farm[i].l(p); let fe = b.farm * end;
    let mut d = smin(cone(a, vs(0.0), v(0., -b.uarm, 0.), r[0], r[1]), cone3(f, vs(0.0), v(0., -fe, 0.), r[1], r[2], r[3]), 0.03);
    if d < 0.05 && fold > 0.0 { let w = ss(-0.04, 0.04, f.y); let g = |q: V3, o: f32| soft(v(q.x * 11.0 + o, q.y * 13.0 + q.x * 6.0, q.z * 11.0)); let q2 = v(f.x, f.y - b.uarm, f.z);
        d -= fold * (0.0075 * bend(f, 0.12, 78.0) + 0.010 * mix(g(q2, i as f32 * 9.0), g(a, i as f32 * 9.0), w) + 0.005 * bend(v(f.x, f.y + fe - 0.03, f.z), 0.06, 95.0)); }
    smax(d, -(f.y + fe), 0.006)
}
/// штанина: r — радиусы: пах, середина бедра, колено, икра, низ; end — доля голени
pub fn trouser(s: &Skel, b: &Body, p: V3, i: usize, r: [f32; 5], end: f32, fold: f32) -> f32 {
    let a = s.thigh[i].l(p); let k = s.shin[i].l(p); let se = b.shin * end;
    let mut d = smin(cone3(a, vs(0.0), v(0., -b.thigh, 0.), r[0], r[1], r[2]), cone3(k, vs(0.0), v(0., -se, 0.), r[2], r[3], r[4]), 0.03);
    if d < 0.05 && fold > 0.0 { let w = ss(-0.05, 0.05, k.y); let g = |q: V3, o: f32| soft(v(q.x * 8.0 + o, q.y * 9.0 - q.x * 5.0, q.z * 8.0)); let q2 = v(k.x, k.y - b.thigh, k.z);
        d -= fold * (0.008 * bend(k, 0.11, 62.0) * ss(-0.05, 0.03, -k.z + 0.02) + 0.004 * bend(k, 0.10, 62.0) + 0.012 * mix(g(q2, i as f32 * 7.0 + 3.0), g(a, i as f32 * 7.0 + 3.0), w) + 0.009 * bend(v(k.x, k.y + se - 0.05, k.z), 0.08, 75.0)); }
    smax(d, -(k.y + se), 0.006)
}
/// какая нога/рука ближе к точке
pub fn near_leg(s: &Skel, p: V3) -> usize { let f = |i: usize| { let k = s.shin[i].l(p); let a = s.thigh[i].l(p); let r = |q: V3| (q.x * q.x + q.z * q.z).sqrt(); if k.y < 0.0 { r(k) } else { r(a) } }; if f(0) < f(1) { 0 } else { 1 } }
/// координаты ткани штанины без разрыва в колене
pub fn leg_uv(s: &Skel, b: &Body, p: V3, i: usize) -> V3 { let k = s.shin[i].l(p); if k.y < 0.0 { v(k.x, k.y - b.thigh, k.z) } else { s.thigh[i].l(p) } }
pub fn arm_uv(s: &Skel, b: &Body, p: V3, i: usize) -> V3 { let k = s.farm[i].l(p); if k.y < 0.0 { v(k.x, k.y - b.uarm, k.z) } else { s.uarm[i].l(p) } }
