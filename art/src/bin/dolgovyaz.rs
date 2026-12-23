//! Демон «Долговязый»: 2.42 м, кости под серой кожей, пальцы по 25 см, пасть до груди.
use art::prelude::*;
#[path = "../shared/demon.rs"] mod demon;
use demon::*;
use std::f32::consts::{PI, TAU};

const HEAD: u32 = 1; const NECK: u32 = 2; const CHEST: u32 = 3; const PELV: u32 = 4; const UARM: u32 = 5; const FARM: u32 = 7; const HAND: u32 = 9; const THIGH: u32 = 11; const SHIN: u32 = 13; const FOOT: u32 = 15;
const NAIL: u32 = 20; const TOOTH: u32 = 21; const GUM: u32 = 22; const MAW: u32 = 23; const EYEB: u32 = 24; const SPIT: u32 = 25; const STR: u32 = 26; const FING: u32 = 27; const FNAIL: u32 = 28; const RAG: u32 = 30;

fn body() -> Body { Body { sh: 0.172, hip: 0.082, thigh: 0.655, shin: 0.635, uarm: 0.70, farm: 0.70, torso: 0.72, neck: 0.2, head: 1.0, chest: 0.13, depth: 0.10, waist: 0.07, pelv: 0.11, belly: 0.0, bust: 0.0, limb: 0.6 } }

