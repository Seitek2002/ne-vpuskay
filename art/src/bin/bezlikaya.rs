//! Безликая: подменыш. norm — спокойная женщина в сером плаще; walk — вместо лица кожа, закрученная воронкой в чёрную дыру.
use art::prelude::*;
#[path = "../shared/dem4.rs"] mod dem4;
use dem4::*;
use std::f32::consts::{PI, TAU};
const CO: u32 = 40; const BLT: u32 = 41; const BUC: u32 = 42; const STO: u32 = 43; const SHO: u32 = 44; const SOL: u32 = 45; const NAIL: u32 = 46; const FL: u32 = 47; const THR: u32 = 48; const FANG: u32 = 49; const HND: u32 = 50; const LIN: u32 = 51; const INF: u32 = 52; const INH: u32 = 53;
/// центр воронки в единицах головы
const FC: V3 = v(0.0, -0.12, 0.0);
/// размер лица на дне глотки
const INS: f32 = 0.46;
/// Миловидное женское лицо (norm): форма и расстояние до губ
fn face_w(q: V3) -> (D, f32, f32) {
    let mut r = D::new(); let b = q.len() - 1.40; if b > 0.5 { return (D { d: b, m: SKIN }, 9.0, 9.0); } let m = q.mx(); let sm = 0.046; let my = -0.462;
    let mut d = ell(q, v(0., 0.24, -0.13), v(0.635, 0.75, 0.79)); d = smin(d, ell(q, v(0., -0.17, 0.16), v(0.435, 0.59, 0.495)), 0.20); d = smin(d, ell(m, v(0.265, -0.19, 0.40), v(0.180, 0.175, 0.18)), 0.16);
    d = smin(d, cone(m, v(0.295, -0.34, -0.02), v(0.070, -0.775, 0.41), 0.100, 0.080), 0.17); d = smin(d, ell(q, v(0., -0.775, 0.445), v(0.115, 0.090, 0.090)), 0.17); d = smin(d, cone(m, v(0.08, 0.21, 0.615), v(0.40, 0.21, 0.43), 0.060, 0.05), 0.13);
    d = smax(d, -ell(m, v(0.84, 0.14, 0.42), v(0.20, 0.34, 0.30)), 0.16); d = smax(d, -ell(m, v(0.255, 0.045, 0.765), v(0.175, 0.108, 0.150)), 0.12);
    d = smin(d, ell(m, v(0.235, -0.42, 0.335), v(0.165, 0.20, 0.165)), 0.16); d = smin(d, ell(q, v(0., my + 0.005, 0.462), v(0.225, 0.170, 0.170)), 0.16); d = smax(d, -cone(q, v(0., -0.32, 0.700), v(0., -0.405, 0.668), 0.010, 0.016), 0.035);
    let up = smin(ell(m, v(0.052, my + 0.024, 0.618), v(0.078, 0.023, 0.034)), cone(m, v(0.09, my + 0.018, 0.610), v(0.176, my + 0.004 + sm, 0.555), 0.019, 0.008), 0.02); let lo = smin(ell(q, v(0., my - 0.036, 0.610), v(0.128, 0.032, 0.038)), cone(m, v(0.09, my - 0.026, 0.602), v(0.170, my + sm - 0.004, 0.552), 0.021, 0.007), 0.025); let lips = up.min(lo);
    d = smin(d, lips, 0.018); let ly = my - 0.002 + sm * (m.x / 0.176).powi(2); d = smax(d, -ell(v(q.x, q.y - ly + my, q.z), v(0., my, 0.675), v(0.172, 0.0065, 0.085)), 0.010); d = smax(d, -sph(m, v(0.198, my + sm + 0.004, 0.552), 0.010), 0.035);
    d = smin(d, cone(q, v(0., 0.12, 0.595), v(0., -0.19, 0.755), 0.036, 0.046), 0.085); d = smin(d, sph(q, v(0., -0.212, 0.772), 0.054), 0.04); d = smin(d, ell(m, v(0.064, -0.236, 0.705), v(0.038, 0.034, 0.048)), 0.035); d = smax(d, -ell(m, v(0.033, -0.270, 0.735), v(0.019, 0.018, 0.035)), 0.015);
    let e = m - v(0.632, 0.0, -0.10); let e = e.roty(-0.45).rotz(-0.10); d = smin(d, smax(ell(e, vs(0.0), v(0.05, 0.165, 0.105)), -ell(e, v(0.055, 0.01, 0.015), v(0.045, 0.115, 0.065)), 0.03), 0.05); r.add(d, SKIN);
    let c = v(0.255, 0.032, 0.492); let er = 0.152; let tilt = (m.x - 0.255) * 0.16; let hole = ell(m, v(0.255, 0.024 + tilt, 0.70), v(0.134, 0.058, 0.28)); let lid = smax(sph(m, c, er + 0.020), -hole, 0.010); r.d = smax(smin(r.d, lid, 0.045), -hole, 0.012); r.add(sph(m, c, er), EYE); (r, lips, hole)
}
fn face_w_surf(q: V3, f: &Face, m: u32) -> Surf {
    let a = q.mx(); let (_, lips, hole) = face_w(q); if m == EYE { let side = if q.x < 0.0 { -1.0 } else { 1.0 }; let n = (q - v(side * 0.255, 0.032, 0.492)).norm(); let k = n.dot(v(0.0, -0.01, 1.0).norm()); let mut c = if k > 0.976 { vs(0.006) } else if k > 0.885 { f.iris * (0.55 + 0.9 * ss(0.975, 0.90, k)) * (0.8 + 0.4 * noise(n * 40.0)) } else { rgb(0xcdc4ba) * (0.70 + 0.25 * ss(0.4, 0.8, k)) }; c = c * mix(0.35, 1.0, ss(0.0, -0.030, hole + 0.6 * (q.y - 0.05).max(0.0))); return Surf::new(c).spec(0.9, 70.0); }
    // bo — усиленный «грим» для мелкой фигуры: глаза и брови читаются издалека
    let bo = ss(0.7, 1.0, f.browk); let mut c = f.skin * mix(1.0, 0.92, bo) * (0.90 + 0.14 * fbm(q * 5.0, 3) + 0.05 * noise(q * 26.0)); let warm = bell(a.x, 0.30, 0.24) * bell(q.y, -0.19, 0.22) * 0.55 + bell(q.x, 0.0, 0.10) * bell(q.y, -0.22, 0.12) * 0.35; c = c.lerp(c * v(1.10, 0.76, 0.70), sat(warm));
    let sh = bell(a.x, 0.26, 0.20) * bell(q.y, 0.115, 0.075) * ss(0.4, 0.5, q.z); c = c.lerp(c * v(0.66, 0.56, 0.56) * (1.0 - 0.35 * bo), sat(sh * (1.0 + 0.4 * bo)) * 0.8); let te = bell(a.x, 0.24, 0.18) * bell(q.y, -0.055, 0.09) * ss(0.4, 0.5, q.z); c = c.lerp(c * v(0.74, 0.64, 0.66), sat(te) * 0.6);
    let up = ss(-0.02, 0.03, q.y - 0.024 - (a.x - 0.255) * 0.16); let la = ss((0.032 + 0.030 * bo) * (0.4 + 0.6 * up) + 0.012 * ss(0.30, 0.40, a.x), 0.004, hole) * ss(0.45, 0.52, q.z) * (0.35 + 0.65 * up); c = c.lerp(rgb(0x1d1210), sat(la * 1.2));
    c = c.lerp(f.lip * (1.0 - 0.30 * bo) * (0.85 + 0.3 * noise(v(q.x * 60.0, q.y * 8.0, 0.0))), ss(0.026, 0.008, lips) * ss(0.4, 0.5, q.z) * 0.92);
    let by = 0.240 + 0.020 * bell(a.x, 0.29, 0.24) - 0.045 * ss(0.36, 0.48, a.x); let bw = (0.026 + 0.014 * bo) * (1.0 - 0.55 * ss(0.24, 0.45, a.x)); let b = ss(bw, bw * 0.3, (q.y - by).abs()) * ss(0.085, 0.14, a.x) * ss(0.475, 0.42, a.x) * ss(0.2, 0.35, q.z) * (0.6 + 0.4 * noise(v(q.x * 60.0 + q.y * 40.0, q.y * 14.0, 0.0))); c = c.lerp(f.browc, sat(b * 1.1));
    Surf::new(c).spec(0.13, 15.0).sss(0.6)
}
struct B { h: Human, /// < 0 — обычное лицо, 0 — воронка, 1 — распахнутая пасть
    open: f32, tw: f32, hd: bool, dark: bool, fh: [Hd; 2], st: Strips, hst: Strips, glass: f32, slit: f32, swing: f32, inner: f32 }
