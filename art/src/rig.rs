//! Скелет, позы и походка. Индекс 0 — правая рука/нога персонажа (слева для зрителя, x<0), 1 — левая.
use crate::math::*;
use std::f32::consts::TAU;
pub const SG: [f32; 2] = [-1.0, 1.0];
/// Пропорции тела (метры при росте 1.75)
#[derive(Clone, Copy)]
pub struct Body { pub sh: f32, pub hip: f32, pub thigh: f32, pub shin: f32, pub uarm: f32, pub farm: f32, pub torso: f32, pub neck: f32, pub head: f32,
    /// полуширины: грудь (x), глубина груди (z), талия, таз
    pub chest: f32, pub depth: f32, pub waist: f32, pub pelv: f32, pub belly: f32, pub bust: f32, pub limb: f32 }
impl Body {
    pub fn man() -> Body { Body { sh: 0.174, hip: 0.085, thigh: 0.43, shin: 0.41, uarm: 0.295, farm: 0.255, torso: 0.50, neck: 0.108, head: 1.0, chest: 0.165, depth: 0.112, waist: 0.140, pelv: 0.150, belly: 0.0, bust: 0.0, limb: 1.0 } }
    pub fn woman() -> Body { Body { sh: 0.152, hip: 0.085, thigh: 0.41, shin: 0.385, uarm: 0.265, farm: 0.235, torso: 0.455, neck: 0.106, head: 0.95, chest: 0.135, depth: 0.095, waist: 0.112, pelv: 0.158, belly: 0.0, bust: 0.045, limb: 0.82 } }
    /// равномерно изменить рост
    pub fn scale(mut self, k: f32) -> Body { for q in [&mut self.sh, &mut self.hip, &mut self.thigh, &mut self.shin, &mut self.uarm, &mut self.farm, &mut self.torso, &mut self.neck, &mut self.chest, &mut self.depth, &mut self.waist, &mut self.pelv, &mut self.belly, &mut self.bust] { *q *= k; } self }
}
#[derive(Clone, Copy, Default)] pub struct Arm { /// плечо вперёд, в сторону, скручивание, локоть, кисть
    pub fl: f32, pub ab: f32, pub tw: f32, pub el: f32, pub wr: f32 }
#[derive(Clone, Copy, Default)] pub struct Leg { /// бедро вперёд, в сторону, колено, наклон стопы в мире (плюс — носок вверх), разворот
    pub fl: f32, pub ab: f32, pub kn: f32, pub ft: f32, pub tw: f32 }
#[derive(Clone, Copy, Default)]
pub struct Pose { pub lean: f32, pub hunch: f32, pub twist: f32, pub ptwist: f32, pub roll: f32, pub proll: f32, pub sway: f32, pub neck: f32, pub hp: f32, pub hy: f32, pub hr: f32, pub arm: [Arm; 2], pub leg: [Leg; 2], /// поднять над полом (парение)
    pub lift: f32, /// true — не ставить на пол автоматически, а взять высоту таза py
    pub free: bool, pub py: f32 }