// ---------------- голова ----------------
#[derive(Clone)] struct HeadP { k: f32, mo: f32, fwd: f32, wide: f32, lid: f32, gaze: V3, seed: i32, spit: Vec<Seg>, meat: Vec<Seg>, fine: bool, inner: Option<HandG> }
impl HeadP {
    fn new(k: f32, mo: f32) -> HeadP { HeadP { k, mo, fwd: 0.35, wide: 0.08, lid: 1.0, gaze: v(0., 0., 1.), seed: 3, spit: vec![], meat: vec![], fine: false, inner: None } }
    /// нити слюны и растянутые жилы щёк между краями рта
    fn strings(&mut self) { self.spit.clear(); self.meat.clear(); if self.mo < 0.10 { return; } let (yt, hh, r) = self.dims(); let rn = |i: usize, k: i32| h3(i as i32, self.seed * 31, k) - 0.5;
        let mut put = |a: V3, b: V3, m: V3, w0: f32, w1: f32, wm: f32, out: &mut Vec<Seg>| { let mut p = a; let n = 7; let w = |q: f32| { let u = (q * 2.0 - 1.0).abs().powi(3); wm + (if q < 0.5 { w0 } else { w1 } - wm) * u };
            for j in 1..=n { let q = j as f32 / n as f32; let c = a.lerp(m, q).lerp(m.lerp(b, q), q); out.push(Seg { a: p, b: c, r1: w(q - 1.0 / n as f32), rm: 0.0, r2: w(q) }); p = c; } };
        let zt = self.zs(0.0, 0.0); let zb = self.zs(0.0, 1.0); let mut sp = vec![]; let mut me = vec![];
        for i in 0..(if self.fine { 5 } else { 1 }) { let x0 = r * (1.3 * rn(i, 1)); let x1 = x0 * 0.7 + r * 0.7 * rn(i, 2); let a = v(x0, yt - 0.10, zt - 0.12 - 0.9 * x0 * x0); let b = v(x1, yt - hh + 0.10, zb - 0.12 - 0.9 * x1 * x1); put(a, b, a.lerp(b, 0.55) + v(0.10 * rn(i, 3), -0.05, -0.12), 0.018, 0.016, if self.fine { 0.0032 } else { 0.0055 }, &mut sp); }
        // жилы щёк: толстые у краёв, рвутся посередине
        for i in 0..(if self.fine { 12 } else { 7 }) { let sg = if i % 2 == 0 { -1.0 } else { 1.0 }; let t = (i / 2) as f32 / 5.0; let x0 = sg * r * (0.98 - 0.30 * t); let x1 = sg * r * (0.98 - 0.34 * t + 0.16 * rn(i, 4)); let e0 = (1.0 - (x0 / r).powi(2)).max(0.0).sqrt(); let cap = r.min(hh * 0.5);
            let a = v(x0, yt - cap * (1.0 - e0) + 0.02, zt - 0.05 - 1.0 * x0 * x0 - 0.05 * t); let b = v(x1, yt - hh + cap * (1.0 - e0) - 0.02, zb - 0.05 - 1.0 * x1 * x1 - 0.05 * t); if rn(i, 7) < -0.28 { continue; }
            put(a, b, a.lerp(b, 0.5) + v(-sg * 0.10 * t + 0.05 * rn(i, 6), 0.0, 0.04), 0.055, 0.045, if self.fine { 0.006 } else { 0.012 } + 0.014 * (rn(i, 5) + 0.5), &mut me); }
        self.spit = sp; self.meat = me; }
    /// верх отверстия, его высота, полуширина
    fn dims(&self) -> (f32, f32, f32) { (-0.480 + 0.075 * ss(0.0, 0.25, self.mo), 0.014 + 3.0 * self.mo, 0.175 + (0.14 + self.wide) * ss(0.0, 0.35, self.mo)) }
    fn zs(&self, x: f32, ty: f32) -> f32 { 0.560 + self.fwd * self.mo * ty - 1.20 * x * x }
    /// (расстояние до края рта <0 внутри, длина вдоль края, доля вниз)
    fn rim(&self, q: V3) -> (f32, f32, f32) {
        let (yt, h, r) = self.dims(); let y = q.y + (0.25 * q.x * q.x + 0.10 * q.x + 0.02 * (q.x * 14.0).sin()) * (1.0 - ss(0.0, 0.25, self.mo)); let ty = sat((yt - y) / h); let x = q.x.abs();
        let (d, s) = if h < 2.0 * r { let ym = yt - h * 0.5; let d = ell(v(x, y - ym, 0.0), vs(0.0), v(r, h * 0.5, 50.0)); let a = x.atan2((y - ym) * 2.0 * r / h); (d, a * r) }
        else { let (a, b) = (yt - r, yt - h + r); let d = (x * x + (y - y.min(a).max(b)).powi(2)).sqrt() - r; let s = if y > a { x.atan2(y - a) * r } else if y > b { PI * 0.5 * r + a - y } else { PI * r + a - b - x.atan2(b - y) * r }; (d, s) };
        let k = sat(self.mo * 4.0); (d + k * (0.11 * (noise(v(q.x * 5.0, y * 4.0, 1.0)) - 0.5) + 0.055 * (noise(v(q.x * 14.0, y * 11.0, 4.0)) - 0.5)), s, ty)
    }
}
const EX: f32 = 0.135; const EY: f32 = 0.055; const EZ: f32 = 0.480; const ER: f32 = 0.090;
/// лёгкая перекошенность черепа
fn skew(q: V3) -> V3 { v(q.x + 0.030 * (q.y * 1.9 + 0.5).sin(), q.y + 0.045 * q.x, q.z) }
/// зубная дуга. q: y>0 — в десну, y<0 — к коронкам; z=0 — передний край дуги
fn arch(q: V3, a: f32, b: f32, sd: i32, fine: bool) -> (f32, f32) {
    let z = q.z + b; let th = (q.x / a).atan2(z / b); let ro = v(q.x / a, 0.0, z / b).len(); let ra = (ro - 1.0) * a.min(b); let rr = (a + b) * 0.5; let bnd = v(0.0, q.y, ra).len() - 0.36; if bnd > 0.1 { return (bnd, bnd); }
    let st = 0.078; let u = th * rr / st + 0.5; let i = u.floor(); let f = u - i - 0.5; let back = ss(0.8, 1.35, th.abs());
    let sc = (u * TAU).cos(); let bumps = if fine { 0.010 * (noise(q * 14.0) - 0.5) } else { 0.0 };
    let gum = v(0.0, (q.y - 0.055 + 0.012 * sc) * 0.62, ra + 0.01).len() - 0.070 * (1.0 - 0.75 * back) + 0.10 * ss(1.25, 1.5, th.abs()) + bumps - 0.007 * -sc * ss(0.10, 0.0, q.y); let mut t = 9.0f32;
    for j in [i, if f > 0.0 { i + 1.0 } else { i - 1.0 }] { if j.abs() * st / rr > 1.25 { continue; } let rn = |k: i32| h3(j as i32, sd, k); if rn(1) < 0.13 { continue; } let fr = 1.0 - (j.abs() / 6.0).min(1.0); let l = (0.105 + 0.075 * fr + 0.075 * rn(2)) * if rn(7) < 0.15 { 0.45 } else { 1.0 }; let w = st * (0.38 + 0.13 * fr + 0.05 * rn(3)); let c = j * st;
        let y = -q.y - 0.01; let p = v(th * rr - c - (rn(4) - 0.5) * 0.45 * y, y - l * 0.5, ra - (rn(5) - 0.5) * 0.05 + 0.10 * y); let tw = 1.0 - 0.28 * sat(0.5 - p.y / l) - 0.20 * ss(0.3, 0.5, p.y / l) * rn(6); t = t.min(bx(v(p.x / tw, p.y, p.z), vs(0.0), v(w, l * 0.5 + 0.02, 0.030), 0.026)); }
    (gum * 0.8, t * 0.75)
}
fn dhead(q0: V3, h: &HeadP) -> D {
    let mut r = D::new(); let q = skew(q0); let m = q.mx(); let mo = h.mo; let drop = 3.0 * mo; let (rd, _, ty) = h.rim(q); let (yt, hh, hr) = h.dims();
    // череп под натянутой кожей
    let mut d = ell(q, v(0., 0.40, -0.16), v(0.545, 0.86, 0.75));
    d = smin(d, ell(q, v(0., -0.14, 0.10), v(0.415, 0.58, 0.47)), 0.18);
    d = smin(d, ell(m, v(0.19, 0.56, 0.30), v(0.22, 0.20, 0.22)), 0.14); // лобные бугры
    d = smax(d, -ell(m, v(0.70, 0.24, 0.34), v(0.21, 0.34, 0.30)), 0.14); // виски
    d = smin(d, bez(m, v(0.24, -0.135, 0.485), v(0.41, -0.12, 0.42), v(0.455, -0.02, 0.02), 0.060, 0.045), 0.085); // скулы
    d = smin(d, cone(m, v(0.0, 0.205, 0.585), v(0.35, 0.205, 0.44), 0.052, 0.046), 0.09); // надбровье
    d = smin(d, ell(q, v(0., -0.36, 0.33), v(0.24, 0.17, 0.235)), 0.12); // верхняя челюсть
    // челюсть-мешок
    let jr = 0.34; let jw = (hr + 0.070 + 0.03 * mo).max(0.30); let a = v(0., -0.44, 0.540 - jr); let b = v(0., -0.655 - drop * 0.96, 0.520 + h.fwd * mo - jr);
    let bag = { let pa = q - a; let ba = b - a; let t = sat(pa.dot(ba) / ba.dot(ba)); let c = pa - ba * t; let w = mix(jr.min(jw), jw, ss(0.0, 0.30, t)); let w = if mo < 0.1 { mix(0.33, 0.27, t) } else { w }; let bk = mix(1.0, 0.42, ss(0.05, 0.2, mo)); let e = v(c.x * jr / w, c.y * if t >= 1.0 { jr / (w * 0.9) } else { 1.0 }, if c.z < 0.0 { c.z * bk } else { c.z }); (e.len() - jr) * 0.90 };
    d = smin(d, bag, 0.14);
    d = smax(d, -ell(m, v(0.50, -0.42 - 0.25 * drop.min(0.8), 0.45), v(0.15, 0.27 + 0.25 * drop.min(0.8), 0.23)), 0.15); // впалые щёки
    d = smin(d, ell(q, b + v(0., -jw * 0.62, jr * 0.60), v(0.13, 0.10, 0.11)), 0.12); // подбородок
    // глазницы, остаток носа
    d = smax(d, -ell(m, v(EX + 0.01, EY + 0.005, 0.660), v(0.135, 0.108, 0.165)), 0.085);
    d = smin(d, cone(q, v(0., 0.10, 0.550), v(0., -0.130, 0.585), 0.022, 0.032), 0.085); d = smax(d, -ell(m.rotz(0.30), v(-0.018, -0.165, 0.630), v(0.016, 0.062, 0.085)), 0.02);
    if d < 0.12 {
        let fz = ss(0.10, 0.32, q.z);
        // рот стянут, как шрам
        let near = ss(0.17, 0.01, rd) * fz * (1.0 - 0.6 * sat(mo * 3.0)); let pd = { let c = v(q.x * 0.55, (q.y - yt + hh * 0.5) / (hh * 0.5 + 0.12) * 0.12, 0.0).norm(); c }; let cr = noise(pd * 5.0 + v(0., 0., rd * 2.0)) * 0.55 + noise(pd * 12.0 + v(3.0, 0., rd * 4.0)) * 0.45; d += near * 0.042 * (cr - 0.5); d += 0.030 * ss(0.12, 0.0, rd) * fz * (1.0 - sat(mo * 5.0));
        // кожа висит вертикальными складками
        let st = ridge(v(q.x * 7.0 + 0.6 * noise(v(q.y * 2.0, q.x * 2.0, 1.0)), q.y * 0.9, 2.0), 2); d -= (0.020 + 0.045 * sat(mo * 2.0)) * (st - 0.42) * ss(-0.22, -0.55, q.y) * ss(0.0, 0.10, rd);
        let na = cone(m, v(0.10, -0.16, 0.60), v(0.27, -0.55, 0.42), 0.0, 0.0); d += 0.026 * ss(0.045, 0.0, na); let bag2 = cone(m, v(0.05, -0.045, 0.58), v(0.235, -0.045, 0.49), 0.0, 0.0); d -= 0.014 * ss(0.05, 0.0, bag2); d += 0.012 * ss(0.022, 0.0, (bag2 - 0.055).abs()) * ss(0.02, -0.04, q.y);
        let e = m - v(EX, EY, 0.0); let er = (e.x * e.x + e.y * e.y).sqrt(); let ea = e.y.atan2(e.x); d += 0.020 * (noise(v(ea.cos() * 4.0, ea.sin() * 4.0, er * 4.0 + 2.0 * q.x)) - 0.5) * bell(er, 0.17, 0.12) * fz; // лучи от глаз
        d += 0.006 * rings(q.y + 0.20 * q.x * q.x + 0.12 * noise(v(q.x * 4.0, q.y * 2.0, 0.0)), 0.0, 0.12) * bell(q.y, 0.42, 0.16) * bell(q.x, 0.03, 0.30) * fz;
        let vm = ss(0.42, 0.62, fbm(q * 1.7 + vs(3.0), 2)); d -= 0.009 * veins(q + vs(4.0), 1.5) * vm; d += 0.040 * (fbm(q * 2.6, 2) - 0.5);
        if h.fine { let c = cell(q * v(30.0, 34.0, 30.0)); d += 0.0045 * ss(0.36, 0.14, c.0) + 0.005 * (noise(q * 26.0) - 0.5); let sc = ss(0.50, 0.64, fbm(q * 2.3 + vs(5.0), 3)); d += 0.012 * sc * (ridge(q * 9.0, 3) - 0.5); d += 0.004 * (ridge(v(q.x * 26.0, q.y * 9.0, q.z * 26.0), 2) - 0.5); }
    }
    // пасть
    let dz = q.z - h.zs(q.x, ty); let deep = 0.10 + 0.60 * ss(0.0, 0.18, mo); let cav = smax(rd - 0.05 * ss(-0.05, -0.30, dz) * sat(mo * 5.0), -(dz + deep), 0.10).max(dz - 0.45);
    let c = -cav; let inn = c > d - 0.012 && dz < -0.03; d = smax(d, c, 0.022); r.add(d, if inn { MAW } else { HEAD });
    // глаза: мутные бусины в глубине
    let c = v(EX, EY, EZ); let ball = sph(m, c, ER); let tl = 0.25 * (m.x - EX); let hole = ell(m, v(EX, EY - 0.008 - tl, 0.66), v(0.058, 0.030 * h.lid, 0.30)); let lid = smax(sph(m, c, ER + 0.022), -hole, 0.012); r.d = smin(r.d, lid, 0.05); r.d = smax(r.d, -hole, 0.012); r.add(ball, EYEB);
    if mo > 0.05 {
        let aw = hr * 0.84; let up = v(q.x, q.y - (yt - 0.035), q.z - (h.zs(0.0, 0.0) - 0.085)); let (g, t) = arch(up, aw, 0.40, 11 + h.seed, h.fine); r.adds(g, GUM, 0.03); r.add(t, TOOTH);
        let lo = v(q.x, -(q.y - (yt - hh + 0.045)), q.z - (h.zs(0.0, 1.0) - 0.085)); let (g, t) = arch(lo, aw, 0.40, 47 + h.seed, h.fine); r.adds(g, GUM, 0.03); r.add(t, TOOTH);
        if rd < 0.25 { for g in &h.meat { r.adds(cone(q, g.a, g.b, g.r1, g.r2) * 0.9, STR, 0.035); } let mut t = 9.0f32; for g in &h.spit { t = t.min(cone(q, g.a, g.b, g.r1, g.r2)); } r.add(t, SPIT); }
        if let Some(g) = &h.inner { let (a, n) = g.map(q, r.d); r.add(a * 0.9, FING); r.add(n, FNAIL); }
    }
    r
}

