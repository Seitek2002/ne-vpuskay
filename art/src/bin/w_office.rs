//! Этаж конторы: стеклянная перегородка в тёмные комнаты, ряд дверей, подвесной потолок с дырами, глянцевый линолеум.
use art::prelude::*;
#[path = "../shared/worldkit.rs"] mod kit;
use kit::*;
struct T { l: Vec<Light>, s: Vec<Glare> }
const W: f32 = 1.32; const H: f32 = 2.65; const DP: f32 = 2.35; const DZ: f32 = -3.45;
const LAMPS: [i32; 5] = [-7, -11, -16, -23, -31];
const HOLES: [(i32, i32); 8] = [(-1, -5), (1, -8), (-1, -13), (0, -14), (1, -18), (-1, -20), (0, -27), (1, -25)];
const PAPERS: [(f32, f32, f32); 9] = [(-0.62, -2.35, 0.4), (-0.86, -2.85, -0.7), (0.55, -3.1, 1.1), (-0.45, -4.0, 0.15), (0.80, -4.9, 0.8), (-0.75, -5.3, -0.4), (0.2, -6.2, 0.6), (-0.6, -7.5, 1.2), (0.9, -2.2, 0.25)];
/// натекло из дыр в потолке и от кулера
const PUD: [(f32, f32, f32, f32); 5] = [(-0.62, -2.75, 0.55, 0.50), (0.60, -4.75, 0.50, 0.75), (0.05, -3.30, 0.42, 0.45), (-0.55, -6.2, 0.6, 0.9), (0.1, -8.6, 0.7, 1.3)];
impl T {
    fn door_ajar(p: V3) -> Bone { let _ = p; let zc = DZ - DP; let a = 0.50f32; Bone { o: v(W + 0.01, 0.0, zc - 0.45), x: v(a.cos(), 0., a.sin()), y: v(0., 1., 0.), z: v(-a.sin(), 0., a.cos()) } }
    /// полотно двери: x — толщина (лицо к -x), s вдоль 0..0.9 → центр
    fn leaf(x: f32, y: f32, s: f32) -> f32 { let d1 = b2(s, y - 1.50, 0.29, 0.40); let d2 = b2(s, y - 0.52, 0.29, 0.36); let g = |d: f32| 0.016 * ss(0.020, 0.006, d.abs()) + 0.005 * ss(0.0, -0.03, d); ext(b2(s, y - 1.025, 0.445, 1.02), x.abs() - 0.022 + g(d1) + g(d2)) * 0.85 }
    fn handle(x: f32, y: f32, s: f32) -> f32 { bx(v(x, y, s), v(0.0, 1.03, 0.0), v(0.008, 0.11, 0.022), 0.006).min(cap(v(x, y, s), v(0.0, 1.06, 0.0), v(-0.05, 1.06, 0.0), 0.010)).min(cap(v(x, y, s), v(-0.05, 1.06, 0.0), v(-0.05, 1.055, -0.115), 0.011)) }
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let (a, b) = (p.x + W, W - p.x); r.add(p.y, 1); r.add(z + 27.0, 3);
        // ---- правая стена: ниши дверей
        if b < 0.6 { let k = ((z - DZ) / DP).round().min(0.0); let s = z - DZ - k * DP; let k = -k as i32; let ajar = k == 1;
            let op = b2(s, p.y - 1.0, 0.46, 1.06); let mut wl = b.max(-ext(op, b.abs() - 0.10)); if ajar { wl = b.max(-ext(op, (p.x - W - 0.5).abs() - 0.55)).max(-bx(p, v(W + 1.0, 1.2, z - s - 0.1), v(0.85, 1.2, 0.95), 0.0)); }
            r.add(wl, 3);
            r.add(ext(b2(s, p.y - 1.0, 0.565, 1.165).max(-op), (b - 0.0).abs() - 0.024), 5); r.add(ext(b2(s, p.y + 0.0, 9.0, 0.09).max(-b2(s, p.y - 1.0, 0.565, 1.165)), b.abs() - 0.014), 6);
            if !ajar { r.add(Self::leaf(p.x - (W + 0.072), p.y, s), 4); r.add(Self::handle(p.x - (W + 0.045), p.y, s + 0.37), 9); r.add(bx(v(p.x, p.y, s), v(W + 0.047, 1.62, 0.02), v(0.006, 0.055, 0.13), 0.002), 11); }
        } else { r.add(b, 3); }
        { let q = Self::door_ajar(p).l(p); let q = v(q.x, q.y, q.z - 0.45); if q.z.abs() < 1.0 && q.x.abs() < 1.2 { r.add(Self::leaf(q.x, q.y, q.z), 4); r.add(Self::handle(q.x - 0.028, q.y, q.z - 0.37), 9); let q2 = v(-q.x, q.y, q.z); r.add(Self::handle(q2.x - 0.028, q2.y, q2.z - 0.37), 9); r.add(bx(q, v(-0.026, 1.62, 0.0), v(0.006, 0.055, 0.13), 0.002), 11); } }
        // ---- левая стена: панель, подоконник, стекло
        if a < 0.5 { let (s, _) = rep(z + 0.35, 1.12); let (g, _) = rep(z, 0.56);
            r.add(a.max(-ext(b2(0.0, p.y - 1.62, 1.0, 0.53), a.abs() - 0.045)) + if p.y < 1.0 { 0.006 * ss(0.012, 0.004, g.abs()) } else { 0.0 }, 7);
            r.add(a + 0.040, 20); r.add(ext(b2(0.0, p.y - 1.045, 1.0, 0.022), a.abs() - 0.060) - 0.004, 8); r.add(ext(b2(0.0, p.y - 2.17, 1.0, 0.035), a.abs() - 0.022), 8); r.add(ext(b2(s, p.y - 1.6, 0.034, 0.58), a.abs() - 0.020), 8); r.add(ext(b2(0.0, p.y, 9.0, 0.08), a.abs() - 0.014), 6);
        } else { r.add(a, 7); }
        // ---- потолок
        let c = H - p.y; if c < 0.35 { let (u, ix) = rep(p.x, 0.6); let (w, iz) = rep(z, 0.6); let mut m = 2;
            if ix == 0 { for (i, &l) in LAMPS.iter().enumerate() { if iz == l && u.abs() < 0.285 && w.abs() < 0.285 { m = 30 + i as u32; } } }
            let mut d = c; for h in HOLES { let q = b2(p.x - h.0 as f32 * 0.6, z - h.1 as f32 * 0.6, 0.29, 0.29); d = d.max(-ext(q, (p.y - H).abs() - 0.42)); } if c < -0.05 { m = 12; } r.add(d, m);
            let e = (0.3 - u.abs()).min(0.3 - w.abs()); r.add(ext(e - 0.012, (p.y - H).abs() - 0.008), 10);
        } else { r.add(c, 2); }
        // отвисшая плита и провода из дыр
        let q = p - v(0.31, H - 0.005, -4.8); if q.len() >= 0.9 { r.add(q.len() - 0.55, 99); } else { let a = 0.62f32; let q = v(q.x * a.cos() + -q.y * a.sin(), q.x * a.sin() + q.y * a.cos(), q.z); r.add(bx(q, v(0.29, 0.0, 0.0), v(0.29, 0.009, 0.285), 0.002), 2); }
        if (p - v(-0.6, 2.5, -3.1)).len() < 0.8 { r.add(bez(p, v(-0.72, 2.95, -3.1), v(-0.62, 2.15, -3.0), v(-0.42, 2.95, -3.2), 0.009, 0.009), 12); r.add(bez(p, v(-0.55, 3.0, -2.95), v(-0.60, 2.5, -3.0), v(-0.56, 2.28, -2.98), 0.007, 0.007), 12); r.add(bez(p, v(-0.8, 3.0, -3.0), v(-0.83, 2.6, -3.1), v(-0.79, 2.40, -3.05), 0.006, 0.006), 12); }
        if (p - v(-0.6, 2.5, -7.8)).len() < 0.8 { r.add(bez(p, v(-0.72, 2.95, -7.8), v(-0.62, 2.05, -7.7), v(-0.42, 2.95, -7.8), 0.012, 0.012), 12); }
        // ---- вывеска «ВЫХОД»
        let q = p - v(-0.74, 2.475, -3.95); if q.len() >= 0.7 { r.add(q.len() - 0.35, 99); } else { r.add(bx(q, vs(0.0), v(0.26, 0.085, 0.022), 0.006), 40); r.add(l2(q.x.abs() - 0.2, q.z).max(q.y.abs() - 0.18) - 0.004, 10); }
        // ---- таблички-флажки у дверей
        if b < 0.6 { let k = ((z - DZ - 0.62) / DP).round().min(0.0).max(-6.0); let q = v(p.x - (W - 0.15), p.y - 2.02, z - DZ - 0.62 - k * DP); r.add(bx(q, vs(0.0), v(0.14, 0.085, 0.006), 0.003), 41); r.add(bx(q, v(0.0, 0.092, 0.0), v(0.155, 0.008, 0.010), 0.002), 10); }
        // ---- мебель и мелочи
        let q = p - v(-1.10, 0.0, -3.42); if q.len() >= 1.6 { r.add(q.len() - 1.25, 99); } else { let q1 = q.roty(0.12); r.add(bx(q1, v(0.0, 0.16, 0.0), v(0.19, 0.16, 0.24), 0.006), 50); let q2 = (q - v(-0.02, 0.0, 0.03)).roty(-0.22); r.add(bx(q2, v(0.0, 0.46, 0.0), v(0.17, 0.14, 0.21), 0.006).max(-bx(q2, v(0.0, 0.52, 0.0), v(0.16, 0.14, 0.20), 0.0)), 51);
            for i in 0..5 { let x = -0.11 + 0.052 * i as f32; r.add(bx(q2, v(x, 0.50 + 0.02 * ((i * 3) % 4) as f32, 0.01 * i as f32), v(0.020, 0.15, 0.16), 0.004), 52 + (i % 3) as u32); } r.add(bx((q2 - v(0.17, 0.60, 0.0)).rotz(0.9), v(0.07, 0.0, 0.0), v(0.07, 0.003, 0.2), 0.001), 50); }
        // план эвакуации, выключатель, кабель-канал
        if b < 0.4 { r.add(bx(v(p.x, p.y, z + 2.70).rotx(0.05) - v(0.0, -0.13 * 0.05, 0.0), v(W, 1.52, 0.0), v(0.016, 0.20, 0.14), 0.004), 64); r.add(bx(p, v(W, 1.05, -4.10), v(0.014, 0.045, 0.045), 0.006), 54); r.add(bx(p, v(W, 1.86, -4.10), v(0.010, 0.78, 0.012), 0.003), 10); }
        // стул
        let q = (p - v(-1.02, 0.0, -4.75)).roty(-0.35); if q.len() >= 1.4 { r.add(q.len() - 1.05, 99); } else { r.add(bx(q, v(0.0, 0.45, 0.0), v(0.21, 0.028, 0.20), 0.024), 55); r.add(bx(q.rotx(0.0) - v(0.0, 0.0, -0.21), v(0.0, 0.78, 0.0), v(0.20, 0.13, 0.018), 0.016), 55); let qa = q.mx(); r.add(cap(qa, v(0.19, 0.43, 0.17), v(0.21, 0.0, 0.20), 0.011), 9); r.add(cap(qa, v(0.19, 0.9, -0.235), v(0.19, 0.43, -0.18), 0.011), 9); r.add(cap(qa, v(0.19, 0.43, -0.18), v(0.21, 0.0, -0.24), 0.011), 9); r.add(cap(qa, v(0.19, 0.42, 0.17), v(0.19, 0.42, -0.18), 0.010), 9); }
        // кулер
        let q = p - v(-1.12, 0.0, -6.35); if q.len() >= 1.9 { r.add(q.len() - 1.55, 99); } else { r.add(bx(q, v(0.0, 0.48, 0.0), v(0.155, 0.48, 0.16), 0.015).max(-bx(q, v(0.0, 0.72, 0.17), v(0.11, 0.10, 0.06), 0.01)), 56); r.add(smin(cyl(q, v(0.0, 1.22, 0.0), 0.125, 0.14) - 0.012, cone(q, v(0.0, 1.05, 0.0), v(0.0, 0.96, 0.0), 0.08, 0.035), 0.05), 57); }
        // огнетушитель
        let q = p - v(1.215, 0.0, -4.42); if q.len() >= 1.5 { r.add(q.len() - 1.15, 99); } else { r.add(smin(cap(q, v(0.0, 0.62, 0.0), v(0.0, 0.92, 0.0), 0.070), cyl(q, v(0.0, 1.0, 0.0), 0.022, 0.06), 0.03), 58); r.add(bx(q, v(0.0, 1.075, 0.03), v(0.014, 0.016, 0.06), 0.004), 12); r.add(bez(q, v(-0.01, 1.05, 0.02), v(-0.13, 1.02, 0.05), v(-0.085, 0.72, 0.04), 0.010, 0.014), 12); r.add(bx(q, v(0.05, 0.86, 0.0), v(0.06, 0.012, 0.075), 0.003), 9); }
        // засохший фикус
        let q = p - v(1.06, 0.0, -4.86); if q.len() >= 2.0 { r.add(q.len() - 1.65, 99); } else { let hh = sat(q.y / 0.3); r.add(((l2(q.x, q.z) - mix(0.095, 0.135, hh)).max((q.y - 0.14).abs() - 0.14) * 0.9).max(-(l2(q.x, q.z) - 0.115).max(0.25 - q.y)), 59); r.add((l2(q.x, q.z) - 0.12).max((q.y - 0.13).abs() - 0.12), 60);
            for (i, t) in [(v(-0.02, 1.35, 0.05), v(0.10, 0.8, 0.0)), (v(-0.20, 1.12, 0.08), v(0.0, 0.7, 0.04)), (v(0.12, 1.02, 0.14), v(0.05, 0.6, 0.0)), (v(-0.12, 1.52, -0.08), v(-0.02, 0.9, -0.04))].iter().enumerate() { r.add(bez(q, v(0.0, 0.2, 0.0), t.1, t.0, 0.012, 0.004) * 0.9, 61); let e = t.0; for j in 0..4 { let f = j as f32 / 3.0; let c = v(0.0, 0.2, 0.0).lerp(t.1, 0.45 + f * 0.55).lerp(t.1.lerp(e, 0.45 + f * 0.55), 0.45 + f * 0.55); let an = i as f32 * 1.7 + j as f32 * 2.4; let l = (q - c).roty(an); let l = v(l.x - 0.05, l.y + 0.045 + l.x * 0.7, l.z); r.add(ell(l, vs(0.0), v(0.062, 0.008, 0.026)) * 0.6, 62); } } }
        // бумаги на полу
        if p.y < 0.25 { for t in PAPERS { let q = (p - v(t.0, 0.004, t.1)).roty(t.2); r.add(bx(q, vs(0.0), v(0.105, 0.0025, 0.148), 0.0005) - 0.006 * ss(0.05, 0.15, q.x) * 0.5, 63); } }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let g = fbm(p * 2.7, 4); let f = noise(p * 46.0); let warm = v(1.0, 0.80, 0.50);
        match m {
            1 => { let (u, ix) = rep(p.x + 0.17, 0.34); let (w, iz) = rep(p.z, 0.34); let ch = (ix + iz) & 1 == 0; let e = ss(0.0045, 0.002, (0.17 - u.abs()).min(0.17 - w.abs())); let t = h3(ix, iz, 5);
                let sp = ss(0.62, 0.75, noise(p * 90.0)); let mut c = if ch { rgb(0x7d5a3a) } else { rgb(0xa98d62) } * (0.8 + 0.35 * t) * (0.85 + 0.25 * f) * (1.0 - 0.25 * sp);
                let worn = ss(0.42, 0.62, fbm(v(p.x * 2.2, 1.0, p.z * 0.8), 4)) * ss(1.0, 0.3, p.x.abs()); c = c.lerp(rgb(0x6e6250), worn * 0.45); let dirt = ss(0.42, 0.0, (W - p.x.abs()).abs()) * (0.5 + g); c = c * (1.0 - 0.65 * sat(dirt)) * (1.0 - 0.5 * e); let grime = ss(0.48, 0.7, fbm(p * 1.6 + vs(5.0), 4)); c = c * (1.0 - 0.45 * grime);
                let tn = fbm(v(p.x * 1.6 + 12.3, 0.0, p.z * 1.6 + 4.0), 3) * ss(0.35, 0.8, p.x.abs()) + 0.02 * (f - 0.5); let torn = ss(0.60, 0.615, tn); let rim = ss(0.575, 0.60, tn) * (1.0 - torn); c = c.lerp(rgb(0x5d574a) * (0.6 + 0.6 * f), torn).lerp(rgb(0x2a2018), rim * 0.7); let gl = (0.95 - 0.35 * worn - 0.25 * grime) * (1.0 - 0.75 * torn) * (0.85 + 0.3 * t).min(1.0); let pu = puddles(p, &PUD); let wt = ss(0.0, 0.05, pu); let ri = bell(pu, -0.03, 0.05); let (e2, la) = glare(p, (noise(p * 3.2) - 0.5) * 0.030 + (t - 0.5) * 0.016, (noise(p * 3.2 + vs(7.0)) - 0.5) * 0.05, mix(gl * (0.75 + 0.5 * f), 1.15, wt), mix(0.030, 0.022, wt), mix(0.085, 0.055, wt), &self.s); Mat::new(c * 0.85 * (1.0 - 0.66 * wt) * (1.0 - 0.35 * ri)).spec(mix(gl * 1.7, 3.0, wt), mix(0.12, 0.04, wt)).emis(e2, la) }
            2 => { let (u, ix) = rep(p.x, 0.6); let (w, iz) = rep(p.z, 0.6); let t = h3(ix, iz, 1); let hole = ss(0.70, 0.78, noise(p * 60.0)) * 0.35; let mut c = rgb(0xa39c88) * (0.75 + 0.3 * t) * (0.7 + 0.45 * g) * (1.0 - hole);
                if h3(ix, iz, 9) > 0.62 { let (i, e) = ring(u + 0.2 * t - 0.1, w, 0.10 + 0.16 * t, t * 9.0); c = c.lerp(rgb(0x6b4a24), i * 0.45).lerp(rgb(0x4a2d12), e * 0.8); } Mat::new(c) }
            3 => { let s = p.z; let st = drips(s, p.y, 2.62, 1.0); let lo = ss(0.9, 0.2, p.y + 0.5 * (g - 0.5)); let pl = ss(0.62, 0.645, fbm(p * 1.9 + vs(3.0), 4)); let mut c = rgb(0xa79873) * (0.72 + 0.45 * g) * (0.92 + 0.12 * f); c = c.lerp(rgb(0x5b4a30), st * 0.6).lerp(rgb(0x4a4232), lo * 0.55).lerp(rgb(0x7f7a70) * (0.7 + 0.4 * f), pl); if p.x > W + 0.12 { c = rgb(0x8a8f80) * 0.8; } Mat::new(c) }
            4 => { let s = p.z; let ho = n.x.abs() > 0.5; let h = wood(if ho { s } else { p.y * 0.3 }, p.y, (s / DP).floor()); let sc = ss(0.35, 0.05, p.y) * ss(0.4, 0.6, noise(v(s * 30.0, p.y * 60.0, 1.0))); let (s2, _) = rep(p.z - DZ, DP); let gr = if p.x > W && ho { let q = b2(s2, p.y - 1.50, 0.29, 0.40).abs().min(b2(s2, p.y - 0.52, 0.29, 0.36).abs()); ss(0.022, 0.008, q) } else { 0.0 }; let c = rgb(0x74401f).lerp(rgb(0x2c1609), h) * (0.75 + 0.5 * g) * (1.0 - 0.5 * sc) * (1.0 - 0.6 * gr); Mat::new(c * 1.15).spec(0.55, 0.28) }
            5 => { let h = wood(p.z * 0.5 + p.y * 0.1, p.y + p.z, 3.0); Mat::new(rgb(0x5a3118).lerp(rgb(0x28140a), h) * (0.8 + 0.4 * g)).spec(0.45, 0.32) }
            6 => Mat::new(rgb(0x35220f) * (0.6 + 0.6 * g)).spec(0.3, 0.4),
            7 => { let h = wood(p.z, p.y, (p.z / 0.56).round()); let lo = ss(0.35, 0.0, p.y + 0.3 * (g - 0.5)); let t = h3((p.z / 0.56).round() as i32, 3, 3); let mut c = rgb(0x7a4d28).lerp(rgb(0x3d2412), h) * (0.75 + 0.4 * g) * (0.8 + 0.35 * t); if p.y > 1.1 { c = rgb(0x8c8064) * (0.6 + 0.5 * g); c = c.lerp(rgb(0x4b3a22), drips(p.z, p.y, 2.62, 5.0) * 0.6); } Mat::new(c.lerp(rgb(0x241a10), lo * 0.7)).spec(if p.y < 1.0 { 0.5 } else { 0.1 }, 0.28) }
            8 => { let e = ss(0.60, 0.70, fbm(p * 9.0, 3)); Mat::new(rgb(0x4d3018).lerp(rgb(0x8a7452), e * 0.5) * (0.7 + 0.5 * g)).spec(0.5, 0.28) }
            9 => Mat::new(rgb(0x8d8778) * (0.5 + 0.6 * g)).spec(0.9, 0.22), 10 => Mat::new(rgb(0x9b957f) * (0.5 + 0.5 * g)).spec(0.3, 0.4),
            11 => { let t = txt("БУХ 12", 0.5 + (p.z - DZ) / 0.22, 0.5 - (p.y - 1.62) / 0.06); Mat::new(rgb(0x9a7a3a).lerp(rgb(0x1a1008), t)).spec(0.7, 0.25) }
            12 => Mat::new(rgb(0x1d1b19) * (0.6 + 0.6 * g)).spec(0.2, 0.5),
            20 => self.glass(p, g),
            30..=34 => { let k = LAMPS[(m - 30) as usize]; let u = p.x; let w = p.z - k as f32 * 0.6; let tube = ss(0.062, 0.02, (u.abs() - 0.14).abs()) * ss(0.285, 0.24, w.abs()); let bug = ss(0.60, 0.72, noise(p * 30.0)) * 0.6; let e = [1.0, 0.95, 0.8, 0.30, 0.10][(m - 30) as usize]; Mat::new(vs(0.6)).emis((warm * 1.5 + v(1.0, 0.76, 0.44) * 38.0 * tube) * (1.0 - bug * (1.0 - tube)) * e, if m == 30 { 0 } else { 1 }) }
            40 => { let q = p - v(-0.74, 2.475, -3.95); if q.z > 0.015 && q.x.abs() < 0.25 && q.y.abs() < 0.076 { let t = txt("ВЫХОД", 0.5 + q.x / 0.44, 0.5 - q.y / 0.115); Mat::new(vs(0.1)).emis(v(0.03, 0.30, 0.13).lerp(v(1.3, 2.6, 1.7), t) * 0.9, 2) } else { Mat::new(rgb(0x3a3c36)) } }
            41 => { let k = ((p.z - DZ - 0.62) / DP).round() as i32; let q = v(p.x - (W - 0.15), p.y - 2.02, 0.0); let t = txt(["15", "16", "17", "18", "19", "20", "21"][(-k).clamp(0, 6) as usize], 0.5 + q.x / 0.125, 0.5 - q.y / 0.115); let bd = ss(0.008, 0.004, (b2(q.x, q.y, 0.125, 0.07)).abs()); Mat::new(rgb(0x1f3a55).lerp(rgb(0xd8d2bd), t.max(bd)) * (0.75 + 0.4 * g)).spec(0.5, 0.25) }
            50 | 51 => { let tp = ss(0.03, 0.026, (p.x + 1.10).abs()) * if n.y.abs() > 0.5 { 1.0 } else { ss(0.2, 0.3, p.y) }; Mat::new(rgb(0x8a6a42).lerp(rgb(0xa98f5f), tp * 0.6) * (0.65 + 0.5 * g) * (0.9 + 0.2 * f)) }
            52 => Mat::new(rgb(0x7c2018) * (0.6 + 0.5 * g)).spec(0.3, 0.4), 53 => Mat::new(rgb(0x2a3a4a) * (0.7 + 0.5 * g)).spec(0.3, 0.4), 54 => Mat::new(rgb(0xb9b199) * (0.7 + 0.3 * g)),
            55 => { let t = ss(0.60, 0.64, fbm(p * 7.0, 3)); Mat::new(rgb(0x4a2a1e).lerp(rgb(0xa08a5c), t) * (0.7 + 0.5 * g)).spec(0.4 * (1.0 - t), 0.35) }
            56 => { let lo = ss(0.5, 0.0, p.y); Mat::new(rgb(0xb9b6a6).lerp(rgb(0x6d614a), lo * 0.6) * (0.75 + 0.35 * g)).spec(0.4, 0.3) }
            57 => Mat::new(rgb(0x4a7f92) * (0.7 + 0.3 * g)).spec(0.9, 0.1),
            58 => Mat::new(rgb(0x8e1610).lerp(rgb(0xb8b09a), if (p.y - 0.78).abs() < 0.06 && n.z > 0.1 { 0.8 } else { 0.0 }) * (0.75 + 0.4 * g)).spec(0.8, 0.22),
            59 => Mat::new(rgb(0x8a4a2c) * (0.6 + 0.5 * g)), 60 => Mat::new(rgb(0x241a12)), 61 => Mat::new(rgb(0x4a3826) * (0.7 + 0.5 * f)), 62 => Mat::new(rgb(0x5e4a22).lerp(rgb(0x3b4424), g) * 1.1),
            64 => { let q = v(0.0, p.y - 1.52, p.z + 2.70).rotx(0.05); let (a, b) = (-q.z, q.y); let fr = b2(a, b, 0.122, 0.182); let mut c = rgb(0xb9b59c) * (0.8 + 0.3 * g); if fr > 0.0 { c = rgb(0x3a2a1a); } else { let pl = b2(a, b + 0.03, 0.095, 0.11).abs().min((a - 0.02).abs().max(b2(0.0, b + 0.03, 1.0, 0.11))).min((b - 0.02).abs().max(b2(a, 0.0, 0.095, 1.0))); if pl < 0.005 { c = rgb(0x2c3a4a); } if (b + 0.05).abs() < 0.007 && a.abs() < 0.085 { c = rgb(0x1f7a3c); } if b > 0.125 && b < 0.165 && a.abs() < 0.10 { c = rgb(0x9a1f16); } } Mat::new(c).spec(0.6, 0.15) }
            63 => { let mut w = 1.0; for (i, t) in PAPERS.iter().enumerate() { let q = (p - v(t.0, 0.004, t.1)).roty(t.2); if q.x.abs() < 0.107 && q.z.abs() < 0.15 { w = page(0.5 + q.x / 0.21, 0.5 + q.z / 0.296, i as f32); } } Mat::new(rgb(0xc4bba0) * w * (0.75 + 0.35 * g)) }
            _ => Mat::new(vs(0.1)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { match m {
        1 => { let l = v(noise(p * 3.2) - 0.5, 0.0, noise(p * 3.2 + vs(7.0)) - 0.5); let wt = ss(0.0, 0.05, puddles(p, &PUD)); micro(p, mix(0.021, 0.006, wt), mix(0.066, 0.024, wt)) + l * mix(0.026, 0.014, wt) } 2 => rough3(p, n, 55.0) * 0.35, 3 => rough3(p, n, 30.0) * 0.25, 4 | 5 | 7 | 8 => rough3(p, n, 60.0) * 0.06, 20 => rough3(p, n, 1.6) * 0.03 + rough3(p, n, 7000.0) * 0.012, 50..=54 => rough3(p, n, 20.0) * 0.1, 55 => rough3(p, n, 14.0) * 0.2, _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.055).exp() }
}
impl T {
    /// стекло перегородки: жалюзи и тёмная комната за ним (рисуется по лучу зрения из кабины)
    fn glass(&self, p: V3, g: f32) -> Mat {
        let e = v(0.0, EYE_H, 0.0); let d = (p - e).norm(); let (s, k) = rep(p.z + 0.35, 1.12); let _ = s; let dirt = 0.012 + 0.05 * ss(0.45, 0.75, fbm(p * 3.0, 4)) + 0.05 * ss(1.35, 1.07, p.y) * g;
        let mut c = rgb(0x8a8670) * dirt; let mut em = vs(0.0);
        // жалюзи
        let q = p + d * (0.07 / -d.x); let kd = h3(k, 4, 4); let cut = match k { -2 | -3 => 1.55 + 0.18 * (q.z + 3.0), -5 => 1.9, -7 | -8 => 1.30, _ => if kd > 0.55 { 1.25 } else { 2.2 } }; let (y, iy) = rep(q.y, 0.042); let miss = h3(iy, k, 8) > 0.90; let bl = q.y > cut && !miss && y.abs() < 0.0165;
        if bl { c = c + rgb(0xa79d80) * (0.55 + 0.5 * ss(-0.016, 0.016, y)) * (0.6 + 0.4 * g) * 0.55; } else {
            // задняя стена комнаты с окнами на улицу
            let t = (-W - 2.6 - p.x) / d.x; let w = p + d * t; if w.y > 0.0 && w.y < H { let (u, _) = rep(w.z, 1.9); let win = b2(u, w.y - 1.65, 0.62, 0.62); let fr = u.abs() < 0.03 || (w.y - 1.95).abs() < 0.02; if win < 0.0 && !fr { em = v(0.040, 0.056, 0.072) * (0.7 + 0.5 * ss(1.0, 2.2, w.y)); } }
            // силуэты между стеклом и окном
            let t = (-W - 1.2 - p.x) / d.x; let w = p + d * t; let a = w.z; let mut sil = false; { let (u, j) = rep(a, 1.45); let hh = 0.95 + 0.75 * h3(j, 2, 2); if b2(u, w.y, 0.22 + 0.16 * h3(j, 5, 2), hh) < 0.0 && h3(j, 8, 8) > 0.35 { sil = true; } }
            let (hx, hy) = (w.z + 9.35, w.y); let head = l2(hx * 1.15, hy - 1.66) - 0.115; let body = smin(head, b2(hx, hy - 0.75, 0.10, 0.66) - 0.12, 0.10); if body < 0.0 { sil = true; } if sil { em = em * 0.10; } }
        // трещина
        if k == -4 { let q = v(p.z + 4.55, p.y - 1.5, 0.0); let r = l2(q.x, q.y); let an = q.y.atan2(q.x); let sp = ((an * 11.0 / 6.283 + 0.35 * noise(v(r * 9.0, an * 2.0, 0.0))).fract() - 0.5).abs() * r; let rg = ((r * 9.0 + noise(v(an * 3.0, 1.0, 1.0))).fract() - 0.5).abs(); if sp < 0.004 + 0.002 / (r + 0.1) || (rg < 0.03 && r < 0.3) { c = vs(0.17); } if r < 0.03 { c = vs(0.0); em = vs(0.0); } }
        Mat::new(c).spec(0.85, 0.05).emis(em, 2)
    }
}
fn main() {
    let dn = v(0., -1., 0.); let mut l = vec![]; let warm = v(1.0, 0.80, 0.50);
    for (i, e) in [27.0f32, 23.0, 16.0, 5.5, 1.5].iter().enumerate() { l.push(Light { c: v(0.0, H - 0.02, LAMPS[i] as f32 * 0.6), u: v(0.26, 0., 0.), w: v(0., 0., 0.26), n: dn, col: warm * *e * 1.6, layer: if i == 0 { 0 } else { 1 } }); }
    let s = [(0, 0.62f32), (1, 0.52), (2, 0.40), (3, 0.16)].iter().map(|&(i, k)| Glare { c: v(0.0, H, LAMPS[i] as f32 * 0.6), hx: 0.20, hz: 0.24, col: v(1.0, 0.70, 0.36) * k, layer: if i == 0 { 0 } else { 1 } }).collect();
    // холодный свет из приоткрытой двери и вывеска
    l.push(Light { c: v(W + 1.5, 1.5, DZ - DP - 0.1), u: v(0., 0.5, 0.), w: v(0., 0., 0.4), n: v(-1., 0., 0.), col: v(4.0, 7.0, 6.6) * 1.6, layer: 2 });
    l.push(Light { c: v(-0.74, 2.475, -3.91), u: v(0.22, 0., 0.), w: v(0., 0.06, 0.), n: v(0., -0.2, 0.98).norm(), col: v(3.0, 13.0, 6.5), layer: 2 });
    l.push(Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(8.5, 7.3, 5.4), layer: 3 });
    run_world("office", &T { l, s }, CORR);
}
