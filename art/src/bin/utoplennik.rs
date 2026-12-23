//! Утопленник: раздутое тело в мокрой тельняшке и рваном плаще, водоросли, рот полон чёрной воды. Волочит ногу.
use art::prelude::*;
#[path = "../shared/dem4.rs"] mod dem4;
use dem4::*;
use std::f32::consts::TAU;
const STR: u32 = 40; const COAT: u32 = 41; const WEED: u32 = 42; const BLACK: u32 = 43; const PANT: u32 = 44; const RUB: u32 = 45; const NAIL: u32 = 46; const WH: u32 = 47; const TEE: u32 = 48; const DROP: u32 = 49; const COLL: u32 = 50; const EYE2: u32 = 51; const PAW: u32 = 52; const PNAIL: u32 = 53;
const HK_: f32 = HU * 1.14;
fn el2(x: f32, y: f32, a: f32, b: f32) -> f32 { let (u, w) = (x / a, y / b); let k = (u * u + w * w).sqrt(); if k < 0.05 { return -a.min(b); } let g = ((u / a).powi(2) + (w / b).powi(2)).sqrt(); k * (k - 1.0) / g }
#[derive(Clone)]
struct U { dark: bool, s: Skel, b: Body, o: f32, burst: f32, hd: bool, fh: [Hd; 2], st: Strips, hst: Strips, drops: Vec<(V3, f32)>, paw: Vec<(Bone, Hd, f32, V3)>, glass: f32, jig: V3, swing: f32 }

