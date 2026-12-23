//! Параметрический человек: голова с лицом, причёска, тело, одежда. Всё можно дополнять своими деталями в бинарнике персонажа.
use crate::{figure::*, math::*, rig::*};
// ---- номера материалов (свои начинайте с 40) ----
pub const SKIN: u32 = 1; pub const HAIR: u32 = 2; pub const EYE: u32 = 3; pub const MOUTH: u32 = 4; pub const TEETH: u32 = 5;
pub const TOP: u32 = 10; pub const SHIRT: u32 = 11; pub const TIE: u32 = 12; pub const BOT: u32 = 13; pub const SHOE: u32 = 14; pub const BELT: u32 = 15; pub const SOLE: u32 = 16; pub const SOCK: u32 = 17; pub const BTN: u32 = 18;
/// масштаб головы: 1 единица лица = HU метров (подбородок y≈-1, макушка y≈+1)
pub const HU: f32 = 0.118;
#[derive(Clone, Copy)]
pub struct Face { pub wide: f32, pub jaw: f32, pub chin: f32, pub cheek: f32, pub brow: f32, pub nose: f32, pub nosew: f32, pub lips: f32, pub eye: f32, pub open: f32, /// 0 молодой — 1 старый
    pub age: f32, /// открытие рта 0..1
    pub mouth: f32, pub smile: f32, pub gaze: V3, pub skin: V3, pub lip: V3, pub iris: V3, pub browc: V3, /// густота бровей и щетина
    pub browk: f32, pub stubble: f32, /// круги под глазами
    pub tired: f32, /// без бровей/глаз
    pub noeyes: bool, pub fem: f32 }
impl Default for Face { fn default() -> Self { Face { wide: 1.0, jaw: 1.0, chin: 1.0, cheek: 1.0, brow: 1.0, nose: 1.0, nosew: 1.0, lips: 1.0, eye: 1.0, open: 1.0, age: 0.25, mouth: 0.0, smile: 0.0, gaze: v(0., 0., 1.), skin: rgb(0xc9a58c), lip: rgb(0x9c6a5c), iris: rgb(0x4a3a2a), browc: rgb(0x2a201a), browk: 1.0, stubble: 0.0, tired: 0.5, noeyes: false, fem: 0.0 } } }
#[derive(Clone, Copy, PartialEq)] pub enum HK { None, Short, Side, Bob, Long, Bun, Bald, Curly, Messy }
#[derive(Clone, Copy)] pub struct Hair { pub k: HK, pub col: V3, pub vol: f32, /// чёлка 0..1
    pub bang: f32, pub len: f32, pub grey: f32 }
