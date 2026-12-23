//! Демон «Мясник»: 2.15 м, гора мяса в клеёнчатом фартуке, сшитый мешок с одной дырой, ржавый тесак.
use art::prelude::*;
#[path = "../shared/demon.rs"] mod demon;
use demon::*;
use std::f32::consts::{PI, TAU};

const SACK: u32 = 1; const SHIRT_: u32 = 2; const UARM: u32 = 3; const FARM: u32 = 5; const HAND: u32 = 7; const GLOVE: u32 = 9; const APR: u32 = 10; const TROU: u32 = 11; const BOOT: u32 = 12; const ROPE: u32 = 13; const BLADE: u32 = 14; const HNDL: u32 = 15; const HOOK: u32 = 16; const THREAD: u32 = 17; const EYEM: u32 = 18; const FLESH: u32 = 19;
const MAW: u32 = 20; const GUM: u32 = 21; const TOOTH: u32 = 22; const TONG: u32 = 23; const SPIT: u32 = 24; const NAIL: u32 = 25; const RAGC: u32 = 26;

fn body() -> Body { Body { sh: 0.335, hip: 0.150, thigh: 0.470, shin: 0.455, uarm: 0.40, farm: 0.37, torso: 0.74, neck: 0.1, head: 1.0, chest: 0.36, depth: 0.25, waist: 0.38, pelv: 0.30, belly: 0.0, bust: 0.0, limb: 2.0 } }

