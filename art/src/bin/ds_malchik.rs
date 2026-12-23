//! Мальчик 8 лет: полосатая пижама, тапки, плюшевый мишка в руке, короткая чёлка, большие испуганные глаза.
//! Вся фигура построена в «взрослых» единицах и уменьшена в K раз.
use art::prelude::*;
#[path = "../shared/hum2.rs"] mod hum2; use hum2::*;
const K: f32 = 0.73; const TAU2: f32 = std::f32::consts::TAU; const PI: f32 = std::f32::consts::PI;
const PJ: u32 = 40; const SLV: u32 = 41; const PLEG: u32 = 42; const TRIM: u32 = 43; const COLL: u32 = 44; const BUTT: u32 = 45; const SLIP: u32 = 46; const SFUR: u32 = 47; const SSOL: u32 = 48; const BEAR: u32 = 49; const BMUZ: u32 = 50; const BNOS: u32 = 51; const BOW: u32 = 52; const PATCH: u32 = 53; const HAIR2: u32 = 54; const PCK: u32 = 55; const POM: u32 = 56; const HIP: u32 = 57;
struct S { b: Body, s: Skel, h: Human, f: F2, curl: [f32; 2], bear: Bone, paw: f32 }
const C0: V3 = v(0., 0.25, -0.14);
const BEARK: f32 = 1.12;
impl S {
    fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / (HU * self.b.head) }
    fn hstr(q: V3) -> f32 { let po = v(0.10, 0.93, -0.36).norm(); let r = (q - C0).norm(); let pl = r.dot(po); let az = (r - po * pl).norm(); let tw = az.rotx(0.0); strands(tw * 0.85, pl * 1.6) }
    fn hair(&self, q: V3) -> f32 {
        let bd = (q - v(0., 0.3, -0.1)).len() - 1.15; if bd > 0.25 { return bd; }
        let shell = ell(q, C0, v(0.682, 0.772, 0.838)); let mut d = shell; let mut st = 0.5; if shell < 0.22 { st = Self::hstr(q); d += (st - 0.5) * 0.17 - 0.030; }
        // затылок и виски
        let low = -0.40 + 0.46 * ss(-0.35, 0.05, q.z) + 0.02 * noise(v(q.x * 14.0, 1.0, q.z * 14.0)); d = smax(d, -(q.y - low), 0.09);
        // чёлка: неровный край
        let z = noise(v(q.x * 8.0 + 5.0, 1.0, 0.0)) * 0.6 + noise(v(q.x * 19.0 + 5.0, 3.0, 0.0)) * 0.4; let edge = 0.450 + 0.13 * (z - 0.5) - 0.10 * q.x + 0.05 * q.x.abs();
        let front = ss(0.02, 0.16, q.z); let side = ss(0.44, 0.60, q.x.abs()); d = smax(d, -(q.y - mix(-9.0, mix(edge, 0.06, side), front)).max(-9.0), 0.06);
        let fr = smax(ell(q, v(0., 0.34, -0.06), v(0.665, 0.68, 0.830)) + (st - 0.5) * 0.12, -(q.y - edge), 0.05); if q.z > 0.0 { d = smin(d, smax(fr, q.x.abs() - 0.58, 0.05), 0.04); }
        // вихор на макушке
        for (a, b, c, r) in [(v(0.05, 0.98, -0.40), v(0.10, 1.22, -0.50), v(0.24, 1.20, -0.58), 0.060f32), (v(0.0, 1.0, -0.36), v(-0.02, 1.20, -0.44), v(-0.14, 1.22, -0.50), 0.050), (v(0.10, 0.98, -0.30), v(0.20, 1.12, -0.30), v(0.32, 1.10, -0.32), 0.045), (v(-0.55, 0.60, -0.1), v(-0.70, 0.62, -0.1), v(-0.78, 0.48, -0.06), 0.040), (v(0.56, 0.55, -0.2), v(0.72, 0.56, -0.2), v(0.79, 0.40, -0.16), 0.040)] { d = smin(d, bez(q, a, b, c, r, 0.014) + (st - 0.5) * 0.03, 0.06); }
        d * 0.82
    }
    fn torso(&self, p: V3) -> f32 {
        let e = self.s.pelvis.l(p); let b = &self.b; let mut d = self.h.torso(p) - 0.024; let k = sat((0.14 - e.y) / 0.27); let an = e.x.atan2(e.z);
        let o = smax(oval(e, b.pelv + 0.022 + 0.026 * k + 0.006 * k * (an * 6.0).sin(), 0.118 + 0.026 * k + 0.006 * k * (an * 6.0).sin()), slab(e.y, -0.125, 0.14), 0.02); d = smin(d, o, 0.06); if d < 0.05 { let sp = self.s.spine.l(p); d -= 0.013 * soft(v(sp.x * 8.0, sp.y * 10.0 + sp.x.abs() * 5.0, sp.z * 7.0)); } smax(d, -(e.y + 0.125 - 0.025 * ss(0.10, 0.17, e.x.abs())), 0.010)
    }
    fn body(&self, p: V3) -> D {
        let s = &self.s; let b = &self.b; let bd = (p - s.spine.o - s.chest.y * 0.08).len() - 0.48; if bd > 0.25 { return D { d: bd, m: PJ }; } let mut r = D::new();
        let sp = s.spine.l(p); let c = s.chest.l(p); let e = s.pelvis.l(p); let n = s.neck.l(p); let base = self.torso(p); let vv = c.x.abs() - 0.62 * (c.y - 0.055).max(0.0);
        let mut d = smax(base, -cone(n, v(0., 0.0, 0.008), v(0., 0.16, 0.02), 0.058, 0.09), 0.012); if c.z > 0.0 { d = smax(d, -smax(vv, -(base + 0.05), 0.01), 0.008); d += 0.006 * line(sp.x - 0.013, 0.005) * ss(0.35, 0.28, sp.y); } r.add(d, PJ);
        if sp.z > 0.0 { let yy = (sp.y + 0.155).rem_euclid(0.105) - 0.0525; if sp.y > -0.20 && sp.y < 0.25 { r.add(smax(v(sp.x, yy, 0.0).len() - 0.0125, base - 0.007, 0.004), BUTT); } r.add(smax(base - 0.007, r2(c.x - 0.082, c.y + 0.030, 0.040, 0.046, 0.010), 0.005), PCK); r.add(smax(base - 0.010, r2(c.x - 0.082, c.y - 0.012, 0.041, 0.006, 0.002), 0.003), TRIM); }
        r.add(v(base - 0.001, e.y + 0.120 - 0.025 * ss(0.10, 0.17, e.x.abs()), 0.0).len() - 0.0065, TRIM);
        // отложной воротник
        let rr = (n.x * n.x + n.z * n.z).sqrt(); let ny = n.y + 0.35 * n.z.max(0.0); let co = smax((rr - 0.066 - 0.65 * (0.034 - ny).max(0.0)).abs() - 0.0075, slab(ny, -0.022, 0.036), 0.006); let nt = 0.004 + 0.9 * (0.030 - ny).max(0.0) * 0.45; let co = smax(co, -smax(n.x.abs() - nt, -n.z, 0.003), 0.004); r.add(co, COLL);
        for i in 0..2 { let f = s.farm[i].l(p); if (p - s.farm[i].o).len() - 0.37 > r.d { continue; } let u = 100 * i as u32; r.adds(sleeve(s, b, p, i, [0.058, 0.053, 0.056, 0.050], 0.90, 1.15), SLV + u, 0.028);
            r.add(smax(((f.x * f.x + f.z * f.z).sqrt() - 0.049).abs() - 0.007, slab(f.y, -b.farm * 0.925, -b.farm * 0.82), 0.005), TRIM); }
        r
    }
    fn legs(&self, p: V3) -> D {
        let s = &self.s; let b = &self.b; let mut r = D::new(); let bd = p.y - s.pelvis.o.y - 0.12; if bd > 0.2 { return D { d: bd, m: PLEG }; }
        let e = s.pelvis.l(p); r.add(ell(e, v(0., -0.03, -0.006), v(b.pelv + 0.004, 0.13, 0.112)) - 0.004, HIP);
        for i in 0..2 { let u = 100 * i as u32; let k = s.shin[i].l(p); let t = trouser(s, b, p, i, [0.080, 0.080, 0.066, 0.066, 0.062], 0.93, 1.15); r.adds(t, PLEG + u, 0.035);
            r.add(smax(((k.x * k.x + k.z * k.z).sqrt() - 0.066).abs() - 0.004, slab(k.y, -b.shin * 0.945, -b.shin * 0.875), 0.004), TRIM); r.add(cone(k, v(0., -b.shin * 0.75, 0.), v(0., -b.shin, 0.), 0.040, 0.034), SKIN);
            let q = s.foot[i].l(p); if (q - v(0., -0.03, 0.05)).len() - 0.20 > r.d { continue; }
            let ft = smin(ell(q, v(0., -0.045, 0.060), v(0.036, 0.028, 0.095)), ell(q, v(0., -0.030, -0.028), v(0.034, 0.042, 0.045)), 0.04); r.add(ft, SKIN);
            let mut sl = ell(q, v(0., -0.040, 0.085), v(0.058, 0.044, 0.105)); sl = smax(sl, -(q.z - 0.030 - 0.25 * (q.y + 0.03).max(0.0)), 0.012); sl = smax(sl, -(q.y + 0.070), 0.005); r.add(sl - 0.003 * noise(q * 60.0), SLIP + u);
            let rim = v((v(q.x / 0.052, (q.y + 0.040) / 0.044, 0.0).len() - 1.0) * 0.046, q.z - 0.030 - 0.25 * (q.y + 0.03).max(0.0), 0.0).len() - 0.011 - 0.006 * noise(q * 90.0); r.add(smax(rim, -(q.y + 0.064), 0.004), SFUR + u);
            r.add(smax(oval(v(q.x, 0.0, q.z - 0.045), 0.056, 0.138), slab(q.y, -0.086, -0.062), 0.006), SSOL + u); r.add(sph(q, v(0., 0.004, 0.112), 0.017) - 0.004 * noise(q * 150.0), POM); }
        r
    }
    fn teddy(&self, p: V3) -> D {
        let q = self.bear.l(p) / BEARK; let bd = (q - v(0., 0.045, 0.)).len() - 0.235; if bd > 0.12 { return D { d: bd * BEARK, m: BEAR }; } let mut r = D::new(); let m = q.mx();
        let mut d = ell(q, v(0., 0., 0.), v(0.074, 0.092, 0.064)); d = smin(d, ell(q, v(0., 0.138, 0.006), v(0.074, 0.068, 0.066)), 0.02); let ear = smax(ell(m, v(0.058, 0.196, 0.0), v(0.030, 0.030, 0.017)), -ell(m, v(0.058, 0.198, 0.018), v(0.017, 0.017, 0.010)), 0.006); d = smin(d, ear, 0.012);
        for i in 0..2 { d = smin(d, cone(q, v(SG[i] * 0.045, -0.070, 0.015), v(SG[i] * 0.082, -0.140, 0.055), 0.036, 0.032), 0.014); }
        // правая от зрителя лапа висит, левая поднята — за неё держат
        d = smin(d, cone(q, v(0.055, 0.060, 0.010), v(0.125, -0.010, 0.030), 0.028, 0.025), 0.014); let up = mix(1.0, 0.0, self.paw); d = smin(d, cone(q, v(-0.055, 0.060, 0.010), v(-0.125, 0.0 + 0.185 * up, 0.030 - 0.02 * up), 0.028, 0.024), 0.014);
        d -= 0.0055 * noise(q * 95.0) + 0.003 * noise(q * 40.0); r.add(d, BEAR); r.add(ell(q, v(0., 0.120, 0.062), v(0.034, 0.027, 0.026)) - 0.002 * noise(q * 90.0), BMUZ); r.add(ell(q, v(0., 0.132, 0.086), v(0.012, 0.009, 0.007)), BNOS); for sg in SG { r.add(ell(q, v(sg * 0.028, 0.156, 0.0635), v(0.0085, 0.0085, 0.006)), BNOS); }
        r.add(smax(ell(q, v(0.026, -0.030, 0.0), v(0.080, 0.098, 0.0695)), r2(q.x - 0.028, q.y + 0.030, 0.024, 0.021, 0.004).max(-q.z), 0.003), PATCH);
        for sg in SG { r.add(cone(q, v(0., 0.072, 0.066), v(sg * 0.040, 0.076 + sg * 0.006, 0.064), 0.006, 0.019), BOW); } r.add(sph(q, v(0., 0.072, 0.070), 0.010), BOW); r.d *= BEARK * 0.9; r
    }
}
fn stripe(u: f32) -> V3 { let x = (u / 0.066).rem_euclid(1.0); let blue = rgb(0x4a6c96); let cr = rgb(0xcac4b2); let c = cr.lerp(blue, ss(0.24, 0.27, x) * ss(0.76, 0.73, x)); c.lerp(rgb(0x7d3a38), ss(0.0, 0.02, x) * ss(0.075, 0.055, x)) }
impl Figure for S {
    fn map(&self, p: V3) -> D {
        let p = p / K; let q = self.hq(p); let k = HU * self.b.head; let mut r = face2(q, &self.f); r.d *= k; r.adds(neck2(&self.s, &self.b, p, 0.86, 0.0), SKIN, 0.03); r.add(self.hair(q) * k, HAIR2);
        r.join(self.body(p)); r.join(self.legs(p)); r.join(self.teddy(p)); for i in 0..2 { r.add(hand2(&self.s, i, p, self.curl[i], 0.92, 0.92), SKIN); } r.d *= K; r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let p = p / K; let i = (m / 100) as usize; let m = m % 100; let s = &self.s; let b = &self.b;
        match m {
            SKIN | EYE | TEETH | MOUTH => if m == SKIN && p.y < s.pelvis.o.y - 0.45 { skin_body(&self.f, s.foot[near_leg(s, p)].l(p)) } else { skin_at(s, b, &self.f, p, m) },
            HAIR2 => { let q = self.hq(p); let st = Self::hstr(q); Surf::new(rgb(0x76583a) * (0.30 + 1.30 * st)).spec(0.28 * (0.3 + st), 16.0) }
            PJ | PCK => { let sp = s.spine.l(p); let u = sp.x.atan2(sp.z + 0.02) * 0.165 + if m == PCK { 0.033 } else { 0.0 }; let n = s.neck.l(p); let rr = (n.x * n.x + n.z * n.z).sqrt(); if m == PJ && n.y > 0.0 && rr < 0.060 + 0.32 * n.y + 0.016 { return Surf::new(fab(rgb(0x34507a), sp, 0.6)); } Surf::new(fab(stripe(u + 0.033), sp, 0.7)).spec(0.03, 7.0) }
            SLV => { let u = arm_uv(s, b, p, i); Surf::new(fab(stripe(u.x.atan2(u.z) * 5.0 * 0.066 / TAU2), u + vs(i as f32), 0.7)).spec(0.03, 7.0) }
            PLEG => { let u = leg_uv(s, b, p, i); Surf::new(fab(stripe(u.x.atan2(u.z) * 6.0 * 0.066 / TAU2 + 0.02), u + vs(i as f32), 0.9)).spec(0.03, 7.0) }
            HIP => { let e = s.pelvis.l(p); Surf::new(fab(stripe(e.x.atan2(e.z) * 0.165), e, 0.8)).spec(0.03, 7.0) }
            TRIM | COLL => Surf::new(fab(rgb(0x34507a), s.chest.l(p), 0.6)).spec(0.04, 8.0), BUTT => Surf::new(rgb(0xd8d2c0)).spec(0.6, 26.0),
            SLIP => { let q = s.foot[i].l(p); let ch = line((q.x * 28.0).rem_euclid(1.0) - 0.5, 0.18).max(line((q.z * 28.0).rem_euclid(1.0) - 0.5, 0.18)); Surf::new(fab(rgb(0x7c2f2c).lerp(rgb(0x3a1d1e), ch * 0.5), q, 1.0)).spec(0.03, 7.0) }
            SFUR => Surf::new(rgb(0xb5a68c) * (0.5 + 0.8 * noise(s.foot[i].l(p) * 150.0))), POM => Surf::new(rgb(0xc9bda4) * (0.6 + 0.6 * noise(p * 150.0))), SSOL => Surf::new(rgb(0x4a4038)).spec(0.05, 8.0),
            BEAR | BMUZ => { let q = self.bear.l(p); let n = 0.62 + 0.62 * noise(q * 130.0); let c = if m == BEAR { let ear = q.mx() / BEARK - v(0.058, 0.198, 0.012); if ear.len() < 0.018 { rgb(0xb08a62) } else { rgb(0x8a5a30) } } else { rgb(0xc4a27a) }; Surf::new(c * n * (0.8 + 0.4 * fbm(q * 18.0, 2))).spec(0.02, 6.0) }
            BNOS => Surf::new(rgb(0x14100e)).spec(0.9, 40.0), BOW => Surf::new(fab(rgb(0x9a2a2c), self.bear.l(p), 0.6)).spec(0.10, 10.0),
            PATCH => { let q = self.bear.l(p) / BEARK; let e = r2(q.x - 0.028, q.y + 0.030, 0.024, 0.021, 0.004); let st = e > -0.006 && ((q.x + q.y) * 330.0).sin() > 0.0; let c = if st { rgb(0x2a221c) } else if (((q.x * 95.0).floor() + (q.y * 95.0).floor()) as i32).rem_euclid(2) == 0 { rgb(0x5f7a56) } else { rgb(0x9aa880) }; Surf::new(c).spec(0.03, 7.0) }
            _ => Surf::new(vs(0.3)),
        }
    }
}
/// мишка висит на лапе: точка хвата совпадает с кистью, центр тяжести под ней
fn hang(o: V3, yaw: f32, sx: f32, sz: f32) -> Bone { let g = v(-0.125, 0.180, 0.010) * BEARK; let mut b = Bone { o, ..Default::default() }.child(vs(0.0), sx, yaw, sz).child(vs(0.0), 0.0, 0.0, -0.52); let w = b.wd(g); b.o = o - w; b }
fn mk(f: f32, mode: Mode) -> Box<dyn Figure> {
    let g = Gait { step: 0.29, arms: 0.20, knee: 1.15, sway: 0.014, elbow: 0.55, lean: 0.03, hunch: 0.13, ab: 0.12, bob: 1.0, limp: 0.0, twist: 1.1 };
    let b = Body { sh: 0.150, chest: 0.146, depth: 0.106, waist: 0.138, pelv: 0.140, hip: 0.080, belly: 0.018, limb: 0.84, head: 1.20, neck: 0.098, thigh: 0.40, shin: 0.375, uarm: 0.262, farm: 0.232, torso: 0.475, ..Body::man() };
    let mut fc = F2 { wide: 1.02, len: 0.78, jaw: 0.80, chinw: 0.62, chinz: -0.05, bone: 0.80, chub: 1.02, hollow: 0.0, brow: 0.45, nose: 0.10, nosew: 0.76, nosel: 0.84, tip: 0.98, lips: 0.92, lipw: 0.70, lipc: -0.12, gy: -0.452, eye: 1.30, ex: 0.278, open: 1.20, tilt: 0.0, fear: 1.15, browk: 0.55, browy: 0.005, tired: 0.40, blush: 1.0, redn: 0.45, freck: 0.45, mouth: 0.12, fem: 0.35, ear: 1.05, neckr: 0.86,
        skin: rgb(0xd9b398), lip: rgb(0xa8665a), iris: rgb(0x4a5f78), browc: rgb(0x6a4c30), ..Default::default() };
    let mut curl = [0.45, 1.0]; let mut paw = 0.0;
    let (s, bear) = match mode {
        Mode::Bang(k) => { curl = [0.10, 0.70]; fc.mouth = 0.50; fc.fear = 1.45; fc.open = 1.36; paw = 1.0; let t = [1.0f32, 0.35, 1.0, 0.35][k]; let mut p = Pose::default(); p.lean = 0.07 + 0.02 * t; p.hunch = 0.10; p.hp = -0.22; p.hr = [0.05f32, 0.04, -0.05, -0.03][k]; p.hy = [-0.06f32, -0.03, 0.06, 0.03][k]; p.roll = -0.03 * t; p.twist = 0.06 * t;
            p.leg[0] = Leg { fl: 0.12, ab: 0.03, kn: 0.12, ft: 0.0, tw: 0.05 }; p.leg[1] = Leg { fl: -0.08, ab: 0.03, kn: 0.12, ft: 0.0, tw: 0.05 }; let mut s = skel(&b, &p);
            let h = [v(-0.20, 1.50, 0.40), v(-0.235, 1.56, 0.25), v(-0.15, 1.56, 0.40), v(-0.19, 1.62, 0.25)][k]; s.reach(0, h, v(-0.7, -1.0, -0.1), &b); s.hand[0] = palm(s.hand[0].o, 0, 0.12, -0.22 * (1.0 - t));
            // левой рукой прижимает мишку к груди
            let be = Bone { o: s.chest.w(v(0.075, -0.115, 0.205)), ..s.chest }.child(vs(0.0), -0.05, 0.10, -0.16); let w = be.w(v(0.03, -0.02, 0.085)); s.reach(1, w, v(1.0, -1.0, 0.0), &b); let y = -(s.chest.wd(v(-0.95, 0.20, 0.05)).norm()); let x = s.chest.z; let z = x.cross(y).norm(); s.hand[1] = Bone { o: s.hand[1].o, x, y, z }; (s, be) }
        _ => { let mut p = if mode == Mode::Face { let mut p = Pose::default(); p.lean = 0.02; p.hunch = 0.08; p.hp = -0.03; p.hr = 0.06; p.arm = [Arm { fl: 0.05, ab: 0.10, tw: 0.0, el: 0.3, wr: 0.1 }; 2]; p } else { let mut p = walk(f, &g); p.hp += 0.02 * (tau(f) * 2.0).cos(); p.hy = 0.10 * tau(f).sin(); p.hr = 0.04 * tau(f).cos(); p };
            p.arm[0].fl += 0.20; p.arm[0].el += 0.45; p.arm[1].fl = 0.10 + 0.08 * (tau(f) + PI * 0.5 + 1.57).cos(); p.arm[1].ab = 0.36; p.arm[1].el = 0.28; let s = skel(&b, &p); let o = s.hand[1].w(v(0.0, -0.075, 0.008)); (s, hang(o, 0.20, 0.17 * (tau(f) + 0.7).cos(), 0.07 * (tau(f) - 0.6).sin())) }
    };
    fc.dbl = mode == Mode::Dbl; let h = Human::new(b, s); Box::new(S { b, s, h, f: fc, curl, bear, paw })
}
fn main() { let hc: V3 = v(0.0, 1.10, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.288, 0.95, 384, 384) };
    run("malchik_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, Mode::Dbl)) }]); }
