//! Общий код четырёх жильцов (электрик, охранник, клерк, медсестра): лицо, шея, торс-«обечайка» по профилю,
//! рукава, штанины, обувь, складки, воротники, набор клипов. Библиотечные скелет, походка и кисть — из `art`.
#![allow(dead_code)]
use art::prelude::*;
// ---- материалы ----
pub const TR: u32 = 40; pub const A0: u32 = 41; pub const L0: u32 = 43; pub const COL: u32 = 45; pub const NECK: u32 = 46; pub const HAND: u32 = 47; pub const TONG: u32 = 48;

// ---------- 2D-помощники и «наклейки» (карман, шов, кант) ----------
#[inline(always)] pub fn rect2(x: f32, y: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 { let a = (x - cx).abs() - hw + r; let b = (y - cy).abs() - hh + r; let (p, q) = (a.max(0.0), b.max(0.0)); (p * p + q * q).sqrt() + a.max(b).min(0.0) - r }
#[inline(always)] pub fn seg2(x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 { let (px, py, dx, dy) = (x - ax, y - ay, bx - ax, by - ay); let h = sat((px * dx + py * dy) / (dx * dx + dy * dy).max(1e-9)); let (a, b) = (px - dx * h, py - dy * h); (a * a + b * b).sqrt() }
/// мягкая борозда: 1 на линии, 0 дальше w
#[inline(always)] pub fn gv(d: f32, w: f32) -> f32 { let t = (1.0 - (d / w) * (d / w)).max(0.0); t * t }
/// Накладная деталь: h — высота, e — тёмный кант 0..1, m — материал детали (0 — ткань)
#[derive(Clone, Copy, Default)] pub struct Dc { pub h: f32, pub e: f32, pub m: u32 }
impl Dc {
    pub fn patch(&mut self, sd: f32, raise: f32, m: u32) { self.h += raise * ss(0.0025, -0.0025, sd); self.e = self.e.max(ss(0.0050, 0.0015, sd.abs())); if sd < 0.0 && m > 0 { self.m = m; } }
    pub fn line(&mut self, d: f32, w: f32, depth: f32) { self.h -= depth * gv(d, w); self.e = self.e.max(gv(d, w)); }
    pub fn dot(&mut self, d: f32, r: f32, raise: f32, m: u32) { if d < r * 1.6 { self.h += raise * ss(r, r * 0.5, d); self.e = self.e.max(ss(r * 1.6, r * 1.1, d) * ss(r * 0.8, r, d)); if d < r { self.m = m; } } }
}
/// Кулак: те же оси, что у `hand` (пальцы вдоль -y, большой палец к +z). Рукоять, если есть, идёт вдоль z через (sg*-0.024, -0.076)
pub fn fist(q: V3, sg: f32, sz: f32) -> f32 {
    let q = v(q.x * -sg, q.y, q.z) / sz; let b = (q - v(0.01, -0.055, 0.)).len() - 0.095; if b > 0.05 { return b * sz; }
    let mut d = bx(q, v(0.0, -0.050, 0.0), v(0.0155, 0.046, 0.039), 0.014); d = smin(d, cap(q, v(0., 0.02, 0.), v(0., -0.02, 0.), 0.025), 0.02);
    for i in 0..4 { let z = 0.0305 - 0.0203 * i as f32; let k = 0.004 * (i as f32 - 1.3).abs(); let (a, b, c) = (v(-0.002, -0.093 + k, z), v(0.037, -0.099 + k, z), v(0.043, -0.066 + k * 0.5, z)); d = smin(d, cone(q, a, b, 0.0115, 0.0108), 0.007); d = smin(d, cone(q, b, c, 0.0105, 0.0092), 0.003); }
    let t = v(0.026, -0.050, 0.050); d = smin(d, cone(q, v(0.004, -0.016, 0.026), t, 0.0145, 0.0120), 0.014); smin(d, cone(q, t, v(0.054, -0.078, 0.024), 0.0118, 0.0100), 0.004) * sz
}
/// Ладонь с растопыренными пальцами (прижата к стеклу)
pub fn palm(q: V3, sg: f32, sz: f32) -> f32 {
    let q = v(q.x * -sg, q.y, q.z) / sz; let b = (q - v(0., -0.09, 0.)).len() - 0.135; if b > 0.05 { return b * sz; }
    let mut d = bx(q, v(0.0, -0.050, 0.0), v(0.0140, 0.047, 0.040), 0.013); d = smin(d, cap(q, v(0., 0.02, 0.), v(0., -0.02, 0.), 0.024), 0.02); let ln = [0.076, 0.086, 0.080, 0.062];
    for i in 0..4 { let z = 0.0310 - 0.0207 * i as f32; let a = v(0.0, -0.090 + 0.004 * (i as f32 - 1.5).abs(), z); let an = 0.26 - 0.20 * i as f32; let e = a + v(0.004, -an.cos(), an.sin()) * ln[i]; d = smin(d, cone(q, a, e, 0.0104, 0.0080), 0.010); d = smin(d, sph(q, a.lerp(e, 0.5), 0.0098), 0.006); }
    let t1 = v(0.006, -0.048, 0.062); d = smin(d, cone(q, v(0.004, -0.016, 0.026), t1, 0.0145, 0.0112), 0.016); smin(d, cone(q, t1, t1 + v(0.002, -0.036, 0.018), 0.0112, 0.0082), 0.005) * sz
}
/// кисть по степени сжатия: <0 — растопыренная ладонь, >=0.9 — кулак, иначе расслабленная
pub fn hnd(q: V3, sg: f32, curl: f32, sz: f32) -> f32 { if curl < 0.0 { palm(q, sg, sz) } else if curl >= 0.9 { fist(q, sg, sz) } else { hand(q, sg, curl, 1.0, sz) } }
/// может ли деталь внутри шара (c, rad) оказаться ближе уже найденного d
#[inline(always)] pub fn near(p: V3, c: V3, rad: f32, d: f32) -> bool { (p - c).len() - rad < d }
// ---------- профиль торса ----------
/// узел профиля: высота над тазом, полуширина, полуглубина, сдвиг вперёд
pub type N = [f32; 4];
pub fn spl(t: &[N], h: f32) -> [f32; 3] {
    let n = t.len(); let mut o = [0.0f32; 3];
    if h <= t[0][0] { return [t[0][1], t[0][2], t[0][3]]; } if h >= t[n - 1][0] { return [t[n - 1][1], t[n - 1][2], t[n - 1][3]]; }
    let mut i = 0; while t[i + 1][0] < h { i += 1; } let (a, b) = (t[i], t[i + 1]); let dx = b[0] - a[0]; let u = (h - a[0]) / dx; let (u2, u3) = (u * u, u * u * u);
    for k in 1..4 { let s = (b[k] - a[k]) / dx; let m0 = if i > 0 { (b[k] - t[i - 1][k]) / (b[0] - t[i - 1][0]) } else { s }; let m1 = if i + 2 < n { (t[i + 2][k] - a[k]) / (t[i + 2][0] - a[0]) } else { s };
        o[k - 1] = (2.0 * u3 - 3.0 * u2 + 1.0) * a[k] + (u3 - 2.0 * u2 + u) * dx * m0 + (3.0 * u2 - 2.0 * u3) * b[k] + (u3 - u2) * dx * m1; } o
}
/// сечение: эллипс (sq=0) .. скруглённый прямоугольник (sq=1)
#[inline(always)] pub fn lathe(q: V3, r: [f32; 3], sq: f32) -> f32 {
    let z = q.z - r[2]; let (a, b) = (q.x / r[0], z / r[1]); let (a, b) = (a * a, b * b); let k0 = (a + b).sqrt(); if k0 < 0.06 { return -r[0].min(r[1]) * 0.8; }
    let k4 = (a * a + b * b).sqrt().sqrt(); let n = mix(k0, k4, sq); (q.x * q.x + z * z).sqrt() * (1.0 - 1.0 / n) * 0.86
}
// ---------- складки ----------
/// складки поперёк оси y: 0 — дно впадины, 1 — гребень. fr — частота вдоль оси
#[inline(always)] pub fn rings(q: V3, sd: f32, fr: f32) -> f32 {
    let w = noise(v(q.x * 13.0 + sd, q.y * 9.0, q.z * 13.0 + sd * 2.0)); let s = noise(v(q.x * 6.0 + sd * 3.0, q.y * 5.0, q.z * 6.0));
    let y = q.y + 0.38 * q.x * (sd * 2.1).sin().signum() + 0.22 * q.z; let n = noise(v(q.x * 8.0 + sd + q.y * 3.0, (y + 0.050 * w) * fr + s * 2.6, q.z * 8.0 + 7.0 - q.y * 2.0)) * 2.0 - 1.0; ((n * n + 0.004).sqrt() * 1.45).min(1.0)
}
/// складки по произвольному направлению: a — координата поперёк складок, b — вдоль
#[inline(always)] pub fn creases(a: f32, b: f32, sd: f32) -> f32 { let w = noise(v(a * 0.5 + sd, b * 0.8, 4.0)); let n = noise(v(a + w * 1.6, b * 0.35 + sd, sd * 1.7)) * 2.0 - 1.0; ((n * n + 0.004).sqrt() * 1.45).min(1.0) }