impl Default for Hair { fn default() -> Self { Hair { k: HK::Short, col: rgb(0x2a211b), vol: 0.0, bang: 0.0, len: 1.0, grey: 0.0 } } }
/// Лицо в единицах головы: расстояние и материал
pub fn face(q: V3, f: &Face) -> D {
    let mut r = D::new(); let bound = q.len() - 1.45; if bound > 0.5 { return D { d: bound, m: SKIN }; }
    let m = q.mx(); let w = f.wide; let fe = f.fem;
    let mut d = ell(q, v(0., 0.24, -0.13), v(0.665 * w, 0.755, 0.80));
    d = smin(d, ell(q, v(0., -0.20, 0.17), v(0.445 * w, 0.64, 0.505)), 0.20);
    let op = f.mouth * 0.42; // челюсть уходит вниз
    let jy = -op;
    d = smin(d, cone(m, v(0.375 * w * f.jaw, -0.36 + jy * 0.35, -0.08), v(0.105 * f.jaw, -0.85 + jy, 0.42), 0.100, 0.100), 0.16 + 0.05 * fe);
    d = smin(d, ell(q, v(0., -0.86 + jy, 0.45), v(0.17 * f.jaw * (1.0 - 0.25 * fe), 0.13, 0.13 * f.chin)), 0.15);
    d = smin(d, ell(m, v(0.355 * w, -0.12, 0.40), v(0.165, 0.115, 0.17) * f.cheek), 0.15);
    d = smin(d, cone(m, v(0.09, 0.20, 0.635), v(0.42 * w, 0.19, 0.42), 0.075 * f.brow, 0.06), 0.13);
    // виски и щёки внутрь
    d = smax(d, -ell(m, v(0.86 * w, 0.14, 0.42), v(0.20, 0.34, 0.30)), 0.16);
    d = smax(d, -ell(m, v(0.55 * w, -0.46, 0.60), v(0.15, 0.26, 0.17) * (0.55 + 0.75 * f.age)), 0.22);
    // глазницы
    let ex = 0.262 * w;
    d = smax(d, -ell(m, v(ex, 0.035, 0.745), v(0.185, 0.125, 0.17)), 0.12);
    // рот: выступ, губы
    d = smin(d, ell(q, v(0., -0.47 + jy * 0.3, 0.47), v(0.25, 0.20, 0.185)), 0.16);
    let sm = f.smile * 0.10; let my = -0.475;
    let lipx = 0.185 * (1.0 + 0.2 * f.smile); let curve = |x: f32| (x / lipx) * (x / lipx);
    let ly = my + sm * curve(m.x);
    let up = ell(q, v(0., my + 0.030 + sm * curve(m.x), 0.635 - 0.55 * m.x * m.x * 3.0), v(lipx, 0.040 * f.lips, 0.045));
    let lo = ell(q, v(0., my - 0.045 + jy * 0.95 + sm * curve(m.x), 0.625 - 0.55 * m.x * m.x * 3.0), v(lipx * 0.86, 0.050 * f.lips, 0.050));
    let lips = up.min(lo); d = smin(d, lips, 0.035);
    if f.mouth > 0.02 { d = smax(d, -ell(q, v(0., my - 0.005 + jy * 0.5, 0.56), v(lipx * (0.92 - 0.25 * f.mouth), 0.02 + op * 0.62, 0.28)), 0.03); }
    else { d = smax(d, -ell(q, v(0., ly - 0.004, 0.70), v(lipx * 0.97, 0.010, 0.08)), 0.014); }
    // нос
    let nl = f.nose; let nw = f.nosew;
    d = smin(d, cone(q, v(0., 0.10, 0.625), v(0., -0.235, 0.795 + 0.05 * nl), 0.052 * nw, 0.068 * nw), 0.085);
    d = smin(d, sph(q, v(0., -0.245, 0.815 + 0.05 * nl), 0.070 * nw), 0.05);
    d = smin(d, ell(m, v(0.092 * nw, -0.272, 0.725), v(0.056, 0.050, 0.068)), 0.045);
    d = smax(d, -ell(m, v(0.045 * nw, -0.318, 0.765), v(0.026, 0.026, 0.045)), 0.02);
    // носогубная складка и морщины
    let fold = cone(m, v(0.13, -0.27, 0.665), v(0.245, -0.50, 0.50), 0.012, 0.012); d = smax(d, -(fold - 0.010 * f.age), 0.045 + 0.02 * f.age);
    if f.age > 0.3 && d.abs() < 0.08 {
        let k = f.age; let fh = bell(q.y, 0.50, 0.30) * bell(m.x, 0.0, 0.5) * (0.5 + 0.5 * ((q.y + 0.03 * (m.x * 7.0).cos()) * 62.0).sin());
        let bag = cone(m, v(ex - 0.10, -0.135, 0.56), v(ex + 0.10, -0.115, 0.50), 0.02, 0.018);
        d += 0.012 * k * fh * fh; d = smin(d, bag + 0.006, 0.05 * k); d += 0.010 * k * (fbm(q * 9.0, 2) - 0.5);
    }
    // уши
    let e = m - v(0.655 * w, 0.0, -0.10); let e = e.roty(-0.45).rotz(-0.10);
    let ear = smax(ell(e, vs(0.0), v(0.055, 0.185, 0.115)), -ell(e, v(0.055, 0.01, 0.015), v(0.045, 0.125, 0.07)), 0.03); d = smin(d, ear, 0.05);
    r.add(d, SKIN);
    // глаза и веки
    if !f.noeyes { let c = v(ex, 0.030, 0.480); let er = 0.150 * f.eye; let ball = sph(m, c, er);
        let lid = sph(m, c, er + 0.024); let tilt = (m.x - ex) * 0.10;
        let hole = ell(m, v(ex, 0.018 + tilt, 0.70), v(0.138 * f.eye, 0.050 * f.open * f.eye, 0.28));
        let lid = smax(lid, -hole, 0.012); let mut l2 = smin(r.d, lid, 0.045); l2 = smax(l2, -hole, 0.014); r.d = l2; r.add(ball, EYE); }
    if f.mouth > 0.02 { let t = smax(ell(q, v(0., my + 0.012, 0.50), v(0.135, 0.045, 0.10)), -(q.z - 0.40), 0.02); r.add(t, TEETH); let tl = ell(q, v(0., my - 0.05 + jy * 0.92, 0.47), v(0.12, 0.035, 0.10)); r.add(tl, TEETH); }
    r
}
/// Цвет лица. q — точка в единицах головы.
pub fn face_surf(q: V3, f: &Face, m: u32) -> Surf {
    let a = q.mx(); let ex = 0.262 * f.wide;
    if m == EYE { let side = if q.x < 0.0 { -1.0 } else { 1.0 }; let n = (q - v(side * ex, 0.030, 0.480)).norm(); let g = f.gaze.norm(); let k = n.dot(g);
        let c = if k > 0.978 { vs(0.006) } else if k > 0.895 { f.iris * (0.45 + 0.9 * ss(0.975, 0.91, k)) } else { rgb(0xc9bdb0) * (0.70 + 0.25 * ss(0.4, 0.8, k)) }; return Surf::new(c).spec(0.9, 60.0); }
    if m == TEETH { return Surf::new(rgb(0xb5a888)).spec(0.3, 30.0); }
    let mut c = f.skin; let n1 = fbm(q * 5.0, 3); let n2 = noise(q * 26.0);
    c = c * (0.86 + 0.22 * n1 + 0.08 * n2);
    // тёплые зоны: щёки, нос, уши
    let warm = bell(a.x, 0.36, 0.28) * bell(q.y, -0.20, 0.28) * 0.5 + bell(q.x, 0.0, 0.16) * bell(q.y, -0.24, 0.16) * 0.7 + ss(0.60, 0.70, a.x) * 0.5;
    c = c.lerp(c * v(1.10, 0.80, 0.72), sat(warm));
    // круги под глазами
    let te = bell(a.x, ex, 0.21) * bell(q.y, -0.06, 0.17) * ss(0.2, 0.45, q.z); c = c.lerp(c * v(0.62, 0.52, 0.55), sat(te * f.tired * 1.1));
    // веко/ресницы
    let up = bell(q.y, 0.085 * f.open + 0.01, 0.035) * bell(a.x, ex, 0.17) * ss(0.45, 0.55, q.z); c = c * (1.0 - (0.45 + 0.4 * f.fem) * sat(up * 1.3));
    if f.stubble > 0.0 { let s = ss(-0.30, -0.45, q.y) * ss(-0.05, 0.12, q.z) + bell(q.x, 0.0, 0.2) * bell(q.y, -0.38, 0.07) * 0.8; let s = sat(s) * (0.55 + 0.45 * noise(q * 60.0)); c = c.lerp(c * v(0.45, 0.46, 0.50), sat(s * f.stubble)); }
    // губы
    let my = -0.475 - 0.02 + if f.mouth > 0.0 && q.y < -0.5 { -f.mouth * 0.42 * 0.9 } else { 0.0 }; let sm = f.smile * 0.10 * (a.x / 0.185).powi(2);
    let lp = ss(0.10 * (1.0 + f.mouth), 0.045, (q.y - my - sm).abs() * (1.0 + a.x * 2.2)) * ss(0.225, 0.15, a.x) * ss(0.45, 0.55, q.z); c = c.lerp(f.lip, sat(lp * (0.55 + 0.45 * f.fem)));
    // брови
    let by = 0.225 + 0.035 * bell(a.x, ex + 0.05, 0.20) - 0.07 * ss(0.38, 0.52, a.x); let bw = 0.050 * f.browk * (1.0 - 0.45 * ss(0.30, 0.48, a.x));
    let b = ss(bw, bw * 0.35, (q.y - by).abs()) * ss(0.06, 0.12, a.x) * ss(0.50, 0.40, a.x) * ss(0.2, 0.35, q.z); let b = b * (0.55 + 0.45 * noise(v(q.x * 40.0 + q.y * 30.0, q.y * 14.0, 0.0)));
    if !f.noeyes { c = c.lerp(f.browc, sat(b * 1.25) * sat(f.browk * 1.5)); }
    if f.mouth > 0.02 { let inn = ell(q, v(0., -0.48 - f.mouth * 0.21, 0.56), v(0.17, 0.03 + f.mouth * 0.27, 0.30)); if inn < 0.012 { c = c.lerp(rgb(0x1c0607), ss(0.012, -0.03, inn)); } }
    Surf::new(c).spec(0.16, 14.0).sss(0.55)
}
/// Причёска в единицах головы
pub fn hair(q: V3, h: &Hair, f: &Face) -> f32 {
    if h.k == HK::None || h.k == HK::Bald && q.y > 0.35 && h.vol >= 0.0 && false { return 9.0; }
    let b = q.len() - 1.9 - h.len * 0.6; if b > 0.6 { return b; }
    let m = q.mx(); let w = f.wide; let vo = h.vol;
    let ang = q.x.atan2(-q.z + 0.35); // вокруг головы
    let st = |k: f32| { let a = noise(v(ang * k, q.y * 1.3 + ang, 3.0)); let c = noise(v(ang * k * 2.7, q.y * 2.6, 8.0)); 0.65 * a + 0.35 * c };
    let shell = ell(q, v(0., 0.26, -0.14), v(0.690 * w + vo * 0.8, 0.775 + vo, 0.825 + vo * 0.8));
    let hl = 0.64 - 0.40 * h.bang; // линия волос
    let facecut = ell(q, v(0., hl - 1.02, 0.90), v(0.60 * w, 0.98, 0.72));
    let disp = (st(7.0) - 0.5) * 0.085 + (st(19.0) - 0.5) * 0.045 + (st(44.0) - 0.5) * 0.02;
    match h.k {
        HK::Bald => { let ring = smax(shell + 0.045, q.y - 0.22 + 0.25 * ss(0.2, -0.6, q.z), 0.1); let r = smax(ring, -facecut, 0.06); smax(r, -(q.y + 0.42), 0.08) + disp * 0.5 }
        HK::Short | HK::Side | HK::Messy | HK::Curly => {
            let mut d = shell - if h.k == HK::Side { 0.035 * ss(-0.5, 0.5, q.x) + 0.03 * ss(0.3, 0.9, q.y) } else { 0.02 };
            if h.k == HK::Messy { d -= 0.10 * (ridge(v(q.x * 2.6 + q.y, q.y * 2.0, q.z * 2.6), 2) - 0.35); }
            if h.k == HK::Curly { let c = cell(q * 4.6); d += (c.0 - 0.45) * 0.17 - 0.05; }
            // затылок и виски подстрижены
            let low = -0.38 + 0.50 * ss(-0.35, 0.10, q.z) - 0.10 * ss(0.10, 0.22, q.z);
            d = smax(d, -(q.y - low), 0.10); d = smax(d, -facecut, 0.05);
            let jag = if h.bang > 0.05 { let z = 0.5 + 0.5 * noise(v(q.x * 9.0 + 3.0, 1.0, 0.0)); smax(ell(q, v(0.0, 0.44, 0.10), v(0.62 * w + vo * 0.6, 0.50 + vo * 0.6, 0.66 + vo)), -(q.y - (0.60 - 0.42 * h.bang) + 0.13 * z), 0.05) } else { 9.0 };
            d.min(jag) + disp * if h.k == HK::Curly { 0.25 } else { 1.0 }
        }
        HK::Bob | HK::Long => {
            let bot = -0.62 * h.len; let sp = 0.10 * ss(0.3, bot, q.y); // к низу шире
            let cur = ell(v(q.x, q.y.max(0.15), q.z), v(0., 0.27, -0.15), v(0.735 * w + vo * 0.8 + sp, 0.80 + vo, 0.86 + vo * 0.8));
            let mut d = smax(cur, bot - q.y + 0.07 * noise(v(ang * 9.0, 0.0, 0.0)), 0.06);
            let open = ell(q, v(0., hl - 1.10, 1.0), v(0.545 * w, 1.06, 0.92)); d = smax(d, -open, 0.05);
            // внутри пусто (чтобы не залезало на шею спереди)
            d = smax(d, -ell(q, v(0., -0.95, 0.25), v(0.52 * w, 0.75, 0.62)), 0.08);
            if h.bang > 0.05 { let z = noise(v(q.x * 10.0 + 3.0, 1.0, 0.0)); let f = smax(ell(q, v(0.0, 0.40, 0.08), v(0.66 * w, 0.56 + vo, 0.70 + vo)), -(q.y - hl + 0.10 * z + 0.02), 0.04); d = smin(d, f, 0.05); }
            d + disp * 1.1
        }
        HK::Bun => { let mut d = smax(shell + 0.01, -facecut, 0.06); d = smax(d, -(q.y + 0.30 - 0.35 * ss(-0.2, 0.2, q.z)), 0.1); let bun = ell(q, v(0., 0.62, -0.92), v(0.33, 0.31, 0.30) * (1.0 + vo)); (d + disp * 0.7).min(bun + disp) }
        HK::None => { let _ = m; 9.0 }
    }
}
pub fn hair_surf(q: V3, h: &Hair) -> Surf {
    let ang = q.x.atan2(-q.z + 0.35); let s = 0.6 * noise(v(ang * 26.0, q.y * 1.6 + ang, 3.0)) + 0.4 * noise(v(ang * 70.0, q.y * 4.0, 5.0));
    let c = h.col.lerp(rgb(0x8d8a86), sat(h.grey * (0.4 + 1.1 * s))); Surf::new(c * (0.45 + 1.0 * s)).spec(0.28 * (0.3 + s), 16.0)
}
/// Кисть в локальных координатах кости (пальцы вдоль -y, большой палец к +z). sg — сторона, curl 0..1 сжатие, k — длина пальцев, sz — размер
pub fn hand(q: V3, sg: f32, curl: f32, k: f32, sz: f32) -> f32 {
    let q = v(q.x * -sg, q.y, q.z) / sz; let b = (q - v(0., -0.09, 0.)).len() - 0.13 * k.max(1.0); if b > 0.05 { return b * sz; }
    let mut d = bx(q, v(0.0, -0.048, 0.0), v(0.0145, 0.048, 0.037), 0.013); d = smin(d, cap(q, v(0., 0.02, 0.), v(0., -0.02, 0.), 0.024), 0.02);
    let ln = [0.078, 0.088, 0.083, 0.064];
    for i in 0..4 { let z = 0.029 - 0.0195 * i as f32; let l = ln[i] * k; let c = curl * (0.75 + 0.12 * i as f32) + 0.12; let a = v(0.0, -0.090 + 0.004 * (i as f32 - 1.5).abs(), z);
        let m1 = a + v((c * 0.9).sin(), -(c * 0.9).cos(), z * 0.6) * (l * 0.46); let e = m1 + v((c * 2.0).sin(), -(c * 2.0).cos(), z * 0.4) * (l * 0.50);
        d = smin(d, cone(q, a, m1, 0.0098, 0.0088), 0.010); d = smin(d, cone(q, m1, e, 0.0088, 0.0068), 0.004); }
    let t1 = v(0.006 + 0.012 * curl, -0.055, 0.052); d = smin(d, cone(q, v(0.004, -0.018, 0.026), t1, 0.0135, 0.0105), 0.014);
    d = smin(d, cone(q, t1, t1 + v(0.008 + 0.02 * curl, -0.034 * k, 0.006), 0.0105, 0.0078), 0.005); d * sz
}
#[derive(Clone, Copy, PartialEq)] pub enum Low { Pants, Skirt }
/// Одежда. Верх: thick — толщина, hem — насколько ниже таза опускается подол (м), flare — расклёшенность, vneck — ширина выреза у шеи, vlow — низ выреза (координата y в кости груди)
#[derive(Clone, Copy)]
pub struct Outfit { pub thick: f32, pub hem: f32, pub flare: f32, pub vneck: f32, pub vlow: f32, pub collar: f32, pub lapel: f32, pub tie: bool, pub sleeve: f32, pub fold: f32, pub placket: bool, pub low: Low, pub pthick: f32, pub skirt: f32, pub sflare: f32, pub boot: f32, pub heel: f32,
    pub top: V3, pub shirt: V3, pub tiec: V3, pub bot: V3, pub shoe: V3, pub dirt: f32 }