fn twist(r: f32, o: f32) -> f32 { 4.6 * (1.0 - o).max(0.0) * sat(1.0 - r / 0.80).powi(2) }
/// складки, сходящиеся спиралью: 0..1, 1 — гребень
fn crest(r: f32, a: f32, o: f32, tw: f32, hd: bool) -> f32 {
    let k = 5.2 * (1.0 - 0.80 * o); let lr = (r / 0.10).max(0.35).ln(); let wob = 0.55 * (a * 2.0 + 1.3).sin() + 0.35 * (a * 3.0 + lr * 1.7).sin(); let ph = a * 6.0 + k * lr + tw + wob; let s1 = 1.0 - (ph * 0.5).sin().abs();
    let ph2 = a * 15.0 + k * 2.3 * lr + tw * 2.0 + 2.0 * wob; let s2 = 1.0 - (ph2 * 0.5).sin().abs(); let mut s = 0.72 * s1.powf(1.25) + 0.28 * s2; if hd { let ph3 = a * 41.0 + k * 6.4 * lr + 3.0 * wob; s += 0.10 * ((ph3 * 0.5).sin().abs() - 0.5); } s
}
/// Полость воронки/глотки: минус внутри. (расстояние, радиус стенки)
fn throat(q: V3, o: f32) -> (f32, f32) { let deep = if o > 0.9 { 0.50 } else { 0.72 };
    let u = q - FC; let rr = (u.x * u.x + u.y * u.y).sqrt(); let c2 = if rr > 1e-4 { (u.x * u.x - u.y * u.y) / (rr * rr) } else { 0.0 }; let rq = rr / (1.0 - 0.16 * o * c2); let r0 = 0.105 + 0.58 * o; let zr = 0.60 + 0.02 * o;
    let t = ((q.z + 0.75) / (zr + 0.75)).max(0.0); let rho = if t < 1.0 { r0 * mix(1.0, 0.30 + 0.70 * t.powf(0.8), sat(o * 1.6)) } else { r0 + 1.4 * (q.z - zr) }; let rib = 0.022 * o * (q.z * 34.0 + 3.0 * noise(q * 4.0)).sin(); let fl = 0.30 * (1.0 - o).max(0.0) * sat((q.z - 0.34) / 0.34).powi(2);
    (smax((rq - rho - fl + rib) * 0.72, -(q.z + deep * mix(0.15, 1.0, o)), 0.05), rho)
}
/// Голова без лица. Возвращает форму: кожа FL, глотка THR, зубы FANG
fn faceless(q: V3, o: f32, tw: f32, hd: bool) -> D {
    let bd = (q - v(0., -0.05, 0.1 * o)).len() - 1.35 - 0.35 * o; if bd > 0.5 { return D { d: bd, m: FL }; } let m = q.mx(); let mut r = D::new();
    let mut d = ell(q, v(0., 0.24, -0.12), v(0.640, 0.74, 0.78)); d = smin(d, ell(q, v(0., -0.20, 0.15), v(0.455, 0.63, 0.50)), 0.20); d = smin(d, ell(q, v(0., -0.80, 0.36), v(0.19, 0.16, 0.17)), 0.20); d = smin(d, ell(m, v(0.33, -0.10, 0.36), v(0.18, 0.14, 0.18)), 0.14);
    let e = m - v(0.635, 0.0, -0.10); let e = e.roty(-0.45).rotz(-0.10); d = smin(d, smax(ell(e, vs(0.0), v(0.055, 0.175, 0.110)), -ell(e, v(0.055, 0.01, 0.015), v(0.045, 0.12, 0.065)), 0.03), 0.05);
    let u = q - FC; let rr = (u.x * u.x + u.y * u.y).sqrt(); let a = u.y.atan2(u.x); let fr = ss(0.02, 0.30, q.z);
    // распахнутый край: мясистое кольцо, выворачивается наружу
    let r0 = 0.105 + 0.58 * o; let zr = 0.60 + 0.02 * o; let sq = 1.0 + 0.16 * o * (a * 2.0).cos() * -1.0; let rq = rr / sq;
    let cr = crest(rr, a, o, tw, hd);
    // воронка / глотка
    let (cv, rho) = throat(q, o); if o > 0.1 && q.z < zr { d = smin(d, smax(rq - rho - 0.13, (q.z + 0.05).abs() - 0.80, 0.1), 0.08); } d = smax(d, -cv, mix(0.10, 0.06, o));
    if o > 0.02 { let (sa, ca) = a.sin_cos(); let nz = noise(v(ca * 3.0 + 20.0, sa * 3.0, 0.0)) + 0.5 * noise(v(ca * 8.0 + 40.0, sa * 8.0, 0.0)); let lip = ((rq - r0 - 0.05).powi(2) + (q.z - zr).powi(2)).sqrt() - (0.03 + 0.125 * o.sqrt()) * (0.62 + 0.30 * cr + 0.34 * nz); d = smin(d, lip * 0.9, 0.05 + 0.05 * o); }
    // складки
    if o > 0.05 && d.abs() < 0.05 { let (sa, ca) = a.sin_cos(); d += 0.030 * o * (noise(v(ca * 22.0, sa * 22.0, rr * 2.0)) - 0.5) * ss(r0 + 0.55, r0 + 0.1, rr) * ss(0.1, 0.4, q.z); }
    let am = 0.105 * (1.0 - 0.45 * o) * ss(0.05, 0.18, rr) * ss(0.74, 0.30, rr) * fr; if d < 0.25 { d -= am * (cr - 0.42); }
    let k = if rr < 0.8 && q.z > 0.0 { mix(0.62, 0.95, ss(0.45, 0.8, rr)) } else { 0.95 }; r.add(d * k, FL);
    if o > 0.06 { for i in 0..4 { let z = zr + 0.045 - 0.19 * i as f32 * (0.6 + 0.4 * o); let t = ((z + 0.75) / (zr + 0.75)).max(0.0); let ro = r0 * mix(1.0, 0.30 + 0.70 * t.powf(0.8), sat(o * 1.6)); let len = (0.11 + 0.20 * o) * (1.0 - 0.10 * i as f32); let p = v(u.x / sq, u.y / sq, q.z - z); let g = fang_ring(p, ro + 0.02, [27, 22, 18, 15][i as usize], len, 0.40 - 0.05 * i as f32 - 0.25 * (1.0 - o), 0.021 + 0.011 * o - 0.002 * i as f32, 3 + i); r.add(g * 0.88, FANG); } }
    r
}
impl B {
    fn hq(&self, p: V3) -> V3 { self.h.hq(p) }
    fn zin(&self) -> f32 { mix(-0.75, -0.42, self.inner) }
    fn qin(&self, q: V3) -> V3 { (q - v(0.0, -0.13, self.zin())) / INS }
    fn k(&self) -> f32 { HU * self.h.b.head }
    fn hairq(&self, q: V3) -> f32 {
        // гладкое каре до подбородка, косой пробор
        let b = q.len() - 1.75; if b > 0.5 { return b; } let o = self.open.max(0.0); let q = v(q.x / (1.0 + 0.30 * o), q.y, q.z + 0.10 * o); let m = q.mx(); let ang = q.x.atan2(-q.z + 0.30); let w = 1.0;
        let part = q.x - 0.20; let sn = |k: f32, y: f32| noise(v(ang * k + 0.6 * q.y, q.y * y, 3.0)); let disp = (sn(9.0, 0.8) - 0.5) * 0.055 + (sn(24.0, 1.2) - 0.5) * 0.030 + if self.hd { (sn(70.0, 2.0) - 0.5) * 0.016 } else { 0.0 };
        let low = ss(0.25, -0.62, q.y); let tuck = ss(-0.45, -0.80, q.y); let sh = ell(v(q.x, q.y.max(0.10), q.z), v(0., 0.27, -0.13), v(0.735 * w + 0.075 * low - 0.06 * tuck, 0.80, 0.865 + 0.03 * low - 0.05 * tuck)); let vol = 0.03 * ss(0.0, 0.25, part.abs()) * ss(0.4, 0.9, q.y); let mut d = sh - vol;
        d = smax(d, -0.80 - q.y + 0.05 * sn(12.0, 0.0) - 0.06 * q.z, 0.05);
        // лицо открыто: косая чёлка от пробора
        let hl = 0.60 - 0.42 * ss(0.0, 0.62, (0.20 - q.x).max(0.0)) - 0.70 * ss(0.0, 0.34, (q.x - 0.24).max(0.0)); let side = 0.445 - 0.05 * ss(-0.2, -0.7, q.y); let op = smax(m.x - side, q.y - hl - 0.05, 0.10).max(-(q.z - 0.12)); d = smax(d, -op, 0.05);
        d = smax(d, -ell(q, v(0., -0.85, 0.15), v(0.56, 0.62, 0.60)), 0.06); d = smax(d, 0.012 - (part.abs() + 0.05 * ss(0.2, -0.3, q.z) + 0.4 * (0.75 - q.y).max(0.0)), 0.03); (d + disp) * 0.8
    }
    fn head(&self, p: V3) -> D {
        let q = self.hq(p); let k = self.k(); let mut r = if self.open < 0.0 { let mut r = face_w(q).0; r.d *= k; r } else { let mut r = faceless(q, self.open, self.tw, self.hd); r.d *= k; r };
        if self.open >= 0.0 && r.d < 0.004 && self.hd { r.d += if r.m == FL { 0.00045 * pore(q, 46.0) + 0.0009 * (fbm(q * 16.0, 2) - 0.5) - 0.0007 * vein(p - self.h.s.head.o, 40.0) } else { 0.0 }; }
        let n = self.h.s.neck.l(p); let nk = cone(n, v(0., -0.06, -0.005), v(0., self.h.b.neck + 0.05, -0.012), 0.050, 0.042); let mut nk = nk; if self.open >= 0.0 { let a = n.x.atan2(n.z); nk -= 0.004 * ((a * 5.0 + n.y * 45.0).sin().abs() - 0.5) * ss(-0.02, 0.04, n.y); } if self.open > 0.05 { nk = smax(nk, -throat(q, self.open).0 * k, 0.005); } r.adds(nk, if self.open < 0.0 { SKIN } else { FL }, 0.03);
        { let mut h = self.hairq(q); if self.open > 0.02 { let u = q - FC; let rr = (u.x * u.x + u.y * u.y).sqrt(); h = smax(h, 0.105 + 0.58 * self.open + 0.10 - rr, 0.04); } r.add(h * k, HAIR); }
        // на дне глотки — её же лицо, вросшее в мясо
        if self.inner > 0.0 { let g = face_w(self.qin(q)).0; let gd = g.d * INS * k; if gd < 0.03 { let m = if g.m == EYE { INH } else { INF }; if g.m == EYE { r.add(gd, m); } else { r.adds(gd, m, 0.012); } } }
        r
    }
    fn coat(&self, p: V3) -> D {
        let s = &self.h.s; let b = &self.h.b; let mut r = D::new(); let bd = (p - s.pelvis.w(v(0., -0.05, 0.))).len() - 0.66; if bd > 0.20 { return D { d: bd, m: CO }; } let c = s.chest.l(p); let e = s.pelvis.l(p); let sp = s.spine.l(p);
        let yb = 0.045; let an = e.x.atan2(e.z); let y1 = -0.475; let k = sat((yb + 0.05 - sp.y) / 0.62);
        // верх
        let mut d = 9.0f32; if e.y > -0.12 { d = self.h.torso(p) - 0.022 + 0.010 * ss(0.05, 0.17, c.y); if d < 0.05 { let wb = bell(sp.y, yb, 0.16); d += folds(v(an * 0.22, sp.y, 0.0), v(17.0, 4.0, 1.0), 0.008) * wb + folds(v(c.x.abs() + 0.6 * c.y, c.y - 0.5 * c.x.abs(), c.z), v(5.0, 9.0, 5.0), 0.006); } }
        // юбка плаща
        if e.y < 0.30 { let ex = e.x - self.swing * k * k; let wv = (an * 7.0 + 2.4 * noise(v(an * 1.3, 0.0, 2.0))).sin() * 0.015 * k + (an * 13.0 + 3.0 * noise(v(an * 2.0, e.y * 1.5, 6.0))).sin() * 0.006 * k; let el = el2(ex, e.z, 0.168 + 0.090 * k + wv, 0.130 + 0.082 * k + wv);
            let mut leg = 9.0f32; for i in 0..2 { let kn = s.shin[i].o; leg = leg.min(cone(p, s.thigh[i].w(v(0., -0.12, 0.)), kn, 0.098, 0.100)).min(cone(p, kn, s.shin[i].w(v(0., -b.shin * 0.6, 0.)), 0.100, 0.105)); }
            let mut sk = smax(smin(el, leg + 0.5 * wv, 0.09), sp.y - yb, 0.012); sk += folds(v(an * 0.22, e.y, 0.0), v(13.0, 1.6, 1.0), 0.010) * ss(0.0, 0.25, k);
            // запах: край полы и разрез
            let fx = ex - 0.045 - 0.05 * k; let ed = if e.z > 0.0 { ss(0.0025, -0.0025, fx) } else { 0.0 }; sk -= 0.006 * ed; let hem = y1 + 0.012 * (an * 5.0).sin(); let hm = ss(0.006, 0.0, (e.y - hem - 0.030).abs()) * 0.0015; sk += hm;
            let sh = if e.y < -0.10 { let a = sk.abs() - 0.005; let g = self.slit * ss(0.52, 1.0, k) * 0.85; if g > 0.001 && e.z > 0.0 { smax(a, g - (fx - g * 0.6).abs(), 0.006) } else { a } } else { sk - 0.005 }; let sh = smax(sh, hem - e.y, 0.006); d = smin(d, sh * 0.85, 0.02); }
        if d < 0.03 {
            // лацканы и воротник
            if c.z > 0.0 && c.y > -0.12 { let q = (c.x.abs(), c.y); let la = tri2(q, (-0.012, -0.075), (0.110, 0.088), (0.050, 0.172)); let co = tri2(q, (0.030, 0.215), (0.056, 0.128), (0.132, 0.142)).min(tri2(q, (0.030, 0.215), (0.132, 0.142), (0.100, 0.215))); let v_ = tri2(q, (-0.03, -0.070), (0.050, 0.200), (-0.06, 0.240)); let l = la.min(co); d -= 0.0085 * ss(0.0022, -0.0022, l); d += 0.013 * ss(0.002, -0.004, v_); 
                if c.x.abs() < 0.11 { for y in [-0.115] { let g = ((c.x.abs() - 0.062).powi(2) + (c.y - y).powi(2)).sqrt(); d -= 0.0050 * ss(0.0115, 0.0090, g); } } }
            if e.z > 0.0 { for y in [-0.075, -0.185] { let g = (((e.x - self.swing * k * k) - 0.0).abs() - 0.072 - 0.02 * k).powi(2) + (e.y - y).powi(2); d -= 0.0050 * ss(0.0115, 0.0090, g.sqrt()); }
                let px = v(e.x.abs() - 0.128, e.y + 0.105, 0.0).rotz(0.30); let g = bx(px, vs(0.0), v(0.016, 0.062, 1.0), 0.004); d -= 0.0040 * ss(0.002, -0.002, g); }
            // погоны, кокетка
            let g = bx(v(c.x.abs(), c.z + 0.012, 0.0), v(0.105, 0., 0.), v(0.042, 0.017, 1.0), 0.008); if c.y > 0.08 { d -= 0.0055 * ss(0.002, -0.002, g); }
        }
        r.add(d, CO);
        // пояс, пряжка
        { let el = el2(sp.x, sp.z - 0.002, 0.144, 0.128) - 0.004 * (an * 9.0).sin().abs(); let q = sp.y - yb - 0.010 * sp.x * 4.0; let be = smax(el.abs() - 0.0055, q.abs() - 0.021, 0.004); let b2 = smax(d - 0.009, q.abs() - 0.021, 0.005); r.add(be.min(b2) * 0.9, BLT); let bq = v(sp.x + 0.012, q, sp.z - 0.150); let bu = smax(bx(bq, vs(0.0), v(0.024, 0.030, 0.010), 0.005), -bx(bq, vs(0.0), v(0.014, 0.019, 0.03), 0.003), 0.003); r.add(bu, BUC); }
        // стойка воротника
        { let n = s.neck.l(p); let q = v(n.x, n.y - 0.004, n.z + 0.010); let fl = q.y.max(-0.01); let l = el2(q.x, q.z, 0.066 + 0.55 * fl, 0.064 + 0.50 * fl); let an = n.x.atan2(-n.z).abs(); let top = 0.062 - 0.030 * ss(1.0, 2.2, an); let co = smax(l.abs() - 0.0062, (q.y - top).max(-0.04 - q.y), 0.005); let co = smax(co, (an - 2.15) * 0.06, 0.004); r.adds(co * 0.85, CO, 0.006); }
        // рукава
        for i in 0..2 { let bb = cap(p, s.uarm[i].o, s.farm[i].o, 0.09).min(cap(p, s.farm[i].o, s.hand[i].o, 0.09)); if bb > r.d.min(0.16) { r.add(bb.max(0.16), CO); continue; } let a = s.uarm[i].l(p); let f = s.farm[i].l(p); let l = b.limb;
            let mut t = cone3(a, vs(0.0), v(0., -b.uarm, 0.), 0.049 * l + 0.018, 0.045 * l + 0.018, 0.038 * l + 0.019); t = smin(t, cone(f, vs(0.0), v(0., -b.farm * 0.93, 0.), 0.038 * l + 0.019, 0.036 * l + 0.018), 0.03); if t < 0.04 { let ff = v(f.x, f.y + 0.6 * f.x - 0.3 * f.z, f.z); t += folds(ff, v(8.0, 14.0, 8.0), 0.005 + 0.006 * bell(a.y, -b.uarm, 0.10)) + folds(ff, v(20.0, 3.5, 20.0), 0.006); let cy = f.y + b.farm * 0.76; t -= 0.0050 * ss(0.012, 0.0095, cy.abs()); }
            let y = f.y + b.farm * 0.945; t = smax(t, -y, 0.005); let inn = cone(f, vs(0.0), v(0., -b.farm, 0.), 0.05 * l, 0.036 * l + 0.010); t = smax(t, -smax(inn, y - 0.05, 0.004), 0.003); r.adds(t, CO, 0.022); }
        r
    }
    fn full(&self, p: V3) -> D {
        let s = &self.h.s; let b = &self.h.b; let mut r = D::new(); let o = self.open.max(0.0); let hb = (p - s.head.w(v(0., -0.02, 0.02 * o))).len() - 0.215 - 0.05 * o; if hb < 0.17 { r = self.head(p); } else { r.add(hb, HAIR); }
        r.join(self.coat(p));
        for i in 0..2 { let hd = &self.fh[i]; let q = s.hand[i].l(p); let (h, n) = hand2(q, SG[i], hd); r.add(smin(h, cone(s.farm[i].l(p), v(0., -b.farm * 0.5, 0.), v(0., -b.farm, 0.), 0.028, 0.0205), 0.02), HND); r.add(n, NAIL); }
        if p.y < 0.75 { let l = b.limb; for i in 0..2 { let a = s.thigh[i].l(p); let k = s.shin[i].l(p); let mut d = cone(a, v(0., -0.2, 0.), v(0., -b.thigh, 0.), 0.062 * l, 0.049 * l); d = smin(d, cone3(k, vs(0.0), v(0., -b.shin, 0.), 0.047 * l, 0.049 * l, 0.029 * l), 0.03); d = smin(d, ell(k, v(0., -0.115, -0.018), v(0.040, 0.095, 0.040)), 0.03); r.add(d, STO); let (d, so) = shoe(s.foot[i].l(p), k, b.shin, 0.90, 0.020, 0.075, 0.0); r.add(d, SHO); r.add(so, SOL); } }
        self.st.map(p, &mut r); self.hst.map(p, &mut r); if self.glass < 9.0 { r.d = smax(r.d, p.z - self.glass, 0.008); } r
    }
    fn flesh(&self, p: V3) -> Surf {
        let q = self.hq(p); let l = p - self.h.s.head.o; let o = self.open.max(0.0); let skin = self.h.f.skin; let u = q - FC; let rr = (u.x * u.x + u.y * u.y).sqrt(); let a = u.y.atan2(u.x);
        let mut c = skin * v(0.98, 0.95, 0.96) * (0.86 + 0.22 * fbm(q * 5.0, 3)); if q.z > 0.05 && rr < 1.0 {
            // размазанные спиралью остатки лица
            let t = a + twist(rr, o); let sw = v(rr * t.cos(), rr * t.sin(), 0.0) + FC; let f = self.h.f; let r0 = 0.105 + 0.58 * o; if o < 0.12 { let fc = face_w_surf(v(sw.x, sw.y, 0.62), &f, SKIN).alb; c = c.lerp(fc, 0.60 * ss(0.9, 0.6, rr)); } else { let rs = 0.17 + 0.42 * sat((rr - r0 + 0.10) / (0.30 + 0.10 * (1.0 - o))); let sw = v(rs * t.cos(), rs * t.sin(), 0.0) + FC; let sp = v(sw.x, sw.y, 0.62); let hole = face_w(sp).2; let fc = if hole < 0.0 { face_w_surf(v(sw.x, sw.y, 0.0), &f, EYE).alb * v(0.95, 0.80, 0.74) } else { face_w_surf(sp, &f, SKIN).alb }; c = c.lerp(fc, 0.88); }
            let cr = crest(rr, a, o, self.tw, self.hd); let w = ss(0.78, 0.35, rr); c = c.lerp(rgb(0x7c4a4c), sat(w * ss(0.55, 0.05, cr)) * 0.62); c = c.lerp(c * v(1.05, 0.72, 0.68), w * 0.35);
            let r0 = 0.105 + 0.58 * o; let (sa, ca) = a.sin_cos(); let st = noise(v(ca * 22.0, sa * 22.0, rr * 2.0)); let h = if o > 0.05 { ss(r0 + 0.17, r0 - 0.04, rr + 0.12 * (st - 0.5)) } else { ss(r0 + 0.20, r0 + 0.02, rr) }; c = c.lerp(rgb(0x4e1a1c), h * 0.85); if o > 0.05 { let w = ss(r0 + 0.40, r0 + 0.05, rr); c = c.lerp(rgb(0x5a2526), w * ss(0.55, 0.78, st) * 0.65); c = c * (0.80 + 0.28 * noise(v(ca * 9.0, sa * 9.0, rr * 9.0))); } if o < 0.05 { let inn = ss(r0 + 0.045, r0 - 0.03, rr) * ss(0.72, 0.52, q.z); c = c.lerp(vs(0.003), inn); } }
        if o > 0.05 && q.z < 0.75 && rr < 0.95 { let cv = throat(q, o).0; let inn = ss(0.10, 0.02, cv) * ss(0.70, 0.45, q.z); let (sa, ca) = a.sin_cos(); let g = fbm(v(ca * 5.0, sa * 5.0, q.z * 8.0), 3); let t = rgb(0x5a1512).lerp(rgb(0x1c0507), ss(0.35, 0.65, g)) * mix(0.02, 1.0, ss(-0.35, 0.50, q.z).powf(1.5)); c = c.lerp(t, inn); }
        let ins = if o > 0.05 { ss(0.05, 0.16, throat(q, o).0) } else { 1.0 }; c = c.lerp(rgb(0x4e4a58), vein(l, 40.0) * 0.45 * ins); if o > 0.05 { let g = ss(0.10, 0.45, rr - 0.105 - 0.58 * o); c = c.lerp(c * v(0.72, 0.66, 0.68), g * 0.8 * ins); } if self.hd { c = c * (1.0 - 0.18 * pore(q, 46.0)) * (0.92 + 0.16 * noise(q * 40.0)); }
        if self.glass < 9.0 { let k = ss(self.glass - 0.003, self.glass, p.z); c = c.lerp(rgb(0xd2c0b0), k * 0.5); }
        let wet = ss(0.45, 0.12, rr) * ss(0.2, 0.4, q.z); let hole = if o < 0.05 { 1.0 - ss(0.16, 0.09, rr) * ss(0.70, 0.55, q.z) } else { ss(-0.45, 0.1, q.z) }; Surf::new(c).spec((0.16 + 0.5 * wet) * hole, 16.0 + 24.0 * wet).sss(0.5 * hole)
    }
    fn surf0(&self, p: V3, n: V3, m: u32) -> Surf {
        let s = &self.h.s; let e = s.pelvis.l(p); let c = s.chest.l(p); let weave = 0.90 + 0.20 * noise(p * 250.0);
        match m {
            SKIN => { let q = self.hq(p); if q.len() < 1.25 { face_w_surf(q, &self.h.f, SKIN) } else { self.h.paint(p, n, SKIN) } }
            EYE => face_w_surf(self.hq(p), &self.h.f, EYE), TEETH => self.h.paint(p, n, m), FL => self.flesh(p),
            INF | INH => { let q = self.qin(self.hq(p)); if m == INH { let mut u = face_w_surf(q, &self.h.f, EYE); u.alb = u.alb * 0.9; return u; } let e = v(q.x / 0.52, (q.y + 0.08) / 0.78, 0.0).len() + 0.35 * (fbm(q * 5.0, 2) - 0.5); let u = face_w_surf(q, &self.h.f, SKIN); let red = rgb(0x4a1210).lerp(rgb(0x18040a), ss(0.4, 0.7, fbm(q * 7.0, 3))); Surf::new((u.alb * v(0.86, 0.66, 0.60)).lerp(red, ss(0.55, 0.95, e))).spec(0.45, 30.0).sss(0.4) }
            HAIR => { let q = self.hq(p); let ang = q.x.atan2(-q.z + 0.30); let s = 0.55 * noise(v(ang * 22.0 + 0.6 * q.y, q.y * 1.4, 3.0)) + 0.45 * noise(v(ang * 75.0, q.y * 3.0, 5.0)); let hl = bell(q.y + 0.10 * noise(v(ang * 12.0, 0.0, 0.0)), 0.62, 0.22); Surf::new(rgb(0x1f1916) * (0.55 + 0.9 * s) * (1.0 + 0.8 * hl)).spec(0.30 * (0.3 + s), 22.0) }
            CO => { let el = cloth_loc(s, p, 0.068); let g = fbm(el * 6.0, 3); let q = (c.x.abs(), c.y); let v_ = tri2(q, (-0.03, -0.070), (0.050, 0.200), (-0.06, 0.240)); let front = c.z > 0.0 && c.y > -0.12;
                if front && v_ < -0.001 { let sc = c.y < 0.30; let _ = sc; let nl = c.y - 0.178 - 1.6 * c.x * c.x; let c1 = if nl > 0.0 { self.h.f.skin * 0.92 } else { rgb(0xb9b2a4) * (1.0 - 0.4 * ss(-0.006, 0.0, nl)) }; return Surf::new(c1 * weave * (0.75 + 0.3 * g)).spec(0.05, 10.0); }
                let mut col = rgb(0x74777a) * (0.74 + 0.40 * g) * weave; col = col * (0.80 + 0.20 * ss(0.10, 0.75, p.y)); let mut sp = (0.05, 9.0);
                let k = sat((0.095 - s.spine.l(p).y) / 0.62); let mut bt = false; if c.z > 0.0 && ((c.x.abs() - 0.062).powi(2) + (c.y + 0.115).powi(2)).sqrt() < 0.0105 { bt = true; } if e.z > 0.0 { for y in [-0.075, -0.185] { if (((e.x - self.swing * k * k).abs() - 0.072 - 0.02 * k).powi(2) + (e.y - y).powi(2)).sqrt() < 0.0105 { bt = true; } } } if bt { col = rgb(0x231f1c); sp = (0.6, 30.0); }
                let st = ss(0.62, 0.74, fbm(el * 9.0 + vs(3.0), 3)); col = col.lerp(rgb(0x4a463f), st * 0.45); Surf::new(col).spec(sp.0, sp.1) }
            LIN => Surf::new(rgb(0x2a2a2c)), BLT => Surf::new(rgb(0x5c5f62) * weave * (0.8 + 0.3 * fbm(p * 20.0, 2))).spec(0.08, 12.0), BUC => Surf::new(rgb(0x4a3f33)).spec(0.8, 34.0),
            STO => Surf::new(rgb(0x3a2f2c) * (0.85 + 0.2 * weave)).spec(0.16, 14.0), SHO => Surf::new(rgb(0x1b1716) * (0.8 + 0.4 * fbm(p * 14.0, 2))).spec(0.5, 28.0), SOL => Surf::new(rgb(0x0e0c0b)),
            HND => { let q = (0..2).map(|i| s.hand[i].l(p)).fold(vs(9.0), |a, b| if b.len() < a.len() { b } else { a }); let t = if self.open >= 0.0 { ss(-0.10, -0.24, q.y) } else { 0.0 }; let mut c = self.h.f.skin * (0.80 + 0.28 * fbm(q * 40.0, 2)) * v(1.0, 0.92, 0.88); c = c.lerp(rgb(0x4a3a3c), t * 0.65); if self.glass < 9.0 { let k = ss(self.glass - 0.003, self.glass, p.z); c = c.lerp(rgb(0xd8c8b8), k * 0.6); } Surf::new(c).spec(0.12, 14.0).sss(0.5) }
            NAIL => Surf::new(if self.open < 0.0 { rgb(0x7a2a2c) } else { rgb(0x1c1210) }).spec(0.6, 34.0),
            FANG => { let o = self.open.max(0.0); let q = self.hq(p); let u = q - FC; let a = u.y.atan2(u.x); let sq = 1.0 - 0.16 * o * (a * 2.0).cos(); let r = (u.x * u.x + u.y * u.y).sqrt() / sq; let r0 = 0.105 + 0.58 * o; let zr = 0.60 + 0.02 * o; let rho = if q.z < zr { r0 * mix(1.0, 0.30 + 0.70 * ((q.z + 0.75) / (zr + 0.75)).max(0.0).powf(0.8), sat(o * 1.6)) } else { r0 }; let wall = (rho - r).min(((r - r0 - 0.05).powi(2) + (q.z - zr).powi(2)).sqrt() - (0.03 + 0.125 * o.sqrt()) * 0.95); let t = ss(-0.005, 0.045, wall); let dp = ss(-0.35, 0.62, q.z).powf(1.4); let c = rgb(0x4a1c18).lerp(rgb(0x9c7a4c), t).lerp(rgb(0xcfc4a2), ss(0.03, 0.13, wall)) * (0.72 + 0.45 * noise(v(q.x * 40.0, q.y * 40.0, q.z * 12.0))) * mix(0.05, 1.0, dp); Surf::new(c).spec(0.65 * mix(0.2, 1.0, dp), 36.0) }
            THR => Surf::new(rgb(0x2a0a0b)).spec(0.5, 30.0), _ => Surf::new(vs(0.3)),
        }
    }
}
impl Figure for B {
    fn map(&self, p: V3) -> D { self.full(p) }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf { let mut r = self.surf0(p, n, m); if self.dark { let q = self.hq(p); let k = ss(1.75, 1.10, v(q.x, (q.y + 0.10) * 0.80, 0.0).len()); r.alb = r.alb * mix(0.04, 1.0, k); r.spec *= k; } r }
}
fn body() -> Body { let mut b = Body::woman().scale(1.02); b.head = 0.95; b.bust = 0.012; b.neck = 0.122; b.sh = 0.147; b }
fn blank(b: Body, s: Skel, demon: bool) -> B {
    let mut h = Human::new(b, s); let f = &mut h.f; f.fem = 1.0; f.browk = if demon { 0.62 } else { 1.0 }; f.jaw = 0.74; f.chin = 0.95; f.nose = 0.72; f.nosew = 0.76; f.eye = 1.10; f.open = 1.06; f.lips = 1.12; f.cheek = 1.0; f.smile = 0.42; f.wide = 0.97; f.age = 0.12; f.tired = 0.30; f.skin = rgb(0xceae98); f.lip = rgb(0x94524a); f.iris = rgb(0x4d5a58); f.browc = rgb(0x2a1f1a);
    let mut hd = Hd { fat: 0.82, sz: 0.93, len: 1.04, curl: [0.26, 0.30, 0.35, 0.40], kn: 0.5, ..Default::default() }; if demon { hd.len = 1.55; hd.fat = 0.76; hd.nail = 0.014; hd.kn = 1.6; hd.curl = [0.20, 0.17, 0.22, 0.27]; hd.spread = 0.07; }
    B { h, open: if demon { 0.0 } else { -1.0 }, tw: 0.0, hd: false, dark: false, fh: [hd; 2], st: Strips::default(), hst: Strips::default(), glass: 99.0, slit: 0.0, swing: 0.0, inner: 0.0 }
}
struct Probe<'a>(&'a (dyn Fn(V3) -> f32 + Sync)); impl Figure for Probe<'_> { fn map(&self, p: V3) -> D { D { d: (self.0)(p), m: 0 } } fn surf(&self, _: V3, _: V3, _: u32) -> Surf { Surf::new(vs(0.0)) } }
/// хвост пояса и (у раскрывшейся) развевающиеся пряди
fn dress(mut u: B, f: f32, wind: f32, strands: usize) -> B {
    let s = &u.h.s; let sw = |k: f32| (f * TAU + k).sin(); let mut w = vec![]; for (i, l) in [0.20f32, 0.15].iter().enumerate() { let a = s.spine.w(v(-0.034 + 0.012 * i as f32, 0.042, 0.146)); let mut p = hang(a, *l, 9, v(0.02 * sw(-0.8) - 0.018, 0.0, 0.03 + 0.02 * sw(0.6 + i as f32)), 0.03, i as f32 + 2.0); for q in p.iter_mut() { for _ in 0..4 { let f = |p: V3| u.coat(p).d; let d = f(*q); if d < 0.010 { let g = grad(&Probe(&f), *q, 0.004); *q = *q + g * (0.011 - d); } } } w.push(Strip::new(p, v(1., 0., 0.2), 0.5, &|_| 0.0165, &|_| 0.0030, BLT)); } u.st = Strips::new(w);
    if strands > 0 { let hb = s.head; let k = u.k(); let mut h = vec![]; for i in 0..strands { let r = h3(i as i32, 2, 5); let r2 = h3(i as i32, 6, 1); let r3 = h3(i as i32, 11, 4); let sd = if i % 2 == 0 { -1.0 } else { 1.0 }; let y0 = 0.75 - 1.35 * r; let a0 = v(sd * (0.72 - 0.45 * ss(0.3, 0.8, y0)) * (1.0 + 0.30 * u.open.max(0.0)), y0, -0.05 - 0.45 * r2); let n = 9; let mut pt = vec![]; let l = 0.55 + 0.75 * r3; let wa = wind * (0.55 + 0.9 * r2);
            for j in 0..=n { let t = j as f32 / n as f32; let q = a0 + v(sd * (0.75 * wa * t + 0.13 * (t * 6.0 + r2 * 5.0 + y0 * 3.0 + f * TAU).sin() * t), (0.45 * wa - 0.95 * (1.0 - wa).max(0.0)) * t * l + 0.12 * (t * 6.0 + r2 * 4.0 + y0 * 2.0 - f * TAU).cos() * t - 0.5 * wa * t * t * (r3 - 0.3), -0.10 * t + 0.25 * wa * t * (r2 - 0.4)) * l * 1.2; pt.push(hb.w(q * k)); } let th = if strands > 50 { 0.0006 + 0.0013 * r3 } else { 0.0014 + 0.0028 * r3 }; h.push(Strip::new(pt, hb.y, 0.6, &|t| 1.6 * th * (1.0 - t), &|t| th * (1.0 - 0.85 * t), HAIR)); } u.hst = Strips::new(h); }
    u
}
fn pose(f: f32) -> (Body, Pose) {
    let b = body(); let g = Gait { step: 0.30, arms: 0.10, knee: 0.85, sway: 0.016, elbow: 0.16, lean: 0.0, hunch: 0.02, ab: 0.21, twist: 0.55, ..Default::default() }; let mut p = walk(f, &g); p.roll *= 0.3; p.proll *= 0.8; for i in 0..2 { p.leg[i].tw = 0.03; p.leg[i].ab = -0.035; } p.hp = -0.02; (b, p)
}
fn cloth(u: &mut B, f: f32, k: f32) { u.swing = 0.016 * k * (f * TAU - 0.9).sin(); u.slit = (0.010 + 0.020 * k) * (0.5 + 0.5 * (f * TAU * 2.0 + 0.3).cos()); }
fn mk_norm(f: f32) -> B { let (b, p) = pose(f); let mut u = blank(b, skel(&b, &p), false); cloth(&mut u, f, 1.0); dress(u, f, 0.0, 0) }
fn mk_walk(f: f32) -> B {
    let (b, mut p) = pose(f); let i = (f * 12.0).round() as i32 % 12; let tk = match i { 3 => 0.16, 4 => 0.05, 8 => -0.20, 9 => -0.07, _ => 0.0 }; p.hr = 0.30 + tk; p.hy = 0.10 * tk.signum() * tk.abs().min(0.1) * 5.0; p.hp = -0.02 - 0.3 * tk.abs(); p.neck = 0.05;
    let mut u = blank(b, skel(&b, &p), true); u.tw = f * TAU; cloth(&mut u, f, 1.0); dress(u, f, 0.0, 0)
}
fn mk_rage(f: f32) -> B {
    let b = body(); let g = Gait { step: 0.46, arms: 0.0, knee: 1.1, sway: 0.03, lean: 0.24, hunch: 0.12, twist: 1.3, ..Default::default() }; let mut p = walk(f, &g); let s = (f * TAU).sin(); let j = (f * 8.0).round() as i32; p.hp = -0.40; p.hr = 0.14 * s + 0.18 * (h3(j, 3, 3) - 0.5); p.roll = -0.10 * s;
    let mut u = blank(b, skel(&b, &p), true); u.open = 0.62 + 0.14 * (f * TAU * 2.0).sin(); u.tw = f * TAU; cloth(&mut u, f, 2.6); let sw = |k: f32| (f * TAU + k).sin();
    for i in 0..2 { let t = v(SG[i] * (0.30 + 0.05 * sw(i as f32 * 2.0)), 1.42 + 0.10 * sw(1.0 + i as f32 * 3.1), 0.52 + 0.06 * sw(0.4 + i as f32 * 3.0)); u.h.s.reach(i, t, v(SG[i] * 0.9, -0.5, -0.3), &b); let h = u.h.s.hand[i].o; u.h.s.hand[i] = aim(h, v(SG[i] * 0.30, 0.72, 0.42), v(-SG[i] * 0.15, -0.35, 0.9), SG[i]); let c = 0.24 + 0.14 * sw(i as f32 * 1.7); u.fh[i].curl = [c, c * 0.8, c, c + 0.08]; u.fh[i].spread = 0.22; u.fh[i].ts = 1.0; }
    dress(u, f, 0.75, 34)
}
fn mk_glass(f: f32) -> B {
    let k = (f * 4.0).round() as i32 % 4; let j = |a: i32| h3(k, a, 8) - 0.5; let b = body(); let mut p = Pose { lean: 0.27, hunch: 0.13, ..Default::default() }; p.leg[0] = Leg { fl: -0.06, ab: 0.02, kn: 0.06, ..Default::default() }; p.leg[1] = Leg { fl: -0.22, ab: 0.03, kn: 0.10, ft: -0.1, tw: 0.1 }; p.hr = 0.22 + 0.24 * j(1); p.hy = 0.22 * j(2); p.hp = -0.40; let mut u = blank(b, skel(&b, &p), true); u.open = [0.03, 0.16, 0.07, 0.24][k as usize]; u.tw = f * TAU; u.hd = true;
    let h = u.h.s.head; let zg = h.w(v(0., -0.12, 0.66) * u.k()).z - 0.003; u.glass = zg; for i in 0..2 { let t = v(SG[i] * (0.175 + 0.02 * j(4 + i as i32)) + h.o.x, if i == 0 { 1.27 } else { 1.60 } + 0.04 * j(6 + i as i32), zg - 0.0130); u.h.s.reach(i, t, v(SG[i] * 0.9, -0.9, -0.9), &b); let h = u.h.s.hand[i].o; u.h.s.hand[i] = aim(h, v(SG[i] * if i == 0 { 0.35 } else { 0.10 }, 1.0, 0.02), v(0., -0.02, 1.), SG[i]); let c = 0.06 + 0.10 * (j(9 + i as i32) + 0.5); u.fh[i].curl = [c, c * 0.5, c, c]; u.fh[i].spread = 0.16; u.fh[i].ts = 0.9; u.fh[i].tc = 0.05; }
    cloth(&mut u, 0.2, 0.3); dress(u, f, 0.0, 0)
}
fn mk_scare(f: f32) -> B {
    let k = sat(f / 0.75); let b = body(); let mut p = Pose { lean: 0.16, hunch: 0.10, ..Default::default() }; p.hp = -0.30; p.hr = 0.30 * (1.0 - k) - 0.06 * k; let mut u = blank(b, skel(&b, &p), true); u.open = [0.0, 0.26, 0.60, 1.0][(k * 3.0).round() as usize]; u.tw = 1.5 * k; u.hd = true; u.dark = true; u.inner = if k > 0.9 { 1.0 } else { 0.0 };
    let d = v(0.0, -0.005 * k, 0.12 * k); u.h.s.shift(d); let _ = PI; dress(u, k * 0.4, 0.25 + 0.75 * k, 170)
}
fn main() {
    let face = || { let mut u = mk_walk(0.0); u.hd = true; u }; let hc = face().h.s.head.w(v(0.0, -0.25, 0.0) * HU); let sc = mk_scare(0.0).h.s.head.w(v(0.0, -0.10, 0.3) * HU);
    go("bezlikaya", vec![
        Clip { name: "walk", n: 12, cam: Cam::walk(1.1, 2.0, false), make: Box::new(|f| Box::new(mk_walk(f))) }, Clip { name: "norm", n: 12, cam: Cam::walk(1.1, 2.0, false), make: Box::new(|f| Box::new(mk_norm(f))) }, Clip { name: "rage", n: 8, cam: Cam::walk(1.4, 2.1, false), make: Box::new(|f| Box::new(mk_rage(f))) },
        Clip { name: "glass", n: 4, cam: Cam::walk(1.1, 2.0, false), make: Box::new(|f| Box::new(mk_glass(f))) }, Clip { name: "scare", n: 4, cam: Cam::close(sc, 0.275, 0.66, 480, 480), make: Box::new(|f| Box::new(mk_scare(f))) },
        Clip { name: "face", n: 1, cam: Cam::close(hc, 0.42, 3.0, 96, 112), make: Box::new(move |_| Box::new(face())) }]);
}
