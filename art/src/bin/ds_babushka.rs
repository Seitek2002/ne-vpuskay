//! Бабушка: красный платок в цветах, стёганая жилетка, шерстяное платье, авоська с продуктами, войлочные ботинки.
use art::prelude::*;
#[path = "../shared/hum2.rs"] mod hum2; use hum2::*;
const PI: f32 = std::f32::consts::PI;
const VEST: u32 = 40; const WOOL: u32 = 41; const SLV: u32 = 42; const CUFF: u32 = 43; const SCARF: u32 = 44; const SHAWL: u32 = 45; const KNOT: u32 = 46; const GREY: u32 = 47; const STOCK: u32 = 48; const FELT: u32 = 49; const FUR: u32 = 50; const NET: u32 = 51; const LOAF: u32 = 52; const MILK: u32 = 53; const ORNG: u32 = 54; const CABB: u32 = 55; const BUTT: u32 = 56; const FSOLE: u32 = 57; const POCK: u32 = 58; const PIPE: u32 = 59;
struct S { b: Body, s: Skel, h: Human, f: F2, curl: [f32; 2], bag: Bone }
const C0: V3 = v(0., 0.25, -0.14);
fn quilt(u: f32, y: f32, k: f32) -> f32 { let a = (u + y) / k; let b = (u - y) / k; ((a * PI).sin() * (b * PI).sin()).abs() }
impl S {
    fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / (HU * self.b.head) }
    /// платок на голове (единицы головы)
    fn scarf(&self, q: V3) -> (f32, f32) {
        let mut s = smin(ell(q, v(0., 0.27, -0.15), v(0.730, 0.815, 0.880)), ell(q, v(0., -0.30, -0.04), v(0.655, 0.74, 0.665)), 0.24);
        let open = ell(q, v(0., -0.17, 1.0), v(0.570, 0.775, 0.96));
        if s.abs() < 0.16 { let k = v(0., -1.0, 0.42); let r = q - k; let ph = r.y.atan2(-r.z + 0.3 * r.x.abs()); let rl = r.len(); let w = noise(v(ph * 3.0, q.x.signum() * 4.0, rl * 1.4));
            let f1 = (0.5 + 0.5 * (ph * 17.0 + 5.0 * w).sin()) * ss(0.15, 0.45, rl) * ss(1.75, 0.9, rl); let f2 = (0.5 + 0.5 * ((open - 0.02) * 42.0 + 3.0 * w).sin()) * ss(0.30, 0.10, open) * ss(0.0, 0.05, open);
            s -= 0.038 * f1 * f1 + 0.016 * f2; }
        let mut d = smax(s, -open, 0.03); let rim = (s * s + open * open).sqrt() - 0.036; d = smin(d, rim, 0.03); (d * 0.82, open)
    }
    fn torso(&self, p: V3) -> f32 {
        let e = self.s.pelvis.l(p); let b = &self.b; let mut d = self.h.torso(p) - 0.030; let k = sat((0.12 - e.y) / 0.28);
        let o = smax(oval(e, b.pelv + 0.030 + 0.030 * k, 0.140 + b.belly * 0.6 + 0.030 * k), slab(e.y, -0.165, 0.12), 0.03); d = smin(d, o, 0.07); smax(d, -(e.y + 0.165), 0.012)
    }
    fn vest(&self, p: V3) -> D {
        let s = &self.s; let bd = (p - s.spine.o - s.chest.y * 0.06).len() - 0.46; if bd > 0.25 { return D { d: bd, m: VEST }; } let mut r = D::new();
        let sp = s.spine.l(p); let c = s.chest.l(p); let e = s.pelvis.l(p); let base = self.torso(p); let mut d = base;
        if d < 0.05 { let u = sp.x.atan2(sp.z + 0.02) * 0.165; let q = quilt(u, sp.y, 0.062); d -= 0.013 * q.sqrt() - 0.004 + 0.006 * soft(v(sp.x * 8.0, sp.y * 9.0, sp.z * 8.0));
            if sp.z > 0.0 { d += 0.012 * line(sp.x - 0.006, 0.007); } }
        for i in 0..2 { let a = s.uarm[i].l(p); d = smax(d, -cone(a, v(0., 0.03, 0.), v(-SG[i] * 0.02, -0.25, 0.), 0.052, 0.075), 0.012); 
            // кант проймы
            let ar = v((a.x * a.x + a.z * a.z).sqrt() - 0.060, base, 0.0).len() - 0.008; r.add(smax(ar, a.y.abs() - 0.09, 0.01), PIPE); }
        r.add(d * 0.85, VEST);
        // планка, пуговицы, карманы, кант по низу
        if sp.z > 0.0 { r.add(smax(base - 0.010, (sp.x - 0.018).abs() - 0.014, 0.005), PIPE); let yy = (sp.y + 0.20).rem_euclid(0.088) - 0.044; if sp.y > -0.24 && sp.y < 0.30 { let bq = v(sp.x - 0.018, yy, 0.0).len(); r.add(smax(bq - 0.011, base - 0.016, 0.004), BUTT); }
            let px = e.x.abs() - 0.105; r.add(smax(base - 0.016, r2(px, e.y + 0.055, 0.048, 0.052, 0.012), 0.006) - 0.002, POCK); r.add(smax(base - 0.021, r2(px, e.y + 0.012, 0.052, 0.013, 0.006), 0.005), PIPE); }
        r.add(v(base - 0.003, e.y + 0.163, 0.0).len() - 0.008, PIPE);
        // уголок платка на спине
        if c.z < 0.03 { let t = sat((0.17 - c.y) / 0.30); let tr = smax(c.x.abs() - 0.165 * (1.0 - t) - 0.004, -(c.y + 0.125), 0.01); let f = 0.5 + 0.5 * (c.x * 95.0 * (1.0 - 0.5 * t) + 2.5 * noise(c * 14.0)).sin(); r.add(smax(d - 0.010 - 0.007 * f, tr * 0.8, 0.008) * 0.85, SHAWL); }
        r
    }
    fn body(&self, p: V3) -> D {
        let s = &self.s; let b = &self.b; let mut r = self.vest(p);
        for i in 0..2 { if (p - s.farm[i].o).len() - 0.34 > r.d { continue; } let f = s.farm[i].l(p); let mut sl = sleeve(s, b, p, i, [0.053, 0.047, 0.047, 0.036], 0.90, 0.75); if sl < 0.02 { let u = arm_uv(s, b, p, i); sl -= 0.0007 * (u.y * 330.0).sin(); } r.add(sl, SLV + 100 * i as u32);
            r.add(smax((f.x * f.x + f.z * f.z).sqrt() - 0.035 - 0.002 * (f.x.atan2(f.z) * 18.0).sin(), slab(f.y, -b.farm * 0.99, -b.farm * 0.80), 0.008), CUFF + 100 * i as u32); }
        let bd = p.y - s.pelvis.o.y - 0.12; if bd > r.d { return r; }
        r.add(skirt(s, b, p, 0.50, 0.050, 1.0), WOOL);
        for i in 0..2 { let u = 100 * i as u32; let k = s.shin[i].l(p); r.add(cone3(k, vs(0.0), v(0., -b.shin, 0.), 0.050, 0.055, 0.036) - 0.0006 * (k.y * 260.0).sin() - 0.004 * soft(v(k.x * 12.0, k.y * 26.0, k.z * 12.0)), STOCK + u);
            let q = s.foot[i].l(p); if (q - v(0., 0.0, 0.05)).len() - 0.21 > r.d { continue; }
            let mut d = ell(q, v(0., -0.040, 0.070), v(0.052, 0.046, 0.098)); d = smin(d, ell(q, v(0., -0.020, -0.022), v(0.046, 0.058, 0.055)), 0.05); d = smin(d, cone(q, v(0., 0.060, -0.014), v(0., -0.030, 0.020), 0.049, 0.045), 0.04); d = smax(d, -(q.y + 0.070), 0.006); d = smax(d, q.y - 0.085, 0.01); r.add(d - 0.003 * noise(q * 70.0), FELT + u);
            r.add(torus(q, v(0., 0.086, -0.016), 0.044, 0.014) - 0.008 * noise(q * 110.0), FUR + u);
            r.add(smax(oval(v(q.x, 0.0, q.z - 0.045), 0.056, 0.132), slab(q.y, -0.086, -0.066), 0.004), FSOLE + u);
            r.add(v(q.x, (q.y - 0.02).max(-(q.y + 0.055) + 0.0).max(0.0) * 0.5, q.z - 0.050 + 0.55 * (q.y - 0.02).max(0.0) - 0.75 * (0.02 - q.y).max(0.0)).len() - 0.005, BUTT); }
        r
    }
    fn bagd(&self, p: V3) -> D {
        let q = self.bag.l(p); let bd = cap(q, v(0., -0.05, 0.), v(0., -0.36, 0.), 0.16); if bd > 0.12 { return D { d: bd, m: NET }; } let mut r = D::new();
        // батон, пакет молока, апельсины, капуста
        let lo = { let a = v(0.060, -0.33, 0.01); let b2 = v(0.030, -0.085, 0.030); let h = sat((q - a).dot(b2 - a) / (b2 - a).dot(b2 - a)); cone3(q, a, b2, 0.026, 0.037, 0.022) - 0.004 * ss(0.4, 0.9, ((h * 6.0 + q.x * 9.0) * 6.28).sin()) }; r.add(lo, LOAF);
        let mk = (q - v(-0.040, -0.245, 0.012)).rotz(0.13).roty(0.5); let mut mi = bx(mk, vs(0.0), v(0.036, 0.075, 0.036), 0.004); mi = mi.min(smax(bx(mk, v(0., 0.085, 0.), v(0.036, 0.030, 0.036), 0.003), (mk.z.abs() * 0.75 + mk.y - 0.108) * 0.75, 0.002)); mi = mi.min(bx(mk, v(0., 0.115, 0.), v(0.036, 0.012, 0.003), 0.002)); r.add(mi, MILK);
        let mut or = 9.0f32; for c in [v(-0.045, -0.375, 0.030), v(0.030, -0.395, 0.035), v(-0.010, -0.385, -0.040), v(0.055, -0.360, -0.035)] { or = or.min(sph(q, c, 0.036)); } r.add(or, ORNG);
        let cb = sph(q, v(0.012, -0.275, -0.042), 0.060); r.add(cb - 0.004 * ridge(q * 22.0, 2), CABB);
        // сетка обтягивает содержимое и сходится к ручкам
        let hull = smin(smin(lo + 0.004, mi, 0.07), smin(or, cb, 0.07), 0.07) - 0.010; let hull = smin(hull, cone(q, v(0.0, -0.20, 0.0), v(0., -0.015, 0.), 0.066, 0.012), 0.05);
        if hull < 0.05 { let an = q.x.atan2(q.z); let rr = (q.x * q.x + q.z * q.z).sqrt().max(0.012); let n = 11.0; let y = q.y * 13.0; let u = an / TAU2 * n + y; let w = an / TAU2 * n - y; let du = ((u + 0.5).rem_euclid(1.0) - 0.5).abs(); let dw = ((w + 0.5).rem_euclid(1.0) - 0.5).abs(); let cell = 1.0 / ((n / (TAU2 * rr)).powi(2) + 169.0).sqrt(); let l = du.min(dw) * cell; r.add(((hull * hull + l * l).sqrt() - 0.0031) * 0.7, NET); } else { r.add(hull, NET); }
        r.add(cap(q, v(0., -0.05, 0.), v(0., 0.012, 0.), 0.011), NET); r
    }
}
const TAU2: f32 = std::f32::consts::TAU;
fn scarf_col(q: V3, edge: f32) -> V3 {
    let red = rgb(0x821c20); let mut c = red * (0.82 + 0.36 * fbm(q * 6.0, 2));
    let (r, l, id) = flw(q * 2.45); let rr = 0.34 + 0.14 * id; let a = r.y.atan2(r.x + r.z * 0.6) + id * 6.0;
    let lf = 0.52 * (0.75 + 0.25 * (a * 2.0 + 1.0).cos()); if l < lf && (a * 1.5).sin() > 0.1 { c = rgb(0x3f5a35).lerp(rgb(0x6c7a45), noise(q * 20.0)); }
    let pr = rr * (0.80 + 0.20 * (a * 5.0).cos().abs()); if l < pr { let t = l / pr; c = rgb(0xe0d3bc).lerp(rgb(0xc07a70), ss(0.85, 0.35, t) * (0.6 + 0.4 * id)); c = c * (0.80 + 0.30 * ((l * 42.0 + 2.0 * (a * 5.0).sin()).sin() * 0.5 + 0.5)); if t < 0.26 { c = rgb(0xb98a35); } }
    // мелкие точки по фону и кайма
    let (_, l2, _) = flw(q * 7.0 + vs(3.0)); if l > 0.55 && l2 < 0.16 { c = rgb(0xd8c4a4); }
    let b = ss(0.075, 0.055, edge); c = c.lerp(rgb(0x3a1218), b); c
}
impl Figure for S {
    fn map(&self, p: V3) -> D {
        let q = self.hq(p); let k = HU * self.b.head; let mut r = face2(q, &self.f); r.d *= k; r.adds(neck2(&self.s, &self.b, p, 0.95, 1.0), SKIN, 0.03);
        let hb = q.len() - 1.75; if hb < 0.3 {
            let (sc, _) = self.scarf(q); 
            // седые волосы у лба
            if q.z > 0.0 { let sh = ell(q, C0, v(0.690, 0.775, 0.835)); let cut = ell(q, v(0., -0.50, 0.92), v(0.60, 0.985, 0.74)); let st = noise(v(q.x * 20.0 + q.x.signum() * q.y * 9.0, q.y * 3.0, 1.0)); let h = smax(sh, -cut, 0.03) + (st - 0.5) * 0.06 + 0.05 * line(q.x, 0.03); r.add(h * k * 0.8, GREY); }
            r.add(sc * k, SCARF);
            // узел и концы платка
            let kn = q - v(0., -1.02, 0.52); let mut kd = ell(kn, vs(0.0), v(0.125, 0.095, 0.085)) + 0.02 * (kn.x * 30.0 + kn.y * 18.0).sin(); for sg in SG { let zc = 0.03 - 0.10 * (kn.y + 0.05); let tl = cone(v(kn.x, kn.y, 0.0), v(sg * 0.04, -0.03, 0.0), v(sg * 0.20, -0.36 - 0.05 * sg, 0.0), 0.035, 0.105); let t = smax(tl, (kn.z - zc - 0.035 * (kn.x * 22.0).sin()).abs() - 0.024, 0.02); kd = smin(kd, t, 0.03); } r.add(kd * k * 0.75, KNOT);
        } else { r.add(hb * k, SCARF); }
        // платок спускается на спину
        { let a = self.s.head.w(v(0., -0.42, -0.28) * k); let bb = self.s.chest.w(v(0., 0.13, -0.055)); let d = cone(p, a, bb, 0.062, 0.100); let f = if d < 0.03 { let c = self.s.chest.l(p); 0.006 * (0.5 + 0.5 * (c.x.atan2(-c.z) * 11.0 + 3.0 * noise(c * 12.0)).sin()) } else { 0.0 }; r.adds((d - f) * 0.9, SHAWL, 0.012); }
        r.join(self.body(p)); r.join(self.bagd(p));
        for i in 0..2 { r.add(hand2(&self.s, i, p, self.curl[i], 0.92, 0.90), SKIN); } r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let i = (m / 100) as usize; let m = m % 100; let s = &self.s; let b = &self.b; let wool = rgb(0x5a4a42); let vestc = rgb(0x44526a);
        let knit = |c: V3, u: V3, r: f32| { let a = u.x.atan2(u.z) * r; let vv = (u.y * 330.0 + 2.2 * ((a * 230.0).sin()).abs()).sin(); fab(c, u, 0.8) * (0.84 + 0.22 * vv) };
        match m {
            SKIN | EYE | TEETH | MOUTH => skin_at(s, b, &self.f, p, m),
            GREY => { let q = self.hq(p); let st = noise(v(q.x * 34.0 + q.x.signum() * q.y * 12.0, q.y * 4.0, 1.0)); Surf::new(rgb(0xb0aba2) * (0.45 + 0.75 * st)).spec(0.2, 14.0) }
            SCARF => { let q = self.hq(p); let (_, o) = self.scarf(q); Surf::new(scarf_col(q, o)).spec(0.10, 10.0) }
            KNOT => { let q = self.hq(p); Surf::new(scarf_col(q * 1.2 + vs(2.0), 1.0)).spec(0.10, 10.0) }
            SHAWL => { let c = s.chest.l(p) / (HU * b.head); let t = sat((1.55 - c.y) / 2.7); let ed = (1.50 * (1.0 - t) - c.x.abs()) * 0.8; Surf::new(scarf_col(c + v(3.0, 1.2, 0.5), if c.y < 1.2 { ed.max(0.0) } else { 1.0 })).spec(0.10, 10.0) }
            VEST => { let sp = s.spine.l(p); let u = sp.x.atan2(sp.z + 0.02) * 0.165; let q = quilt(u, sp.y, 0.062); Surf::new(fab(vestc, sp, 1.1) * (0.50 + 0.55 * ss(0.0, 0.16, q))).spec(0.16, 12.0) }
            POCK => { let e = s.pelvis.l(p); Surf::new(fab(vestc * 0.92, e, 1.1)).spec(0.14, 12.0) }
            PIPE => Surf::new(fab(rgb(0x2b3446), s.spine.l(p), 0.6)).spec(0.10, 10.0), BUTT => Surf::new(rgb(0xb8a888)).spec(0.8, 30.0),
            SLV => { let u = arm_uv(s, b, p, i); Surf::new(knit(wool, u, 0.045)).spec(0.02, 6.0) } CUFF => { let u = s.farm[i].l(p); Surf::new(fab(wool * 0.75, u, 0.9) * (0.82 + 0.25 * (u.x.atan2(u.z) * 18.0).sin())).spec(0.02, 6.0) }
            WOOL => { let e = s.pelvis.l(p); let an = e.x.atan2(e.z); let g = line((an * 4.6).rem_euclid(1.0) - 0.5, 0.11).max(line((e.y * 13.0).rem_euclid(1.0) - 0.5, 0.11)); let g2 = line((an * 4.6 + 0.35).rem_euclid(1.0) - 0.5, 0.05).max(line((e.y * 13.0 + 0.35).rem_euclid(1.0) - 0.5, 0.05)); let c = wool.lerp(rgb(0x32282a), 0.75 * g).lerp(rgb(0x9a7a5c), 0.55 * g2); Surf::new(knit(c, e, 0.17) * (0.65 + 0.35 * ss(-0.52, -0.25, e.y))).spec(0.02, 6.0) }
            STOCK => Surf::new(fab(rgb(0x6d5c4c), s.shin[i].l(p), 0.8)).spec(0.03, 7.0), FELT => { let q = s.foot[i].l(p); Surf::new(fab(rgb(0x37342f), q, 1.2)).spec(0.02, 6.0) } FUR => Surf::new(rgb(0x8b7a66) * (0.5 + 0.8 * noise(s.foot[i].l(p) * 160.0))),
            FSOLE => Surf::new(rgb(0x1b1a18)).spec(0.1, 10.0),
            NET => { let q = self.bag.l(p); Surf::new(rgb(0x9fb0a0) * (0.65 + 0.4 * noise(q * 150.0))).spec(0.12, 10.0) }
            LOAF => { let q = self.bag.l(p); let n = fbm(q * 40.0, 2); Surf::new(rgb(0xb0763a).lerp(rgb(0x6e3d1c), n)).spec(0.12, 12.0) }
            MILK => { let mk = (self.bag.l(p) - v(-0.040, -0.245, 0.012)).rotz(0.13).roty(0.5); let c = if mk.y > 0.062 || mk.y < -0.055 { rgb(0x3f6ea0) } else if (mk.y - 0.012).abs() < 0.017 { rgb(0x3f6ea0) } else { rgb(0xd8d6cc) }; Surf::new(c).spec(0.25, 18.0) }
            ORNG => { let q = self.bag.l(p); Surf::new(rgb(0xc8641c) * (0.8 + 0.3 * noise(q * 200.0))).spec(0.35, 20.0) }
            CABB => { let q = self.bag.l(p) * 22.0; Surf::new(rgb(0x8fa35c).lerp(rgb(0xc6cf9a), ss(0.45, 0.8, ridge(q, 2)))).spec(0.2, 14.0) }
            _ => Surf::new(vs(0.3)),
        }
    }
}
fn mk(f: f32, mode: Mode) -> Box<dyn Figure> {
    let g = Gait { step: 0.17, arms: 0.10, knee: 0.75, sway: 0.030, elbow: 0.16, lean: 0.08, hunch: 0.40, ab: 0.14, bob: 1.0, limp: 0.12, twist: 0.7 };
    let b = Body { chest: 0.140, depth: 0.112, waist: 0.146, pelv: 0.158, belly: 0.035, bust: 0.045, sh: 0.140, limb: 0.86, neck: 0.088, head: 0.96, ..Body::woman().scale(0.93) };
    let mut fc = F2 { wide: 0.98, len: 0.90, jaw: 0.92, chinw: 0.82, chinz: 0.0, ear: 0.3, bone: 1.12, chub: 0.70, hollow: 0.25, nose: 1.0, nosew: 1.12, nosel: 1.05, tip: 1.22, lips: 0.55, lipw: 1.0, lipc: 0.45, eye: 0.98, open: 1.04, lid: 0.35, tilt: -0.18, age: 1.0, jowl: 0.75, fear: 0.85, browk: 0.50, browy: 0.01, tired: 0.75, blush: 0.95, redn: 0.45, fem: 0.25, brow: 0.9, mouth: 0.05,
        skin: rgb(0xcaa287), lip: rgb(0x9a6258), iris: rgb(0x55748a), browc: rgb(0x7a7066), neckr: 0.95, ..Default::default() };
    let mut curl = [1.0, 0.75]; let hh = 0.48f32;
    let hold = |s: &mut Skel| { let t = s.spine.w(v(0.105, 0.105, 0.245)); s.reach(1, t, v(0.8, -1.0, -0.2), &b); let o = s.hand[1].o; let y = -(s.spine.wd(v(-0.86, 0.50, 0.0)).norm()); let x = s.spine.wd(v(0.0, 0.0, 1.0)); s.hand[1] = Bone { o, x, y, z: x.cross(y) }; };
    let bone = |o: V3, yaw: f32, sx: f32, sz: f32| Bone { o, ..Default::default() }.child(vs(0.0), sx, yaw, sz);
    let (s, bag) = match mode {
        Mode::Bang(k) => { curl = [0.25, 0.25]; fc.mouth = 0.70; fc.fear = 1.35; fc.open = 1.18; fc.lid = 0.0; fc.lipc = -0.4; fc.lips = 0.8;
            let s = bang_pose(&b, k, 0.08, 0.26, [v(-0.16, 1.26, 0.0), v(0.16, 1.31, 0.0)], v(0.04, 0.065, -0.15), false, 0.42); let o = s.farm[0].w(v(-0.01, -0.035, 0.03)); (s, bone(o, 0.4, 0.10 * [0.0, 1.0, 0.3, -0.6][k], -0.10)) }
        _ => { let mut p = if mode == Mode::Face { let mut p = Pose::default(); p.lean = 0.06; p.hunch = 0.30; p.hp = -0.34; p.hr = -0.07; p.arm = [Arm { fl: 0.1, ab: 0.2, tw: 0.0, el: 0.2, wr: 0.1 }; 2]; p } else { let mut p = walk(f, &g); p.hp = -0.40 + 0.02 * (tau(f) * 2.0).cos(); p.neck = 0.18; p.hr = 0.05 * tau(f).sin(); p };
            for a in p.arm.iter_mut() { a.fl += hh; } p.arm[0].ab = 0.30; p.arm[0].fl += 0.06; let mut s = skel(&b, &p); hold(&mut s);
            let h = s.hand[0]; let o = h.w(v(0.012, -0.082, 0.012)); (s, bone(o, 0.25, 0.10 * (tau(f) - 0.9).cos(), -0.02 + 0.05 * (tau(f) + 0.4).cos())) }
    };
    fc.dbl = mode == Mode::Dbl; let h = Human::new(b, s); Box::new(S { b, s, h, f: fc, curl, bag })
}
fn main() { let hc: V3 = v(0.0, 1.388, 0.08); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("babushka_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, Mode::Dbl)) }]); }