impl Default for Outfit { fn default() -> Self { Outfit { thick: 0.016, hem: 0.10, flare: 0.012, vneck: 0.055, vlow: -0.06, collar: 0.022, lapel: 1.0, tie: false, sleeve: 1.0, fold: 1.0, placket: true, low: Low::Pants, pthick: 0.018, skirt: 0.45, sflare: 0.06, boot: 0.0, heel: 0.0,
    top: rgb(0x3c4148), shirt: rgb(0xa8a59c), tiec: rgb(0x3a1f1f), bot: rgb(0x33363b), shoe: rgb(0x1c1917), dirt: 0.5 } } }
#[derive(Clone)]
pub struct Human { pub b: Body, pub s: Skel, pub f: Face, pub h: Hair, pub o: Outfit, pub curl: f32, pub handk: f32 }
impl Human {
    pub fn new(b: Body, s: Skel) -> Human { Human { b, s, f: Face::default(), h: Hair::default(), o: Outfit::default(), curl: 0.35, handk: 1.0 } }
    /// точка в единицах головы
    #[inline(always)] pub fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / (HU * self.b.head) }
    /// голова: лицо + шея + волосы
    pub fn head(&self, p: V3) -> D {
        let k = HU * self.b.head; let q = self.hq(p); let mut r = face(q, &self.f); r.d *= k;
        let n = self.s.neck.l(p); let l = 1.0 - 0.18 * self.f.fem;
        let nk = cone(n, v(0., -0.06, -0.005), v(0., self.b.neck + 0.05, -0.012), 0.060 * l, 0.050 * l); r.adds(nk, SKIN, 0.035);
        r.add(hair(q, &self.h, &self.f) * k, HAIR); r
    }
    /// торс без одежды (гладкая форма)
    pub fn torso(&self, p: V3) -> f32 {
        let b = &self.b; let c = self.s.chest.l(p); let s = self.s.spine.l(p); let e = self.s.pelvis.l(p); let t = b.torso / 0.5;
        let mut d = ell(c, v(0., 0.015 * t, 0.0), v(b.chest, 0.20 * t, b.depth));
        d = smin(d, cap(c, v(-b.sh * 0.86, 0.135 * t, -0.012), v(b.sh * 0.86, 0.135 * t, -0.012), 0.050 * b.limb), 0.07);
        d = smin(d, cone(c.mx(), v(0.03, 0.205 * t, -0.03), v(b.sh * 0.7, 0.155 * t, -0.02), 0.045, 0.035), 0.05);
        d = smin(d, ell(s, v(0., 0.05 * t, 0.004 + b.belly * 0.5), v(b.waist, 0.17 * t, b.depth * 0.88 + b.belly)), 0.09);
        d = smin(d, ell(e, v(0., -0.01, -0.008), v(b.pelv, 0.13, 0.112)), 0.08);
        if b.bust > 0.0 { d = smin(d, ell(c.mx(), v(b.chest * 0.45, -0.035 * t, b.depth * 0.72), v(0.062, 0.062, b.bust)), 0.05); } d
    }
    #[inline(always)] fn cloth(&self, q: V3, k: f32) -> f32 { { let g = ss(0.38, 0.72, noise(v(q.x * 5.0 + 4.0, q.y * 6.0, q.z * 5.0 + 2.0))); let a = ridge(v(q.x * 9.0 + q.y * 7.0, q.y * 15.0 - q.x * 9.0, q.z * 8.0), 2); let f = noise(v(q.x * 34.0 + q.y * 20.0, q.y * 46.0, q.z * 34.0)); -((a - 0.3).max(0.0) * 0.016 * (0.25 + g) + (f - 0.5) * 0.0016) * k * self.o.fold } }
    pub fn upper(&self, p: V3) -> D {
        let o = &self.o; let b = &self.b; let mut r = D::new(); let c = self.s.chest.l(p); let e = self.s.pelvis.l(p); let t = b.torso / 0.5;
        let bd = (p - self.s.spine.o - self.s.chest.y * 0.1).len() - 0.55; if bd > 0.25 { return D { d: bd, m: TOP }; }
        let mut d = self.torso(p) - o.thick;
        // подол куртки
        if o.hem > 0.0 { let y0 = 0.10; let y1 = -o.hem; let k = sat((y0 - e.y) / (y0 - y1)); let wv = 1.0 + 0.05 * (e.x.atan2(e.z) * 7.0).sin() * k * o.fold; let xs = if o.low == Low::Skirt { 0.030 * k } else { 0.0 }; let rx = (b.pelv + o.thick + xs + o.flare * k) * wv; let rz = (0.116 + b.belly * 0.4 + o.thick + xs + o.flare * k) * wv;
            let el = { let q = v(e.x / rx, 0.0, e.z / rz); let l = q.len(); (l - 1.0) * rx.min(rz) }; let sk = smax(el, (e.y - 0.5 * (y0 + y1)).abs() - 0.5 * (y0 - y1), 0.015); d = smin(d, sk, 0.05); d = d.max(y1 - e.y - 0.0); }
        if d < 0.06 {
            d += self.cloth(v(c.x.abs(), c.y, c.z), 0.9) * ss(0.22, 0.05, c.y);
            if c.z > 0.0 { // вырез, лацканы, планка
                let vy = sat((c.y - o.vlow) / (0.20 * t - o.vlow)); let vw = o.vneck * vy; let ax = c.x.abs();
                if o.vneck > 0.0 { let ins = ss(vw + 0.004, vw - 0.004, ax) * ss(o.vlow - 0.004, o.vlow + 0.01, c.y); d += 0.012 * ins; if o.lapel > 0.0 { let lw = vw + 0.050 * o.lapel * (0.35 + 0.65 * vy) * ss(o.vlow - 0.02, o.vlow + 0.06, c.y); d -= 0.007 * ss(lw + 0.003, lw - 0.003, ax) * (1.0 - ins); } }
                if o.tie && ax < 0.03 && c.y > o.vlow - 0.03 { let tw = mix(0.024, 0.012, vy); d -= 0.010 * ss(tw + 0.003, tw - 0.003, ax) * ss(o.vlow - 0.05, o.vlow, c.y); }
                if o.placket && c.y < o.vlow + 0.01 { d -= 0.0035 * ss(0.003, -0.003, c.x.abs() - 0.012); }
            } }
        r.add(d, TOP);
        // воротник
        if o.collar > 0.0 { let n = self.s.neck.l(p); let q = v(n.x, n.y - 0.02 + 0.25 * n.z.max(0.0), n.z + 0.004); let l = (q.x * q.x + q.z * q.z).sqrt(); let co = smax((l - 0.070 - 0.12 * (0.03 - q.y).max(0.0)).abs() - 0.006, (q.y + 0.004).abs() - o.collar, 0.006); let co = smax(co, -(0.016 * ss(-0.02, 0.03, q.y) - q.x.abs()).min(q.z), 0.004); r.adds(co, if o.vneck > 0.0 { SHIRT } else { TOP }, 0.008); }
        // рукава
        for i in 0..2 { let a = self.s.uarm[i].l(p); let f = self.s.farm[i].l(p); if (p - self.s.farm[i].o).len() - 0.42 * (b.uarm / 0.295) > r.d { continue; }
            let l = b.limb; let th = o.thick; let el = o.sleeve;
            let mut s = cone3(a, v(0., 0.0, 0.), v(0., -b.uarm, 0.), 0.049 * l + th, 0.043 * l + th, 0.036 * l + th * 1.1);
            if el < 0.6 { s = smax(s, -(a.y + b.uarm * el * 1.7), 0.006); } else { s = smin(s, cone(f, v(0., 0., 0.), v(0., -b.farm * 0.94 * el, 0.), 0.036 * l + th * 1.1, 0.027 * l + th * 1.0), 0.03); s = smax(s, -(f.y + b.farm * 0.955 * el), 0.006); }
            if s < 0.05 { let en = bell(a.y, -b.uarm, 0.11); s += self.cloth(v(f.x, f.y * 1.5, f.z), 0.8 + 1.1 * en); }
            r.adds(s, TOP, 0.030); }
        r
    }
    pub fn hands(&self, p: V3) -> D { let mut r = D::new(); for i in 0..2 { if self.o.sleeve < 0.95 { let a = self.s.uarm[i].l(p); let f = self.s.farm[i].l(p); let l = self.b.limb; r.add(smin(cone(a, v(0., -0.1, 0.), v(0., -self.b.uarm, 0.), 0.045 * l, 0.037 * l), cone3(f, v(0., 0., 0.), v(0., -self.b.farm, 0.), 0.037 * l, 0.036 * l, 0.024 * l), 0.03), SKIN); }
            r.add(hand(self.s.hand[i].l(p), SG[i], self.curl, self.handk, 0.98 * self.b.limb.max(0.86)), SKIN); } r }
    pub fn lower(&self, p: V3) -> D {
        let o = &self.o; let b = &self.b; let mut r = D::new(); let bd = p.y - self.s.pelvis.o.y - 0.25; if bd > 0.3 { return D { d: bd, m: BOT }; } let l = b.limb.max(0.9);
        if o.low == Low::Pants {
            let e = self.s.pelvis.l(p); let mut d = ell(e, v(0., -0.02, -0.006), v(b.pelv + 0.004, 0.13, 0.114) ) - o.pthick * 0.6;
            for i in 0..2 { let a = self.s.thigh[i].l(p); let k = self.s.shin[i].l(p); let t = o.pthick;
                let mut s = cone3(a, v(0., 0., 0.), v(0., -b.thigh, 0.), 0.078 * l + t, 0.072 * l + t, 0.054 * l + t); s = smin(s, cone3(k, v(0., 0., 0.), v(0., -b.shin * 0.97, 0.), 0.054 * l + t, 0.052 * l + t, 0.040 * l + t * 1.7), 0.03);
                if o.boot > 0.0 { let by = -(b.shin - o.boot); s = smax(s, -(k.y - by + 0.02), 0.01); } else { s = smax(s, -(k.y + b.shin * 1.0 + 0.012 * noise(k * 30.0)), 0.008); }
                if s < 0.05 { let kn = bell(k.y, 0.0, 0.12) + 1.2 * bell(k.y, -b.shin, 0.13); s += self.cloth(v(k.x * 0.8, k.y * 1.2, k.z * 0.8), 0.7 + 0.8 * kn) - 0.0035 * ss(0.006, 0.0, k.x.abs()) * ss(0.0, 0.03, k.z); }
                d = if i == 0 { smin(d, s, 0.05) } else { smin(d, s, 0.035) }; }
            r.add(d, BOT);
        } else {
            for i in 0..2 { let a = self.s.thigh[i].l(p); let k = self.s.shin[i].l(p); let mut s = cone3(a, v(0., 0., 0.), v(0., -b.thigh, 0.), 0.072 * l, 0.064 * l, 0.047 * l); s = smin(s, cone3(k, v(0., 0., 0.), v(0., -b.shin, 0.), 0.046 * l, 0.049 * l, 0.030 * l), 0.03); r.add(s, SOCK); }
            let e = self.s.pelvis.l(p); let k = sat((0.08 - e.y) / (o.skirt + 0.08)); let an = e.x.atan2(e.z); let wv = 0.012 * k * (an * 9.0 + 2.0 * noise(v(an * 2.0, e.y * 3.0, 0.0))).sin() * o.fold;
            // подол тянется за коленями
            let mut leg = 9.0f32; for i in 0..2 { let a = self.s.thigh[i].w(v(0., -b.thigh * 0.45, 0.)); let kn = self.s.shin[i].o; let e2 = self.s.shin[i].w(v(0., -b.shin * 0.8, 0.)); leg = leg.min(smin(cone(p, a, kn, 0.10 * l, 0.085 * l + 0.4 * o.sflare), cone(p, kn, e2, 0.085 * l + 0.4 * o.sflare, 0.07 * l + 0.8 * o.sflare), 0.05)); }
            let rx = b.pelv + 0.012 + o.sflare * k; let rz = 0.118 + o.sflare * k; let q = v(e.x / rx, 0.0, e.z / rz).len(); let mut d = (q - 1.0) * rx.min(rz) * 0.9; d = smin(d, leg, 0.10) + wv; d = smax(d, (e.y - 0.08).max(-o.skirt - e.y - 0.010 * (an * 5.0).sin()), 0.012); r.add(d * 0.85, BOT);
        }
        // обувь
        for i in 0..2 { let q = self.s.foot[i].l(p); if (q - v(0., -0.04, 0.05)).len() - 0.22 - o.boot > r.d { continue; } let l = b.limb.max(0.86).min(1.05); let q = q / l; let hl = o.heel;
            let mut d = ell(q, v(0., -0.045, 0.085), v(0.047, 0.036, 0.105)); d = smin(d, ell(q, v(0., -0.022, -0.022), v(0.040, 0.052, 0.055)), 0.05); d = smin(d, cone(q, v(0., 0.00, -0.008), v(0., -0.035, 0.05), 0.042, 0.036), 0.04);
            if o.boot > 0.0 { let k = self.s.shin[i].l(p); d = smin(d, cone(k, v(0., -b.shin + o.boot, -0.004), v(0., -b.shin, 0.0), 0.056 * l, 0.045 * l) / l, 0.03); d = smax(d, (k.y + b.shin - o.boot) / l, 0.008); }
            d = smax(d, -(q.y + 0.078), 0.008); r.add(d * l, SHOE);
            let so = smax(ell(v(q.x, 0.0, q.z), v(0., 0., 0.045), v(0.050, 1.0, 0.152)), (q.y + 0.078).abs() - 0.0075 - hl * ss(0.0, -0.03, q.z), 0.004); r.add(so * l, SOLE); }
        r
    }
    pub fn full(&self, p: V3) -> D { let mut r = self.upper(p); r.join(self.lower(p)); r.join(self.head(p)); r.join(self.hands(p)); r }
    /// стандартная раскраска
    pub fn paint(&self, p: V3, n: V3, m: u32) -> Surf {
        let o = &self.o; let c = self.s.chest.l(p); let grime = fbm(p * 7.0, 3); let weave = 0.90 + 0.20 * noise(v(p.x * 240.0, p.y * 240.0, p.z * 240.0)); let dk = |a: V3, k: f32| a * weave * (1.0 - o.dirt * 0.55 * k * ss(0.42, 0.72, grime)) * (0.88 + 0.24 * fbm(p * 2.3, 2));
        match m {
            SKIN => { let q = self.hq(p); if q.len() < 1.35 { face_surf(q, &self.f, SKIN) } else { let nz = fbm(p * 40.0, 2); Surf::new(self.f.skin * (0.80 + 0.25 * nz) * v(1.0, 0.92, 0.88)).spec(0.12, 14.0).sss(0.5) } }
            EYE | TEETH => face_surf(self.hq(p), &self.f, m), HAIR => hair_surf(self.hq(p), &self.h),
            TOP | SHIRT | TIE => { let t = self.b.torso / 0.5; let vy = sat((c.y - o.vlow) / (0.20 * t - o.vlow)); let vw = o.vneck * vy; let ax = c.x.abs(); let front = c.z > 0.0 && (p - self.s.chest.o).len() < 0.42 && self.s.uarm.iter().all(|u| { let a = u.l(p); (a.x * a.x + a.z * a.z).sqrt() > 0.05 });
                if m == SHIRT { return Surf::new(dk(o.shirt, 0.5)).spec(0.03, 8.0); }
                if front && o.vneck > 0.0 && ax < vw && c.y > o.vlow { if o.tie && ax < mix(0.024, 0.012, vy) + 0.001 { return Surf::new(dk(o.tiec, 0.4)).spec(0.12, 12.0); } return Surf::new(dk(o.shirt, 0.6)).spec(0.03, 8.0); }
                if front && o.placket && c.y < o.vlow && ax < 0.010 && ((c.y * 9.5).fract().abs() - 0.5).abs() < 0.075 { return Surf::new(o.top * 0.45).spec(0.5, 30.0); }
                Surf::new(dk(o.top, 1.0)).spec(0.035, 7.0) }
            BOT => Surf::new(dk(o.bot, 1.3) * (0.72 + 0.28 * ss(0.05, 0.5, p.y))).spec(0.03, 7.0), SOCK => Surf::new(o.bot.lerp(self.f.skin, 0.35) * (0.7 + 0.2 * weave)).spec(0.10, 12.0).sss(0.2),
            SHOE => Surf::new(dk(o.shoe, 0.8)).spec(0.35, 22.0), SOLE => Surf::new(o.shoe * 0.55).spec(0.05, 8.0), BELT => Surf::new(rgb(0x231a14)).spec(0.3, 20.0), BTN => Surf::new(rgb(0x8a8072)).spec(0.7, 30.0),
            _ => { let _ = n; Surf::new(vs(0.3)) }
        }
    }
}
impl Figure for Human { fn map(&self, p: V3) -> D { self.full(p) } fn surf(&self, p: V3, n: V3, m: u32) -> Surf { self.paint(p, n, m) } }
