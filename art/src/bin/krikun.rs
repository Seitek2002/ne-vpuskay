//! Крикун: подменыш. norm — добродушный усатый мужчина в дублёнке; walk — челюсть отвисла до груди, глаза закатились; rage — вопль.
use art::prelude::*;
#[path = "../shared/dem4.rs"] mod dem4;
use dem4::*;
use std::f32::consts::TAU;
const SUE: u32 = 40; const FUR: u32 = 41; const SWE: u32 = 42; const TRO: u32 = 43; const BOO: u32 = 44; const SOL: u32 = 45; const NAIL: u32 = 46; const FACE: u32 = 47; const EYES: u32 = 48; const TEE: u32 = 49; const MUS: u32 = 50; const TOG: u32 = 51; const HND: u32 = 52; const DRO: u32 = 53; const GUL: u32 = 54;
/// Состояние рта: drop — насколько отвисла челюсть (0 — обычное лицо), gape — раскрыт вширь, sw — челюсть качается вбок, eye — зрачки: 0 закатились, 1 смотрят на вас
#[derive(Clone, Copy)] struct Maw { drop: f32, gape: f32, sw: f32, eye: f32, dem: bool, hd: bool }
struct K { h: Human, w: Maw, dark: bool, fh: [Hd; 2], st: Strips, glass: f32, swing: f32, flap: f32 }
/// щель рта на плоскости: (расстояние до края, верх, низ, t вдоль рта, z края)
fn slot(q: V3, w: &Maw) -> (f32, f32, f32, f32, f32) {
    let jy = -1.72 * w.drop; let ha = 0.175 + 0.045 * w.drop.min(1.0) + w.gape; let yt = -0.415 + 0.10 * w.gape; let yb = -0.60 + jy - 0.35 * w.gape; let t = sat((yt - q.y) / (yt - yb)); let hh = ha * (1.0 - 0.16 * bell(t, 0.42, 0.40) * w.drop.min(1.0)) * (1.0 + 1.3 * w.gape * (t - 0.45)); let x = q.x - w.sw * t * t; let yc = q.y.max((yb + ha).min(yt - ha * 0.7)).min(yt - ha * 0.7); let e = ((q.y - yc).powi(2) * if q.y > yc { 1.9 } else { 1.0 } + x * x).sqrt() - hh; let zs = mix(0.62, 0.46 + 0.50 * w.drop.min(1.2), t.powf(0.8)); (e, yt, yb, t, zs)
}
/// рваные щели в растянутых щеках 0..1
fn slits(q: V3, w: &Maw, t: f32) -> f32 { if w.drop < 0.3 { return 0.0; } let a = q.x.abs() * 11.0 + q.z * 9.0; ss(0.60, 0.72, noise(v(a + 7.0 * q.x.signum(), q.y * 1.5, 2.0))) * bell(t, 0.45, 0.38) * ss(0.3, 0.8, w.drop) }
fn hair_m(q: V3, dem: bool) -> f32 {
    let b = q.len() - 1.5; if b > 0.5 { return b; } let ang = q.x.atan2(-q.z + 0.30); let up = q.y - 0.55; let part = q.x + 0.26; let flow = q.x * 0.9 + q.z * 0.35; let top = ss(0.35, 0.75, q.y);
    let a = noise(v(flow * 3.0 + 2.0, q.z * 9.0 - q.x * 3.0, q.y * 2.0)) * top + noise(v(ang * 9.0, q.y * 2.0, 3.0)) * (1.0 - top); let c = noise(v(flow * 5.0, q.z * 26.0 - q.x * 9.0, q.y * 4.0)) * top + noise(v(ang * 26.0, q.y * 3.0, 8.0)) * (1.0 - top);
    let quiff = 0.075 * bell(q.z, 0.48, 0.42) * ss(-0.30, -0.05, q.x) * ss(0.45, 0.75, q.y); let mut d = ell(q, v(0., 0.27, -0.14), v(0.695, 0.80, 0.83)) - quiff - 0.012 * ss(0.0, 0.2, part) + 0.05 * bell(part, 0.0, 0.035) * ss(0.3, 0.5, q.z + 0.6);
    let low = -0.36 + 0.50 * ss(-0.35, 0.08, q.z) - 0.16 * ss(0.06, 0.16, q.z) + 0.05 * c; d = smax(d, low - q.y, 0.07); let m = q.mx(); let hl = 0.655 - 0.10 * (m.x / 0.4).powi(2) + 0.12 * bell(m.x, 0.36, 0.16) + 0.05 * (a - 0.5); let fc = smax(m.x - 0.555, q.y - hl, 0.14).max(0.10 - q.z + 0.25 * (m.x - 0.45).max(0.0)); d = smax(d, -fc, 0.05); let _ = up;
    if dem { d -= 0.05 * (ridge(v(q.x * 3.4 + q.y, q.y * 2.6, q.z * 3.4), 2) - 0.35); } (d + (a - 0.5) * 0.085 + (c - 0.5) * 0.045) * 0.85
}
fn head_m(q: V3, w: &Maw) -> D {
    let mut r = D::new(); let b = v(q.x, (q.y + 0.2).max(0.0) + (q.y + 0.6 + 1.8 * w.drop + 0.4 * w.gape).min(0.0), q.z - 0.1).len() - 1.35 - 0.35 * w.drop - 0.3 * w.gape; if b > 0.5 { return D { d: b, m: FACE }; }
    let m = q.mx(); let dm = if w.dem { 1.0 } else { 0.0 };
    let mut d = ell(q, v(0., 0.24, -0.13), v(0.665, 0.755, 0.80)); d = smin(d, ell(q, v(0., -0.14, 0.17), v(0.475, 0.56, 0.50)), 0.20);
    d = smin(d, ell(m, v(0.32, -0.15 + 0.03 * dm, 0.41), v(0.190, 0.165 - 0.06 * dm, 0.20 - 0.02 * dm)), 0.13); d = smin(d, cone(m, v(0.09, 0.215, 0.635), v(0.43, 0.20, 0.43), 0.078, 0.065), 0.13);
    d = smax(d, -ell(m, v(0.88, 0.16, 0.42), v(0.20, 0.34, 0.30)), 0.16); d = smax(d, -ell(m, v(0.265, 0.04, 0.765), v(0.185, 0.125 + 0.03 * dm, 0.165 + 0.03 * dm)), 0.11);
    if w.dem { // щёки провалились и тянутся за челюстью
        let (e, _, yb, t, zs) = slot(q, w); let vf = noise(v(q.x * 15.0, q.y * 1.3, q.z * 15.0)) - 0.5; let sl = slits(q, w, t); let wall = 0.115 + 0.05 * ss(0.75, 1.0, t) + 0.08 * ss(0.25, 0.0, t);
        let mut s = smax(e - wall - 0.045 * vf, (q.z - (zs - 0.42)).abs() - 0.42, 0.15); s = smin(s, ell(q, v(w.sw, yb - 0.13, zs - 0.10), v(0.19, 0.13, 0.13)), 0.12); s = smin(s, cone(m, v(0.40, -0.30, 0.02), v(0.26, yb * 0.6, zs * 0.4 + 0.0), 0.10, 0.06), 0.14); d = smin(d, s, 0.13);
        d += 0.030 * sl; d = smax(d, -smax(e + 0.012, (q.z - zs - 0.1).abs() - 0.82, 0.03), 0.035); let lst = noise(v(q.y * 30.0 * ss(0.05, 0.15, q.x.abs()), q.x * 30.0 * ss(0.15, 0.05, q.x.abs()), 4.0)); d -= (0.012 + 0.034 * lst) * bell(e, 0.012, 0.070) * ss(-0.12, 0.0, q.z - zs + 0.06); d += 0.030 * (noise(v(q.x * 26.0, q.y * 3.0, q.z * 26.0)) - 0.5) * ss(0.30, 0.10, e) * ss(-0.1, 0.2, q.z);
    } else { let my = -0.468; let sm = 0.088;
        d = smin(d, cone(m, v(0.355, -0.36, -0.04), v(0.115, -0.80, 0.40), 0.115, 0.105), 0.17); d = smin(d, ell(q, v(0., -0.82, 0.465), v(0.145, 0.105, 0.10)), 0.13); d = smin(d, ell(q, v(0., -0.46, 0.485), v(0.225, 0.18, 0.175)), 0.15);
        d = smin(d, smin(ell(q, v(0., my - 0.040, 0.640), v(0.120, 0.036, 0.040)), cone(m, v(0.08, my - 0.030, 0.63), v(0.180, my + sm, 0.565), 0.022, 0.008), 0.025), 0.02); let ly = my + sm * (m.x / 0.18).powi(2); d = smax(d, -ell(v(q.x, q.y - ly + my, q.z), v(0., my, 0.71), v(0.180, 0.008, 0.10)), 0.012);
        d = smax(d, -(cone(m, v(0.135, -0.25, 0.675), v(0.265, -0.44, 0.52), 0.010, 0.010) - 0.006), 0.055); let cr = v(m.x - 0.45, q.y - 0.01, 0.0); let cx = cr.len(); if cx < 0.2 && q.z > 0.1 { d += 0.007 * bell(cx, 0.09, 0.09) * ss(0.0, 0.04, cr.x) * (cr.y.atan2(cr.x) * 7.0).sin(); } }
    // нос картошкой
    d = smin(d, cone(q, v(0., 0.10, 0.62), v(0., -0.205 - 0.02 * dm, 0.785), 0.052 - 0.012 * dm, 0.070 - 0.022 * dm), 0.085); d = smin(d, sph(q, v(0., -0.225 - 0.02 * dm, 0.805), 0.082 - 0.026 * dm), 0.045); d = smin(d, ell(m, v(0.094, -0.250 - 0.02 * dm, 0.72), v(0.054 - 0.012 * dm, 0.048 - 0.006 * dm, 0.062)), 0.04); d = smax(d, -ell(m, v(0.046, -0.300 - 0.02 * dm, 0.765), v(0.026, 0.024 + 0.014 * dm, 0.045)), 0.02);
    let e = m - v(0.668, 0.0, -0.10); let e = e.roty(-0.50).rotz(-0.10); d = smin(d, smax(ell(e, vs(0.0), v(0.058, 0.19, 0.12)), -ell(e, v(0.058, 0.01, 0.015), v(0.047, 0.13, 0.075)), 0.03), 0.05); r.add(d * if w.dem { 0.82 } else { 0.95 }, FACE);
    // глаза
    let c = v(0.265, 0.035, 0.485); let er = 0.152 + 0.010 * dm; let tl = (m.x - 0.265) * if w.dem { -0.30 } else { -0.16 }; let ho = if w.dem { 0.086 + 0.014 * w.eye } else { 0.057 }; let hole = ell(m, v(0.265, 0.022 + tl + 0.02 * dm, 0.70), v(0.138, ho, 0.28)); let lid = smax(sph(m, c, er + 0.024), -hole, 0.012); r.d = smax(smin(r.d, lid, 0.045), -hole, 0.014); r.add(sph(m, c, er), EYES);
    // усы
    { let mm = v(m.x, q.y + 0.10 * (m.x / 0.2).powi(2) * 1.0, q.z); let st = noise(v(q.x * 46.0, q.y * 7.0, 1.0)); let u = smin(ell(mm, v(0.060, -0.366, 0.672), v(0.135, 0.056, 0.064)), cone(m, v(0.14, -0.395, 0.625), v(0.235, -0.470 - 0.03 * dm, 0.530), 0.042, 0.014), 0.04); r.add(u + 0.018 * (st - 0.6), MUS); }
    if w.dem { let (_, yt, yb, _, zs) = slot(q, w); let g = w.gape; r.add(teeth_row(q, v(0.0, yt - 0.035, 0.24), 0.155 + 0.9 * g, 0.31, 11, 0.115 + 0.10 * g, -1.0, 3, 0.45), TEE); r.add(teeth_row(q - v(w.sw, 0., 0.), v(0.0, yb + 0.055, zs - 0.40), 0.165 + 0.9 * g, 0.31, 11, 0.105 + 0.10 * g, 1.0, 7, 0.55), TEE);
        if g > 0.02 { // рот во рту во рту
            let (es, _, _, _, _) = slot(q, w); for i in 0..3 { let k = i as f32; let s = 0.78 - 0.21 * k; let hb = (yt - yb) * 0.5 * s; let yc = (yt + yb) * 0.5 + 0.04 * k; let ha = (0.215 + g) * s; let z = 0.34 - 0.34 * k + 0.25 * g; let xc = 0.03 * (k * 2.0 + 1.0).sin(); let e = el2(q.x - xc, q.y - yc, ha, hb); let pl = 0.02 * (q.y.atan2(q.x) * 17.0 + k).sin() * sat(e * 6.0);
                if e.abs() < 0.35 || q.z < z + 0.3 { let li = (e * e + (q.z - z).powi(2)).sqrt() - 0.050 + 0.012 * (noise(q * 14.0) - 0.5); let mem = smax((q.z - z + 0.05 + pl).abs() - 0.02, -(e - 0.01), 0.02); let mem = smax(mem, es + 0.01, 0.02); r.add(smax(smin(li, mem, 0.08), es + 0.005, 0.02) * 0.8, GUL); }
                let c = v(xc, yc, z - 0.045 - 0.13 * s); r.add(teeth_row(q, c + v(0., hb * 0.84, 0.), ha * 0.60, 0.16 * s, 8, 0.20 * s, -1.0, 11 + i, 0.4), TEE); r.add(teeth_row(q, c - v(0., hb * 0.84, 0.), ha * 0.60, 0.16 * s, 8, 0.20 * s, 1.0, 17 + i, 0.4), TEE); } }
        else { let tg = ell(q - v(w.sw * 0.6, 0., 0.), v(0.0, yb + 0.16, zs - 0.42), v(0.115, 0.075, 0.24)); r.add(tg, GUL); } }
    r
}
impl K {
    fn hq(&self, p: V3) -> V3 { self.h.hq(p) }
    fn k(&self) -> f32 { HU * self.h.b.head }
    fn head(&self, p: V3) -> D {
        let q = self.hq(p); let k = self.k(); let mut r = head_m(q, &self.w); r.d *= k; let n = self.h.s.neck.l(p); let nk = cone(n, v(0., -0.06, -0.005), v(0., self.h.b.neck + 0.05, -0.012), 0.062, 0.053);
        let nk = if self.w.dem { smax(nk, -smax(slot(q, &self.w).0 + 0.02, (q.z - 0.6).abs() - 0.75, 0.02) * k, 0.006) } else { nk }; r.adds(nk, FACE, 0.03);
        if r.d < 0.004 && r.m == FACE && self.w.hd { r.d += 0.00045 * pore(q, 44.0) + 0.0008 * (fbm(q * 18.0, 2) - 0.5) - if self.w.dem { 0.0006 * vein(self.h.s.head.l(p), 46.0) + 0.0016 * (ridge(v(q.x * 9.0, q.y * 2.6, q.z * 9.0), 2) - 0.4) * ss(0.1, -0.5, q.y) } else { 0.0 }; if self.w.dem { let fr = bell(q.y, 0.46, 0.24) * ss(0.35, 0.5, q.z); r.d += 0.0014 * fr * ((q.y + 0.06 * (q.x * 6.0).cos() + 0.03 * noise(q * 6.0)) * 48.0).sin(); } }
        r.add(hair_m(q, self.w.dem) * k, HAIR); r
    }
    /// ширина распаха дублёнки на высоте y (кость груди c / таза e)
    fn edge(&self, cy: f32) -> f32 { mix(0.105, 0.050, ss(-0.05, 0.14, cy)) + 0.03 * ss(-0.15, -0.60, cy) }
    fn fur(&self, q: V3, k: f32) -> f32 { (0.55 - fbm(v(q.x * 60.0, q.y * 34.0, q.z * 60.0), 2)) * 0.020 * k + (noise(q * 150.0) - 0.5) * 0.003 }
    fn wear(&self, p: V3) -> D {
        let s = &self.h.s; let b = &self.h.b; let mut r = D::new(); let bd = (p - s.pelvis.w(v(0., 0.16, 0.))).len() - 0.52; if bd > 0.45 { return D { d: bd, m: SUE }; } let c = s.chest.l(p); let e = s.pelvis.l(p); let sp = s.spine.l(p); let an = e.x.atan2(e.z);
        if bd < 0.2 { let tb = self.h.torso(p); let mut sw = tb - 0.013; if sw < 0.03 { sw += folds(v(c.x.abs(), c.y, c.z), v(5.0, 11.0, 5.0), 0.008) - 0.0010 * (an * 58.0).sin(); } sw = smax(sw, -0.12 - e.y, 0.01); r.add(sw, SWE);
            // высокий ворот
            let n = s.neck.l(p); let l = (n.x * n.x + (n.z + 0.004).powi(2)).sqrt(); let y = n.y + 0.18 * n.z.max(0.0); let mut tn = smax((l - 0.074 - 0.10 * (0.0 - y).max(0.0)).abs() - 0.008, (y - 0.014).abs() - 0.040, 0.010); tn = smin(tn, ((l - 0.074).powi(2) + (y - 0.044).powi(2)).sqrt() - 0.013, 0.008) - 0.0012 * (n.x.atan2(n.z) * 40.0).sin(); r.add(tn, SWE);
            // дублёнка
            let y1 = -0.33; let k = sat((0.10 - e.y) / (0.10 - y1)); let ex = e.x - self.swing * k * k; let wv = (an * 5.0 + 2.0 * noise(v(an * 1.5, 1.0, 1.0))).sin() * 0.010 * k; let sk = smax(el2(ex, e.z, 0.198 + 0.032 * k + wv, 0.168 + 0.030 * k + wv), e.y - 0.12, 0.05);
            let mut leg = 9.0f32; for i in 0..2 { leg = leg.min(cone(p, s.thigh[i].w(v(0., -0.05, 0.)), s.shin[i].o, 0.122, 0.115)); } let sk = smin(sk, smax(leg, y1 - 0.02 - e.y, 0.02), 0.07);
            let mut d = smin(tb - 0.040, sk, 0.06); d += 0.012 * (fbm(v(an * 1.6, sp.y * 5.0, 2.0), 2) - 0.5) + folds(v(c.x.abs() + 0.5 * c.y, c.y, c.z), v(3.0, 5.0, 3.0), 0.010) * ss(0.10, -0.05, c.y); let x = mix(ex, c.x, ss(0.0, 0.25, e.y)); let w = self.edge(c.y) + self.flap * k; let ax = x.abs();
            if d.abs() < 0.03 { let q = an.abs(); d += 0.0035 * ss(0.012, 0.004, (q - 1.05).abs()) + if c.y > 0.0 { 0.0035 * ss(0.006, 0.001, (c.y - 0.055 - 0.02 * (c.x * 14.0).cos()).abs()) } else { 0.0 }; let pk = bx(v(ax - 0.150, e.y + 0.10, 0.0).rotz(0.22), vs(0.0), v(0.011, 0.070, 1.0), 0.004); if e.z > 0.0 { d -= 0.005 * ss(0.002, -0.002, pk); } }
            let sh = smax((d + 0.006).abs() - 0.010, y1 - e.y, 0.008); let sh = smax(sh, smin(w - ax, c.z.max(e.z) - 0.02, 0.02), 0.008); let sh = smax(sh, -(n.x * n.x + n.z * n.z).sqrt() + 0.075, 0.01); r.add(sh * 0.85, SUE);
            // меховая оторочка: борта, подол
            let ed = if c.z.max(e.z) > 0.0 { ((ax - w).powi(2) + (d - 0.002).powi(2)).sqrt() - 0.021 } else { 9.0 }; let ed = smax(ed, (y1 - e.y).max(c.y - 0.12), 0.01); let hm = smax(((e.y - y1 - 0.004).powi(2) + (d * 0.9).powi(2)).sqrt() - 0.024, smin(w - ax, e.z, 0.02), 0.01);
            // воротник-шалька
            let cl = n - v(0., 0.018 - 0.42 * n.z, -0.004); let co = ((el2(cl.x, cl.z, 0.122, 0.116)).powi(2) + (cl.y * 0.62).powi(2)).sqrt() - 0.040; let la = bez(c.mx(), v(0.098, 0.238, 0.020), v(0.150, 0.150, 0.150), v(0.100, -0.030, 0.172), 0.046, 0.026); let co = smin(smax(co, 0.045 - c.x.abs() - 0.6 * (0.06 - c.z).max(0.0), 0.02), la, 0.04);
            let f = ed.min(hm).min(co); if f < 0.03 { r.add((f + self.fur(s.chest.l(p), 1.0) * ss(0.016, 0.002, f)) * 0.8, FUR); } else { r.add(f * 0.9, FUR); }
            for y in [-0.03f32, -0.14, -0.25] { let w = self.edge(y) + self.flap * sat((0.10 - (y + 0.33)) / 0.43); let q = s.chest.w(v(-w - 0.030, y, 0.0)); let _ = q; let g = cap(v(x + w + 0.032, c.y - y, d - 0.008), v(-0.020, 0.0, 0.0), v(0.020, 0.0, 0.0), 0.0065); r.add(g, TOG); }
        } else { r.add(bd, SUE); }
        for i in 0..2 { let bb = cap(p, s.uarm[i].o, s.farm[i].o, 0.10).min(cap(p, s.farm[i].o, s.hand[i].o, 0.10)); if bb > r.d.min(0.16) { r.add(bb.max(0.16), SUE); continue; } let a = s.uarm[i].l(p); let f = s.farm[i].l(p);
            let mut t = cone3(a, vs(0.0), v(0., -b.uarm, 0.), 0.082, 0.076, 0.068); t = smin(t, cone(f, vs(0.0), v(0., -b.farm * 0.90, 0.), 0.068, 0.056), 0.03); if t < 0.04 { let ff = v(f.x, f.y + 0.5 * f.x - 0.3 * f.z, f.z); t += folds(ff, v(6.0, 12.0, 6.0), 0.008 + 0.012 * bell(a.y, -b.uarm, 0.11)); } t = smax(t, -(f.y + b.farm * 0.90), 0.008); r.adds(t, SUE, 0.03);
            let cu = ((f.x * f.x + f.z * f.z).sqrt() - 0.050).powi(2) + ((f.y + b.farm * 0.90) * 0.75).powi(2); let cu = cu.sqrt() - 0.022; if cu < 0.03 { r.add((cu + self.fur(f, 1.0) * ss(0.016, 0.002, cu)) * 0.8, FUR); } }
        r
    }
    fn legs(&self, p: V3) -> D {
        let mut r = D::new(); if p.y > 1.0 { return D { d: p.y - 0.92, m: TRO }; } let s = &self.h.s; let b = &self.h.b; let e = s.pelvis.l(p); let mut d = ell(e, v(0., -0.02, -0.006), v(b.pelv + 0.006, 0.13, 0.118)) - 0.010;
        for i in 0..2 { let a = s.thigh[i].l(p); let k = s.shin[i].l(p); let mut t = cone3(a, vs(0.0), v(0., -b.thigh, 0.), 0.098, 0.092, 0.073); t = smin(t, cone3(k, vs(0.0), v(0., -b.shin, 0.), 0.073, 0.072, 0.070), 0.03); if t < 0.05 { let kk = v(k.x, k.y + 0.4 * k.x, k.z); t += folds(kk, v(14.0, 5.0, 14.0), 0.010) + folds(kk, v(7.0, 14.0, 7.0), 0.003 + 0.008 * bell(k.y, 0.0, 0.10) + 0.012 * bell(k.y, -b.shin * 0.86, 0.10)) - 0.004 * ss(0.007, 0.0, k.x.abs()) * ss(0.0, 0.03, k.z); } t = smax(t, -(k.y + b.shin * 0.93), 0.008); d = smin(d, t, if i == 0 { 0.05 } else { 0.03 });
            let (u, so) = shoe(s.foot[i].l(p), k, b.shin, 1.0, 0.006, 0.12, 0.007); r.add(u, BOO); r.add(so - 0.004, SOL); }
        r.add(d, TRO); r
    }
    fn full(&self, p: V3) -> D {
        let s = &self.h.s; let mut r = D::new(); let dr = self.w.drop; let c0 = s.head.w(v(0., -0.05, 0.02)); let c1 = s.head.w(v(0., -0.05 - 0.21 * dr - 0.05 * self.w.gape, 0.03 + 0.06 * dr)); let hb = cap(p, c0, c1 + v(0., -1e-3, 0.), 0.16 + 0.10 * self.w.gape); if hb < 0.16 { r = self.head(p); } else { r.add(hb, FACE); }
        let mut we = self.wear(p); if self.w.dem && we.d < 0.05 { let q = self.hq(p); let (e, _, _, _, zs) = slot(q, &self.w); let cv = smax(e + 0.012, (q.z - zs - 0.1).abs() - 0.86, 0.03) * self.k(); if -cv > we.d { we.d = -cv; } } r.join(we); r.join(self.legs(p)); for i in 0..2 { let (h, n) = hand2(s.hand[i].l(p), SG[i], &self.fh[i]); r.add(h, HND); r.add(n, NAIL); } self.st.map(p, &mut r); if self.glass < 9.0 { r.d = smax(r.d, p.z - self.glass, 0.008); } r
    }
    fn face(&self, p: V3) -> Surf {
        let q = self.hq(p); let a = q.mx(); let w = &self.w; let mut sp = if w.dem { 0.24 } else { 0.16 }; let base = self.h.f.skin; let mut c = base * (0.84 + 0.24 * fbm(q * 5.0, 3) + 0.08 * noise(q * 26.0));
        if !w.dem { let warm = bell(a.x, 0.32, 0.26) * bell(q.y, -0.15, 0.24) * 0.85 + bell(q.x, 0.0, 0.14) * bell(q.y, -0.23, 0.14) * 0.9 + ss(0.60, 0.70, a.x) * 0.6; c = c.lerp(c * v(1.14, 0.72, 0.62), sat(warm)); let st = sat(ss(-0.32, -0.50, q.y) * ss(-0.05, 0.12, q.z)) * (0.5 + 0.5 * noise(q * 60.0)); c = c.lerp(c * v(0.55, 0.53, 0.54), st * 0.45); let my = -0.468 - 0.035 + 0.088 * (a.x / 0.18).powi(2); let lp = ss(0.045, 0.020, (q.y - my).abs()) * ss(0.20, 0.15, a.x) * ss(0.5, 0.58, q.z); c = c.lerp(rgb(0x8f5347), lp * 0.8); }
        else { let (e, _, _, t, zs) = slot(q, w); c = c.lerp(rgb(0x8f8a78), 0.72) * (0.86 + 0.2 * fbm(q * 9.0, 2)); c = c.lerp(rgb(0x6a5a66), ss(0.50, 0.75, fbm(q * 4.0 + vs(8.0), 3)) * 0.6); c = c.lerp(rgb(0x3a3a48), vein(self.h.s.head.l(p), 46.0) * 0.5);
            let so = v((a.x - 0.265) / 0.30, (q.y - 0.02) / 0.26, 0.0).len(); c = c.lerp(rgb(0x1c1016), ss(1.08, 0.50, so) * ss(0.2, 0.4, q.z) * 0.94); let hol = v((a.x - 0.46) / 0.22, (q.y + 0.42) / 0.34, 0.0).len(); c = c.lerp(rgb(0x3f333a), ss(1.0, 0.2, hol) * 0.6);
            let stv = noise(v(q.x * 34.0, q.y * 2.2, q.z * 34.0)); let str = bell(t, 0.5, 0.55) * ss(0.16, 0.02, e) * ss(-0.9, -0.55, q.y - 0.15); c = c.lerp(rgb(0x5e3036), str * ss(0.50, 0.75, stv) * 0.75); c = c.lerp(rgb(0x060304), slits(q, w, t) * 0.95);
            let lst = noise(v(q.y * 30.0 * ss(0.05, 0.15, q.x.abs()), q.x * 30.0 * ss(0.15, 0.05, q.x.abs()), 4.0)); let lip = ss(0.105 - 0.075 * lst, 0.0, e) * ss(-0.20, -0.06, q.z - zs); c = c.lerp(rgb(0x35121a) * (0.6 + 0.8 * lst), lip * 0.95); let inn = ss(0.0, -0.03, e) * ss(-0.02, -0.10, q.z - zs); let dp = ss(-0.10, -0.55, q.z - zs); c = c.lerp(rgb(0x2a0a0c).lerp(vs(0.002), dp), inn); if w.gape < 0.02 { c = c.lerp(vs(0.0025), inn); } sp *= 1.0 - inn * ss(-0.05, -0.30, q.z - zs); }
        // брови
        let by = if w.dem { 0.255 - 0.10 * ss(0.10, 0.48, a.x) } else { 0.262 + 0.035 * bell(a.x, 0.27, 0.20) - 0.10 * ss(0.34, 0.54, a.x) }; let bw = 0.052 * (1.0 - 0.45 * ss(0.30, 0.50, a.x)); let b = ss(bw, bw * 0.35, (q.y - by).abs()) * ss(0.07, 0.13, a.x) * ss(0.52, 0.42, a.x) * ss(0.2, 0.35, q.z) * (0.5 + 0.5 * noise(v(q.x * 44.0 + q.y * 30.0, q.y * 14.0, 0.0))); c = c.lerp(rgb(0x2c2018), sat(b * 1.3) * if w.dem { 0.55 } else { 1.0 });
        if !w.dem { let up = bell(q.y, 0.080, 0.035) * bell(a.x, 0.265, 0.17) * ss(0.45, 0.55, q.z); c = c * (1.0 - 0.5 * sat(up * 1.3)); let te = bell(a.x, 0.26, 0.2) * bell(q.y, -0.07, 0.12) * ss(0.3, 0.45, q.z); c = c.lerp(c * v(0.70, 0.60, 0.60), te * 0.6); }
        if w.hd { c = c * (1.0 - 0.18 * pore(q, 44.0)) * (0.92 + 0.16 * noise(q * 42.0)); } if self.glass < 9.0 { let k = ss(self.glass - 0.003, self.glass, p.z); c = c.lerp(rgb(0xb8b0a0), k * 0.5); }
        Surf::new(c).spec(sp, 18.0).sss(0.5)
    }
}
impl Figure for K {
    fn map(&self, p: V3) -> D { self.full(p) }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf { let mut r = self.surf0(p, n, m); if self.dark { let q = self.hq(p); let k = ss(1.15, 0.72, v(q.x, (q.y + 0.55) * 0.55, 0.0).len()); r.alb = r.alb * mix(0.04, 1.0, k); r.spec *= k; } r }
}
impl K {
    fn surf0(&self, p: V3, _n: V3, m: u32) -> Surf {
        let s = &self.h.s; let e = s.pelvis.l(p); let c = s.chest.l(p); let weave = 0.90 + 0.20 * noise(p * 250.0);
        match m {
            FACE => self.face(p), HAIR => { let q = self.hq(p); let ang = q.x.atan2(-q.z + 0.30); let top = ss(0.35, 0.75, q.y); let flow = q.x * 0.9 + q.z * 0.35; let t = noise(v(flow * 6.0, q.z * 40.0 - q.x * 14.0, q.y * 5.0)) * top + noise(v(ang * 44.0, q.y * 4.0, 8.0)) * (1.0 - top); let c = rgb(0x3f3125).lerp(rgb(0x746b60), ss(0.45, 0.62, q.x.abs()) * ss(0.35, 0.05, q.y) * 0.6); Surf::new(c * (0.45 + 1.0 * t)).spec(0.20 * (0.4 + t), 16.0) } MUS => { let q = self.hq(p); Surf::new(rgb(0x34261a) * (0.45 + 1.0 * noise(v(q.x * 60.0, q.y * 9.0, 2.0)))).spec(0.12, 14.0) }
            EYES => { let q = self.hq(p); let sd = if q.x < 0.0 { -1.0 } else { 1.0 }; let nn = (q - v(sd * 0.265, 0.035, 0.485)).norm(); if !self.w.dem { let k = nn.dot(v(0., 0., 1.)); let c = if k > 0.977 { vs(0.006) } else if k > 0.89 { rgb(0x5a3b20) * (0.5 + 0.9 * ss(0.975, 0.90, k)) } else { rgb(0xc9bfb0) * (0.65 + 0.3 * ss(0.4, 0.8, k)) }; return Surf::new(c).spec(0.9, 60.0); }
                let g = v(0.10 * -sd, mix(1.25, 0.02, self.w.eye), 1.0).norm(); let k = nn.dot(g); let mut c = rgb(0xcfc8b4) * (0.80 + 0.2 * noise(nn * 9.0)); let rim = 1.0 - ss(0.80, 0.93, nn.z); c = c.lerp(rgb(0x7c1512), sat(ss(0.52, 0.88, ridge(v(nn.x * 7.0 + sd, nn.y * 7.0, 1.0), 3)) * (0.35 + rim) + 0.45 * rim)); if k > 0.975 { c = c.lerp(rgb(0x55503f), 0.65); } if k > 0.9925 { c = vs(0.002); } Surf::new(c).spec(0.9, 60.0) }
            TEE => { let q = self.hq(p); let dp = if self.w.dem { ss(-0.6, 0.35, q.z) } else { 1.0 }; Surf::new(rgb(0xb0a273).lerp(rgb(0x4a3820), ss(0.45, 0.75, noise(q * 13.0)) * 0.7) * mix(0.10, 1.0, dp)).spec(0.5, 32.0) }
            GUL => { let q = self.hq(p); let dp = ss(-0.30, 0.50, q.z).powf(1.6); Surf::new(rgb(0x451a1a).lerp(rgb(0x16070b), ss(0.3, 0.60, fbm(q * 9.0, 3))) * mix(0.10, 1.0, dp)).spec(0.55, 30.0) }
            SUE => { let e = cloth_loc(s, p, 0.092); let g = fbm(e * 5.0, 4); let sc = ss(0.60, 0.72, fbm(e * 14.0 + vs(5.0), 3)); let c = rgb(0x5a3f2a).lerp(rgb(0x3d291b), ss(0.35, 0.65, g)).lerp(rgb(0x7f6148), sc * 0.50) * (0.88 + 0.24 * noise(e * 160.0)); Surf::new(c * (0.85 + 0.15 * ss(0.5, 1.0, p.y))).spec(0.05, 8.0) }
            FUR => { let e = cloth_loc(s, p, 0.08); let g = fbm(v(e.x * 60.0, e.y * 34.0, e.z * 60.0), 2); let c = rgb(0x8f7a58).lerp(rgb(0xd0bd98), ss(0.35, 0.65, g)) * (0.72 + 0.5 * noise(e * 220.0)); let c = c.lerp(rgb(0x5a4a34), ss(0.55, 0.75, fbm(e * 8.0, 2)) * 0.5); Surf::new(c).spec(0.03, 6.0).sss(0.3) }
            SWE => { let an = c.x.atan2(c.z); let y = c.y; let kn = 0.80 + 0.28 * noise(v(an * 90.0, y * 150.0, 0.0)); let z = |y0: f32, h: f32, f: f32| { let t = ((an * f).rem_euclid(1.0) - 0.5).abs() * 2.0; (y - y0 - (t - 0.5) * h).abs() }; let mut c1 = rgb(0x2c4038); let cr = rgb(0xa99c7a); if z(-0.035, 0.050, 3.2) < 0.009 || z(-0.075, 0.050, 3.2) < 0.009 { c1 = cr; } if (y + 0.005).abs() < 0.006 || (y + 0.108).abs() < 0.006 { c1 = rgb(0x7a2f24); }
                let mut c1 = c1 * kn * (0.75 + 0.4 * fbm(e * 7.0, 2)); if self.w.dem { let sp = ss(0.10, 0.03, c.x.abs() + 0.04 * noise(v(c.x * 40.0, c.y * 8.0, 0.0))) * ss(-0.30, 0.0, y); c1 = c1.lerp(rgb(0x100a0a), sp * 0.7); } Surf::new(c1).spec(0.03, 6.0) }
            TRO => Surf::new(rgb(0x2b2d33) * weave * (0.65 + 0.6 * fbm(e * 6.0, 3)) * (0.78 + 0.22 * ss(0.1, 0.6, p.y))).spec(0.04, 8.0), BOO => Surf::new(rgb(0x1f1812) * (0.7 + 0.7 * fbm(p * 14.0, 2))).spec(0.34, 22.0), SOL => Surf::new(rgb(0x0f0e0d)), TOG => Surf::new(rgb(0x2e1c10) * (0.7 + 0.6 * noise(p * 300.0))).spec(0.5, 26.0),
            HND => { let q = (0..2).map(|i| s.hand[i].l(p)).fold(vs(9.0), |a, b| if b.len() < a.len() { b } else { a }); let mut c = self.h.f.skin * (0.80 + 0.28 * fbm(q * 40.0, 2)) * v(1.0, 0.88, 0.82); if self.w.dem { c = c.lerp(rgb(0x7d786a), 0.6); c = c.lerp(rgb(0x3a3038), ss(-0.11, -0.19, q.y) * 0.65); c = c.lerp(rgb(0x3c4250), vein(q, 40.0) * 0.5); } if self.glass < 9.0 { let k = ss(self.glass - 0.003, self.glass, p.z); c = c.lerp(rgb(0xc8bca8), k * 0.6); } Surf::new(c).spec(0.12, 14.0).sss(0.5) }
            NAIL => Surf::new(if self.w.dem { rgb(0x2a201c) } else { rgb(0xa08070) }).spec(0.4, 30.0), DRO => Surf::new(rgb(0x3a3a34)).spec(0.9, 50.0), _ => Surf::new(vs(0.3)),
        }
    }
}
fn body() -> Body { let mut b = Body::man(); b.belly = 0.035; b.waist = 0.150; b.head = 1.0; b.neck = 0.112; b }
fn blank(b: Body, s: Skel, w: Maw) -> K { let mut h = Human::new(b, s); h.f.skin = rgb(0xc8a083); h.f.wide = 1.02; let mut hd = Hd { fat: 1.08, curl: [0.34, 0.38, 0.42, 0.46], ..Default::default() }; if w.dem { hd.fat = 0.94; hd.len = 1.28; hd.kn = 1.7; hd.nail = 0.008; } K { h, w, dark: false, fh: [hd; 2], st: Strips::default(), glass: 99.0, swing: 0.0, flap: 0.0 } }
fn dress(mut u: K, f: f32) -> K {
    if !u.w.dem { return u; } let h = u.h.s.head; let k = u.k(); let (_, yt, yb, _, _) = slot(vs(0.0), &u.w); let zb = 0.46 + 0.50 * u.w.drop.min(1.2); let mut v_ = vec![]; let t = |a: f32| (f * TAU + a).sin(); let thin = if u.w.hd { 0.00055 } else { 0.0020 };
    // нити слюны между верхними и нижними зубами и с челюсти
    for i in 0..3 { let x = [-0.09f32, 0.035, 0.11][i] * (1.0 + 3.0 * u.w.gape); let a = v(x, yt - 0.10, 0.52); let b = v(x * 0.2 + 0.10 * (i as f32 - 0.6) + u.w.sw, yb + 0.12, zb - 0.10); let n = 8; let p: Vec<V3> = (0..=n).map(|j| { let s = j as f32 / n as f32; h.w((a.lerp(b, s) + v(0.05 * t(i as f32 * 2.0) * bell(s, 0.5, 0.5), 0.0, -0.10 * bell(s, 0.5, 0.5))) * k) }).collect(); v_.push(Strip::new(p, h.x, 0.0, &|_| 0.0, &|s| thin * (0.45 + 1.4 * (s - 0.5).powi(2) * 2.0), DRO)); }
    for i in 0..3 { let x = [-0.10f32, 0.02, 0.09][i]; let a = h.w(v(x + u.w.sw, yb - 0.20, zb - 0.02) * k); let l = 0.03 + 0.06 * (f + i as f32 * 0.31).rem_euclid(1.0); let p = hang(a, l, 6, vs(0.0), 0.02, i as f32); v_.push(Strip::new(p, h.x, 0.0, &|_| 0.0, &|s| thin * (0.8 + 1.0 * bell(s, 0.95, 0.12)), DRO)); }
    u.st = Strips::new(v_); u
}
fn pose(f: f32) -> (Body, Pose) { let b = body(); let g = Gait { step: 0.34, arms: 0.26, knee: 1.0, sway: 0.022, elbow: 0.30, lean: 0.02, hunch: 0.05, ab: 0.20, twist: 0.9, ..Default::default() }; let mut p = walk(f, &g); p.hr = 0.035 * (f * TAU).sin(); (b, p) }
fn mk_norm(f: f32) -> K { let (b, p) = pose(f); let mut u = blank(b, skel(&b, &p), Maw { drop: 0.0, gape: 0.0, sw: 0.0, eye: 0.0, dem: false, hd: false }); u.swing = 0.014 * (f * TAU - 0.9).sin(); u.flap = 0.012 * (f * TAU * 2.0).cos() + 0.006; u }
fn mk_walk(f: f32) -> K {
    let (b, mut p) = pose(f); let t = |a: f32| (f * TAU + a).sin(); p.hp = -0.20 + 0.05 * (f * TAU * 2.0 + 0.6).sin(); p.hr = -0.13 + 0.07 * t(-0.7); let w = Maw { drop: 0.97 + 0.05 * (f * TAU * 2.0 - 0.6).sin(), gape: 0.0, sw: 0.14 * t(-1.4), eye: 0.0, dem: true, hd: false };
    let mut u = blank(b, skel(&b, &p), w); u.swing = 0.014 * t(-0.9); u.flap = 0.012 * (f * TAU * 2.0).cos() + 0.006; dress(u, f)
}
fn mk_rage(f: f32) -> K {
    let b = body(); let g = Gait { step: 0.48, arms: 0.0, knee: 1.15, sway: 0.035, lean: 0.22, hunch: 0.10, twist: 1.3, ..Default::default() }; let mut p = walk(f, &g); let t = |a: f32| (f * TAU + a).sin(); let j = (f * 8.0).round() as i32; p.hp = -0.52 + 0.06 * (h3(j, 1, 1) - 0.5); p.hr = 0.10 * t(0.0) + 0.16 * (h3(j, 3, 9) - 0.5); p.roll = -0.10 * t(0.0);
    let w = Maw { drop: 0.92 + 0.10 * (f * TAU * 2.0).sin(), gape: 0.085 + 0.030 * (f * TAU * 2.0 + 0.5).sin(), sw: 0.10 * t(-1.2), eye: 0.0, dem: true, hd: false }; let mut u = blank(b, skel(&b, &p), w); u.swing = 0.03 * t(-0.9); u.flap = 0.035 + 0.015 * (f * TAU * 2.0).cos();
    for i in 0..2 { let q = v(SG[i] * (0.31 + 0.04 * t(i as f32 * 2.0)), 1.44 + 0.09 * t(1.0 + i as f32 * 2.9), 0.60 + 0.05 * t(0.4 + i as f32 * 3.0)); u.h.s.reach(i, q, v(SG[i] * 0.9, -0.7, -0.2), &b); let h = u.h.s.hand[i].o; u.h.s.hand[i] = aim(h, v(SG[i] * 0.22, 0.70, 0.45), v(-SG[i] * 0.10, -0.40, 0.9), SG[i]); let c = 0.34 + 0.12 * t(i as f32 * 1.7); u.fh[i].curl = [c, c * 0.8, c, c + 0.1]; u.fh[i].spread = 0.24; u.fh[i].ts = 1.0; }
    dress(u, f)
}
fn mk_glass(f: f32) -> K {
    let k = (f * 4.0).round() as i32 % 4; let j = |a: i32| h3(k, a, 12) - 0.5; let b = body(); let mut p = Pose { lean: 0.10, hunch: 0.05, ..Default::default() }; p.leg[0] = Leg { fl: -0.08, ab: 0.06, kn: 0.08, ..Default::default() }; p.leg[1] = Leg { fl: -0.26, ab: 0.08, kn: 0.12, ft: -0.15, tw: 0.2 }; p.hp = -0.26 + 0.12 * j(1); p.hr = 0.16 * j(2) - 0.08; p.hy = 0.2 * j(3);
    let w = Maw { drop: [0.55, 0.80, 0.62, 0.95][k as usize], gape: [0.02, 0.06, 0.03, 0.09][k as usize], sw: 0.12 * j(5), eye: 0.0, dem: true, hd: true }; let mut u = blank(b, skel(&b, &p), w);
    let mut zm = -9.0f32; let h = u.h.s.head.o; for a in -4..=4 { for c in -9..=1 { let mut z = h.z + 0.45; for _ in 0..50 { z -= u.head(v(h.x + 0.025 * a as f32, h.y + 0.025 * c as f32, z)).d; if z < h.z { break; } } zm = zm.max(z); } } let zg = zm - 0.012; u.glass = zg;
    for i in 0..2 { let q = v(SG[i] * (0.185 + 0.02 * j(4 + i as i32)) + h.x, if i == 0 { 1.62 } else { 1.33 } + 0.05 * j(6 + i as i32), zg - 0.0145); u.h.s.reach(i, q, v(SG[i] * 0.9, -0.9, -0.9), &b); let o = u.h.s.hand[i].o; u.h.s.hand[i] = aim(o, v(SG[i] * if i == 0 { 0.10 } else { 0.35 }, 1.0, 0.02), v(0., -0.02, 1.), SG[i]); let c = 0.06 + 0.08 * (j(9 + i as i32) + 0.5); u.fh[i].curl = [c, c * 0.5, c, c]; u.fh[i].spread = 0.20; u.fh[i].ts = 0.95; u.fh[i].tc = 0.05; }
    dress(u, f)
}
fn mk_scare(f: f32) -> K {
    let i = (f * 4.0).round() as usize % 4; let k = i as f32 / 3.0; let b = body(); let mut p = Pose { lean: 0.14, hunch: 0.08, ..Default::default() }; p.hp = -0.34 - 0.10 * k; p.hr = [0.16, -0.10, 0.07, -0.03][i];
    let w = Maw { drop: [0.20, 0.44, 0.56, 0.58][i], gape: [0.0, 0.055, 0.17, 0.30][i], sw: [0.06, -0.06, 0.05, 0.0][i], eye: [0.0, 0.0, 0.35, 1.0][i], dem: true, hd: true }; let mut u = blank(b, skel(&b, &p), w); u.dark = true; u.h.s.shift(v(0.0, 0.018 * k, 0.12 * k)); dress(u, k * 0.5)
}
fn main() {
    let face = || { let mut u = mk_walk(0.10); u.w.hd = true; u }; let hc = face().h.s.head.w(v(0.0, -0.75, 0.0) * HU); let sc = mk_scare(0.0).h.s.head.w(v(0.0, -0.42, 0.3) * HU);
    go("krikun", vec![
        Clip { name: "walk", n: 12, cam: Cam::walk(1.2, 2.05, false), make: Box::new(|f| Box::new(mk_walk(f))) }, Clip { name: "norm", n: 12, cam: Cam::walk(1.2, 2.05, false), make: Box::new(|f| Box::new(mk_norm(f))) }, Clip { name: "rage", n: 8, cam: Cam::walk(1.4, 2.15, false), make: Box::new(|f| Box::new(mk_rage(f))) },
        Clip { name: "glass", n: 4, cam: Cam::walk(1.2, 2.05, false), make: Box::new(|f| Box::new(mk_glass(f))) }, Clip { name: "scare", n: 4, cam: Cam::close(sc, 0.33, 0.68, 480, 480), make: Box::new(|f| Box::new(mk_scare(f))) },
        Clip { name: "face", n: 1, cam: Cam::close(hc, 0.46, 3.0, 96, 112), make: Box::new(move |_| Box::new(face())) }]);
}