// ---------------- голова в мешке (метры, в кости головы) ----------------
const SR: f32 = 0.145; // радиус развёртки мешка
#[derive(Clone)] struct Hd { mo: f32, br: f32, fwd: f32, eye: V3, gaze: V3, lid: f32, fine: bool, thr: Vec<Seg>, spit: Vec<Seg>, flap: f32 }
const S1: [(f32, f32); 6] = [(0.004, 0.185), (-0.014, 0.110), (0.008, 0.055), (-0.006, -0.010), (0.006, -0.060), (-0.012, -0.160)];
const S2: [(f32, f32); 6] = [(-0.190, -0.050), (-0.110, -0.072), (-0.050, -0.060), (0.020, -0.074), (0.090, -0.060), (0.190, -0.080)];
const S3: [(f32, f32); 4] = [(0.006, 0.070), (0.060, 0.092), (0.130, 0.078), (0.210, 0.095)];
const S4: [(f32, f32); 3] = [(-0.105, 0.036), (-0.066, 0.024), (-0.026, 0.034)]; // зашитый второй глаз
const S5: [(f32, f32); 4] = [(-0.012, 0.105), (-0.070, 0.090), (-0.140, 0.112), (-0.210, 0.100)];
const S6: [(f32, f32); 4] = [(0.060, -0.066), (0.072, -0.105), (0.066, -0.140), (0.075, -0.170)];
const EU: f32 = 0.056; const EV: f32 = 0.022;
fn py(s: &[(f32, f32)], u: f32) -> f32 { if u <= s[0].0.min(s[s.len() - 1].0) { return if s[0].0 < s[s.len() - 1].0 { s[0].1 } else { s[s.len() - 1].1 }; } for k in 0..s.len() - 1 { let (mut a, mut b) = (s[k], s[k + 1]); if a.0 > b.0 { std::mem::swap(&mut a, &mut b); } if u >= a.0 && u <= b.0 { return mix(a.1, b.1, (u - a.0) / (b.0 - a.0)); } } if s[0].0 > s[s.len() - 1].0 { s[0].1 } else { s[s.len() - 1].1 } }
fn uv(q: V3) -> (f32, f32) { (q.x.atan2(q.z + 0.02) * SR, q.y) }
fn sack0(q: V3, mo: f32, br: f32, fwd: f32) -> f32 {
    let mut d = ell(q, v(0., 0.005, 0.0), v(0.136, 0.168, 0.150)); let jd = 0.105 * mo;
    d = smin(d, ell(q, v(0., -0.080 - jd * 0.75, 0.040 + 0.5 * fwd * mo), v(0.112 + 0.012 * mo, 0.092 + jd * 0.55, 0.112 + 0.5 * fwd * mo)), 0.05);
    d = smin(d, cone(q, v(-0.075, 0.105, -0.02), v(-0.142, 0.190, -0.03), 0.052, 0.013), 0.07); d = smin(d, bez(q, v(0.080, 0.100, -0.02), v(0.150, 0.170, -0.01), v(0.190, 0.095, 0.02), 0.050, 0.014), 0.06); // углы мешка
    d = smin(d, cone(q, v(0., -0.11, 0.0), v(0., -0.190, -0.01), 0.100, 0.090), 0.04); d = smin(d, ell(q, v(0., -0.245, -0.01), v(0.170, 0.055, 0.150)), 0.030);
    if br.abs() > 0.001 { let p = ell(q, v(0., -0.070, 0.185), v(0.058, 0.034, 0.050)); if br > 0.0 { d = smax(d, -(p + 0.018 * (1.0 - br)), 0.035); } else { d = smin(d, ell(q, v(0., -0.070, 0.135), v(0.055, 0.040, 0.030)), 0.03 * -br + 0.001); } }
    d
}
impl Hd {
    /// точка на поверхности мешка по развёртке, утопленная на dep
    fn at(&self, u: f32, w: f32, dep: f32) -> V3 { let a = u / SR; let dir = v(a.sin(), 0.0, a.cos()); let mut t = 0.32; let o = v(0.0, w, -0.02); for _ in 0..60 { let d = sack0(o + dir * t, self.mo, 0.0, self.fwd) + dep; if d < 0.0004 { break; } t -= d * 0.8; if t < 0.0 { break; } } o + dir * t }
    /// разрыв на месте рта: <0 внутри. grow — запас
    fn tear(&self, u: f32, w: f32, jag: f32) -> f32 { if self.mo < 0.02 { return 9.0; } let ww = 0.050 + 0.058 * ss(0.0, 0.6, self.mo); let k = (1.0 - (u / ww) * (u / ww)).max(-1.0); let n = |s: f32| (noise(v(u * 34.0, s, 1.0)) - 0.5) * 0.030 + (noise(v(u * 120.0, s, 5.0)) - 0.5) * 0.012; let kk = if k > 0.0 { k.sqrt() } else { k };
        let t = -0.062 + 0.040 * self.mo * kk + jag * n(2.0) * self.mo.min(0.5) * 2.0; let b = -0.066 - 0.190 * self.mo * kk + jag * n(7.0) * self.mo.min(0.5) * 2.0; (w - t).max(b - w).max((u.abs() - ww) * 0.8) }
    fn mouth(&self) -> (f32, f32) { (-0.050 + 0.030 * self.mo, -0.066 - 0.170 * self.mo) }
    fn build(&mut self) {
        self.eye = self.at(EU, EV, 0.0285) + v(0.005, 0.0, 0.0); if self.mo < 0.05 { return; } let rn = |i: i32, k: i32| h3(i, 71, k) - 0.5; let (yt, yb) = self.mouth();
        for i in 0..9 { let u = (i as f32 - 4.0) * 0.0195 + 0.006 * rn(i, 1); let ww = 0.050 + 0.058 * ss(0.0, 0.6, self.mo); let k = (1.0 - (u / ww).powi(2)).max(0.0).sqrt(); if k < 0.1 { continue; }
            let a = self.at(u, -0.060 + 0.044 * self.mo * k + 0.006, -0.002); let b = self.at(u + 0.02 * rn(i, 2), -0.068 - 0.19 * self.mo * k - 0.004, -0.002); let whole = rn(i, 3).abs() < 0.13 + 0.25 * (0.5 - self.mo).max(0.0);
            if whole { self.thr.push(Seg { a, b, r1: 0.0024, rm: 0.0, r2: 0.0020 }); } else { let l = 0.018 + 0.030 * (rn(i, 4) + 0.5); let m = a + v(0.006 * rn(i, 5), -l * 0.6, 0.010); self.thr.push(Seg { a, b: m, r1: 0.0024, rm: 0.0, r2: 0.0018 }); self.thr.push(Seg { a: m, b: m + v(0.01 * rn(i, 6), -l * 0.6, 0.002), r1: 0.0018, rm: 0.0, r2: 0.0010 }); self.thr.push(Seg { a: b, b: b + v(0.008 * rn(i, 7), -0.012, 0.012), r1: 0.0022, rm: 0.0, r2: 0.0012 }); } }
        for i in 0..5 { let x = 0.065 * rn(i, 8) * 2.0; let a = v(x, yt - 0.018, 0.118 - 3.0 * x * x); let b = v(x * 0.8 + 0.03 * rn(i, 9), yb + 0.022, 0.118 + self.fwd * self.mo - 3.0 * x * x); let m = a.lerp(b, 0.55) + v(0.010 * rn(i, 10), 0.0, -0.012); let mut p = a; for j in 1..=6 { let q = j as f32 / 6.0; let c = a.lerp(m, q).lerp(m.lerp(b, q), q); let w = |q: f32| 0.0006 + 0.0022 * (q * 2.0 - 1.0).abs().powi(4); self.spit.push(Seg { a: p, b: c, r1: w(q - 1.0 / 6.0), rm: 0.0, r2: w(q) }); p = c; } }
    }
    fn map(&self, q: V3) -> D {
        let mut r = D::new(); let d0 = sack0(q, self.mo, self.br, self.fwd); if d0 > 0.10 { return D { d: d0 - 0.035, m: SACK }; } let (u, w) = uv(q); let dir = v(q.x, 0.0, q.z).norm(); let mut c = d0; let front = q.z > -0.02;
        // складки: от стяжки на шее, к углам, общее помятие
        let pin = (w + 0.182).abs(); let nk = ss(0.17, 0.02, pin); let fo = ridge(v(dir.x * 3.6 + 2.0, w * 2.0, dir.z * 3.6), 2); let cr = ridge(v(q.x * 11.0 + q.y * 5.0, q.y * 13.0 - q.x * 6.0, q.z * 9.0), 2); let sg = if q.x < 0.0 { 1.0 } else { 0.7 }; let dg = ridge(v((q.x.abs() * 0.75 - q.y * 0.65) * 26.0, (q.x.abs() * 0.65 + q.y * 0.75) * 5.0, q.x.signum()), 2) * ss(0.05, 0.13, q.y + 0.5 * (q.x.abs() - 0.06)) * sg;
        c -= 0.020 * nk * (fo - 0.5) + 0.0075 * (cr - 0.40) + 0.012 * (dg - 0.2) * ss(0.0, 0.3, dg); c += 0.012 * ss(0.030, 0.0, pin) - 0.004 * noise(q * 14.0);
        let mut th = 9.0f32; if front && d0 < 0.05 { let mut sm = 9.0f32; for (i, s) in [&S1[..], &S2[..], &S3[..], &S4[..], &S5[..], &S6[..]].iter().enumerate() { let f = if i == 1 && self.mo > 0.02 { 0.0 } else { 1.0 }; let (a, b) = stitch(u, w, c, s, 0.0185, [0.0085, 0.0105, 0.0085, 0.0100, 0.0080, 0.0075][i], if self.fine { 0.0019 } else { 0.0026 }, i as i32 * 13 + 5); sm = sm.min(a); let tr = if self.mo > 0.02 { self.tear(u, w, 1.0) } else { 9.0 }; if f > 0.0 && tr > 0.009 || tr > 0.018 && u.abs() > 0.06 { th = th.min(b); } }
            c += 0.0065 * ss(0.0085, 0.0, sm) - 0.0040 * bell(sm, 0.012, 0.008) - 0.0025 * noise(v(u * 90.0, w * 90.0, 1.0)) * ss(0.02, 0.006, sm); if self.mo > 0.02 { let t = self.tear(u, w, 1.0); c -= 0.010 * ss(0.030, 0.004, t) * self.mo * (0.5 + noise(v(u * 50.0, w * 20.0, 3.0))); } }
        if self.fine && d0 < 0.03 { let (a, b) = ((u * TAU / 0.0052).sin(), (w * TAU / 0.0052).sin()); c -= 0.00055 * (a * b); }
        // дыра для глаза и разрыв: ткань срезана, под ней мясо
        if front { let e = v((u - EU) / 0.031, (w - EV) / 0.0245, 0.0).len() - 1.0; let e = e * 0.026 + 0.0045 * (noise(v(u * 160.0, w * 160.0, 2.0)) - 0.5) + 0.005 * (noise(v(u * 60.0, w * 60.0, 7.0)) - 0.5); let hole = e.min(self.tear(u, w, 1.0) * 0.8); c = smax(c, -hole, 0.0025); c = c.max(-(d0 + 0.030)); }
        r.add(c * 0.72, SACK); r.add(th * 0.85, THREAD);
        // верёвка на шее
        let rp = |y0: f32| { let y = w + y0 + 0.006 * (dir.x * 3.0).sin(); (v(c - 0.004, y, 0.0).len() - 0.0085 + 0.0014 * (u * 420.0 + y * 300.0).sin()) * 0.8 }; r.add(rp(0.176).min(rp(0.192)), ROPE);
        if !front || d0 > 0.03 { return r; }
        // --- плоть под мешком
        let ie = d0 + 0.0135; let mut f = ie + 0.003 * (fbm(q * 45.0, 2) - 0.5); let ed = q - self.eye; let en = v((EU / SR).sin(), 0.0, (EU / SR).cos()); let ex = v(en.z, 0., -en.x);
        let (ea, eb) = (ed.dot(ex), ed.y); f = smax(f, -(v(ea, eb, 0.0).len() - 0.012).max(-(d0 + 0.05)), 0.018); let ap = v(ea / 0.0195, (eb + 0.10 * ea) / (0.0115 * self.lid), 0.0).len() - 1.0; let ld = smax(ed.len() - 0.0262, -(ap * 0.0115), 0.003); f = smin(f, ld, 0.010); f = smax(f, -(ap * 0.0115).max(-(ed.dot(en) + 0.004)), 0.003);
        if self.mo > 0.02 {
            let (yt, yb) = self.mouth(); let ww = 0.040 + 0.050 * ss(0.0, 0.6, self.mo); let yc = (yt + yb) * 0.5; let hh = (yt - yb) * 0.5; let t = sat((yt - q.y) / (yt - yb)); let zf = self.fwd * self.mo * t; let mh = ell(v(q.x, q.y, 0.0), v(0., yc, 0.), v(ww, hh.max(0.004), 9.0)) + 0.004 * (noise(v(q.x * 60.0, q.y * 60.0, 3.0)) - 0.5);
            f -= 0.010 * bell(mh, 0.007, 0.012) * (0.7 + 0.6 * noise(v(q.x * 90.0, q.y * 25.0, 1.0))); // разбитая губа
            let cav = smax(mh, -(q.z - zf - 0.005), 0.02); let inn = -cav > f - 0.002 && q.z - zf < 0.115; f = smax(f, -cav, 0.006); r.add(f * 0.8, if inn { MAW } else { FLESH });
            let k = 0.155; let aw = ww * 0.86 / k; let (g, t1) = arch(v(q.x, q.y - (yt - 0.004), q.z - 0.121) / k, aw, 0.42, 5, self.fine); r.adds(g * k, GUM, 0.004); r.add(t1 * k, TOOTH); let (g, t2) = arch(v(q.x, -(q.y - (yb + 0.005)), q.z - 0.121 - self.fwd * self.mo) / k, aw, 0.42, 29, self.fine); r.adds(g * k, GUM, 0.004); r.add(t2 * k, TOOTH);
            let tg = { let y = yb + 0.018 + 0.010 * self.mo; let z = 0.045 + self.fwd * self.mo * 0.8; let mut d = ell(q, v(0.004, y, z), v(0.036, 0.016 + 0.008 * self.mo, 0.060)); d = smax(d, -cone(q, v(0.004, y + 0.028, z + 0.06), v(0.004, y + 0.026, z - 0.05), 0.007, 0.007), 0.012); d + 0.002 * (noise(q * 210.0) - 0.5) }; r.add(tg * 0.8, TONG);
            let mut s = 9.0f32; for g in &self.thr { s = s.min(cone(q, g.a, g.b, g.r1, g.r2)); } r.add(s, THREAD); let mut s = 9.0f32; for g in &self.spit { s = s.min(cone(q, g.a, g.b, g.r1, g.r2)); } r.add(s, SPIT);
        } else { r.add(f * 0.8, FLESH); }
        r.add(ed.len() - 0.0235, EYEM); r
    }
}

