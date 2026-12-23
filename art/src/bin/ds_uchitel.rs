//! Учительница, 50 лет: каре с проседью, очки, терракотовый кардиган, юбка ниже колена, бусы, стопка книг у груди.
use art::prelude::*;
#[path = "../shared/hum3.rs"] mod hum3; use hum3::*;
const CARD: u32 = 50; const BEAD: u32 = 52; const BOOK: u32 = 53; const PAGE: u32 = 54; const BUT: u32 = 55; const CLIP: u32 = 56; const COLL: u32 = 57;
struct U { h: Human, fx: Fx, f: f32, beads: Vec<V3>, books: Option<Bone>, sway: V3, bang: bool, hl: Hull }
/// каре с косым пробором, единицы головы
fn bob(q: V3, w: f32) -> f32 {
    let b = q.len() - 1.55; if b > 0.5 { return b; }
    let ang = q.x.atan2(-q.z + 0.3); let st = noise(v(ang * 9.0, q.y * 0.9 + ang, 3.0)) * 0.55 + noise(v(ang * 24.0, q.y * 1.6, 8.0)) * 0.30 + noise(v(ang * 52.0, q.y * 3.0, 1.0)) * 0.15;
    let low = ss(0.15, -0.55, q.y); let tuck = ss(-0.46, -0.74, q.y); let bx = 0.745 * w + 0.055 * low - 0.11 * tuck; let bz = 0.87 + 0.02 * low - 0.12 * tuck; let sx = 0.03 * (q.y * 3.0).sin() * low;
    let cur = ell(v(q.x - sx, q.y.max(0.14), q.z), v(0., 0.25, -0.17), v(bx, 0.83, bz)); let bot = -0.70 + 0.05 * noise(v(ang * 7.0, 0.0, 2.0)) + 0.10 * ss(0.0, -0.8, q.z);
    let mut d = smax(cur, bot - q.y, 0.07); d = smax(d, -ell(q, v(0.02, -0.55, 1.02), v(0.565 * w, 1.10, 1.00)), 0.05); d = smax(d, -ell(q, v(0., -0.95, 0.20), v(0.50 * w, 0.72, 0.55)), 0.08);
    // чёлка на косой пробор: две волны от точки пробора
    let part = 0.20; let cut = if q.x < part { mix(0.86, 0.00, ss(part + 0.05, -0.66 * w, q.x).powf(1.5)) } else { mix(0.86, 0.00, ss(part - 0.03, 0.66 * w, q.x).powf(1.1)) };
    let fr = ell(q, v(0., 0.32, -0.08), v(0.70 * w, 0.735, 0.795)); let fr = smax(fr, cut - q.y - 0.05 * st, 0.05); let fr = smax(fr, -(q.z - 0.02), 0.05); d = smin(d, fr, 0.04);
    let gr = bell(q.x, part + 0.05 * (q.z * 4.0).sin(), 0.045) * ss(0.4, 0.7, q.y) * ss(-0.4, 0.0, q.z); // пробор
    (d + (st - 0.5) * 0.115 + 0.035 * gr) * 0.8
}
impl U {
    fn cardigan(&self, p: V3) -> D {
        let h = &self.h; let mut r = D::new(); let c = h.s.chest.l(p); let e = h.s.pelvis.l(p);
        let k = Coat { th: 0.019, hem: 0.17, flare: 0.030, sway: self.sway * 0.5, amp: 0.9, legs: 0.0, seed: 2.0 }; let mut d = coat(h, p, &k); if d < 0.12 && e.y < 0.08 { let sk = skirt(h, p, 0.52, 0.050, 0.75, self.sway) - 0.013; d = smin(d, smax(sk, (-0.170 - e.y).max(e.y - 0.07), 0.01), 0.025); }
        let (xb, zb) = mid(c, e); if d < 0.08 && zb > -0.02 { let ax = xb.abs(); let vw = mix(0.028, 0.062, ss(-0.10, 0.17, c.y)) + 0.030 * ss(-0.12, -0.42, c.y); d = smax(d, (vw - ax) * 0.8, 0.010); // борта нараспашку
            let po = bx(v(e.x.abs(), e.y, 0.0), v(0.105, -0.055, 0.0), v(0.045, 0.050, 0.02), 0.012); d -= 0.007 * ss(0.004, -0.004, po); }
        if d < 0.08 && zb < 0.0 { let hb = (e.y - 0.085).abs().max(e.x.abs() - 0.085) - 0.016; d -= 0.006 * ss(0.004, -0.004, hb); }
        r.add(d, CARD);
        for i in 0..2 { if near(p, h.s.farm[i].o, 0.36, r.d) { r.adds(sleeve(h, i, p, 0.017, 0.93, 0.95, 1.0), CARD, 0.030); } }
        for (x, y) in [(-0.055f32, 0.085f32), (0.055, 0.085)] { let q = e - v(x, y, -0.135); if q.len() < 0.06 { let z = h.s.pelvis.w(v(x, y, -0.142)); r.add(sph(p, z, 0.009), BUT); } } r
    }
}
impl U {
    fn part(&self, g: usize, p: V3) -> D {
        let h = &self.h; let mut r = D::new();
        match g {
            G_HEAD => { let hq = h.hq(p); let hk = HU * h.b.head; r = head3(h, &self.fx, p); r.add(bob(hq, h.f.wide) * hk, HR); r.add(glasses(hq, &h.f, 0.190, 0.135, 2.5, 0.0130, 0.8) * hk, FRAME); r.add(cap(hq, v(0.56, 0.52, -0.52), v(0.74, 0.40, -0.18), 0.035) * hk, CLIP); }
            G_BODY => { let n = h.s.neck.l(p); let to = h.torso(p); let vn = ell(n, v(0., 0.030, 0.050), v(0.052, 0.110, 0.070)); r.add(smax(to - 0.008, -vn, 0.006).max(-(p.y - h.s.pelvis.o.y)), SHIRT); if vn < 0.03 { r.add(smin(to + 0.004, neck3(h, p), 0.012), SKIN); }
                if n.len() < 0.30 { let m = n.mx(); let q = v(m.x, n.y - 0.012 + 0.30 * n.z.max(0.0), n.z); let l = (q.x * q.x + q.z * q.z).sqrt(); let co = smax((l - 0.063 - 0.55 * (0.020 - q.y).max(0.0)).abs() - 0.005, (q.y + 0.004).abs() - 0.024, 0.006); let co = smax(co, -(q.x - 0.012 - 0.5 * (0.02 - q.y).max(0.0)).min(q.z), 0.004); r.add(co * 0.85, COLL); }
                if near(p, h.s.neck.o, 0.20, r.d) { for b in &self.beads { r.add((p - *b).len() - 0.0095, BEAD); } } r.join(self.cardigan(p)); }
            G_LEGS => { r.add(skirt(h, p, 0.52, 0.050, 0.75, self.sway), BOT); if p.y < h.s.pelvis.o.y - 0.30 { for i in 0..2 { let a = h.s.thigh[i].l(p); let k = h.s.shin[i].l(p); let l = 0.86; let mut s = cone3(a, vs(0.0), v(0., -h.b.thigh, 0.), 0.072 * l, 0.064 * l, 0.050 * l); s = smin(s, cone3(k, vs(0.0), v(0., -h.b.shin, 0.), 0.050 * l, 0.056 * l, 0.034 * l), 0.03); r.add(s, SOCK); } r.join(shoes(h, p, 0, 0.022)); } }
            G_HANDS => for i in 0..2 { if near(p, h.s.hand[i].o, 0.22, r.d) { r.add(wrist(h, i, p), SKIN); let q = h.s.hand[i].l(p); r.add(if self.bang { bang_hand(q, self.f, i, 0.90) } else { hand(q, SG[i], if i == 1 && self.books.is_some() { 0.62 } else { h.curl }, 0.95, 0.90) }, SKIN); } },
            _ => if let Some(b) = &self.books { let q = b.l(p); for (j, (x, y, z, w, hh, t)) in BK.iter().enumerate() {
                let q = (q - v(*x, *y, *z)).rotz(0.04 * (j as f32 - 1.0)); let cov = bx(q, vs(0.0), v(*w, *hh, *t), 0.003); let gap = bx(q, v(0.008, 0.0, 0.0), v(*w + 0.02, *hh + 0.02, *t - 0.0035), 0.001); r.add(smax(cov, -gap, 0.001), BOOK + 100 * (j as u32 + 1)); r.add(bx(q, v(0.004, 0.0, 0.0), v(*w - 0.007, *hh - 0.006, *t - 0.002), 0.002), PAGE); } },
        }
        r
    }
}
const BK: [(f32, f32, f32, f32, f32, f32); 3] = [(0.0, 0.0, 0.052, 0.098, 0.132, 0.015), (0.010, 0.014, 0.018, 0.103, 0.138, 0.017), (-0.012, -0.004, -0.016, 0.092, 0.142, 0.014)];
impl Figure for U {
    fn map(&self, p: V3) -> D { self.hl.map(p, |i, p| self.part(i, p)) }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let h = &self.h; let c = h.s.chest.l(p); let e = h.s.pelvis.l(p);
        match m {
            SKIN | EYE | TEETH | MOUTH => skin3(h, &self.fx, p, m),
            HR => { let q = h.hq(p); let ang = q.x.atan2(-q.z + 0.3); let mut s = hair3_surf(ang * 20.0, q.y * 1.4 + ang, rgb(0x2f1f17), 0.10 + 0.55 * ss(0.1, 0.6, q.z) * bell(q.x, 0.2, 0.5), 3.0); s.spec = 0.20; s }
            FRAME => Surf::new(rgb(0x2a1512)).spec(0.8, 40.0), CLIP => Surf::new(rgb(0x6a4a28)).spec(0.7, 40.0),
            SHIRT | COLL => Surf::new(cloth(c, rgb(0xb8b09c), 0.4)).spec(0.03, 8.0), BEAD => Surf::new(rgb(0x5c1f1c)).spec(1.0, 50.0), BUT => Surf::new(rgb(0x3a1c14)).spec(0.7, 40.0),
            CARD => { let mut q = c; let mut rib = 1.0f32; let mut arm = false; for i in 0..2 { let u = h.s.uarm[i].l(p); let f = h.s.farm[i].l(p); if (u.x * u.x + u.z * u.z).sqrt() < 0.075 && u.y < 0.02 && u.y > -h.b.uarm * 1.08 || f.y < 0.02 && f.y > -h.b.farm * 1.04 && (f.x * f.x + f.z * f.z).sqrt() < 0.06 { q = if f.y < 0.0 { f } else { u }; arm = true; if f.y < -h.b.farm * 0.72 { rib = 0.80 + 0.20 * (f.x.atan2(f.z) * 26.0).sin(); } } }
                let (xb, zb) = mid(c, e); if !arm { let vw = mix(0.028, 0.062, ss(-0.10, 0.17, c.y)) + 0.030 * ss(-0.12, -0.42, c.y); if zb > 0.0 { let k = ss(0.026, 0.022, xb.abs() - vw); rib = mix(1.0, 0.72 + 0.12 * (c.y * 420.0).sin(), k); if xb > 0.0 && c.y < 0.06 && v(xb.abs() - vw - 0.012, (((c.y * 11.0).fract().abs()) - 0.5) / 11.0, 0.0).len() < 0.0068 { return Surf::new(rgb(0x3a1c14)).spec(0.7, 40.0); }
                        let po = bx(v(e.x.abs(), e.y, 0.0), v(0.105, -0.055, 0.0), v(0.045, 0.050, 0.02), 0.012); rib *= 1.0 - 0.45 * ss(0.006, 0.001, po.abs()); if po < 0.0 && e.y > -0.022 { rib *= 0.82; } }
                    if e.y < -0.135 { rib *= 0.80 + 0.14 * (e.x.atan2(e.z) * 60.0).sin(); } }
                let kn = 0.93 + 0.07 * (q.y * 300.0).sin() * (q.x * 300.0).cos(); Surf::new(cloth(q, rgb(0x8f4130), 0.55) * rib * kn).spec(0.02, 6.0) }
            BOT => { let an = e.x.atan2(e.z); let g = |x: f32| ss(0.10, 0.05, (x.fract().abs() - 0.5).abs()); let ch = 1.0 + 0.35 * g(an * 5.0 + 20.0) + 0.35 * g(e.y * 13.0 + 20.0); Surf::new(cloth(e, rgb(0x35302f), 0.8) * ch).spec(0.02, 6.0) }
            SOCK => Surf::new(h.f.skin * v(0.52, 0.42, 0.37) * (0.9 + 0.2 * noise(p * 60.0))).spec(0.16, 14.0).sss(0.25), SHOE => Surf::new(rgb(0x2b1a14)).spec(0.45, 26.0), SOLE => Surf::new(rgb(0x120c0a)).spec(0.1, 10.0),
            PAGE => Surf::new(rgb(0xb7ab8c) * (0.75 + 0.25 * noise(v(1.0, p.y * 40.0, p.z * 900.0)))).spec(0.02, 6.0),
            _ if m > 100 => { let j = m / 100; let q = self.books.unwrap().l(p); let base = [rgb(0x24453a), rgb(0x2c3852), rgb(0x6b5a2c)][(j - 1) as usize]; let mut cc = base * (0.8 + 0.4 * fbm(q * 18.0, 3)); if j == 1 && q.z > 0.06 { let fr = (bx(v(q.x, q.y, 0.0), vs(0.0), v(0.074, 0.108, 1.0), 0.004)).abs(); let ti = (q.y - 0.062).abs().max(q.x.abs() - 0.045) - 0.009; let t2 = (q.y - 0.036).abs().max(q.x.abs() - 0.030) - 0.005; if fr < 0.0022 || ti < 0.0 || t2 < 0.0 { cc = rgb(0xa88f4c); } } Surf::new(cc).spec(0.18, 16.0) }
            _ => Surf::new(vs(0.3)),
        }
    }
}
const HR: u32 = HAIR;
fn mk(f: f32, k: u32) -> Box<dyn Figure> {
    let mut b = Body::woman().scale(1.01); b.waist = 0.128; b.pelv = 0.168; b.chest = 0.142; b.belly = 0.018; b.bust = 0.050; b.limb = 0.88;
    let g = Gait { step: 0.29, arms: 0.30, knee: 0.9, sway: 0.020, elbow: 0.30, lean: 0.05, hunch: 0.07, ab: 0.10, bob: 1.0, limp: 0.0, twist: 0.8 };
    let bangk = k == 2; let still = k >= 3; let mut books = None;
    let mut s = if bangk { bang(&b, f, 1.42, 0.15, 0.10) } else if still { let mut p = Pose::default(); p.arm = [Arm { ab: 0.08, el: 0.2, ..Default::default() }; 2]; p.hunch = 0.04; skel(&b, &p) } else { let mut p = walk(f, &g); p.hp += 0.03; p.hr = 0.03 * ph(f).sin(); skel(&b, &p) };
    if !bangk && !still { let c = s.chest; let bk = c.child(v(0.010, -0.078, 0.182 + 0.004 * (ph(f) * 2.0).cos()), -0.10, 0.06, -0.10); // книги прижаты левой рукой
        let t = bk.w(v(0.012, -0.062, 0.092)); s.reach(1, t, c.wd(v(0.75, -0.55, -0.25)), &b); let o = s.hand[1].o; s.hand[1] = hand_at(o, bk.wd(v(-1.0, 0.06, -0.16)), bk.wd(v(-0.16, 0.0, -1.0)), 1.0); books = Some(bk); }
    let mut h = Human::new(b, s); h.f = Face { wide: 0.97, jaw: 0.80, chin: 0.85, cheek: 1.12, brow: 0.60, nose: 0.90, nosew: 0.88, lips: 0.92, eye: 1.10, open: 1.15, age: 0.62, mouth: 0.10, smile: -0.05, skin: rgb(0xc79f86), lip: rgb(0x8f4a44), iris: rgb(0x50382a), browc: rgb(0x2a1c15), browk: 0.80, tired: 0.85, fem: 1.0, ..Default::default() };
    h.curl = 0.45; let mut fx = Fx { fear: 0.75, droop: 0.25, fat: 0.12, ..Default::default() };
    match k { 1 | 4 => { fx.dbl = true; fx.fear = -0.2; h.f.mouth = 0.0; h.f.tired = 1.0; } 2 => { h.f.mouth = 0.85; fx.fear = 1.1; h.f.open = 1.45; h.curl = 0.12; } 3 => { h.f.mouth = 0.0; h.f.smile = 0.12; fx.fear = 0.45; h.f.open = 1.0; } _ => {} }
    let c = h.s.chest; let mut beads = vec![]; for i in 0..21 { let t = (i as f32 / 20.0) * 2.0 - 1.0; let x = 0.074 * t; let y = 0.196 - 0.105 * (1.0 - t.abs().powf(1.7)); beads.push(c.w(torso_front(&h, x, y, 0.013))); }
    let sway = v(0.020 * (ph(f) + 0.6).sin(), 0., 0.012 * (ph(f) * 2.0).sin()); let mut hl = Hull::new(&h, v(0., 0.02, -0.01), 0.160, 0.235, 0.100, 0.190); hl.g[2].push((h.s.pelvis.w(v(0., 0.0, 0.)), h.s.pelvis.w(v(0., -0.40, 0.0)), 0.298)); hl.g[1].push((h.s.pelvis.o, h.s.pelvis.w(v(0., -0.10, 0.)), 0.270)); if let Some(b) = &books { let c = b.w(v(0., 0., 0.02)); hl.g[4].push((c, c, 0.195)); }
    let o = U { h, fx, f, beads, books, sway: if bangk || still { vs(0.0) } else { sway }, bang: bangk, hl }; if std::env::var("CHECK").is_ok() { o.hl.check(|i, p| o.part(i, p)); } Box::new(o)
}
fn main() { let hc: V3 = v(0.0, 1.545, 0.0) + v(0.0, -0.03, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("uchitel_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, 1)) }]); }