// ---------- лицо ----------
#[derive(Clone, Copy)]
pub struct Fc { /// ширина черепа, ширина челюсти, высота угла челюсти
    pub w: f32, pub jaw: f32, pub chin: f32, pub cheek: f32, pub fat: f32, pub hollow: f32, pub brow: f32, pub nl: f32, pub nw: f32, pub hump: f32, pub lip: f32, pub mw: f32, pub eye: f32, pub open: f32, pub droop: f32, pub worry: f32, pub age: f32, pub bags: f32, pub tired: f32, pub fem: f32, /// крик 0..1, приоткрытость 0..1, уголки рта
    pub mouth: f32, pub part: f32, pub corner: f32, pub stub: f32, pub browk: f32, pub dirt: f32, pub red: f32, pub skin: V3, pub lipc: V3, pub iris: V3, pub browc: V3, pub gaze: V3, /// двойник
    pub dbl: bool }
impl Default for Fc { fn default() -> Self { Fc { w: 1.0, jaw: 1.0, chin: 1.0, cheek: 1.0, fat: 0.0, hollow: 0.5, brow: 1.0, nl: 1.0, nw: 1.0, hump: 0.0, lip: 1.0, mw: 1.0, eye: 1.08, open: 1.0, droop: 0.4, worry: 0.6, age: 0.4, bags: 0.5, tired: 0.7, fem: 0.0, mouth: 0.0, part: 0.25, corner: -0.15, stub: 0.0, browk: 1.0, dirt: 0.0, red: 0.5,
    skin: rgb(0xc89f86), lipc: rgb(0x99604f), iris: rgb(0x4d4030), browc: rgb(0x261d17), gaze: v(0.0, -0.05, 1.0), dbl: false } } }