// ---------------- фигура ----------------
#[derive(Clone)] struct Po { py: f32, sway: f32, z: f32, lean: f32, hunch: f32, twist: f32, ptwist: f32, roll: f32, proll: f32, head: V3, hrot: [f32; 3], wrist: [V3; 2], hdir: [V3; 2], hback: [V3; 2], epole: [V3; 2], ank: [V3; 2], fp: [f32; 2], ftw: [f32; 2], kpole: [V3; 2], hp: [HandP; 2], jig: V3, flap: V3, mo: f32, br: f32, fwd: f32, lid: f32, gaze: V3, fine: bool, glass: f32, bdir: V3, bedge: V3, cleaver: bool, vig: f32, vc: V3, tgt: Option<V3> }
fn hp0(seed: f32) -> HandP { HandP { fl: 0.132, pl: 0.118, pw: 0.060, fr: 0.0205, c: [0.55, 0.75, 0.5], spread: 0.10, claw: 0.0, seed, jit: 0.16, thumb: 0.6, knob: 1.04 } }
impl Default for Po { fn default() -> Self { Po { py: 0.985, sway: 0.0, z: 0.0, lean: 0.05, hunch: 0.16, twist: 0.0, ptwist: 0.0, roll: 0.0, proll: 0.0, head: v(0.035, 0.235, 0.135), hrot: [0.04, 0.0, -0.08], wrist: [v(-0.60, 0.98, 0.10), v(0.60, 0.98, 0.08)], hdir: [v(0.05, -1.0, 0.1), v(-0.1, -1.0, 0.15)], hback: [v(-0.35, 0.0, 0.95), v(0.55, 0.0, 0.8)], epole: [v(-0.9, 0., -0.7), v(0.9, 0., -0.7)],
    ank: [v(-0.19, 0.105, 0.0), v(0.19, 0.105, 0.0)], fp: [0.0; 2], ftw: [0.30; 2], kpole: [v(-0.3, 0., 1.), v(0.3, 0., 1.)], hp: [HandP { c: [0.9, 1.1, 0.7], ..hp0(1.0) }, hp0(2.0)], jig: vs(0.0), flap: vs(0.0), mo: 0.0, br: 0.4, fwd: 0.03, lid: 1.0, gaze: v(0., 0., 1.), fine: false, glass: 9.0, bdir: v(0.05, -1.0, 0.1), bedge: v(-1.0, 0., 0.), cleaver: true, vig: 9.0, vc: vs(0.0), tgt: None } } }