// ---------------- фигура ----------------
#[derive(Clone)] struct Po { py: f32, sway: f32, z: f32, lean: f32, hunch: f32, twist: f32, ptwist: f32, roll: f32, proll: f32, head: V3, hrot: [f32; 3], wrist: [V3; 2], hdir: [V3; 2], hback: [V3; 2], epole: [V3; 2], ank: [V3; 2], fp: [f32; 2], ftw: [f32; 2], kpole: [V3; 2], hp: [HandP; 2], mo: f32, fwd: f32, wide: f32, gaze: V3, lid: f32, fine: bool, glass: f32, k: f32, seed: f32, grab: f32, ph: f32, fly: f32, tgt: Option<V3> }
fn hp0(seed: f32) -> HandP { HandP { fl: 0.255, pl: 0.115, pw: 0.040, fr: 0.0098, c: [0.12, 0.22, 0.18], spread: 0.16, claw: 0.026, seed, jit: 0.22, thumb: 0.55, knob: 1.16 } }
impl Default for Po { fn default() -> Self { Po { py: 1.32, sway: 0.0, z: 0.0, lean: 0.06, hunch: 0.22, twist: 0.0, ptwist: 0.0, roll: 0.0, proll: 0.0, head: v(0.03, 0.235, 0.06), hrot: [0.10, 0.0, 0.5], wrist: [v(-0.30, 0.56, 0.05), v(0.30, 0.56, 0.05)], hdir: [v(0.05, -1.0, 0.05), v(-0.05, -1.0, 0.05)], hback: [v(-0.5, 0.0, 0.9), v(0.5, 0.0, 0.9)], epole: [v(-0.8, 0., -0.6), v(0.8, 0., -0.6)],
    ank: [v(-0.09, 0.085, 0.0), v(0.09, 0.085, 0.0)], fp: [0.0; 2], ftw: [0.12; 2], kpole: [v(-0.1, 0., 1.), v(0.1, 0., 1.)], hp: [hp0(1.0), hp0(2.0)], mo: 0.0, fwd: 0.35, wide: 0.08, gaze: v(0., 0., 1.), lid: 1.35, fine: false, glass: 9.0, k: 0.108, seed: 0.0, grab: 0.0, ph: 0.0, fly: 0.0, tgt: None } } }