#[derive(Clone, Copy, Default)]
pub struct Skel { pub pelvis: Bone, pub spine: Bone, pub chest: Bone, pub neck: Bone, pub head: Bone, pub uarm: [Bone; 2], pub farm: [Bone; 2], pub hand: [Bone; 2], pub thigh: [Bone; 2], pub shin: [Bone; 2], pub foot: [Bone; 2] }
#[derive(Clone, Copy)]
pub struct Gait { pub step: f32, pub arms: f32, pub knee: f32, pub sway: f32, pub elbow: f32, pub lean: f32, pub hunch: f32, pub ab: f32, pub bob: f32, pub limp: f32, pub twist: f32 }
impl Default for Gait { fn default() -> Self { Gait { step: 0.36, arms: 0.36, knee: 1.0, sway: 0.018, elbow: 0.22, lean: 0.03, hunch: 0.04, ab: 0.09, bob: 1.0, limp: 0.0, twist: 1.0 } } }
fn wrapd(a: f32, c: f32) -> f32 { let mut d = (a - c).rem_euclid(1.0); if d > 0.5 { d -= 1.0; } d }
fn wb(a: f32, c: f32, w: f32) -> f32 { let t = sat(1.0 - wrapd(a, c).abs() / w); t * t * (3.0 - 2.0 * t) }
/// Поза шага для фазы f (0..1); f=0 — удар правой пятки.
pub fn walk(f: f32, g: &Gait) -> Pose {
    let mut p = Pose::default();
    for i in 0..2 {
        let q = (f + 0.5 * i as f32).rem_euclid(1.0); let lm = if i == 1 { 1.0 - g.limp } else { 1.0 };
        p.leg[i] = Leg { fl: (g.step * (q * TAU).cos() + 0.10 * g.step) * lm + 0.35 * g.knee * g.step * wb(q, 0.78, 0.22), ab: 0.0,
            kn: 0.06 + 0.16 * wb(q, 0.13, 0.13) * lm + (0.55 + 1.2 * g.step) * g.knee * lm * wb(q, 0.72, 0.25), ft: 0.30 * wb(q, 0.98, 0.11) * lm - 0.72 * wb(q, 0.63, 0.17) * (g.step / 0.36), tw: 0.10 * SG[i] };
        let s = ((q + 0.5) * TAU).cos();
        p.arm[i] = Arm { fl: g.arms * s + 0.03, ab: g.ab, tw: 0.0, el: g.elbow + 0.45 * g.arms * (s * 0.5 + 0.5), wr: 0.08 };
    }
    let c = (f * TAU).cos(); let s = (f * TAU).sin();
    p.ptwist = 0.10 * c * g.twist; p.twist = -0.17 * c * g.twist; p.proll = 0.035 * s; p.roll = -0.05 * s; p.sway = -g.sway * s; p.lean = g.lean + 0.012 * (f * TAU * 2.0).cos(); p.hunch = g.hunch; p.hp = -0.5 * (g.lean + g.hunch); p
}
pub fn skel(b: &Body, p: &Pose) -> Skel {
    let mut s = Skel::default(); let hy = b.thigh + b.shin + 0.085;
    let root = Bone { o: v(p.sway, if p.free { p.py } else { hy + 0.03 }, 0.0), ..Default::default() };
    s.pelvis = root.child(vs(0.0), 0.0, p.ptwist, p.proll);
    s.spine = root.child(v(0.0, 0.10, 0.0), p.lean, p.ptwist * 0.5 + p.twist * 0.4, p.proll * 0.3 + p.roll * 0.5);
    s.chest = s.spine.child(v(0.0, b.torso * 0.48, -0.005), p.hunch, p.twist * 0.6, p.roll * 0.5);
    s.neck = s.chest.child(v(0.0, b.torso * 0.355, -0.022), 0.16 + p.neck, 0.0, 0.0);
    s.head = s.neck.child(v(0.0, b.neck + 0.075 * b.head, 0.012), -0.16 - p.neck * 0.8 + p.hp, p.hy, p.hr);
    for i in 0..2 {
        let a = p.arm[i]; let l = p.leg[i];
        s.uarm[i] = s.chest.child(v(SG[i] * b.sh, b.torso * 0.265, -0.008), -a.fl, SG[i] * a.tw, SG[i] * a.ab);
        s.farm[i] = s.uarm[i].child(v(0.0, -b.uarm, 0.0), -a.el, SG[i] * -0.25, SG[i] * -0.08);
        s.hand[i] = s.farm[i].child(v(0.0, -b.farm, 0.0), -a.wr, SG[i] * -0.15, 0.0);
        s.thigh[i] = s.pelvis.child(v(SG[i] * b.hip, -0.03, 0.0), -l.fl, SG[i] * l.tw.abs(), SG[i] * (l.ab + 0.015));
        s.shin[i] = s.thigh[i].child(v(0.0, -b.thigh, 0.0), l.kn, 0.0, SG[i] * -0.03);
        let an = s.shin[i].w(v(0.0, -b.shin, 0.0)); s.foot[i] = Bone { o: an, ..Default::default() }.child(vs(0.0), -l.ft, SG[i] * (l.tw.abs() + 0.06), 0.0);
    }
    if !p.free { let mut m = 9.0f32; for i in 0..2 { for q in [v(0., -0.085, -0.07), v(0., -0.085, 0.15)] { m = m.min(s.foot[i].w(q).y); } } s.shift(v(0.0, p.lift - m, 0.0)); }
    s
}
impl Skel {
    pub fn shift(&mut self, d: V3) { for b in [&mut self.pelvis, &mut self.spine, &mut self.chest, &mut self.neck, &mut self.head] { b.o += d; } for i in 0..2 { for b in [&mut self.uarm[i], &mut self.farm[i], &mut self.hand[i], &mut self.thigh[i], &mut self.shin[i], &mut self.foot[i]] { b.o += d; } } }
    /// поставить кисть i в точку t (мир), локоть сгибается к pole; кисть продолжает предплечье
    pub fn reach(&mut self, i: usize, t: V3, pole: V3, b: &Body) { let a = self.uarm[i].o; let (e, h) = ik(a, t, b.uarm, b.farm, pole); let f = self.chest.z; self.uarm[i] = limb(a, e, f); self.farm[i] = limb(e, h, f); self.hand[i] = Bone { o: h, ..self.farm[i] }; }
    /// поставить стопу i в точку t (лодыжка)
    pub fn stand(&mut self, i: usize, t: V3, pole: V3, b: &Body) { let a = self.thigh[i].o; let (e, h) = ik(a, t, b.thigh, b.shin, pole); let f = self.pelvis.z; self.thigh[i] = limb(a, e, f); self.shin[i] = limb(e, h, f); self.foot[i].o = h; }
}