impl Fc {
    pub fn twin(mut self) -> Fc { self.dbl = true; self.skin = rgb(0x97958c); self.lipc = rgb(0x2d2a29); self.open = 1.45; self.eye *= 1.10; self.worry = -0.5; self.mouth = 0.0; self.part = 0.0; self.red = 0.0; self.dirt *= 0.4; self }
    pub fn scream(mut self, k: f32) -> Fc { self.mouth = k; self.open = 1.55; self.worry = 1.6; self.gaze = v(0.0, 0.0, 1.0); self.red += 0.25; self }
}
pub const MY: f32 = -0.575; const EX: f32 = 0.268; const JD: f32 = 0.40;
/// раскрытие глаза: (2D-расстояние до края, u вдоль глаза −1 внутр. .. 1 наруж., y, верхнее веко)
#[inline] fn eyeh(q: V3, f: &Fc) -> (f32, f32, f32, f32) {
    let ew = 0.142 * f.eye; let u = (q.x.abs() - EX * f.w) / ew; let yc = 0.005 + (0.022 - 0.040 * f.droop) * u; let s = (1.0 - u * u).max(0.0);
    let yu = 0.074 * f.open * f.eye * s.powf(0.72) * (1.0 - 0.18 * u); let yl = -0.046 * f.eye * (0.6 + 0.4 * f.open) * s.powf(0.9) * (1.0 + 0.15 * u); let y = q.y - yc;
    ((y - yu).max(yl - y).max((u.abs() - 1.0) * ew), u, y, yu)
}
#[inline] fn browm(q: V3, f: &Fc) -> f32 {
    let x = q.x.abs(); let t = sat((x - 0.10) / 0.36); let y = 0.215 + 0.05 * bell(t, 0.62, 0.6) - 0.055 * ss(0.65, 1.0, t) + f.worry * (0.050 * (1.0 - t) - 0.030 * t); let bw = 0.047 * f.browk * (1.0 - 0.55 * ss(0.45, 1.0, t)) * (0.7 + 0.3 * ss(0.0, 0.2, t));
    ss(bw, bw * 0.45, (q.y - y).abs()) * ss(0.075, 0.13, x) * ss(0.49, 0.42, x) * ss(0.15, 0.3, q.z)
}
/// линия рта: (y середины рта в этой точке x, 2D-расстояние до раскрытой области)
#[inline] pub fn mouthy(x: f32, y: f32, f: &Fc) -> (f32, f32, f32) {
    let mw = 0.195 * f.mw; let c = MY + f.corner * 0.13 * (x / mw).powi(2).min(1.6);
    if f.dbl { let hw = 0.435 * f.w; let t = (x / hw).min(1.2); let c = MY - 0.045 + 0.215 * t * t * t.sqrt(); let hh = 0.112 * (1.0 - t.min(1.0).powi(3)).max(0.0).sqrt(); return (c, ((y - c).abs() - hh).max(x - hw), hw); }
    if f.mouth > 0.02 { let o = f.mouth * JD; let cy = MY - 0.02 - o * 0.40; let (rx, ry) = (mw * (1.0 - 0.10 * f.mouth), 0.035 + o * 0.56); let (a, b) = (x / rx, (y - cy) / ry); let k = (a * a + b * b).sqrt(); return (cy, (k - 1.0) * rx.min(ry) * 0.9, mw); }
    (c, ((y - c).abs() - 0.014 * f.part * (1.0 - (x / (mw * 0.75)).powi(2)).max(0.0)), mw)
}
fn lines(q: V3, f: &Fc) -> f32 {
    if q.z < 0.0 { return 0.0; } let x = q.x.abs(); let mut l = 0.0f32; let ex = EX * f.w;
    let o = f.mouth * JD * 0.5; let fd = seg2(x, q.y, 0.135, -0.305, 0.245, -0.47).min(seg2(x, q.y, 0.245, -0.47, 0.285, -0.64 - o)); l += gv(fd, 0.034) * (0.22 + 0.78 * f.age) * (1.0 - 0.55 * f.fem) * if f.dbl { 1.3 } else { 1.0 };
    let u = (x - ex) / 0.17; if u.abs() < 1.0 { l += gv(q.y - (-0.088 - 0.055 * (1.0 - u * u)), 0.024) * f.bags; l += 0.55 * gv(q.y - (0.105 * f.open.min(1.2) + 0.018 - 0.055 * u * u), 0.017) * (1.0 - u * u); }
    if f.age > 0.2 { let k = f.age; for i in 0..3 { let yk = 0.42 + 0.085 * i as f32 + 0.030 * f.worry * (x * 7.0).cos() * (1.0 - 0.2 * i as f32) + 0.02 * noise(v(q.x * 5.0, i as f32 * 3.0, 1.0)); l += 0.9 * gv(q.y - yk, 0.017) * bell(x, 0.0, 0.46) * k; }
        for i in 0..3 { let a = -0.35 + 0.33 * i as f32; l += 0.7 * gv(seg2(x, q.y, ex + 0.19, 0.0 + 0.05 * a, ex + 0.31, 0.02 + 0.16 * a), 0.014) * k; } l += 0.5 * gv(seg2(x, q.y, 0.20, -0.70 - o, 0.235, -0.80 - o), 0.02) * k; }
    l += gv(x - 0.050 - 0.10 * (q.y - 0.18).abs(), 0.015) * bell(q.y, 0.22, 0.12) * (0.25 * f.age + 0.45 * f.worry.abs()); l.min(1.3)
}
/// Лицо в единицах головы
pub fn face1(q: V3, f: &Fc) -> D {
    let bound = q.len() - 1.5; if bound > 0.35 { return D { d: bound, m: SKIN }; }
    let m = q.mx(); let (w, fe) = (f.w, f.fem); let jy = -JD * f.mouth;
    let mut d = ell(q, v(0., 0.30, -0.12), v(0.655 * w, 0.70, 0.82)); d = smin(d, ell(q, v(0., 0.30, 0.10), v(0.56 * w, 0.52, 0.635 - 0.02 * fe)), 0.15);
    d = smin(d, ell(q, v(0., -0.20, 0.16), v(0.475 * w, 0.66 - 0.04 * fe, 0.50)), 0.20);
    let gon = v(0.415 * w * f.jaw, -0.50 + jy * 0.30, -0.02); d = smin(d, cone(m, gon, v(0.12, -0.855 + 0.050 * fe + jy, 0.43), 0.105, 0.095), 0.17 + 0.05 * fe); d = smin(d, cone(m, gon, v(0.51 * w, -0.05, -0.08), 0.10, 0.11), 0.16);
    d = smin(d, ell(q, v(0., -0.865 + 0.055 * fe + jy, 0.485), v(0.155 * f.jaw * (1.0 - 0.18 * fe), 0.115, 0.125 * f.chin)), 0.13);
    d = smin(d, ell(m, v(0.375 * w, -0.13, 0.39), v(0.170, 0.110, 0.185) * f.cheek), 0.15);
    if f.fat > 0.0 { d = smin(d, ell(m, v(0.38 * w, -0.45 + jy * 0.4, 0.27), v(0.20, 0.27, 0.24) * f.fat), 0.18); d = smin(d, ell(q, v(0., -0.90 + jy, 0.20), v(0.34, 0.16, 0.30) * f.fat), 0.15); }
    d = smin(d, cone(m, v(0.07, 0.185, 0.640), v(0.41 * w, 0.185, 0.43), 0.085 * f.brow, 0.065), 0.12);
    d = smax(d, -ell(m, v(0.86 * w, 0.18, 0.42), v(0.19, 0.32, 0.28)), 0.16); if f.hollow > 0.0 { d = smax(d, -ell(m, v(0.56 * w, -0.44, 0.58), v(0.14, 0.24, 0.17) * (0.5 + 0.7 * f.hollow)), 0.22); }
    d = smax(d, -ell(m, v(EX * w - 0.015, 0.020, 0.755), v(0.185, 0.115, 0.165)), 0.12);
    d = smin(d, ell(q, v(0., -0.555 + jy * 0.35, 0.455), v(0.265, 0.21, 0.185)), 0.16);
    // нос
    let nw = f.nw; let nz = 0.045 * f.nl; d = smin(d, cone(q, v(0., 0.10, 0.625), v(0., -0.265, 0.785 + nz), 0.050 * nw, 0.062 * nw), 0.085); if f.hump > 0.0 { d = smin(d, sph(q, v(0., -0.03, 0.70 + 0.03 * f.hump), 0.055), 0.07); }
    d = smin(d, sph(q, v(0., -0.294, 0.812 + nz), 0.058 * nw), 0.075); d = smin(d, ell(m, v(0.086 * nw, -0.318, 0.710), v(0.050, 0.046, 0.075)), 0.055); d = smax(d, -ell(m, v(0.044 * nw, -0.372, 0.765), v(0.027, 0.026, 0.050)), 0.02);
    // уши
    let e = (m - v(0.650 * w, -0.05, -0.12)).roty(-0.45).rotz(-0.12); if e.len() < 0.45 { let ear = smax(ell(e, vs(0.0), v(0.055, 0.195, 0.120)), -ell(e, v(0.055, 0.02, 0.020), v(0.040, 0.130, 0.072)), 0.03); let ear = smin(ear, ell(e, v(0.02, -0.02, 0.03), v(0.03, 0.05, 0.03)), 0.03); d = smin(d, ear, 0.05); }
    // мелкие формы
    if d.abs() < 0.07 && q.z > -0.1 {
        d += 0.020 * lines(q, f); d -= 0.012 * browm(q, f) * (0.6 + 0.8 * noise(v(q.x * 34.0 + q.y * 26.0, q.y * 12.0, 1.0)));
        let u = (m.x - EX * w) / 0.17; if u.abs() < 1.0 { d -= 0.020 * f.bags * bell(q.y, -0.105, 0.055) * (1.0 - u * u); }
        let (c, sd, mw) = mouthy(m.x, q.y, f); let xx = m.x / mw;
        if f.dbl || f.mouth > 0.02 { let ring = ss(0.0, 0.02, sd) * ss(0.085, 0.03, sd); d -= 0.022 * f.lip * ring; }
        else { let k = (1.0 - xx * xx).max(0.0); let y = q.y - c; let hu = 0.062 * f.lip * k.sqrt() * (1.0 - 0.25 * bell(m.x, 0.0, 0.035)); let hl = 0.080 * f.lip * k.sqrt(); let b = |t: f32| (4.0 * t * (1.0 - t)).max(0.0).sqrt(); if y > 0.0 && y < hu { d -= 0.024 * b(sat(y / hu * 0.8 + 0.1)) * k.sqrt(); } if y < 0.0 && y > -hl { d -= 0.028 * b(sat(-y / hl * 0.8 + 0.1)) * k.sqrt(); }
            d += (0.020 + 0.05 * f.part) * ss(0.014, 0.0, sd) * ss(mw + 0.03, mw - 0.01, m.x); d += 0.012 * gv(((m.x - mw - 0.012).powi(2) + (q.y - c).powi(2)).sqrt(), 0.045) + 0.010 * gv(q.y - MY + 0.135, 0.05) * bell(m.x, 0.0, 0.18) + 0.006 * gv(m.x, 0.022) * bell(q.y, -0.46, 0.09); }
    }
    let mut mt = SKIN; if m.x < 0.5 && q.z > 0.1 && (f.dbl || f.mouth > 0.02) { let (c, sd, _) = mouthy(m.x, q.y, f);
        if f.dbl { if sd < 0.012 { let tw = 0.062; let tx = ((m.x / tw).fract() - 0.5).abs(); d += 0.040 * ss(0.010, -0.010, sd) + 0.016 * ss(0.36, 0.5, tx) + 0.018 * gv(q.y - c, 0.014); if sd < 0.0 { mt = TEETH; } } }
        else { let hole = smax(sd * 0.8, 0.30 - q.z, 0.05); d = smax(d, -hole, 0.025); } }
    let mut r = D::new(); r.add(d, mt);
    if f.mouth > 0.02 && !f.dbl { let cl = mouthy(m.x, q.y, f).1 * 0.8 - 0.010; let ar = |y: f32, h: f32| { let zc = 0.40; let l = (m.x * m.x + (q.z - zc) * (q.z - zc)).sqrt(); (((l - 0.125).abs() - 0.018).max((q.y - y).abs() - h).max(zc - q.z)) * 0.9 };
        r.add(ar(MY + 0.010, 0.032).max(cl), TEETH); r.add(ar(MY + jy * 0.80 - 0.046, 0.028).max(cl), TEETH); r.add(ell(q, v(0., MY + jy * 0.72 - 0.05, 0.42), v(0.11, 0.045, 0.15)).max(cl), TONG); }
    // глаза
    let c = v(EX * w, 0.002, 0.468); let er = 0.150; if (m - c).len() < 0.42 { let ball = sph(m, c, er); let (sd, _, _, _) = eyeh(q, f); let hole = (sd * 0.72).max(0.47 - q.z); let lid = sph(m, c, er + 0.026); let mut l2 = smin(r.d, lid, 0.045); l2 = smax(l2, -hole, 0.012); if l2 > r.d { r.m = SKIN; } r.d = l2; r.add(ball, EYE); }
    r
}
/// Цвет лица и шеи
pub fn skin1(q: V3, f: &Fc, m: u32) -> Surf {
    let x = q.x.abs();
    if m == EYE { let sg = if q.x < 0.0 { -1.0 } else { 1.0 }; let c0 = v(sg * EX * f.w, 0.002, 0.468); let n = (q - c0).norm(); if f.dbl { let hl = ss(0.026, 0.012, ((q.x - sg * EX * f.w + 0.050).powi(2) + (q.y - 0.050).powi(2)).sqrt()) + 0.10 * gv(((q.x - sg * EX * f.w - 0.035).powi(2) + (q.y + 0.018).powi(2)).sqrt(), 0.035); return Surf::new(vs(0.003).lerp(vs(0.80), sat(hl))).spec(0.5, 40.0); }
        let g = f.gaze.norm(); let a = n.dot(g).max(-1.0).min(1.0).acos() * 0.150; let (_, _, y, yu) = eyeh(q, f); let sh = ss(0.0, 0.055, yu - y); // тень века
        let mut c = rgb(0xd9d0c4).lerp(rgb(0xc58f84), ss(0.08, 0.15, a) * (0.25 + 0.4 * f.tired)); c = c.lerp(f.iris * (0.55 + 0.8 * noise(v(n.x * 60.0, n.y * 60.0, 2.0))), ss(0.090, 0.079, a)); c = c.lerp(f.iris * 0.20, gv(a - 0.082, 0.014)); c = c.lerp(vs(0.004), ss(0.044, 0.036, a)); c = c * (0.42 + 0.58 * sh);
        let hx = q.x - sg * EX * f.w - g.x * 0.15 + 0.026; let hy = q.y - 0.028 - g.y * 0.15; c = c.lerp(vs(0.95), ss(0.026, 0.014, (hx * hx + hy * hy).sqrt())); return Surf::new(c).spec(0.5, 60.0); }
    if m == TEETH { let (c, _, _) = mouthy(x, q.y, f); if f.dbl { let tx = ((x / 0.062).fract() - 0.5).abs(); let k = 1.0 - 0.60 * ss(0.38, 0.5, tx) - 0.65 * gv(q.y - c, 0.014); return Surf::new(rgb(0xf2ead0) * k.max(0.06) * (0.80 + 0.25 * noise(v((x / 0.062).floor() * 3.7, if q.y > c { 1.0 } else { 5.0 }, 2.0)))).spec(0.35, 26.0); } return Surf::new(rgb(0xc2b698)).spec(0.3, 30.0); }
    if m == TONG { return Surf::new(rgb(0x7a3a36)).spec(0.3, 20.0); }
    let mut c = f.skin; let n1 = fbm(q * 4.0 + vs(3.0), 3); let n2 = noise(q * 24.0); let n3 = noise(q * 55.0); c = c * (0.84 + 0.20 * n1 + 0.09 * n2 + 0.05 * n3);
    let fr = ss(0.0, 0.25, q.z);
    let warm = 0.55 * bell(x, 0.37, 0.27) * bell(q.y, -0.22, 0.27) * fr + 0.75 * bell(x, 0.0, 0.17) * bell(q.y, -0.28, 0.15) * fr + 0.6 * ss(0.62, 0.70, x) + 0.25 * bell(q.y, 0.12, 0.12) * bell(x, 0.12, 0.2) * fr; c = c.lerp(c * v(1.12, 0.74, 0.66), sat(warm * (0.45 + f.red) * (0.7 + 0.6 * n2)));
    c = c * (1.0 - 0.10 * ss(0.50, 0.62, x) * fr) * (1.0 - 0.16 * ss(-0.72, -0.98, q.y)); // мягкое затемнение по краям
    // глазницы и круги под глазами
    let ex = EX * f.w; let so = bell(x, ex - 0.02, 0.24) * bell(q.y, 0.05, 0.17) * fr; c = c.lerp(c * v(0.72, 0.62, 0.62), sat(so * (0.45 + 0.35 * f.tired)));
    let te = bell(x, ex - 0.03, 0.19) * bell(q.y, -0.105, 0.095) * fr; c = c.lerp(c * v(0.55, 0.44, 0.52), sat(te * f.tired * 1.15));
    // веки: ресницы, край
    let (sd, u, y, yu) = eyeh(q, f); if q.z > 0.35 { let la = ss(0.046 + 0.014 * f.fem, 0.010, (y - yu).abs()) * ss(1.12, 0.95, u.abs()) * if y > 0.0 { 1.0 } else { 0.0 }; c = c * (1.0 - (0.78 + 0.15 * f.fem) * la); let lo = gv(sd, 0.018) * if y < 0.0 { 1.0 } else { 0.0 }; c = c.lerp(c * v(0.75, 0.45, 0.42), lo * 0.7); }
    // борозды
    c = c.lerp(c * v(0.50, 0.38, 0.36), sat(lines(q, f) * 0.62));
    // щетина
    if f.stub > 0.0 { let o = -JD * f.mouth; let s = ss(-0.30, -0.62, q.y - 0.30 * (x - 0.25).max(0.0)) * ss(-0.20, 0.15, q.z) + bell(x, 0.0, 0.24) * bell(q.y, -0.445, 0.075) * fr; let s = sat(s) * (1.0 - 0.5 * bell(x, 0.0, 0.10) * bell(q.y, -0.70 + o, 0.04)); let dots = 0.72 + 0.42 * noise(q * 70.0); c = c.lerp(c * v(0.42, 0.44, 0.50), sat(s * f.stub * dots)); }
    // губы
    if fr > 0.5 { let (cy, sd, mw) = mouthy(x, q.y, f); let k = (1.0 - (x / mw).powi(2)).max(0.0).sqrt();
        if f.dbl || f.mouth > 0.02 { c = c.lerp(f.lipc, sat(ss(0.066, 0.030, sd) * if f.dbl { 0.85 } else { 0.8 })); if sd < 0.0 { c = rgb(0x190506); } else { c = c * (1.0 - 0.6 * ss(0.02, 0.0, sd)); } }
        else { let y = q.y - cy; let a = if y > 0.0 { ss(0.070 * f.lip * k + 0.010, 0.050 * f.lip * k, y) } else { ss(0.090 * f.lip * k + 0.010, 0.066 * f.lip * k, -y) } * ss(0.0, 0.25, k); c = c.lerp(f.lipc * if y > 0.0 { 0.72 } else { 1.0 }, sat(a * (0.62 + 0.3 * f.fem))); c = c * (1.0 - 0.80 * ss(0.016 + 0.012 * f.part, 0.004, y.abs()) * ss(mw + 0.02, mw - 0.015, x)); c = c * (1.0 - 0.20 * bell(q.y, MY - 0.125, 0.045) * bell(x, 0.0, 0.17)); } }
    // ноздри, низ носа
    let no = ell(q.mx(), v(0.046 * f.nw, -0.372, 0.765), v(0.034, 0.024, 0.06)); c = c * (1.0 - 0.75 * ss(0.012, -0.010, no)); c = c * (1.0 - 0.28 * bell(q.y, -0.385, 0.045) * bell(x, 0.0, 0.14) * fr);
    // брови
    let b = browm(q, f) * (0.60 + 0.55 * noise(v(q.x * 40.0 + q.y * 30.0, q.y * 14.0, 0.0))); c = c.lerp(f.browc, sat(b * 1.2));
    if f.dirt > 0.0 { let g = ss(0.50, 0.66, fbm(q * 3.3 + vs(9.0), 3)); c = c.lerp(rgb(0x3a3028), sat(g * f.dirt)); }
    if f.dbl { let vn = ss(0.90, 0.98, ridge(q * 3.2 + vs(1.0), 3)); c = c.lerp(rgb(0x3f4450), 0.45 * vn); let e = bell(x, ex, 0.30) * bell(q.y, 0.0, 0.24) * fr; c = c * (1.0 - 0.78 * e); }
    Surf::new(c).spec(0.20, 16.0).sss(0.50)
}

