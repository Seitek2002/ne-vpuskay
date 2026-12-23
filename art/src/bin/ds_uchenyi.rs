//! Учёный, 65 лет: белый халат нараспашку поверх свитера, лысина с кудрями по бокам, круглые очки, короткая седая борода, старый портфель.
use art::prelude::*;
#[path = "../shared/hum3.rs"] mod hum3; use hum3::*;
const COAT: u32 = 50; const SWEAT: u32 = 51; const PEN: u32 = 52; const PEN2: u32 = 53; const BUT: u32 = 54; const COLL: u32 = 55; const BAG: u32 = 56; const FLAP: u32 = 57; const BRASS: u32 = 58; const BSTR: u32 = 59; const TIEM: u32 = 60; const STR: u32 = 61;
struct S { h: Human, fx: Fx, f: f32, sway: V3, bag: Option<Bone>, bang: bool, hl: Hull }
const HEM: f32 = 0.44;
/// полуширина распаха халата; sd — сторона
fn gap(c: V3, e: V3, sd: f32) -> f32 { mix(0.058, 0.050, ss(0.18, 0.05, c.y)) + 0.030 * ss(0.05, -0.15, c.y) + (0.085 + 0.02 * sd) * ss(0.05, -0.42, e.y).powf(1.2) }
/// венчик кудрей
fn curls(q: V3, w: f32) -> f32 {
    let b = q.len() - 1.45; if b > 0.5 { return b; } let m = q.mx(); let mut d = ell(m, v(0.655 * w, 0.115, -0.17), v(0.185, 0.330, 0.360)); d = smin(d, ell(m, v(0.40 * w, 0.00, -0.68), v(0.36, 0.40, 0.25)), 0.16); d = smin(d, ell(q, v(0., -0.05, -0.80), v(0.44, 0.40, 0.26)), 0.14); d = smin(d, ell(m, v(0.56 * w, 0.02, 0.10), v(0.10, 0.22, 0.14)), 0.10);
    if d > 0.25 { return d - 0.12; } let c = cell(q * 5.2 + vs(3.0)); let c2 = cell(q * 11.0); d += (c.0 - 0.50) * 0.17 + (c2.0 - 0.45) * 0.05; smax(d, -(d + 0.5), 0.05) * 0.62
}
impl S {
    fn coat(&self, p: V3) -> f32 {
        let h = &self.h; let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let o = coat(h, p, &Coat { th: 0.028, hem: HEM, flare: 0.075, sway: self.sway, amp: 0.9, legs: 0.036, seed: 11.0 }); if o > 0.08 { return o * 0.9; }
        let mut d = smax(o, -(o + 0.013), 0.004); let (xb, zb) = mid(c, e); let sd = if xb < 0.0 { -1.0 } else { 1.0 }; let g = gap(c, e, sd); let ax = (xb - 0.004).abs();
        if zb > -0.02 { // лацканы
            if c.y > -0.05 { let lw = g + 0.052 * ss(-0.05, 0.10, c.y); let nt = ss(0.004, 0.0, (c.y - 0.118 - (ax - g) * 0.5).abs()) * ss(0.02, 0.03, ax - g); d -= 0.007 * ss(0.003, -0.003, ax - lw) * (1.0 - nt); }
            let po = bx(v(e.x.abs(), e.y, 0.0), v(0.155, -0.115, 0.0), v(0.050, 0.062, 0.02), 0.008); d -= 0.006 * ss(0.003, -0.003, po); let bp = bx(v(c.x, c.y, 0.0), v(0.118, -0.015, 0.0), v(0.032, 0.038, 0.02), 0.005); d -= 0.005 * ss(0.003, -0.003, bp);
            d = smax(d, (g - ax) * 0.8, 0.008); }
        else { let hb = (e.y - 0.075).abs().max(e.x.abs() - 0.10) - 0.018; d -= 0.006 * ss(0.003, -0.003, hb); if e.y < -0.10 { d = smax(d, 0.006 + 0.03 * ss(-0.1, -0.44, e.y) * 0.5 - (e.x - self.sway.x).abs(), 0.006); } }
        d * 0.88
    }
}
impl S {
    fn part(&self, g: usize, p: V3) -> D {
        let h = &self.h; let mut r = D::new(); let n = h.s.neck.l(p);
        match g {
            G_HEAD => { let hq = h.hq(p); let hk = HU * h.b.head;
            { r = head3(h, &self.fx, p); let fd = r.d / hk; let ms = if self.fx.dbl { mous(hq - v(0., 0.02, 0.01), 1.05, -0.12, 0.62) } else { smin(mous(hq, 0.80, 0.02, 0.82), ell(hq, v(0., NB - 0.075, 0.715), v(0.075, 0.050, 0.050)), 0.04) };
            r.add(beard(hq, fd, &h.f, &self.fx, 0.03, 0.078).min(ms) * hk, BEARD); r.add(curls(hq, h.f.wide) * hk, HAIR); r.add(glasses(hq, &h.f, 0.158, 0.158, 2.0, 0.0125, 0.0) * hk, FRAME); } }
            G_BODY => { let c = h.s.chest.l(p);
            let to = h.torso(p); let vy = 0.055; let inv = c.z > 0.0 && c.y > vy && c.x.abs() < (c.y - vy) * 0.42; let sw = to - 0.016 + 0.0016 * (c.x * 260.0).sin() * ss(-0.05, -0.12, h.s.pelvis.l(p).y) - 0.004 * fold(c, v(12., 70., 10.), 2.0); let vcut = if c.z > 0.0 { ((c.y - vy) * 0.42 - c.x.abs()) * 0.9 } else { -1.0 };
            let hemd = -(h.s.pelvis.l(p).y + 0.05); r.add(smax(sw, vcut, 0.006).max(hemd), SWEAT); let _ = inv; let mut sh = to - 0.007; if c.x.abs() < 0.03 && c.z > 0.0 { let tw = mix(0.011, 0.020, ss(0.17, 0.06, c.y)); let t = to - 0.012 - 0.006 * ss(0.002, -0.004, c.x.abs() - tw); let t = t.max(c.x.abs() - tw - 0.001).max(c.y - 0.166); r.add(t.max(-vcut), TIEM); } sh = smax(sh, -ell(n, v(0., 0.052, 0.050), v(0.036, 0.055, 0.060)), 0.006).max(-(c.y - 0.02)); let kn = torso_front(h, 0.0, 0.172, 0.014); r.add(ell(c, kn, v(0.0165, 0.020, 0.013)), TIEM); r.add(sh, SHIRT);
            let mut k = self.coat(p); for i in 0..2 { if near(p, h.s.farm[i].o, 0.38, k) { k = smin(k, sleeve(h, i, p, 0.022, 0.96, 1.30, 1.1), 0.028); } } r.add(k, COAT);
            // воротник халата, пуговицы, ручки
            for (j, x, a, m) in [(0, 0.103f32, 0.05f32, PEN), (1, 0.118, -0.03, PEN2)] { let _ = j; let q = c - v(x, 0.030, 0.0); let z = h.b.depth * 0.88 + 0.030; let q = q - v(0., 0., z); if q.len() < 0.12 { r.add(cap(q, v(0., -0.03, -0.004), v(a * 0.25, 0.026, 0.0), 0.0048), m); } }
        if n.len() < 0.30 { let m = n.mx(); let q = v(m.x, n.y - 0.016 + 0.32 * n.z.max(0.0), n.z); let l = (q.x * q.x + q.z * q.z).sqrt(); let co = smax((l - 0.070 - 0.55 * (0.022 - q.y).max(0.0)).abs() - 0.005, (q.y + 0.004).abs() - 0.026, 0.006); let co = smax(co, -(q.x - 0.008 - 0.35 * (0.02 - q.y).max(0.0)).min(q.z), 0.004); r.add(co * 0.85, COLL);
            let q2 = v(m.x, n.y + 0.012 + 0.45 * n.z.max(0.0), n.z); let l2 = (q2.x * q2.x + q2.z * q2.z).sqrt(); let c2 = smax((l2 - 0.092 - 0.35 * ss(-0.03, 0.04, n.z) * (0.02 - q2.y).max(0.0)).abs() - 0.006 - 0.004 * ss(0.0, -0.03, n.z), (q2.y + 0.002).abs() - 0.028, 0.008); let c2 = smax(c2, (n.z - 0.055).max(-1.0), 0.006); r.adds(c2 * 0.85, COAT, 0.016); }
            }
            G_LEGS => { r.add(pants(h, p, 0.020, 0.99, 1.7, 1.3), BOT); r.join(shoes(h, p, 0, 0.012)); }
            G_HANDS => { for i in 0..2 { if near(p, h.s.hand[i].o, 0.22, r.d) { r.add(wrist(h, i, p), SKIN); let q = h.s.hand[i].l(p); r.add(if self.bang { bang_hand(q, self.f, i, 0.98) } else if i == 1 && self.bag.is_some() { fist(q, SG[i], 0.97) } else { hand(q, SG[i], h.curl, 1.05, 0.97) }, SKIN); } } }
            _ => { if let Some(b) = &self.bag { let q = b.l(p); let bd = (q - v(0., -0.17, 0.)).len() - 0.25; if bd < r.d { let w = q - v(0., -0.185, 0.0); let bul = 0.012 * bell(w.y, -0.04, 0.16) * bell(w.z, 0.0, 0.2);
            let body = bx(w, vs(0.0), v(0.048 + bul, 0.125, 0.178), 0.014); r.add(body, BAG); let fl = bx(w, v(0.0, 0.052, 0.0), v(0.056 + bul, 0.080, 0.182), 0.016); r.add(smax(fl, -(w.y + 0.028 - 0.10 * w.z.abs()), 0.006), FLAP);
            for s in [-0.085f32, 0.085] { r.add(bx(w, v(0., 0.02, s), v(0.0615 + bul, 0.115, 0.013), 0.006), BSTR); r.add(bx(w.mx(), v(0.0635 + bul, -0.022, s), v(0.005, 0.014, 0.017), 0.003), BRASS); }
            r.add(bez(q, v(0., -0.055, -0.062), v(0., 0.028, 0.0), v(0., -0.055, 0.062), 0.0090, 0.0090), BSTR); } } }
        }
        r
    }
}
impl Figure for S {
    fn map(&self, p: V3) -> D { self.hl.map(p, |i, p| self.part(i, p)) }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let h = &self.h; let c = h.s.chest.l(p); let e = h.s.pelvis.l(p); let hq = h.hq(p);
        match m {
            SKIN | EYE | TEETH | MOUTH => { let mut s = skin3(h, &self.fx, p, m); if m == SKIN && hq.y > 0.5 { s.spec = 0.30; s.gloss = 22.0; } s }
            HAIR => { let k = cell(hq * 5.2 + vs(3.0)); let s = 0.5 + 0.5 * noise(hq * 14.0); Surf::new(rgb(0xc9c6be) * (0.62 + 0.50 * s) * (1.22 - 0.75 * k.0)).spec(0.08, 10.0) }
            BEARD => { let s = noise(v(hq.x * 26.0, hq.y * 6.0, hq.z * 26.0)); let k = ss(-0.70, -1.0, hq.y) * 0.4 + 0.6; Surf::new(rgb(0x6a645b).lerp(rgb(0xbbb7ae), sat(k * (0.4 + 0.9 * s))) * (0.65 + 0.5 * s)).spec(0.06, 10.0) }
            FRAME => Surf::new(rgb(0x6e6248)).spec(1.4, 50.0), BRASS => Surf::new(rgb(0x8a6a30)).spec(1.0, 40.0),
            COAT => { let mut q = c; let mut arm = 9; for i in 0..2 { let u = h.s.uarm[i].l(p); let f = h.s.farm[i].l(p); if f.y < 0.03 && f.y > -h.b.farm * 1.04 && (f.x * f.x + f.z * f.z).sqrt() < 0.075 { q = f; arm = i; } else if u.y < 0.0 && u.y > -h.b.uarm * 1.08 && (u.x * u.x + u.z * u.z).sqrt() < 0.078 { q = u; arm = i; } }
                let mut a = cloth(q, rgb(0xb9b9b0), 0.35); a = a.lerp(rgb(0x7a705c), 0.55 * ss(0.50, 0.78, fbm(q * 8.0 + vs(5.0), 3))); let li = |x: f32| ss(0.0036, 0.0014, x.abs()); let mut k = 0.0f32;
                if arm == 9 { let (xb, zb) = mid(c, e); let sd = if xb < 0.0 { -1.0 } else { 1.0 }; let g = gap(c, e, sd); let ax = (xb - 0.004).abs(); if zb > 0.0 { if c.y > -0.05 { let lw = g + 0.052 * ss(-0.05, 0.10, c.y); k = k.max(li(ax - lw)); if ax < lw && ax > g + 0.02 { k = k.max(li(c.y - 0.118 - (ax - g) * 0.5)); } } else { k = k.max(li(ax - g - 0.022) * 0.6); }
                        let po = bx(v(e.x.abs(), e.y, 0.0), v(0.155, -0.115, 0.0), v(0.050, 0.062, 0.02), 0.008); k = k.max(li(po)).max(li(e.y + 0.066) * ss(0.0, -0.002, po)); let bp = bx(v(c.x, c.y, 0.0), v(0.118, -0.015, 0.0), v(0.032, 0.038, 0.02), 0.005); k = k.max(li(bp));
                        if bp < 0.0 && c.y < 0.018 { let ink = ss(0.024, 0.006, (v(c.x - 0.108, c.y - 0.006, 0.0)).len() + 0.012 * noise(c * 90.0)); a = a.lerp(rgb(0x1c2a5a), ink * 0.8); }
                        let by = ((c.y * 8.5 + 20.35).fract() - 0.5) / 8.5; if sd > 0.0 && c.y < -0.04 && v(ax - g - 0.013, by, 0.0).len() < 0.0075 { return Surf::new(rgb(0x6f6a5c)).spec(0.6, 30.0); } }
                    else { let hb = (e.y - 0.075).abs().max(e.x.abs() - 0.10) - 0.018; k = k.max(li(hb)); if v(e.x.abs() - 0.082, e.y - 0.075, 0.0).len() < 0.0085 { return Surf::new(rgb(0x6f6a5c)).spec(0.6, 30.0); } if e.y > 0.10 && c.y < 0.17 { k = k.max(li(c.x) * 0.8); } }
                    k = k.max(li(e.y + HEM - 0.024) * 0.7); a = a.lerp(rgb(0x5c5140), 0.45 * ss(-0.28, -HEM, e.y) * ss(0.35, 0.7, fbm(q * 9.0, 3))); }
                else { let f = h.s.farm[arm].l(p); k = k.max(li(f.y + h.b.farm * 0.82)); a = a.lerp(rgb(0x6a6250), 0.35 * ss(-0.75, -0.98, f.y / h.b.farm)); }
                Surf::new(a * (1.0 - 0.50 * k)).spec(0.03, 8.0) }
            SWEAT => { let rib = 0.88 + 0.12 * (c.x * 420.0).sin(); let u = (c.x / 0.062).abs(); let y = c.y / 0.085; let a1 = ((u + y).rem_euclid(1.0) - 0.5).abs() * 2.0; let a2 = ((u - y).rem_euclid(1.0) - 0.5).abs() * 2.0; let dia = if ((u + y).floor() as i32 + (u - y).floor() as i32).rem_euclid(2) == 0 { 1.0 } else { 0.0 }; let ln = ss(0.90, 0.97, a1).max(ss(0.90, 0.97, a2)); let mut a = rgb(0x24423a).lerp(rgb(0x5a3a28), 0.75 * dia); a = a.lerp(rgb(0xa88f5c), 0.5 * ln); if e.y < 0.0 || c.y > 0.05 && (c.x.abs() - (c.y - 0.055) * 0.42).abs() < 0.012 { a = rgb(0x1c332d); } Surf::new(cloth(c, a, 0.4) * rib).spec(0.02, 6.0) }
            SHIRT | COLL => Surf::new(cloth(c, rgb(0x9aa3a8), 0.4)).spec(0.03, 8.0), TIEM => Surf::new(rgb(0x4a2420) * (0.8 + 0.4 * ss(0.3, 0.5, (((c.y + c.x) * 60.0).fract() - 0.5).abs()))).spec(0.12, 12.0),
            PEN => Surf::new(rgb(0x1d2c66)).spec(0.8, 40.0), PEN2 => Surf::new(rgb(0x7a1f1a)).spec(0.8, 40.0), BUT => Surf::new(rgb(0x6f6a5c)).spec(0.6, 30.0),
            BAG | FLAP | BSTR => { let q = self.bag.map(|b| b.l(p)).unwrap_or(p); let w = ss(0.50, 0.78, fbm(q * 15.0, 3)); let a = match m { BSTR => rgb(0x2a1a10), FLAP => rgb(0x42281a), _ => rgb(0x352015) }; Surf::new(a.lerp(rgb(0x6f5234), w * 0.35) * (0.85 + 0.3 * noise(q * 90.0))).spec(0.30, 18.0) }
            BOT => { let mut q = c; for i in 0..2 { let u = h.s.thigh[i].l(p); let k = h.s.shin[i].l(p); if k.y < 0.0 && (k.x * k.x + k.z * k.z).sqrt() < 0.11 { q = k; } else if (u.x * u.x + u.z * u.z).sqrt() < 0.11 { q = u; } } Surf::new(cloth(q, rgb(0x3f342a), 0.7)).spec(0.03, 7.0) }
            SHOE => Surf::new(rgb(0x2a1c12) * (0.8 + 0.4 * fbm(p * 20.0, 2))).spec(0.35, 20.0), SOLE => Surf::new(rgb(0x100c0a)).spec(0.05, 8.0), _ => Surf::new(vs(0.3)),
        }
    }
}
fn mk(f: f32, k: u32) -> Box<dyn Figure> {
    let mut b = Body::man().scale(0.965); b.belly = 0.020; b.limb = 0.92; b.sh *= 0.96; b.head = 1.0; b.chest *= 0.97;
    let g = Gait { step: 0.24, arms: 0.20, knee: 0.75, sway: 0.026, elbow: 0.42, lean: 0.10, hunch: 0.24, ab: 0.10, bob: 1.0, limp: 0.12, twist: 0.7 };
    let bangk = k == 2; let still = k >= 3; let mut bag = None;
    let mut s = if bangk { bang(&b, f, 1.38, 0.16, 0.12) } else if still { let mut p = Pose::default(); p.arm = [Arm { ab: 0.10, el: 0.2, ..Default::default() }; 2]; p.hunch = 0.10; p.hp = -0.06; skel(&b, &p) } else { let mut p = walk(f, &g); p.hp += 0.03; p.hr = 0.04 * (ph(f) + 0.8).sin(); p.arm[1].fl *= 0.45; p.arm[1].el = 0.12; p.arm[1].ab = 0.27; skel(&b, &p) };
    if !bangk && !still { let o = s.hand[1].o; let sw = 0.10 * (ph(f) + 2.6).sin(); s.hand[1] = hand_at(o, v(0.05, -1.0, 0.05), v(-1.0, -0.05, 0.1), 1.0); let g = s.hand[1].w(v(-0.020, -0.078, 0.0)); bag = Some(Bone { o: g, ..Default::default() }.child(vs(0.0), sw, 0.42, 0.06).child(v(0., -0.016, 0.), 0.0, 0.0, 0.0)); }
    let mut h = Human::new(b, s); h.f = Face { wide: 0.96, jaw: 0.92, chin: 1.0, cheek: 1.05, brow: 1.1, nose: 1.25, nosew: 1.12, lips: 0.8, eye: 1.02, open: 1.08, age: 0.95, mouth: 0.12, smile: -0.1, skin: rgb(0xc79f88), lip: rgb(0x8f5a4e), iris: rgb(0x55666a), browc: rgb(0x8d8880), browk: 1.35, tired: 1.0, ..Default::default() };
    h.curl = 0.40; let mut fx = Fx { fear: 0.85, droop: 0.45, red: 0.35, spots: 0.45, ..Default::default() };
    match k { 1 | 4 => { fx.dbl = true; fx.fear = -0.2; h.f.mouth = 0.0; } 2 => { h.f.mouth = 0.80; fx.fear = 1.15; h.f.open = 1.45; } 3 => { h.f.mouth = 0.0; h.f.smile = 0.05; fx.fear = 0.55; } _ => {} }
    let sway = v(0.022 * (ph(f) + 0.4).sin(), 0., 0.018 * (ph(f) * 2.0 + 0.8).sin()); let mut hl = Hull::new(&h, v(0., 0.0, 0.0), 0.175, 0.250, 0.110, 0.140); hl.g[1].push((h.s.pelvis.o, h.s.pelvis.w(v(0., -0.32, 0.)), 0.300)); for i in 0..2 { let (t, s) = (&h.s.thigh[i], &h.s.shin[i]); hl.g[1].push((t.o, s.o, 0.215)); hl.g[1].push((s.o, s.w(v(0., -0.10, 0.)), 0.205)); } if let Some(b) = &bag { let c = b.w(v(0., -0.16, 0.0)); hl.g[4].push((c, c, 0.250)); }
    let o = S { h, fx, f, sway: if bangk || still { vs(0.0) } else { sway }, bag, bang: bangk, hl }; if std::env::var("CHECK").is_ok() { o.hl.check(|i, p| o.part(i, p)); } Box::new(o)
}
fn main() { let hc: V3 = v(0.0, 1.565, 0.03) + v(0.0, -0.02, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("uchenyi_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, 1)) }]); }
