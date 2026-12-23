//! Курьер, 25 лет: ярко-жёлтая дождевая куртка, капюшон, квадратный термокороб за спиной, тёмные штаны, кроссовки.
use art::prelude::*;
#[path = "../shared/hum3.rs"] mod hum3; use hum3::*;
const COAT: u32 = 50; const STRAP: u32 = 51; const BOX: u32 = 52; const LID: u32 = 53; const REFL: u32 = 54; const SNAP: u32 = 55; const CORD: u32 = 56; const LIN: u32 = 57; const TRIM: u32 = 58;
struct K { h: Human, fx: Fx, f: f32, sway: V3, bang: bool, still: bool }
const HEM: f32 = 0.25;
fn strapx(y: f32) -> f32 { 0.098 + 0.040 * ss(0.10, -0.16, y) }
impl K {
    /// капюшон (единицы головы) — оболочка с овальным вырезом
    fn hood(&self, q: V3) -> (f32, f32) {
        let b = q.len() - 1.55; if b > 0.5 { return (b, b); } let an = q.x.atan2(q.y + 0.1);
        let y = q.y - 0.10 * ss(0.3, -0.5, q.z) * ss(0.2, 0.9, q.y); // чуть заострён к затылку
        let rip = 0.5 + 0.5 * (an * 17.0 + 3.0 * noise(v(an * 2.0, 1.0, 4.0))).sin(); let out = ell(v(q.x, y, q.z), v(0., 0.14, -0.12), v(0.835, 0.985, 0.98)) - 0.045 * (noise(q * 2.4 + vs(3.0)) - 0.5) - 0.030 * fold(q * 0.12, v(40., 60., -45.), 3.0) * ss(0.35, -0.3, q.z) - 0.028 * fold(q * 0.12, v(25., 95., 20.), 5.0) * ss(-0.1, -0.7, q.y);
        let e = ell2(q.x, q.y + 0.11, 0.575, 0.880); let edge = ss(0.16, 0.02, e.abs()) * ss(0.1, 0.4, q.z); let out = out - 0.040 * edge - 0.016 * rip * ss(0.35, 0.05, e.abs()) * ss(0.1, 0.4, q.z);
        let inn = ell(q, v(0., 0.12, -0.08), v(0.735, 0.880, 0.900)); let op = e.max(0.05 - q.z); let mut d = smax(out, -inn, 0.03); d = smax(d, -op, 0.035); (d * 0.75, inn)
    }
    fn body(&self, p: V3) -> D {
        let h = &self.h; let mut r = D::new(); let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let k = Coat { th: 0.027, hem: HEM, flare: 0.040, sway: self.sway, amp: 1.0, legs: 0.030, seed: 7.0 };
        let mut d = coat(h, p, &k); let ax = c.x.abs(); let mut strap = false; let zb = mid(c, e).1;
        if d < 0.08 {
            if zb > 0.0 { let fl = (e.x - 0.012 * (0.1 - e.y).max(0.0)).abs() - 0.024; d -= 0.006 * ss(0.003, -0.003, fl); // планка
                let po = bx(v(e.x.abs(), e.y, 0.0), v(0.115, -0.095, 0.0), v(0.052, 0.062, 0.02), 0.010); let fp = bx(v(e.x.abs(), e.y + 0.10 * (e.x.abs() - 0.115), 0.0), v(0.115, -0.045, 0.0), v(0.058, 0.022, 0.02), 0.006); d -= 0.005 * ss(0.004, -0.004, po) + 0.007 * ss(0.003, -0.003, fp);
                let yk = c.y - 0.075 - 0.02 * ax / 0.15; d -= 0.004 * ss(-0.004, 0.004, yk); }
            let st = (ax - strapx(c.y)).abs() - 0.021; if (c.z > 0.0 && c.y > -0.17 || c.y > 0.10) && c.y < 0.30 && st < 0.01 { d -= 0.009 * ss(0.004, -0.003, st); strap = st < 0.0; }
        }
        r.add(d * 0.92, if strap { STRAP } else { COAT });
        for i in 0..2 { if near(p, h.s.farm[i].o, 0.38, r.d) { let mut s = sleeve(h, i, p, 0.024, 1.00, 1.05, 1.15); let f = h.s.farm[i].l(p); s -= 0.004 * ss(0.004, -0.004, (f.y + h.b.farm * 0.90).abs() - 0.016); r.adds(s, COAT, 0.030); } }
        r
    }
    fn bag(&self, p: V3) -> D {
        let c = self.h.s.chest.l(p); let q = (c - v(0.0, 0.010, -0.335)).rotx(-0.10 + 0.012 * (ph(self.f) * 2.0).sin()); let bd = q.len() - 0.40; if bd > 0.15 { return D { d: bd, m: BOX }; } let mut r = D::new();
        let bul = 0.006 * (1.0 - (q.y / 0.22) * (q.y / 0.22)).max(0.0); let d = bx(q, vs(0.0), v(0.222 + bul, 0.228, 0.172 + bul), 0.022); let lid = 0.004 * ss(-0.003, 0.003, q.y - 0.150); r.add(d - lid, if q.y > 0.150 { LID } else { BOX });
        let m = q.abs(); let ed = |a: f32, b: f32| (a * a + b * b).sqrt() - 0.0075; let pi = ed(m.x - 0.216, m.z - 0.166).max(m.y - 0.215).min(ed(m.x - 0.216, m.y - 0.222).max(m.z - 0.16)).min(ed(m.z - 0.166, m.y - 0.222).max(m.x - 0.21)); r.add(pi, TRIM); // кант
        let s = (q.y + 0.045).abs() - 0.020; r.add((d - 0.003).max(s), REFL); r.add(bez(q, v(-0.06, 0.232, 0.0), v(0.0, 0.30, 0.0), v(0.06, 0.232, 0.0), 0.009, 0.009), TRIM);
        r.add((d - 0.012).max((q.x.abs() - 0.10).abs() - 0.015).max(-(q.y - 0.02)).max(q.y - 0.17).max(q.z + 0.05), STRAP); r
    }
}
impl Figure for K {
    fn map(&self, p: V3) -> D {
        let h = &self.h; let hq = h.hq(p); let hk = HU * h.b.head; let mut r = D::new(); let n = h.s.neck.l(p);
        if near(p, h.s.head.o, 0.27, 1e9) { r = head3(h, &self.fx, p); let ha = Hair { k: HK::Messy, bang: 0.42, vol: 0.02, ..Default::default() }; if hq.z > 0.0 { r.add(hair(hq, &ha, &h.f) * hk * 0.8, HAIR); }
            let (ho, inn) = self.hood(hq); let mut hd = ho * hk; let co = smax(cone(n, v(0., -0.07, 0.004), v(0., 0.075, -0.002), 0.112, 0.092), -cone(n, v(0., -0.02, 0.010), v(0., 0.12, 0.012), 0.072, 0.080), 0.008); hd = smin(hd, co, 0.035); if h.f.mouth > 0.3 { hd = smax(hd, -ell(hq, v(0., -0.92, 0.42), v(0.42, 0.52, 0.62)) * hk, 0.010); } r.add(hd, if inn < 0.02 && hq.z > -0.2 { LIN } else { COAT }); }
        else { r.add((p - h.s.head.o).len() - 0.22, COAT); }
        if near(p, h.s.spine.o, 0.62, r.d) { let b = self.body(p); r.adds(b.d, b.m, 0.018); }
        if near(p, h.s.neck.o, 0.32, r.d) { for i in 0..2 { let s = SG[i]; let sw = 0.012 * (ph(self.f) * 2.0 + s).sin(); let c = h.s.chest.l(p); let a = v(s * 0.042, 0.215, 0.110); let e = v(s * 0.052 + sw, 0.075, 0.152 + h.b.depth * 0.0); r.add(cap(c, a, e, 0.0042), CORD); r.add(cap(c, e, e + v(sw * 0.3, -0.022, 0.0), 0.0075), SNAP); } }
        r.join(self.bag(p));
        if p.y < h.s.pelvis.o.y + 0.15 { r.add(pants(h, p, 0.010, 0.97, 1.15, 1.0), BOT); r.join(shoes(h, p, 1, 0.0)); } else { r.add(p.y - h.s.pelvis.o.y - 0.10, BOT); }
        for i in 0..2 { if near(p, h.s.hand[i].o, 0.22, r.d) { r.add(wrist(h, i, p), SKIN); let q = h.s.hand[i].l(p); r.add(if self.bang { bang_hand(q, self.f, i, 1.0) } else if i == 1 && !self.still { fist(q, SG[i], 0.98) } else { hand(q, SG[i], h.curl, 1.0, 0.98) }, SKIN); } }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let h = &self.h; let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let hq = h.hq(p);
        match m {
            SKIN | EYE | TEETH | MOUTH => skin3(h, &self.fx, p, m), HAIR => { let mut s = hair3_surf(hq.x * 9.0 + hq.y * 3.0, hq.y * 1.5, rgb(0x2b1c12), 0.0, 3.0); s.spec = 0.15; s }
            COAT | LIN => { let mut q = c; let mut hemk = ss(-0.10, -HEM, e.y) * 0.5; let mut cuff = false; if hq.y > -0.9 { q = hq * 0.12; } else { for i in 0..2 { let u = h.s.uarm[i].l(p); let f = h.s.farm[i].l(p); if f.y < 0.03 && f.y > -h.b.farm * 1.04 && (f.x * f.x + f.z * f.z).sqrt() < 0.075 { q = f; cuff = (f.y + h.b.farm * 0.865).abs() < 0.0035; hemk = ss(-0.6, -1.0, f.y / h.b.farm) * 0.45; } else if u.y < 0.0 && u.y > -h.b.uarm * 1.08 && (u.x * u.x + u.z * u.z).sqrt() < 0.085 { q = u; } } }
                let mut a = cloth(q, rgb(0xd8a010), 0.30); a = a.lerp(rgb(0x4a3a1c), hemk * ss(0.35, 0.7, fbm(q * 9.0, 3))); let mut sp = 0.30;
                if hq.y > -0.9 { let e2 = ell2(hq.x, hq.y + 0.11, 0.575, 0.880); let k = ss(0.022, 0.010, (e2 - 0.17).abs()) * ss(0.0, 0.2, hq.z) + ss(0.020, 0.008, (hq.x.abs() - 0.30).abs()) * ss(0.35, 0.25, hq.z); a = a * (1.0 - 0.5 * sat(k)); }
                if m == LIN { a = rgb(0x6f540e); sp = 0.05; } else { if cuff { a = a * 0.55; } let drop = ss(0.80, 0.86, noise(q * 120.0)); sp += 0.5 * drop;
                    if hq.y < -0.9 && q == c { let li = |x: f32| ss(0.0035, 0.0015, x.abs()); let mut k = 0.0f32; if mid(c, e).1 > 0.0 { let ex = e.x - 0.012 * (0.1 - e.y).max(0.0); k = k.max(li(ex.abs() - 0.0255)); if c.y < 0.18 { k = k.max(li(c.y - 0.075 - 0.02 * c.x.abs() / 0.15) * ss(0.02, 0.03, ex.abs())); }
                            let po = bx(v(e.x.abs(), e.y, 0.0), v(0.115, -0.095, 0.0), v(0.052, 0.062, 0.02), 0.010); let fp = bx(v(e.x.abs(), e.y + 0.10 * (e.x.abs() - 0.115), 0.0), v(0.115, -0.045, 0.0), v(0.058, 0.022, 0.02), 0.006); k = k.max(li(fp)); if fp > 0.0 { k = k.max(li(po)); }
                            let sy = ((e.y * 9.0 + 20.0).fract() - 0.5) / 9.0; if v(ex, sy, 0.0).len() < 0.0085 || v(e.x.abs() - 0.115, e.y + 0.056, 0.0).len() < 0.007 { return Surf::new(rgb(0x5a5548)).spec(0.9, 40.0); } }
                        k = k.max(li(e.y + HEM - 0.022)); a = a * (1.0 - 0.55 * k); if (e.y + HEM - 0.075).abs() < 0.013 { return Surf::new(rgb(0xb9bcb4) * (0.8 + 0.2 * noise(q * 60.0))).spec(0.8, 14.0); } } }
                Surf::new(a).spec(sp, 24.0) }
            STRAP => Surf::new(rgb(0x1c1e20) * (0.8 + 0.4 * noise(p * 200.0))).spec(0.06, 9.0),
            BOX | LID => { let q = (c - v(0.0, 0.010, -0.335)).rotx(-0.10 + 0.012 * (ph(self.f) * 2.0).sin()); let wear = ss(0.55, 0.8, fbm(q * 14.0, 3)); let mut a = rgb(if m == LID { 0x2b3638 } else { 0x33403f }) * (0.90 + 0.2 * fbm(q * 5.0, 2)); a = a.lerp(rgb(0x5a564c), wear * 0.22); if (q.y - 0.150).abs() < 0.0045 { a = rgb(0x0e1011); } if q.y < -0.15 { a = a.lerp(rgb(0x2a241c), 0.6 * ss(0.35, 0.7, fbm(q * 11.0, 3))); } Surf::new(a).spec(0.08, 12.0) }
            TRIM => Surf::new(rgb(0x16191b)).spec(0.3, 20.0), REFL => Surf::new(rgb(0xb4b8b2) * (0.75 + 0.3 * fbm(p * 20.0, 2))).spec(0.8, 14.0), CORD => Surf::new(rgb(0x3a3422)).spec(0.05, 8.0), SNAP => Surf::new(rgb(0x2a2a28)).spec(0.8, 40.0),
            BOT => { let mut q = c; for i in 0..2 { let u = h.s.thigh[i].l(p); let k = h.s.shin[i].l(p); if k.y < 0.0 && (k.x * k.x + k.z * k.z).sqrt() < 0.10 { q = k; } else if (u.x * u.x + u.z * u.z).sqrt() < 0.10 { q = u; } } Surf::new(cloth(q, rgb(0x262a31), 0.7).lerp(rgb(0x3a3022), 0.35 * ss(0.30, 0.08, p.y))).spec(0.05, 8.0) }
            SHOE => { let mut a = rgb(0x8d9090); for i in 0..2 { let q = h.s.foot[i].l(p); if q.len() < 0.24 { let toe = ss(0.118, 0.126, q.z) + ss(-0.035, -0.045, q.z); a = a.lerp(rgb(0x3c4246), sat(toe)); let side = ((q.z * 26.0 + q.y * 14.0).fract() - 0.5).abs(); if q.x.abs() > 0.030 && q.z > 0.015 && q.z < 0.09 && side < 0.13 { a = rgb(0xa8641c); } if q.x.abs() < 0.024 && q.y > -0.03 && q.z > 0.02 && q.z < 0.115 { a = rgb(if ((q.z * 70.0).fract() - 0.5).abs() < 0.22 { 0xc4c4bc } else { 0x4a5054 }); } a = a * (0.75 + 0.35 * fbm(q * 22.0, 3)); } } Surf::new(a).spec(0.12, 12.0) }
            SOLE => Surf::new(rgb(0xb7b4aa) * (0.6 + 0.4 * fbm(p * 16.0, 3))).spec(0.12, 10.0), _ => { let _ = n; Surf::new(vs(0.3)) }
        }
    }
}
fn mk(f: f32, k: u32) -> Box<dyn Figure> {
    let mut b = Body::man(); b.waist = 0.130; b.limb = 0.94; b.head = 0.98;
    let g = Gait { step: 0.42, arms: 0.46, knee: 1.15, sway: 0.014, elbow: 0.55, lean: 0.11, hunch: 0.10, ab: 0.10, bob: 1.0, limp: 0.0, twist: 1.0 };
    let bangk = k == 2; let still = k >= 3;
    let mut s = if bangk { bang(&b, f, 1.50, 0.17, 0.12) } else if still { let mut p = Pose::default(); p.arm = [Arm { ab: 0.10, el: 0.2, ..Default::default() }; 2]; p.hunch = 0.05; skel(&b, &p) } else { let mut p = walk(f, &g); p.hp += 0.02; skel(&b, &p) };
    let mut h = Human::new(b, s); if !bangk && !still { let c = s.chest; let y = 0.015; let t = torso_front(&h, strapx(y) + 0.012, y, 0.040); let w = c.w(t + v(0.022, -0.066, 0.016)); s.reach(1, w, c.wd(v(0.70, -0.9, -0.30)), &b); let o = s.hand[1].o; s.hand[1] = hand_at(o, c.wd(v(-0.42, 0.85, 0.05)), c.wd(v(-0.55, -0.15, -0.85)), 1.0); h.s = s; }
    h.f = Face { wide: 0.95, jaw: 0.94, chin: 0.95, cheek: 1.0, brow: 0.85, nose: 0.92, nosew: 0.95, lips: 1.05, eye: 1.10, open: 1.22, age: 0.06, mouth: 0.16, smile: -0.2, skin: rgb(0xc79a7c), lip: rgb(0x99594c), iris: rgb(0x3f4a48), browc: rgb(0x1f1510), browk: 1.05, tired: 0.75, stubble: 0.18, ..Default::default() };
    h.curl = 0.55; let mut fx = Fx { fear: 0.85, red: 0.45, adam: 1.0, ..Default::default() };
    match k { 1 | 4 => { fx.dbl = true; fx.fear = -0.2; h.f.mouth = 0.0; h.f.tired = 1.0; } 2 => { h.f.mouth = 0.95; fx.fear = 1.15; h.f.open = 1.55; } 3 => { h.f.mouth = 0.0; h.f.smile = 0.0; fx.fear = 0.45; h.f.open = 1.05; } _ => {} }
    let sway = v(0.026 * (ph(f) + 0.5).sin(), 0., -0.012 + 0.016 * (ph(f) * 2.0 + 0.4).sin()); Box::new(K { h, fx, f, sway: if bangk || still { vs(0.0) } else { sway }, bang: bangk, still })
}
fn main() { let hc: V3 = v(0.0, 1.655, 0.0) + v(0.0, -0.02, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("kurier_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, 1)) }]); }
