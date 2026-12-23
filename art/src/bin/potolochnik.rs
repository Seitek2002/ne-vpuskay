//! Потолочник: ползёт по потолку на четырёх многосуставных руках, голова свисает перевёрнутым лицом к зрителю.
use art::prelude::*;
#[path = "../shared/dem3.rs"] mod d3; use d3::*;
use std::f32::consts::{PI, TAU};
const CEIL: f32 = 2.45; const SK: u32 = 40; const EY: u32 = 41; const TE: u32 = 42; const GU: u32 = 43; const HR: u32 = 44; const CL: u32 = 45; const RG: u32 = 46;
struct Pot { ch: Bone, pe: Bone, nb: V3, hb: Bone, hu: f32, open: f32, seg: Vec<Seg>, hand: Vec<Hand>, hair: Vec<Chain>, rag: Vec<Strip>, spur: Vec<Chain>, gaze: V3, only_head: bool }
/// Пустота пасти
fn maw(q: V3, jo: f32) -> f32 { ell(v(q.x, q.y - 0.42 * q.x * q.x, q.z), v(0., -0.515 - jo * 0.31, 0.42), v(0.40 + 0.03 * jo, 0.066 + jo * 0.42, 0.42 + 0.22 * jo)) }
/// Лицо в единицах головы (подбородок -1, темя +1): безвекие глаза, проваленный нос, пасть до скул
fn face(q: V3, jo: f32) -> D {
    let b = q.len() - 1.5 - 0.35 * jo; if b > 0.6 { return D { d: b, m: SK }; } let m = q.mx(); let jy = -jo * 0.62; let mut r = D::new();
    let mut d = ell(q, v(0., 0.32, -0.14), v(0.60, 0.74, 0.78)); d = smin(d, ell(q, v(0., -0.15, 0.14), v(0.40, 0.55, 0.48)), 0.20);
    d = smin(d, cone(m, v(0.18, -0.13, 0.55), v(0.50, -0.02, 0.20), 0.085, 0.055), 0.09); // скулы
    d = smin(d, cone(m, v(0.05, 0.27, 0.60), v(0.43, 0.27, 0.38), 0.075, 0.06), 0.12); // надбровье
    d = smin(d, cone(m, v(0.40, -0.28 + jy * 0.18, -0.06), v(0.11, -0.88 + jy, 0.38), 0.075, 0.080), 0.10); d = smin(d, ell(q, v(0., -0.90 + jy, 0.47), v(0.16, 0.11, 0.13)), 0.12);
    d = smax(d, -ell(m, v(0.52, -0.42 + jy * 0.35, 0.40), v(0.17, 0.27 - jy * 0.3, 0.26)), 0.10); // впалые щёки
    d = smax(d, -ell(m, v(0.66, 0.30, 0.36), v(0.14, 0.26, 0.26)), 0.14); // виски
    d = smin(d, ell(q, v(0., -0.46 + jy * 0.4, 0.42), v(0.33, 0.28 - jy * 0.45, 0.25)), 0.12);
    let ex = 0.265; d = smax(d, -ell(m, v(ex, 0.065, 0.68), v(0.200, 0.165, 0.26)), 0.09);
    d = smin(d, cone(q, v(0., 0.16, 0.58), v(0., -0.09, 0.685), 0.040, 0.050), 0.07); d = smax(d, -cone(m, v(0.028, -0.10, 0.76), v(0.052, -0.215, 0.70), 0.012, 0.036), 0.025); // нос провалился
    // морщины: лучами от глаз и рта
    let e = v(m.x - ex, m.y - 0.065, 0.0); let el = (e.x * e.x + e.y * e.y).sqrt(); let ea = e.y.atan2(e.x); if d.abs() < 0.1 { d += 0.012 * (ea * 17.0 + 2.0 * noise(q * 6.0)).sin() * bell(el, 0.26, 0.12) * ss(0.2, 0.4, q.z);
        d += 0.012 * ((q.y + 0.05 * (m.x * 9.0).cos()) * 58.0).sin() * bell(q.y, 0.52, 0.24) * ss(0.35, 0.1, m.x) * ss(0.2, 0.4, q.z);
        let k = (m.x * 46.0 + q.y * 6.0).sin() * (bell(q.y, -0.33, 0.10) + bell(q.y, -0.76 + jy, 0.12)) * ss(0.40, 0.2, m.x) * ss(0.2, 0.35, q.z); d += 0.011 * k; d += 0.014 * (fbm(q * 11.0, 3) - 0.5) - 0.005 * veins(q, 4.2) * ss(0.1, 0.3, q.z); }
    // пасть
    let my = q.y - 0.42 * m.x * m.x; let c0 = -0.515 + jy * 0.5; let hole = maw(q, jo); let dd = d; d = smax(d, -hole, 0.025);
    // рваные уголки: дыры в щеках
    if d.abs() < 0.12 { let g = ell(v(m.x, my, q.z), v(0.40, c0, 0.36), v(0.13, 0.035 + 0.17 * jo, 0.20)); d = smax(d, -(g + 0.05 * (noise(q * 14.0) - 0.5)), 0.02); }
    r.add(d, SK); let _ = dd;
    if jo > 0.22 { for i in 0..4 { let u = h3(i, 2, 77); let x = 0.33 + 0.028 * i as f32; let z = 0.50 - 0.075 * i as f32; let t = 0.013 + 0.010 * u; let mp = v(x + 0.05 - 0.10 * jo * u, c0 + 0.08 * (u - 0.5), z + 0.02); let up = v(x - 0.03, c0 + 0.06 + 0.37 * jo, z); let dn = v(x - 0.06, c0 - 0.03 - 0.40 * jo, z - 0.03); let s = smin(cone3(m, up, mp, t * 2.2, t * 0.7, t * 0.55), cone3(m, mp, dn, t * 0.55, t * 0.7, t * 2.2), 0.02); r.adds(s, SK, 0.035); } }
    // нутро и дёсны
    let gum = |y: f32, s: f32| { let a = (q.x / 0.29).atan2((q.z - 0.16) / 0.33); let l = v(q.x / 0.29, 0.0, (q.z - 0.16) / 0.33).len(); let rr = ((l - 1.0) * 0.29).abs(); let yy = my - y + s * 0.022 * (a * 14.0).cos(); ((rr * rr + yy * yy).sqrt() - 0.042).max(-(q.z - 0.10)) };
    r.add(gum(-0.40, 1.0).max(-0.1 - 0.0), GU); r.add(gum(-0.66 + jy, -1.0), GU); r.add(ell(q, v(0., c0, 0.02 - 0.22 * jo), v(0.30, 0.30 + 0.4 * jo, 0.14)), GU);
    let tq = v(q.x, my, q.z); r.add(teeth(tq, v(0., 0., 0.16), 0.295, 0.345, -0.40, -0.60, 0.150, 1.5, 0.026, 3), TE); r.add(teeth(tq, v(0., 0., 0.14), 0.280, 0.335, -0.665 + jy, -0.47 + jy, 0.145, 1.5, 0.024, 8), TE);
    if jo > 0.3 { let k = ss(0.3, 0.7, jo); let ry = 0.02 + jo * 0.36; for i in 0..4 { let s = 1.0 - 0.17 * i as f32; let z = 0.40 - 0.17 * i as f32; let rg = { let u = tq - v(0., c0, z - 0.03); let l = (u.x * u.x / (0.33 * s * 0.33 * s) + u.y * u.y / (ry * s * ry * s)).sqrt(); let q1 = (l - 1.0) * 0.33 * s; (q1 * q1 + u.z * u.z).sqrt() - 0.040 }; r.add(rg * 0.6, GU); r.add(ring_teeth(tq, v(0., c0, z), 0.32 * s, ry * s, 23 - 3 * i, 0.150 * k, 0.045, 0.0175, 40 + i), TE); } }
    // глаза без век
    let c = v(ex, 0.065, 0.430); r.add(sph(m, c, 0.165), EY); let e = m - v(ex, 0.060, 0.66); let e = e.rotz(0.28); let hole = ell(e, vs(0.0), v(0.140, 0.092 + 0.05 * (noise(q * 7.0) - 0.5), 0.30)); let lid = smax(sph(m, c, 0.196), -hole, 0.018); r.adds(lid, SK, 0.06); r.d *= 0.88; r
}
fn face_surf(q: V3, jo: f32, m: u32, gaze: V3) -> Surf {
    let a = q.mx(); let ex = 0.265;
    if m == EY { let s = if q.x < 0.0 { -1.0 } else { 1.0 }; let n = (q - v(s * ex, 0.065, 0.430)).norm(); let g = (gaze + v(-s * 0.03, 0.0, 0.0)).norm(); let k = n.dot(g); let vn = veins(q + vs(s), 9.0) * ss(0.97, 0.80, k); let c = rgb(0xc4bda6) * (0.70 + 0.3 * noise(q * 20.0)); let c = c.lerp(rgb(0x4a1210), vn * 0.6 + 0.65 * ss(0.86, 0.62, k));
        let c = if k > 0.9925 { vs(0.004) } else { c.lerp(rgb(0x8d978f) * (0.75 + 0.35 * noise(v(q.x * 60.0, q.y * 60.0, 0.0))), 0.8 * ss(0.915, 0.945, k)) }; return Surf::new(c).spec(1.0, 70.0).emis(0.0); }
    if m == TE { let up = ss(-0.40, -0.55, q.y); return Surf::new(rgb(0xa39a80).lerp(rgb(0x35241a), 0.85 * ss(0.40, 0.72, fbm(q * 9.0, 3)) + 0.10 * (1.0 - up)) * (0.75 + 0.3 * noise(v(q.x * 60.0, q.y * 8.0, 0.0))) * mix(1.0, 0.05 + 0.95 * ss(0.12, 0.46, q.z), sat(jo * 2.0))).spec(0.7, 40.0); }
    if m == GU { let dp = ss(0.10, 0.42, q.z); return Surf::new(rgb(0x331215).lerp(rgb(0x0e0405), 1.0 - dp) * (0.6 + 0.7 * fbm(q * 12.0, 3))).spec(0.8, 30.0); }
    let mut c = skin(q * 0.118, rgb(0x99988c), rgb(0x3a3833), rgb(0x454d5c), 0.9);
    let e = v(a.x - ex, a.y - 0.065, 0.0).len(); c = c.lerp(rgb(0x120c10), 0.95 * ss(0.36, 0.17, e + 0.10 * (noise(q * 7.0) - 0.5)) * ss(0.1, 0.35, q.z)); c = c.lerp(rgb(0x1a0809), 0.9 * ss(0.215, 0.150, e) * ss(0.3, 0.4, q.z));
    let jy = -jo * 0.62; let my = q.y - 0.42 * a.x * a.x - (-0.515 + jy * 0.5); let mo = v(a.x / 0.46, my / (0.12 + 0.42 * jo), 0.0).len(); c = c.lerp(rgb(0x130708), 0.94 * ss(1.45, 0.95, mo + 0.25 * (noise(q * 9.0) - 0.5)) * ss(0.1, 0.3, q.z));
    // чёрные потёки текут к темени (вниз)
    let st = noise(v(q.x * 17.0, 1.0, 4.0)); let run = ss(0.60, 0.80, st) * ss(-0.05, 0.10, q.y) * ss(0.75, 0.2, q.y) * ss(0.12, 0.05, (a.x - ex).abs() - 0.03) * ss(0.2, 0.4, q.z); c = c.lerp(rgb(0x0d0a0a), 0.85 * run);
    let nh = ss(0.09, 0.03, v(a.x - 0.04, q.y + 0.17, 0.0).len()) * ss(0.5, 0.6, q.z); c = c.lerp(rgb(0x140909), 0.9 * nh); Surf::new(c).spec(0.42, 24.0).sss(0.45 * ss(0.0, 0.10, c.lum()))
}
impl Pot {
    fn hq(&self, p: V3) -> V3 { self.hb.l(p) / self.hu }
    fn torso(&self, p: V3) -> f32 {
        let c = self.ch.l(p); let e = self.pe.l(p); let w0 = self.ch.w(v(0., -0.14, -0.012)); let ax = c.x.abs();
        let mut d = ell(c, vs(0.0), v(0.148, 0.232, 0.104)); let an = ax.atan2(c.z); let mk = ss(0.17, 0.09, c.y) * ss(-0.235, -0.18, c.y) * ss(0.012, 0.045, ax);
        let rs = 0.5 + 0.5 * ((c.y + 0.060 * an + 0.02 * (an * 2.0).sin()) * TAU / 0.047).sin(); d -= 0.0095 * rs * rs * mk; d += 0.006 * bell(c.x, 0.0, 0.03) * ss(0.0, 0.05, c.z) * ss(-0.2, 0.1, c.y);
        d = smin(d, cap(c, v(-0.165, 0.130, -0.018), v(0.165, 0.130, -0.018), 0.036), 0.05); d = smin(d, cone(c.mx(), v(0.018, 0.165, 0.052), v(0.185, 0.160, 0.000), 0.013, 0.012), 0.016); // ключицы
        let be = cone3(p, w0, self.pe.w(v(0., 0.02, -0.01)), 0.088, 0.062, 0.088) + 0.004 * ((e.y * 95.0).sin()) * ss(0.02, 0.06, e.z) - 0.004 * bell(e.x.abs(), 0.045, 0.03); d = smin(d, be, 0.045);
        d = smin(d, ell(e, v(0., -0.02, -0.01), v(0.125, 0.10, 0.085)), 0.06); d = smin(d, cone(e.mx(), v(0.055, 0.02, 0.070), v(0.128, 0.055, 0.015), 0.017, 0.020), 0.03);
        // шея: жилы и трахея
        let sk = self.hb.w(v(0., -0.42, -0.34) * self.hu); let a = self.nb; let mut n = cone3(p, a - self.ch.y * 0.05, sk, 0.052, 0.034, 0.040);
        for s in SG { let j = self.hb.w(v(s * 0.36, -0.36, -0.16) * self.hu); n = smin(n, cone3(p, self.ch.w(v(s * 0.022, 0.175, 0.045)), j, 0.011, 0.010, 0.013), 0.014); n = smin(n, cone3(p, self.ch.w(v(s * 0.10, 0.165, -0.03)), sk + self.hb.x * (s * 0.02), 0.014, 0.009, 0.012), 0.02); }
        let tr = self.hb.w(v(0., -0.62, 0.05) * self.hu); let t0 = self.ch.w(v(0., 0.165, 0.05)); let u = (tr - t0).norm(); n = smin(n, cone(p, t0, tr, 0.015, 0.017) - 0.0018 * ((p - t0).dot(u) * 520.0).sin(), 0.016);
        d = smin(d, n, 0.035); if d < 0.03 { d -= 0.0030 * veins(c, 11.0); d += 0.004 * (fbm(c * 16.0, 2) - 0.5); } d * 0.86
    }
}
impl Figure for Pot {
    fn map(&self, p: V3) -> D {
        let mut r = face(self.hq(p), self.open); r.d *= self.hu;
        let b = (p - self.ch.w(v(0., -0.10, 0.))).len() - 0.52; if b > FAR { r.add(b, SK); } else if b < r.d { let mut t = self.torso(p); if self.open > 0.2 { t = t.max(-maw(self.hq(p), self.open) * self.hu * 0.8); } r.adds(t, SK, 0.012); }
        if !self.only_head { let mut l = 1e9f32; for s in &self.seg { let b = (p - s.b.o).dot(-s.b.y); let mid = s.b.o - s.b.y * (s.l * 0.5); let b2 = (p - mid).len() - s.l * 0.5 - 0.06; let _ = b; if b2 > r.d.min(l) + 0.04 { continue; } let d = if b2 > FAR { b2 } else { s.d(p) }; l = smin(l, d, 0.025); } r.adds(l, SK, 0.045); }
        for h in &self.hand { h.put(p, &mut r, 0.02); } for h in &self.spur { h.put(p, &mut r, 0.022); }
        // волосы
        let q = self.hq(p); let hb = q.len() - 1.35; if hb < 2.0 { let an = q.x.atan2(-q.z + 0.2); let st = noise(v(an * 9.0, q.y * 1.5, 3.0)) * 0.6 + 0.4 * noise(v(an * 24.0, q.y * 2.5, 8.0)); let sh = ell(q, v(0., 0.33, -0.17), v(0.645, 0.79, 0.80)); let cut = ell(q, v(0., -0.28, 0.85), v(0.56, 1.00, 0.75)); let d = smax(sh, -cut, 0.05) + (st - 0.5) * 0.11; let d = smax(d, -(q.y + 0.30), 0.08); r.add(d * self.hu * 0.8, HR); }
        for h in &self.hair { h.hair(p, &mut r); } for s in &self.rag { s.put(p, &mut r); }
        if !self.only_head { let e = self.pe.l(p); let l = (e.x * e.x / (0.139 * 0.139) + e.z * e.z / (0.100 * 0.100)).sqrt(); let w = ((l - 1.0) * 0.095).abs() - 0.006 - 0.006 * ridge(v(e.x * 9.0, e.y * 30.0, e.z * 9.0), 2); let nz = noise(e * 24.0); let bn = smax(w, (e.y + 0.012).abs() - 0.085 - 0.03 * nz, 0.01); r.add(bn * 0.7, RG); }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let q = self.hq(p); match m {
            EY | TE | GU => face_surf(q, self.open, m, self.gaze), CL => Surf::new(rgb(0x1b1714) * (0.7 + 0.6 * noise(p * 200.0))).spec(0.8, 40.0),
            HR => { let s = noise(v(q.x * 22.0, q.y * 0.8, q.z * 22.0)); Surf::new(rgb(0x100e0e) * (0.5 + 1.0 * s)).spec(0.55 * (0.4 + s), 26.0) }
            RG => { let e = self.pe.l(p); let c = rgb(0x6f6552).lerp(rgb(0x2b1a14), ss(0.42, 0.70, fbm(e * 12.0, 4))) * (0.55 + 0.5 * noise(p * 260.0)); Surf::new(c * (0.6 + 0.5 * fbm(e * 30.0, 2))).spec(0.10, 10.0) }
            _ => { let hd = (p - self.hb.o).len() / self.hu; if hd < 1.55 + 0.5 * self.open && (q.y > -0.8 - 0.7 * self.open) && (q.z > -0.2 || q.y > -0.2) && face(q, self.open).d * self.hu < 0.004 { return face_surf(q, self.open, SK, self.gaze); }
                let mut best = (0.022f32, 9usize, vs(0.0)); for (i, s) in self.seg.iter().enumerate() { let (d, q, _) = s.raw(p); if d < best.0 { best = (d, i, q); } }
                let mut hand = 0.0f32; for h in &self.hand { let b = (p - h.bc).len() - h.br; hand = hand.max(ss(0.03, -0.03, b)); }
                let (lq, sut) = if best.1 < 9 { let k = best.1 % 3; let h = sat(-best.2.y / self.seg[best.1].l); (best.2 + vs(best.1 as f32 * 1.7), match k { 0 => 0.0, 1 => 0.55 * ss(0.3, 1.0, h), _ => 0.55 + 0.35 * h }) } else { (self.ch.l(p), hand) }; let sut = sut.max(hand * 0.95);
                let mut c = skin(lq, rgb(0x918f84), rgb(0x37352f), rgb(0x434a5a), 1.0); c = c.lerp(rgb(0x4b3f47), 0.55 * ss(0.50, 0.68, fbm(lq * 6.0 + vs(12.0), 3))); let grime = ss(0.35, 0.75, fbm(lq * 5.0, 3) + 0.35 * (sut - 0.3)); c = c.lerp(rgb(0x1c1917), sat(sut * 0.92 * (0.75 + 0.5 * noise(lq * 60.0)) + 0.35 * grime)); let _ = n; Surf::new(c).spec(0.30, 20.0).sss(0.35 * (1.0 - sut)) }
        }
    }
}
/// режимы: 0 ход, 1 бросок, 2 у стекла, 3 скример, 4 портрет
fn pot(f: f32, mode: u8) -> Pot {
    let s1 = (f * TAU).sin(); let c1 = (f * TAU).cos(); let hu = 0.146;
    let (mut nb, mut yc, mut yp) = (v(0.075 * s1, 1.60 + 0.040 * (f * TAU * 2.0 + 0.5).cos(), -0.10), v(0.26 * c1, -0.86, 0.50), v(-0.22 * c1, -0.50, 0.86));
    let (mut hx, mut hy, mut hr, mut open) = (0.10 + 0.05 * (f * TAU * 2.0 + 1.0).sin(), 0.12 * s1, 0.16 * c1 + 0.42 * wb(f, 0.29, 0.07) - 0.34 * wb(f, 0.79, 0.07), 0.10 + 0.14 * wb(f, 0.29, 0.12)); let mut nl = v(0.0, -0.20, 0.115);
    if mode == 1 { nb = v(0.05 * s1, 1.56 + 0.03 * c1, 0.02); yc = v(0.12 * s1, -0.80, 0.58); yp = v(-0.08 * s1, -0.70, 0.70); hx = 0.05; hy = 0.10 * c1; hr = 0.30 * s1; open = 0.72 + 0.25 * (f * TAU * 2.0).sin(); nl = v(0.0, -0.17, 0.20); }
    if mode == 2 { let j = [0.0f32, 1.0, -0.6, 0.3][(f * 4.0 + 0.5) as usize % 4]; nb = v(0.012 * j, 1.83, -0.16); yc = v(0.05 * j, -0.80, 0.60); yp = v(0., -0.62, 0.78); hx = 0.05 + 0.05 * j; hy = 0.06 * j; hr = 0.14 + 0.16 * j; open = 0.18 + 0.30 * j.abs(); nl = v(0.0, -0.205, 0.135); }
    if mode == 3 { let t = f * 4.0 / 3.0; nb = v(0.0, 1.60, -0.02); nl = v(0.0, -0.19, 0.16 + 0.05 * t); open = 0.16 + 0.95 * ss(-0.1, 1.0, t); hx = 0.02 - 0.16 * t; hy = 0.10 - 0.16 * t; hr = 0.22 - 0.34 * t; }
    let ch = frame(nb - yc.norm() * 0.20, yc, v(0., 0.5, 0.86)); let bot = nb - ch.y * 0.42; let pe = frame(bot - yp.norm() * 0.22, yp, v(0., 0.86, 0.5));
    let hb = frame(nb + nl, v(0., -1., 0.0), v(0., 0., 1.)).child(vs(0.0), hx, hy, hr);
    let mut seg = vec![]; let mut hand = vec![]; let mut spur = vec![]; let fwd = v(0., 0.2, 1.0);
    for k in 0..4 { let i = k % 2; let sg = SG[i]; let front = k < 2; // мир: знак x напрямую
        let s = if front { ch.w(v(-sg * 0.185, 0.115, -0.015)) } else { pe.w(v(-sg * 0.105, -0.035, 0.0)) };
        let ph = match k { 0 => 0.0, 1 => 0.5, 2 => 0.56, _ => 0.06 }; let q = if mode == 2 || mode == 3 { 0.15 + 0.3 * (k % 2) as f32 } else { (f + ph).rem_euclid(1.0) }; let st = 0.62; let (zf, zb) = if front { (-0.10, -0.52) } else { (-0.50, -0.92) };
        let (t, l) = if q < st { (q / st, 0.0) } else { let t = (q - st) / (1.0 - st); (1.0 - ss(0.0, 1.0, t), (t * PI).sin()) };
        let mut w = v(sg * (if front { 0.70 } else { 0.50 } - 0.13 * l + 0.09 * (t - 0.5)), CEIL - 0.115 - l * if front { 0.36 } else { 0.24 }, mix(zf, zb, t)); let g = HandCfg { len: if front { 0.185 } else { 0.165 }, lift: 0.055 + 0.03 * l, m: SK, mc: CL, side: sg, ..Default::default() };
        let (l1, l2, l3) = if front { (0.44, 0.54, 0.42) } else { (0.40, 0.38, 0.32) };
        let mut e1d = if front { v(sg * 0.95, -0.42 + 0.30 * l - 0.22 * (t - 0.5), 0.30 + 0.35 * (w.z + 0.3)) } else { v(sg * 0.95, -0.55 + 0.30 * l + 0.25 * (t - 0.5), -0.10) }; let mut pole = v(sg, 0.25, 0.1).lerp(v(sg * 0.35, 1.0, 0.15), ss(0.0, 0.6, l)); let mut hd = Hand { c: vec![], bc: vs(0.0), br: 0.0 }; let mut freeh = false;
        if front && mode == 1 { // хватает воздух перед собой по очереди
            let a = (f * TAU + if i == 0 { 0.0 } else { PI }).sin(); w = v(sg * (0.42 - 0.08 * a), 1.60 + 0.20 * a, 0.58 + 0.22 * a); e1d = v(sg * 0.95, 0.22 + 0.25 * a, 0.10 - 0.25 * a); pole = v(sg * 1.0, -0.55 + 0.30 * a, -0.25); freeh = true;
            let cu = 0.55 - 0.30 * a; hd = Hand::free(w, v(-sg * 0.18, 0.62 + 0.2 * a, 0.50), v(-sg * 0.25, -0.45, 0.80), [cu, cu, cu * 0.9, cu, cu * 1.1], &HandCfg { len: 0.20, palm: 0.09, claw: 0.04, r: 0.012, spread: 1.15, m: SK, mc: CL, side: sg, ..Default::default() }); }
        if front && mode == 2 { let j = [0.0f32, 0.6, -0.4, 0.2][(f * 4.0 + 0.5) as usize % 4] * if i == 0 { 1.0 } else { -0.7 }; let lf = i == 0; w = v(sg * if lf { 0.27 } else { 0.225 }, 0.035 * j + if lf { 1.50 } else { 1.20 }, 0.095); e1d = if lf { v(sg * 0.80, 0.42, 0.05) } else { v(sg * 0.90, -0.42, 0.10) }; pole = if lf { v(sg, -0.75, 0.0) } else { v(sg, -0.55, 0.1) }; freeh = true;
            hd = Hand::plane(w, v(-sg * if i == 0 { 0.10 } else { 0.42 } + 0.1 * j, 0.95, 0.0), v(0., 0., -1.), v(0., 0., 0.16), &HandCfg { len: 0.19, palm: 0.085, claw: 0.028, lift: 0.028, spread: 1.05, m: SK, mc: CL, side: sg, ..Default::default() }); }
        if mode != 1 && mode != 2 && l > 0.30 { freeh = true; let c = 0.35 + 0.25 * l; hd = Hand::free(w, v(-sg * 0.25, 0.10 - 0.75 * l, 0.45), v(-sg * 0.6, -0.3, -0.5), [c, c, c * 0.9, c, c * 1.1], &HandCfg { len: 0.18, m: SK, mc: CL, side: sg, ..Default::default() }); }
        let e1 = s + e1d.norm() * l1; let (e2, wr) = ik(e1, w, l2, l3, pole);
        { let u = (e1 - s).norm(); let w = (e2 - e1).norm(); let o = (u - w).norm(); spur.push(Chain::new(vec![e1 - u * 0.03, e1 + o * 0.022, e1 + (o + u * 0.6).norm() * 0.066], vec![0.030, 0.024, 0.006], 0.01, 1.0, SK)); let z = (wr - e2).norm(); let o = (w - z).norm(); spur.push(Chain::new(vec![e2 - w * 0.02, e2 + o * 0.016, e2 + (o + w * 0.7).norm() * 0.050], vec![0.020, 0.017, 0.005], 0.01, 1.0, SK)); }
        let dn = v(0.0, -1.0, 0.0); seg.push(Seg::new(s, e1, fwd, [0.046, 0.034, 0.036], k as f32).bow(dn * -0.018)); seg.push(Seg::new(e1, e2, fwd, [0.037, 0.036, 0.021], k as f32 + 0.7).bow(v(sg * 0.022, 0.0, 0.0))); seg.push(Seg::new(e2, wr, fwd, [0.030, 0.019, 0.021], k as f32 + 1.9).bow(v(sg * 0.012, 0., 0.)));
        if !freeh { let dir = if front { v(sg * 0.70, 0.0, 0.62) } else { v(sg * 0.95, 0.0, -0.25) }; hd = Hand::plane(wr, dir, v(0., -1., 0.), v(0., CEIL - l * if front { 0.33 } else { 0.21 }, 0.), &g); } hand.push(hd); }
    // мокрые пряди: от темени вниз, конец отстаёт от движения
    let mut hair = vec![]; for i in 0..64 { let a = i as f32 * 2.39996; let rr = ((i as f32 + 0.5) / 64.0).sqrt(); let (x, z) = (rr * a.cos() * 0.60, rr * a.sin() * 0.74 - 0.17); if z > 0.42 { continue; } let u = 1.0 - (x / 0.645).powi(2) - ((z + 0.17) / 0.80).powi(2); if u <= 0.02 { continue; } let y = 0.33 + 0.77 * u.sqrt(); let r1 = h3(i, 3, 1); let r2 = h3(i, 5, 2); let r3 = h3(i, 7, 3);
        let b = hb.w(v(x, y, z) * hu); let l = (0.26 + 0.30 * r1) * if z > 0.15 { 0.75 } else { 1.0 }; let sw = |k: f32| { let am = 0.055 * k * k + 0.01 * k; v(am * ((f * TAU) - 1.1 * k + 0.5 * r2).sin() * if mode == 0 { 1.0 } else if mode == 1 { 1.6 } else { 0.15 } + (r2 - 0.5) * 0.07 * k, 0.0, (r3 - 0.5) * 0.05 * k + 0.02 * k * (f * TAU * 2.0 - k).cos()) };
        let out = (b - hb.o).norm(); let p1 = b + v(out.x * 0.010, -0.05 - l * 0.08, out.z * 0.008) + sw(0.2) * 0.5; let p2 = v(b.x, b.y - l * 0.40, b.z) + sw(0.5); let p3 = v(b.x * 0.92 + hb.o.x * 0.08, b.y - l * 0.75, b.z) + sw(0.8); let p4 = v(b.x * 0.86 + hb.o.x * 0.14, b.y - l, b.z) + sw(1.0);
        let t = 0.0085 + 0.0065 * r3; hair.push(Chain::new(vec![b - out * 0.01, p1, p2, p3, p4], vec![t * 1.3, t * 1.15, t, t * 0.62, 0.0016], 0.01, 1.0, HR)); }
    // лохмотья на поясе — висят вниз
    let mut rag = vec![]; for i in 0..9 { let a = (i as f32 - 4.0) * 0.42; let o = pe.w(v(0.130 * a.sin(), 0.055, 0.094 * a.cos())); let r1 = h3(i, 11, 1); let nrm = pe.wd(v(a.sin(), 0., a.cos())); let b = frame(o, v(0.05 * s1, 1.0, -0.10), v(nrm.x, 0.0, nrm.z.abs() + 0.3)); rag.push(Strip { b, l: 0.17 + 0.20 * r1, w: 0.055 + 0.03 * h3(i, 12, 1), th: 0.006, seed: i as f32 * 1.37, ph: f * TAU, amp: 0.022, m: RG }); }
    Pot { ch, pe, nb, hb, hu, open, seg, hand, hair, rag, spur, gaze: v(0., 0., 1.), only_head: false }
}
fn main() {
    let walk = Cam::walk(2.0, 2.6, false); let fc = v(0.02, 1.405, 0.0);
    run("potolochnik", vec![
        Clip { name: "walk", n: 12, cam: walk, make: Box::new(|f| Box::new(pot(f, 0))) }, Clip { name: "rage", n: 8, cam: walk, make: Box::new(|f| Box::new(pot(f, 1))) }, Clip { name: "glass", n: 4, cam: walk, make: Box::new(|f| Box::new(pot(f, 2))) },
        Clip { name: "scare", n: 4, cam: Cam::close(vs(0.0), 1.0, 1.55, 480, 480), make: Box::new(|f| { let t = f * 4.0 / 3.0; let g = pot(f, 3); let c = g.hb.w(v(0., -0.10 - 0.52 * t, 0.2) * g.hu); let k = 3.65 + 0.55 * t; Box::new(Shift { f: Box::new(Big { f: Box::new(g), c, k }), o: c }) }) },
        Clip { name: "face", n: 1, cam: Cam::close(fc, 0.42, 3.0, 96, 112), make: Box::new(|_| Box::new(pot(0.10, 0))) },
    ]);
}
