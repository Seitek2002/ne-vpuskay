//! Электрик, 45 лет: белая потёртая каска с фонарём, синий комбинезон со светоотражающими полосами, пояс с инструментом.
use art::prelude::*;
#[path = "../shared/hum1.rs"] mod hum1; use hum1::*;
const HELM: u32 = 60; const RUB: u32 = 61; const LENS: u32 = 62; const LBOX: u32 = 63; const LEA: u32 = 64; const MET: u32 = 65; const RED: u32 = 66; const YEL: u32 = 67; const ORG: u32 = 68; const TSH: u32 = 69; const STR: u32 = 70; const HR: u32 = 71;
const PR: [N; 9] = [[-0.16, 0.172, 0.126, -0.006], [-0.06, 0.181, 0.134, -0.004], [0.03, 0.170, 0.131, 0.004], [0.075, 0.161, 0.126, 0.008], [0.15, 0.178, 0.143, 0.014], [0.24, 0.186, 0.146, 0.009], [0.34, 0.192, 0.137, 0.000], [0.42, 0.180, 0.118, -0.008], [0.50, 0.150, 0.095, -0.014]];
const DROP: f32 = 0.022;
struct E { r: R1, f: Fc }
fn body() -> Body { let mut b = Body::man().scale(1.01); b.head = 1.06; b }
fn look() -> Fc { Fc { w: 1.03, jaw: 1.06, chin: 1.05, cheek: 1.02, fat: 0.35, hollow: 0.55, brow: 1.12, nl: 1.05, nw: 1.18, hump: 0.4, lip: 0.85, mw: 1.05, eye: 1.05, open: 1.0, droop: 0.7, worry: 0.75, age: 0.75, bags: 0.8, tired: 0.75, part: 0.35, corner: -0.22, stub: 0.70, browk: 1.25, dirt: 0.16, red: 0.65, skin: rgb(0xe0b89d), iris: rgb(0x3d525c), browc: rgb(0x2b2119), ..Default::default() } }
impl E {
    /// детали комбинезона: перед (z>0) и спина
    fn deco(&self, q: V3) -> Dc {
        let mut c = Dc::default(); let (x, h) = (q.x, q.y); let ax = x.abs();
        // светоотражающая полоса вокруг груди
        c.patch((h - 0.262).abs() - 0.026, 0.0015, STR);
        if q.z > 0.0 {
            c.patch(rect2(x, h, 0.004, 0.30, 0.017, 0.21, 0.002), 0.003, 0); for i in 0..4 { let d = ((x - 0.004).powi(2) + (h - 0.445 + 0.085 * i as f32).powi(2)).sqrt(); if i != 2 { c.dot(d, 0.0065, 0.003, MET); } }
            // нагрудные карманы с клапанами
            c.patch(rect2(ax, h, 0.092, 0.342, 0.046, 0.044, 0.006), 0.004, 0); c.patch(rect2(ax, h, 0.092, 0.376, 0.049, 0.015, 0.004), 0.004, 0); c.dot(((ax - 0.092).powi(2) + (h - 0.369).powi(2)).sqrt(), 0.0055, 0.002, MET);
            // ручка и отвёртка в кармане
            if x > 0.0 { c.patch(rect2(x, h, 0.108, 0.405, 0.006, 0.022, 0.003), 0.007, YEL); } 
            // косые карманы, швы
            c.line(seg2(ax, h, 0.085, 0.045, 0.150, -0.085), 0.005, 0.004); c.line((h - 0.435 - 0.2 * (ax - 0.1)).abs(), 0.004, 0.002);
            if h < -0.02 { c.line(x.abs(), 0.004, 0.003); }
        } else {
            c.line((h - 0.405 + 0.04 * (ax / 0.15)).abs(), 0.004, 0.0025); c.line((ax - 0.105).abs().max(0.40 - h - 0.34), 0.004, 0.003); if h < 0.03 { c.line(ax, 0.004, 0.003); c.patch(rect2(ax, h, 0.088, -0.075, 0.048, 0.052, 0.006), 0.004, 0); }
            // нашивка-молния на спине
            let bolt = { let (bx, by) = (x, h - 0.352); let a = seg2(bx, by, 0.020, 0.045, -0.014, 0.002).min(seg2(bx, by, -0.014, 0.002, 0.014, -0.002)).min(seg2(bx, by, 0.014, -0.002, -0.018, -0.046)); a - 0.0085 }; c.patch(bolt, 0.001, YEL);
        }
        c
    }
    fn trunk(&self, p: V3) -> (f32, V3, f32, Dc) {
        let q = self.r.bend(p); let mut d = lathe(q, spl(&PR, q.y), 0.45); d = smax(d, (q.y - 0.475).max(-0.150 - q.y), 0.06); d = smin(d, self.r.yoke(p, 0.017, DROP), 0.05); let mut cv = 1.0; let mut dc = Dc::default();
        if d < 0.034 {
            // напуск над поясом, косые складки от подмышек, складки в паху
            let wst = bell(q.y, 0.135, 0.075); let r = rings(q, 1.7, 24.0); let an = q.x.atan2(q.z); let g = creases(an * 6.5, q.y * 6.0, if q.z > 0.0 { 2.0 } else { 6.0 }); let wg = bell(q.y, 0.115, 0.06) + 0.7 * bell(q.y, 0.03, 0.06);
            let ax = q.x.abs() - 0.165; let ay = q.y - 0.395; let rr = (ax * ax + ay * ay).sqrt(); let ap = creases(ay.atan2(-ax) * 5.5 + if q.x > 0.0 { 9.0 } else { 0.0 }, rr * 9.0, 3.0); let wa = bell(rr, 0.085, 0.070) * 0.7;
            let cr = { let (x, y) = (q.x.abs(), q.y + 0.13); creases(y.atan2(x + 0.02) * 6.0 + if q.x > 0.0 { 5.0 } else { 0.0 }, (x * x + y * y).sqrt() * 8.0, 7.0) }; let wc = bell(q.y, -0.08, 0.12) * if q.z > 0.0 { 1.0 } else { 0.6 };
            d -= 0.0085 * wst * (r - 0.4) + 0.0055 * wg * (g - 0.4) + 0.0070 * wa * (ap - 0.4) + 0.0065 * wc * (cr - 0.4) + 0.0025 * (rings(q, 8.0, 13.0) - 0.4);
            cv = 1.0 - (1.0 - r) * wst * 0.9 - (1.0 - g) * wg.min(1.0) * 0.7 - (1.0 - ap) * wa * 0.8 - (1.0 - cr) * wc * 0.6; dc = self.deco(q); d -= dc.h; }
        (d, q, cv.max(0.0), dc)
    }
    const SL: Sl = Sl { r: [0.068, 0.058, 0.043], len: 0.93, k: 1.0, sd: 1.0 }; const LG: Lg = Lg { r: [0.101, 0.076, 0.069], cut: 0.045, k: 1.0, sd: 2.0 }; const SH: Sh = Sh { w: 1.16, l: 1.08, toe: 1.0, sole: 0.022, heel: 0.006, shaft: 0.12 };
    /// полосы на рукавах и штанинах
    fn band_a(y: f32) -> f32 { (y + 0.165).abs() - 0.021 } fn band_l(&self, y: f32) -> f32 { (y + self.r.b.thigh + 0.165).abs() - 0.024 }
    fn helm(&self, q0: V3) -> D {
        let mut r = D::new(); let q = v(q0.x, q0.y - 0.36, q0.z).rotx(0.05); let bd = (q - v(0., 0.15, 0.05)).len() - 1.35; if bd > 0.3 { r.add(bd, HELM); return r; }
        let mut d = ell(q, v(0., 0.02, -0.08), v(0.815, 0.76, 0.985)); let up = ss(0.15, 0.45, q.y);
        for k in [0.0f32, 0.21] { d -= 0.028 * ss(0.070, 0.035, (q.x.abs() - k).abs()) * up * ss(1.0, 0.7, q.z); } d -= 0.018 * ss(0.10, 0.06, q.y); d = smax(d, -q.y, 0.03);
        let z = q.z - 0.10; let br = { let (a, b) = (q.x / 0.90, z / if z > 0.0 { 1.20 } else { 1.13 }); let k = (a * a + b * b).sqrt(); (k - 1.0) * 0.90 }; let yb = q.y - 0.012 + 0.11 * z.max(0.0) * z.max(0.0) ; let br = smax(br, yb.abs() - 0.022, 0.03); d = smin(d, br, 0.06); r.add(d * 0.9, HELM);
        // ремень фонаря
        let st = (ell(q, v(0., 0.02, -0.08), v(0.835, 0.785, 1.005))).max((q.y - 0.20 - 0.10 * ss(0.3, 1.0, q.z)).abs() - 0.055); r.add(st * 0.9, RUB);
        // фонарь
        let l = q - v(0.0, 0.31, 0.93); let l = l.rotx(-0.10); let c = (l.x * l.x + l.y * l.y).sqrt(); let hs = smax(c - 0.185 - 0.03 * l.z, l.z.abs() - 0.105, 0.03); let hs = smax(hs, -((c - 0.150).max(0.06 - l.z)), 0.012); r.add(hs, LBOX); r.add(smax(c - 0.150, (l.z - 0.055).abs() - 0.02, 0.01), LENS); r.add(bx(l, v(0., -0.02, -0.15), v(0.13, 0.13, 0.09), 0.03), LBOX);
        r
    }
    fn strap(&self, q: V3) -> f32 { let m = q.mx(); if q.len() > 1.6 { return q.len() - 1.4; } let k = JAW - 0.40 * self.f.mouth; bez(m, v(0.66, 0.34, 0.12), v(0.72, -0.35, 0.05), v(0.42, -0.72 + 0.5 * k, 0.12), 0.022, 0.022).min(bez(m, v(0.42, -0.72 + 0.5 * k, 0.12), v(0.25, -0.98 + k, 0.25), v(0.0, -1.015 + k, 0.36), 0.022, 0.022)) }
    /// пояс с сумками и инструментом
    fn belt(&self, p: V3) -> D {
        let q = self.r.bend(p); let mut r = D::new(); let h = q.y - 0.070; if h.abs() > 0.30 { r.add(h.abs() - 0.20, LEA); return r; } let pr = spl(&PR, q.y); let base = lathe(q, pr, 0.45);
        r.add(smax(base - 0.0085, h.abs() - 0.024, 0.004), LEA); if q.z > 0.0 { let z = pr[1] + pr[2] + 0.008; let b = bx(q, v(0.0, 0.070, z), v(0.030, 0.029, 0.008), 0.005); r.add(b.max(-(bx(q, v(0.006, 0.070, z), v(0.016, 0.016, 0.03), 0.003))), MET); }
        let e = self.r.s.pelvis.l(p);
        // правая сумка (слева для зрителя): кожа, клапан, инструменты
        { let a = Bone { o: v(-0.188, -0.005, 0.055), ..Default::default() }.child(vs(0.0), 0.05, -0.62, -0.05); let l = a.l(e); if l.len() < 0.28 { let mut d = bx(l, vs(0.0), v(0.056, 0.082, 0.030), 0.016); d -= 0.004 * ss(0.0, 0.004, l.y - 0.015) - 0.0; r.add(d, LEA); r.add(bx(l, v(0., -0.030, 0.026), v(0.036, 0.040, 0.014), 0.010), LEA); r.add(sph(l, v(0., 0.030, 0.034), 0.007), MET);
            r.add(cone(l, v(-0.030, 0.06, 0.0), v(-0.036, 0.135, 0.004), 0.010, 0.0115), RED); r.add(cone(l, v(-0.008, 0.06, 0.004), v(-0.010, 0.128, 0.010), 0.010, 0.0115), RED); r.add(cap(l, v(0.028, 0.06, 0.0), v(0.030, 0.148, 0.002), 0.0135), YEL); } else { r.add(l.len() - 0.17, LEA); } }
        // бухта провода на левом боку
        { let a = Bone { o: v(0.197, -0.045, 0.050), ..Default::default() }.child(vs(0.0), 0.0, 0.75, 0.05); let l = a.l(e); if l.len() < 0.28 { let c = (l.x * l.x + (l.y * 0.86).powi(2)).sqrt(); let an = l.x.atan2(l.y); let s = ((c - 0.066).powi(2) + (l.z).powi(2)).sqrt(); let tw = ((an * 9.0 + (l.z).atan2(c - 0.066) * 2.0).sin()) * 0.0022; r.add((s - 0.0185 - tw) * 0.8, ORG); r.add(bx(l, v(0., 0.078, 0.0), v(0.012, 0.030, 0.026), 0.005), LEA); } else { r.add(l.len() - 0.13, ORG); } }
        r
    }
    fn hairs(&self, q: V3) -> f32 { hair(q, &Hair { k: HK::Short, bang: 0.0, ..Default::default() }, &Face { wide: self.f.w, ..Default::default() }).max(q.y - 0.50).max((q.z - 0.20) * 0.9) }
}
const JAW: f32 = 0.0;
impl Figure for E {
    fn map(&self, p: V3) -> D {
        let r1 = &self.r; let mut r = D::new(); let bt = cap(p, r1.s.pelvis.o, r1.s.chest.o + r1.s.chest.y * 0.05, 0.27); let mut d = if bt > 0.12 { bt } else { self.trunk(p).0 }; let mut m = TR;
        for i in 0..2 { let (s, q, _) = r1.leg(i, p, &Self::LG); let s = s - 0.0015 * ss(0.003, -0.003, self.band_l(q.y)); if s < d { m = L0 + i as u32; } d = smin(d, s, 0.040); }
        for i in 0..2 { let (s, q, _) = r1.sleeve(i, p, &Self::SL); let s = s - 0.0015 * ss(0.003, -0.003, Self::band_a(q.y)); if s < d { m = A0 + i as u32; } d = smin(d, s, 0.030); }
        r.add(d * 0.86, m); if near(p, r1.s.pelvis.o, 0.32, r.d) { r.join(self.belt(p)); } for i in 0..2 { if near(p, r1.s.foot[i].o, 0.27, r.d) { r.join(r1.shoe(i, p, &Self::SH)); } } r1.hands_to(p, &mut r); if !near(p, r1.s.head.o, 0.36, r.d) { return r; }
        let n = r1.s.neck.l(p); if n.len() < 0.30 { r.add(collar(n, 0.068, 0.030, 0.050, 0.020, 0.030, 0.0), COL); let t = smax(cone(n, v(0., -0.08, -0.012), v(0., 0.012, -0.010), 0.073, 0.0665), (n.y + 0.25 * n.z - 0.014).max(-0.01 - n.z), 0.004); r.add(t, TSH); }
        r.join(r1.head(p, &self.f)); let q = r1.hq(p); let k = HU * r1.b.head; let mut h = self.helm(q); h.d *= k; r.join(h); let fd = r.d / k; if fd > 0.14 { r.add((fd - 0.07) * k, RUB); } else { r.add(self.strap(q) * k, RUB); } r.add(self.hairs(q) * k, HR); r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let r1 = &self.r; let blue = rgb(0x405d86); let q = r1.hq(p); let tape = |t: f32| { let g = 0.8 + 0.3 * noise(v(t * 300.0, p.y * 80.0, 1.0)); g };
        let stripe = |sd: f32, w: f32, q: V3, cv: f32| -> Surf { let edge = ss(-0.0075, -0.0045, sd); let _ = w; let c = rgb(0xc3c6bf).lerp(rgb(0xb7bf35), edge); let g = 1.0 - 0.45 * ss(0.5, 0.7, fbm(q * 9.0, 3)); Surf::new(c * g * (0.6 + 0.4 * cv) * tape(q.x)).spec(0.8, 5.0) };
        match m {
            TR => { let (_, q, cv, dc) = self.trunk(p); if dc.m == STR { return stripe((q.y - 0.262).abs() - 0.026, 0.0, q, cv); } if dc.m == MET { return Surf::new(rgb(0x9a968c)).spec(0.8, 20.0); } if dc.m == YEL { return Surf::new(rgb(0xc9a32a) * (0.7 + 0.4 * noise(q * 60.0))).spec(0.2, 12.0); } Surf::new(cloth(blue, q, cv, dc.e, 0.9)).spec(0.04, 7.0) }
            41 | 42 => { let (_, q, cv) = r1.sleeve((m - A0) as usize, p, &Self::SL); let b = Self::band_a(q.y); if b < 0.0 { return stripe(b, 0.0, q, cv); } let e = ss(0.005, 0.001, b.abs()) + 0.8 * gv(q.y + r1.b.uarm + r1.b.farm * 0.80, 0.005); Surf::new(cloth(blue, q, cv, e.min(1.0), 1.0)).spec(0.04, 7.0) }
            43 | 44 => { let (_, q, cv) = r1.leg((m - L0) as usize, p, &Self::LG); let b = self.band_l(q.y); if b < 0.0 { return stripe(b, 0.0, q, cv); } let kn = bell(q.y, -r1.b.thigh - 0.01, 0.10) * ss(0.0, 0.05, q.z); let c = cloth(blue, q, cv, ss(0.005, 0.001, b.abs()), 1.2); Surf::new(c.lerp(rgb(0x4b4a45) * 0.8, 0.45 * kn * noise(q * 14.0) + 0.35 * ss(-0.55, -0.85, q.y))).spec(0.03, 7.0) }
            COL => { let q = r1.s.neck.l(p); Surf::new(cloth(blue * 1.08, q, 1.0, 0.0, 0.8)).spec(0.04, 7.0) } TSH => { let q = r1.s.neck.l(p); let s = 0.75 + 0.25 * ((q.y + 0.25 * q.z) * 700.0).sin(); Surf::new(rgb(0x8f8b80) * s) }
            HELM => { let g = fbm(q * 3.0 + vs(4.0), 4); let sc = ss(0.86, 0.95, ridge(v(q.x * 3.0 + q.y * 2.0, q.y * 4.0, q.z * 3.0), 3)); let dr = ss(0.50, 0.72, g) + 0.35 * ss(0.50, 0.36, q.y); Surf::new(rgb(0xd8d4c6).lerp(rgb(0x6e665a), sat(0.55 * dr + 0.5 * sc)) * (0.9 + 0.15 * noise(q * 9.0))).spec(0.35, 24.0) }
            RUB => Surf::new(rgb(0x24231f)).spec(0.1, 10.0), LBOX => Surf::new(rgb(0x2b2c2c) * (0.8 + 0.4 * noise(q * 20.0))).spec(0.4, 20.0), LENS => Surf::new(rgb(0xfff0cc) * 0.62).emis(1.0),
            LEA => { let e = r1.s.pelvis.l(p); let g = fbm(e * 30.0, 3); Surf::new(rgb(0x5a3d25) * (0.55 + 0.8 * g)).spec(0.22, 14.0) } MET => Surf::new(rgb(0x9b978d) * (0.7 + 0.5 * noise(p * 90.0))).spec(1.0, 24.0), RED => Surf::new(rgb(0xb3261c)).spec(0.4, 20.0), YEL => Surf::new(rgb(0xd0a020)).spec(0.4, 20.0),
            ORG => { let e = r1.s.pelvis.l(p); Surf::new(rgb(0xc0561c) * (0.6 + 0.6 * noise(e * 45.0))).spec(0.25, 14.0) }
            SHOE => Surf::new(rgb(0x3a2f27) * (0.7 + 0.5 * noise(p * 40.0))).spec(0.25, 14.0), SOLE => Surf::new(rgb(0x1a1816)).spec(0.05, 8.0),
            HAND => { let nz = noise(p * 70.0); Surf::new(rgb(0xb98a70) * (0.72 + 0.35 * nz)).spec(0.12, 14.0).sss(0.45) } HR => hair_surf(q, &Hair { col: rgb(0x33281f), grey: 0.35, ..Default::default() }),
            NECK => { let l = r1.s.neck.l(p); let nsk = look().skin.lerp(self.f.skin, ss(-0.005, 0.055, l.y)); let c = nsk * v(0.95, 0.88, 0.84) * (0.72 + 0.3 * fbm(l * 40.0, 2)) * (0.75 + 0.25 * ss(0.10, 0.04, l.y)); Surf::new(c.lerp(c * v(0.5, 0.52, 0.56), self.f.stub * 0.5 * ss(0.03, 0.09, l.y) * ss(0.0, 0.03, l.z))).spec(0.12, 14.0).sss(0.5) }
            _ => { let _ = n; skin1(q, &self.f, m) }
        }
    }
}
fn mk(md: Md, f: f32) -> E {
    let b = body(); let g = Gait { step: 0.35, arms: 0.34, knee: 1.0, sway: 0.022, elbow: 0.26, lean: 0.045, hunch: 0.06, ab: 0.155, bob: 1.0, limp: 0.0, twist: 0.9 }; let mut fc = look();
    let r = match md { Md::Bang(k) => { fc = fc.scream(if k % 2 == 1 { 1.0 } else { 0.8 }); bang(b, DROP, k, 0.10) } Md::Face => { let mut p = stand(); p.hp = 0.0; fc.worry = 0.35; R1::new(b, &p, DROP) } _ => { let mut p = walk(f, &g); p.hy = 0.05 * (f * 6.283).sin(); R1::new(b, &p, DROP) } };
    fc.gaze = look_at(&r.s); if md == Md::Dbl { fc = fc.twin(); } E { r, f: fc }
}
fn main() { let hc: V3 = mk(Md::Face, 0.0).r.s.head.o + v(0.0, 0.018, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("elektrik_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| Box::new(mk(Md::Dbl, f))) }]); }