struct Myas { b: Body, s: Skel, h: Hd, hand: [HandG; 2], o: Po, bel: V3, cl: Bone, hooks: Vec<(V3, f32, f32)>, strips: Vec<Strip> }
impl Myas {
    fn new(o: Po) -> Myas {
        let b = body(); let p = Pose { free: true, py: o.py, sway: o.sway, lean: o.lean, hunch: o.hunch, twist: o.twist, ptwist: o.ptwist, roll: o.roll, proll: o.proll, ..Default::default() }; let mut s = skel(&b, &p); s.shift(v(0., 0., o.z));
        for i in 0..2 { s.uarm[i].o = s.chest.w(v(SG[i] * b.sh, 0.150 + if i == 0 { 0.045 } else { 0.0 }, -0.02)); s.reach(i, o.wrist[i], o.epole[i], &b); s.hand[i] = aim(s.hand[i].o, o.hdir[i], o.hback[i]); s.stand(i, o.ank[i], o.kpole[i], &b); s.foot[i] = orient(s.foot[i].o, -o.fp[i], SG[i] * o.ftw[i], 0.0); }
        let n0 = s.chest.w(v(0., 0.20, 0.02)); s.head = orient(o.tgt.unwrap_or(n0 + o.head), o.hrot[0], o.hrot[1], o.hrot[2]);
        let mut h = Hd { mo: o.mo, br: o.br, fwd: o.fwd, eye: vs(0.0), gaze: o.gaze, lid: o.lid, fine: o.fine, thr: vec![], spit: vec![], flap: 0.0 }; h.build();
        let hand = [HandG::new(s.hand[0], 1.0, &o.hp[0]), HandG::new(s.hand[1], -1.0, &o.hp[1])]; let bel = s.pelvis.w(v(0., 0.215, 0.085)) + o.jig;
        // тесак: -y вдоль клинка, x — к лезвию
        let g = s.hand[0].w(v(0.0, -0.105, -0.030)); let cl = { let y = -o.bdir.norm(); let x = (o.bedge - y * o.bedge.dot(y)).norm(); Bone { o: g, x, y, z: x.cross(y) } };
        let mut m = Myas { b, s, h, hand, o, bel, cl, hooks: vec![], strips: vec![] };
        for (i, &(x, l, r)) in [(0.235f32, 0.13f32, 0.034f32), (0.315, 0.075, 0.028), (-0.30, 0.10, 0.030)].iter().enumerate() { let mut t = 0.6; let c = m.s.pelvis; for _ in 0..50 { let d = m.apron_body(c.w(v(x, 0.055, t))) - 0.03; if d < 0.002 { break; } t -= d * 0.8; } let a = c.w(v(x, 0.055, t)); let sw = m.o.flap * (1.0 + 0.3 * i as f32); m.hooks.push((a, l, r)); let _ = sw; }
        m
    }
    fn torso(&self, p: V3) -> f32 {
        let c = self.s.chest.l(p); let e = self.s.pelvis.l(p); let m = c.mx(); let (sc, k) = (0.95, 0.10);
        let mut d = ell(c, v(0., -0.02, -0.02), v(0.345, 0.31, 0.235)); d = smin(d, cap(c, v(-self.b.sh + 0.02, 0.135, -0.03), v(self.b.sh - 0.02, 0.125, -0.03), 0.125), k);
        d = smin(d, ell(c, v(-0.175, 0.225, -0.10), v(0.205, 0.165, 0.165)), 0.09); // горб
        d = smin(d, cone(m, v(0.05, 0.23, -0.03), v(0.27, 0.165, -0.03), 0.105, 0.09), 0.08); d = smin(d, ell(m, v(0.165, -0.045, 0.140) + v(0., self.o.jig.y * 0.5, 0.), v(0.155, 0.120, 0.115)), 0.05);
        let q = p - self.bel; let q = v(q.dot(self.s.pelvis.x), q.y, q.dot(self.s.pelvis.z)); d = smin(d, ell(q, vs(0.0), v(0.385, 0.315, 0.315)), 0.07); d = smin(d, ell(e, v(0., -0.03, -0.03), v(0.285, 0.18, 0.21)), 0.08); d * sc
    }
    /// тело фартука: облегает грудь и живот, ниже свисает
    fn apron_body(&self, p: V3) -> f32 {
        let e = self.s.pelvis.l(p); let b = self.s.pelvis.l(self.bel); let t = sat((b.y - e.y) / 0.80); let tt = t * t; let fl = self.o.flap; let q = v(e.x - b.x * (1.0 - t) - fl.x * tt, e.y, e.z - b.z * (1.0 - 0.45 * t) - fl.z * tt);
        let rx = 0.372 - 0.05 * t; let rz = 0.300 - 0.055 * t; let l = v(q.x / rx, 0.0, q.z / rz).len(); let mut cy = (l - 1.0) * rz * 0.95; cy = smax(cy, e.y - b.y - 0.02, 0.05); let mut d = smin(self.torso(p) - 0.013, cy, 0.05);
        for i in 0..2 { let (a, k, f) = (self.s.thigh[i].o, self.s.shin[i].o, self.s.foot[i].o); d = smin(d, cone(p, a, k, 0.192, 0.156).min(cone(p, k, k.lerp(f, 0.6), 0.156, 0.150)), 0.06); } d
    }
    fn apron(&self, p: V3) -> f32 {
        let e = self.s.pelvis.l(p); let b0 = (p - self.s.pelvis.w(v(0., 0.02, 0.10))).len() - 0.80; if b0 > 0.05 { return b0; } let c = self.s.chest.l(p); if e.z < -0.05 { return 0.05 - e.z.min(0.0) * 0.5; }
        let mut d = self.apron_body(p); if d > 0.09 { return d - 0.045; } let b = self.s.pelvis.l(self.bel); let t = sat((b.y - e.y) / 0.80); let y = e.y;
        // складки: вертикальные внизу, натяжение поперёк пуза
        let fv = ridge(v(e.x * 6.5 + 0.8 * noise(v(0.0, y * 3.0, 2.0)), y * 0.8, 3.0), 2); d -= 0.050 * (fv - 0.45) * ss(0.12, 0.60, t); let fh = ridge(v(e.x * 3.0 + 1.0, (y - 0.35 * e.x * e.x) * 11.0, 1.0), 2); d -= 0.013 * (fh - 0.45) * bell(y, 0.30, 0.34); let fc = ridge(v(e.x * 8.0 + y * 5.0, y * 15.0 - e.x * 6.0, 4.0 + 2.0 * noise(v(e.x * 6.0, y * 6.0, 0.0))), 2); d -= 0.0045 * (fc - 0.4) * noise(v(e.x * 5.0, y * 5.0, 9.0)) * 1.6;
        // верёвка врезается в живот
        d += 0.020 * ss(0.045, 0.0, (y - self.belt(e.x)).abs());
        let w = mix(0.365, 0.185, ss(0.36, 0.62, y)) + 0.012 * noise(v(y * 9.0, e.x.signum(), 3.0)); let hem = -0.555 + 0.030 * noise(v(e.x * 9.0, 1.0, 1.0)) + 0.045 * ss(0.10, 0.14, e.x) * ss(0.24, 0.18, e.x) ; let top = c.y - 0.150 + 0.25 * e.x * e.x;
        let mut s = d.abs() - 0.0045; let ed = (e.x.abs() - w).max(hem - y).max(top); s = smax(s, ed, 0.005); s = s.max(0.03 - e.z - 0.25);
        // дыра и подгиб края
        let ho = v((e.x + 0.20) / 0.045, (y + 0.20) / 0.030, 0.0).len() - 1.0 + 0.5 * (noise(v(e.x * 60.0, y * 60.0, 2.0)) - 0.5); s = smax(s, -ho * 0.03, 0.004); s -= 0.0035 * bell(ed, -0.012, 0.010); s * 0.70
    }
    fn belt(&self, x: f32) -> f32 { 0.062 + 0.35 * x * x + 0.010 * (x * 9.0).sin() }
    fn arm(&self, p: V3, i: usize, best: f32) -> D {
        let (u, f) = (self.s.uarm[i], self.s.farm[i]); let h = self.s.hand[i].o; let mut r = D::new(); let k = [1.16f32, 0.98][i]; let b = cap(p, u.o, f.o, 0.17 * k).min(cap(p, f.o, h, 0.135 * k)).min((p - self.hand[i].c).len() - self.hand[i].r); if b > best + 0.06 { return D { d: b, m: UARM + i as u32 }; }
        let a = u.l(p); let l1 = self.b.uarm; let t = sat(-a.y / l1); let mut d = cone3(a, v(0., 0., 0.), v(0., -l1, 0.), 0.128 * k, 0.118 * k, 0.088 * k); d = smin(d, ell(a, v(SG[i] * 0.02, -l1 * 0.18, 0.0), v(0.118, 0.17, 0.125) * k), 0.05); d = smin(d, ell(a, v(0., -l1 * 0.62, -0.035), v(0.090, 0.15, 0.080) * k), 0.05); // дряблый трицепс
        if d < 0.03 { d += 0.010 * ss(0.30, 0.0, (t - 0.86).abs() * 6.0) * ss(-0.02, 0.05, a.z) + 0.006 * (fbm(a * 14.0 + vs(i as f32 * 3.0), 2) - 0.5) - 0.0007 * veins(a + vs(2.0), 6.0) * ss(0.5, 0.7, noise(a * 5.0)); } r.add(d, UARM + i as u32);
        let q = f.l(p); let l2 = self.b.farm; let t = sat(-q.y / l2); let mut d = cone3(q, v(0., 0.0, 0.), v(0., -l2, 0.), 0.086 * k, 0.094 * k, 0.050 * k); d = smin(d, sph(q, v(0., 0.0, -0.035), 0.062 * k), 0.04);
        if d < 0.03 { d += 0.006 * (fbm(q * 14.0 + vs(9.0 + i as f32), 2) - 0.5) - 0.0007 * veins(q + vs(5.0), 6.0) * ss(0.45, 0.65, noise(q * 5.0)); d += 0.008 * ss(0.020, 0.0, (t - 0.93).abs() * l2); }
        if i == 1 { // резиновая перчатка до локтя
            let g = d - 0.007 - 0.010 * ss(0.30, 0.16, t); let g = g + 0.007 * (ridge(v(q.x * 9.0, q.y * 26.0 + q.x * 8.0, q.z * 9.0), 2) - 0.4) * (0.4 + 0.6 * ss(0.5, 0.95, t)); let g = smax(g, q.y + l2 * 0.20 + 0.01 * noise(q * 20.0), 0.006); r.adds(d, FARM + 1, 0.05); r.add(g * 0.85, GLOVE); }
        else { r.adds(d, FARM, 0.05); // ремень на запястье
            let s = smax(d - 0.006, (t - 0.80).abs() * l2 - 0.026, 0.004); r.add(s, HNDL); }
        let (h, _) = self.hand[i].map(p, r.d.min(best)); let h = if i == 1 { h - 0.003 } else { h }; r.adds(h * 0.95, if i == 1 { GLOVE } else { HAND }, 0.03); r
    }
    fn leg(&self, p: V3, i: usize, best: f32) -> D {
        let (u, f, g) = (self.s.thigh[i], self.s.shin[i], self.s.foot[i]); let mut r = D::new(); let b = cap(p, u.o, f.o, 0.19).min(cap(p, f.o, g.o, 0.15)).min((p - g.w(v(0., 0.0, 0.08))).len() - 0.27); if b > best + 0.06 { return D { d: b, m: TROU }; }
        let a = u.l(p); let q = f.l(p); let l2 = self.b.shin; let mut d = cone(a, v(0., 0., 0.), v(0., -self.b.thigh, 0.), 0.165, 0.122); d = smin(d, cone(q, v(0., 0., 0.), v(0., -l2 * 0.34, 0.), 0.122, 0.128), 0.05);
        if d < 0.04 { let w = ridge(v(q.x * 7.0 + q.y * 5.0, q.y * 13.0, q.z * 7.0), 2); d -= 0.022 * (w - 0.42) + 0.003 * (noise(q * 40.0) - 0.5); } r.add(d * 0.85, TROU);
        // резиновый сапог
        let mut bt = cone(q, v(0., -l2 * 0.36, 0.), v(0., -l2 * 0.90, 0.005), 0.130, 0.098); bt = smax(bt, q.y + l2 * 0.36, 0.008); let n = g.l(p); let mut ft = ell(n, v(0., -0.045, 0.125), v(0.086, 0.070, 0.152)); ft = smin(ft, ell(n, v(0., -0.030, -0.015), v(0.080, 0.090, 0.092)), 0.05); bt = smin(bt, ft, 0.07); bt = smax(bt, -(n.y + 0.098), 0.008);
        if bt < 0.03 { let an = bell(n.y, 0.06, 0.12); bt += 0.013 * an * (0.5 - rings(n.y + 0.35 * n.z * n.z.signum() * 0.3, n.x * 6.0, 0.036)) + 0.004 * (noise(n * 12.0) - 0.5); bt -= 0.007 * ss(0.012, 0.006, (q.y + l2 * 0.385).abs()); }
        r.add(bt * 0.9, BOOT); let so = smax(ell(v(n.x, 0.0, n.z), v(0., 0., 0.075), v(0.094, 1.0, 0.218)), (n.y + 0.094).abs() - 0.012, 0.005) + 0.003 * ss(0.0, 0.5, (n.z * 160.0).sin()); r.add(so * 0.8, BOOT); r
    }
    fn cleaver(&self, p: V3, best: f32) -> D {
        let q = self.cl.l(p); let mut r = D::new(); let b = (q - v(0.05, -0.28, 0.0)).len() - 0.42; if b > best + 0.02 && b > 0.02 { return D { d: b, m: BLADE }; }
        let l = -q.y; let hd = cone3(q, v(0., 0.10, 0.), v(0., -0.11, 0.), 0.0215, 0.0165, 0.0190); let hd = hd + 0.0018 * (l * 260.0 + q.x.atan2(q.z)).sin(); r.add(hd, HNDL); r.add(cyl(q, v(0., 0.108, 0.), 0.026, 0.008).min(cyl(q, v(0., -0.112, 0.), 0.025, 0.010)), BLADE);
        // клинок: обух слева, лезвие справа со сколами
        let (y0, y1) = (0.115f32, 0.575f32); let sp = -0.055 + 0.018 * ss(0.4, 0.58, l); let nick = 0.010 * ss(0.62, 0.75, noise(v(l * 26.0, 3.0, 1.0))) + 0.014 * ss(0.010, 0.0, (l - 0.43).abs() - 0.004) + 0.005 * noise(v(l * 90.0, 1.0, 1.0)); let ed = 0.185 + 0.018 * bell(l, 0.36, 0.30) - nick - 0.05 * ss(0.17, 0.115, l);
        let ox = (q.x - ed).max(sp - q.x); let oy = (l - y1 + 0.03 * q.x).max(y0 - l); let hole = 0.020 - v(q.x - 0.0, l - 0.515, 0.0).len(); let o2 = smax(smax(ox, oy, 0.02), hole, 0.004); let th = 0.0050 * ss(ed + 0.002, ed - 0.060, q.x) + 0.0010 + 0.0006 * noise(v(q.x * 60.0, l * 60.0, 1.0)); let w = v(o2.max(0.0), (q.z.abs() - th).max(0.0), 0.0).len() - 0.0010 + o2.max(q.z.abs() - th).min(0.0) * 0.5; r.add(w * 0.8, BLADE); r
    }
    fn bits(&self, p: V3, r: &mut D, tors: f32) {
        let e = self.s.pelvis.l(p); let c = self.s.chest.l(p);
        // верёвка-пояс поверх фартука
        if (e.y - self.belt(e.x)).abs() < 0.10 && tors < 0.12 { let ab = if e.z > -0.05 { self.apron_body(p) } else { tors - 0.012 }; let y = e.y - self.belt(e.x); let an = e.x.atan2(e.z) * 0.38; for (o, k) in [(0.009f32, 0.012f32), (-0.013, 0.011)] { let d = v(ab - 0.002, y + o + 0.006 * (an * 14.0 + o * 200.0).sin(), 0.0).len() - k + 0.0022 * (an * 190.0 + y * 170.0).sin(); r.add(d * 0.75, ROPE); } } else { r.add(((e.y - 0.08).abs() - 0.07).max(0.03).max(tors - 0.03), ROPE); }
        // лямки фартука
        for x in [-1.0f32, 1.0] { let a = c.x * x; if a > 0.0 && (c.y - 0.2).abs() < 0.16 { let y = c.y; let xx = c.x - x * (0.165 - 0.35 * (y - 0.13)); let d = v((xx.abs() - 0.020).max(0.0), (tors - 0.010).abs().max(0.0), 0.0).len() - 0.006; let d = d.max(0.125 - y).max(-c.z - 0.10); r.add(d * 0.7, APR); } }
        // крюки
        for (i, &(a, l, rr)) in self.hooks.iter().enumerate() { let q = p - a; if q.len() - l - rr * 2.5 > r.d { continue; } let sw = self.o.flap * (0.35 + 0.1 * i as f32); let q = v(q.x - sw.x * sat(-q.y / l), q.y, q.z - 0.012); let mut d = cap(q, v(0., 0.012, 0.), v(0., -l, 0.), 0.0048); d = d.min((v(q.x, 0.0, q.y).len() - 0.014).abs().max(q.z.abs() - 0.001).max(-q.y - 0.0) .max(0.0) + 9.0); let t = v(q.x - rr, q.y + l, q.z); let rg = ((t.x * t.x + t.y * t.y).sqrt() - rr).hypot(t.z) - 0.0048; let arc = if t.y > 0.0 && t.x < 0.0 { 9.0 } else if t.y > 0.0 && t.x > 0.0 { cone(t, v(rr, 0., 0.), v(rr * 0.92, rr * 0.75, 0.), 0.0048, 0.0010) } else { rg }; d = d.min(arc); r.add(d * 0.8, HOOK); }
    }
}
impl Figure for Myas {
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let bb = cap(p, self.s.pelvis.o, self.s.chest.w(v(0., 0.1, 0.)), 0.46); let mut t = 9.0;
        if bb > 0.08 { r.add(bb, SHIRT_); } else { t = self.torso(p); let c = self.s.chest.l(p); let mut d = t; if d < 0.04 { d -= 0.010 * (ridge(v(c.x * 7.0 + c.y * 5.0, c.y * 11.0 - c.x * 4.0, c.z * 7.0), 2) - 0.4) + 0.002 * (noise(c * 50.0) - 0.5); } r.add(d * 0.9, SHIRT_); r.add(self.apron(p), APR); self.bits(p, &mut r, t); }
        let hq = self.s.head.l(p); let hb = hq.len() - 0.33 - 0.1 * self.o.mo; if hb < r.d.max(0.02) { if hb > 0.03 { r.add(hb, SACK); } else { r.join(self.h.map(hq)); } }
        for i in 0..2 { let a = self.arm(p, i, r.d); let k = 0.07 * ss(0.34, 0.12, (p - self.s.uarm[i].o).len()); if k > 0.001 && a.m == UARM + i as u32 { r.adds(a.d, a.m, k); } else { r.join(a); } }
        if self.o.cleaver { let a = self.cleaver(p, r.d); r.join(a); }
        if p.y < self.s.pelvis.o.y + 0.12 + r.d { for i in 0..2 { let a = self.leg(p, i, r.d); r.join(a); } }
        if self.o.glass < 5.0 { r.d = smax(r.d, p.z - self.o.glass, 0.010); }
        let _ = t; r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let s = &self.s; let flat = if self.o.glass < 5.0 { ss(0.006, 0.001, self.o.glass - p.z) * ss(0.6, 0.95, n.z) } else { 0.0 }; let vig = if self.o.vig < 5.0 { let q = p - self.o.vc; let x = q.x * 0.62 / (0.62 - q.z).max(0.05); ss(self.o.vig * 0.99, self.o.vig * 0.72, x.abs()) } else { 1.0 };
        let mut o = self.paint(p, n, m, flat); let e = if self.o.fine { 0.006 } else { 0.016 }; if !(EYEM..=TOOTH).contains(&m) { let g = sat(1.0 - self.map(p + n * e).d / e); o.alb = o.alb.lerp(o.alb * v(0.26, 0.22, 0.20), sat(g * 1.4)); } o.alb = o.alb * vig; o.spec *= vig; let _ = s; o
    }
}
impl Myas {
    fn paint(&self, p: V3, _n: V3, m: u32, flat: f32) -> Surf {
        let s = &self.s; let fine = self.o.fine;
        match m {
            SACK | THREAD | FLESH | EYEM | MAW | GUM | TOOTH | TONG | SPIT => { let q = s.head.l(p); let (u, w) = uv(q);
                match m {
                    SACK => { let front = q.z > -0.02; let sx = { let mut x = 0.0; for k in 0..5 { let (a, b) = (S1[k], S1[k + 1]); if w <= a.1 && w >= b.1 { x = mix(a.0, b.0, (a.1 - w) / (a.1 - b.1)); } } x }; let s6x = { let mut x = 0.068; for k in 0..3 { let (a, b) = (S6[k], S6[k + 1]); if w <= a.1 && w >= b.1 { x = mix(a.0, b.0, (a.1 - w) / (a.1 - b.1)); } } x }; let id = if u > sx && w > py(&S3, u) { 3 } else if u <= sx && w > py(&S5, u) { 1 } else if w > py(&S2, u) { if u < sx { 0 } else { 2 } } else if u < sx { 2 } else if u < s6x { 0 } else { 4 };
                        let c0 = [rgb(0x7a6646), rgb(0x565149), rgb(0x67604f), rgb(0x3f2b21), rgb(0x73664e)][id]; let sc = [0.0052f32, 0.0042, 0.0062, 0.0, 0.0050][id]; let g = fbm(q * 13.0, 3); let mut c = c0 * 1.28 * (0.62 + 0.70 * g);
                        if sc > 0.0 { let k = if fine { 1.0 } else { 2.2 }; let th = (0.5 + 0.5 * (u * TAU / (sc * k)).sin()) * (0.55 + 0.45 * noise(v(u * 40.0, w * 400.0, 1.0))); let tw = (0.5 + 0.5 * (w * TAU / (sc * k)).sin()) * (0.55 + 0.45 * noise(v(u * 400.0, w * 40.0, 2.0))); c = c * (0.62 + 0.60 * th.max(tw)); } else { c = c * (0.75 + 0.4 * noise(q * 160.0)) * (1.0 - 0.5 * ss(0.9, 0.98, ridge(q * 30.0, 2))); }
                        c = c * (1.0 - 0.55 * ss(0.42, 0.68, fbm(q * 7.0 + vs(3.0), 3)));
                        if front { // сырое пятно от дыхания, потёк из-под глаза
                            let mt = v(u / 0.085, (w + 0.080) / 0.060, 0.0).len() + 0.55 * (fbm(v(u * 24.0, w * 24.0, 1.0), 3) - 0.5); c = c.lerp(rgb(0x1f110c), 0.80 * ss(1.05, 0.55, mt)); let dr = ss(0.45, 0.62, noise(v(u * 75.0, w * 5.0, 9.0))) * ss(0.08, 0.02, (u - EU).abs()) * ss(EV, EV - 0.02, w) * ss(-0.19, -0.02, w); c = c.lerp(rgb(0x2a0f0b), 0.75 * dr); let mdr = ss(0.50, 0.66, noise(v(u * 60.0, w * 4.0, 19.0))) * ss(0.075, 0.04, u.abs()) * ss(-0.09, -0.12, w); c = c.lerp(rgb(0x210d0a), 0.8 * mdr);
                            let e = v((u - EU) / 0.031, (w - EV) / 0.0245, 0.0).len(); c = c.lerp(rgb(0x1c100b), 0.7 * ss(1.7, 1.0, e)); if self.o.mo > 0.02 { let t = self.h.tear(u, w, 1.0); c = c.lerp(rgb(0x2b100c), 0.8 * ss(0.030, 0.0, t)); }
                            let gl = ss(2.3, 1.0, e); let mut sf = Surf::new(c.lerp(c * v(2.2, 1.2, 0.6), 0.6 * gl)).spec(0.08 + 0.35 * ss(1.0, 0.5, mt), 12.0); sf.alb = sf.alb.lerp(sf.alb * v(1.3, 1.25, 1.2), flat); return sf; }
                        Surf::new(c).spec(0.06, 9.0) }
                    THREAD => Surf::new(rgb(0x1d1611).lerp(rgb(0x463626), noise(q * 300.0))).spec(0.15, 14.0),
                    EYEM => { let nn = (q - self.h.eye).norm(); let g = self.s.head.l(self.s.head.o + self.o.gaze).norm(); let k = nn.dot(g); let vn = veins(nn * 0.9 + vs(3.0), 3.2); if k > 0.972 { Surf::new(vs(0.003)).spec(1.0, 80.0) } else if k > 0.83 { let t = ss(0.83, 0.972, k); let rd = noise(v((nn.y - g.y).atan2(nn.x - g.x) * 9.0, 0., 1.)); Surf { alb: rgb(0xc04a10).lerp(rgb(0xffb84a), t * (0.45 + 0.65 * rd)) * (0.55 + 0.45 * ss(0.83, 0.88, k)), spec: 0.9, gloss: 70.0, sss: 0.0, emis: 1.0 } } else { Surf { alb: rgb(0x9a7b58).lerp(rgb(0x5a150c), 0.70 * vn + 0.28 * ss(0.7, 0.2, k)), spec: 0.9, gloss: 70.0, sss: 0.1, emis: 0.18 } } }
                    TOOTH => { let (yt, yb) = self.h.mouth(); let y = (yt - 0.010 - q.y).min(q.y - (yb + 0.010)); let t = fbm(v(q.x * 170.0, q.y * 45.0, q.z * 60.0), 3); let c = rgb(0x9f8c62).lerp(rgb(0x3b2413), sat(0.8 * ss(0.38, 0.68, t) + 0.8 * ss(0.012, 0.0, y))); Surf::new(c * (0.7 + 0.45 * noise(q * 280.0))).spec(0.55, 38.0).sss(0.15) }
                    TONG => Surf::new(rgb(0x4d2529).lerp(rgb(0x6d4a45), noise(q * 190.0)) * (0.7 + 0.5 * fbm(q * 40.0, 2))).spec(0.7, 34.0).sss(0.3), SPIT => Surf::new(rgb(0x5f5a4c)).spec(1.2, 60.0).sss(0.5),
                    GUM | MAW => { let dz = q.z - 0.121; let deep = if m == MAW { ss(-0.005, -0.075, dz) } else { 0.4 * ss(-0.02, -0.08, dz) }; let c = rgb(0x31110f).lerp(rgb(0x65382f), fbm(q * 45.0, 3)).lerp(rgb(0x160608), 0.7 * veins(q, 34.0)); Surf::new(c.lerp(rgb(0x040202), deep)).spec(0.65 * (1.0 - 0.8 * deep), 30.0).sss(0.25 * (1.0 - deep)) }
                    _ => { let g = fbm(q * 40.0, 3); let c = rgb(0x573530).lerp(rgb(0x230f0e), ss(0.32, 0.65, g)).lerp(rgb(0x8a6a58), 0.5 * ss(0.55, 0.75, fbm(q * 23.0 + vs(4.0), 2))); let e = (q - self.h.eye).len(); Surf::new(c.lerp(rgb(0x451c10), 0.6 * ss(0.040, 0.024, e))).spec(0.55, 26.0).sss(0.4) }
                } }
            APR => { let e = s.pelvis.l(p); let g = fbm(e * 5.0, 3); let mut c = rgb(0x8c8063) * (0.60 + 0.55 * g); c = c.lerp(rgb(0x57513f), 0.6 * ss(0.45, 0.70, fbm(e * 3.1 + vs(8.0), 3)));
                let wq = v(e.x * 17.0 + 3.0 * noise(e * 9.0), e.y * 11.0 + 3.0 * noise(e * 9.0 + vs(5.0)), 1.0); let ck = ss(0.92, 0.99, ridge(wq, 2)) * ss(0.40, 0.65, noise(e * 6.0)); c = c * (1.0 - 0.45 * ck); // трещины клеёнки
                // старая кровь: клякса на пузе, мазки ладонью, потёки
                let wx = e.x + 0.10 * (fbm(v(e.x * 5.0, e.y * 5.0, 3.0), 3) - 0.5); let wy = e.y + 0.14 * (fbm(v(e.x * 5.0, e.y * 5.0, 13.0), 3) - 0.5); let fine_n = fbm(v(e.x * 32.0, e.y * 32.0, 2.0), 3) - 0.5;
                let b1 = [(0.10f32, 0.30f32, 0.13f32, 0.09f32), (0.17, 0.17, 0.12, 0.11), (-0.02, 0.20, 0.10, 0.06), (-0.17, 0.44, 0.07, 0.05), (-0.22, -0.02, 0.08, 0.12)].iter().map(|b| ss(1.06, 0.86, v((wx - b.0) / b.2, (wy - b.1) / b.3, 0.0).len() + 0.9 * fine_n)).fold(0.0f32, f32::max);
                // мазки пальцами наискось
                let sx = e.x * 0.82 + e.y * 0.57; let sy = -e.x * 0.57 + e.y * 0.82; let fg = ss(0.45, 0.65, 0.5 + 0.5 * (sx * 175.0 + 1.5 * noise(v(sy * 9.0, 0.0, 0.0))).sin()) * ss(0.075, 0.055, (sx + 0.055).abs()) * ss(0.16, 0.05, (sy - 0.36).abs()) * ss(0.30, 0.55, noise(v(sx * 60.0, sy * 9.0, 2.0)));
                let col = (e.x * 26.0).floor(); let cl = noise(v(e.x * 30.0, 0.5, 8.0)); let dr = ss(0.55, 0.68, noise(v((e.x + 0.004 * (e.y * 30.0).sin()) * 46.0, 0.7, 4.0))) * ss(-0.05 - 0.45 * cl, 0.02 - 0.45 * cl, e.y) * ss(0.26, 0.10, e.y) * ss(0.33, 0.24, (e.x - 0.03).abs()); let _ = col;
                let sp = cell(v(e.x * 24.0, e.y * 24.0, 0.5)); let sps = ss(0.30, 0.20, sp.0) * ss(0.70, 0.80, sp.2) * ss(0.45, 0.60, fbm(e * 4.0, 2));
                let bd = (b1 * (0.75 + 0.5 * fine_n)).max(0.8 * fg).max(0.85 * dr).max(0.8 * sps); let bc = rgb(0x1d0b07).lerp(rgb(0x3a170e), fbm(e * 17.0, 2)); c = c.lerp(bc, 0.93 * sat(bd));
                c = c.lerp(rgb(0x1f1a14), 0.75 * ss(-0.25, -0.60, e.y + 0.12 * (g - 0.5))); c = c * (0.9 + 0.2 * noise(e * 90.0)); c = c.lerp(rgb(0xb0a68c), 0.4 * flat); Surf::new(c).spec(0.42 + 0.25 * bd, 26.0) }
            SHIRT_ => { let c = s.chest.l(p); let g = fbm(c * 6.0, 3); let bare = c.x.abs() > 0.265 + 0.08 * (0.12 - c.y).max(0.0) * 1.0 && c.y > -0.10 || c.y > 0.235 && c.x.abs() < 0.13; if bare { return self.skin(c + vs(3.0), 0.0, flat); } let w = 0.82 + 0.28 * ((c.x * 700.0).sin() * 0.5 + 0.5); let k = rgb(0x6d6a5e).lerp(rgb(0x3a3024), ss(0.38, 0.66, fbm(c * 4.0 + vs(2.0), 3))) * (0.6 + 0.6 * g) * w; Surf::new(k).spec(0.06, 9.0) }
            3 | 4 => { let i = (m - UARM) as usize; let a = s.uarm[i].l(p); self.skin(a + vs(3.0 * i as f32), 0.0, flat) } 5 | 6 => { let i = (m - FARM) as usize; let a = s.farm[i].l(p); self.skin(a + vs(9.0 + 3.0 * i as f32), 0.35, flat) } 7 | 8 => { let a = s.hand[(m - HAND) as usize].l(p); self.skin(a + vs(19.0), 0.8, flat) }
            GLOVE => { let q = s.farm[1].l(p); let g = fbm(q * 9.0, 3); let c = rgb(0x4a4036).lerp(rgb(0x211e1b), ss(0.3, 0.7, g)).lerp(rgb(0x1f0d09), 0.70 * ss(0.50, 0.62, fbm(q * 7.0 + vs(5.0), 3))); Surf::new(c.lerp(rgb(0x4d463c), 0.45 * flat)).spec(0.60 * (1.0 - 0.6 * flat), 26.0) }
            TROU => { let e = v(p.x, p.y, p.z); let g = fbm(e * 7.0, 3); Surf::new(rgb(0x2f2e2b) * (0.55 + 0.7 * g) * (0.85 + 0.3 * noise(e * 200.0))).spec(0.05, 8.0) }
            BOOT => { let g = fbm(p * 8.0, 3); let md = ss(0.42, 0.62, g) * ss(0.42, 0.02, p.y); let c = rgb(0x1a1c1a).lerp(rgb(0x4b3d2c), 0.75 * md); Surf::new(c).spec(0.75 * (1.0 - 0.8 * md), 34.0) }
            ROPE => { let t = noise(p * 140.0); Surf::new(rgb(0x6d5a3b).lerp(rgb(0x2b2015), ss(0.35, 0.75, fbm(p * 11.0, 2))) * (0.55 + 0.7 * t)).spec(0.05, 8.0) }
            BLADE => { let q = self.cl.l(p); let l = -q.y; let g = fbm(v(q.x * 13.0, l * 13.0, 2.0), 4); let f = noise(v(q.x * 90.0, l * 90.0, 1.0)); let ed = ss(0.150, 0.182, q.x); let sc = noise(v(q.x * 22.0, l * 300.0, 3.0)) * 0.5 + noise(v(q.x * 140.0 + l * 60.0, l * 40.0, 6.0)) * 0.5; let ru = sat(ss(0.36, 0.62, g + 0.30 * (f - 0.5) + 0.16 * ss(0.10, -0.04, q.x)) * 0.92) * (1.0 - 0.80 * ed); let st = rgb(0x5a5956) * (0.55 + 0.6 * sc); let rc = rgb(0x3b2216).lerp(rgb(0x1c110c), ss(0.3, 0.7, fbm(v(q.x * 40.0, l * 40.0, 5.0), 2))).lerp(rgb(0x6b3a1c), 0.4 * ss(0.62, 0.75, f)); let mut c = st.lerp(rc, ru); c = c.lerp(rgb(0x9a9994), 0.55 * ss(0.172, 0.186, q.x)); let bl = ss(0.50, 0.60, fbm(v(q.x * 8.0, l * 5.0, 9.0), 4)) * ss(0.0, 0.10, q.x); c = c.lerp(rgb(0x1f0a07), 0.80 * bl); Surf::new(c).spec(0.75 * (1.0 - 0.72 * ru), 22.0) }
            HNDL => { let q = self.cl.l(p); Surf::new(rgb(0x3a2718).lerp(rgb(0x17100b), noise(q * 70.0))).spec(0.25, 16.0) }
            HOOK => Surf::new(rgb(0x68655f).lerp(rgb(0x3a2215), ss(0.35, 0.6, fbm(p * 40.0, 2)))).spec(0.9, 30.0), NAIL => Surf::new(rgb(0x5d4c36)).spec(0.4, 24.0),
            _ => { let _ = RAGC; Surf::new(vs(0.2)) }
        }
    }
    fn skin(&self, q: V3, dirt: f32, flat: f32) -> Surf {
        let f1 = fbm(q * 5.0, 3); let mut c = rgb(0x8f7c69) * (0.60 + 0.55 * f1); c = c.lerp(rgb(0x7a5a5c), 0.55 * ss(0.44, 0.68, fbm(q * 4.0 + vs(21.0), 3))); c = c.lerp(rgb(0x8f8a68), 0.40 * ss(0.50, 0.72, fbm(q * 3.0 + vs(51.0), 2))); c = c.lerp(rgb(0x4b4a5c), 0.40 * veins(q + vs(2.0), 6.0) * ss(0.4, 0.6, noise(q * 5.0)));
        let sp = fbm(q * 24.0 + vs(6.0), 3) + 0.25 * (fbm(q * 5.0 + vs(16.0), 2) - 0.5); c = c.lerp(rgb(0x3d211a), 0.60 * ss(0.65, 0.74, sp)); // язвы
        c = c * (0.84 + 0.32 * noise(q * 110.0)); let sc = ss(0.93, 0.99, ridge(v(q.x * 6.0, q.y * 4.0, q.z * 6.0) + vs(30.0), 1)); c = c.lerp(rgb(0xa08a7c), 0.10 * sc * ss(0.5, 0.65, noise(q * 6.0))); let dm = ss(0.42, 0.66, fbm(q * 11.0 + vs(9.0), 3)) * (0.45 + 0.5 * dirt); c = c.lerp(rgb(0x2a1d16), dm); let bl = ss(0.52, 0.66, fbm(v(q.x * 9.0, q.y * 4.0, q.z * 9.0) + vs(70.0), 3)) * dirt; c = c.lerp(rgb(0x2e0d09), 0.85 * bl);
        Surf::new(c.lerp(rgb(0xa8917f), 0.35 * flat)).spec(0.26 + 0.2 * bl, 20.0).sss(0.45)
    }
}
// ---------------- движение ----------------
fn wr(a: f32, c: f32) -> f32 { let mut d = (a - c).rem_euclid(1.0); if d > 0.5 { d -= 1.0; } d }
fn wb(a: f32, c: f32, w: f32) -> f32 { let t = sat(1.0 - wr(a, c).abs() / w); t * t * (3.0 - 2.0 * t) }
fn step(q: f32, st: f32, a: f32, up: f32) -> (f32, f32) { if q < st { let t = q / st; (a * (1.0 - 2.0 * t), 0.0) } else { let t = (q - st) / (1.0 - st); let e = t * t * (3.0 - 2.0 * t); (a * (2.0 * e - 1.0), up * (PI * t.powf(0.85)).sin()) } }
fn walk_pose(f: f32) -> Po {
    let mut o = Po::default(); let s = (f * TAU).sin(); let c = (f * TAU).cos(); let l = |d: f32| ((f - d) * TAU).sin(); let l2 = |d: f32| ((f - d) * TAU * 2.0).sin(); let hit = wb(f, 0.06, 0.12) + wb(f, 0.56, 0.12);
    o.py = 0.975 - 0.030 * hit + 0.012 * (f * TAU * 2.0 - 1.4).sin(); o.sway = -0.085 * s; o.proll = 0.085 * s; o.roll = -0.17 * s - 0.03; o.twist = -0.14 * c; o.ptwist = 0.10 * c; o.lean = 0.06 + 0.03 * hit; o.hunch = 0.17 + 0.03 * l2(0.12);
    for i in 0..2 { let q = (f + 0.5 * i as f32).rem_euclid(1.0); let (z, y) = step(q, 0.60, 0.20, 0.13); let toe = wb(q, 0.62, 0.10); let sw = wb(q, 0.80, 0.22); o.ank[i] = v(SG[i] * (0.185 + 0.035 * sw), 0.108 + y + 0.05 * toe, z - 0.07); o.fp[i] = 0.22 * wb(q, 0.98, 0.09) - 0.55 * toe; o.kpole[i] = v(SG[i] * 0.42, 0., 1.); }
    o.wrist = [v(-0.655 + o.sway * 0.8 - 0.030 * l(0.10), 0.985 + 0.02 * s, 0.10 - 0.09 * l(0.32)), v(0.605 + o.sway * 0.8 - 0.030 * l(0.10), 1.00 - 0.02 * s, 0.12 + 0.17 * l(0.30))]; o.bdir = v(-0.10 + 0.13 * l(0.16), -1.0, 0.10 - 0.10 * l(0.36)); o.bedge = v(-1.0, 0.0, 0.30); o.hdir[0] = v(0.02, -1.0, 0.15); o.hdir[1] = v(-0.10, -1.0, 0.25);
    o.jig = v(-0.022 * l(0.09), 0.018 * l2(0.16) - 0.012 * hit, 0.008 * l2(0.1)); o.flap = v(-0.055 * l(0.13), 0.0, 0.035 * l2(0.12) + 0.02);
    o.head = v(0.030 - 0.018 * s, 0.225 - 0.012 * hit, 0.135); o.hrot = [0.05 + 0.03 * hit, 0.05 * c, -0.07 + 0.10 * l(0.06)]; o.br = 0.5 + 0.6 * l2(0.0) * 0.8; o.br = o.br.max(0.05); o
}
fn rage_pose(f: f32) -> Po {
    let mut o = walk_pose(f); let s = (f * TAU).sin(); let c = (f * TAU).cos(); let l = |d: f32| ((f - d) * TAU).sin(); let l2 = |d: f32| ((f - d) * TAU * 2.0).sin(); let hit = wb(f, 0.08, 0.14) + wb(f, 0.58, 0.14);
    o.py = 0.955 - 0.045 * hit + 0.02 * l2(0.2); o.z = -0.30; o.sway = -0.075 * s; o.proll = 0.09 * s; o.roll = -0.14 * s + 0.05; o.twist = -0.22 * c - 0.10; o.ptwist = 0.16 * c; o.lean = 0.36; o.hunch = 0.36 + 0.05 * l2(0.1);
    for i in 0..2 { let q = (f + 0.5 * i as f32).rem_euclid(1.0); let (z, y) = step(q, 0.42, 0.25, 0.27); let toe = wb(q, 0.46, 0.12); o.ank[i] = v(SG[i] * (0.18 + 0.04 * wb(q, 0.7, 0.25)), 0.108 + y + 0.06 * toe, z - 0.16); o.fp[i] = 0.25 * wb(q, 0.96, 0.1) - 0.75 * toe - 0.35 * wb(q, 0.7, 0.2); o.kpole[i] = v(SG[i] * 0.40, 0., 1.); }
    o.wrist = [v(-0.60 + 0.5 * o.sway, 1.80 + 0.035 * l2(0.05), 0.20 + 0.06 * l(0.1)), v(0.42 + 0.05 * l(0.2), 1.42 + 0.06 * l2(0.0), 0.72 + 0.12 * s)]; o.epole = [v(-1.0, -0.3, 0.1), v(1.0, -0.4, 0.0)]; o.hdir = [v(0.25, 0.9, 0.25), v(-0.15, 0.75, 0.65)]; o.hback = [v(-0.4, 0.2, -0.9), v(0.3, 0.6, -0.75)];
    o.bdir = v(0.40 + 0.12 * l(0.1), 0.66 + 0.10 * l2(0.0), 0.50); o.bedge = v(0.80, -0.62, 0.20); o.hp[1] = HandP { c: [0.0, 0.42, 0.40], spread: 0.34, thumb: 1.0, ..hp0(2.0) };
    o.jig = v(-0.03 * l(0.1), 0.030 * l2(0.16), 0.012 * l2(0.1)); o.flap = v(-0.07 * l(0.13), 0.0, -0.05 + 0.06 * l2(0.12)); o.head = v(0.04 - 0.02 * s, 0.205, 0.185); o.hrot = [0.02 + 0.05 * l2(0.1), 0.06 * c, -0.10 + 0.12 * l(0.06)]; o.br = if l2(0.0) > 0.0 { 1.0 } else { -0.8 }; o.lid = 1.35; o
}
fn glass_pose(f: f32) -> Po {
    let n = (f * 4.0 + 0.5) as usize & 3; let j = |k: i32| h3(n as i32, k, 57) - 0.5; let mut o = Po::default(); o.glass = 0.40; o.py = 0.90; o.z = -0.20; o.lean = 0.22; o.hunch = 0.26; o.roll = 0.05 * j(1); o.sway = 0.02 * j(2);
    o.ank = [v(-0.24, 0.108, -0.22), v(0.25, 0.108, -0.30)]; o.kpole = [v(-0.5, 0., 1.), v(0.5, 0., 1.)];
    o.wrist = [v(-0.76 + 0.02 * j(3), 1.13 + 0.05 * j(4), 0.315), v(0.755 + 0.015 * j(5), 1.40 + 0.03 * j(6), 0.375)]; o.epole = [v(-1.0, -0.5, -0.4), v(1.0, -0.6, -0.5)]; o.hdir = [v(0.0, 0.9, 0.35), v(-0.08 + 0.1 * j(7), 1.0, 0.0)]; o.hback = [v(-0.7, 0.2, -0.7), v(0., 0., -1.)];
    o.bdir = v(0.06 + 0.10 * j(8), 1.0, 0.0); o.bedge = v(1.0, 0.0, 0.0); o.hp[1] = HandP { c: [0.0, 0.05, 0.05], spread: 0.24, thumb: 1.0, jit: 0.08, ..hp0(2.0) };
    o.tgt = Some(v(-0.035 + 0.014 * j(9), 1.625 + 0.012 * j(10), 0.40 - 0.142)); o.hrot = [0.05 + 0.05 * j(11), -0.24 + 0.08 * j(12), -0.10 + 0.10 * j(13)]; o.br = [0.9, -0.5, 0.3, -1.0][n]; o.lid = [1.0, 1.35, 1.15, 1.45][n]; o
}
fn scare_pose(f: f32) -> Po {
    let n = (f * 4.0 + 0.5) as usize & 3; let mut o = Po::default(); o.fine = true; o.cleaver = false; o.lean = 0.20; o.hunch = 0.25; o.mo = [0.0, 0.26, 0.56, 0.84][n]; o.fwd = 0.075; o.br = if n == 0 { 1.0 } else { 0.0 }; o.head = v(0.0, 0.215 + [0.0, 0.012, 0.030, 0.049][n], 0.17 + [0.0, 0.03, 0.055, 0.085][n]); o.hrot = [[0.10, 0.02, -0.08, -0.17][n], -0.04, [-0.12, -0.06, 0.02, 0.08][n]]; o.lid = [0.95, 1.2, 1.4, 1.55][n]; o.gaze = v(0.02, 0.02, 1.0); o
}
fn face_pose() -> Po { let mut o = walk_pose(0.0); o.fine = true; o.hrot = [0.05, 0.02, -0.06]; o }
fn main() {
    let hc = Myas::new(scare_pose(0.0)).s.head.o; let sct = v(hc.x, hc.y - 0.020, hc.z); let hf = Myas::new(face_pose()).s.head.o; let fct = v(hf.x, hf.y - 0.035, hf.z);
    let bx = |o: Po| -> Box<dyn Figure> { Box::new(Myas::new(o)) };
    go("myasnik", vec![
        Clip { name: "walk", n: 12, cam: Cam::walk(2.16, 2.42, false), make: Box::new(move |f| bx(walk_pose(f))) },
        Clip { name: "rage", n: 8, cam: Cam::walk(2.00, 2.75, false), make: Box::new(move |f| bx(rage_pose(f))) },
        Clip { name: "glass", n: 4, cam: Cam::walk(2.30, 2.42, false), make: Box::new(move |f| bx(glass_pose(f))) },
        Clip { name: "scare", n: 4, cam: Cam::close(sct, 0.36, 0.62, 480, 480), make: Box::new(move |f| { let mut o = scare_pose(f); o.vig = 0.18; o.vc = sct; bx(o) }) },
        Clip { name: "face", n: 1, cam: Cam::close(fct, 0.52, 3.0, 96, 112), make: Box::new(move |_| bx(face_pose())) },
    ]);
}
