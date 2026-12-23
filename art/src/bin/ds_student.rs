//! Студентка: горчичная толстовка, рюкзак, джинсы, красные кеды, наушники на шее, растрёпанный пучок.
use art::prelude::*;
#[path = "../shared/hum2.rs"] mod hum2; use hum2::*;
const HOOD: u32 = 40; const SLV: u32 = 41; const RIB: u32 = 42; const RIBS: u32 = 43; const ROLL: u32 = 44; const CORD: u32 = 45; const PHONE: u32 = 46; const CUSH: u32 = 47; const PACK: u32 = 48; const STRAP: u32 = 49; const PPOC: u32 = 50; const BUCK: u32 = 51; const JEAN: u32 = 52; const JLEG: u32 = 53; const CUFF: u32 = 54; const CANV: u32 = 55; const RUBB: u32 = 56; const LACE: u32 = 57; const BOTL: u32 = 58; const CHRM: u32 = 59; const HAIR2: u32 = 60;
const TAU2: f32 = std::f32::consts::TAU;
struct S { b: Body, s: Skel, h: Human, f: F2, curl: [f32; 2] }
fn pole() -> V3 { v(0.10, 0.80, -0.60).norm() }
const C0: V3 = v(0., 0.25, -0.14);
impl S {
    fn hq(&self, p: V3) -> V3 { self.s.head.l(p) / (HU * self.b.head) }
    /// пряди распущенных волос (вдоль y)
    fn fall(q: V3) -> f32 { let w = 0.10 * (q.y * 5.0).sin(); 0.50 * noise(v((q.x + w) * 11.0, q.z * 11.0, q.y * 1.3)) + 0.32 * noise(v((q.x + w) * 26.0, q.z * 26.0, q.y * 2.0 + 3.0)) + 0.18 * noise(v(q.x * 60.0, q.z * 60.0, q.y * 3.0 + 7.0)) }
    fn hair(&self, q: V3) -> f32 {
        let bd = (q - v(0., 0.20, -0.1)).len() - 1.60; if bd > 0.25 { return bd; }
        let shell = ell(q, C0, v(0.680, 0.770, 0.830)); let po = pole(); let bc = C0 + po * 0.94; let bun0 = ell(q, bc, v(0.31, 0.25, 0.29));
        let mut d = shell; let near = shell.min(bun0) < 0.22; let mut st = 0.5;
        if near { let r = (q - C0).norm(); let pl = r.dot(po); let az = (r - po * pl).norm(); st = strands(az, pl * 2.0); d += (st - 0.5) * 0.14 - 0.035; }
        let cut = ell(q, v(0., -0.30, 0.90), v(0.575, 1.00, 0.72)); d = smax(d, -cut, 0.06);
        let low = -0.40 + 0.42 * ss(-0.35, 0.05, q.z) + 0.05 * ss(0.05, 0.2, q.z); d = smax(d, -(q.y - low), 0.10);
        // пучок: намотанные пряди
        let mut bun = bun0; if near { let bq = q - bc; let ba = bq.norm(); let w = ba.dot(po) * 5.5 + 2.2 * noise(ba * 2.0 + vs(3.0)); bun += 0.055 * (0.5 - 0.5 * (w * TAU2).cos()) + 0.05 * (noise(v(w * 9.0, ba.x * 2.0, ba.z * 2.0)) - 0.5) - 0.02; } d = smin(d, bun, 0.05);
        if q.z > -0.1 || true {
            // чёлка-шторка: плоские пряди, лежащие на голове
            let up = shell - 0.035; if q.z > 0.0 && up.abs() < 0.35 { let sh = |x: f32| x * x;
                let bg: [(V3, V3, V3, f32); 5] = [(v(-0.05, 0.97, 0.28), v(-0.32, 0.86, 0.58), v(-0.62, 0.10, 0.42), 0.13), (v(-0.04, 0.95, 0.34), v(-0.26, 0.82, 0.66), v(-0.56, 0.20, 0.52), 0.10),
                    (v(0.05, 0.97, 0.28), v(0.34, 0.86, 0.56), v(0.62, 0.14, 0.40), 0.13), (v(0.04, 0.95, 0.34), v(0.29, 0.82, 0.64), v(0.57, 0.26, 0.50), 0.10), (v(0.02, 0.94, 0.38), v(0.16, 0.84, 0.70), v(0.36, 0.46, 0.65), 0.045)];
                for (i, (a, b, c, r)) in bg.iter().enumerate() { let l = bez(v(q.x, q.y, q.z), *a, *b, *c, *r, 0.012); if l > d + 0.05 { continue; } let k = 0.012 * i as f32 - 0.02 + 0.02 * (st - 0.5) + 0.4 * sh(l + *r * 0.5).min(0.05); d = smin(d, smax(l + (st - 0.5) * 0.05, (up - k).abs() - 0.030, 0.03), 0.02); } }
            // распущенные волосы по бокам и сзади до плеч
            let m = q.mx(); let sg = if q.x < 0.0 { -1.0f32 } else { 1.0 }; let sd = ell(m, v(0.600 + 0.02 * sg, -0.20, -0.02), v(0.165, 0.88, 0.40)); let bk = ell(q, v(0.0, -0.18, -0.60), v(0.60, 0.84, 0.27)); let mut lo = smin(sd, bk, 0.18);
            if lo < 0.25 { let ss2 = Self::fall(q); let jag = noise(v(q.x * 9.0, q.z * 9.0, 4.0)); lo += (ss2 - 0.5) * 0.155 - 0.02 * (q.y * 6.0 + q.x * 5.0 + q.z * 3.0).sin(); lo = smax(lo, -(q.y + 0.74 + 0.10 * sg * ss(0.2, 0.5, m.x) + 0.30 * (jag - 0.5)), 0.10); d = smin(d, lo, 0.07); }
            // тонкие выбившиеся пряди
            let lk: [(V3, V3, V3, f32); 17] = [
                (v(-0.62, 0.22, 0.36), v(-0.70, -0.10, 0.44), v(-0.58, -0.50, 0.42), 0.036), (v(-0.63, 0.24, 0.32), v(-0.75, -0.12, 0.38), v(-0.66, -0.74, 0.34), 0.058), (v(-0.62, 0.22, 0.38), v(-0.67, -0.05, 0.46), v(-0.63, -0.36, 0.44), 0.018), (v(-0.66, 0.15, 0.26), v(-0.77, -0.25, 0.28), v(-0.70, -0.88, 0.22), 0.022),
                (v(0.62, 0.25, 0.36), v(0.71, -0.05, 0.42), v(0.62, -0.42, 0.40), 0.020), (v(0.64, 0.24, 0.32), v(0.76, -0.10, 0.36), v(0.68, -0.66, 0.32), 0.055), (v(0.66, 0.15, 0.24), v(0.78, -0.25, 0.26), v(0.69, -0.80, 0.20), 0.020),
                (v(-0.30, 0.93, -0.05), v(-0.44, 1.03, 0.0), v(-0.58, 1.00, 0.06), 0.013), (v(0.35, 0.91, -0.05), v(0.50, 0.98, 0.0), v(0.66, 0.90, 0.04), 0.013), (v(0.62, 0.50, -0.25), v(0.74, 0.50, -0.25), v(0.82, 0.34, -0.2), 0.013),
                (v(0.22, 1.10, -0.60), v(0.38, 1.22, -0.62), v(0.50, 1.14, -0.60), 0.015), (v(-0.05, 1.18, -0.70), v(-0.18, 1.34, -0.70), v(-0.33, 1.33, -0.64), 0.015), (v(-0.20, 1.05, -0.60), v(-0.36, 1.10, -0.60), v(-0.45, 0.98, -0.56), 0.015),
                (v(0.22, -0.10, -0.80), v(0.28, -0.40, -0.92), v(0.22, -0.72, -0.76), 0.028), (v(-0.25, -0.08, -0.80), v(-0.30, -0.40, -0.92), v(-0.32, -0.70, -0.76), 0.026), (v(0.05, -0.12, -0.86), v(0.02, -0.40, -0.98), v(0.06, -0.62, -0.84), 0.022), (v(-0.45, 0.0, -0.65), v(-0.55, -0.35, -0.74), v(-0.50, -0.66, -0.60), 0.022)];
            for (a, b, c, r) in lk.iter() { let bb = cap(q, *a, *c, 0.24); if bb > d { continue; } d = smin(d, bez(q, *a, *b, *c, *r, *r * 0.35), 0.03); }
        }
        d * 0.85
    }
    fn torso(&self, p: V3) -> f32 {
        let e = self.s.pelvis.l(p); let c = self.s.chest.l(p); let b = &self.b; let mut d = self.h.torso(p) - 0.020;
        // мешковатый низ, собранный на резинку
        let k = bell(e.y, 0.03, 0.17); let o = smax(oval(e, b.pelv + 0.014 + 0.018 * k, 0.108 + 0.018 * k), slab(e.y, -0.075, 0.18), 0.03); d = smin(d, o, 0.06); d = smax(d, -(e.y + 0.085), 0.02); let n = self.s.neck.l(p); d = smax(d, -cone(n, v(0., 0.012, 0.012), v(0., 0.16, 0.03), 0.066, 0.11), 0.016);
        if d < 0.05 { let sp = self.s.spine.l(p); d -= 0.012 * soft(v(sp.x * 9.0, sp.y * 13.0 + sp.x.abs() * 5.0, sp.z * 8.0)) + 0.008 * bend(v(e.x, e.y + 0.02, e.z), 0.10, 60.0) * ss(0.02, 0.10, c.z.abs() + 0.05); } d
    }
    fn body(&self, p: V3) -> D {
        let bd = (p - self.s.spine.o - self.s.chest.y * 0.12).len() - 0.52; if bd > 0.25 { return D { d: bd, m: HOOD }; }
        let mut r = D::new(); let b = &self.b; let s = &self.s; let c = s.chest.l(p); let e = s.pelvis.l(p); let sp = s.spine.l(p); let d = self.torso(p); let ax = c.x.abs();
        r.add(d, HOOD);
        // резинка внизу
        let rb = smax(oval(e, b.pelv + 0.013, 0.120), slab(e.y, -0.125, -0.066), 0.012) - 0.0025 * (0.5 + 0.5 * (e.x.atan2(e.z) * 60.0).sin()); r.adds(rb, RIB, 0.01);
        // подол толстовки ложится на бедро, когда нога идёт вперёд
        if e.y < 0.10 { for i in 0..2 { let a = s.thigh[i].l(p); let t = cone(a, vs(0.0), v(0., -b.thigh * 0.6, 0.), 0.080, 0.082); r.adds(smax(t - 0.016, slab(e.y, -0.080, 0.06), 0.02), HOOD, 0.03); r.adds(smax(t - 0.013 - 0.0025 * (0.5 + 0.5 * (e.x.atan2(e.z) * 60.0).sin()), slab(e.y, -0.125, -0.066), 0.012), RIB, 0.008); } }
        // карман-кенгуру
        if sp.z > 0.0 { let t = sat((sp.y + 0.075) / 0.155); let pm = (sp.x.abs() - mix(0.128, 0.078, ss(0.25, 1.0, t))).max((sp.y - 0.002).abs() - 0.078); r.add(smax(d - 0.008, pm, 0.006), HOOD); }
        // руки
        for i in 0..2 { if (p - s.farm[i].o).len() - 0.36 > r.d { continue; } let sl = sleeve(s, b, p, i, [0.053, 0.046, 0.046, 0.037], 0.86, 1.0); r.adds(sl, SLV + 100 * i as u32, 0.035);
            let f = s.farm[i].l(p); let cu = smax((f.x * f.x + f.z * f.z).sqrt() - 0.033 - 0.0018 * (f.x.atan2(f.z) * 22.0).sin(), slab(f.y, -b.farm * 0.98, -b.farm * 0.80), 0.008); r.add(cu, RIBS + 100 * i as u32); }
        // капюшон за спиной и валик вокруг шеи
        let n = c - v(0., 0.166, -0.004); let q = n.rotx(-0.34); let an = q.x.atan2(q.z); let bk = ss(0.6, 2.4, an.abs());
        let rr = (q.x * q.x * 0.92 + q.z * q.z).sqrt() - (0.090 + 0.010 * bk); let th = 0.019 + 0.026 * bk; let mut ro = v(rr, q.y + 0.004 - 0.018 * bk, 0.0).len() - th - 0.010 * soft(v(an * 2.5, q.y * 24.0 + an.abs() * 2.0, 1.0)); ro = smax(ro, -smax(q.x.abs() - 0.004 - 0.8 * (q.y + 0.004).max(0.0), -q.z, 0.004), 0.010);
        let bag = ell(c, v(0., 0.085, -0.120), v(0.120, 0.100, 0.060)) - 0.010 * soft(c * 13.0); ro = smin(ro, bag, 0.05); ro = smax(ro, -ell(c, v(0., 0.215, -0.085), v(0.062, 0.075, 0.045)), 0.02);
        r.adds(ro * 0.9, ROLL, 0.012);
        // шнурки
        for (x, l, w) in [(-0.034f32, 0.150f32, 0.010f32), (0.036, 0.125, -0.008)] { let zz = 0.112 + 0.012; let co = bez(c, v(x, 0.105, zz - 0.02), v(x * 1.1, 0.05, zz + 0.021), v(x + w, 0.105 - l, zz + 0.019), 0.0042, 0.0042); r.add(co, CORD); r.add(cap(c, v(x + w, 0.105 - l, zz + 0.019), v(x + w, 0.090 - l, zz + 0.020), 0.0058), BUCK); }
        // лямки
        if ax < 0.17 { let y = c.y; let xs = 0.106 + 0.020 * ss(0.02, -0.16, y); let sm = smax((ax - xs).abs() - 0.021, -(y + 0.155), 0.01); let st = smax(d - 0.011, sm, 0.007); if c.z > -0.10 { r.add(st, STRAP); }
            r.add(smax(d - 0.016, r2(ax - xs, y + 0.045, 0.024, 0.010, 0.003), 0.003), BUCK); }
        r
    }
    fn pack(&self, p: V3) -> D {
        let s = &self.s; let mut c = s.chest.l(p); c.z -= 0.012; let bd = (c - v(0., -0.05, -0.23)).len() - 0.34; if bd > 0.2 { return D { d: bd, m: PACK }; } let mut r = D::new();
        let sag = 0.012 * soft(v(c.x * 10.0, c.y * 9.0, c.z * 9.0)); let tw = 0.012 * ss(0.10, -0.2, c.y);
        let bo = bx(c, v(0., -0.035, -0.205), v(0.142 + tw, 0.205, 0.082), 0.055) - sag; r.add(bo, PACK);
        r.add(bx(c, v(0., -0.105, -0.290), v(0.108, 0.108, 0.034), 0.024) - sag * 0.7, PPOC);
        // молнии: валик по контуру
        let zp = v(r2(c.x, c.y + 0.035, 0.138 + tw, 0.200, 0.055), c.z + 0.235, 0.0).len() - 0.0055; r.add(zp, STRAP);
        r.add(v(r2(c.x, c.y + 0.080, 0.090, 0.0, 0.0), c.z + 0.322, 0.0).len() - 0.0045, STRAP);
        // петля, стяжка, боковой карман с бутылкой
        let lp = v((v(c.x, (c.y - 0.170) * 0.8, 0.0).len() - 0.036), c.z + 0.150, 0.0).len() - 0.007; r.add(lp, STRAP);
        r.add(bx(c, v(-0.150, -0.150, -0.20), v(0.030, 0.075, 0.052), 0.02), PPOC); r.add(cyl(c, v(-0.158, -0.07, -0.20), 0.032, 0.105) - 0.004, BOTL); r.add(cyl(c, v(-0.158, 0.05, -0.20), 0.018, 0.022) - 0.002, CORD);
        r.add(smax(bo - 0.004, r2(c.x, c.y - 0.055, 0.032, 0.012, 0.004), 0.003), CHRM);
        // брелок
        r.add(cap(c, v(0.075, -0.085, -0.332), v(0.080, -0.135, -0.330), 0.003), CORD); r.add(ell(c, v(0.081, -0.158, -0.330), v(0.017, 0.022, 0.012)), CHRM);
        r.d *= 0.9; r
    }
    fn phones(&self, p: V3) -> D {
        let mut c = self.s.chest.l(p); let bd = (c - v(0., 0.17, 0.0)).len() - 0.19; if bd > 0.1 { return D { d: bd, m: PHONE }; } let mut r = D::new(); let sd = if c.x < 0.0 { -1.0f32 } else { 1.0 }; c.x = c.x.abs();
        // дуга за шеей
        let q = (c - v(0., 0.212, 0.004)).rotx(-0.20); let an = q.x.atan2(-q.z); let band = v((q.x * q.x * 0.95 + q.z * q.z).sqrt() - 0.068, q.y, 0.0); let ba = r2(band.x, band.y, 0.005, 0.012, 0.004); r.add(smax(ba, an - 1.70, 0.01), PHONE);
        let cc = v(0.056, 0.140 + 0.005 * sd, 0.112); let ax = v(0.55, 0.28, 0.80).norm(); let l = c - cc; let h = l.dot(ax); let rad = (l - ax * h).len();
        r.add(smax(rad - 0.031 + 0.010 * ss(0.006, 0.024, h), slab(h, -0.004, 0.020), 0.008), PHONE); r.add(smax(rad - 0.030, slab(h, -0.026, -0.002), 0.010), CUSH); r.add(smax((rad - 0.018).abs() - 0.0018, slab(h, 0.0, 0.0215), 0.002), BUCK);
        r.add(bez(c, cc + v(0.004, 0.018, 0.006), v(0.078, 0.200, 0.100), v(0.068, 0.212, 0.0), 0.0085, 0.0080), PHONE); r
    }
    fn legs(&self, p: V3) -> D {
        let s = &self.s; let b = &self.b; let mut r = D::new(); let bd = p.y - s.pelvis.o.y - 0.20; if bd > 0.25 { return D { d: bd, m: JEAN }; }
        let e = s.pelvis.l(p); r.add(ell(e, v(0., -0.02, -0.006), v(b.pelv + 0.006, 0.13, 0.112)) - 0.006, JEAN);
        for i in 0..2 { let u = 100 * i as u32; let t = trouser(s, b, p, i, [0.078, 0.076, 0.058, 0.057, 0.050], 0.93, 0.9); r.adds(t, JLEG + u, 0.035); let k = s.shin[i].l(p);
            let cu = smax((k.x * k.x + k.z * k.z).sqrt() - 0.056 - 0.003 * noise(v(k.x * 40.0, 1.0, k.z * 40.0)), slab(k.y, -b.shin * 0.965, -b.shin * 0.965 + 0.048), 0.006); r.add(cu, CUFF + u);
            let q = s.foot[i].l(p); if (q - v(0., -0.03, 0.05)).len() - 0.18 > r.d { continue; }
            let mut d = ell(q, v(0., -0.045, 0.080), v(0.044, 0.038, 0.098)); d = smin(d, ell(q, v(0., -0.020, -0.022), v(0.038, 0.052, 0.050)), 0.05); d = smin(d, cone(q, v(0., 0.050, -0.012), v(0., -0.030, 0.035), 0.038, 0.036), 0.04); d = smax(d, -(q.y + 0.070), 0.006);
            let toe = ell(q, v(0., -0.050, 0.130), v(0.041, 0.028, 0.048)); r.add(d, CANV + u); r.add(toe, RUBB + u);
            let so = smax(oval(v(q.x, 0.0, q.z - 0.050), 0.049 - 0.006 * bell(q.z, 0.01, 0.06), 0.136), slab(q.y, -0.086, -0.058), 0.005); r.add(so, RUBB + u);
            for j in 0..4 { let z = 0.045 + 0.016 * j as f32; let y = -0.004 - 0.0075 * j as f32; r.add(cap(q, v(-0.017, y - 0.003, z + 0.003 * (j % 2) as f32), v(0.017, y - 0.003, z), 0.0035), LACE + u); }
        }
        r
    }
}
impl Figure for S {
    fn map(&self, p: V3) -> D {
        let q = self.hq(p); let k = HU * self.b.head; let mut r = face2(q, &self.f); r.d *= k; r.adds(neck2(&self.s, &self.b, p, 0.84, 0.0), SKIN, 0.03); r.add(self.hair(q) * k, HAIR2);
        r.join(self.body(p)); r.join(self.pack(p)); r.join(self.phones(p)); r.join(self.legs(p));
        for i in 0..2 { r.add(hand2(&self.s, i, p, self.curl[i], 1.0, 0.86), SKIN); } r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Surf {
        let i = (m / 100) as usize; let m = m % 100; let s = &self.s; let b = &self.b; let c = s.chest.l(p); let must = rgb(0xb07f2a);
        match m {
            SKIN | EYE | TEETH | MOUTH => skin_at(s, b, &self.f, p, m),
            HAIR2 => { let q = self.hq(p); let po = pole(); let r = (q - C0).norm(); let pl = r.dot(po); let az = (r - po * pl).norm(); let st = strands(az, pl * 2.0); let bq = q - C0 - po * 0.94; let st = if bq.len() < 0.42 { let ba = bq.norm(); let w = ba.dot(po) * 5.5 + 2.2 * noise(ba * 2.0 + vs(3.0)); 0.25 + 0.35 * (0.5 + 0.5 * (w * TAU2).cos()) + 0.3 * noise(v(w * 9.0, ba.x * 2.0, ba.z * 2.0)) } else { mix(st, Self::fall(q), ss(0.40, 0.10, q.y)) }; Surf::new(rgb(0x4a2d1c) * (0.18 + 1.65 * st)).spec(0.30 * (0.3 + st), 16.0) }
            HOOD => { let sp = s.spine.l(p); let f = soft(v(sp.x * 9.0, sp.y * 13.0 + sp.x.abs() * 5.0, sp.z * 8.0)); let col = fab(must, sp, 0.9) * (0.80 + 0.35 * f);
                Surf::new(col).spec(0.03, 7.0) }
            SLV => { let u = arm_uv(s, b, p, i); Surf::new(fab(must, u + vs(i as f32), 0.9)).spec(0.03, 7.0) }
            RIB | RIBS => { let u = if m == RIB { s.pelvis.l(p) } else { s.farm[i].l(p) }; let an = u.x.atan2(u.z) * if m == RIB { 60.0 } else { 22.0 }; Surf::new(fab(must * 0.72, u, 1.2) * (0.80 + 0.28 * an.sin())).spec(0.03, 7.0) }
            ROLL => { let l = (c.x * c.x + c.z * c.z).sqrt(); Surf::new(fab(must * 0.92, c, 0.8) * (0.80 + 0.30 * soft(c * 13.0)) * (0.45 + 0.55 * ss(0.070, 0.092, l))).spec(0.03, 7.0) }
            CORD => Surf::new(rgb(0xcfc6b2)), BUCK => Surf::new(rgb(0x3b3c3e)).spec(0.6, 26.0),
            PHONE => Surf::new(rgb(0x2c2d31) * (0.85 + 0.2 * noise(c * 60.0))).spec(0.55, 26.0), CUSH => Surf::new(rgb(0x201f22)).spec(0.12, 12.0),
            PACK => { let mut col = fab(rgb(0x2f4a4c), c, 0.8); if (c.y + 0.02).abs() < 0.0025 { col = col * 0.5; } Surf::new(col).spec(0.08, 10.0) }
            PPOC => Surf::new(fab(rgb(0x3b5b5a), c, 0.8)).spec(0.08, 10.0), STRAP => { let e = (c.x.abs() * 300.0).sin(); Surf::new(fab(rgb(0x24302f), c, 0.4) * (0.9 + 0.12 * e)).spec(0.08, 10.0) }
            CHRM => Surf::new(rgb(0xa33226)).spec(0.35, 20.0), BOTL => Surf::new(rgb(0x5a86a0)).spec(0.8, 40.0),
            JEAN | JLEG => { let u = if m == JEAN { s.pelvis.l(p) } else { leg_uv(s, b, p, i) }; let fr = ss(0.0, 0.07, u.z); let kn = if m == JLEG { bell(u.y, -0.20, 0.22).max(0.9 * bell(u.y, -b.thigh - 0.02, 0.10)) } else { 0.0 };
                let mut col = rgb(0x35465e).lerp(rgb(0x7388a0), 0.62 * fr * kn); let tw = 0.92 + 0.16 * ((u.y * 420.0 + u.x * 300.0).sin() * 0.5 + 0.5); col = fab(col, u + vs(i as f32 * 3.0), 0.8) * tw;
                if m == JLEG { let k = u.x * SG[i]; if k > 0.0 { col = col.lerp(rgb(0x1d2738), line(u.z, 0.004) * 0.8); } }
                Surf::new(col).spec(0.03, 7.0) }
            CUFF => Surf::new(fab(rgb(0x8796a6), s.shin[i].l(p), 0.9)),
            CANV => Surf::new(fab(rgb(0x7a2421), s.foot[i].l(p), 0.8)).spec(0.05, 8.0), LACE => Surf::new(rgb(0xc9c3b4)),
            RUBB => { let q = s.foot[i].l(p); let mut col = fab(rgb(0xc4bdac), q, 1.3); if (q.y + 0.064).abs() < 0.0028 && q.z < 0.15 { col = rgb(0x8e2a26); } if q.y < -0.081 { col = col * 0.45; } Surf::new(col).spec(0.15, 14.0) }
            _ => Surf::new(vs(0.3)),
        }
    }
}
fn mk(f: f32, mode: Mode) -> Box<dyn Figure> {
    let g = Gait { step: 0.34, arms: 0.30, knee: 1.05, sway: 0.016, elbow: 0.35, lean: 0.07, hunch: 0.10, ab: 0.15, bob: 1.0, limp: 0.0, twist: 1.15 };
    let b = Body { bust: 0.026, sh: 0.142, chest: 0.128, ..Body::woman() }; let mut curl = [0.45, 0.95];
    let mut fc = F2 { wide: 0.95, jaw: 0.76, len: 0.86, chinw: 0.62, chinz: -0.035, bone: 0.95, chub: 0.78, hollow: 0.0, nose: 0.55, nosew: 0.76, nosel: 0.92, lips: 1.06, lipw: 0.92, lipc: 0.05, eye: 1.22, open: 1.18, tilt: 0.05, mouth: 0.10, fear: 0.75, browk: 0.62, fem: 1.0, tired: 0.65, blush: 0.75, redn: 0.35, freck: 0.5, brow: 0.75, neckr: 0.84,
        skin: rgb(0xd6b199), lip: rgb(0xa8655c), iris: rgb(0x4f6a45), browc: rgb(0x4a2a1a), ..Default::default() };
    let hold = |s: &mut Skel| { let t = s.chest.w(v(0.160, -0.118, 0.142)); s.reach(1, t, v(0.55, -1.0, -0.40), &b); let o = s.hand[1].o; let y = -(s.chest.wd(v(-0.62, 0.78, 0.0)).norm()); let x = s.chest.z; let z = x.cross(y); s.hand[1] = Bone { o, x, y, z }; };
    let s = match mode {
        Mode::Bang(k) => { curl = [0.12, 0.12]; fc.mouth = 0.85; fc.fear = 1.2; fc.open = 1.32; fc.lipc = -0.5; bang_pose(&b, k, 0.10, 0.10, [v(-0.17, 1.44, 0.0), v(0.18, 1.50, 0.0)], v(0.05, 0.085, -0.19), false, 0.40) }
        Mode::Face => { let mut p = Pose::default(); p.lean = 0.03; p.hunch = 0.08; p.hp = -0.05; p.hr = 0.05; p.arm = [Arm { fl: 0.05, ab: 0.14, tw: 0.0, el: 0.25, wr: 0.1 }; 2]; let mut s = skel(&b, &p); hold(&mut s); s }
        _ => { let mut p = walk(f, &g); p.hp += 0.03 * (tau(f) * 2.0 + 0.6).cos(); p.hy = -0.10 * tau(f).cos(); p.hr = 0.04 + 0.03 * tau(f).sin(); let mut s = skel(&b, &p); hold(&mut s); s }
    };
    fc.dbl = mode == Mode::Dbl; let h = Human::new(b, s); Box::new(S { b, s, h, f: fc, curl })
}
fn main() { let hc: V3 = v(0.0, 1.548, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("student_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| mk(f, Mode::Dbl)) }]); }
