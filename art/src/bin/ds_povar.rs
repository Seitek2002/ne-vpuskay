//! Повар, 40 лет: белый двубортный китель, высокий колпак, большой живот, фартук в пятнах, усы, закатанные рукава.
use art::prelude::*;
#[path = "../shared/hum3.rs"] mod hum3; use hum3::*;
const KIT: u32 = 50; const TOQ: u32 = 51; const APR: u32 = 52; const BUT: u32 = 53; const SCARF: u32 = 54; const TAPE: u32 = 55; const TOW: u32 = 56; const COLL: u32 = 57;
struct C { h: Human, fx: Fx, f: f32, sway: V3, bang: bool, flop: V3, btn: Vec<V3>, knot: V3, bz: f32, hl: Hull }
const AH: f32 = 0.47;
impl C {
    fn toque(&self, q: V3) -> f32 {
        let b = (q - v(0., 1.35, -0.1)).len() - 1.35; if b > 0.4 { return b; } let k = ss(0.75, 2.2, q.y); let q = v(q.x - self.flop.x * k * k, q.y + 0.10 * (q.z + 0.1) - 0.02, q.z + self.flop.z * k * k + 0.10 * k); let an = q.x.atan2(q.z + 0.12);
        let band = { let l = (v(q.x / 0.715, 0.0, (q.z + 0.12) / 0.850).len() - 1.0) * 0.715; smax(l, (q.y - 0.72).abs() - 0.22, 0.05) };
        let pl = 0.5 + 0.5 * (an * 15.0 + 1.2 * noise(v(an.sin() * 2.0, q.y, an.cos() * 2.0 + 5.0))).sin(); let up = { let rr = mix(0.70, 0.86, ss(0.90, 1.70, q.y)); let l = (v(q.x / rr, 0.0, (q.z + 0.12) / (rr * 1.12)).len() - 1.0) * rr; smax(l, (q.y - 1.50).abs() - 0.72, 0.42) };
        let up = up - 0.045 * pl * ss(2.20, 1.6, q.y) * ss(0.85, 1.05, q.y) - 0.10 * (noise(v(q.x * 2.2 + 4.0, q.y * 2.0, q.z * 2.2)) - 0.5) * ss(1.1, 1.7, q.y) - 0.04 * fold(q * 0.12, v(30., 40., 45.), 1.0) * ss(1.4, 1.8, q.y);
        smin(band - 0.012, up, 0.06) * 0.80
    }
    fn body(&self, p: V3) -> D {
        let h = &self.h; let mut r = D::new(); let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let k = Coat { th: 0.015, hem: 0.10, flare: 0.012, sway: vs(0.0), amp: 0.8, legs: 0.0, seed: 5.0 }; let mut d = coat(h, p, &k);
        if d < 0.06 && c.z > 0.0 { let ov = c.x - mix(-0.075, -0.050, ss(0.16, -0.1, c.y)) ; d -= 0.005 * ss(-0.002, 0.003, ov); } r.add(d, KIT);
        for i in 0..2 { if near(p, h.s.farm[i].o, 0.38, r.d) { let mut s = sleeve(h, i, p, 0.017, 0.24, 1.6, 1.0); let f = h.s.farm[i].l(p); let l = h.b.limb; for (y, t) in [(0.225f32, 0.0135f32), (0.165, 0.0125)] { let q = v(f.x, f.y + h.b.farm * y, f.z); let a = (f.x * f.x + f.z * f.z).sqrt() - 0.040 * l - 0.016 - 0.003 * (f.x.atan2(f.z) * 3.0 + 9.0 * y).sin(); s = smin(s, (a * a + q.y * q.y * 0.55).sqrt() - t, 0.006); } r.adds(s, KIT, 0.026);
            r.add(cone3(f, vs(0.0), v(0., -h.b.farm, 0.), 0.042 * l, 0.041 * l, 0.028 * l), SKIN); } }
        // фартук: полотнище спереди
        let ap = coat(h, p, &Coat { th: 0.034, hem: AH, flare: 0.024, sway: self.sway, amp: 0.8, legs: 0.036, seed: 15.0 }); if ap < 0.12 { let an = e.x.atan2(e.z + 0.02).abs(); let topy = 0.088 + 0.020 * ss(0.12, 0.0, e.x.abs()); let sh = smax(ap, -(ap + 0.010), 0.004); let cut = ((an - 1.30 + 0.30 * ss(-0.1, -AH, e.y)) * 0.17).max(e.y - topy); r.add(smax(sh, cut, 0.006) * 0.88, APR);
            let wa = (ap - 0.004).max(-(ap + 0.012)); let y = e.y - topy + 0.012; r.add(smax(wa, y.abs() - 0.013, 0.004) * 0.9, TAPE);
            // полотенце, заткнутое за тесёмку: ложится поверх фартука
            if e.z > 0.0 { let k = sat((0.10 - e.y) / 0.30); let tx = e.x - 0.128 - self.sway.x * 1.6 * k; let wd = 0.026 + 0.022 * k; let fl = 0.006 * (tx * 130.0 + 1.0).sin() * (0.3 + k); let la = (ap - 0.017 - fl).max(-(ap + 0.004)); let cu = (tx.abs() - wd).max(-(e.y + 0.185 + 0.15 * tx)).max(e.y - 0.112); r.add(smax(la, cu, 0.006) * 0.75, TOW); }
        } else { r.add(ap - 0.06, APR); }
        // бант сзади
        if near(p, h.s.pelvis.w(v(0., 0.03, -0.20)), 0.20, r.d) { let q = e - v(0.0, 0.086, self.bz); let m = q.mx(); let sw = self.sway.x * 0.8; r.add(sph(q, vs(0.0), 0.015), TAPE); r.add(torus(v(m.x - 0.034, m.z, m.y - 0.004).rotz(-0.35), vs(0.0), 0.024, 0.0075), TAPE); r.add(bez(q, vs(0.0), v(0.028, -0.06, -0.012), v(0.040 + sw, -0.150, 0.0), 0.0075, 0.0065), TAPE); r.add(bez(q, vs(0.0), v(-0.022, -0.05, -0.012), v(-0.030 + sw, -0.125, 0.0), 0.0075, 0.0065), TAPE); }
        r
    }
}
impl C {
    fn part(&self, g: usize, p: V3) -> D {
        let h = &self.h; let mut r = D::new(); let n = h.s.neck.l(p);
        match g {
            G_HEAD => { let hq = h.hq(p); let hk = HU * h.b.head;
            { r = head3(h, &self.fx, p); let ha = Hair { k: HK::Short, bang: 0.0, vol: -0.01, ..Default::default() }; if hq.y < 0.6 { r.add(hair(hq, &ha, &h.f) * hk * 0.8, HAIR); } r.add(if self.fx.dbl { mous(hq - v(0., 0.075, 0.01), 1.45, -0.15, 0.85) } else { mous(hq, 1.15, -0.015, 1.25) } * hk, BEARD); r.add(self.toque(hq) * hk, TOQ); } }
            G_BODY => { r.join(self.body(p)); let c = h.s.chest.l(p); if c.z > 0.0 && c.y > -0.22 { for w in &self.btn { let q = c - *w; r.add(ell(q, vs(0.0), v(0.0125, 0.0125, 0.0085)), BUT); } } 
        if n.len() < 0.32 { let l = (n.x * n.x + (n.z + 0.006) * (n.z + 0.006)).sqrt(); let q = v(n.x, n.y - 0.006 + 0.30 * n.z.max(0.0), n.z); r.adds(smax((l - 0.090 - 0.30 * ss(-0.02, 0.05, n.z) * (0.01 - q.y).max(0.0)).abs() - 0.007 - 0.004 * ss(0.0, -0.03, n.z), (q.y + 0.004 * ss(0.0, -0.03, n.z)).abs() - 0.026, 0.008) * 0.85, COLL, 0.014);
            // шейный платок
            let y = n.y - 0.050 + 0.42 * n.z.max(0.0); let a = l - 0.074; r.add(((a * a + y * y * 0.35).sqrt() - 0.0135 - 0.004 * (n.x.atan2(n.z) * 9.0 + n.y * 90.0).sin()) * 0.8, SCARF); let k = h.s.chest.l(p) - self.knot; r.add(ell(k, vs(0.0), v(0.019, 0.016, 0.014)), SCARF); let m = k; let m = v(m.x, m.y, m.z * 1.7); r.add(cone(m, vs(0.0), v(0.036, -0.046, 0.020), 0.006, 0.018) * 0.6, SCARF); r.add(cone(m, vs(0.0), v(-0.026, -0.056, 0.020), 0.006, 0.017) * 0.6, SCARF); }
            }
            G_LEGS => { r.add(pants(h, p, 0.016, 0.98, 1.5, 1.1), BOT); r.join(shoes(h, p, 2, 0.0)); }
            G_HANDS => { for i in 0..2 { if near(p, h.s.hand[i].o, 0.23, r.d) { r.add(wrist(h, i, p), SKIN); let q = h.s.hand[i].l(p); r.add(if self.bang { bang_hand(q, self.f, i, 1.10) } else { hand(q, SG[i], h.curl, 0.95, 1.10) }, SKIN); } } }
            _ => {}
        }
        r
    }
}
impl Figure for C {
    fn map(&self, p: V3) -> D { self.hl.map(p, |i, p| self.part(i, p)) }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let h = &self.h; let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let hq = h.hq(p); let li = |x: f32| ss(0.0036, 0.0014, x.abs());
        match m {
            SKIN | EYE | TEETH | MOUTH => { let mut s = skin3(h, &self.fx, p, m); if m == SKIN && hq.len() > 1.8 { for i in 0..2 { let f = h.s.farm[i].l(p); if f.y < 0.0 && f.y > -h.b.farm { let hr = ss(0.62, 0.78, noise(v(f.x * 160.0, f.y * 40.0, f.z * 160.0))) * ss(0.0, 0.02, f.x * SG[i]); s.alb = s.alb.lerp(rgb(0x3a2a20), 0.45 * hr); } } } s }
            HAIR => { let mut s = hair3_surf(hq.x * 9.0 + hq.z * 9.0, hq.y * 3.0, rgb(0x1f1612), 0.12, 3.0); s.spec = 0.1; s } BEARD => { let s = noise(v(hq.x.abs() * 24.0 - hq.y * 30.0, hq.y * 9.0, 2.0)); Surf::new(rgb(0x2a1a10) * (0.55 + 0.9 * s)).spec(0.16, 14.0) }
            TOQ => { let an = hq.x.atan2(hq.z + 0.12); let mut a = cloth(hq * 0.12, rgb(0xc2bfb2), 0.30); a = a.lerp(rgb(0x8a7a58), 0.30 * ss(0.55, 0.8, fbm(hq * 2.0, 3))); let k = (ss(0.030, 0.012, (hq.y + 0.10 * (hq.z + 0.1) - 0.93).abs())).max(0.45 * ss(-0.75, -1.0, (an * 15.0).sin()) * ss(0.92, 1.0, hq.y) * ss(1.8, 1.4, hq.y)); a = a.lerp(rgb(0x6f5a3a), 0.4 * ss(0.62, 0.45, hq.y)); Surf::new(a * (1.0 - 0.45 * k)).spec(0.03, 8.0) }
            KIT | COLL => { let mut q = c; let mut k = 0.0f32; let mut arm = false; for i in 0..2 { let u = h.s.uarm[i].l(p); let f = h.s.farm[i].l(p); if f.y < 0.02 && f.y > -h.b.farm * 1.04 && (f.x * f.x + f.z * f.z).sqrt() < 0.095 { q = f; arm = true; } else if u.y < 0.0 && u.y > -h.b.uarm * 1.08 && (u.x * u.x + u.z * u.z).sqrt() < 0.085 { q = u; arm = true; } }
                let mut a = cloth(q, rgb(0xbdbbb0), 0.35); a = a.lerp(rgb(0x7d6a48), 0.45 * ss(0.56, 0.80, fbm(q * 7.0 + vs(2.0), 3))); if !arm && c.z > 0.0 { let ov = c.x - mix(-0.075, -0.050, ss(0.16, -0.1, c.y)); k = k.max(li(ov)); } if !arm && c.z < 0.0 { k = k.max(li(c.y - 0.10) * 0.8); } Surf::new(a * (1.0 - 0.5 * k)).spec(0.03, 8.0) }
            APR => { let mut a = cloth(e, rgb(0x8f8b7e), 0.45); let q = v(e.x * 1.0, e.y, 0.3);
                // пятна: томат, соус, мука; брызги и потёки от вытертых рук
                let st = |c: V3, r: f32, s: f32| { let d = v(q.x - c.x, (q.y - c.y) * if q.y < c.y { 0.62 } else { 1.0 }, 0.0).len() + 0.030 * (fbm(v(q.x * 26.0 + s, q.y * 26.0, s), 3) - 0.5) * 2.0; ss(r, r * 0.55, d) };
                let t1 = st(v(-0.055, -0.045, 0.), 0.052, 1.0).max(st(v(0.090, -0.20, 0.), 0.036, 5.0)).max(st(v(-0.10, -0.24, 0.), 0.022, 8.0)); let t2 = st(v(0.070, -0.02, 0.), 0.045, 11.0).max(st(v(-0.02, -0.30, 0.), 0.05, 14.0)); let sp = ss(0.74, 0.80, noise(q * 46.0 + vs(7.0))) * ss(0.45, 0.6, noise(q * 9.0));
                a = a.lerp(rgb(0x55200f), 0.88 * t1).lerp(rgb(0x4e3512), 0.80 * t2).lerp(rgb(0x3e1c0e), 0.8 * sp); let k = li(e.y + AH - 0.020).max({ let po = bx(v(e.x, e.y, 0.0), v(0.0, -0.13, 0.0), v(0.085, 0.060, 0.02), 0.008); li(po) }); a = a.lerp(rgb(0x3a3226), 0.35 * ss(-0.30, -AH, e.y) * ss(0.3, 0.7, fbm(e * 9.0, 3))); Surf::new(a * (1.0 - 0.5 * k)).spec(0.04, 9.0) }
            TAPE => Surf::new(cloth(e, rgb(0x77736a), 0.4)).spec(0.03, 8.0), BUT => Surf::new(rgb(0x17181a)).spec(0.9, 40.0), SCARF => Surf::new(cloth(c, rgb(0x7c1d1a), 0.3) * (0.8 + 0.3 * noise(p * 60.0))).spec(0.05, 8.0),
            TOW => { let y = e.y + 0.15 * (e.x - 0.128); let s = ss(0.004, 0.002, (y + 0.120).abs() - 0.006).max(ss(0.004, 0.002, (y + 0.142).abs() - 0.003)); Surf::new(cloth(e, rgb(0xaaa391), 0.5).lerp(rgb(0x7c2a20), s)).spec(0.02, 6.0) }
            BOT => { let mut q = c; for i in 0..2 { let u = h.s.thigh[i].l(p); let k = h.s.shin[i].l(p); if k.y < 0.0 && (k.x * k.x + k.z * k.z).sqrt() < 0.12 { q = k; } else if (u.x * u.x + u.z * u.z).sqrt() < 0.12 { q = u; } } let an = q.x.atan2(q.z); let g = |x: f32| if x.rem_euclid(1.0) < 0.5 { 1.0f32 } else { 0.0 }; let ch = 0.55 + 0.45 * (g(an * 3.0) + g(q.y * 26.0)) ; Surf::new(cloth(q, rgb(0x4a4c4e), 0.6) * ch).spec(0.03, 7.0) }
            SHOE => Surf::new(rgb(0x191a1b)).spec(0.45, 22.0), SOLE => Surf::new(rgb(0x3a3834)).spec(0.08, 8.0), _ => Surf::new(vs(0.3)),
        }
    }
}
fn mk(f: f32, k: u32) -> Box<dyn Figure> {
    let mut b = Body::man().scale(0.985); b.chest = 0.176; b.depth = 0.130; b.waist = 0.212; b.belly = 0.104; b.pelv = 0.172; b.sh = 0.184; b.limb = 1.13; b.neck = 0.108; b.hip = 0.095;
    let g = Gait { step: 0.27, arms: 0.30, knee: 0.85, sway: 0.036, elbow: 0.42, lean: -0.02, hunch: 0.02, ab: 0.27, bob: 1.0, limp: 0.0, twist: 1.1 };
    let bangk = k == 2; let still = k >= 3;
    let s = if bangk { bang(&b, f, 1.45, 0.19, 0.06) } else if still { let mut p = Pose::default(); p.arm = [Arm { ab: 0.22, el: 0.25, ..Default::default() }; 2]; skel(&b, &p) } else { let mut p = walk(f, &g); p.proll *= 1.8; p.roll *= 1.7; p.hr = 0.05 * ph(f).sin(); for i in 0..2 { p.leg[i].ab = 0.05; p.leg[i].tw = 0.22; } skel(&b, &p) };
    let mut h = Human::new(b, s); h.f = Face { wide: 1.08, jaw: 1.08, chin: 0.9, cheek: 1.18, brow: 1.05, nose: 1.02, nosew: 1.28, lips: 1.0, eye: 1.0, open: 1.12, age: 0.42, mouth: 0.14, smile: -0.1, skin: rgb(0xc8957a), lip: rgb(0x965045), iris: rgb(0x3a2a1c), browc: rgb(0x1c120c), browk: 1.35, tired: 1.0, stubble: 0.35, ..Default::default() };
    h.curl = 0.42; let mut fx = Fx { fear: 0.85, droop: 0.15, red: 0.75, fat: 0.9, ..Default::default() };
    match k { 1 | 4 => { fx.dbl = true; fx.fear = -0.2; h.f.mouth = 0.0; } 2 => { h.f.mouth = 0.85; fx.fear = 1.15; h.f.open = 1.5; } 3 => { h.f.mouth = 0.0; h.f.smile = -0.12; fx.fear = 0.75; h.f.open = 1.05; } _ => {} }
    let mut btn = vec![]; for j in 0..8 { let y = 0.118 - 0.070 * (j / 2) as f32; let x = if j % 2 == 0 { 0.070 } else { -0.038 }; btn.push(torso_front(&h, x, y, 0.0215)); }
    let mv = if bangk || still { 0.0 } else { 1.0 }; let sway = v(0.020 * (ph(f) + 0.4).sin(), 0., 0.020 * (ph(f) * 2.0 + 0.5).sin()) * mv; let flop = v(0.10 + 0.085 * (ph(f) - 0.7).sin() * mv, 0., 0.10 + 0.05 * (ph(f) * 2.0).sin() * mv);
    let knot = torso_front(&h, 0.004, 0.172, 0.022); let mut bz = -0.35f32; for _ in 0..50 { let d = h.torso(h.s.pelvis.w(v(0., 0.086, bz))) - 0.046; if d < 0.001 { break; } bz += d * 0.9; if bz > 0.0 { break; } } let mut hl = Hull::new(&h, v(0., 0.0, 0.0), 0.155, 0.322, 0.125, 0.150); hl.g[1].push((h.s.pelvis.o, h.s.pelvis.w(v(0., -0.36, 0.)), 0.310)); hl.g[0].push((h.s.head.w(v(0., 0.09, 0.)), h.s.head.w(v(0.012, 0.19, -0.015)), 0.166)); for i in 0..2 { let (t, s) = (&h.s.thigh[i], &h.s.shin[i]); hl.g[1].push((t.o, s.o, 0.245)); hl.g[1].push((s.o, s.w(v(0., -0.10, 0.)), 0.225)); }
    let o = C { h, fx, f, sway, bang: bangk, flop, btn, knot, bz, hl }; if std::env::var("CHECK").is_ok() { o.hl.check(|i, p| o.part(i, p)); } Box::new(o)
}
fn main() { let hc: V3 = v(0.0, 1.61, 0.0) + v(0.0, 0.065, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.400, 0.95, 384, 384) };
    run("povar_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, 1)) }]); }