// ---------- тело ----------
#[derive(Clone)] pub struct R1 { pub b: Body, pub s: Skel, pub curl: [f32; 2], pub hsz: f32 }
/// Рукав: радиусы плечо/локоть/запястье, длина 0..1, сила складок
#[derive(Clone, Copy)] pub struct Sl { pub r: [f32; 3], pub len: f32, pub k: f32, pub sd: f32 }
#[derive(Clone, Copy)] pub struct Lg { pub r: [f32; 3], pub cut: f32, pub k: f32, pub sd: f32 }
#[derive(Clone, Copy)] pub struct Sh { pub w: f32, pub l: f32, pub toe: f32, pub sole: f32, pub heel: f32, pub shaft: f32 }
impl R1 {
    /// скелет с чуть опущенными плечами
    pub fn new(b: Body, p: &Pose, drop: f32) -> R1 { let mut s = skel(&b, p); let d = s.chest.y * -drop; for i in 0..2 { s.uarm[i].o += d; s.farm[i].o += d; s.hand[i].o += d; } R1 { b, s, curl: [0.35; 2], hsz: 1.0 } }
    /// «выпрямленные» координаты торса: y — высота над тазом
    pub fn bend(&self, p: V3) -> V3 { let e = self.s.pelvis.l(p); let h = e.y; if h < 0.02 { return e; } let a = self.s.spine.l(p) + v(0., 0.10, 0.); let c = self.s.chest.l(p) + v(0., 0.10 + self.b.torso * 0.48, -0.005); let wp = 1.0 - ss(0.02, 0.20, h); let wc = ss(0.20, 0.42, h); e * wp + a * ((1.0 - wp) * (1.0 - wc)) + c * ((1.0 - wp) * wc) }
    /// плечевой пояс: ключицы и трапеции. th — толщина одежды
    pub fn yoke(&self, p: V3, th: f32, drop: f32) -> f32 { let c = self.s.chest.l(p); let t = self.b.torso / 0.5; let b = &self.b; let y = 0.1325 * t - drop; let l = b.limb.max(0.86);
        let d = cap(c.mx(), v(0.0, y - 0.004, -0.012), v(b.sh * 0.90, y, -0.010), 0.046 * l + th); let tr = cone(c.mx(), v(0.030, 0.205 * t, -0.034), v(b.sh * 0.66, y + 0.018, -0.022), 0.036 * l + th * 0.7, 0.032 * l + th); let bk = cone(c, v(0., 0.190 * t, -0.040), v(0., 0.09 * t, -0.040), 0.040 * l + th * 0.8, 0.058 * l + th * 0.8); smin(smin(d, tr, 0.05), bk, 0.05) }
    pub fn neck(&self, p: V3, f: &Fc) -> f32 { let n = self.s.neck.l(p); let l = 1.0 - 0.27 * f.fem; let h = self.b.neck; let mut d = cone(n, v(0., -0.07, -0.010), v(0., h + 0.05, -0.012), 0.061 * l, 0.054 * l);
        if d < 0.05 { let m = n.mx(); d = smin(d, cone(m, v(0.050 * l, h + 0.02, -0.012), v(0.014, -0.045, 0.048 * l), 0.012, 0.009), 0.022); if f.fem < 0.5 { d = smin(d, sph(n, v(0., 0.042, 0.050), 0.012), 0.022); } } d }
    /// q — точка в единицах головы
    #[inline(always)] pub fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / (HU * self.b.head) }
    pub fn head(&self, p: V3, f: &Fc) -> D { let k = HU * self.b.head; let mut r = face1(self.hq(p), f); r.d *= k * 0.92; let n = self.neck(p, f); if n < r.d { let d = smin(r.d, n, 0.030); r = D { d, m: NECK }; } else { r.d = smin(r.d, n, 0.030); } r }
    pub fn hands(&self, p: V3) -> D { let mut r = D::new(); for i in 0..2 { r.add(hnd(self.s.hand[i].l(p), SG[i], self.curl[i], self.hsz), HAND); } r }
    /// то же, но с отсечением по уже найденному расстоянию
    pub fn hands_to(&self, p: V3, r: &mut D) { for i in 0..2 { if near(p, self.s.hand[i].w(v(0., -0.08, 0.)), 0.14, r.d) { r.add(hnd(self.s.hand[i].l(p), SG[i], self.curl[i], self.hsz), HAND); } } }
    /// рукав: (расстояние, координаты вдоль руки: y от плеча вниз, номер впадины 0..1)
    pub fn sleeve(&self, i: usize, p: V3, o: &Sl) -> (f32, V3, f32) {
        let b = &self.b; let bd = cap(p, self.s.uarm[i].o, self.s.farm[i].o, 0.10).min(cap(p, self.s.farm[i].o, self.s.hand[i].o, 0.09)); if bd > 0.06 { return (bd, vs(0.0), 1.0); }
        let a = self.s.uarm[i].l(p); let f = self.s.farm[i].l(p); let l = b.farm * o.len;
        let mut d = cone(a, v(0., 0., 0.), v(0., -b.uarm, 0.), o.r[0], o.r[1]); let lo = cone(f, v(0., 0., 0.), v(0., -b.farm, 0.), o.r[1], o.r[2]); d = smin(d, lo, 0.03);
        let t = ss(-0.05, 0.05, a.y + b.uarm); let q = (f + v(0., -b.uarm, 0.)).lerp(a, t); let mut cv = 1.0;
        if d < 0.032 { let el = bell(q.y, -b.uarm, 0.11); let cu = bell(q.y, -b.uarm - l, 0.10); let am = (0.0025 + 0.0085 * el + 0.0060 * cu) * o.k; let r = rings(q, o.sd + i as f32 * 5.3, 30.0); d -= am * (r - 0.45); cv = 1.0 - (1.0 - r) * sat(am / 0.009); }
        (smax(d, -(f.y + l), 0.006), q, cv)
    }
    /// штанина: (расстояние, координаты y от бедра вниз, впадина)
    pub fn leg(&self, i: usize, p: V3, o: &Lg) -> (f32, V3, f32) {
        let b = &self.b; let bd = cap(p, self.s.thigh[i].o, self.s.shin[i].o, 0.13).min(cap(p, self.s.shin[i].o, self.s.foot[i].o, 0.10)); if bd > 0.06 { return (bd, vs(0.0), 1.0); }
        let a = self.s.thigh[i].l(p); let k = self.s.shin[i].l(p); let mut d = cone(a, v(0., 0., 0.), v(0., -b.thigh, 0.), o.r[0], o.r[1]); d = smin(d, cone(k, v(0., 0., 0.), v(0., -b.shin, 0.), o.r[1], o.r[2]), 0.03);
        let t = ss(-0.06, 0.06, a.y + b.thigh); let q = (k + v(0., -b.thigh, 0.)).lerp(a, t); let mut cv = 1.0;
        if d < 0.032 { let kn = bell(q.y, -b.thigh + 0.01, 0.12); let an = bell(q.y, -b.thigh - b.shin + o.cut, 0.15); let cr = bell(q.y, -0.05, 0.16); let am = (0.0025 + 0.0075 * kn + 0.0105 * an + 0.006 * cr) * o.k; let r = rings(v(q.x, q.y - q.x * SG[i] * 0.35 * cr, q.z), o.sd + i as f32 * 4.1, 25.0);
            // длинная вертикальная складка по передней стороне
            let vf = creases(q.x * 34.0 + 3.0 * i as f32, q.y * 3.0, o.sd); let av = 0.004 * o.k * (1.0 - 0.7 * kn) * (1.0 - an); d -= am * (r - 0.45) + av * (vf - 0.4); cv = 1.0 - (1.0 - r) * sat(am / 0.010) - 0.35 * (1.0 - vf) * (1.0 - an) * (1.0 - kn); }
        (smax(d, -(k.y + b.shin - o.cut), 0.007), q, cv.max(0.0))
    }
    pub fn shoe(&self, i: usize, p: V3, o: &Sh) -> D {
        let q = self.s.foot[i].l(p); let mut r = D::new(); let bd = (q - v(0., 0.0, 0.05)).len() - 0.20 - o.shaft; if bd > 0.06 { return D { d: bd, m: SHOE }; } let (w, l) = (o.w, o.l); let g = -0.085;
        let mut d = ell(q, v(0., g + 0.028 + 0.012 * o.toe, 0.100 * l), v(0.046 * w, 0.032 + 0.012 * o.toe, 0.088 * l)); d = smin(d, ell(q, v(0., g + 0.058, -0.020), v(0.038 * w, 0.050, 0.052)), 0.05); d = smin(d, cone(q, v(0., 0.012, -0.008), v(0., g + 0.052, 0.060 * l), 0.042 * w, 0.034 * w), 0.04);
        if o.shaft > 0.0 { let k = self.s.shin[i].l(p); let b = -self.b.shin; d = smin(d, cone(k, v(0., b + o.shaft, -0.004), v(0., b, 0.0), 0.058, 0.047), 0.03); let ri = rings(v(k.x, k.y, k.z), 3.0 + i as f32, 32.0); d -= 0.004 * (ri - 0.5) * bell(k.y, b + 0.03, 0.09); d = smax(d, k.y - b - o.shaft, 0.008); }
        // носок-накладка и шнуровка
        d -= 0.0025 * ss(0.112 * l, 0.118 * l, q.z); if q.z > 0.02 && q.z < 0.075 && q.x.abs() < 0.024 { d -= 0.003 * ss(0.3, 0.6, ((q.z * 80.0).fract() - 0.5).abs() * 2.0); }
        d = smax(d, -(q.y - g - o.sole * 0.6), 0.006); r.add(d, SHOE);
        let e2 = |cx: f32, cz: f32, rx: f32, rz: f32| { let (a, b) = ((q.x - cx) / rx, (q.z - cz) / rz); ((a * a + b * b).sqrt() - 1.0) * rx.min(rz) }; let out = smin(e2(0.004 * SG[i], 0.090 * l, 0.051 * w, 0.104 * l), e2(0.0, -0.024, 0.043 * w, 0.056), 0.06); let hl = if q.z < 0.012 { o.heel } else { 0.0 };
        let so = smax(out, (q.y - g - o.sole * 0.5 + hl * 0.5).abs() - o.sole * 0.5 - hl * 0.5, 0.004); r.add(so * 0.9, SOLE); r
    }
}
/// Отложной воротник вокруг шеи (координаты кости шеи): r — радиус, top — верх, drop — длина отворота, pt — уголки, gap — разрез спереди
pub fn collar(n: V3, r: f32, top: f32, drop: f32, pt: f32, gap: f32, sk: f32) -> f32 { collar_f(n, r, top, drop, pt, gap, sk, 1.0) }
/// то же; fb — насколько отворот отстаёт от шеи сзади (под пиджаком 0.2)
pub fn collar_f(n: V3, r: f32, top: f32, drop: f32, pt: f32, gap: f32, sk: f32, fb: f32) -> f32 {
    let y = n.y + 0.30 * n.z; let x = n.x - sk; let an = x.abs().atan2(n.z); let l = (n.x * n.x + (n.z + 0.004) * (n.z + 0.004)).sqrt(); let yb = top - drop - pt * bell(an, 0.62, 0.62); let s = sat((top - y) / drop.max(0.01)); let rl = r + 0.006 + (0.022 * s + 0.012 * s * s) * mix(fb, 1.0, ss(-0.02, 0.04, n.z)); let mut d = ((l - rl).abs() - 0.0038).max(y - top).max(yb - y); if n.z > 0.0 { d = d.max(gap * (0.4 + 0.9 * s) - x.abs()); } smax(d, d, 0.001) * 0.75
}
/// цвет ткани: кант, впадина складки, грязь, потёртость. q — координаты, привязанные к телу
pub fn cloth(c: V3, q: V3, cv: f32, e: f32, dirt: f32) -> V3 { let g = fbm(q * 6.0 + vs(2.0), 3); let f = fbm(q * 2.4 + vs(11.0), 2); let w = noise(v(q.x * 97.0 + q.y * 61.0, q.y * 89.0 - q.x * 57.0 + q.z * 31.0, q.z * 101.0 + q.y * 23.0)); let wear = ss(0.60, 0.78, noise(q * 17.0)) * 0.10;
    c * (0.95 + 0.10 * w) * (0.86 + 0.26 * f) * (1.0 - dirt * 0.55 * ss(0.46, 0.70, g)) * (0.50 + 0.50 * ss(0.0, 0.42, cv)) * (1.0 - 0.62 * e) + c * wear * 0.6 }

