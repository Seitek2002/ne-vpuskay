//! Гостиничный этаж: потёртая тёмно-красная дорожка, лакированный паркет по краям, обои с пятнами, деревянные панели, бра.
use art::prelude::*;
#[path = "../shared/worldkit.rs"] mod kit;
use kit::*;
struct T { l: Vec<Light>, s: Vec<Glare> }
const W: f32 = 1.25; const H: f32 = 2.55; const PZ: f32 = 3.3; const SZ: f32 = -3.95; const RN: f32 = 0.47;
/// погасшие бра: (сторона, номер)
fn dead(side: f32, k: i32) -> bool { (side > 0.0 && k == 1) || k >= 4 || (side < 0.0 && k == 3) }
impl T {
    fn leaf(x: f32, y: f32, s: f32) -> f32 { let mut g = 0.0f32; for (cy, hy) in [(1.62f32, 0.29f32), (0.98, 0.20), (0.42, 0.24)] { for cs in [-0.19f32, 0.19] { let d = b2(s - cs, y - cy, 0.135, hy); g = g.max(0.014 * ss(0.018, 0.005, d.abs()) + 0.004 * ss(0.0, -0.03, d)); } } ext(b2(s, y - 1.02, 0.43, 1.02), x.abs() - 0.022 + g) * 0.85 }
    fn carpet_h(p: V3) -> f32 { 0.014 + 0.030 * bell(p.z + 0.25 * p.x, -5.35, 0.16) * ss(-0.3, 0.35, p.x) + 0.035 * ss(-2.42, -2.24, p.z + 0.1 * noise(v(p.x * 5.0, 0., 0.))) * ss(0.05, 0.42, p.x) }
    fn soaked(p: V3) -> f32 { ss(0.50, 0.60, fbm(v(p.x * 1.5 + 2.0, 0.0, p.z * 1.0), 4) + 0.22 * bell(p.z, -3.35, 1.0) - 0.05) }
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let q = p.mx(); let b = W - q.x; let left = p.x < 0.0; r.add(p.y, 1);
        // дорожка
        if p.y < 0.3 { let ed = RN + 0.006 * (noise(v(z * 14.0, 0., 0.)) - 0.5); r.add(ext(b2(p.x, z + 14.0 + 0.0, ed, 11.80 + 0.012 * noise(v(p.x * 40.0, 1., 1.))), p.y - Self::carpet_h(p)) * 0.8, 2); }
        // дальняя стена с окном
        r.add(z + 19.5, 3); if z < -18.0 { r.add(bx(p, v(0.0, 1.5, -19.5), v(0.42, 0.62, 0.03), 0.0), 45); }
        if b < 0.6 { let (u, k) = rep(z - SZ, PZ); let s = u.abs() - 0.80; let dk = if u > 0.0 { 2 * k + 1 } else { 2 * k }; let _ = dk;
            let op = b2(s, p.y - 1.0, 0.44, 1.05); r.add(b.max(-ext(op, b.abs() - 0.09)), 4);
            r.add(ext(b2(s, p.y - 1.0, 0.545, 1.155).max(-op), b.abs() - 0.030) + 0.006 * ss(0.012, 0.004, (op - 0.05).abs()), 6); r.add(Self::leaf(q.x - (W + 0.065), p.y, s), 5);
            r.add(sph(v(q.x, p.y, s), v(W - 0.012, 1.02, 0.35), 0.030).min(bx(v(q.x, p.y, s), v(W + 0.040, 1.0, 0.35), v(0.006, 0.09, 0.026), 0.004)), 9); r.add(bx(v(q.x, p.y, s), v(W + 0.040, 1.62, 0.0), v(0.006, 0.05, 0.08), 0.004), 9);
            // деревянные панели
            let out = -b2(s, p.y - 1.0, 0.545, 1.155); let (t, _) = rep(z - SZ, 0.41); let pn = b2(t, p.y - 0.50, 0.145, 0.27); let wv = b - 0.020 + 0.010 * ss(0.020, 0.006, pn.abs()) - 0.008 * ss(-0.01, -0.035, pn);
            r.add(ext((p.y - 0.94).max(out), wv) * 0.85, 7); r.add(ext(b2(0.0, p.y - 0.955, 1.0, 0.026).max(out), b.abs() - 0.045) - 0.004, 6); r.add(ext(b2(0.0, p.y, 1.0, 0.115).max(out), b.abs() - 0.032), 6);
            // карниз
            r.add(l2(b, H - p.y) - 0.085, 8); r.add(ext(b2(0.0, p.y - (H - 0.135), 1.0, 0.018), b.abs() - 0.03), 8);
        } else { r.add(b, 4); }
        // портал через каждые 6.6 м
        let (zz, _) = rep(z + 6.05, 6.6); if zz.abs() < 0.6 { r.add(bx(v(q.x, p.y, zz), v(W, 1.3, 0.0), v(0.10, 1.4, 0.09), 0.012), 6); r.add(bx(v(p.x, p.y, zz), v(0.0, H, 0.0), v(W, 0.12, 0.09), 0.012), 6); r.add(bx(v(q.x, p.y, zz), v(W, H - 0.13, 0.0), v(0.14, 0.05, 0.12), 0.012), 6); } else { r.add(zz.abs() - 0.3, 6); }
        // потолок и плафоны
        r.add(H - p.y, 10); let k = ((z + 4.65) / PZ).round().min(0.0); let c = v(0.0, H - 0.02, -4.65 + k * PZ); let e = p - c; if e.len() >= 0.8 { r.add(e.len() - 0.45, 99); } else { r.add(cyl(p, c, 0.19, 0.022) - 0.006, 9); r.add(ell(p, c - v(0.0, 0.02, 0.0), v(0.165, 0.085, 0.165)).max(p.y - c.y), if k == 0.0 { 40 } else { 41 }); }
        // ---- бра
        { let k = ((z - SZ) / PZ).round().min(0.0); let e = v(q.x - W, p.y - 1.72, z - SZ - k * PZ); if e.len() < 0.8 { let dd = dead(if left { -1.0 } else { 1.0 }, -k as i32); r.add(ell(e, v(0.0, -0.06, 0.0), v(0.018, 0.10, 0.055)), 9); r.add(bez(e, v(0.0, -0.10, 0.0), v(-0.13, -0.17, 0.0), v(-0.14, -0.03, 0.0), 0.009, 0.007), 9); r.add(sph(e, v(-0.14, -0.045, 0.0), 0.018), 9);
            let c = v(e.x + 0.14, e.y - 0.055, e.z); let c = if dd && !left { c.rotz(0.5) } else { c }; let hh = c.y.abs() - 0.075; let rr = l2(c.x, c.z) - mix(0.088, 0.055, sat(c.y / 0.15 + 0.5)); r.add(ext(rr, hh) * 0.9, if dd { 43 } else if k == 0.0 { 42 } else { 42 }); } else { r.add(e.len() - 0.5, 9); } }
        // ---- таблички номеров
        if b < 0.6 { let k = ((z - SZ + 1.25) / PZ).round(); let _ = k; for (zc, i) in [(-2.66f32, 0u32), (-4.27, 1), (-5.97 , 2), (-7.57, 3)] { if i == 2 { continue; } let e = v(q.x - (W - 0.125), p.y - 2.02, z - zc); if e.len() > 0.5 { r.add(e.len() - 0.3, 30); continue; } r.add(ext(l2(e.x, e.y * 1.25) - 0.098, e.z.abs() - 0.007) * 0.8, 30 + i); r.add(cap(e, v(0.12, 0.10, 0.0), v(-0.09, 0.10, 0.0), 0.007), 9); r.add(torus(v(e.x, e.z, e.y), v(-0.06, 0.0, 0.10), 0.012, 0.004), 9); } }
        // отклеившаяся полоса обоев
        { let e = v(p.x + W, p.y, z + 3.93 - 0.42); if e.len() < 3.0 && left { let d2 = bez(v(e.x, e.y, 0.0), v(0.005, 2.36, 0.0), v(0.03, 1.98, 0.0), v(0.17, 2.04, 0.0), 0.004, 0.004).min(bez(v(e.x, e.y, 0.0), v(0.17, 2.04, 0.0), v(0.24, 2.09, 0.0), v(0.21, 1.97, 0.0), 0.004, 0.004)); r.add(ext(d2, e.z.abs() - 0.13 - 0.03 * noise(v(e.y * 9.0, 0., 0.))) * 0.8, 12); } }
        // ---- столик с телефоном и вазой, картина
        let e = p - v(-1.085, 0.0, -5.60); if e.len() >= 2.1 { r.add(e.len() - 1.75, 99); } else { r.add(bx(e, v(0.0, 0.76, 0.0), v(0.155, 0.018, 0.21), 0.008), 13); r.add(bx(e, v(0.0, 0.69, 0.0), v(0.13, 0.055, 0.185), 0.006), 13); let ea = e.abs(); r.add(cone(v(ea.x, e.y, ea.z), v(0.115, 0.66, 0.165), v(0.125, 0.02, 0.175), 0.021, 0.011), 13);
            let t = e - v(0.02, 0.78, 0.06); r.add(bx(t, v(0.0, 0.035, 0.0), v(0.085, 0.035, 0.075), 0.02), 14); r.add(cap(t, v(-0.10, 0.098, 0.0), v(0.10, 0.098, 0.0), 0.016), 14); r.add(sph(t, v(-0.10, 0.085, 0.0), 0.027).min(sph(t, v(0.10, 0.085, 0.0), 0.027)), 14); r.add(cyl(t.rotx(-1.1), v(0.0, 0.055, 0.05), 0.036, 0.008), 15);
            let t = e - v(-0.03, 0.78, -0.12); r.add(smin(ell(t, v(0.0, 0.07, 0.0), v(0.05, 0.07, 0.05)), cone(t, v(0.0, 0.10, 0.0), v(0.0, 0.20, 0.0), 0.020, 0.034), 0.03), 16); for (tx, ty, tz) in [(0.06f32, 0.42f32, 0.02f32), (-0.07, 0.38, 0.05), (0.13, 0.31, 0.03), (-0.02, 0.47, -0.02)] { let en = v(tx, ty, tz); r.add(bez(t, v(0.0, 0.16, 0.0), v(tx * 0.2, 0.36, tz), en, 0.005, 0.004), 17); r.add(sph(t, en + v(tx * 0.2, -0.012, 0.0), 0.026) + 0.007 * noise(t * 90.0), 18); } }
        let e = v(p.x + W - 0.02, p.y - 1.62, z + 5.60); if e.len() >= 0.9 { r.add(e.len() - 0.55, 99); } else { let e = v(e.x - 0.06 * (e.y + 0.3), e.y, e.z).rotx(0.16); r.add(bx(e, vs(0.0), v(0.022, 0.30, 0.23), 0.008).max(-bx(e, v(0.022, 0.0, 0.0), v(0.012, 0.24, 0.17), 0.0)), 13); r.add(bx(e, vs(0.0), v(0.012, 0.25, 0.18), 0.0), 19); }
        // кресло
        let e = (p - v(0.93, 0.0, -5.56)).roty(0.30); if e.len() >= 1.6 { r.add(e.len() - 1.25, 99); } else { let ea = e.mx(); r.add(bx(e, v(0.0, 0.36, 0.02), v(0.20, 0.075, 0.23), 0.035), 20); r.add(smax(bx(e.rotx(0.12), v(0.0, 0.80, -0.16), v(0.23, 0.36, 0.055), 0.045), (e.y - 1.10 - 0.10 * (1.0 - (e.x / 0.23) * (e.x / 0.23))) * 0.8, 0.04), 20); r.add(cap(ea, v(0.245, 0.60, 0.20), v(0.235, 0.62, -0.17), 0.030), 13); r.add(cap(ea, v(0.245, 0.60, 0.20), v(0.225, 0.30, 0.20), 0.020), 13); r.add(cone(ea, v(0.20, 0.30, 0.20), v(0.22, 0.02, 0.23), 0.028, 0.016), 13); r.add(cone(ea, v(0.20, 0.30, -0.18), v(0.22, 0.02, -0.24), 0.028, 0.016), 13); r.add(bx(e, v(0.0, 0.275, 0.02), v(0.22, 0.03, 0.235), 0.01), 13); }
        // поднос у двери: блюдо, бутылка, бокал
        let e = p - v(0.93, 0.0, -3.02); if e.len() >= 0.9 { r.add(e.len() - 0.55, 99); } else { r.add((cyl(e, v(0.0, 0.012, 0.0), 0.17, 0.006) - 0.004).min(torus(e, v(0.0, 0.020, 0.0), 0.172, 0.007)), 9); r.add(ell(e, v(-0.045, 0.03, 0.035), v(0.095, 0.085, 0.095)).max(0.022 - e.y), 9); r.add(sph(e, v(-0.045, 0.125, 0.035), 0.013), 9); r.add(smin(cyl(e, v(0.085, 0.10, -0.06), 0.031, 0.085) - 0.004, cone(e, v(0.085, 0.18, -0.06), v(0.085, 0.285, -0.06), 0.018, 0.012), 0.05), 21); r.add(cyl(e, v(0.09, 0.055, 0.06), 0.022, 0.036), 22); }
        // ботинки у двери слева
        for (sx, sz, ro) in [(-1.06f32, -3.02f32, 1.3f32), (-1.03, -3.17, 1.75)] { let e = (p - v(sx, 0.0, sz)).roty(-ro); if e.len() >= 0.5 { r.add(e.len() - 0.15, 99); } else { let d = smin(ell(e, v(0.0, 0.042, 0.055), v(0.046, 0.044, 0.105)), ell(e, v(0.0, 0.055, -0.07), v(0.040, 0.06, 0.06)), 0.04).max(-ell(e, v(0.0, 0.12, -0.07), v(0.028, 0.06, 0.045))).max(-e.y); r.add(d * 0.85, 23); } }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let g = fbm(p * 2.7, 4); let f = noise(p * 46.0); let warm = v(1.0, 0.68, 0.34); let left = p.x < 0.0; let sd = if left { 0.0 } else { 40.0 };
        match m {
            1 => { // паркет «ёлочкой» под лаком
                let (a, c) = ((p.x + p.z) * 0.7071 / 0.062, (p.x - p.z) * 0.7071 / 0.062); let (i, j) = (a.floor(), c.floor()); let nn = 5.0; let mm = (i - j).rem_euclid(2.0 * nn); let (id, al, ac) = if mm < nn { ((i - mm, j), mm + a - i, c - j) } else { ((i, j + mm - nn + 1000.0), nn - 1.0 - (mm - nn) + c - j, a - i) };
                let t = h3(id.0 as i32, id.1 as i32, 7); let gap = ss(0.10, 0.04, ac.min(1.0 - ac)).max(ss(0.08, 0.03, al.min(nn - al))); let w = wood(ac * 0.06, al * 0.062, t * 30.0); let dull = ss(0.50, 0.68, fbm(v(p.x * 2.0 + 4.0, 0.0, p.z * 1.5), 4)); let ed = ss(0.30, 0.02, W - p.x.abs());
                let c = rgb(0x6e4222).lerp(rgb(0x33190b), w) * (0.65 + 0.6 * t) * (1.0 - 0.7 * gap) * (0.8 + 0.4 * g) * (1.0 - 0.45 * ed); let gl = (1.0 - 0.45 * dull) * (1.0 - 0.6 * gap) * (0.8 + 0.3 * t).min(1.0); let (e2, la) = glare(p, (noise(p * 4.0) - 0.5) * 0.010 + (t - 0.5) * 0.034, (noise(p * 4.0 + vs(7.0)) - 0.5) * 0.04, gl * (0.55 + 0.6 * t + 0.4 * f), 0.026, 0.090, &self.s); Mat::new(c.lerp(rgb(0x5a4c3a), dull * 0.22)).spec(gl * 1.6, 0.12).emis(e2, la) }
            2 => { let x = p.x.abs() / RN; let so = Self::soaked(p); let fz = 0.90 + 0.3 * (noise(p * 160.0) - 0.4); let mut c = rgb(0x7c1512); let (u, k) = rep(p.z, 0.62); let gold = rgb(0xa87f3a);
                // поле: ромбы с медальоном
                let e = (p.x.abs() / 0.23 + u.abs() / 0.31) + 0.0; let ln = ss(0.075, 0.03, (e - 1.0).abs()); let me = l2(p.x * 1.15, u); let an = u.atan2(p.x); let pe = me - 0.075 - 0.028 * (an * 6.0).cos(); let fl = ss(0.006, -0.004, pe) * (1.0 - ss(0.018, 0.010, me)); let (u2, _) = rep(p.z + 0.31, 0.62); let co = l2(p.x.abs() - 0.27, u2) - 0.045 - 0.02 * ((u2.atan2(p.x.abs() - 0.27)) * 4.0).cos();
                let motif = ln.max(fl).max(ss(0.006, -0.004, co)) * ss(0.735, 0.725, x); let dark = ss(0.76, 0.77, x) * ss(0.985, 0.975, x); c = c.lerp(rgb(0x1c0a10), dark); let (kz, ki) = rep(p.z, 0.105); let bx_ = x - 0.875; let key = b2(bx_ * RN, kz, 0.026, 0.034); let kk = b2(bx_ * RN - 0.006 * if ki & 1 == 0 { 1.0 } else { -1.0 }, kz, 0.012, 0.018); let bor = ss(0.004, 0.0, key) * (1.0 - ss(0.004, 0.0, kk)); let lines = ss(0.012, 0.006, (x - 0.775).abs()).max(ss(0.012, 0.006, (x - 0.965).abs()));
                c = c.lerp(gold * 0.8, (motif * 0.75).max(bor).max(lines)); let _ = k;
                // потёртость по середине и у порога
                let wo = ss(0.40, 0.68, fbm(v(p.x * 3.4, 2.0, p.z * 1.3), 5) + 0.17 * ss(0.62, 0.05, x) - 0.05) * ss(0.95, 0.65, x) ; c = c.lerp(rgb(0x6b4a34) * (0.7 + 0.5 * noise(v(p.x * 25.0, 0., p.z * 90.0))), wo * 0.68); let st = ss(0.58, 0.64, fbm(p * 1.7 + vs(11.0), 3)); let (bi, be) = ring(p.x - 0.12, (p.z + 3.75) * 0.72, 0.30, 4.0); c = c.lerp(rgb(0x1c0605), bi * 0.72).lerp(rgb(0x120404), be * 0.5); let hol = ss(0.90, 0.93, noise(v(p.x * 9.0, 4.0, p.z * 9.0))); c = c * (1.0 - 0.7 * hol) * (1.0 - 0.5 * st) * (0.60 + 0.62 * g) * fz; let (e2, la) = glare(p, (noise(p * 9.0) - 0.5) * 0.05, (noise(p * 9.0 + vs(7.0)) - 0.5) * 0.08, so * 0.55 * fz, 0.035, 0.085, &self.s); Mat::new(c * (1.0 - 0.45 * so) * 1.25).spec(so * 1.6, 0.12).emis(e2, la) }
            3 => Mat::new(rgb(0x5a5238) * 0.6),
            4 => { let s = p.z + sd; if p.x.abs() > W + 0.02 { return Mat::new(rgb(0x2a1408)); } let (u, k) = rep(s, 0.40); let y = p.y + if k & 1 == 0 { 0.0 } else { 0.29 }; let (w, _) = rep(y, 0.58); let me = l2(u * 1.35, w * 0.86); let an = w.atan2(u); let d1 = me - 0.135 - 0.030 * (an * 4.0).cos() - 0.012 * (an * 12.0).cos(); let d2 = me - 0.060 - 0.020 * (an * 6.0).cos(); let og = (u.abs() / 0.2 + 0.0) - (0.5 + 0.44 * (w * 6.2832 / 0.58).cos()); let mo = (ss(0.006, -0.004, d1) * (1.0 - ss(0.004, -0.004, (d1 + 0.022).abs() - 0.006)) * (1.0 - ss(0.0, 0.008, -d2) * ss(0.0, 0.01, me - 0.02))).max(ss(0.09, 0.03, og.abs()) * 0.8);
                let mut c = rgb(0x857b4c).lerp(rgb(0x4b472a), mo) * (0.78 + 0.35 * g); let sea = ss(0.006, 0.002, (rep(s + 0.2, 0.8).0).abs()); c = c * (1.0 - 0.35 * sea);
                let st = drips(s, p.y, 2.5, 2.0 + sd); let (ri, re) = ring(p.z + if left { 5.1 } else { 3.3 }, p.y - if left { 2.0 } else { 2.3 }, 0.55, 2.0 + sd); c = c.lerp(rgb(0x3e2a14), st * 0.55).lerp(rgb(0x4a3118), ri * 0.45).lerp(rgb(0x24160a), re * 0.6); let mold = ss(0.50, 0.70, fbm(p * 5.0 + vs(2.0), 4)) * ss(1.35, 2.4, p.y); c = c.lerp(rgb(0x14160f), mold * 0.75); let damp = ss(0.50, 0.66, fbm(v(p.x, p.y * 0.8, p.z * 1.3) + vs(41.0 + sd), 4)); c = c.lerp(rgb(0x3a3018), damp * 0.45);
                // голая штукатурка под отклеенной полосой + рваные места
                let to = b2(p.z + 3.51, p.y - 2.20, 0.13, 0.20) + 0.05 * (fbm(p * 9.0, 3) - 0.5); let to2 = 0.625 - fbm(p * 1.7 + vs(31.0 + sd), 4); let t = if left { ss(0.004, -0.004, to) } else { 0.0 }.max(ss(0.006, -0.002, to2)); let rim = ss(0.02, 0.004, to2.abs()) * (1.0 - t); c = c.lerp(rgb(0xa39678), rim * 0.6).lerp(rgb(0x857c68) * (0.55 + 0.6 * f) * (0.7 + 0.5 * g), t); Mat::new(c * 1.15) }
            5 => { let h = wood(p.z, p.y, (p.z * 0.6).floor() + sd); Mat::new(rgb(0x7e3e1c).lerp(rgb(0x2e1408), h) * (0.75 + 0.5 * g) * (1.0 - 0.4 * ss(0.3, 0.0, p.y))).spec(0.6, 0.26) }
            6 | 13 => { let h = wood(p.z * 0.5 + p.x, p.y + p.z * 0.4, 3.0); Mat::new(rgb(0x6e3515).lerp(rgb(0x2a1108), h) * (0.80 + 0.5 * g)).spec(0.6, 0.24) }
            7 => { let t = h3(((p.z - SZ) / 0.41).round() as i32, 3, left as i32); let h = wood(p.z, p.y, t * 17.0); let (t2, _) = rep(p.z - SZ, 0.41); let gr = ss(0.022, 0.008, b2(t2, p.y - 0.50, 0.145, 0.27).abs()); let sc = ss(0.66, 0.70, fbm(p * 4.0, 4)); Mat::new(rgb(0x86461f).lerp(rgb(0x35160a), h) * (0.80 + 0.35 * t) * (0.7 + 0.5 * g) * (1.0 - 0.55 * gr) * (1.0 - 0.4 * ss(0.3, 0.0, p.y)) + rgb(0x6a5a48) * 0.25 * sc).spec(0.55, 0.26) }
            8 => { let e = ss(0.58, 0.66, fbm(p * 5.0, 3)); Mat::new(rgb(0x9d9272).lerp(rgb(0x4a3a24), e * 0.7) * (0.65 + 0.5 * g)) }
            9 => { let t = ss(0.45, 0.7, fbm(p * 14.0, 3)); Mat::new(rgb(0xa47a34).lerp(rgb(0x3d2a12), t * 0.8)).spec(0.95, 0.22) }
            10 => { let cr = cracks(v(p.x, 0.0, p.z), 1.2, 0.022); let (i, e) = ring(p.x - 0.5, p.z + 3.35, 0.42, 1.0); let (i2, e2) = ring(p.x + 0.55, p.z + 5.3, 0.36, 7.0); let mut c = rgb(0x9c9170) * (0.6 + 0.6 * g) * (1.0 - 0.6 * cr); c = c.lerp(rgb(0x3a2814), i.max(i2) * 0.5).lerp(rgb(0x1e1208), e.max(e2) * 0.7); let mo = ss(0.55, 0.7, fbm(p * 5.0 + vs(1.0), 4)) * (i.max(i2)); Mat::new(c.lerp(rgb(0x0e0f0a), mo * 0.7)) }
            12 => { let back = n.y < -0.1 || n.x > 0.3; Mat::new(if back { rgb(0x9c8f70) } else { rgb(0x7f7648) } * (0.65 + 0.4 * g)) }
            14 => Mat::new(rgb(0x120f0e)).spec(0.9, 0.18), 15 => Mat::new(rgb(0xb8ad92)).spec(0.4, 0.3), 16 => Mat::new(rgb(0x2c4a50)).spec(0.8, 0.15), 17 => Mat::new(rgb(0x3d3a1c)), 18 => Mat::new(rgb(0x5a2a1c).lerp(rgb(0x3a2a18), f)),
            19 => { let e = v(0.0, p.y - 1.62, p.z + 5.60).rotx(0.16); let h = e.y + 0.05 * noise(v(e.z * 14.0, 0., 0.)); let sky = rgb(0x8a8358).lerp(rgb(0x4e553e), ss(-0.05, 0.2, h)); let c = if h < -0.02 { rgb(0x23291a) } else { sky }; Mat::new(c * (0.7 + 0.5 * f)).spec(0.5, 0.2) }
            20 => { let bt = if n.z > 0.4 { let (a, i) = rep(p.x + p.y * 0.5, 0.11); let (b, _) = rep(p.y - p.x * 0.5 + if i & 1 == 0 { 0.0 } else { 0.05 }, 0.11); ss(0.018, 0.006, l2(a, b)) } else { 0.0 }; let wo = ss(0.5, 0.7, fbm(p * 7.0, 3)); Mat::new(rgb(0x6a1c15).lerp(rgb(0x4a2a1c), wo * 0.5) * (0.65 + 0.6 * g) * (1.0 - 0.6 * bt)) }
            21 => Mat::new(if p.y > 0.06 && p.y < 0.13 { rgb(0xb0a27c) } else { rgb(0x16281a) }).spec(0.9, 0.12), 22 => Mat::new(rgb(0x5a5a50)).spec(0.9, 0.1), 23 => Mat::new(rgb(0x1c100a) * (0.8 + 0.6 * f)).spec(0.7, 0.28),
            30..=33 => { let zc = [-2.66f32, -4.27, 0.0, -7.57][(m - 30) as usize]; let _ = zc; let i = (m - 30) as usize; let q = v(p.x.abs() - (W - 0.125), p.y - 2.02, 0.0); let s = if left { ["13", "15", "", "17"][i] } else { ["14", "16", "", "18"][i] }; let q = v(if left { -q.x } else { q.x }, q.y, 0.0); let _ = &q; let t = txt(s, 0.5 + (if left { -q.x } else { q.x }) * if left { -1.0 } else { 1.0 } / 0.105, 0.5 - q.y / 0.098); let bd = ss(0.005, 0.002, (l2(q.x, q.y * 1.25) - 0.091).abs()); Mat::new(rgb(0xb8a878).lerp(rgb(0x160e08), t.max(bd)) * (0.75 + 0.4 * g)).spec(0.5, 0.25) }
            40 => { let e = l2(p.x, p.z + 4.65) / 0.165; let bug = ss(0.62, 0.72, noise(p * 38.0)); Mat::new(vs(0.6)).emis((v(1.0, 0.58, 0.25) * mix(26.0, 3.6, ss(0.1, 1.0, e))) * (1.0 - bug * 0.6), 0) }
            41 => Mat::new(rgb(0x8c8468) * (0.6 + 0.5 * g)).spec(0.6, 0.2),
            42 => { let k = ((p.z - SZ) / PZ).round(); let y = p.y - 1.72 - 0.055; let a = (0.6 + 0.9 * ss(0.075, -0.06, y)) * [1.0, 0.9, 0.7, 0.5, 0.3][(-k).clamp(0.0, 4.0) as usize]; if n.y.abs() > 0.8 { Mat::new(vs(0.6)).emis(v(1.0, 0.52, 0.19) * 56.0 * a, 1) } else { let ri = 1.0 - 0.35 * ss(0.3, 0.8, ((p.z - SZ - k * PZ).atan2(p.x.abs() - W + 0.14) * 9.0).sin()); let _ = warm; Mat::new(vs(0.6)).emis(v(3.4, 1.75, 0.60) * a * ri, 1) } }
            43 => Mat::new(rgb(0x6e6040) * (0.6 + 0.5 * g)),
            45 => { let (u, _) = rep(p.x + 0.21, 0.42); let fr = u.abs() < 0.022 || (p.y - 1.75).abs() < 0.02 || p.x.abs() > 0.39 || (p.y - 1.5).abs() > 0.59; if fr { Mat::new(rgb(0x20180f)) } else { Mat::new(vs(0.1)).emis(v(0.34, 0.46, 0.60) * (0.5 + 0.7 * ss(0.9, 2.1, p.y)), 2) } }
            _ => Mat::new(vs(0.1)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { match m {
        1 => { let l = v(noise(p * 4.0) - 0.5, 0.0, noise(p * 4.0 + vs(7.0)) - 0.5); micro(p, 0.019, 0.072) + l * 0.011 }
        2 => { let so = Self::soaked(p); micro(p, 0.03, 0.09) * so + rough3(p, n, 90.0) * 0.5 * (1.0 - so) + rough3(p, n, 9.0) * 0.12 } 4 | 10 => rough3(p, n, 24.0) * 0.16, 5 | 6 | 7 | 13 => rough3(p, n, 55.0) * 0.06, 9 => rough3(p, n, 30.0) * 0.08, 20 => rough3(p, n, 18.0) * 0.25, _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.055).exp() }
}
fn main() {
    let dn = v(0., -1., 0.); let up = v(0., 1., 0.); let mut l = vec![]; let warm = v(1.0, 0.66, 0.32);
    l.push(Light { c: v(0.0, H - 0.115, -4.65), u: v(0.12, 0., 0.), w: v(0., 0., 0.12), n: dn, col: v(1.0, 0.74, 0.42) * 120.0, layer: 0 });
    for k in 0..4 { for sd in [-1.0f32, 1.0] { if dead(sd, k) { continue; } let c = v(sd * (W - 0.14), 1.775, SZ - PZ * k as f32); let e = [1.0f32, 0.9, 0.6, 0.35][k as usize];
        l.push(Light { c: c + v(0., 0.085, 0.), u: v(0.05, 0., 0.), w: v(0., 0., 0.05), n: up, col: warm * 300.0 * e, layer: 1 }); if k < 2 { l.push(Light { c: c - v(0., 0.085, 0.), u: v(0.08, 0., 0.), w: v(0., 0., 0.08), n: dn, col: warm * 120.0 * e, layer: 1 }); } } }
    let mut s = vec![Glare { c: v(0.0, H - 0.09, -4.65), hx: 0.12, hz: 0.12, col: v(1.0, 0.55, 0.22) * 0.55, layer: 0 }, Glare { c: v(0.0, 1.5, -19.5), hx: 0.35, hz: 0.1, col: v(0.30, 0.42, 0.55) * 0.30, layer: 2 }];
    for k in 0..4 { for sd in [-1.0f32, 1.0] { if !dead(sd, k) { s.push(Glare { c: v(sd * (W - 0.14), 1.70, SZ - PZ * k as f32), hx: 0.075, hz: 0.07, col: v(1.0, 0.50, 0.17) * [0.72, 0.60, 0.40, 0.2][k as usize], layer: 1 }); } } }
    // полоска света из-под двери (две тени от ног) и окно в торце
    for (z, h) in [(SZ + 0.80 + 0.32, 0.09f32), (SZ + 0.80 - 0.02, 0.09), (SZ + 0.80 - 0.34, 0.08)] { l.push(Light { c: v(-W - 0.02, 0.018, z), u: v(0., 0., h), w: v(0., 0.012, 0.), n: v(1.0, 0.0, 0.0), col: v(1.0, 0.86, 0.5) * 60.0, layer: 2 }); }
    l.push(Light { c: v(0., 1.5, -19.4), u: v(0.4, 0., 0.), w: v(0., 0.6, 0.), n: v(0., -0.1, 1.0).norm(), col: v(1.6, 2.2, 2.9), layer: 2 });
    l.push(Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(8.5, 7.3, 5.4), layer: 3 });
    run_world("hotel", &T { l, s }, CORR);
}