struct Dolg { b: Body, s: Skel, h: HeadP, hand: [HandG; 2], o: Po, nk: [V3; 3], jaw: V3, strips: Vec<Strip> }
impl Dolg {
    fn new(o: Po) -> Dolg {
        let b = body(); let p = Pose { free: true, py: o.py, sway: o.sway, lean: o.lean, hunch: o.hunch, twist: o.twist, ptwist: o.ptwist, roll: o.roll, proll: o.proll, ..Default::default() };
        let mut s = skel(&b, &p); s.shift(v(0., 0., o.z));
        for i in 0..2 { s.reach(i, o.wrist[i], o.epole[i], &b); s.hand[i] = aim(s.hand[i].o, o.hdir[i], o.hback[i]); s.stand(i, o.ank[i], o.kpole[i], &b); s.foot[i] = orient(s.foot[i].o, -o.fp[i], SG[i] * o.ftw[i], 0.0); }
        let n0 = s.chest.w(v(0., b.torso * 0.34, -0.035)); s.head = orient(o.tgt.unwrap_or(n0 + o.head), o.hrot[0], o.hrot[1], o.hrot[2]);
        let mut h = HeadP::new(o.k, o.mo); h.fwd = o.fwd; h.wide = o.wide; h.gaze = o.gaze; h.lid = o.lid; h.fine = o.fine; h.strings();
        if o.grab > 0.0 { let g = o.grab; let (yt, hh, _) = h.dims(); let y = yt - hh; let zb = h.zs(0.0, 1.0); let hp = HandP { fl: 0.80, pl: 0.40, pw: 0.17, fr: 0.043, c: [0.05, 0.42 + 0.25 * g, 0.55], spread: 0.30, claw: 0.10, seed: 5.0, jit: 0.25, thumb: 0.8, knob: 1.16 };
            h.inner = Some(HandG::new(aim(v(0.05, y + 0.62, zb - 1.55 + 0.42 * g), v(-0.03, -0.12, 1.0), v(0.1, 1.0, 0.1)), 1.0, &hp)); }
        let n2 = s.head.w(v(0., -0.30, -0.26) * o.k); let n1 = n0.lerp(n2, 0.5) + s.chest.y * 0.03 - v(o.head.x * 0.35, 0., -0.01);
        let hand = [HandG::new(s.hand[0], 1.0, &o.hp[0]), HandG::new(s.hand[1], -1.0, &o.hp[1])];
        let jaw = s.head.w(v(0., -0.7 - 3.0 * o.mo, 0.2 + o.fwd * o.mo) * o.k);
        let mut d = Dolg { b, s, h, hand, o, nk: [n0, n1, n2], jaw, strips: vec![] }; d.mkstrips(); d
    }
    /// рёбра: 0 во впадине, 1 на гребне; c — в кости груди
    fn rib(&self, c: V3) -> f32 { let ax = c.x.abs(); let y = c.y + 0.42 * (ax - 0.02).max(0.0) + 1.1 * (ax - 0.08).max(0.0).powi(2) - 0.10 * (0.05 - c.z).max(0.0); let t = (y * TAU / 0.0385).cos() * 0.5 + 0.5; let t = t.powf(1.25); let msk = ss(0.195, 0.13, c.y + ax * 0.1) * ss(-0.235, -0.17, c.y + 0.18 * (0.13 - ax)) * ss(0.012, 0.040, ax); mix(0.55, t, msk) }
    fn torso(&self, p: V3) -> D {
        let c = self.s.chest.l(p); let e = self.s.pelvis.l(p); let m = c.mx(); let mut r = D::new();
        let b0 = cap(p, self.s.pelvis.o, self.s.chest.w(v(0., 0.17, 0.)), 0.20); if b0 > 0.12 { return D { d: b0, m: CHEST }; }
        // грудная клетка — длинная бочка, снизу рёберная дуга
        let mut d = ell(c, v(0., 0.0, -0.005), v(0.138, 0.255, 0.108));
        d = smax(d, -ell(c, v(0., -0.27, 0.10), v(0.092, 0.165, 0.10)), 0.045);
        d = smin(d, cone(m, v(0.02, 0.215, -0.02), v(self.b.sh - 0.012, 0.186, -0.018), 0.045, 0.026), 0.055); // трапеция
        d = smin(d, ell(m, v(0.075, 0.105, 0.070), v(0.075, 0.055, 0.030)), 0.05); // усохшая грудная мышца
        if d < 0.03 { d -= 0.0085 * (self.rib(c) - 0.55); d += 0.007 * bell(c.x, 0.0, 0.030) * ss(-0.15, -0.05, c.y) * ss(0.0, 0.05, c.z) * ss(0.2, 0.15, c.y); }
        d = smin(d, cone3(m, v(0.018, 0.205, 0.082), v(self.b.sh - 0.012, 0.222, 0.012), 0.0105, 0.0078, 0.012), 0.020); // ключица
        d = smax(d, -ell(m, v(0.085, 0.245, 0.045), v(0.055, 0.022, 0.035)), 0.03); // ямка над ключицей
        d = smin(d, sph(m, v(self.b.sh, 0.200, -0.006), 0.031), 0.025);
        for i in 0..2 { let u = self.s.uarm[i]; let a = self.s.chest.w(v(SG[i] * 0.085, 0.075, 0.055)); d = smin(d, cone(p, a, u.w(v(0., -0.13, 0.012)), 0.018, 0.010), 0.045); let a = self.s.chest.w(v(SG[i] * 0.110, 0.00, -0.03)); d = smin(d, cone(p, a, u.w(v(0., -0.10, -0.01)), 0.018, 0.012), 0.045); }
        r.add(d, CHEST);
        // живот — провал между рёбрами и тазом, тяжи прямых мышц
        let lo = self.s.pelvis.w(v(0., 0.02, -0.015)); let hi = self.s.chest.w(v(0., -0.10, -0.030)); let bl = limb(hi, lo, self.s.chest.z); let q = bl.l(p); let ln = (hi - lo).len(); let t = sat(-q.y / ln);
        let rx = mix(0.100, 0.082, t) - 0.026 * bell(t, 0.55, 0.5); let rz = mix(0.070, 0.062, t) - 0.012 * bell(t, 0.5, 0.45); let qq = v(q.x, 0.0, q.z); let k0 = v(qq.x / rx, 0.0, qq.z / rz).len(); let mut a = (k0 - 1.0) * rx.min(rz) * 0.95; a = a.max((q.y + ln * 0.5).abs() - ln * 0.5 - 0.03);
        if a < 0.03 { a -= 0.006 * bell(q.x.abs(), 0.032, 0.026) * ss(0.0, 0.03, q.z); a += 0.0035 * rings(q.y + 0.15 * q.x.abs(), 1.0, 0.038) * bell(t, 0.6, 0.5); }
        r.adds(a, PELV, 0.035);
        // таз — гребни костей
        let me = e.mx(); let mut g = ell(e, v(0., -0.015, -0.012), v(0.108, 0.105, 0.075)); g = smin(g, bez(me, v(0.035, 0.010, 0.062), v(0.098, 0.090, 0.066), v(0.112, 0.080, -0.04), 0.012, 0.013), 0.055); r.adds(g, PELV, 0.05);
        r
    }
    fn vn(&self, q: V3) -> f32 { veins(v(q.x, q.y * 0.6, q.z), 8.0) * ss(0.40, 0.62, noise(q * 5.0 + vs(2.0))) }
    fn skinbump(&self, q: V3, k: f32) -> f32 { let v0 = self.vn(q); -(0.0013 * v0 + 0.0030 * (noise(q * 24.0) - 0.5) + 0.0010 * (noise(q * 90.0) - 0.5)) * k }
    fn arm(&self, p: V3, i: usize, best: f32) -> D {
        let (u, f) = (self.s.uarm[i], self.s.farm[i]); let h = self.s.hand[i].o; let mut r = D::new();
        let b = cap(p, u.o, f.o, 0.045).min(cap(p, f.o, h, 0.045)); let hb = (p - self.hand[i].c).len() - self.hand[i].r;
        if b.min(hb) > best + 0.05 { return D { d: b.min(hb), m: UARM }; }
        let a = u.l(p); let l1 = self.b.uarm; let t = sat(-a.y / l1); let an = a.x.atan2(a.z);
        let mut d = cone3(a, v(0., 0., 0.), v(0., -l1, 0.), 0.031, 0.0235, 0.022); d = smin(d, ell(a, v(0., -l1 * 0.30, 0.008), v(0.024, 0.15, 0.026)), 0.02);
        if d < 0.03 { d -= 0.0035 * (an * 3.0 + t * 2.0).cos() * bell(t, 0.5, 0.5); d += self.skinbump(a + vs(3.0 * i as f32), 1.0); }
        r.add(d, UARM + i as u32);
        // локоть — шишки мыщелков
        let q = f.l(p); let el = cap(q, v(-0.016, 0.004, -0.002), v(0.016, 0.004, -0.002), 0.0150).min(sph(q, v(0., 0.012, -0.018), 0.0150)); r.adds(el, FARM + i as u32, 0.030);
        let l2 = self.b.farm; let t = sat(-q.y / l2); let an = q.x.atan2(q.z);
        let mut d = cone3(v(q.x, q.y, q.z * 1.18), v(0., -0.01, 0.), v(0., -l2, 0.), 0.024, 0.0265, 0.0165); if d < 0.03 { d += 0.0045 * bell(an, 0.15, 0.9) * bell(t, 0.62, 0.45); d -= 0.0028 * (an * 4.0).cos() * ss(0.35, 0.8, t); d += self.skinbump(q + vs(7.0 + 3.0 * i as f32), 1.1); }
        d = smin(d, cap(q, v(-0.016, -l2 + 0.012, 0.), v(0.016, -l2 + 0.012, 0.), 0.0125), 0.012); r.adds(d * 0.92, FARM + i as u32, 0.02);
        let (h, n) = self.hand[i].map(p, r.d.min(best)); r.adds(h, HAND + i as u32, 0.016); r.add(n, NAIL); r
    }
    fn leg(&self, p: V3, i: usize, best: f32) -> D {
        let (u, f, g) = (self.s.thigh[i], self.s.shin[i], self.s.foot[i]); let mut r = D::new(); let b = cap(p, u.o, f.o, 0.068).min(cap(p, f.o, g.o, 0.055)); let fb = (p - g.w(v(0., -0.05, 0.08))).len() - 0.22; if b.min(fb) > best + 0.05 { return D { d: b.min(fb), m: THIGH }; }
        let a = u.l(p); let l1 = self.b.thigh; let t = sat(-a.y / l1); let an = a.x.atan2(a.z);
        let mut d = cone3(a, v(0., 0., 0.), v(0., -l1, 0.), 0.056, 0.038, 0.031); if d < 0.03 { d -= 0.0055 * (an * 3.0 + 0.6 + t * 1.5).cos() * bell(t, 0.55, 0.5); d += self.skinbump(a + vs(13.0 + 3.0 * i as f32), 1.3); } r.add(d, THIGH + i as u32);
        // колено
        let q = f.l(p); let kn = smin(ell(q, v(0., 0.008, 0.024), v(0.024, 0.033, 0.022)), cap(q, v(-0.020, -0.008, 0.), v(0.020, -0.008, 0.), 0.0235), 0.022); r.adds(kn, SHIN + i as u32, 0.040);
        let l2 = self.b.shin; let t = sat(-q.y / l2); let an = q.x.atan2(q.z);
        let mut d = cone3(v(q.x, q.y, q.z), v(0., -0.02, 0.), v(0., -l2, 0.), 0.029, 0.027, 0.0185); d = smin(d, ell(q, v(0., -l2 * 0.28, -0.018), v(0.026, 0.14, 0.024)), 0.03); if d < 0.03 { d -= 0.006 * bell(an, 0.0, 0.7) * bell(t, 0.5, 0.55); d -= 0.0025 * (an * 4.0).cos() * ss(0.5, 0.9, t); d += self.skinbump(q + vs(19.0 + 3.0 * i as f32), 1.2); }
        d = smin(d, cap(q, v(-0.021, -l2 + 0.004, 0.), v(0.021, -l2 - 0.004, 0.), 0.015), 0.014); r.adds(d, SHIN + i as u32, 0.02);
        // ступня: длинные плюсны и расставленные пальцы
        let q = g.l(p); let mut d = cone(q, v(0., -0.02, 0.0), v(0., -0.060, 0.125), 0.024, 0.018); d = smin(d, ell(q, v(0., -0.055, -0.035), v(0.024, 0.030, 0.034)), 0.025); d = smin(d, bx(q, v(0., -0.066, 0.115), v(0.040, 0.012, 0.030), 0.012), 0.03);
        for j in 0..5 { let u = j as f32 / 4.0 - 0.5; let sg = -SG[i]; let x = sg * u * 0.078; let l = [0.085, 0.095, 0.085, 0.072, 0.055][4 - j.min(4)]; let l = if j == 4 { 0.080 } else { l }; let a = v(x * 0.9, -0.063, 0.130 - 0.02 * (0.5 - u)); let k = a + v(x * 0.25, 0.014, l * 0.55); let e = k + v(x * 0.12, -0.022, l * 0.42); let rr = if j == 4 { 0.0135 } else { 0.0100 };
            d = smin(d, cone(q, a, k, rr, rr * 0.95), 0.012); d = smin(d, cone(q, k, e, rr * 0.95, rr * 0.8), 0.003); if d < 0.05 { r.add(cone(q, e + v(0., 0.004, -0.004), e + v(0., -0.001, 0.014), rr * 0.6, rr * 0.25), NAIL); } }
        d = smax(d, -(q.y + 0.083), 0.004); if d < 0.03 { d -= 0.003 * (q.x * 230.0).cos() * bell(q.z, 0.07, 0.07) * ss(-0.05, -0.02, q.y); d += self.skinbump(q + vs(29.0), 0.8); } r.adds(d, FOOT + i as u32, 0.018); r
    }
    fn neck(&self, p: V3) -> f32 {
        let n = &self.nk; let mut d = bez(p, n[0], n[1], n[2], 0.040, 0.034); let c = self.s.chest;
        for x in [-1.0f32, 1.0] { d = smin(d, bez(p, c.w(v(x * 0.014, 0.212, 0.080)), n[1] + c.x * (x * 0.022) + c.z * 0.030, self.s.head.w(v(x * 0.44, -0.18, -0.12) * self.o.k), 0.0085, 0.0095), 0.012); d = smin(d, bez(p, c.w(v(x * 0.115, 0.195, -0.025)), n[0] + c.x * (x * 0.040) + c.y * 0.06, n[1].lerp(n[2], 0.7) + c.x * (x * 0.012), 0.016, 0.013), 0.045); }
        let a = c.w(v(0., 0.215, 0.066)); let b = n[1] + c.z * 0.036; let e = self.s.head.w(v(0., -0.55, 0.12 - 0.75 * ss(0.0, 0.12, self.o.mo)) * self.o.k); let mut t = bez(p, a, b, e, 0.013, 0.014); if t < 0.02 { t += 0.0025 * rings(c.l(p).y, 0.0, 0.0125); } d = smin(d, t, 0.012);
        if d < 0.02 { d += self.skinbump(c.l(p) + vs(41.0), 0.8); } d
    }
    /// остатки штанов
    fn rag(&self, p: V3, best: f32) -> f32 {
        let e = self.s.pelvis.l(p); let b0 = (p - self.s.pelvis.w(v(0., -0.08, 0.05))).len() - 0.33; let mut d = 9.0f32;
        if b0 > 0.06 && b0 > best { d = b0; } else {
            let dir = v(e.x, 0.0, e.z).norm(); d = ell(e, v(0., -0.025, -0.008), v(0.122, 0.115, 0.088));
            for i in 0..2 { let u = self.s.thigh[i]; let q = u.l(p); let t = -q.y / self.b.thigh; let mut s = cone(q, v(0., 0.02, 0.), v(0., -self.b.thigh * 0.55, 0.), 0.070, 0.066); let dr = v(q.x, 0.0, q.z).norm(); let hem = [0.40f32, 0.27][i] + 0.13 * noise(dr * 2.3 + vs(5.0 + i as f32)) + 0.05 * noise(dr * 8.0 + vs(2.0)); s = smax(s, (t - hem) * self.b.thigh, 0.006); d = smin(d, s, 0.05); }
            if d < 0.05 { let fo = ridge(v(e.x * 13.0 + e.y * 5.0, e.y * 6.0, e.z * 12.0), 2); d -= 0.014 * (fo - 0.4) + 0.003 * (noise(e * 45.0) - 0.5); d += 0.03 * ss(0.70, 0.76, noise(e * v(17.0, 13.0, 12.0) + vs(1.5))); }
            d = smax(d, e.y - 0.045 - 0.03 * noise(dir * 4.0) + 0.05 * e.x.abs(), 0.006) * 0.8; }
        for t in &self.strips { d = d.min(t.map(p, d.min(best))); } d
    }
    fn mkstrips(&mut self) {
        let f = self.o.ph; let lag = |k: f32, a: f32| v(a * (TAU * (f - 0.10 * k) + 0.6).cos(), 0.0, a * 0.8 * (TAU * 2.0 * (f - 0.08 * k)).sin() - 0.05 * self.o.fly); let mut out = vec![]; let th = self.s.thigh; let sh = self.s.shin; let fo = self.s.foot; let bl = self.b.thigh;
        let body = |q: V3| { let mut d = 9.0f32; for i in 0..2 { d = d.min(cone(q, th[i].o, sh[i].o, 0.074, 0.046)).min(cone(q, sh[i].o, fo[i].o, 0.044, 0.03)); } d }; let _ = bl;
        for (i, &(an, l, w)) in [(-0.10f32, 0.62f32, 0.030f32), (0.42, 0.40, 0.024), (-0.75, 0.50, 0.028), (1.05, 0.60, 0.030), (-1.45, 0.34, 0.024), (1.75, 0.42, 0.026), (2.7, 0.70, 0.045), (-2.6, 0.62, 0.045), (0.16, 0.30, 0.020)].iter().enumerate() {
            let n = self.s.pelvis.wd(v(an.sin(), 0.0, an.cos())); let a = self.s.pelvis.w(v(an.sin() * 0.108, 0.0, an.cos() * 0.074)); out.push(hang(a, l, w, n, i as f32 + 1.0, &|t| lag(t * 2.0, 0.055), &body)); }
        // обрывки на левом предплечье и правом запястье
        for (i, h, l, t) in [(1usize, 0.30f32, 0.30f32, 0.016f32), (1, 0.42, 0.44, 0.020), (0, 0.80, 0.24, 0.014)] { let b = self.s.farm[i]; let a = b.w(v(SG[i] * 0.022, -self.b.farm * h, 0.018)); let n = (b.z + b.x * SG[i]).norm(); let f0 = b.o; let f1 = self.s.hand[i].o; out.push(hang(a, l, t, n, 20.0 + h * 9.0, &|t| lag(t * 2.0 + 0.5, 0.045), &|q| cone(q, f0, f1, 0.028, 0.022))); }
        self.strips = out;
    }
    /// обмотка на предплечье
    fn wrap(&self, p: V3) -> f32 { let q = self.s.farm[1].l(p); let l = self.b.farm; let y = -q.y / l; if y < 0.18 || y > 0.60 { return ((y - 0.39).abs() - 0.21) * l + 0.01; } let an = q.x.atan2(q.z); let sp = (q.y / 0.034 + an / TAU + 100.0).fract(); let r = (q.x * q.x + (q.z * 1.12).powi(2)).sqrt(); smax(r - 0.0295 - 0.0035 * ss(0.0, 0.25, sp) * ss(1.0, 0.9, sp) - 0.002 * noise(q * 60.0) + 0.012 * ss(0.62, 0.70, noise(q * 26.0)), ((y - 0.40).abs() - 0.165 - 0.02 * noise(v(an.cos() * 3.0, an.sin() * 3.0, 1.0))) * l, 0.004) * 0.8 }
}
impl Figure for Dolg {
    fn map(&self, p: V3) -> D {
        // грубая граница всей фигуры
        let mut r = self.torso(p); if r.d < 0.03 && r.d > -0.02 { let c = self.s.chest.l(p); r.d += self.skinbump(c, 0.9); }
        // голова и шея
        let hb = cap(p, self.s.head.w(v(0., 0.25, 0.) * self.o.k), self.jaw, 0.95 * self.o.k + 0.02);
        if hb < r.d + 0.03 { let q = self.s.head.l(p) / self.o.k; let mut h = dhead(q, &self.h); h.d *= self.o.k; let n = self.neck(p); let k = 0.0; r.adds(n, NECK, 0.040); let _ = (k, q); if h.m == HEAD { r.adds(h.d, HEAD, 0.016); } else { r.join(h); } }
        else { r.add(self.neck(p), NECK); }
        for i in 0..2 { let a = self.arm(p, i, r.d); let k = 0.055 * ss(0.24, 0.05, (p - self.s.uarm[i].o).len()); if k > 0.0005 && a.m == UARM + i as u32 { r.adds(a.d, a.m, k); } else { r.join(a); } }
        let y = self.s.pelvis.o.y + 0.05; if p.y < y + r.d { for i in 0..2 { let a = self.leg(p, i, r.d); let k = 0.030 * ss(0.20, 0.05, (p - self.s.thigh[i].o).len()); if k > 0.0005 { r.adds(a.d, a.m, k); } else { r.join(a); } } }
        r.add(self.rag(p, r.d), RAG); r.add(self.wrap(p), RAG);
        // прижатие к стеклу: всё, что за плоскостью, расплющено
        if self.o.glass < 5.0 { r.d = smax(r.d, p.z - self.o.glass, 0.012); }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let i = if m >= UARM && m <= FOOT + 1 { ((m - UARM) % 2) as usize } else { 0 }; let s = &self.s;
        let flat = if self.o.glass < 5.0 { ss(0.006, 0.001, self.o.glass - p.z) * ss(0.6, 0.95, n.z) } else { 0.0 };
        let base = rgb(0x92938d); let wet = 0.22;
        let (q, mut red, mut dirt, mut dark): (V3, f32, f32, f32) = match m {
            HEAD => (s.head.l(p), 0.0, 0.15, 0.0), NECK => (s.chest.l(p) + vs(5.0), 0.1, 0.25, 0.0), CHEST | PELV => { let c = s.chest.l(p); let rb = self.rib(c); (c, 0.0, 0.25, if m == CHEST { 0.62 * ss(0.62, 0.10, rb) } else { 0.10 }) }
            5 | 6 => { let a = s.uarm[i].l(p); (a + vs(3.0 * i as f32), ss(0.07, 0.0, a.y + self.b.uarm) * 0.45, 0.3, 0.0) } 7 | 8 => { let a = s.farm[i].l(p); let t = -a.y / self.b.farm; (a + vs(7.0 + 3.0 * i as f32), ss(0.08, 0.0, t) * 0.45, 0.35 + 0.35 * t, 0.12 * t) }
            9 | 10 => { let a = s.hand[i].l(p); let t = sat((-a.y - 0.05) / 0.32); let mut kn = 0.0f32; for g in &self.hand[i].seg { kn = kn.max(ss(0.022, 0.009, (p - g.a).len())); } (a + vs(11.0), kn * 0.75, 0.55 + 0.35 * t, 0.10 + 0.50 * t * t * (1.0 - 0.6 * kn)) }
            11 | 12 => { let a = s.thigh[i].l(p); (a + vs(13.0 + 3.0 * i as f32), 0.0, 0.35, 0.0) } 13 | 14 => { let a = s.shin[i].l(p); let t = -a.y / self.b.shin; (a + vs(19.0 + 3.0 * i as f32), ss(0.07, 0.0, t.abs()) * 0.5, 0.35 + 0.5 * t, 0.10 * t) } 15 | 16 => (s.foot[i].l(p) + vs(29.0), 0.2, 0.9, 0.25),
            _ => (p, 0.0, 0.0, 0.0) };
        match m {
            NAIL => { let t = noise(p * 90.0); return Surf::new(rgb(0x6d614a).lerp(rgb(0x241d17), 0.55 * t)).spec(0.35, 24.0); }
            EYEB => { let q = skew(s.head.l(p) / self.o.k); let c = v(EX * q.x.signum(), EY, EZ); let nn = (q - c).norm(); let g = (self.h.gaze + v(-0.12 * q.x.signum(), -0.05, 0.)).norm(); let k = nn.dot(g); let vn = veins(q + vs(2.0), 9.0);
                let c = rgb(0x9a957f).lerp(rgb(0x7c3a30), 0.6 * vn * ss(0.95, 0.7, k)).lerp(rgb(0x98a29c), 0.6 * ss(0.74, 0.86, k)); return Surf { alb: c * if self.h.fine { 0.62 } else { 1.0 }, spec: 0.9, gloss: 70.0, sss: 0.1, emis: if self.h.fine { 0.08 } else { 0.45 } }; }
            TOOTH => { let q = skew(s.head.l(p) / self.o.k); let (yt, hh, _) = self.h.dims(); let y = (yt - 0.03 - q.y).min(q.y - (yt - hh + 0.04)); let t = fbm(v(q.x * 26.0, q.y * 7.0, q.z * 9.0), 3); let c = rgb(0xa99b78).lerp(rgb(0x4a3520), sat(0.75 * ss(0.40, 0.70, t) + 0.75 * ss(0.075, 0.0, y))); return Surf::new(c * (0.70 + 0.45 * noise(q * 45.0))).spec(0.50, 38.0).sss(0.2); }
            GUM | MAW => { let q = skew(s.head.l(p) / self.o.k); let (rd, _, ty) = self.h.rim(q); let dz = q.z - self.h.zs(q.x, ty); let deep = if m == MAW { ss(-0.10, -0.55, dz).max(0.92 * (1.0 - ss(0.03, 0.12, self.h.mo))) } else { 0.45 * ss(-0.15, -0.6, dz) }; let vn = veins(q, 5.0); let rg = rings(q.y + 0.4 * q.x * q.x, q.x, 0.13); let c = rgb(0x2b1213).lerp(rgb(0x573632), fbm(q * 7.0, 3)).lerp(rgb(0x1a080e), 0.7 * vn) * (0.60 + 0.5 * rg); let c = c.lerp(rgb(0x040203), sat(deep + if m == MAW { 0.25 * ss(-0.02, -0.2, rd) } else { 0.0 })); return Surf::new(c).spec(0.60 * (1.0 - 0.75 * deep), 30.0).sss(0.25 * (1.0 - deep)); }
            STR => { let q = skew(s.head.l(p) / self.o.k); let f = fbm(v(q.x * 38.0, q.y * 3.0, q.z * 38.0), 3); return Surf::new(rgb(0x5b4a44).lerp(rgb(0x2e1a1a), ss(0.30, 0.70, f))).spec(0.55, 26.0).sss(0.4); }
            SPIT => return Surf::new(rgb(0x5f5a4c)).spec(1.2, 60.0).sss(0.5),
            FING => { let q = s.head.l(p) / self.o.k; let f = fbm(q * 9.0, 3); return Surf::new(rgb(0x8d8478).lerp(rgb(0x3a2a24), ss(0.40, 0.72, f)) * (0.8 + 0.3 * noise(q * 40.0))).spec(0.35, 24.0).sss(0.35); } FNAIL => return Surf::new(rgb(0x2b2119)).spec(0.5, 30.0),
            RAG => { let e = s.pelvis.l(p); let g = fbm(e * 9.0, 3); let w = 0.85 + 0.3 * noise(v(e.x * 300.0, e.y * 90.0, e.z * 300.0)); let st = ss(0.35, 0.75, fbm(v(e.x * 13.0, e.y * 2.5, e.z * 13.0), 3)); let cr = sat(1.0 - self.map(p + n * 0.02).d / 0.02); let c = rgb(0x4a453b).lerp(rgb(0x241c16), st * 0.85).lerp(rgb(0x110e0c), ss(-0.12, -0.5, e.y) * 0.6) * (0.55 + 0.7 * g) * w * (1.0 - 0.6 * cr); return Surf::new(c).spec(0.30, 18.0); }
            _ => {}
        }
        // --- кожа ---
        let f1 = fbm(q * 7.0, 3); let f2 = fbm(q * 19.0 + vs(9.0), 3); let mut c = base * (0.72 + 0.50 * f1);
        c = c.lerp(rgb(0x6f6470), 0.55 * ss(0.46, 0.70, fbm(q * 5.0 + vs(21.0), 3))); c = c.lerp(rgb(0x9c8f6c), 0.45 * ss(0.50, 0.72, fbm(q * 4.0 + vs(51.0), 2)));
        c = c.lerp(rgb(0x42455a), 0.50 * self.vn(q)); c = c * (0.86 + 0.28 * noise(q * 120.0));
        { let ck = ss(0.90, 0.985, ridge(v(q.x * 34.0, q.y * 15.0, q.z * 34.0), 2)) * ss(0.42, 0.60, fbm(q * 6.0 + vs(71.0), 2)); c = c * (1.0 - 0.45 * ck); let sp = fbm(q * 31.0 + vs(6.0), 3) + 0.25 * (fbm(q * 5.0 + vs(16.0), 2) - 0.5); c = c.lerp(rgb(0x40302b), 0.65 * ss(0.66, 0.74, sp)); c = c.lerp(rgb(0x5a4a56), 0.55 * ss(0.62, 0.70, fbm(q * 11.0 + vs(61.0), 3))); let sr = ss(0.66, 0.70, noise(v(q.x * 9.0 + 3.0, q.y * 16.0, q.z * 9.0))) * ss(0.80, 0.95, ridge(v(q.x * 45.0 + q.y * 30.0, q.y * 6.0, q.z * 40.0), 1)); c = c.lerp(rgb(0x5e2f2a), 0.6 * sr); }
        if m == HEAD { let h = skew(s.head.l(p) / self.o.k); let a = h.mx(); let (rd, _, _) = self.h.rim(h); let fr = ss(0.10, 0.36, h.z); let op = sat(self.h.mo * 4.0);
            c = c.lerp(rgb(0x454860), 0.50 * veins(h + vs(4.0), 1.5) * ss(0.42, 0.62, fbm(h * 1.7 + vs(3.0), 2)));
            let er = v((a.x - EX - 0.01) * 0.85, h.y - EY, 0.0).len(); c = c.lerp(rgb(0x2c2228), 0.88 * ss(0.21, 0.07, er) * fr); c = c.lerp(rgb(0x55302c), 0.5 * ss(0.075, 0.055, er) * fr);
            c = c * (1.0 - 0.45 * ss(0.05, 0.0, cone(a, v(0.10, -0.16, 0.60), v(0.27, -0.55, 0.42), 0.0, 0.0)) * fr); c = c * (1.0 - 0.35 * bell(a.x, 0.42, 0.16) * bell(h.y, -0.42, 0.25)); // впадины темнее
            let cr = noise(v(h.x * 22.0, h.y * 9.0, rd * 3.0)); c = c.lerp(rgb(0x5c4340), sat(ss(0.20, 0.0, rd) * (0.25 + 0.75 * cr)) * fr * (0.55 + 0.35 * op)); c = c.lerp(rgb(0x120a0b), 0.96 * ss(mix(0.020, 0.035, op), 0.0, rd) * fr); red *= 0.0;
            if self.h.mo > 0.1 { let sv = noise(v(h.x * 10.0, h.y * 1.0, 2.0)); c = c * (1.0 - 0.35 * ss(-0.5, -0.9, h.y) * ss(0.35, 0.6, sv)); }
            if self.h.fine { let ce = cell(h * v(30.0, 34.0, 30.0)); c = c * (1.0 - 0.30 * ss(0.34, 0.12, ce.0)); let sc = ss(0.50, 0.64, fbm(h * 2.3 + vs(5.0), 3)); c = c.lerp(rgb(0x62493f), 0.45 * sc * ridge(h * 9.0, 3)); c = c * (0.80 + 0.4 * noise(h * 60.0)); let sp = cell(h * 5.0); c = c.lerp(rgb(0x4a3a30), 0.6 * ss(0.20, 0.12, sp.0) * sp.2); }
            dirt *= ss(0.35, 0.6, fbm(h * 2.0, 2)); dark = 0.0; }
        if m == CHEST { let a = s.chest.l(p); dark += 0.30 * bell(a.x, 0.0, 0.03) * ss(0.0, 0.05, a.z); }
        c = c.lerp(rgb(0x7f4b44), red * 0.38); let dm = ss(0.40, 0.66, f2) * dirt; c = c.lerp(rgb(0x2b251d), sat(dm * 0.95)); c = c * (1.0 - sat(dark));
        { let e = if self.h.fine { 0.007 } else { 0.012 }; let g = sat(1.0 - self.map(p + n * e).d / e); c = c.lerp(c * v(0.30, 0.26, 0.24), sat(g * 1.5)); }
        // мокрые потёки
        let dr = ss(0.60, 0.74, noise(v(q.x * 55.0, q.y * 2.2, q.z * 55.0))); c = c * (1.0 - 0.22 * dr);
        c = c.lerp(rgb(0xc9c0b0), 0.55 * flat);
        Surf::new(c).spec(wet + 0.25 * dr, 22.0).sss(0.40)
    }
}
// ---------------- движение ----------------
fn wr(a: f32, c: f32) -> f32 { let mut d = (a - c).rem_euclid(1.0); if d > 0.5 { d -= 1.0; } d }
fn wb(a: f32, c: f32, w: f32) -> f32 { let t = sat(1.0 - wr(a, c).abs() / w); t * t * (3.0 - 2.0 * t) }
/// след стопы: (z, подъём, наклон) для фазы шага q; опора 0..st
fn step(q: f32, st: f32, a: f32, up: f32) -> (f32, f32, f32) { if q < st { let t = q / st; (a * (1.0 - 2.0 * t), 0.0, 0.0) } else { let t = (q - st) / (1.0 - st); let e = t * t * (3.0 - 2.0 * t); (a * (2.0 * e - 1.0), up * (PI * t.powf(0.80)).sin(), 0.0) } }
fn walk_pose(f: f32) -> Po {
    let mut o = Po::default(); o.ph = f; let s = (f * TAU).sin(); let c = (f * TAU).cos();
    // вес на ноге 0 при f около .25, на ноге 1 — .75; опорное колено подламывается, таз проваливается
    let bk0 = wb(f, 0.17, 0.17); let bk1 = wb(f, 0.67, 0.17); o.py = 1.335 - 0.085 * bk0 - 0.050 * bk1; o.sway = -0.055 * s; o.proll = 0.075 * s; o.roll = -0.14 * s - 0.05 * bk0; o.twist = -0.16 * c; o.ptwist = 0.12 * c;
    o.lean = 0.05 + 0.05 * (bk0 + bk1); o.hunch = 0.24 + 0.06 * bk0;
    for i in 0..2 { let q = (f + 0.5 * i as f32).rem_euclid(1.0); let (z, y, _) = step(q, 0.56, 0.24, 0.24); let toe = wb(q, 0.62, 0.12); let bk = [bk0, bk1][i];
        o.ank[i] = v(SG[i] * (0.115 - 0.02 * bk), 0.085 + y + 0.055 * toe, z - 0.06); o.fp[i] = 0.18 * wb(q, 0.97, 0.08) - 0.65 * toe - 0.35 * wb(q, 0.75, 0.15);
        o.kpole[i] = v(SG[i] * (0.18 - 1.05 * bk + 0.35 * wb(q, 0.76, 0.2)), 0.0, 1.0);
        // руки — маятники с запаздыванием
        let ph = ((f - 0.07) + 0.5 * i as f32) * TAU; let sw = -ph.cos(); let sh = SG[i];
        o.wrist[i] = v(sh * (0.315 + 0.02 * (ph * 1.0).sin()) + o.sway * 1.1 - 0.05 * s, 0.575 - 0.05 * [bk0, bk1][1 - i] - 0.03 * bk + 0.02 * sw.abs(), 0.10 + 0.20 * sw); o.epole[i] = v(sh * 1.0, 0.0, -0.75);
        o.hdir[i] = v(-sh * 0.06 - 0.10 * s, -1.0, 0.10 + 0.22 * ((f - 0.17 + 0.5 * i as f32) * TAU).cos() * -1.0); o.hback[i] = v(sh * 0.75, 0.0, 0.8);
        o.hp[i].c = [0.14 + 0.08 * ((f + 0.3 * i as f32) * TAU * 2.0).sin(), 0.26, 0.20]; }
    // голова подвешена набок, на девятом кадре дёргается
    let tw = wb(f, 0.79, 0.085); o.head = v(0.075 - 0.030 * s - 0.03 * tw, 0.215 - 0.012 * (bk0 + bk1), 0.085); o.hrot = [0.16 - 0.04 * c, -0.05 + 0.10 * s + 0.25 * tw, -0.58 - 0.07 * s + 0.42 * tw]; o.gaze = v(0.0, 0.05, 1.0); o
}
fn rage_pose(f: f32) -> Po {
    let mut o = Po::default(); o.ph = f; o.fly = 2.0; let s = (f * TAU).sin(); let c = (f * TAU).cos(); let bk0 = wb(f, 0.17, 0.2); let bk1 = wb(f, 0.67, 0.2); let c2 = (f * TAU * 2.0).cos();
    o.py = 1.20 - 0.07 * (bk0 + bk1); o.z = -0.50; o.sway = -0.07 * s; o.proll = 0.10 * s; o.roll = -0.16 * s; o.twist = -0.22 * c; o.ptwist = 0.18 * c; o.lean = 0.62; o.hunch = 0.60 + 0.05 * c2;
    for i in 0..2 { let q = (f + 0.5 * i as f32).rem_euclid(1.0); let (z, y, _) = step(q, 0.45, 0.26, 0.42); let toe = wb(q, 0.52, 0.12); let sh = SG[i];
        o.ank[i] = v(sh * (0.17 + 0.06 * wb(q, 0.72, 0.25)), 0.085 + y + 0.05 * toe, z - 0.22); o.fp[i] = -0.7 * toe - 0.5 * wb(q, 0.72, 0.2); o.kpole[i] = v(sh * (0.60 - 0.9 * [bk0, bk1][i]), 0.0, 1.0);
        let g = ((f + 0.5 * i as f32) * TAU).cos(); // руки хватают воздух по очереди
        o.wrist[i] = v(sh * (0.43 - 0.06 * g) + 0.5 * o.sway, 1.30 + 0.20 * g, 0.98 + 0.22 * g); o.epole[i] = v(sh * 0.85, 0.95 + 0.3 * g, 0.0); o.hdir[i] = v(-sh * (0.10 + 0.12 * g), 0.80, 0.34 + 0.22 * g); o.hback[i] = v(sh * 0.25, 0.45, -0.85);
        o.hp[i].c = [-0.12 + 0.10 * g, 0.50 + 0.18 * g, 0.45 + 0.1 * g]; o.hp[i].spread = 0.46; o.hp[i].thumb = 1.0; o.hp[i].fl = 0.28; o.hp[i].jit = 0.18; }
    o.head = v(0.02 - 0.03 * s, 0.13, 0.25 + 0.02 * c); o.hrot = [-0.04 + 0.06 * (f * TAU * 2.0).sin(), 0.08 * s, -0.22 - 0.14 * s + 0.22 * wb(f, 0.4, 0.12)]; o.mo = 0.90 + 0.08 * c2; o.fwd = 0.45; o.wide = 0.20; o.lid = 1.7; o
}
fn scare_pose(f: f32) -> Po {
    let i = f * 4.0; let n = (i + 0.5) as usize & 3; let mut o = Po::default(); o.lean = 0.35; o.hunch = 0.35; o.py = 1.20; o.fine = true; o.mo = [0.0, 0.13, 0.28, 0.45][n]; o.fwd = 2.0; o.wide = 0.22; o.head = v(0.0, 0.22 + [0.0, 0.012, 0.030, 0.055][n], 0.12 + [0.0, 0.02, 0.045, 0.08][n]); o.hrot = [[0.06, 0.0, -0.10, -0.20][n], 0.03, [-0.22, -0.15, -0.06, 0.03][n]]; o.lid = [1.0, 1.15, 1.35, 1.6][n]; o.grab = [0.0, 0.0, 0.55, 1.0][n]; o
}
fn glass_pose(f: f32) -> Po {
    let n = (f * 4.0 + 0.5) as usize & 3; let j = |k: i32| h3(n as i32, k, 91) - 0.5; let mut o = Po::default(); o.ph = f; o.glass = 0.30; o.py = 1.10; o.z = -0.42; o.lean = 0.42; o.hunch = 0.62; o.roll = 0.10; o.sway = -0.03; o.proll = -0.05;
    o.ank = [v(-0.16, 0.085, -0.45), v(0.15, 0.085, -0.62)]; o.kpole = [v(-0.45, 0., 1.), v(0.25, 0., 1.)];
    o.wrist = [v(-0.735 + 0.02 * j(1), 1.27 + 0.05 * j(2), 0.262), v(0.745 + 0.02 * j(3), 1.36 + 0.05 * j(4), 0.262)]; o.epole = [v(-1.0, 0.9, -0.3), v(1.0, -0.2, -0.6)];
    o.hdir = [v(0.05 + 0.12 * j(5), 1.0, 0.02), v(-0.12 + 0.12 * j(6), 1.0, 0.02)]; o.hback = [v(0., 0., -1.); 2]; for i in 0..2 { o.hp[i].c = [-0.02, 0.03 + 0.10 * (j(7 + i as i32) + 0.5), 0.04]; o.hp[i].spread = 0.34 + 0.12 * j(9 + i as i32); o.hp[i].thumb = 0.95; o.hp[i].jit = 0.10; }
    o.mo = [0.20, 0.30, 0.44, 0.27][n]; o.fwd = -0.62; o.wide = 0.18; o.lid = 1.7; o.k = 0.118; o.hrot = [-0.13 + 0.05 * j(11), 0.05 + 0.10 * j(12), 0.34 + 0.12 * j(13)]; o.head = v(0.0, 0.0, 0.0); o.tgt = Some(v(0.015 + 0.02 * j(14), 1.655 + 0.012 * j(15), 0.30 - 0.60 * 0.118)); o
}
fn face_pose() -> Po { let mut o = walk_pose(0.0); o.hrot = [0.10, 0.0, -0.34]; o.head = v(0.045, 0.205, 0.09); o.lid = 1.45; o.fine = true; o }
fn main() {
    let fh = Dolg::new(face_pose()).s.head.o; let fct = v(fh.x - 0.015, fh.y - 0.035, fh.z);
    let sc = |f: f32| Dolg::new(scare_pose(f)); let hc = sc(0.0).s.head.o; let sct = v(hc.x + 0.005, hc.y - 0.022, hc.z);
    let bx = |o: Po| -> Box<dyn Figure> { Box::new(Dolg::new(o)) };
    go("dolgovyaz", vec![
        Clip { name: "walk", n: 12, cam: Cam::walk(1.30, 2.62, false), make: Box::new(move |f| bx(walk_pose(f))) },
        Clip { name: "rage", n: 8, cam: Cam::walk(2.0, 2.62, false), make: Box::new(move |f| bx(rage_pose(f))) },
        Clip { name: "glass", n: 4, cam: Cam::walk(2.20, 2.62, false), make: Box::new(move |f| bx(glass_pose(f))) },
        Clip { name: "scare", n: 4, cam: Cam::close(sct, 0.27, 0.62, 480, 480), make: Box::new(move |f| bx(scare_pose(f))) },
        Clip { name: "face", n: 1, cam: Cam::close(fct, 0.44, 3.0, 96, 112), make: Box::new(move |_| bx(face_pose())) },
    ]);
}