// ---------- клипы ----------
#[derive(Clone, Copy, PartialEq)] pub enum Md { Walk, Dbl, Bang(usize), Face }
/// стандартный набор клипов жильца; hc — центр портрета
pub fn go<'a>(id: &str, w: f32, h: f32, hc: V3, mk: &'a (dyn Fn(Md, f32) -> Box<dyn Figure> + 'a)) {
    let mut c = vec![Clip { name: "walk", n: 12, cam: Cam::walk(w, h, false), make: Box::new(move |f| mk(Md::Walk, f)) }, Clip { name: "back", n: 12, cam: Cam::walk(w, h, true), make: Box::new(move |f| mk(Md::Walk, f)) },
        Clip { name: "dbl", n: 12, cam: Cam::walk(w, h, false), make: Box::new(move |f| mk(Md::Dbl, f)) }, Clip { name: "bang", n: 4, cam: Cam::walk(w.max(1.2), h, false), make: Box::new(move |f| mk(Md::Bang((f * 4.0 + 0.1) as usize), f)) },
        Clip { name: "face", n: 1, cam: Cam::close(hc, 0.40, 3.0, 96, 112), make: Box::new(move |f| mk(Md::Face, f)) }];
    if let Ok(n) = std::env::var("FIRST") { if let Some(i) = c.iter().position(|c| c.name == n) { c.swap(0, i); } }
    run(id, c);
}
/// Поза «колотит в стекло»: k 0..3. Возвращает скелет, сжатие пальцев. gz — плоскость стекла
pub fn bang(b: Body, drop: f32, k: usize, lean: f32) -> R1 {
    let hit = k % 2 == 1; let i = if k < 2 { 1 } else { 0 }; let o = 1 - i; let s = SG[i];
    let mut p = Pose::default(); p.lean = lean + if hit { 0.05 } else { 0.0 }; p.hunch = 0.05; p.twist = s * if hit { 0.10 } else { -0.16 }; p.roll = s * 0.03; p.hy = -s * 0.06; p.hr = s * 0.05; p.hp = -0.10; p.leg[i] = Leg { fl: -0.10, ab: 0.03, kn: 0.12, ft: 0.0, tw: 0.12 }; p.leg[o] = Leg { fl: 0.22, ab: 0.02, kn: 0.20, ft: 0.0, tw: 0.10 };
    let mut r = R1::new(b, &p, drop); let gz = 0.44; let top = r.s.chest.o.y + 0.16;
    // ладонь на стекле
    let t = v(SG[o] * 0.20, top - 0.02 + if hit { 0.0 } else { 0.012 }, gz - 0.035); r.s.reach(o, t, v(SG[o] * 0.45, -1.0, -0.1), &b); r.s.hand[o] = Bone { o: r.s.hand[o].o, x: v(0., 0., -SG[o]), y: v(-SG[o] * 0.18, -0.984, 0.0), z: v(-SG[o] * 0.984, 0.18, 0.0) }; r.curl[o] = -1.0;
    // кулак
    let t = if hit { v(s * 0.17, top + 0.06, gz - 0.055) } else { v(s * 0.25, top + 0.17, gz - 0.22) }; r.s.reach(i, t, v(s * 0.55, -0.9, 0.1), &b); let y = v(0.0, -1.0, if hit { -0.25 } else { 0.25 }).norm(); let z = v(0.0, 0.0, -1.0); let x = y.cross(z).norm(); let z = x.cross(y); r.s.hand[i] = Bone { o: r.s.hand[i].o, x, y, z }; r.curl[i] = 1.0;
    r
}
pub fn stand() -> Pose { let mut p = Pose::default(); for i in 0..2 { p.arm[i] = Arm { fl: 0.02, ab: 0.10, tw: 0.0, el: 0.15, wr: 0.05 }; p.leg[i] = Leg { fl: 0.0, ab: 0.02, kn: 0.02, ft: 0.0, tw: 0.12 }; } p }
/// буквы 5×7 (старший бит слева)
pub fn glyph(c: char) -> [u8; 7] { match c { 'О' => [14, 17, 17, 17, 17, 17, 14], 'Х' => [17, 17, 10, 4, 10, 17, 17], 'Р' => [30, 17, 17, 30, 16, 16, 16], 'А' => [14, 17, 17, 31, 17, 17, 17], 'Н' => [17, 17, 17, 31, 17, 17, 17], _ => [0; 7] } }
/// надпись: x вправо, y вверх, центр (0,0), u — размер точки. true — внутри буквы
pub fn text(s: &str, x: f32, y: f32, u: f32) -> bool { let n = s.chars().count() as f32; let gx = x / u + n * 3.0 - 0.5; let gy = 3.5 - y / u; if gx < 0.0 || gy < 0.0 || gy >= 7.0 { return false; } let i = (gx / 6.0) as usize; let cx = gx as usize % 6; if cx > 4 { return false; } s.chars().nth(i).map(|c| glyph(c)[gy as usize] >> (4 - cx) & 1 == 1).unwrap_or(false) }
/// Мужская стрижка с боковым пробором (пробор на x=-px): w — ширина черепа, vol — объём, mess — растрёпанность
pub fn hair_part(q: V3, w: f32, vol: f32, mess: f32, px: f32) -> f32 {
    let b = q.len() - 1.35; if b > 0.4 { return b; } let ang = q.x.atan2(-q.z + 0.25);
    let shell = ell(q, v(0., 0.31, -0.13), v(0.690 * w + vol * 0.5, 0.735 + vol, 0.850 + vol * 0.6)); if shell > 0.30 { return shell - 0.12; }
    let top = ss(0.45, 0.75, q.y); let wv = noise(v(q.z * 3.0, q.y * 2.0 + q.x, 7.0)); let s1 = noise(v(q.z * 11.0 + wv * 5.0 + q.x * 2.0, q.x * 1.3, 2.0)) * 0.6 + 0.4 * noise(v(q.z * 27.0 + wv * 9.0 + q.x * 4.0, q.x * 2.5, 5.0)); let s2 = noise(v(ang * 8.0, q.y * 1.5 + ang, 3.0)) * 0.6 + 0.4 * noise(v(ang * 22.0, q.y * 3.0, 8.0)); let st = mix(s2, s1, top);
    let mut d = shell - 0.045 * ss(-0.5, 0.5, q.x) * ss(0.35, 0.8, q.y); d += (st - 0.5) * (0.075 + 0.05 * mess); d -= mess * 0.075 * (ridge(v(q.x * 2.3 + q.y, q.y * 1.8, q.z * 2.3), 2) - 0.4);
    d += 0.05 * gv(q.x + px + 0.15 * (q.z - 0.3), 0.045) * ss(0.55, 0.75, q.y) * ss(-0.3, 0.1, q.z);
    let low = -0.36 + 0.52 * ss(-0.35, 0.10, q.z) - 0.16 * ss(0.08, 0.20, q.z); d = smax(d, low - q.y + 0.04 * s2, 0.10);
    let face = ell(q, v(0., -0.44, 0.90), v(0.585 * w, 1.00, 0.72)); let m = q.mx(); let tem = ell(m, v(0.46 * w, 0.50, 0.62), v(0.19, 0.26, 0.40)); smax(smax(d, -face, 0.05), -tem, 0.06)
}
/// цвет прядей той же стрижки
pub fn hair_part_col(q: V3, col: V3, grey: f32) -> Surf { let ang = q.x.atan2(-q.z + 0.25); let top = ss(0.45, 0.75, q.y); let wv = noise(v(q.z * 3.0, q.y * 2.0 + q.x, 7.0)); let s = mix(noise(v(ang * 24.0, q.y * 2.0 + ang, 3.0)), noise(v(q.z * 27.0 + wv * 9.0 + q.x * 4.0, q.x * 2.5, 5.0)), top); let c = col.lerp(rgb(0x8d8a86), sat(grey * (0.3 + s))); Surf::new(c * (0.45 + 1.05 * s)).spec(0.30 * (0.3 + s), 16.0) }
/// взгляд на зрителя в осях головы: глаза не отпускают игрока, даже когда голова покачивается
pub fn look_at(s: &Skel) -> V3 { let d = v(0.0, -0.05, 1.0).norm(); let h = &s.head; v(d.dot(h.x) * 0.9, d.dot(h.y).max(-0.30), d.dot(h.z)) }