/// Голова в единицах головы. o — раскрытие рта, bu — открывается заплывший глаз
fn head0(q0: V3, o: f32, bu: f32) -> D {
    let bd = (q0 - v(0., -0.2 - 0.3 * o, 0.)).len() - 1.55 - o * 0.4; if bd > 0.6 { return D { d: bd, m: SKIN }; }
    let q = v(q0.x + 0.045 * (q0.y * 1.7 + 0.4).sin(), q0.y + 0.05 * q0.x, q0.z); let m = q.mx(); let jy = -0.66 * o; let mut r = D::new();
    let mut d = ell(q, v(0., 0.24, -0.12), v(0.655, 0.72, 0.80)); d = smin(d, ell(q, v(0., -0.24, 0.14), v(0.53, 0.64, 0.52)), 0.20);
    d = smin(d, ell(m, v(0.42, -0.30 + jy * 0.12, 0.30), v(0.31, 0.31, 0.34)), 0.12); let jo = v(m.x - 0.45 + 0.05 * o, 0.0, (m.z - 0.16) * 0.80); let yc = (m.y - (-0.42 + jy * 0.1)).min(0.0).max(-0.32 + jy * 0.66); let ch = v(jo.x, m.y + 0.42 - jy * 0.1 - yc, jo.z).len() - (0.285 - 0.05 * o * bell(m.y, -0.62 + jy * 0.4, 0.45)); d = smin(d, ch, 0.13);
    d = smin(d, ell(q, v(0., -0.92 + jy, 0.36), v(0.27, 0.18, 0.24)), 0.16); d = smin(d, ell(q, v(0., -1.12 + jy * 0.8, 0.08), v(0.60, 0.26, 0.50)), 0.10);
    d = smin(d, cone(m, v(0.07, 0.26, 0.66), v(0.46, 0.20, 0.42), 0.085, 0.075), 0.12); d = smax(d, -ell(m, v(0.90, 0.24, 0.42), v(0.20, 0.32, 0.30)), 0.16);
    d = smax(d, -ell(q, v(0.27, 0.03, 0.80), v(0.20, 0.145, 0.17)), 0.10);
    // заплывший глаз: опухоль с тугой щелью
    let lift = 0.05 * bu; d = smin(d, ell(q, v(-0.275, 0.035 + lift, 0.575), v(0.245, 0.185 + 0.03 * bu, 0.185)), 0.08);
    let sx = (q.x + 0.275) / 0.19; let sl = cap(v(q.x, q.y + 0.055 - 0.05 * sx * sx, q.z), v(-0.44, 0.03, 0.62), v(-0.11, 0.03, 0.74), 0.012); d = smax(d, -(sl - 0.012), 0.05);
    // нос разбух и расплылся
    d = smin(d, cone(q, v(0., 0.12, 0.63), v(0.01, -0.20, 0.80), 0.065, 0.105), 0.08); d = smin(d, sph(q, v(0.01, -0.225, 0.83), 0.105), 0.05); d = smin(d, ell(m, v(0.125, -0.255, 0.72), v(0.075, 0.062, 0.08)), 0.045); d = smax(d, -ell(m, v(0.062, -0.315, 0.79), v(0.034, 0.030, 0.05)), 0.025);
    // мешок под глазом, складка у носа
    d = smin(d, ell(q, v(0.28, -0.165, 0.56), v(0.17, 0.055, 0.09)), 0.05); d = smax(d, -(cone(m, v(0.17, -0.26, 0.68), v(0.36, -0.60 + jy * 0.4, 0.52), 0.012, 0.012) - 0.012), 0.06);
    // рот
    let hb = 0.085 + 0.50 * o; let ha = 0.205 + 0.085 * o; let cy = -0.505 + jy * 0.45; let yy = q.y + 1.1 * q.x * q.x * (1.0 - 0.7 * o); let e = el2(q.x, yy - cy, ha, hb); let low = sat((cy - yy) / hb * 0.7 + 0.3);
    let zs = 0.635 - 0.75 * q.x * q.x - 0.10 * o * low; let rl = mix(0.066, 0.098, low) * (1.0 - 0.25 * o); let lip = (e * e + (q.z - zs).powi(2)).sqrt() - rl; d = smin(d, lip, 0.06);
    let cav = smax(e + rl * 0.35, (q.z - 0.42).abs() - 0.52, 0.05); d = smax(d, -cav, 0.03);
    // уши
    let em = (m - v(0.675, 0.0, -0.10)).roty(-0.45).rotz(-0.10); let ear = smax(ell(em, vs(0.0), v(0.065, 0.19, 0.12)), -ell(em, v(0.06, 0.01, 0.015), v(0.045, 0.125, 0.07)), 0.03); d = smin(d, ear, 0.05);
    r.add(d, SKIN);
    // живой глаз: белёсый, навыкате
    let c = v(0.27, 0.035, 0.535); let er = 0.190; let hole = ell(q, v(0.27, 0.03, 0.74), v(0.160, 0.098, 0.30)); let lid = smax(sph(q, c, er + 0.030), -hole, 0.014); r.d = smax(smin(r.d, lid, 0.05), -hole, 0.016); r.add(sph(q, c, er), WH);
    if bu > 0.01 { let hole = ell(q, v(-0.275, 0.0 + lift, 0.80), v(0.185, 0.115 * bu, 0.32)); r.d = smax(r.d, -hole, 0.02); r.add(sph(q, v(-0.275, 0.02 + lift, 0.50 + 0.05 * bu), 0.205), EYE2); }
    if o > 0.10 { r.add(teeth_row(q, v(0.0, cy + hb * 0.80, 0.30), 0.20 + 0.06 * o, 0.27, 10, 0.13, -1.0, 6, 0.85), TEE); r.add(teeth_row(q, v(0.0, cy - hb * 0.74, 0.24), 0.18 + 0.06 * o, 0.27, 10, 0.13, 1.0, 9, 0.85), TEE); }
    // чёрная вода во рту
    let lvl = cy - hb * mix(0.10, 0.72, o); r.add(smax(ell(q, v(0., cy, 0.36), v(ha * 1.02, hb * 1.05, 0.30)), q.y - lvl - 0.012 * (q.x * 30.0).sin() * (q.z * 24.0).cos(), 0.03), BLACK);
    r
}
/// где сидят ракушки: висок и шея с одной стороны
fn shells(q: V3) -> f32 { let a = 1.0 - (q - v(0.56, 0.42, 0.22)).len() / 0.40; let b = 1.0 - (q - v(0.52, -0.92, 0.34)).len() / 0.36; let c = 1.0 - (q - v(-0.62, -0.30, 0.22)).len() / 0.24; sat(a.max(b).max(c) * 2.2 + (noise(q * 3.0) - 0.62) * 1.2) }
/// потёки чёрной воды: от губы по подбородку
fn goo(q: V3, o: f32) -> f32 { if q.z < 0.1 { return 0.0; } let jy = -0.66 * o; let hb = 0.085 + 0.50 * o; let cy = -0.505 + jy * 0.45; let y0 = cy - hb * 0.72; let t = (y0 - q.y) / 0.9; if t < -0.06 { return 0.0; } let t = t.max(0.0); let n = noise(v(q.x * 13.0 + 0.6 * (q.y * 7.0).sin(), q.y * 0.9, 3.0)); let w = 0.17 * (1.0 - 0.45 * t) - 0.10 * (q.y * 3.0).sin() * 0.3; let e = 1.0 - (q.x - 0.02 + 0.03 * (q.y * 6.0).sin()).abs() / w; ss(0.0, 0.22, e * 0.62 + (n - 0.42) * 1.7 - 0.75 * t) * ss(1.0, 0.75, t) }
impl U {
    fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / HK_ }
    fn fat(&self, p: V3) -> f32 {
        let c = self.s.chest.l(p); let s = self.s.spine.l(p) - self.jig; let e = self.s.pelvis.l(p); let cm = c.mx();
        let mut d = ell(c, v(0., -0.01, 0.005), v(0.200, 0.215, 0.150)); d = smin(d, cap(c, v(-0.160, 0.112, -0.015), v(0.160, 0.112, -0.015), 0.072), 0.09); d = smin(d, cone(cm, v(0.02, 0.215, -0.02), v(0.13, 0.150, -0.02), 0.085, 0.05), 0.06);
        d = smin(d, ell(cm, v(0.088, -0.065, 0.112), v(0.088, 0.066, 0.052)), 0.05); d = smin(d, ell(s, v(0.012, -0.01, 0.085), v(0.232, 0.215, 0.222)), 0.09); d = smin(d, ell(s, v(0.0, -0.125, 0.085), v(0.215, 0.125, 0.195)), 0.07); d = smin(d, ell(s.mx(), v(0.155, -0.07, -0.01), v(0.10, 0.13, 0.12)), 0.07);
        smin(d, ell(e, v(0., -0.01, -0.01), v(0.190, 0.14, 0.145)), 0.08)
    }
    /// руки без одежды
    fn arm(&self, p: V3, i: usize, g: f32) -> f32 { let a = self.s.uarm[i].l(p); let f = self.s.farm[i].l(p); let b = &self.b; smin(cone3(a, vs(0.0), v(0., -b.uarm, 0.), 0.066 + g, 0.068 + g, 0.054 + g), cone3(f, vs(0.0), v(0., -b.farm, 0.), 0.053 + g, 0.058 + g, 0.036 + g), 0.03) }
    fn body(&self, p: V3) -> D {
        let mut r = D::new(); let s = &self.s; let b = &self.b; let bl = s.spine.l(p); let e = s.pelvis.l(p); let c = s.chest.l(p);
        let tb = (p - s.spine.o).len() - 0.55; if tb < 0.25 {
            let f = self.fat(p); let an = e.x.atan2(e.z);
            // тельняшка: мокрая, задралась на животе
            let mut sh = f - 0.004; if sh < 0.05 { sh += folds(v(bl.x.abs() * 0.8, bl.y, bl.z), v(5.0, 13.0, 5.0), 0.010) + 0.0015; } let hem = -0.115 + 0.045 * noise(v(an * 1.5, 0.0, 3.0)) - 0.02 * ss(0.05, 0.2, e.x); r.add(f, SKIN); r.add(smax(sh, hem - e.y - 0.05 * ss(0.0, -0.2, e.z), 0.006), STR);
            // плащ
            r.join(D { d: self.coat(p, f, e, c, an), m: COAT });
        } else { r.add(tb, COAT); let q = (e - v(0., -0.35, 0.03)).len() - 0.62; if q < 0.2 { let an = e.x.atan2(e.z); r.add(self.coat(p, 9.0, e, c, an), COAT); } else { r.add(q, COAT); } }
        for i in 0..2 { let bb = cap(p, s.uarm[i].o, s.farm[i].o, 0.13).min(cap(p, s.farm[i].o, s.hand[i].o, 0.15)); if bb > r.d.min(0.17) { r.add(bb.max(0.17), COAT); continue; }
            let a = s.uarm[i].l(p); let f = s.farm[i].l(p);
            if i == 0 { let mut sk = self.arm(p, i, 0.0); if sk < 0.02 { sk += 0.002 * (noise(p * 60.0) - 0.5); } r.add(sk, SKIN); let sh = self.arm(p, i, 0.007) + folds(v(f.x, f.y, f.z), v(9.0, 16.0, 9.0), 0.011); let cut = -(f.y + 0.085 + 0.05 * noise(v(f.x * 30.0, f.z * 30.0, 1.0))); r.add(smax(sh, cut, 0.006), STR);
                let q = noise(v(a.x * 22.0, 0.0, a.z * 22.0)); let co = self.arm(p, i, 0.024) + folds(a, v(8.0, 11.0, 8.0), 0.014); r.adds(smax(co, -(a.y + b.uarm * 0.66 + 0.07 * q), 0.006), COAT, 0.02); }
            else { let g = 0.026 + 0.022 * ss(-0.05, -b.farm, f.y); let f = v(f.x, f.y + 0.45 * f.x - 0.3 * f.z, f.z); let mut co = self.arm(p, i, g); let sag = ell(s.farm[i].w(vs(0.0)) - p, v(0., 0.045, 0.), v(0.07, 0.075, 0.07)); co = smin(co, sag, 0.05) + folds(f, v(9.0, 12.0, 9.0), 0.013) + folds(f, v(22.0, 4.0, 22.0), 0.008); let q = noise(v(f.x * 26.0, 3.0, f.z * 26.0)); co = smax(co, -(f.y + b.farm * 0.93 + 0.045 * q), 0.006); let inn = self.arm(p, i, g - 0.012); co = smax(co, -smax(inn, f.y + b.farm * 0.80, 0.01), 0.004); r.adds(co, COAT, 0.02); r.add(self.arm(p, i, 0.0), SKIN); }
        }
        for i in 0..2 { let (h, n) = hand2(s.hand[i].l(p), SG[i], &self.fh[i]); let h = if h < 0.01 { h + 0.0012 * (ridge(p * 120.0, 1) - 0.5) } else { h }; r.adds(h, SKIN, 0.012); r.add(n, NAIL); }
        r
    }
    fn coat(&self, p: V3, body: f32, e: V3, c: V3, an: f32) -> f32 {
        let b = &self.b; let s = &self.s; if e.y > 0.34 { let d = body - 0.030; if d > 0.10 { return d * 0.85 - 0.006; } } let y1 = -0.56; let k = sat((0.12 - e.y) / (0.12 - y1)); let ex = e.x - self.swing * k * k;
        let wv = (an * 6.0 + 3.0 * noise(v(an * 1.7, e.y * 3.0, 2.0))).sin() * 0.024 * k; let el = el2(ex, e.z - 0.02, 0.222 + 0.085 * k + wv, 0.205 + 0.065 * k + wv);
        let mut leg = 9.0f32; for i in 0..2 { let kn = s.shin[i].o; leg = leg.min(cone(p, s.thigh[i].w(v(0., -0.1, 0.)), kn, 0.125, 0.115)).min(cone(p, kn, s.shin[i].w(v(0., -b.shin * 0.7, 0.)), 0.115, 0.115)); }
        let sk = smax(smin(el, leg + 0.4 * wv, 0.11), e.y - 0.12, 0.06); let mut d = smin(body - 0.030, sk, 0.08); if d > 0.12 { return d * 0.85 - 0.006; }
        d += folds(v(an * 0.20 + 0.25 * c.y, c.y, c.z * 0.3), v(15.0, 2.6, 5.0), 0.020) + folds(v(c.x + 0.5 * c.y, c.y - 0.4 * c.x.abs(), c.z), v(6.0, 8.0, 5.0), 0.007); let mut sh = d.abs() - 0.0062;
        // рваный подол
        let tri = |x: f32| (x - x.floor() - 0.5).abs() * 2.0; let hem = y1 + 0.15 * noise(v(an * 1.6 + 5.0, 1.0, 0.0)) + 0.085 * tri(an * 2.1 + 0.3) + 0.03 * tri(an * 7.3); sh = smax(sh, hem - e.y, 0.006);
        // распахнут спереди
        let w = mix(0.075, 0.185, ss(0.15, -0.22, c.y)) + 0.045 * k; let fx = ex - 0.03 - 0.02 * (e.y * 9.0).sin() * k; sh = smax(sh, smin(w - fx.abs(), e.z - 0.02, 0.02), 0.007);
        // дыры и разрывы
        let h = fbm(v(an * 1.9, e.y * 5.0, 7.7), 3); sh = smax(sh, (h - 0.665) * 0.22, 0.004); sh = smax(sh, -(s.neck.l(p) * v(1., 0., 1.)).len() + 0.075, 0.02); sh * 0.72
    }
    fn legs(&self, p: V3) -> D {
        let mut r = D::new(); if p.y > 1.05 { return D { d: p.y - 1.0, m: PANT }; } let s = &self.s; let b = &self.b; let e = s.pelvis.l(p); let mut d = ell(e, v(0., -0.03, -0.01), v(0.192, 0.13, 0.148));
        for i in 0..2 { let a = s.thigh[i].l(p); let k = s.shin[i].l(p);
            let mut t = cone3(a, vs(0.0), v(0., -b.thigh, 0.), 0.108, 0.098, 0.078); t = smin(t, cone3(k, vs(0.0), v(0., -b.shin, 0.), 0.076, 0.076, 0.062), 0.03); if t < 0.05 { let kk = v(k.x, k.y + 0.5 * k.x, k.z); t += folds(kk, v(16.0, 6.0, 14.0), 0.013) + folds(kk, v(8.0, 15.0, 8.0), 0.004 + 0.009 * bell(k.y, 0.0, 0.10)); }
            if i == 1 { let j = noise(v(k.x * 24.0, 0.0, k.z * 24.0)); t = smax(t, -(k.y + 0.13 + 0.10 * j), 0.006); let mut c = cone3(k, vs(0.0), v(0., -b.shin, 0.), 0.060, 0.066, 0.047); c = smin(c, ell(k, v(0., -0.14, -0.022), v(0.058, 0.11, 0.055)), 0.04); r.add(c, SKIN); }
            else { t = smax(t, -(k.y + b.shin * 0.42), 0.01); let bt = cone(k, v(0., -0.13, -0.004), v(0., -b.shin, 0.), 0.090, 0.058) - 0.004 * (1.0 - (k.y * 50.0 + 4.0 * noise(k * 20.0)).sin().abs()) * ss(-0.18, -0.30, k.y); let bt = smax(bt, k.y + 0.13 + 0.012 * noise(k * 30.0) - 0.15 * k.z, 0.006); let bt = smax(bt, -smax(cone(k, v(0., -0.13, -0.004), v(0., -b.shin, 0.), 0.082, 0.05), -(k.y + 0.20), 0.004), 0.003); r.add(bt, RUB); }
            d = if i == 0 { smin(d, t, 0.05) } else { smin(d, t, 0.03) };
        }
        r.add(d, PANT);
        // сапог и распухшая босая ступня
        { let q = s.foot[0].l(p); let mut d = ell(q, v(0., -0.040, 0.085), v(0.056, 0.044, 0.112)); d = smin(d, ell(q, v(0., -0.02, -0.022), v(0.050, 0.060, 0.062)), 0.05); d = smin(d, cone(q, v(0., 0.02, -0.005), v(0., -0.03, 0.05), 0.056, 0.045), 0.04); d = smax(d, -(q.y + 0.084), 0.008); d -= 0.004 * ss(-0.060, -0.064, q.y); r.adds(d, RUB, 0.02); }
        { let q = s.foot[1].l(p); let mut d = ell(q, v(0., -0.040, 0.065), v(0.052, 0.040, 0.095)); d = smin(d, ell(q, v(0., -0.03, -0.02), v(0.044, 0.055, 0.055)), 0.05); d = smin(d, cone(q, v(0., 0.02, -0.004), v(0., -0.03, 0.05), 0.050, 0.040), 0.04);
            for j in 0..5 { let x = -SG[1] * (0.036 - 0.0185 * j as f32); let l = 0.158 - 0.010 * (j * j) as f32 * 0.42; let rr = if j == 0 { 0.0185 } else { 0.0125 }; d = smin(d, cone(q, v(x * 0.9, -0.052, 0.11), v(x, -0.066, l), rr, rr * 0.95), 0.012); r.add(ell(q, v(x, -0.058, l + 0.006), v(rr * 0.6, 0.007, 0.009)), NAIL); }
            d = smax(d, -(q.y + 0.085), 0.008); r.adds(d, SKIN, 0.02); }
        r
    }
    fn neckd(&self, p: V3) -> f32 { let n = self.s.neck.l(p); let mut d = cone(n, v(0., -0.05, 0.0), v(0., 0.10, 0.0), 0.098, 0.088); for i in 0..2 { let y = 0.0 + 0.05 * i as f32; d = smin(d, torus(n - v(0., 0.018 * n.z / 0.1, 0.), v(0., y, 0.012), 0.080, 0.024), 0.014); } d }
    fn headd(&self, p: V3) -> D {
        let q = self.hq(p); let mut r = head0(q, self.o, self.burst); r.d *= HK_ * 0.85; let nk = self.neckd(p); r.adds(nk, SKIN, 0.03);
        if r.m == SKIN && r.d < 0.012 {
            let mut e = 0.0; e -= 0.0014 * vein(p - self.s.head.o, 26.0) * ss(0.02, 0.0, r.d); e += 0.0026 * (fbm(q * 5.0, 2) - 0.5);
            // ракушки на виске и шее
            let mk = shells(q); if mk > 0.02 { let c = cell(q * 8.5); if c.2 > 0.35 { let h = ss(0.50, 0.12, c.0) * mk * (0.35 + 0.8 * c.2); e -= 0.0085 * h - 0.0050 * ss(0.15, 0.08, c.0) * mk; } }
            if self.hd && r.d < 0.004 { let w = ridge(v(q.x * 7.0 + q.y * 3.0, q.y * 11.0, q.z * 7.0) + vs(2.0), 3); e += 0.0016 * (w - 0.4); e += 0.00055 * pore(q, 44.0) + 0.0007 * (noise(q * 55.0) - 0.5); let fr = bell(q.y, 0.42, 0.26) * ss(0.35, 0.5, q.z); e += 0.0016 * fr * (((q.y + 0.05 * (q.x * 5.0).cos() + 0.03 * noise(q * 6.0)) * 46.0).sin().abs() - 0.6); let ey = v(q.x.abs() - 0.27, q.y - 0.03, 0.0).len(); e += 0.0012 * bell(ey, 0.30, 0.09) * ((ey * 130.0 + 3.0 * noise(q * 9.0)).sin()); }
            r.d += e; let g = goo(q, self.o); if g > 0.02 { r.d -= 0.0022 * g; if g > 0.5 { r.m = BLACK; } }
        } r
    }
    fn full(&self, p: V3) -> D {
        let mut r = D::new(); let hb = (p - self.s.head.w(v(0., -0.04 - 0.05 * self.o, 0.))).len() - 0.27 - 0.07 * self.o; if hb < 0.17 { r = self.headd(p); } else { r.add(hb, SKIN); }
        for (b, h, _, _) in &self.paw { let (d, n) = hand2(b.l(p), 1.0, h); let f = b.l(p); let w = cone(f, v(0., 0.02, 0.), v(0., 0.24, 0.), 0.025 * h.sz, 0.034 * h.sz); let d = smin(d, w, 0.02); let d = if d < 0.01 { d + 0.0009 * (ridge(v(f.x * 130.0, f.y * 260.0, f.z * 130.0), 2) - 0.5) } else { d }; r.add(d, PAW); r.add(n, PNAIL); }
        r.join(self.body(p)); r.join(self.legs(p));
        // поднятый воротник
        { let n = self.s.neck.l(p); let q = v(n.x, n.y + 0.030 + 0.20 * n.z.max(0.0), n.z + 0.012); let l = el2(q.x, q.z, 0.120 + 0.45 * q.y.max(0.0), 0.105 + 0.35 * q.y.max(0.0)); let an = n.x.atan2(-n.z); let top = 0.082 + 0.018 * (an * 2.0 + 0.6).sin() - 0.05 * ss(1.2, 2.3, an); let co = smax(l.abs() - 0.0062, (q.y - top).max(-0.03 - q.y), 0.006); let co = smax(co, 2.25 - an.abs() * 0.0 - 2.25 + (an.abs() - 2.35) * 0.08, 0.004); r.add(co * 0.8, COLL); }
        self.st.map(p, &mut r); self.hst.map(p, &mut r);
        for (c, k) in &self.drops { r.add(cone(p, *c, *c + v(0., k * 2.6, 0.), *k, 0.0008), DROP); }
        if self.glass < 9.0 { r.d = smax(r.d, p.z - self.glass, 0.010); }
        r
    }
    /// точка в системе ближайшей кости — чтобы пятна и вены не «плавали» при ходьбе
    fn loc(&self, p: V3) -> V3 { let s = &self.s; let mut b = ((p - s.spine.o).len() - 0.24, s.spine.l(p)); let mut t = |d: f32, q: V3| if d < b.0 { b = (d, q); };
        for i in 0..2 { let k = 3.0 + i as f32; t(cap(p, s.uarm[i].o, s.farm[i].o, 0.075), s.uarm[i].l(p) + v(k, 0., 0.)); t(cap(p, s.farm[i].o, s.hand[i].o, 0.07), s.farm[i].l(p) + v(k, 1.0, 0.)); t(sph(p, s.hand[i].w(v(0., -0.10, 0.)), 0.12), s.farm[i].l(p) + v(k, 1.0, 0.)); t(cap(p, s.thigh[i].o, s.shin[i].o, 0.10), s.thigh[i].l(p) + v(k, 2.0, 0.)); t(cap(p, s.shin[i].o, s.foot[i].o, 0.085), s.shin[i].l(p) + v(k, 3.0, 0.)); t(sph(p, s.foot[i].w(v(0., -0.04, 0.06)), 0.10), s.foot[i].l(p) + v(k, 4.0, 0.)); }
        t(sph(p, s.head.w(v(0., -0.02, 0.)), 0.16), s.head.l(p) + v(9.0, 0., 0.)); b.1 }
    fn skin(&self, p: V3, n: V3) -> Surf {
        let q = self.hq(p); let head = q.len() < 1.75 && p.y > self.s.neck.w(vs(0.0)).y - 0.02; let l = self.loc(p);
        let a = fbm(l * 6.0, 4); let b = fbm(l * 17.0 + vs(9.0), 3); let mut c = rgb(0x8a9a8c).lerp(rgb(0x5f7a80), ss(0.38, 0.62, a)).lerp(rgb(0x6f7c4e), ss(0.50, 0.70, b) * 0.6);
        c = c.lerp(rgb(0x5d4a5a), ss(0.56, 0.74, fbm(l * 9.0 + vs(21.0), 3)) * 0.75); // трупные пятна
        let pa = ss(0.52, 0.70, fbm(l * 12.0 + vs(40.0), 3)); c = c.lerp(rgb(0xb2b8a4), pa * 0.45); // разбухшие белые лоскуты
        let vn = vein(if head { p - self.s.head.o } else { l }, if head { 26.0 } else { 17.0 }); c = c.lerp(rgb(0x2a3338), vn * 0.42);
        if head { let g = |c: V3, r: V3| { let e = q - c; sat(1.0 - v(e.x / r.x, e.y / r.y, e.z / r.z).len()) };
            let eye = g(v(0.27, 0.02, 0.62), v(0.36, 0.30, 0.45)); let sw = g(v(-0.275, 0.03, 0.66), v(0.36, 0.30, 0.45)); c = c.lerp(rgb(0x4a3340), sat(eye * 1.6) * 0.85); c = c.lerp(rgb(0x5c2f3f), sat(sw * 1.5) * 0.9);
            let sx = (q.x + 0.275) / 0.19; let sl = ss(0.045, 0.012, (q.y + 0.055 - 0.05 * sx * sx - 0.03).abs()) * ss(1.05, 0.85, sx.abs()) * ss(0.45, 0.55, q.z); c = c.lerp(rgb(0x14090c), sl);
            let jy = -0.66 * self.o; let hb = 0.085 + 0.50 * self.o; let ha = 0.205 + 0.085 * self.o; let cy = -0.505 + jy * 0.45; let yy = q.y + 1.1 * q.x * q.x * (1.0 - 0.7 * self.o); let e = el2(q.x, yy - cy, ha, hb);
            let lip = ss(0.13, 0.05, e) * ss(0.40, 0.52, q.z); c = c.lerp(rgb(0x3b2f40) * (0.7 + 0.6 * noise(q * 14.0)), lip * 0.9); let inn = ss(0.0, -0.05, e) * ss(0.66, 0.56, q.z); c = c.lerp(rgb(0x120a0c), inn);
            c = c.lerp(rgb(0x0d1012), 0.85 * ss(0.03, 0.0, e.abs().min(0.2)) * ss(cy + 0.02, cy - hb, yy) * 0.6); // затёки от чёрной воды
            let sc = ss(0.32, 0.55, q.y + 0.30 * (-q.z) + 0.10 * noise(v(q.x * 8.0, 0.0, 0.0))) * (0.45 + 0.55 * noise(v(q.x * 34.0, q.z * 8.0, 2.0))); c = c.lerp(rgb(0x1a1f1e), sat(sc * 1.25) * 0.88);
            let mk = shells(q); if mk > 0.02 { let k = cell(q * 8.5); let h = ss(0.42, 0.30, k.0) * ss(0.15, 0.5, mk) * if k.2 > 0.35 { 1.0 } else { 0.0 }; c = c.lerp(rgb(0x9a9684) * (0.55 + 0.5 * k.2) * (0.7 + 0.3 * (k.0 * 60.0).sin().abs()), h * 0.9); c = c.lerp(rgb(0x08080a), ss(0.12, 0.06, k.0) * h); }
            c = c * mix(0.76, 0.92, ss(-0.6, 0.5, q.y)) * if self.hd { 0.82 } else { 1.12 }; { let g1 = fbm(q * 2.6 + vs(30.0), 3); let g2 = fbm(q * 6.5 + vs(50.0), 3); c = c.lerp(rgb(0x3f5a4e), ss(0.46, 0.66, g1) * 0.55); c = c.lerp(rgb(0x2f3f48), ss(0.50, 0.70, g2) * 0.50); c = c * mix(0.60, 1.0, ss(0.85, 0.45, q.x.abs())); } if self.hd { c = c * (1.0 - 0.28 * pore(q, 44.0)); c = c * (0.86 + 0.28 * noise(q * 45.0)); } }
        if self.glass < 9.0 { let k = ss(self.glass - 0.0030, self.glass - 0.0002, p.z); let e = ss(self.glass - 0.016, self.glass - 0.004, p.z) * (1.0 - k); c = c.lerp(rgb(0x6b4f5a), e * 0.45); c = c.lerp(rgb(0xb4bdac) * (0.55 + 0.6 * fbm(p * 45.0, 2)), k * 0.6); }
        let _ = n; Surf::new(c * (0.90 + 0.2 * noise(l * 90.0))).spec(0.42, 26.0).sss(0.45)
    }
}
impl Figure for U {
    fn map(&self, p: V3) -> D { self.full(p) }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf { let mut r = self.surf0(p, n, m); if self.dark { let q = self.hq(p); let k = ss(1.42, 0.92, v(q.x, (q.y + 0.25) * 0.62, 0.0).len()); r.alb = r.alb * mix(0.03, 1.0, k); r.spec *= k; } r }
}
impl U {
    fn surf0(&self, p: V3, n: V3, m: u32) -> Surf {
        let s = &self.s; let l = self.loc(p); let g = fbm(l * 7.0, 3); let slime = ss(0.56, 0.72, fbm(l * 5.0 + vs(12.0), 3));
        match m {
            SKIN => self.skin(p, n),
            STR => { let (a, f) = (s.uarm[0].l(p), s.farm[0].l(p)); let ra = (a.x * a.x + a.z * a.z).sqrt(); let rf = (f.x * f.x + f.z * f.z).sqrt(); let b = s.spine.l(p) - self.jig;
let _ = (ra, rf); let on = cap(p, s.uarm[0].o, s.farm[0].o, 0.066).min(cap(p, s.farm[0].o, s.hand[0].o, 0.058)) < 0.024 && a.y < -0.05; let y = if on { if cap(p, s.uarm[0].o, s.farm[0].o, 0.0) < cap(p, s.farm[0].o, s.hand[0].o, 0.0) { a.y } else { f.y - self.b.uarm } } else { b.y + 0.55 * b.x * b.x - 0.10 * sat(b.z) }; let y = y + 0.006 * (noise(p * 14.0) - 0.5);
                let t = (y / 0.058).rem_euclid(1.0); let w = ss(0.46, 0.50, t) - ss(0.96, 1.0, t); let c = rgb(0x1c2740).lerp(rgb(0xb3b5a4), w); let c = c * (0.70 + 0.5 * g); let c = c.lerp(rgb(0x3c4326), slime * 0.55); let ch = s.chest.l(p); let c = c * (0.62 + 0.38 * ss(-0.34, 0.05, ch.y)); let sp = sat(1.15 - (ch.x - 0.01).abs() / (0.055 + 0.03 * noise(v(ch.y * 14.0, 2.0, 0.0))) * 0.8 + 0.9 * (noise(v(ch.x * 60.0, ch.y * 5.0, 0.0)) - 0.5) + (ch.y - 0.12) * 3.2); let c = c.lerp(rgb(0x121210), 0.80 * ss(0.0, 0.5, sp)); Surf::new(c * (0.9 + 0.2 * noise(p * 260.0))).spec(0.16, 20.0) }
            COAT | COLL => { let st = noise(v(l.x * 50.0, l.y * 5.0, l.z * 50.0)); let c = rgb(0x3f4632).lerp(rgb(0x2a2f28), ss(0.35, 0.65, g)).lerp(rgb(0x55502c), slime * 0.5) * (0.75 + 0.45 * st); let c = c.lerp(rgb(0x6d6a52), ss(0.66, 0.76, fbm(l * 30.0, 2)) * 0.35); Surf::new(c).spec(0.34, 30.0) }
            WEED => { let k = noise(l * 40.0); Surf::new(rgb(0x1c2410).lerp(rgb(0x3a3a18), k) * (0.35 + 0.8 * noise(v(l.x * 260.0, l.y * 30.0, l.z * 260.0)))).spec(0.34, 40.0) }
            HAIR => Surf::new(rgb(0x171a17) * (0.7 + 0.6 * noise(l * 90.0))).spec(0.5, 30.0),
            BLACK => { let g = |x: f32, y: f32, z: f32, k: f32| sat(n.dot(v(x, y, z).norm())).powf(k); let h = 0.40 * g(0.10, 0.50, 0.85, 70.0) + 0.16 * g(-0.35, 0.15, 0.90, 90.0) + 0.05 * g(0.0, 0.6, 0.8, 8.0); Surf::new(vs(0.0035) + v(0.80, 0.95, 1.0) * h).spec(0.0, 70.0) } DROP => Surf::new(rgb(0x59686a)).spec(0.8, 40.0),
            PANT => Surf::new(rgb(0x2f3436).lerp(rgb(0x2b2e1c), slime * 0.7) * (0.6 + 0.7 * g)).spec(0.18, 20.0), RUB => { let q = ss(0.5, 0.7, fbm(p * 9.0, 3)); Surf::new(rgb(0x14171a).lerp(rgb(0x4a4632), q * 0.55 * ss(0.35, 0.0, p.y))).spec(0.55, 34.0) }
            PNAIL => Surf::new(rgb(0x2b2716) * (0.6 + 0.8 * noise(p * 300.0))).spec(0.5, 30.0),
            NAIL => Surf::new(rgb(0x4d4a34) * (0.6 + 0.5 * noise(p * 200.0))).spec(0.4, 30.0),
            WH => { let q = self.hq(p); let e = (q - v(0.27, 0.035, 0.535)).norm(); let g = v(0.16, 0.12, 1.0).norm(); let k = e.dot(g); let mut c = rgb(0xb3bbb0) * (0.75 + 0.25 * noise(q * 9.0)); c = c.lerp(rgb(0x6d2f2c), ss(0.62, 0.95, ridge(v(e.x * 7.0, e.y * 7.0, 1.0), 2)) * 0.45 * ss(0.96, 0.80, k)); if k > 0.90 { c = rgb(0x73827f) * (0.7 + 0.5 * noise(e * 30.0)); } c = c * (1.0 - 0.60 * bell(k, 0.90, 0.025)); if k > 0.978 { c = c * 0.16; } Surf::new(c).spec(0.9, 60.0) }
            EYE2 => { let q = self.hq(p); let e = (q - v(-0.275, 0.02 + 0.05 * self.burst, 0.50 + 0.05 * self.burst)).norm(); let k = e.dot(v(0.10, -0.10, 1.0).norm()); let mut c = rgb(0xc4b98e) * (0.8 + 0.25 * noise(q * 9.0)); c = c.lerp(rgb(0x7a1713), ss(0.55, 0.92, ridge(v(e.x * 6.0, e.y * 6.0, 4.0), 3)) * 0.85 * ss(0.985, 0.90, k)); if k > 0.955 { c = rgb(0x3a2a10); } if k > 0.984 { c = vs(0.004); } Surf::new(c).spec(0.9, 60.0) }
            TEE => Surf::new(rgb(0x7d7350).lerp(rgb(0x2c2614), ss(0.45, 0.7, noise(self.hq(p) * 12.0)))).spec(0.5, 30.0),
            PAW => { let l = self.paw.iter().map(|b| (b.0.l(p), hand2(b.0.l(p), 1.0, &b.1).0)).fold((vs(0.0), 9.0f32), |a, q| if q.1 < a.1 { q } else { a }).0; let a = fbm(l * 30.0, 3); let c = rgb(0x93a093).lerp(rgb(0x55686c), ss(0.38, 0.62, a)).lerp(rgb(0x5b4652), ss(0.50, 0.75, fbm(l * 22.0 + vs(8.0), 2)) * 0.6) * (0.75 + 0.4 * noise(l * 160.0)); let c = c.lerp(rgb(0x1b2024), vein(l, 60.0) * 0.35); let c = c.lerp(rgb(0x07080a), ss(-0.045, 0.02, l.y + 0.03 * (noise(l * 60.0) - 0.5)) * 0.9); let c = c.lerp(rgb(0x08090b), ss(0.50, 0.62, fbm(v(l.x * 50.0, l.y * 14.0, l.z * 50.0) + vs(3.0), 2)) * 0.85); Surf::new(c).spec(0.5, 30.0).sss(0.4) }
            _ => Surf::new(vs(0.3)),
        }
    }
}
fn body() -> Body { let mut b = Body::man().scale(1.03); b.sh = 0.200; b.neck = 0.080; b.head = 1.14; b.torso = 0.50; b }
/// Мелочи, которые каждый кадр считаются заново: водоросли, волосы, капли
fn dress(mut u: U, f: f32, drip: bool, big: bool) -> U {
    let t = |k: f32, ph: f32| (TAU * (f * k + ph)).sin(); let hb = u.s.head; let base = u.clone(); let skull = |p: V3| base.headd(p).d; let mut h = vec![];
    // мокрые пряди
    let n = if big { 150 } else { 44 }; for i in 0..n { let r = h3(i, 3, 1); let r2 = h3(i, 9, 2); let r3 = h3(i, 4, 7); let a = (i as f32 / n as f32 - 0.5) * 4.6 + (r - 0.5) * 0.2; let up = 0.80 - 0.25 * r2; let dir = v(a.sin(), 0.05, a.cos()); let p0 = hb.w((dir * (0.35 + 0.35 * r2) + v(0., up, -0.12)) * HK_); let ln = (0.075 + 0.085 * r3) * if a.abs() < 0.7 { if big { 0.75 } else { 0.50 } } else { 1.25 };
        let p = cling(&skull, p0, hb.wd(dir + v(0.25, -0.1, 0.)), ln, 10, 0.0010, 0.10, 0.30, (i / if big { 7 } else { 4 }) as f32 * 1.7); let w = if big { 0.0005 + 0.0010 * r2 * r2 } else { 0.0017 + 0.0014 * r2 }; h.push(Strip::new(p, hb.x, 0.0, &|_| 0.0, &|k| w * (1.0 - 0.75 * k), HAIR)); }
    // водоросли на голове
    for (i, (x, y, z, l, w)) in [(0.16f32, 0.92f32, 0.22f32, 0.15f32, 0.0050f32), (-0.36, 0.84, 0.15, 0.32, 0.0062), (0.42, 0.75, 0.0, 0.36, 0.0080), (0.50, 0.66, 0.16, 0.26, 0.0045), (-0.50, 0.60, -0.10, 0.34, 0.0070)].iter().enumerate() { let p = cling(&skull, hb.w(v(*x, *y, *z) * HK_), hb.wd(v(*x * 1.2, -0.2, 0.55)), *l, 14, 0.002, 0.30, 0.45, 2.0 + i as f32); let q = i as f32; h.push(Strip::new(p, hb.x, 0.8 - 0.4 * q, &|k| *w * 0.85 * ss(-0.01, 0.10, k) * (1.0 - 0.8 * k * k) * (0.45 + 0.9 * noise(v(k * 19.0, q, 0.0))), &|_| 0.0013, WEED)); }
    // тягучие нити чёрной воды с подбородка
    let o = u.o; for i in 0..4 { let x = [-0.10, 0.02, 0.09, 0.16][i as usize]; let ln = 0.03 + 0.05 * h3(i, 2, 2) + 0.03 * (f + i as f32 * 0.29).rem_euclid(1.0); let mut p0 = hb.w(v(x, -1.02 - 0.66 * o, 0.60) * HK_); for _ in 0..6 { p0 = p0 + v(0., -0.35, 0.94) * (0.0 - skull(p0)); } let p = hang(p0 + v(0., 0.008, -0.003), ln, 6, vs(0.0), 0.02, i as f32); h.push(Strip::new(p, hb.x, 0.0, &|_| 0.0, &|k| 0.0012 + 0.0040 * (1.0 - k).powi(3) + 0.0022 * bell(k, 0.96, 0.10), BLACK)); }
    u.hst = Strips::new(h);
    // на плечах, рукавах и подоле
    let mut w = vec![]; let sw = |k: f32, ph: f32| v(0.035 * t(1.0, ph) * k, 0.0, 0.03 * t(1.0, ph + 0.3) * k); let bd = |p: V3| { let mut r = base.body(p); r.join(base.legs(p)); r.d };
    for (i, (x, z, l, wd)) in [(-0.19f32, 0.05f32, 0.42f32, 0.013f32), (-0.13, 0.08, 0.55, 0.010), (0.15, 0.09, 0.48, 0.012), (0.21, 0.03, 0.40, 0.011), (-0.22, -0.02, 0.36, 0.009)].iter().enumerate() { let q = i as f32; let p = cling(&bd, u.s.chest.w(v(*x, 0.24, *z)), v(*x * 0.8, -0.3, 0.6), *l, 16, 0.003, 0.16, 0.5, 5.0 + q); w.push(Strip::new(p, u.s.chest.x, 1.0 - 0.5 * q, &|k| *wd * ss(-0.01, 0.09, k) * (1.0 - 0.75 * k * k) * (0.7 + 0.3 * (k * 24.0 + q).sin()), &|_| 0.0016, WEED)); }
    for i in 0..2 { for j in 0..4 { let q = (i * 4 + j) as f32; let r = h3(j as i32, i as i32, 6); let a = u.s.farm[i].w(v(0.0, -u.b.farm * (0.18 + 0.22 * j as f32), 0.0)) - v(0., 0.045 + if i == 1 { 0.02 } else { 0.0 }, 0.); let cl = if (i + j) % 2 == 0 { WEED } else { COAT }; let p = hang(a, 0.10 + 0.20 * r, 8, sw(0.8, 0.13 * q), 0.10, q); w.push(Strip::new(p, v(1.0, 0., 0.6), 1.2, &|k| (0.007 + 0.006 * r) * (1.0 - 0.8 * k), &|_| 0.0018, cl)); } }
    // лохмотья подола
    let e = u.s.pelvis; for i in 0..13 { let a = 1.05 + (i as f32 / 12.0) * (TAU - 2.1); let r = h3(i, 7, 7); let q = v(0.285 * a.sin(), -0.33 - 0.05 * r, 0.02 + 0.258 * a.cos()); let p = hang(e.w(q) + v(u.swing * 0.5, 0., 0.), 0.24 + 0.17 * r, 6, sw(0.9, i as f32 * 0.17), 0.06, i as f32); w.push(Strip::new(p, v(a.cos(), 0., -a.sin()), 0.5, &|k| (0.026 + 0.014 * r) * (0.35 + 0.65 * ss(0.0, 0.3, k)) * (1.0 - 0.93 * k * k), &|_| 0.0030, COAT)); }
    u.st = Strips::new(w);
    // капли: с пальцев, подола, подбородка
    if drip { let mut src = vec![]; for i in 0..2 { src.push(u.s.hand[i].w(v(0., -0.19, 0.01))); src.push(u.s.farm[i].w(v(0., -0.12, 0.)) - v(0., 0.09, 0.)); } for i in 0..7 { let a = 0.6 + i as f32 * 0.85; src.push(e.w(v(0.28 * a.sin(), -0.58, 0.24 * a.cos()))); } src.push(hb.w(v(0.03, -1.05 - 0.6 * o, 0.62) * HK_)); src.push(hb.w(v(-0.05, -1.1 - 0.6 * o, 0.60) * HK_));
        for (i, s) in src.iter().enumerate() { for j in 0..2 { let k = (f * (1.0 + (i % 2) as f32) + h3(i as i32, j, 3)).rem_euclid(1.0); let y = s.y - 0.02 - 1.9 * k * k; if y > 0.012 { u.drops.push((v(s.x, y, s.z), 0.0042 + 0.0030 * h3(i as i32, j, 8))); } } } }
    u
}
fn blank(b: Body, s: Skel) -> U { let h = Hd { curl: [0.30, 0.36, 0.40, 0.46], spread: 0.09, len: 1.06, fat: 1.42, tc: 0.3, ts: 0.6, nail: 0.0, sz: 1.10, kn: 0.2 }; U { dark: false, s, b, o: 0.10, burst: 0.0, hd: false, fh: [h; 2], st: Strips::default(), hst: Strips::default(), drops: vec![], paw: vec![], glass: 99.0, jig: vs(0.0), swing: 0.0 } }
fn mk_walk(f: f32) -> U {
    let b = body(); let g = Gait { step: 0.27, arms: 0.12, knee: 0.75, sway: 0.050, elbow: 0.30, lean: 0.12, hunch: 0.20, ab: 0.27, limp: 0.62, twist: 1.7, ..Default::default() }; let mut p = walk(f, &g); let s = (f * TAU).sin(); let c = (f * TAU).cos();
    p.leg[1].tw = 0.55; p.leg[1].ab = 0.10; p.leg[1].ft = -0.22 * (0.5 - 0.5 * c) - 0.05; p.leg[0].ab = 0.05; p.roll = -0.10 * s - 0.09; p.twist += 0.06; p.proll = 0.075 * s; p.hr = 0.27 + 0.08 * (f * TAU - 0.9).sin(); p.hy = -0.05 + 0.08 * (f * TAU - 0.5).cos(); p.hp = -0.20 + 0.04 * (f * 2.0 * TAU - 0.8).sin();
    p.arm[0].el = 0.45; p.arm[0].ab = 0.36; p.arm[1].ab = 0.24; p.arm[0].fl = 0.18 + 0.12 * (f * TAU - 0.6).cos(); p.arm[1].fl = -0.02 - 0.14 * (f * TAU - 0.6).cos();
    let mut u = blank(b, skel(&b, &p)); u.jig = v(0.010 * (f * TAU - 0.8).sin(), 0.010 * (f * 2.0 * TAU - 0.9).cos(), 0.0); u.swing = 0.035 * (f * TAU - 1.0).sin(); u.o = 0.13 + 0.04 * s; dress(u, f, true, false)
}
fn mk_rage(f: f32) -> U {
    let b = body(); let g = Gait { step: 0.40, arms: 0.0, knee: 1.0, sway: 0.060, lean: 0.26, hunch: 0.16, ab: 0.2, limp: 0.30, twist: 1.6, ..Default::default() }; let mut p = walk(f, &g); let s = (f * TAU).sin();
    p.roll = -0.12 * s; p.proll = 0.07 * s; p.hr = -0.16 + 0.10 * (f * TAU - 0.9).sin(); p.hp = -0.52; p.leg[1].tw = 0.4;
    let mut u = blank(b, skel(&b, &p)); let sw = |k: f32| (f * TAU + k).sin();
    for i in 0..2 { let t = v(SG[i] * (0.33 + 0.03 * sw(i as f32 * 2.0)), if i == 0 { 1.62 } else { 1.47 } + 0.06 * sw(1.0 + i as f32 * 2.6), 0.62 + 0.05 * sw(0.5 + i as f32 * 3.0)); u.s.reach(i, t, v(SG[i] * 0.9, -0.8, -0.1), &b); let h = u.s.hand[i].o; u.s.hand[i] = aim(h, v(SG[i] * 0.18, 0.62, 0.55), v(0., -0.45, 0.9), SG[i]); let c = 0.30 + 0.12 * sw(i as f32 * 1.7); u.fh[i].curl = [c, c + 0.08, c + 0.05, c + 0.15]; u.fh[i].spread = 0.22; u.fh[i].ts = 0.95; }
    u.jig = v(0.014 * (f * TAU - 0.8).sin(), 0.016 * (f * 2.0 * TAU - 0.9).cos(), 0.0); u.swing = 0.05 * (f * TAU - 1.0).sin(); u.o = 0.80 + 0.10 * s; u.burst = 0.0; dress(u, f, true, false)
}
fn mk_glass(f: f32) -> U {
    let k = (f * 4.0).round() as i32; let j = |a: i32| h3(k, a, 5) - 0.5; let b = body(); let mut p = Pose { lean: 0.24, hunch: 0.13, ..Default::default() }; p.leg[0] = Leg { fl: -0.10, ab: 0.10, kn: 0.10, ..Default::default() }; p.leg[1] = Leg { fl: -0.30, ab: 0.14, kn: 0.12, ft: -0.2, tw: 0.5 }; p.hr = 0.20 + 0.10 * j(1); p.hy = 0.14 + 0.20 * j(2); p.hp = -0.40 + 0.06 * j(3); p.roll = 0.05 * j(4);
    let mut u = blank(b, skel(&b, &p)); let mut zm = -9.0f32; for a in -4..=4 { for c in -6..=3 { let mut z = u.s.head.o.z + 0.4; for _ in 0..50 { z -= u.headd(v(u.s.head.o.x + 0.025 * a as f32, u.s.head.o.y + 0.025 * c as f32, z)).d; if z < u.s.head.o.z { break; } } zm = zm.max(z); } } let zg = zm - 0.017; u.glass = zg;
    for i in 0..2 { let t = v(SG[i] * (0.185 + 0.03 * j(6 + i as i32)) + u.s.head.o.x, if i == 0 { 1.68 } else { 1.19 } + 0.05 * j(8 + i as i32), zg - 0.0185); u.s.reach(i, t, v(SG[i] * 0.9, -0.9, -0.9), &b); let h = u.s.hand[i].o; u.s.hand[i] = aim(h, v(SG[i] * if i == 0 { 0.05 } else { 0.5 }, 1.0, 0.03), v(0., -0.02, 1.), SG[i]); u.fh[i].curl = [0.05, 0.03, 0.05, 0.08]; u.fh[i].spread = 0.20; u.fh[i].ts = 0.95; u.fh[i].tc = 0.05; }
    u.o = [0.16, 0.30, 0.22, 0.42][k as usize % 4]; u.hd = true; dress(u, f, false, false)
}
fn mk_scare(f: f32) -> U {
    let k = sat(f / 0.75); let b = body(); let mut p = Pose { lean: 0.22, hunch: 0.15, ..Default::default() }; p.hp = -0.40; p.hr = 0.10 - 0.22 * k; p.hy = 0.06; let mut u = blank(b, skel(&b, &p)); u.o = 0.16 + 1.10 * k; u.burst = ss(0.25, 0.9, k) * 1.15; u.hd = true; u.dark = true;
    let h = u.s.head; let cy = -0.505 - 0.30 * u.o; let hb = 0.085 + 0.50 * u.o; let mut hd = Hd { curl: [0.55, 0.50, 0.55, 0.62], spread: 0.13, len: 1.25, fat: 0.92, tc: 0.35, ts: 0.7, nail: 0.010, sz: 0.62 + 0.14 * k, kn: 1.4 };
    if k > 0.2 { let z = mix(0.10, 0.60, k); let o = h.w(v(-0.10, cy - hb * 0.52, z) * HK_); let c = 0.42 + 0.22 * k; hd.curl = [c, c - 0.02, c + 0.04, c + 0.1]; hd.spread = 0.17; u.paw.push((aim(o, h.wd(v(-0.22, -0.30 * k, 1.0)), h.wd(v(0., -1., -0.2)), 1.0), hd, 0.0, o)); }
    if k > 0.6 { let t = ss(0.4, 1.0, k); let o = h.w(v(0.13, cy + hb * 0.02, mix(0.25, 1.05, t)) * HK_); let mut h2 = hd; h2.sz = 0.62 + 0.12 * t; h2.curl = [0.26, 0.16, 0.20, 0.32]; h2.spread = 0.30; h2.ts = 1.0; h2.tc = 0.35; u.paw.push((aim(o, h.wd(v(0.28, 0.75, 0.72)), h.wd(v(-0.12, -0.45, 1.0)), 1.0), h2, 0.0, o)); }
    u.s.shift(v(0.0, -0.015 * k, 0.15 * k)); for q in u.paw.iter_mut() { q.0.o += v(0.0, -0.015 * k, 0.15 * k); }
    dress(u, f, false, true)
}
fn main() {
    let face = || { let mut u = mk_walk(0.05); u.hd = false; let f = 0.05; u.drops.clear(); let mut u = dress(u, f, false, false); u.drops.clear(); u };
    let hc = face().s.head.w(v(0.0, -0.30, 0.0) * HK_); let sc = mk_scare(0.0).s.head.w(v(0.0, -0.32, 0.3) * HK_);
    go("utoplennik", vec![
        Clip { name: "walk", n: 12, cam: Cam::walk(1.4, 2.05, false), make: Box::new(|f| Box::new(mk_walk(f))) }, Clip { name: "rage", n: 8, cam: Cam::walk(1.5, 2.15, false), make: Box::new(|f| Box::new(mk_rage(f))) },
        Clip { name: "glass", n: 4, cam: Cam::walk(1.4, 2.20, false), make: Box::new(|f| Box::new(mk_glass(f))) }, Clip { name: "scare", n: 4, cam: Cam::close(sc, 0.35, 0.72, 480, 480), make: Box::new(|f| Box::new(mk_scare(f))) },
        Clip { name: "face", n: 1, cam: Cam::close(hc, 0.42, 3.0, 96, 112), make: Box::new(move |_| Box::new(face())) }]);
}
