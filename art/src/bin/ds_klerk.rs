//! Конторский служащий, 35 лет: мятый серый костюм нараспашку, ослабленный тёмно-красный галстук, роговые очки, портфель.
use art::prelude::*;
#[path = "../shared/hum1.rs"] mod hum1; use hum1::*;
const GLS: u32 = 60; const SHR: u32 = 61; const TIEM: u32 = 62; const BAG: u32 = 63; const LEA: u32 = 64; const MET: u32 = 65; const PAP: u32 = 66; const HR: u32 = 71; const BTNM: u32 = 72; const JCOL: u32 = 75; const LOCK: u32 = 76;
const PS: [N; 8] = [[-0.14, 0.156, 0.112, -0.004], [-0.04, 0.163, 0.118, -0.002], [0.05, 0.150, 0.112, 0.004], [0.13, 0.150, 0.116, 0.008], [0.24, 0.158, 0.119, 0.004], [0.34, 0.163, 0.114, 0.000], [0.42, 0.152, 0.102, -0.008], [0.50, 0.130, 0.090, -0.014]];
const PJ: [N; 9] = [[-0.18, 0.206, 0.156, 0.000], [-0.08, 0.198, 0.147, 0.000], [0.02, 0.184, 0.136, 0.003], [0.11, 0.176, 0.133, 0.005], [0.20, 0.180, 0.135, 0.004], [0.28, 0.188, 0.134, 0.001], [0.35, 0.187, 0.127, -0.003], [0.42, 0.173, 0.114, -0.009], [0.50, 0.148, 0.098, -0.014]];
const DROP: f32 = 0.030;
struct K { r: R1, f: Fc, ph: f32, bag: Bone, ask: f32 }
fn body() -> Body { let mut b = Body::man().scale(1.015); b.sh = 0.170; b.limb = 0.95; b.head = 1.06; b }
fn look() -> Fc { Fc { w: 0.97, jaw: 0.90, chin: 0.95, cheek: 1.0, fat: 0.0, hollow: 0.75, brow: 0.92, nl: 1.15, nw: 1.02, hump: 0.7, lip: 0.95, mw: 0.95, eye: 1.10, open: 1.12, droop: 0.55, worry: 1.15, age: 0.38, bags: 0.75, tired: 0.95, part: 0.55, corner: -0.20, stub: 0.42, browk: 1.0, dirt: 0.0, red: 0.45, skin: rgb(0xd3ae96), iris: rgb(0x3a3524), browc: rgb(0x2e221a), ..Default::default() } }
/// полуширина распаха пиджака на высоте h (низ расходится)
fn open(h: f32, x: f32) -> f32 { let t: [[f32; 4]; 8] = [[-0.20, 0.150, 0., 0.], [-0.12, 0.094, 0., 0.], [-0.02, 0.070, 0., 0.], [0.12, 0.056, 0., 0.], [0.28, 0.054, 0., 0.], [0.40, 0.062, 0., 0.], [0.45, 0.074, 0., 0.], [0.51, 0.092, 0., 0.]]; spl(&t, h)[0] + if x > 0.0 { 0.010 * ss(0.3, -0.1, h) } else { 0.0 } }
impl K {
    fn jdeco(&self, q: V3) -> Dc {
        let mut c = Dc::default(); let (x, h) = (q.x, q.y); let ax = x.abs();
        if q.z > 0.0 {
            let w = open(h, x); let lw = 0.050 * ss(0.13, 0.30, h) * (1.0 - 0.15 * ss(0.38, 0.46, h)); let notch = seg2(ax, h, w + lw - 0.018, 0.372, w + lw + 0.012, 0.382); let sd = ax - w - lw; if h > 0.12 { c.patch(sd, 0.0055, 0); c.line(notch, 0.006, 0.007); if h > 0.375 && sd < 0.0 { c.line((h - 0.374 - 0.05 * (ax - w)).abs(), 0.0035, 0.002); } }
            c.line((ax - w - 0.004).abs(), 0.004, 0.0); // край борта
            c.patch(rect2(ax, h, 0.138, -0.028, 0.044, 0.017, 0.005), 0.005, 0); if x > 0.0 { c.patch(rect2(x, h, 0.132, 0.302, 0.034, 0.007, 0.002), 0.002, 0); c.patch(rect2(x, h, 0.118, 0.318, 0.005, 0.016, 0.002), 0.004, MET); }
            c.line(seg2(ax, h, 0.125, 0.0, 0.132, 0.26), 0.0035, 0.002); for i in 0..2 { let hh = 0.105 - 0.095 * i as f32; if x > 0.0 { c.dot(((ax - w - 0.016).powi(2) + (h - hh).powi(2)).sqrt(), 0.0075, 0.003, BTNM); } }
        } else { c.line(ax, 0.004, 0.003); if h < -0.02 { c.line(ax, 0.0065, 0.010); } c.line((ax - 0.10 - 0.05 * ss(0.2, 0.4, h)).abs().max(h - 0.36), 0.0035, 0.002); }
        c
    }
    fn jacket(&self, p: V3) -> (f32, V3, f32, Dc) {
        let q = self.r.bend(p); let mut d = lathe(q, spl(&PJ, q.y), 0.35); let sw = 0.010 * (self.ph * TAU2).sin(); let hem = -0.165 + 0.008 * (q.x.atan2(q.z) * 3.0).sin();
        // полы тянутся за ногами
        let mut leg = 9.0f32; for i in 0..2 { let t = &self.r.s.thigh[i]; leg = leg.min(cone(p, t.w(v(0., -0.02, 0.)), t.w(v(0., -0.24, 0.)), 0.10, 0.098)); } d = smin(d, leg, 0.05);
        d = smax(d, (q.y - 0.475).max(hem - q.y), 0.018); d = smin(d, self.r.yoke(p, 0.020, DROP), 0.05); let mut cv = 1.0; let mut dc = Dc::default();
        if d < 0.034 {
            let an = q.x.atan2(q.z); let ax = q.x.abs() - 0.168; let ay = q.y - 0.375; let rr = (ax * ax + ay * ay).sqrt(); let ap = creases(ay.atan2(-ax) * 5.0 + if q.x > 0.0 { 9.0 } else { 0.0 }, rr * 9.0, 11.0); let wa = bell(rr, 0.095, 0.075) * 0.8;
            // мятая ткань: косые заломы на талии и по низу
            let g = creases(q.y * 26.0 + an * 2.2 * if q.x > 0.0 { 1.0 } else { -1.0 }, an * 3.0, 12.0); let wg = 0.45 + 0.55 * bell(q.y, 0.10, 0.12); let f = creases(an * 7.0, q.y * 4.0, 13.0); let wf = ss(0.05, -0.12, q.y);
            d -= 0.0075 * wa * (ap - 0.4) + 0.0062 * wg * (g - 0.4) + 0.0060 * wf * (f - 0.4); cv = 1.0 - (1.0 - ap) * wa * 0.8 - (1.0 - g) * wg * 0.55 - (1.0 - f) * wf * 0.6; dc = self.jdeco(q); d -= dc.h; }
        if q.z > -0.02 { let sd = q.x.abs() - open(q.y, q.x) - sw * ss(0.2, -0.1, q.y) * if q.x > 0.0 { 1.0 } else { -1.0 }; let cut = (-sd).min(q.z + 0.02); d = smax(d, cut, 0.006); }
        (d, q, cv.max(0.0), dc)
    }
    /// рубашка: одна пола выбилась из брюк
    fn shirt(&self, p: V3, q: V3) -> (f32, f32) { let mut d = self.sbase(p, q); let hb = 0.040 - 0.105 * ss(0.012, 0.030, q.x) * ss(0.115, 0.095, q.x) + 0.012 * (q.x * 60.0).sin() * ss(0.0, 0.03, q.x); let g = creases(q.x * 40.0 + q.y * 9.0, q.y * 6.0, 5.0); let w = bell(q.y, 0.07, 0.09) + 0.3; d -= 0.0055 * w * (g - 0.4); if q.z > 0.0 { d -= 0.002 * ss(0.002, -0.002, q.x.abs() - 0.014); } let out = 0.006 * ss(0.03, -0.02, q.y) * ss(0.0, 0.03, q.x); d -= out; (smax(d, hb - q.y, 0.010), 1.0 - (1.0 - g) * w) }
    fn sbase(&self, p: V3, q: V3) -> f32 { smin(smax(lathe(q, spl(&PS, q.y), 0.35), q.y - 0.475, 0.05), self.r.yoke(p, 0.004, DROP), 0.05) }
    fn tie2(&self, q: V3) -> f32 { let t = sat((0.455 - q.y) / 0.40); let sw = 0.030 * (self.ph * TAU2 + 0.6).sin(); let xc = 0.009 + 0.012 * t + sw * t * t; let hw = mix(0.0150, 0.0400, t); let ax = (q.x - xc).abs(); (ax - hw).max(0.052 + ax * 0.9 - q.y).max(q.y - 0.444) * 0.9 }
    /// ослабленный узел и петля, уходящая под воротник
    fn knot(&self, q: V3) -> (f32, f32) { let y = q.y - 0.455; let x = q.x - 0.009; let k = (x.abs() - 0.0135 - 0.22 * (y + 0.018)).max(y.abs() - 0.019) * 0.9; let l = seg2(x.abs(), q.y, 0.010, 0.468, 0.050, 0.520) - 0.0065; (k, l) }
    const SL: Sl = Sl { r: [0.066, 0.056, 0.046], len: 0.90, k: 1.15, sd: 8.0 }; const LG: Lg = Lg { r: [0.092, 0.069, 0.062], cut: 0.004, k: 1.15, sd: 9.0 }; const SH: Sh = Sh { w: 0.98, l: 1.06, toe: 0.2, sole: 0.012, heel: 0.012, shaft: 0.0 };
    fn hips(&self, p: V3) -> f32 { let e = self.r.s.pelvis.l(p); let d = ell(e, v(0., -0.035, -0.004), v(0.163, 0.130, 0.118)); let (x, y) = (e.x.abs(), e.y + 0.13); smax(d - 0.006 * bell(e.y, -0.09, 0.10) * (creases(y.atan2(x + 0.02) * 6.0, (x * x + y * y).sqrt() * 8.0, 7.0) - 0.4), e.y - 0.055, 0.01) }
    fn glasses(&self, q: V3) -> f32 {
        let q = v(q.x, q.y + 0.015, q.z).rotz(self.ask); let m = q.mx(); let w = self.f.w; let cx = 0.290 * w; let zf = 0.765 - 0.42 * (m.x - 0.05).max(0.0).powi(2); let sd = rect2(m.x, q.y, cx, -0.012, 0.170, 0.128, 0.075); let dz = q.z - zf; let mut d = (sd * sd + dz * dz).sqrt() - 0.021 - 0.010 * ss(-0.02, 0.09, q.y);
        d = d.min(bez(m, v(0.0, 0.055, 0.785), v(0.07, 0.060, 0.780), v(0.128, 0.010, 0.760), 0.021, 0.021)); d = d.min(cone(m, v(cx + 0.175, 0.055, 0.665), v(0.675 * w, 0.060, 0.05), 0.024, 0.020)); d.min(cone(m, v(0.675 * w, 0.060, 0.05), v(0.670 * w, -0.05, -0.20), 0.020, 0.016)) * 0.85
    }
    /// внутри стекла: 0..1
    fn lens(&self, q: V3) -> f32 { let q = v(q.x, q.y + 0.015, q.z).rotz(self.ask); ss(0.0, -0.02, rect2(q.x.abs(), q.y, 0.290 * self.f.w, -0.012, 0.170, 0.128, 0.075)) * ss(0.35, 0.45, q.z) }
    fn hairs(&self, q: V3) -> f32 { let w = self.f.w; let mut d = hair_part(q, w, 0.045, 0.75, 0.26); if d > 0.32 { return d - 0.16; } if q.y > 0.15 && q.z > 0.1 || q.y > 0.8 {
            let l = [(v(-0.16, 0.98, 0.50), v(0.02, 0.86, 0.84), v(0.20, 0.47, 0.77), 0.050), (v(-0.20, 0.96, 0.52), v(-0.10, 0.84, 0.82), v(0.05, 0.40, 0.80), 0.040), (v(-0.05, 0.99, 0.48), v(0.14, 0.88, 0.80), v(0.31, 0.50, 0.68), 0.055), (v(0.08, 0.98, 0.42), v(0.28, 0.86, 0.68), v(0.44, 0.42, 0.55), 0.050), (v(-0.24, 0.95, 0.46), v(-0.36, 0.82, 0.64), v(-0.42, 0.50, 0.55), 0.042)];
            for (a, b, c, r) in l { d = smin(d, bez(v(q.x, q.y, q.z) + v(0.012 * (q.y * 22.0).sin(), 0.0, 0.0), a, b, c, r, 0.004) * 0.9, 0.075); }
            d = smin(d, bez(q, v(0.10, 1.00, -0.25), v(0.16, 1.16, -0.32), v(0.30, 1.19, -0.40), 0.045, 0.006), 0.03); d = smin(d, bez(q, v(-0.15, 1.00, -0.35), v(-0.20, 1.12, -0.45), v(-0.33, 1.13, -0.50), 0.040, 0.006), 0.03); } d }
    /// портфель: начало координат — ручка в кулаке, y вверх, длинная сторона вдоль z
    fn case(&self, p: V3) -> D {
        let l = self.bag.l(p); let mut r = D::new(); let bd = (l - v(0., -0.18, 0.)).len() - 0.27; if bd > 0.05 { r.add(bd, BAG); return r; } let c = v(0.0, -0.190, 0.0); let fat = 0.046 + 0.010 * ss(-0.08, -0.30, l.y);
        let mut d = bx(l, c, v(fat, 0.140, 0.185), 0.022); let sx = l.x.abs(); let g = noise(l * 14.0); d -= 0.003 * g; 
        // клапан до середины, ремни, прострочка
        let fl = (-0.215 - l.y) - 0.012 * (1.0 - (l.z / 0.185).powi(2)); if l.x > 0.0 || l.y > -0.06 { d -= 0.0045 * ss(0.003, -0.003, fl); } d -= 0.0040 * ss(0.002, -0.002, ((l.z.abs() - 0.105).abs() - 0.0125).max(-0.30 - l.y)); d += 0.0025 * gv(sx.max(0.0) * 0.0 + (l.y + 0.318).abs().min((l.z.abs() - 0.172).abs()), 0.004); r.add(d * 0.9, BAG);
        for s in [-1.0f32, 1.0] { let b = l - v(fat + 0.008, -0.232, s * 0.105); r.add(bx(b, vs(0.0), v(0.004, 0.015, 0.018), 0.003).max(-bx(b, vs(0.0), v(0.02, 0.008, 0.010), 0.002)), LOCK); } r.add(bx(l, v(fat + 0.006, -0.222, 0.0), v(0.006, 0.016, 0.020), 0.003), LOCK);
        // ручка
        let h = v(l.x, l.y, l.z.abs()); r.add(cone(h, v(0., 0.0, 0.0), v(0., -0.004, 0.042), 0.0105, 0.0100).min(cone(h, v(0., -0.004, 0.042), v(0., -0.050, 0.062), 0.0100, 0.0085)), LEA); r.add(torus(v(l.x, h.z - 0.062, l.y + 0.052), vs(0.0), 0.010, 0.003), LOCK);
        // торчащие бумаги
        r.add(bx((l - v(0.012, -0.055, 0.085)).rotx(0.20), vs(0.0), v(0.0025, 0.040, 0.060), 0.001), PAP); r.add(bx((l - v(-0.010, -0.050, -0.070)).rotx(-0.12), vs(0.0), v(0.0025, 0.030, 0.050), 0.001), PAP); r
    }
}
const TAU2: f32 = 6.2831855;
impl Figure for K {
    fn map(&self, p: V3) -> D {
        let r1 = &self.r; let mut r = D::new(); let bt = cap(p, r1.s.pelvis.o - v(0., 0.03, 0.), r1.s.chest.o + r1.s.chest.y * 0.05, 0.28); let mut d; let mut m = TR;
        if bt > 0.12 { d = bt; } else { d = self.jacket(p).0; } for i in 0..2 { let (s, _, _) = r1.sleeve(i, p, &Self::SL); if s < d { m = A0 + i as u32; } d = smin(d, s, 0.028); } r.add(d * 0.86, m);
        if bt < r.d { let q = r1.bend(p); let (s, _) = self.shirt(p, q); r.add(s * 0.9, SHR); if q.z > 0.0 && q.x.abs() < 0.14 { let base = self.sbase(p, q); let t = self.tie2(q); r.add(smax(t, (base - 0.0085).abs() - 0.0040, 0.003) * 0.8, TIEM); let (k, l) = self.knot(q); r.add(smax(k, (base - 0.010).abs() - 0.010, 0.008) * 0.8, TIEM); r.add(smax(l, (base - 0.004).abs() - 0.004, 0.003) * 0.8, TIEM); }
            let e = r1.s.pelvis.l(p); let b = lathe(e, [0.158, 0.118, 0.001], 0.35); r.add(smax(b - 0.003, (e.y - 0.030).abs() - 0.015, 0.003), LEA); if e.z > 0.0 { r.add(bx(e, v(-0.012, 0.030, 0.124), v(0.019, 0.018, 0.005), 0.003).max(-bx(e, v(-0.009, 0.030, 0.124), v(0.010, 0.010, 0.03), 0.002)), MET); } }
        let mut d = if near(p, r1.s.pelvis.o, 0.24, r.d) { self.hips(p) } else { 9.0 }; let mut m = L0; for i in 0..2 { let (s, _, _) = r1.leg(i, p, &Self::LG); if s < d { m = L0 + i as u32; } d = smin(d, s, 0.040); } r.add(d * 0.86, m);
        for i in 0..2 { if near(p, r1.s.foot[i].o, 0.21, r.d) { r.join(r1.shoe(i, p, &Self::SH)); } if near(p, r1.s.hand[i].o, 0.10, r.d) { let f = r1.s.farm[i].l(p); let w = -r1.b.farm; r.add(smax((cone(f, v(0., w * 0.8, 0.), v(0., w, 0.), 0.040, 0.036)).max(w * 0.965 - f.y), w * 0.8 - 0.02 + f.y - 0.02, 0.002), SHR); } }
        r1.hands_to(p, &mut r); r.join(self.case(p)); if !near(p, r1.s.head.o, 0.38, r.d) { return r; }
        let n = r1.s.neck.l(p); if n.len() < 0.30 { r.add(collar_f(n, 0.065, 0.040, 0.050, 0.030, 0.019, 0.004, 0.1), COL); r.add(collar_f(n, 0.074, 0.024, 0.054, 0.0, 0.085, 0.0, 0.35), JCOL); }
        r.join(r1.head(p, &self.f)); let q = r1.hq(p); let k = HU * r1.b.head; let fd = r.d / k; if fd > 0.25 { r.add((fd - 0.15) * k, GLS); } else { r.add(self.glasses(q) * k, GLS); } r.add(self.hairs(q) * k * 0.9, HR); r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let r1 = &self.r; let q = r1.hq(p); let suit = |a: V3| rgb(0x6e7178) * (0.95 + 0.10 * noise(v(a.x * 31.0 + a.y * 17.0, a.y * 23.0 - a.x * 11.0, a.z * 37.0))); let shr = |a: V3, cv: f32| Surf::new(cloth(rgb(0xcac7bb), a, cv, 0.0, 0.35)).spec(0.03, 8.0); let met = Surf::new(rgb(0xb0a68c)).spec(1.0, 22.0);
        match m {
            TR => { let (_, q, cv, dc) = self.jacket(p); if dc.m == BTNM { return Surf::new(rgb(0x1f1d1c)).spec(0.5, 20.0); } if dc.m == MET { return met; } Surf::new(cloth(suit(q), q, cv, dc.e * 0.9, 0.55)).spec(0.04, 7.0) }
            41 | 42 => { let i = (m - A0) as usize; let (_, q, cv) = r1.sleeve(i, p, &Self::SL); let mut e = 0.0f32; if q.z < -0.01 { for k in 0..3 { e = e.max(ss(0.008, 0.005, ((q.x * SG[i] - 0.022).powi(2) + (q.y + r1.b.uarm + r1.b.farm * 0.84 - 0.017 * k as f32).powi(2)).sqrt())); } } Surf::new(cloth(suit(q), q, cv, e, 0.55)).spec(0.04, 7.0) }
            43 | 44 => { let (_, q, cv) = r1.leg((m - L0) as usize, p, &Self::LG); let cr = gv(q.x, 0.005) * ss(0.0, 0.03, q.z); Surf::new((cloth(suit(q) * 0.86, q, cv, 0.0, 0.8) * (1.0 + 0.30 * cr)).lerp(rgb(0x3b372f), 0.40 * ss(-0.66, -0.88, q.y) * fbm(q * 14.0, 2))).spec(0.03, 7.0) }
            JCOL => Surf::new(cloth(suit(p) * 1.05, r1.s.neck.l(p), 1.0, 0.0, 0.4)).spec(0.04, 7.0), COL => shr(r1.s.neck.l(p), 1.0),
            SHR => { let q = r1.bend(p); let (_, cv) = self.shirt(p, q); let mut s = shr(q, cv); if q.z > 0.0 { let e = ss(0.004, 0.0015, (q.x.abs() - 0.014).abs()) * 0.4; s.alb = s.alb * (1.0 - e); let hh = ((q.y - 0.02) / 0.085).fract() - 0.5; if q.x.abs() < 0.006 && hh.abs() < 0.07 { s.alb = rgb(0x8a877c); } } s }
            TIEM => { let q = r1.bend(p); let st = ss(0.35, 0.5, (((q.y - q.x * 0.9) * 26.0).fract() - 0.5).abs() * 2.0); Surf::new(rgb(0x741c21).lerp(rgb(0x3d1216), 0.65 * st) * (0.8 + 0.3 * fbm(q * 9.0, 2))).spec(0.18, 12.0) }
            GLS => Surf::new(rgb(0x1f1613) * (0.8 + 0.6 * noise(q * 14.0))).spec(0.9, 26.0), BTNM => Surf::new(rgb(0x222222)), LOCK | MET => met,
            BAG => { let l = self.bag.l(p); let g = fbm(l * 22.0, 4); let ed = ss(0.030, 0.0, (l.y + 0.33).abs().min(0.185 - l.z.abs())); let fl = (-0.215 - l.y) - 0.012 * (1.0 - (l.z / 0.185).powi(2)); let e = gv(fl, 0.006) * if l.x > 0.0 { 1.0 } else { 0.0 } + gv((l.z.abs() - 0.105).abs() - 0.0125, 0.004) * 0.7; Surf::new(rgb(0x5e3a22).lerp(rgb(0x8a6240), 0.5 * ed * g) * (0.50 + 0.85 * g) * (1.0 - 0.6 * e.min(1.0))).spec(0.35, 14.0) }
            LEA => Surf::new(rgb(0x2a1b12)).spec(0.35, 16.0), PAP => Surf::new(rgb(0xcfcabb) * (0.8 + 0.2 * noise(p * 60.0))), SHOE => Surf::new(rgb(0x2a1c15)).spec(0.6, 22.0), SOLE => Surf::new(rgb(0x141110)).spec(0.05, 8.0), HR => hair_part_col(q, rgb(0x3a2a1f), 0.12),
            HAND => Surf::new(rgb(0xcda58c) * (0.76 + 0.33 * noise(p * 70.0))).spec(0.12, 14.0).sss(0.45),
            NECK => { let l = r1.s.neck.l(p); let nsk = look().skin.lerp(self.f.skin, ss(-0.005, 0.055, l.y)); let c = nsk * v(0.97, 0.90, 0.86) * (0.74 + 0.28 * fbm(l * 40.0, 2)) * (0.75 + 0.25 * ss(0.10, 0.04, l.y)); Surf::new(c.lerp(c * v(0.5, 0.52, 0.56), self.f.stub * 0.6 * ss(0.03, 0.09, l.y) * ss(0.0, 0.03, l.z))).spec(0.12, 14.0).sss(0.5) }
            _ => { let _ = n; let mut s = skin1(q, &self.f, m); let l = self.lens(q); if l > 0.0 { let u = q.x.abs() * if q.x < 0.0 { -1.0 } else { 1.0 }; let g = gv(u - q.y * 0.8 - if q.x < 0.0 { -0.36 } else { 0.22 }, 0.055); let gg = 0.02 + 0.22 * g; s.alb = s.alb.lerp(rgb(0xb9c8cc), l * gg * if self.f.dbl { 0.04 } else { 1.0 }); } s }
        }
    }
}
fn mk(md: Md, f: f32) -> K {
    let b = body(); let g = Gait { step: 0.385, arms: 0.36, knee: 1.05, sway: 0.016, elbow: 0.30, lean: 0.075, hunch: 0.13, ab: 0.10, bob: 1.0, limp: 0.0, twist: 1.15 }; let mut fc = look(); let mut ph = f; let mut ask = 0.045;
    let mut r = match md { Md::Bang(k) => { ph = 0.0; ask = 0.10; fc = fc.scream(if k % 2 == 1 { 1.0 } else { 0.8 }); bang(b, DROP, k, 0.12) } Md::Face => { fc.worry = 0.6; fc.part = 0.2; ph = 0.0; ask = 0.02; R1::new(b, &stand(), DROP) }
        _ => { let mut p = walk(f, &g); let s = (f * TAU2).cos(); p.neck = 0.10; p.hp -= 0.06; p.hy = 0.06 * (f * TAU2).sin(); p.arm[1] = Arm { fl: 0.02 + 0.20 * s, ab: 0.24, tw: 0.0, el: 0.12 + 0.05 * s, wr: 0.0 }; R1::new(b, &p, DROP) } };
    // портфель висит в левой руке и отстаёт от неё, как маятник
    let bag = match md { Md::Bang(_) => Bone { o: v(0.36, 0.335, 0.10), ..Default::default() }.child(vs(0.0), 0.0, -0.95, 0.05), _ => { r.curl[1] = 1.0; let a = ph * TAU2; let sw = if md == Md::Face { 0.0 } else { 1.0 }; let h = r.s.hand[1]; let z = v(0.30, 0.0, 1.0).norm(); let x = h.y.cross(z).norm(); r.s.hand[1] = Bone { o: h.o, x, y: h.y, z: x.cross(h.y) }; let o = r.s.hand[1].w(v(-0.024, -0.076, 0.0)); Bone { o, ..Default::default() }.child(vs(0.0), -0.24 * (a - 0.7).cos() * sw, 0.42 + 0.10 * (a - 0.5).sin() * sw, 0.07 + 0.05 * (a + 0.4).sin() * sw) } };
    fc.gaze = look_at(&r.s); if md == Md::Dbl { fc = fc.twin(); } K { r, f: fc, ph, bag, ask }
}
fn main() { let hc: V3 = mk(Md::Face, 0.0).r.s.head.o + v(0.0, 0.004, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("klerk_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| Box::new(mk(Md::Dbl, f))) }]); }
