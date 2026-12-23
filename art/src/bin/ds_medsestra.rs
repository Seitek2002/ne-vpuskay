//! Медсестра, 30 лет: бледно-мятный халат до колен, белая шапочка, пучок, бейдж, фонендоскоп; прижимает ворот рукой.
use art::prelude::*;
#[path = "../shared/hum1.rs"] mod hum1; use hum1::*;
const CAPM: u32 = 60; const STE: u32 = 61; const MET: u32 = 62; const LEGM: u32 = 63; const FORE: u32 = 64; const UND: u32 = 65; const HR: u32 = 71; const BTNM: u32 = 72; const BADGE: u32 = 73; const PEN: u32 = 74; const PEN2: u32 = 75; const CUFF: u32 = 76; const STRIPE: u32 = 77;
const PC: [N; 12] = [[-0.48, 0.222, 0.196, 0.004], [-0.32, 0.204, 0.176, 0.000], [-0.18, 0.190, 0.154, -0.003], [-0.07, 0.182, 0.141, -0.006], [0.03, 0.163, 0.126, -0.002], [0.115, 0.135, 0.110, 0.004], [0.19, 0.144, 0.120, 0.009], [0.265, 0.158, 0.137, 0.016], [0.32, 0.160, 0.130, 0.010], [0.37, 0.153, 0.110, -0.002], [0.42, 0.138, 0.094, -0.010], [0.48, 0.110, 0.080, -0.014]];
const DROP: f32 = 0.020; const HEM: f32 = -0.455; const TAU2: f32 = 6.2831855;
struct M { r: R1, f: Fc, ph: f32 }
fn body() -> Body { let mut b = Body::woman().scale(1.0); b.sh = 0.150; b.head = 1.09; b }
fn look() -> Fc { Fc { w: 0.935, jaw: 0.87, chin: 0.90, cheek: 0.96, fat: 0.45, hollow: 0.12, brow: 0.62, nl: 0.62, nw: 0.76, hump: 0.0, lip: 0.98, mw: 0.82, eye: 1.24, open: 1.08, droop: 0.45, worry: 1.25, age: 0.05, bags: 0.45, tired: 1.10, fem: 1.0, part: 0.55, corner: -0.12, stub: 0.0, browk: 0.80, dirt: 0.0, red: 0.32, skin: rgb(0xe2c1ac), lipc: rgb(0xb27468), iris: rgb(0x3e473a), browc: rgb(0x36241a), ..Default::default() } }
impl M {
    fn deco(&self, q: V3) -> Dc {
        let mut c = Dc::default(); let (x, h) = (q.x, q.y); let ax = x.abs();
        // пояс
        if (h - 0.115).abs() < 0.04 { c.patch((h - 0.115).abs() - 0.0175, 0.0045, 0); }
        if q.z > 0.0 {
            let vy = sat((h - 0.275) / 0.17); let vw = 0.046 * vy; if h > 0.27 { let sd = ax - vw; c.patch(sd, -0.010, UND); if sd > 0.0 { let lw = 0.044 * (0.25 + 0.75 * vy).min(1.0) * ss(0.27, 0.30, h) * (1.0 - 0.3 * ss(0.38, 0.44, h)); c.patch(sd - lw, 0.004, 0); c.line(seg2(ax, h, vw + lw - 0.016, 0.372, vw + lw + 0.006, 0.380), 0.005, 0.005); } }
            else { c.line((x - 0.020 - 0.012 * ss(-0.1, -0.45, h)).abs(), 0.0050, 0.0045); for i in 0..6 { let hh = 0.225 - 0.110 * i as f32; c.dot(((x - 0.004).powi(2) + (h - hh).powi(2)).sqrt(), 0.0085, 0.004, BTNM); } }
            // накладные карманы, нагрудный карман с ручками
            c.patch(rect2(ax, h, 0.102, -0.090, 0.049, 0.062, 0.010), 0.0045, 0); c.line((h + 0.046).abs().max((ax - 0.102).abs() - 0.048), 0.0035, 0.0);
            if x > 0.0 { c.patch(rect2(x, h, 0.096, 0.262, 0.030, 0.032, 0.006), 0.0035, 0); c.patch(rect2(x, h, 0.088, 0.302, 0.0042, 0.018, 0.002), 0.005, PEN); c.patch(rect2(x, h, 0.101, 0.300, 0.0042, 0.015, 0.002), 0.005, PEN2); }
            c.line(seg2(ax, h, 0.085, 0.14, 0.092, 0.235), 0.0035, 0.002);
        } else { c.line(ax.max(0.0) + if h > 0.13 || h < 0.095 { 0.0 } else { 1.0 }, 0.004, 0.003); if h < -0.15 { c.line(ax, 0.007, 0.010); } c.patch(rect2(ax, h, 0.0, 0.115, 0.082, 0.021, 0.006), 0.005, 0); c.dot(((ax - 0.066).powi(2) + (h - 0.115).powi(2)).sqrt(), 0.0085, 0.004, BTNM); c.line((h - 0.375 + 0.05 * ax).abs(), 0.0035, 0.002); c.line((ax - 0.075 - 0.03 * ss(0.15, 0.35, h)).abs().max(h - 0.36).max(0.0 - h), 0.0035, 0.002); }
        c
    }
    fn base(&self, p: V3, q: V3) -> f32 { let d = lathe(q, spl(&PC, q.y), 0.25); smin(smax(d, q.y - 0.435, 0.05), self.r.yoke(p, 0.014, DROP), 0.045) }
    fn coat(&self, p: V3) -> (f32, V3, f32, Dc) {
        let q = self.r.bend(p); let mut d = lathe(q, spl(&PC, q.y), 0.25); let an = q.x.atan2(q.z); let mut cv = 1.0; let mut dc = Dc::default();
        // подол тянется за коленями
        if q.y < 0.0 { let mut leg = 9.0f32; for i in 0..2 { let t = &self.r.s.thigh[i]; let k = &self.r.s.shin[i]; let kn = k.o; leg = leg.min(smin(cone(p, t.w(v(0., -0.10, 0.)), kn, 0.105, 0.108), cone(p, kn, k.w(v(0., -0.16, 0.)), 0.108, 0.112), 0.05)); } d = smin(d, leg, 0.10); }
        d = smax(d, (q.y - 0.435).max(HEM - q.y + 0.008 * (an * 3.0 + 1.0).sin()), 0.014); d = smin(d, self.r.yoke(p, 0.014, DROP), 0.045);
        if d < 0.034 {
            let dn = ss(0.06, -0.40, q.y); let sw = 0.35 * (self.ph * TAU2).sin() * dn; let f = creases((an + sw) * 4.6, q.y * 2.0, 21.0); let f2 = creases(an * 9.0, q.y * 5.0, 22.0); let wst = bell(q.y, 0.075, 0.075) + bell(q.y, 0.165, 0.065);
            let ax = q.x.abs() - 0.142; let ay = q.y - 0.335; let rr = (ax * ax + ay * ay).sqrt(); let ap = creases(ay.atan2(-ax) * 5.0 + if q.x > 0.0 { 9.0 } else { 0.0 }, rr * 9.0, 23.0); let wa = bell(rr, 0.080, 0.065) * 0.7;
            d -= (0.004 + 0.016 * dn) * dn.sqrt() * (f - 0.45) + 0.0050 * wst * (f2 - 0.4) + 0.0060 * wa * (ap - 0.4) + 0.0022 * (rings(q, 24.0, 13.0) - 0.4); cv = 1.0 - (1.0 - f) * dn * 0.75 - (1.0 - f2) * wst * 0.7 - (1.0 - ap) * wa * 0.7; dc = self.deco(q); d -= dc.h; }
        (d, q, cv.max(0.0), dc)
    }
    const SL: Sl = Sl { r: [0.058, 0.050, 0.046], len: 0.50, k: 0.95, sd: 25.0 }; const SH: Sh = Sh { w: 0.92, l: 0.94, toe: 0.4, sole: 0.016, heel: 0.012, shaft: 0.0 };
    fn hairs(&self, q: V3) -> f32 {
        let b = q.len() - 1.75; if b > 0.4 { return b; } let w = self.f.w; let shell = ell(q, v(0., 0.29, -0.14), v(0.715 * w, 0.775, 0.865)); let shell = smin(shell, ell(q, v(0., 0.33, 0.06), v(0.640 * w, 0.625, 0.745)), 0.12); let s = self.strand(q);
        let mut d = 9.0f32; if shell < 0.30 { d = shell + (s - 0.5) * 0.050 * ss(-0.02, 0.22, ell(q, v(0., -0.50, 0.92), v(0.585 * w, 1.02, 0.74))).max(0.35); d += 0.035 * gv(q.x + 0.16, 0.035) * ss(0.5, 0.7, q.y) * ss(0.0, 0.3, q.z); let low = -0.32 + 0.30 * ss(-0.45, 0.00, q.z) + 0.06 * ss(0.15, 0.35, q.z); d = smax(d, low - q.y, 0.12); let face = ell(q, v(0., -0.50, 0.92), v(0.585 * w, 1.02, 0.74)); d = smax(d, -face, 0.06); } else { d = shell - 0.08; }
        // пучок
        let c = q - v(0.0, 0.40, -1.12); let bl = c.len() - 0.42; if bl > 0.2 { d = d.min(bl); } else { let a = c.y.atan2(c.x); let r = (c.x * c.x + c.y * c.y).sqrt(); let sp = noise(v((a + r * 5.0) * 4.0, r * 6.0, 3.0)); d = smin(d, ell(c, vs(0.0), v(0.34, 0.33, 0.25)) + (sp - 0.5) * 0.09 + 0.05 * gv(r - 0.17, 0.05), 0.05); }
        // выбившиеся пряди
        if d > 0.40 { return d - 0.24; } if q.z > -0.2 { let m = q; for (a, b, c, r) in [(v(-0.50 * w, 0.50, 0.50), v(-0.74 * w, 0.16, 0.50), v(-0.60 * w, -0.40, 0.47), 0.024), (v(0.54 * w, 0.42, 0.46), v(0.72 * w, 0.10, 0.48), v(0.64 * w, -0.22, 0.40), 0.022), (v(-0.12, 0.60, 0.72), v(-0.26, 0.44, 0.84), v(-0.40 * w, 0.20, 0.67), 0.018), (v(0.64 * w, 0.25, 0.10), v(0.76 * w, -0.05, 0.16), v(0.68 * w, -0.48, 0.12), 0.020)] { d = smin(d, bez(m + v(0.015 * (q.y * 14.0).sin(), 0.0, 0.0), a, b, c, r, 0.004) * 0.9, 0.05); } }
        d
    }
    fn strand(&self, q: V3) -> f32 { let bk = ss(-0.35, -0.75, q.z); let a = q.x.atan2(q.y + 0.25); let wv = noise(v(q.x * 2.0, q.y * 2.0, q.z * 2.0)); let s1 = 0.6 * noise(v(a * 13.0 + wv, q.z * 1.6, 3.0)) + 0.4 * noise(v(a * 34.0 + wv * 2.0, q.z * 3.0, 5.0)); let t = q.x.atan2((q.y - 0.40).abs() + 0.15); let s2 = 0.6 * noise(v(t * 9.0, q.y * 1.5, 13.0)) + 0.4 * noise(v(t * 24.0, q.y * 3.0, 15.0)); mix(s1, s2, bk) }
    /// накрахмаленная шапочка: изогнутая полоса надо лбом с отворотом
    fn cap(&self, q0: V3) -> D {
        let mut r = D::new(); let q = (q0 - v(0.0, 0.93, 0.02)).rotx(-0.36).rotz(0.04); let bd = q.len() - 0.98; if bd > 0.2 { r.add(bd, CAPM); return r; }
        let l = { let (a, b) = (q.x / 0.530, q.z / 0.575); (a * a + b * b).sqrt() }; let an = q.x.abs().atan2(q.z); let e = (l - 1.0) * 0.53 - 0.16 * q.y; let top = 0.40 - 0.24 * ss(0.25, 1.9, an); let side = (an - 1.95) * 0.6;
        let d = smax(smax(e.abs() - 0.018, (q.y - top).max(-0.16 - q.y), 0.012), side, 0.02); r.add(d * 0.8, CAPM);
        let cuff = smax(smax((e - 0.030).abs() - 0.016, (q.y - 0.000).abs() - 0.150, 0.012), side + 0.03, 0.02); r.add(cuff * 0.8, if (q.y - 0.070).abs() < 0.036 { STRIPE } else { CAPM });
        // верх шапочки мягкой складкой уходит назад
        let t = ell(q, v(0., 0.02, -0.06), v(0.52, 0.15, 0.56)); r.add(smax(t, q.y - top + 0.04, 0.05) * 0.8, CAPM); r
    }
    /// фонендоскоп: трубка на шее, концы на груди
    fn steth(&self, p: V3, q: V3) -> D {
        let mut r = D::new(); if q.y < 0.05 || q.y > 0.62 { return r; } if q.z > -0.03 && q.x.abs() < 0.16 && q.y < 0.46 { let b = self.base(p, q); let s = 0.004 * (self.ph * TAU2).sin() * ss(0.35, 0.2, q.y); let x = q.x + s; let a = seg2(x, q.y, -0.070, 0.440, -0.060, 0.330).min(seg2(x, q.y, -0.060, 0.330, -0.052, 0.215)).min(seg2(x, q.y, -0.052, 0.215, -0.050, 0.180)); let c = seg2(x, q.y, 0.070, 0.440, 0.064, 0.345).min(seg2(x, q.y, 0.064, 0.345, 0.030, 0.255));
            let z = b - 0.013; r.add(((a.min(c)).powi(2) + z * z).sqrt() * 0.85 - 0.0068, STE); let e = seg2(x, q.y, 0.030, 0.255, 0.014, 0.205).min(seg2(x, q.y, 0.030, 0.255, 0.048, 0.205)); r.add((e * e + z * z).sqrt() * 0.85 - 0.0042, MET); let dd = ((x + 0.050).powi(2) + (q.y - 0.160).powi(2)).sqrt(); r.add(smax(dd - 0.0215, (b - 0.014).abs() - 0.006, 0.003) * 0.85, MET); r.add(smax(dd - 0.015, (b - 0.018).abs() - 0.005, 0.002) * 0.85, STE); }
        let n = self.r.s.neck.l(p); let l = v(n.x, n.y + 0.55 * n.z + 0.012, n.z + 0.006); let (a, b) = (l.x / 0.083, l.z / 0.075); let e = ((a * a + b * b).sqrt() - 1.0) * 0.075; if n.z < 0.045 { r.add(((e * e + l.y * l.y).sqrt() - 0.0070) * 0.8, STE); } r
    }
    /// бейдж на груди
    fn badge(&self, p: V3, q: V3) -> D { let mut r = D::new(); if q.z < 0.0 || (q - v(-0.10, 0.26, 0.10)).len() > 0.14 { r.add(((q - v(-0.10, 0.26, 0.10)).len() - 0.10).max(0.02), BADGE); return r; } let b = self.base(p, q); let sw = 0.05 * (self.ph * TAU2 * 2.0).sin(); let c = v(q.x + 0.103, q.y - 0.262, 0.0).rotz(sw); let s = rect2(c.x, c.y, 0.0, 0.0, 0.026, 0.034, 0.004); r.add(smax(s, (b - 0.012).abs() - 0.0025, 0.002) * 0.85, BADGE); r.add(smax(rect2(c.x, c.y, 0.0, 0.042, 0.006, 0.010, 0.002), (b - 0.012).abs() - 0.004, 0.002) * 0.85, MET); r }
}
impl Figure for M {
    fn map(&self, p: V3) -> D {
        let r1 = &self.r; let mut r = D::new(); let bt = cap(p, r1.s.pelvis.o - v(0., 0.32, 0.), r1.s.chest.o + r1.s.chest.y * 0.05, 0.29); let mut d = if bt > 0.12 { bt } else { self.coat(p).0 }; let mut m = TR;
        for i in 0..2 { let (s, _, _) = r1.sleeve(i, p, &Self::SL); if s < d { m = A0 + i as u32; } d = smin(d, s, 0.026); } r.add(d * 0.84, m);
        if near(p, r1.s.chest.o, 0.34, r.d) { let q = r1.bend(p); r.join(self.steth(p, q)); r.join(self.badge(p, q)); }
        for i in 0..2 { if near(p, r1.s.farm[i].o, 0.30, r.d) { let f = r1.s.farm[i].l(p); let l = r1.b.farm; r.add(cone3(f, v(0., 0., 0.), v(0., -l, 0.), 0.034, 0.031, 0.0215), FORE); let cu = cone(f, v(0., -l * 0.36, 0.), v(0., -l * 0.56, 0.), 0.053, 0.0515) - 0.0015 * rings(f, 27.0, 30.0); r.add(smax(cu, (f.y + l * 0.46).abs() - l * 0.095, 0.006) * 0.9, CUFF); }
            if near(p, r1.s.shin[i].o, 0.42, r.d) { let k = r1.s.shin[i].l(p); let a = r1.s.thigh[i].l(p); let mut s = cone(a, v(0., -0.25, 0.), v(0., -r1.b.thigh, 0.), 0.062, 0.046); s = smin(s, cone3(k, v(0., 0., 0.), v(0., -r1.b.shin, 0.), 0.046, 0.0455, 0.027), 0.03); s = smin(s, ell(k, v(0., -0.115, -0.014), v(0.045, 0.11, 0.042)), 0.03); s = smin(s, sph(k, v(0., 0.0, 0.012), 0.040), 0.02); r.add(s, LEGM); }
            if near(p, r1.s.foot[i].o, 0.20, r.d) { r.join(r1.shoe(i, p, &Self::SH)); } }
        r1.hands_to(p, &mut r); if !near(p, r1.s.head.o, 0.36, r.d) { return r; }
        let n = r1.s.neck.l(p); if n.len() < 0.28 { r.add(collar_f(n, 0.066, 0.020, 0.050, 0.014, 0.056, 0.0, 0.5), COL); }
        r.join(r1.head(p, &self.f)); let q = r1.hq(p); let k = HU * r1.b.head; r.add(self.hairs(q) * k * 0.92, HR); let mut c = self.cap(q); c.d *= k; r.join(c); r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let r1 = &self.r; let q = r1.hq(p); let mint = rgb(0xa3cdb9); let met = Surf::new(rgb(0xb4b6b4) * (0.8 + 0.4 * noise(p * 90.0))).spec(1.0, 24.0); let sk = |a: V3, c: V3| Surf::new(c * (0.78 + 0.30 * noise(a * 70.0))).spec(0.12, 14.0).sss(0.45);
        match m {
            TR => { let (_, q, cv, dc) = self.coat(p); match dc.m { BTNM => Surf::new(rgb(0xd6d2c0) * (0.7 + 0.3 * noise(q * 200.0))).spec(0.5, 20.0), PEN => Surf::new(rgb(0x1f3f8a)).spec(0.4, 20.0), PEN2 => Surf::new(rgb(0xa02a22)).spec(0.4, 20.0), UND => { let t = ss(0.40, 0.405, q.y - 0.10 * q.x.abs()); let a = Surf::new(cloth(rgb(0xc9c6ba), q, 1.0, 0.0, 0.2)); if t > 0.5 { sk(q, look().skin * v(0.97, 0.90, 0.86)) } else { a } }
                _ => { let st = ss(0.62, 0.74, fbm(q * 5.0 + vs(31.0), 3)); let c = cloth(mint, q, cv, dc.e * 0.8, 0.45); Surf::new(c.lerp(c * v(0.80, 0.70, 0.50), 0.55 * st)).spec(0.03, 7.0).sss(0.10) } } }
            41 | 42 => { let (_, q, cv) = r1.sleeve((m - A0) as usize, p, &Self::SL); Surf::new(cloth(mint, q, cv, 0.0, 0.45)).spec(0.03, 7.0).sss(0.10) } CUFF => { let e = p; Surf::new(cloth(mint * 1.08, e, 0.8, 0.0, 0.3)).spec(0.03, 7.0) } COL => Surf::new(cloth(mint * 1.10, r1.s.neck.l(p), 1.0, 0.0, 0.2)).spec(0.03, 7.0),
            CAPM => Surf::new(cloth(rgb(0xe6e4da), q * 0.1, 1.0, 0.0, 0.25)).spec(0.05, 8.0).sss(0.10), STRIPE => Surf::new(rgb(0x5f9a86)).spec(0.03, 8.0), STE => Surf::new(rgb(0x2b3236)).spec(0.5, 18.0), MET => met,
            BADGE => { let q = r1.bend(p); let sw = 0.05 * (self.ph * TAU2 * 2.0).sin(); let c = v(q.x + 0.103, q.y - 0.262, 0.0).rotz(sw); let mut a = rgb(0xe4e2d8); if c.y > 0.022 { a = rgb(0x2f5f9a); } else if rect2(c.x, c.y, -0.009, 0.002, 0.0115, 0.0145, 0.001) < 0.0 { let h = ((c.x + 0.009).powi(2) + (c.y - 0.005).powi(2)).sqrt(); a = if h < 0.0065 { rgb(0xb98f78) } else if c.y < -0.003 { rgb(0x8fb8a6) } else { rgb(0x7a7f86) }; } else if c.x > 0.006 && ((c.y * 115.0).fract().abs() - 0.5).abs() < 0.22 && c.y > -0.012 { a = rgb(0x55585c); } else if c.y < -0.020 && ((c.x * 330.0).sin()) > 0.0 && c.y > -0.029 { a = rgb(0x222222); } Surf::new(a).spec(0.4, 24.0) }
            LEGM => { let g = noise(p * 80.0); Surf::new(rgb(0xb98f78) * (0.74 + 0.22 * g)).spec(0.14, 12.0).sss(0.35) } FORE => { let mut b = 0; if p.x > 0.0 { b = 1; } sk(r1.s.farm[b].l(p), look().skin * v(0.98, 0.90, 0.86)) } HAND => sk(p, look().skin * v(0.97, 0.87, 0.82)),
            SHOE => Surf::new(rgb(0xc4beb0) * (0.66 + 0.45 * fbm(p * 26.0, 2))).spec(0.25, 14.0), SOLE => Surf::new(rgb(0x7d776b)).spec(0.05, 8.0),
            HR => { let s = self.strand(q); let c = q - v(0.0, 0.40, -1.12); let s = if c.len() < 0.42 { let a = c.y.atan2(c.x); let r = (c.x * c.x + c.y * c.y).sqrt(); noise(v((a + r * 5.0) * 9.0, r * 9.0, 3.0)) } else { s }; Surf::new(rgb(0x4c2d1e) * (0.35 + 1.15 * s)).spec(0.34 * (0.3 + s), 18.0) }
            NECK => { let l = r1.s.neck.l(p); let nsk = look().skin.lerp(self.f.skin, ss(-0.005, 0.055, l.y)); let c = nsk * v(0.98, 0.91, 0.87) * (0.76 + 0.26 * fbm(l * 40.0, 2)) * (0.74 + 0.26 * ss(0.10, 0.04, l.y)); Surf::new(c).spec(0.12, 14.0).sss(0.5) }
            _ => { let _ = n; let mut s = skin1(q, &self.f, m); if m == SKIN && !self.f.dbl { let fr = ss(0.46, 0.60, fbm(q * 14.0 + vs(5.0), 2)) * bell(q.x.abs(), 0.24, 0.30) * bell(q.y, -0.18, 0.20) * ss(0.2, 0.4, q.z); s.alb = s.alb.lerp(s.alb * v(0.80, 0.62, 0.50), 0.35 * fr); } s }
        }
    }
}
fn mk(md: Md, f: f32) -> M {
    let b = body(); let g = Gait { step: 0.265, arms: 0.24, knee: 0.85, sway: 0.014, elbow: 0.30, lean: 0.045, hunch: 0.085, ab: 0.11, bob: 1.0, limp: 0.0, twist: 0.9 }; let mut fc = look(); let mut ph = f;
    let r = match md { Md::Bang(k) => { ph = 0.0; fc = fc.scream(if k % 2 == 1 { 0.86 } else { 0.70 }); let mut r = bang(b, DROP, k, 0.10); r.hsz = 0.88; r } Md::Face => { fc.worry = 0.7; fc.part = 0.3; ph = 0.0; R1::new(b, &stand(), DROP) }
        _ => { let mut p = walk(f, &g); p.neck = 0.05; p.hy = 0.09 * (f * TAU2 + 0.5).sin(); p.hr = 0.03 * (f * TAU2).cos(); let mut r = R1::new(b, &p, DROP);
            // левая рука держит ворот халата
            let c = r.s.chest; let t = c.w(v(0.062, -0.035 + 0.004 * (2.0 * f * TAU2).sin(), 0.165)); r.s.reach(1, t, v(0.75, -1.0, -0.10), &b); let d = c.wd(v(-0.62, 0.74, 0.02)).norm(); let y = -d; let x0 = c.wd(v(0.25, 0.1, 1.0)); let z = x0.cross(y).norm(); let x = y.cross(z); r.s.hand[1] = Bone { o: r.s.hand[1].o, x, y, z }; r.curl[1] = 0.62; r.curl[0] = 0.45; r } };
    let mut r = r; r.hsz = 0.88; fc.gaze = look_at(&r.s); if md == Md::Dbl { fc = fc.twin(); } M { r, f: fc, ph }
}
fn main() { let hc: V3 = mk(Md::Face, 0.0).r.s.head.o + v(0.0, 0.016, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("medsestra_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| Box::new(mk(Md::Dbl, f))) }]); }
