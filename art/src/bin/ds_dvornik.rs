//! Дворник: ушанка, стёганый ватник, оранжевый жилет с отражателями и надписью ЖЭК, кирзовые сапоги, рукавицы, усы, красный нос.
use art::prelude::*;
#[path = "../shared/hum2.rs"] mod hum2; use hum2::*;
const PI: f32 = std::f32::consts::PI;
const VAT: u32 = 40; const SLV: u32 = 41; const VEST: u32 = 42; const PANT: u32 = 43; const BOOT: u32 = 44; const BSOLE: u32 = 45; const MITT: u32 = 46; const FURR: u32 = 47; const CROWN: u32 = 48; const MUST: u32 = 49; const COLL: u32 = 50; const SWE: u32 = 51; const LACE: u32 = 52; const KEYS: u32 = 53; const BTNS: u32 = 54; const VPOC: u32 = 55; const PLEG: u32 = 56;
struct S { b: Body, s: Skel, h: Human, f: F2, curl: [f32; 2] }
const Z7: [u8; 7] = [0b10101, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b10101];
const E7: [u8; 7] = [0b11110, 0b00001, 0b00001, 0b01111, 0b00001, 0b00001, 0b11110];
const K7: [u8; 7] = [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001];
fn zhek(x: f32, y: f32) -> bool { let c = 0.0112; let u = (x / c + 8.5).floor(); let w = (3.5 - y / c).floor(); if u < 0.0 || u > 16.0 || w < 0.0 || w > 6.0 { return false; } let (u, w) = (u as usize, w as usize); let k = u % 6; if k == 5 { return false; } let g = [Z7, E7, K7][u / 6]; g[w] >> (4 - k) & 1 == 1 }
fn puff(u: f32) -> f32 { (u * PI).sin().abs().sqrt() }
/// мех: клочья, причёсанные вниз
fn fur(q: V3) -> f32 { let w = noise(q * 4.0) * 1.6; let c = v(q.x, q.y * 0.42 + 0.10 * w, q.z); 0.50 * noise(c * 11.0 + vs(w)) + 0.32 * noise(c * 24.0) + 0.18 * noise(v(q.x * 52.0, q.y * 20.0, q.z * 52.0)) }
impl S {
    fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / (HU * self.b.head) }
    fn hat(&self, q: V3) -> D {
        let bd = (q - v(0., 0.2, -0.05)).len() - 1.65; if bd > 0.3 { return D { d: bd, m: FURR }; } let mut r = D::new(); let m = q.mx();
        let mut cr = ell(q, v(0., 0.44, -0.14), v(0.770, 0.74, 0.875)); cr = smax(cr, q.y - 1.12 - 0.05 * q.z, 0.14); cr = smax(cr, 0.36 - q.y, 0.05); if cr.abs() < 0.1 { let an = q.x.atan2(q.z + 0.14); cr -= 0.020 * (an * 3.0).cos().abs().sqrt() + 0.02 * soft(q * 3.0); } r.add(cr, CROWN);
        // меховой околыш, лобный козырёк, уши, назатыльник
        let band = smax(ell(q, v(0., 0.44, -0.13), v(0.815, 0.80, 0.930)), slab(q.y - 0.10 * q.z, 0.33, 0.60), 0.10); let fq = (q - v(0., 0.72, 0.60)).rotx(-0.20); let fl = bx(v(fq.x, fq.y - 0.10 * fq.x * fq.x, fq.z + 0.55 * fq.x * fq.x), vs(0.0), v(0.56, 0.270, 0.115), 0.11); let mut f = smin(band, fl, 0.10);
        let e = (m - v(0.735, -0.14, -0.10)).rotz(0.12); let ea = ell(e, v(0., 0.02, 0.), v(0.130, 0.62, 0.385)); f = smin(f, ea, 0.16); let e2 = ell(e, v(0.01, -0.42, 0.08), v(0.125, 0.29, 0.29)); f = smin(f, e2, 0.12);
        let bk = ell(q, v(0., 0.12, -0.83), v(0.60, 0.46, 0.19)); f = smin(f, bk, 0.14); if f < 0.14 { f -= (fur(q) - 0.35) * 0.135; } r.add(f * 0.70, FURR);
        for sg in SG { let a = v(sg * 0.80, -0.68, 0.02); r.add(bez(q, a, a + v(sg * 0.05, -0.20, 0.10), a + v(-sg * 0.05, -0.42 - 0.08 * sg, 0.14), 0.020, 0.020), LACE); }
        r
    }
    fn moust(&self, q: V3) -> D {
        let bd = (q - v(0., -0.42, 0.62)).len() - 0.52; if bd > 0.15 { return D { d: bd, m: MUST }; } let m = q.mx(); let up = if self.f.dbl { 0.05 } else { 0.0 };
        let mut d = if self.f.dbl { bez(m, v(0.045, -0.350, 0.700), v(0.24, -0.355, 0.76), v(0.430, -0.290, 0.500), 0.080, 0.036) } else { bez(m, v(0.045, -0.385 + up, 0.700), v(0.22, -0.395 + up, 0.76), v(0.365, -0.665 + up, 0.520), 0.112, 0.050) }; let st = noise(v(m.x * 24.0 + m.y * 10.0, m.y * 5.0 - m.x * 6.0, 2.0)) * 0.65 + 0.35 * noise(v(m.x * 50.0 + m.y * 20.0, m.y * 10.0, 5.0)); d += (st - 0.5) * 0.11 + 0.012 * line(q.x, 0.03); let mut r = D::new(); r.add(d * 0.75, MUST);
        // лохматые брови
        let by = 0.262 + if self.f.dbl { -0.03 } else { self.f.fear * 0.045 }; let mut b = bez(m, v(0.095, by + 0.01, 0.665), v(0.26, by + 0.075, 0.70), v(0.46, by - 0.075, 0.47), 0.048, 0.022); b += (noise(v(m.x * 40.0 + m.y * 20.0, m.y * 12.0, 5.0)) - 0.5) * 0.05; r.add(b * 0.75, MUST); r
    }
    fn torso(&self, p: V3) -> f32 {
        let e = self.s.pelvis.l(p); let b = &self.b; let mut d = self.h.torso(p) - 0.036; let k = sat((0.12 - e.y) / 0.33);
        let o = smax(oval(e, b.pelv + 0.040 + 0.028 * k, 0.142 + b.belly * 0.7 + 0.028 * k), slab(e.y, -0.215, 0.12), 0.03); d = smin(d, o, 0.07); smax(d, -(e.y + 0.215), 0.014)
    }
    fn body(&self, p: V3) -> D {
        let s = &self.s; let b = &self.b; let bd = (p - s.spine.o - s.chest.y * 0.06).len() - 0.56; if bd > 0.25 { return D { d: bd, m: VAT }; } let mut r = D::new();
        let sp = s.spine.l(p); let c = s.chest.l(p); let e = s.pelvis.l(p); let n = s.neck.l(p); let base = self.torso(p); let hole = cone(n, v(0., 0.0, 0.010), v(0., 0.16, 0.02), 0.066, 0.10);
        let u = sp.x.atan2(sp.z + 0.02) * 0.185; let sf = if base < 0.06 { soft(v(sp.x * 7.0, sp.y * 9.0, sp.z * 7.0)) } else { 0.0 };
        let mut d = base; if d < 0.05 { d -= 0.013 * puff(u / 0.044) - 0.005 + 0.009 * sf; if sp.z > 0.0 { d += 0.010 * line(sp.x - 0.020, 0.006); } } d = smax(d, -hole, 0.015); r.add(d * 0.8, VAT);
        // карманы ватника
        if e.z > 0.0 { r.add(smax(base - 0.018, r2(e.x.abs() - 0.112, e.y + 0.140, 0.055, 0.050, 0.010), 0.006), VPOC); }
        // стойка воротника и свитер
        let rr = (n.x * n.x + n.z * n.z).sqrt(); let ny = n.y + 0.30 * n.z.max(0.0); let co = smax((rr - 0.076).abs() - 0.012 - 0.003 * puff(n.x.atan2(n.z) * 0.076 / 0.030), slab(ny, -0.020, 0.050), 0.010); let co = smax(co, -smax(n.x.abs() - 0.010 - 0.45 * (ny + 0.01).max(0.0), -n.z, 0.005), 0.008); r.adds(co, COLL, 0.010);
        r.add(smax((rr - 0.060).abs() - 0.010 - 0.0018 * (n.x.atan2(n.z) * 26.0).sin(), slab(n.y + 0.2 * n.z, -0.03, 0.050), 0.01), SWE);
        // рукава
        for i in 0..2 { let f = s.farm[i].l(p); if (p - s.farm[i].o).len() - 0.40 > r.d { continue; } let un = 100 * i as u32; let mut sl = sleeve(s, b, p, i, [0.074, 0.064, 0.062, 0.054], 0.93, 1.0); let au = arm_uv(s, b, p, i); if sl < 0.05 { sl -= 0.011 * puff(au.x.atan2(au.z) * 9.0 / TAU3) - 0.005; } r.adds(sl * 0.85, SLV + un, 0.030);
            r.add(smax((f.x * f.x + f.z * f.z).sqrt() - 0.058, slab(f.y, -b.farm * 0.95, -b.farm * 0.80), 0.008), COLL); }
        // оранжевый жилет
        if base < 0.12 { let mut mk = -(sp.y + 0.165); for i in 0..2 { let a = s.uarm[i].l(p); mk = smax(mk, -cone(a, v(SG[i] * 0.03, 0.08, 0.), v(SG[i] * 0.01, -0.26, 0.), 0.090, 0.088), 0.02); }
            mk = smax(mk, -(hole - 0.028), 0.02); if sp.z > 0.0 { mk = smax(mk, -((sp.x - 0.020).abs() - 0.003), 0.004); let vv = (c.x.abs() - 0.55 * (c.y - 0.06).max(0.0)).max(-(c.y - 0.05)); mk = smax(mk, -vv, 0.01); }
            let ve = base - 0.021 - 0.008 * sf - 0.007 * sat((0.05 - sp.y) / 0.2) * (0.5 + 0.5 * (u * 60.0 + 2.0 * noise(sp * 8.0)).sin()); let vs1 = smax(ve, mk * 0.8, 0.010); r.add(vs1 * 0.85, VEST);
            // кант
            r.add((v(ve + 0.002, mk * 0.9 + 0.004, 0.0).len() - 0.0055) * 0.85, COLL);
            if sp.z > 0.0 { r.add(smax(ve - 0.006, r2(sp.x.abs() - 0.105, sp.y + 0.115, 0.050, 0.035, 0.008), 0.005), VEST); for y in [-0.02f32, 0.10] { r.add(bx(v(sp.x - 0.020, sp.y - y, ve), v(0., 0., 0.004), v(0.030, 0.010, 0.006), 0.003), COLL); } } }
        // ключи на кольце
        let kq = e - v(-0.155, -0.075, 0.185); let kd = kq.len() - 0.09; if kd < 0.05 { r.add((v((kq.x * kq.x + kq.y * kq.y).sqrt() - 0.020, kq.z, 0.0).len()) - 0.0032, KEYS); for (j, a) in [-0.35f32, 0.0, 0.32].iter().enumerate() { let t = (kq - v(0.010 * (j as f32 - 1.0), -0.020, 0.004 * j as f32)).rotz(-*a); r.add(bx(t, v(0., -0.030, 0.), v(0.0045, 0.028, 0.0025), 0.002), KEYS); r.add(bx(t, v(0., -0.006, 0.), v(0.010, 0.009, 0.0025), 0.002), KEYS); } } else { r.add(kd, KEYS); }
        r
    }
    fn legs(&self, p: V3) -> D {
        let s = &self.s; let b = &self.b; let mut r = D::new(); let bd = p.y - s.pelvis.o.y - 0.05; if bd > 0.2 { return D { d: bd, m: PANT }; }
        let e = s.pelvis.l(p); r.add(ell(e, v(0., -0.03, -0.006), v(b.pelv + 0.010, 0.14, 0.125)) - 0.006, PANT);
        for i in 0..2 { let u = 100 * i as u32; let k = s.shin[i].l(p); let bt = -b.shin + 0.300; let mut t = trouser(s, b, p, i, [0.092, 0.092, 0.078, 0.076, 0.072], 0.34, 1.1); t = smin(t, torus(k, v(0., bt + 0.014, 0.0), 0.062, 0.024), 0.03); r.adds(t, PLEG + u, 0.035);
            // сапог: голенище, гармошка у щиколотки, головка
            let mut d = smax(cone3(k, v(0., bt, -0.004), v(0., -b.shin - 0.01, -0.004), 0.080, 0.075, 0.055), k.y - bt, 0.006); let q = s.foot[i].l(p) / 1.06; let hd = smin(ell(q, v(0., -0.036, 0.085), v(0.053, 0.046, 0.112)), ell(q, v(0., -0.020, -0.024), v(0.047, 0.060, 0.058)), 0.05); d = smin(d, smin(hd, cone(q, v(0., 0.050, -0.010), v(0., -0.015, 0.045), 0.050, 0.047), 0.04) * 1.06, 0.03);
            if d < 0.05 { let a = k.x.atan2(k.z); let y = k.y + b.shin - 0.055; d -= 0.007 * bell(y, 0.0, 0.085) * (y * 95.0 + 1.6 * (a + 0.6).sin() + noise(v(a * 2.0, 1.0, i as f32)) * 2.0).sin() + 0.007 * soft(v(k.x * 9.0, k.y * 7.0, k.z * 9.0 + i as f32 * 5.0)); }
            d = smax(d, -(q.y + 0.066) * 1.06, 0.006); d = smax(d, -smax((k.x * k.x + k.z * k.z).sqrt() - 0.072, bt - 0.02 - k.y, 0.004), 0.004); r.add(d, BOOT + u);
            let so = smax(oval(v(q.x, 0.0, q.z - 0.050), 0.058 - 0.008 * bell(q.z, 0.0, 0.06), 0.148), slab(q.y, -0.084, -0.062), 0.004); let so = smax(so, -smax((q.z + 0.0 - 0.02).abs() - 0.022, q.y + 0.076, 0.003), 0.003); r.add(so * 1.06, BSOLE + u); }
        r
    }
    fn mitt(&self, p: V3, i: usize) -> f32 {
        let q = self.s.hand[i].l(p); let q = v(q.x * -SG[i], q.y, q.z) / 1.08; let bd = (q - v(0., -0.06, 0.)).len() - 0.14; if bd > 0.05 { return bd; } let cu = self.curl[i];
        let open = smin(ell(q, v(0.003, -0.065, 0.0), v(0.029, 0.060, 0.050)), ell(q, v(0.014, -0.120, -0.002), v(0.024, 0.060, 0.045)), 0.03); let fs = ell(q, v(0.012, -0.062, -0.002), v(0.044, 0.060, 0.050)); let mut d = mix(open, fs, cu);
        let t = v(mix(0.012, 0.040, cu), -0.082 + 0.012 * cu, mix(0.072, 0.040, cu)); d = smin(d, cone(q, v(0.004, -0.030, 0.034), t, 0.023, 0.018), 0.018); let cf = smax(cone(q, v(0., 0.060, 0.), v(0., -0.030, 0.), 0.056, 0.036), slab(q.y, -0.03, 0.050), 0.008); d = smin(d, cf, 0.012); if d < 0.03 { d -= 0.006 * soft(q * 16.0); } d * 0.95
    }
}
const TAU3: f32 = std::f32::consts::TAU;
impl Figure for S {
    fn map(&self, p: V3) -> D {
        let q = self.hq(p); let k = HU * self.b.head; let mut r = face2(q, &self.f); r.d *= k; r.adds(neck2(&self.s, &self.b, p, 1.05, 0.8), SKIN, 0.03); let mut t = self.hat(q); t.join(self.moust(q)); t.d *= k; r.join(t);
        r.join(self.body(p)); r.join(self.legs(p)); for i in 0..2 { r.add(self.mitt(p, i), MITT + 100 * i as u32); } r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let i = (m / 100) as usize; let m = m % 100; let s = &self.s; let b = &self.b; let sp = s.spine.l(p); let vat = rgb(0x4e4f42); let or = rgb(0xc2541a);
        match m {
            SKIN | EYE | TEETH | MOUTH => skin_at(s, b, &self.f, p, m),
            FURR => { let q = self.hq(p); let f = fur(q); Surf::new(rgb(0x2e2620).lerp(rgb(0x8a7660), ss(0.30, 0.72, f)) * (0.75 + 0.4 * noise(q * 60.0))).spec(0.06, 8.0) }
            CROWN => Surf::new(fab(rgb(0x3e3a34), self.hq(p) * 0.12, 1.0)).spec(0.14, 12.0),
            MUST => { let q = self.hq(p).mx(); let st = noise(v(q.x * 24.0 + q.y * 10.0, q.y * 5.0 - q.x * 6.0, 2.0)) * 0.65 + 0.35 * noise(v(q.x * 50.0 + q.y * 20.0, q.y * 10.0, 5.0)); let c = rgb(0xa39a8c).lerp(rgb(0x8a6a48), ss(0.30, 0.05, q.x) * ss(0.0, -0.2, q.y) * 0.7); let c = if self.f.dbl { c * 0.7 } else { c }; Surf::new(c * (0.40 + 0.85 * st)).spec(0.12, 12.0) }
            VAT => { let u = sp.x.atan2(sp.z + 0.02) * 0.185; Surf::new(fab(vat, sp, 1.3) * (0.45 + 0.60 * ss(0.0, 0.42, puff(u / 0.044)))).spec(0.03, 7.0) }
            SLV => { let u = arm_uv(s, b, p, i); Surf::new(fab(vat, u + vs(i as f32), 1.3) * (0.45 + 0.60 * ss(0.0, 0.42, puff(u.x.atan2(u.z) * 9.0 / TAU3)))).spec(0.03, 7.0) }
            COLL => Surf::new(fab(vat * 0.70, s.chest.l(p), 1.0)).spec(0.04, 8.0), VPOC => Surf::new(fab(vat * 0.85, s.pelvis.l(p), 1.3)).spec(0.03, 7.0), SWE => Surf::new(fab(rgb(0x5a2f2a), s.neck.l(p), 0.6)),
            VEST => { let refl = rgb(0x969a92); let hz = |y: f32| (sp.y - y).abs(); let ax = sp.x.abs(); let c = s.chest.l(p); let st = hz(-0.055) < 0.024 || hz(0.075) < 0.024 || ((ax - 0.132).abs() < 0.021 && sp.y > 0.075);
                if st { let g = 0.88 + 0.12 * ((sp.x + sp.y) * 700.0).sin(); return Surf::new(fab(refl, sp, 1.0) * g).spec(0.75, 9.0); }
                if hz(-0.055) < 0.036 || hz(0.075) < 0.036 { return Surf::new(fab(rgb(0xc9b13a), sp, 1.0)).spec(0.05, 8.0); }
                let mut col = fab(or, sp, 1.35); if c.z < 0.0 && zhek(-c.x, c.y - 0.005) && noise(c * 120.0) > 0.22 { col = fab(rgb(0xd9d3c2), sp, 0.8); }
                if c.z > 0.0 && r2(c.x - 0.105, c.y + 0.045, 0.030, 0.020, 0.003) < 0.0 { col = if r2(c.x - 0.118, c.y + 0.045, 0.011, 0.013, 0.001) < 0.0 { rgb(0x6d5a4c) } else { rgb(0xcfcaba) }; }
                Surf::new(col).spec(0.06, 9.0) }
            PANT | PLEG => { let u = if m == PANT { s.pelvis.l(p) } else { leg_uv(s, b, p, i) }; Surf::new(fab(rgb(0x2c2e33), u, 1.3)).spec(0.03, 7.0) }
            BOOT => { let k = s.shin[i].l(p); let q = s.foot[i].l(p); let gr = noise(v(k.x * 300.0, k.y * 300.0, k.z * 300.0)); let mud = ss(0.16, -0.04, q.y + b.shin * 0.0) * ss(0.35, 0.65, fbm(q * 16.0, 3)); Surf::new(rgb(0x231f1b).lerp(rgb(0x5d5142), mud * 0.45) * (0.75 + 0.5 * gr)).spec(0.40 * (1.0 - 0.8 * mud), 18.0) }
            BSOLE => Surf::new(rgb(0x15130f)).spec(0.08, 8.0), MITT => { let q = s.hand[i].l(p); let palm = ss(0.004, 0.012, q.x * -SG[i]); Surf::new(fab(rgb(0x9c8b68).lerp(rgb(0x6b5c44), palm * 0.6), q, 1.4)).spec(0.03, 7.0) }
            LACE => Surf::new(rgb(0x7d705c)), KEYS => Surf::new(rgb(0xb09a5a)).spec(1.0, 30.0), BTNS => Surf::new(rgb(0x2a2824)).spec(0.5, 24.0),
            _ => Surf::new(vs(0.3)),
        }
    }
}
fn mk(f: f32, mode: Mode) -> Box<dyn Figure> {
    let g = Gait { step: 0.27, arms: 0.22, knee: 0.95, sway: 0.036, elbow: 0.24, lean: 0.05, hunch: 0.15, ab: 0.26, bob: 1.0, limp: 0.06, twist: 0.9 };
    let b = Body { chest: 0.172, depth: 0.122, waist: 0.166, pelv: 0.160, belly: 0.045, sh: 0.182, limb: 1.05, hip: 0.098, neck: 0.100, thigh: 0.415, shin: 0.395, head: 1.02, ..Body::man() }; let mut curl = [0.75, 0.75];
    let mut fc = F2 { wide: 1.05, len: 0.95, jaw: 1.08, chinw: 1.15, bone: 1.15, chub: 0.85, hollow: 0.3, nose: 1.15, nosew: 1.22, nosel: 1.04, tip: 1.20, lips: 0.75, lipw: 1.05, lipc: -0.2, eye: 0.98, open: 1.0, lid: 0.35, tilt: -0.12, age: 0.85, jowl: 0.65, fear: 0.9, browk: 0.45, tired: 0.9, blush: 1.25, redn: 0.85, stub: 0.75, brow: 1.1, mouth: 0.08, neckr: 1.05,
        skin: rgb(0xbf917a), lip: rgb(0x8a5a50), iris: rgb(0x5d6a62), browc: rgb(0x6d6458), ..Default::default() };
    let s = match mode {
        Mode::Bang(k) => { curl = [1.0, 1.0]; fc.mouth = 0.80; fc.fear = 1.3; fc.open = 1.25; fc.lid = 0.0; bang_pose(&b, k, 0.09, 0.14, [v(-0.20, 1.42, 0.0), v(0.21, 1.48, 0.0)], v(0.04, 0.11, -0.22), true, 0.40) }
        Mode::Face => { let mut p = Pose::default(); p.lean = 0.02; p.hunch = 0.12; p.hp = -0.10; p.hr = -0.03; p.arm = [Arm { fl: 0.1, ab: 0.22, tw: 0.0, el: 0.2, wr: 0.1 }; 2]; skel(&b, &p) }
        _ => { let mut p = walk(f, &g); for l in p.leg.iter_mut() { l.tw *= 2.6; l.ab = 0.035; } for a in p.arm.iter_mut() { a.fl += 0.16; a.tw = -0.35; } p.hp += 0.02 * (tau(f) * 2.0 + 0.5).cos(); p.hr = -0.05 * tau(f).sin(); p.hy = -0.05 * tau(f).cos(); skel(&b, &p) }
    };
    fc.dbl = mode == Mode::Dbl; let h = Human::new(b, s); Box::new(S { b, s, h, f: fc, curl })
}
fn main() { let hc: V3 = v(0.0, 1.62, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("dvornik_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, Mode::Dbl)) }]); }
