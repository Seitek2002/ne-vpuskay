//! Больничный этаж: зелёная масляная краска до середины, облезлая побелка, плитка с лужами, кресло-каталка, холодные лампы.
use art::prelude::*;
#[path = "../shared/worldkit.rs"] mod kit;
use kit::*;
struct T { l: Vec<Light>, s: Vec<Glare> }
const W: f32 = 1.35; const H: f32 = 2.75; const PL: f32 = 1.42;
/// двери: сторона, центр z
const DOORS: [(f32, f32); 7] = [(1.0, -3.36), (-1.0, -6.0), (1.0, -7.75), (-1.0, -9.4), (1.0, -11.2), (-1.0, -13.0), (1.0, -14.8)];
/// лампы: центр z, яркость, слой
const LAMPS: [(f32, f32, usize); 4] = [(-4.75, 1.0, 0), (-7.95, 0.95, 1), (-11.3, 0.75, 1), (-15.6, 0.30, 1)];
const PUD: [(f32, f32, f32, f32); 6] = [(0.72, -2.45, 0.62, 0.62), (-0.35, -2.95, 0.55, 0.60), (0.45, -4.3, 0.55, 0.8), (-0.75, -5.2, 0.45, 1.0), (0.1, -6.9, 0.8, 1.2), (0.2, -10.5, 0.9, 2.0)];
fn wet(p: V3) -> f32 { ss(0.0, 0.05, puddles(p, &PUD)) }
fn broken(ix: i32, iz: i32) -> bool { h3(ix, iz, 21) > 0.94 && ix.abs() > 1 }
impl T {
    /// колесо с осью вдоль x: r — радиус, t — толщина обода
    fn wheel(q: V3, r: f32, t: f32, n: f32) -> f32 { let rr = l2(q.y, q.z); let tor = l2(rr - r, q.x) - t; let a = q.z.atan2(q.y); let st = 6.28318 / n; let da = a - (a / st).round() * st; let sp = l2(rr * da.sin(), q.x).max(rr - r) - 0.0036; let hub = ext(rr - 0.026, q.x.abs() - 0.024); tor.min(sp).min(hub) }
    fn chair(p: V3, r: &mut D) { let e = (p - v(-1.02, 0.0, -3.42)).roty(-0.30); if e.len() > 1.6 { r.add(e.len() - 1.15, 20); return; } let q = e.mx();
        r.add(Self::wheel(q - v(0.245, 0.295, -0.08), 0.28, 0.013, 14.0), 21); r.add(l2(l2(e.y - 0.295, e.z + 0.08) - 0.235, q.x - 0.272) - 0.007, 20);
        r.add(Self::wheel((q - v(0.185, 0.075, 0.30)).roty(0.4), 0.062, 0.014, 5.0), 21); r.add(cap(q, v(0.185, 0.10, 0.30), v(0.20, 0.30, 0.22), 0.011), 20);
        // рама
        r.add(cap(q, v(0.205, 0.46, 0.21), v(0.205, 0.46, -0.20), 0.013), 20); r.add(cap(q, v(0.205, 0.30, 0.21), v(0.205, 0.30, -0.18), 0.012), 20); r.add(cap(q, v(0.205, 0.68, 0.18), v(0.205, 0.30, 0.21), 0.012), 20); r.add(cap(q, v(0.205, 0.26, -0.19), v(0.205, 0.98, -0.26), 0.013), 20); r.add(cap(q, v(0.205, 0.98, -0.26), v(0.205, 1.0, -0.38), 0.017), 22);
        r.add(cap(q, v(0.205, 0.68, 0.18), v(0.205, 0.68, -0.21), 0.012), 20); r.add(bx(q, v(0.207, 0.705, 0.0), v(0.028, 0.016, 0.15), 0.012), 23); r.add(cap(e, v(-0.2, 0.46, 0.0), v(0.2, 0.28, 0.02), 0.009).min(cap(e, v(0.2, 0.46, 0.0), v(-0.2, 0.28, 0.02), 0.009)), 20);
        // сиденье и спинка с провисом
        let sg = 0.030 * (1.0 - (e.x / 0.2) * (e.x / 0.2)).max(0.0); r.add(bx(v(e.x, e.y + sg, e.z), v(0.0, 0.475, 0.01), v(0.195, 0.010, 0.20), 0.008) * 0.9, 23); let b = v(e.x, e.y, e.z + 0.215 + 0.10 * (e.y - 0.46)); r.add(bx(v(b.x, b.y, b.z + sg), v(0.0, 0.76, 0.0), v(0.195, 0.19, 0.010), 0.008) * 0.9, 23);
        // подножки
        r.add(cap(q, v(0.185, 0.45, 0.22), v(0.165, 0.13, 0.38), 0.011), 20); r.add(bx((q - v(0.095, 0.115, 0.42)).rotx(0.25), vs(0.0), v(0.075, 0.007, 0.065), 0.004), 20);
        // ремни
        r.add(ext(l2(e.x - 0.207, e.y - 0.70) - 0.043, (e.z - 0.08).abs() - 0.016), 24); r.add(bez(e, v(0.24, 0.70, 0.08), v(0.27, 0.62, 0.10), v(0.255, 0.45, 0.10), 0.009, 0.009), 24); r.add(bez(e, v(-0.20, 0.72, 0.08), v(-0.15, 0.60, 0.13), v(-0.16, 0.40, 0.12), 0.010, 0.010), 24); r.add(bx(e, v(-0.16, 0.385, 0.12), v(0.018, 0.022, 0.004), 0.003), 20); }
    fn gurney(p: V3, r: &mut D) { let e = p - v(1.055, 0.0, -5.30); if e.x < -0.6 || e.z.abs() > 1.5 { r.add((v((-e.x - 0.35).max(0.0), (e.y - 1.2).max(0.0), (e.z.abs() - 1.05).max(0.0))).len().max(0.05), 25); return; } let q = v(e.x.abs(), e.y, e.z.abs());
        r.add(Self::wheel(q - v(0.20, 0.085, 0.78), 0.070, 0.016, 5.0), 21); r.add(cap(q, v(0.20, 0.10, 0.78), v(0.20, 0.72, 0.78), 0.014), 20); r.add(cap(q, v(0.20, 0.30, 0.78), v(0.20, 0.30, -0.1), 0.012), 20); r.add(cap(q, v(0.0, 0.30, 0.78), v(0.20, 0.30, 0.78), 0.012), 20); r.add(cap(q, v(0.235, 0.74, 0.92), v(0.235, 0.74, -0.1), 0.015), 20); r.add(cap(q, v(0.0, 0.74, 0.92), v(0.235, 0.74, 0.92), 0.015), 20); r.add(bx(e, v(0.0, 0.775, 0.0), v(0.225, 0.035, 0.91), 0.02), 26);
        // тело под простынёй: ступни к зрителю
        let mut b = ell(e, v(0.0, 0.88, -0.35), v(0.19, 0.12, 0.33)); b = smin(b, ell(e, v(0.0, 0.92, -0.80), v(0.085, 0.10, 0.11)), 0.10); b = smin(b, ell(e, v(0.0, 0.86, 0.02), v(0.17, 0.10, 0.22)), 0.10); for s in [-1.0f32, 1.0] { b = smin(b, cone(e, v(0.075 * s, 0.86, 0.05), v(0.075 * s, 0.84, 0.70), 0.075, 0.045), 0.05); b = smin(b, ell(e, v(0.085 * s, 0.90, 0.745), v(0.040, 0.10, 0.06)), 0.04); }
        let fo = 0.010 * (e.z * 38.0 + 3.0 * noise(v(e.z * 5.0, e.y * 3.0, 0.0))).sin() * ss(0.86, 0.60, e.y) + 0.014 * (ridge(v(e.x * 5.0, 1.0, e.z * 6.0), 2) - 0.5) * ss(0.78, 0.86, e.y);
        let hang = 0.44 + 0.10 * noise(v(e.z * 2.2, 0.0, 3.0)) + 0.05 * (e.z * 4.0).sin(); let dr = bx(v(e.x, e.y, e.z), v(0.0, (hang + 0.83) * 0.5, -0.10), v(0.252, (0.83 - hang) * 0.5, 0.83), 0.03); let sh = smin(b - 0.012, dr, 0.07).max(-bx(e, v(0.0, 0.40, 0.0), v(0.236, 0.35, 1.2), 0.0)).max(e.z - 0.725) + fo; r.add(sh * 0.75, 25);
        for s in [-1.0f32, 1.0] { let f = e - v(0.085 * s, 0.875, 0.755); r.add(smin(ell(f, v(0.0, 0.045, 0.0), v(0.034, 0.075, 0.028)), ell(f, v(0.0, -0.035, -0.01), v(0.028, 0.035, 0.034)), 0.03), 27); for i in 0..5 { let x = (i as f32 - 2.0) * 0.0135; r.add(sph(f, v(x - 0.002 * s, 0.112 - 0.10 * (x * s + 0.027), 0.006), 0.0105 - 0.0012 * i as f32), 27); } } r.add(bx((e - v(-0.075, 0.90, 0.80)).rotz(0.25), vs(0.0), v(0.030, 0.046, 0.002), 0.001), 28); r.add(cap(e, v(-0.075, 0.94, 0.80), v(-0.085, 0.985, 0.775), 0.003), 28); }
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let q = p.mx(); let b = W - q.x; let sd = if p.x < 0.0 { -1.0f32 } else { 1.0 };
        // пол: выбитые плитки
        let mut fl = p.y; if p.y < 0.1 { let (u, ix) = rep(p.x, 0.2); let (w, iz) = rep(z, 0.2); if broken(ix, iz) { fl = p.y - (-0.012f32).max(0.0) + 0.012 * ss(0.0, 0.012, (0.1 - u.abs()).min(0.1 - w.abs())); } } r.add(fl, 1); r.add(z + 27.0, 3);
        // стены с нишами дверей
        if b < 0.5 { let mut wl = b; let mut near = 9.0f32; for d in DOORS { if d.0 != sd { continue; } let s = z - d.1; if s.abs() > 1.2 { near = near.min(s.abs() - 0.8); continue; } let op = b2(s, p.y - 1.0, 0.56, 1.10); wl = wl.max(-ext(op, b.abs() - 0.08)); r.add(ext(b2(s, p.y - 1.0, 0.64, 1.18).max(-op), b.abs() - 0.022), 5);
                let k = s.abs() - 0.28; let g = 0.010 * ss(0.012, 0.004, b2(k, p.y - 0.60, 0.19, 0.30).abs()); let win = l2(k, p.y - 1.50); let lf = ext(b2(k, p.y - 1.045, 0.274, 1.04), (q.x - W - 0.055).abs() - 0.020 + g).max(-(win - 0.125)); r.add(lf * 0.9, 4); r.add(l2(win - 0.132, q.x - W - 0.036) - 0.016, 6); r.add(ext(win - 0.13, (q.x - W - 0.055).abs() - 0.004), 7); r.add(bx(v(q.x, p.y, k), v(W + 0.033, 0.16, 0.0), v(0.003, 0.12, 0.25), 0.001), 6); r.add(cap(v(q.x, p.y, s.abs()), v(W + 0.005, 0.94, 0.10), v(W + 0.005, 1.18, 0.10), 0.010), 6); }
            r.add(wl, 3); let _ = near; let mut o = 9.0f32; for d in DOORS { if d.0 == sd { o = o.min(b2(z - d.1, p.y - 1.0, 0.64, 1.18)); } } r.add(ext(p.y.abs().max(0.0) - 0.10, (b.abs() - 0.012).max(-o)), 8); r.add(ext(((p.y - PL).abs() - 0.018).max(-o), b.abs() - 0.003) * 0.9, 9);
        } else { r.add(b - 0.03, 3); }
        // потолок, балки, трубы
        r.add(H - p.y, 2); let (zz, _) = rep(z + 6.35, 3.3); r.add(bx(v(p.x, p.y, zz), v(0.0, H, 0.0), v(W, 0.10, 0.10), 0.012), 2); r.add(l2(p.x + 1.265, p.y - 2.56) - 0.038 - if zz.abs() < 0.02 { 0.012 } else { 0.0 }, 10); r.add(l2(p.x + 1.29, p.y - 2.46) - 0.018, 10); r.add(l2(p.x - 1.30 , p.y - 2.62 - 0.012 * (z * 2.1).sin()) - 0.012, 11);
        { let e = p - v(-1.28, 0.0, -4.62); r.add(l2(e.x, e.z).max(e.y - 2.5) - 0.030, 10); r.add(l2(e.x, e.z - 0.13).max(e.y - 2.46) - 0.018, 10); let (yy, _) = rep(p.y, 0.9); r.add(cyl(v(e.x, yy, e.z), vs(0.0), 0.036, 0.022), 10); }
        // лампы
        for (i, l) in LAMPS.iter().enumerate() { let e = v(p.x, p.y - (H - 0.055), z - l.0); if e.z.abs() > 1.2 || e.y < -0.7 { r.add(l2((e.z.abs() - 0.64).max(0.0), (-e.y - 0.1).max(0.0)).max(0.1), 12); continue; } r.add(bx(e, v(0.0, 0.026, 0.0), v(0.115, 0.028, 0.63), 0.008), 12); r.add(bx(v(e.x, e.y, e.z.abs()), v(0.0, -0.012, 0.615), v(0.10, 0.030, 0.014), 0.004), 12); r.add(cap(v(e.x.abs(), e.y, e.z), v(0.055, -0.022, -0.595), v(0.055, -0.022, 0.595), 0.019), 30 + i as u32); }
        // сорванный светильник висит на проводе
        { let e = p - v(-0.55, H - 0.02, -6.75); if e.len() >= 1.6 { r.add(e.len() - 1.25, 99); } else { let a = e.rotx(-0.33); r.add(bx(a, v(0.0, -0.03, 0.60), v(0.10, 0.026, 0.60), 0.008), 12); r.add(cap(v(a.x.abs(), a.y, a.z), v(0.05, -0.075, 0.04), v(0.05, -0.075, 1.15), 0.017), 13); r.add(bez(e, v(0.0, 0.0, 1.2), v(0.08, -0.25, 1.35), v(0.0, -0.40, 1.12), 0.007, 0.007), 11); } }
        // красное табло
        { let e = p - v(1.10, 2.28, -4.22); if e.len() >= 0.7 { r.add(e.len() - 0.35, 99); } else { r.add(bx(e, vs(0.0), v(0.235, 0.095, 0.035), 0.008), 40); } }
        // эмалевая табличка
        { let e = p - v(-1.17, 2.06, -2.92); if e.len() >= 0.6 { r.add(e.len() - 0.25, 99); } else { r.add(bx(e, vs(0.0), v(0.165, 0.085, 0.006), 0.004), 41); r.add(bx(e, v(0.0, 0.094, 0.0), v(0.18, 0.007, 0.009), 0.002), 20); } }
        Self::chair(p, &mut r); Self::gurney(p, &mut r);
        // капельница
        { let e = p - v(-1.16, 0.0, -4.05); if e.len() < 2.4 { r.add(cap(e, v(0.0, 0.10, 0.0), v(0.0, 1.95, 0.0), 0.010), 20); let a = e.z.atan2(e.x); let st = 6.28318 / 5.0; let da = a - ((a / st - 0.3).round() + 0.3) * st; let rr = l2(e.x, e.z); let f = v(rr * da.cos(), e.y, rr * da.sin()); r.add(cap(f, v(0.0, 0.12, 0.0), v(0.19, 0.05, 0.0), 0.011), 20); r.add(sph(f, v(0.19, 0.028, 0.0), 0.026), 22); r.add(cap(e, v(-0.12, 1.93, 0.02), v(0.12, 1.93, 0.02), 0.007), 20); r.add(bx(e, v(0.115, 1.74, 0.02), v(0.062, 0.125, 0.020), 0.018), 29); r.add(cap(e, v(0.115, 1.865, 0.02), v(0.115, 1.93, 0.02), 0.005), 20); r.add(bez(e, v(0.115, 1.62, 0.02), v(0.16, 0.95, 0.10), v(0.30, 0.72, 0.50), 0.006, 0.006), 19); } else { r.add(e.len() - 2.1, 20); } }
        // куски осыпавшейся штукатурки
        if p.y < 0.2 && q.x > 0.7 { let (w, iz) = rep(z, 0.26); let hh = h3(iz, sd as i32, 3); if hh > 0.35 { let s = 0.018 + 0.040 * h3(iz, sd as i32, 5); let e = (v(q.x - (1.22 - 0.22 * h3(iz, sd as i32, 9)), p.y - s * 0.2, w)).roty(hh * 20.0); r.add((bx(e, vs(0.0), v(s, s * 0.35, s * 0.7), 0.004) + 0.008 * (noise(p * 60.0) - 0.5)) * 0.8, 14); } }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let g = fbm(p * 2.7, 4); let f = noise(p * 46.0); let sd = if p.x < 0.0 { 0.0 } else { 40.0 };
        match m {
            1 => { let (u, ix) = rep(p.x, 0.2); let (w, iz) = rep(p.z, 0.2); let t = h3(ix, iz, 5); let e = 0.1 - u.abs().max(w.abs()); let (cu, cw) = (0.1 - u.abs(), 0.1 - w.abs()); let dia = cu + cw - 0.050; let gr = ss(0.0050, 0.0022, e).max(ss(0.0045, 0.002, dia.abs() * 0.7)); let wt = wet(p); let br = broken(ix, iz);
                let mut c = if dia < 0.0 { rgb(0x4a2c22) } else { rgb(0x9aa092) } * (0.78 + 0.34 * t) * (0.88 + 0.2 * f); let di = ss(0.45, 0.70, fbm(p * 1.9 + vs(5.0), 4)); c = c * (1.0 - 0.5 * di); let ed = ss(0.50, 0.03, W - p.x.abs()); c = c.lerp(rgb(0x3a3a2e), ed * 0.7 * (0.4 + g)); if !br && t > 0.72 { let cr = cracks(v(p.x, 0.0, p.z), 5.0, 0.03); c = c * (1.0 - 0.7 * cr); }
                // следы колёс каталки
                let xc = 0.98 - 0.55 * ss(-4.3, -2.2, p.z); let tr = ss(0.022, 0.010, ((p.x - xc).abs() - 0.20).abs()) * ss(0.35, 0.6, noise(v(p.x * 6.0, 0.0, p.z * 5.0))) * ss(-4.6, -4.2, p.z); c = c.lerp(rgb(0x35150c), tr * 0.75);
                c = c.lerp(rgb(0x2a2822), gr * 0.85); if br { c = rgb(0x5a5448) * (0.5 + 0.7 * f); } let gl = if br { 0.05 } else { (0.72 - 0.35 * di) * (1.0 - 0.7 * gr) * (0.8 + 0.4 * t).min(1.0) }; let ri = bell(puddles(p, &PUD), -0.03, 0.05); let (e2, la) = glare(p, (h3(ix, iz, 31) - 0.5) * 0.022 * (1.0 - wt) + (noise(p * 5.0) - 0.5) * 0.02, (h3(ix, iz, 33) - 0.5) * 0.03 * (1.0 - wt), mix(gl * (0.8 + 0.4 * f) * 1.1, 1.1, wt), mix(0.030, 0.018, wt), mix(0.080, 0.045, wt), &self.s); Mat::new(c * (1.0 - 0.74 * wt) * (1.0 - 0.45 * ri)).spec(mix(gl * 1.5, 3.2, wt), 0.04).emis(e2, la) }
            2 => { let cr = cracks(v(p.x, p.y, p.z), 1.7, 0.025); let fl = ss(0.560, 0.572, fbm(p * 2.1 + vs(14.0), 5)); let ri = ss(0.535, 0.560, fbm(p * 2.1 + vs(14.0), 5)) * (1.0 - fl); let mut c = rgb(0x9ea69c) * (0.62 + 0.5 * g) * (1.0 - 0.6 * cr); c = c * (1.0 + 0.25 * ri); c = c.lerp(rgb(0x5d564a) * (0.6 + 0.5 * f), fl); let (i, e) = ring(p.x - 0.75, p.z + 3.2, 0.42, 3.0); Mat::new(c.lerp(rgb(0x6a5836), i * 0.5).lerp(rgb(0x3a2a14), e * 0.6)) }
            3 => { if p.x.abs() > W + 0.02 { return Mat::new(rgb(0x3b4a42)); } let hi = p.y > PL; let s = p.z + sd; let ns = fbm(v(p.x * 0.3 + sd, p.y * 1.7, p.z * 1.7), 5); let cr = cracks(p + vs(sd), 1.6, 0.022);
                if hi { let th = 0.545 - 0.05 * ss(1.4, 2.6, p.y); let fl = ss(th, th + 0.012, ns); let ri = ss(th - 0.03, th, ns) * (1.0 - fl); let br = ss(0.62, 0.632, ns); let mut c = rgb(0xa9b0a4) * (0.72 + 0.42 * g) * (0.93 + 0.12 * f); c = c * (1.0 + 0.22 * ri); c = c.lerp(rgb(0x736a5a) * (0.6 + 0.55 * f), fl); let (bw, bj) = rep(p.y, 0.075); let (bu, bi) = rep(p.z + if bj & 1 == 0 { 0.0 } else { 0.125 }, 0.25); let mor = ss(0.030, 0.034, bw.abs()).max(ss(0.115, 0.120, bu.abs())); let bc = rgb(0x664639).lerp(rgb(0x6a6254), mor) * (0.6 + 0.5 * h3(bi, bj, 4)); c = c.lerp(bc, br); let st = drips(s, p.y, 2.75, 4.0 + sd); c = c.lerp(rgb(0x4a4226), st * 0.6) * (1.0 - 0.6 * cr); let mo = ss(0.55, 0.72, fbm(p * 4.0 + vs(sd), 4)) * ss(1.9, 2.7, p.y); Mat::new(c.lerp(rgb(0x171b14), mo * 0.65)) }
                else { let c1 = fbm(v(p.x * 0.3 + sd, p.y * 2.6 + 9.0, p.z * 2.6), 5) + 0.05 * ss(0.5, 0.0, p.y); let ch = ss(0.605, 0.615, c1); let ri = ss(0.585, 0.605, c1) * (1.0 - ch); let old = ss(0.640, 0.650, c1); let lo = ss(0.55, 0.05, p.y + 0.4 * (g - 0.5)); let mut c = rgb(0x4e7153) * (0.70 + 0.45 * g); let sc = ss(0.70, 0.80, noise(v(1.0, p.y * 40.0, p.z * 2.0))) * bell(p.y, 0.78, 0.16); c = c.lerp(rgb(0x20302a), sc * 0.6); c = c * (1.0 + 0.5 * ri); c = c.lerp(rgb(0x8d9486) * (0.7 + 0.4 * f), ch).lerp(rgb(0x70665a) * (0.6 + 0.5 * f), old); let st = drips(s, p.y, PL, 7.0 + sd); c = c.lerp(rgb(0x2c2a18), st * 0.55).lerp(rgb(0x1f2018), lo * 0.65) * (1.0 - 0.5 * cr); Mat::new(c).spec(0.55 * (1.0 - ch) * (1.0 - 0.6 * lo), 0.22) } }
            4 => { let c1 = fbm(v(p.x, p.y * 3.0, p.z * 3.0 + 5.0 + sd), 5); let ch = ss(0.62, 0.63, c1); let lo = ss(0.7, 0.2, p.y); let c = rgb(0xa8ab98) * (0.68 + 0.45 * g) * (1.0 - 0.45 * lo * (0.4 + g)); let ha = bell(p.y, 1.08, 0.30) * bell((p.z - DOORS.iter().find(|d| (p.z - d.1).abs() < 0.7).map(|d| d.1).unwrap_or(0.0)).abs(), 0.10, 0.17); Mat::new(c.lerp(rgb(0x5a4630), ch).lerp(rgb(0x3d3424), ha * 0.55)).spec(0.4 * (1.0 - ch), 0.28) }
            5 => { let c1 = fbm(v(p.x, p.y * 4.0, p.z * 4.0 + sd), 4); let ch = ss(0.60, 0.62, c1); Mat::new((rgb(0x8d9484) * (0.7 + 0.4 * g)).lerp(rgb(0x4e3c28), ch)).spec(0.35, 0.3) }
            6 => { let t = ss(0.5, 0.72, fbm(p * 11.0, 3)); Mat::new(rgb(0x85877f).lerp(rgb(0x5b3a22), t * 0.7) * (0.6 + 0.5 * g)).spec(0.9 * (1.0 - 0.6 * t), 0.2) }
            7 => { let d = DOORS.iter().find(|d| (p.z - d.1).abs() < 0.7).map(|d| d.1).unwrap_or(0.0); let sm = ss(0.5, 0.72, fbm(p * 9.0, 3)); let mut c = rgb(0x7f8a7c) * (0.02 + 0.10 * sm); let near = d > -3.5; if near { let q = v(p.z - d + 0.31, p.y - 1.47, 0.0); let mut h = l2(q.x * 1.1, q.y + 0.02) - 0.034; for i in 0..5 { let a = -0.62 + 0.30 * i as f32; let l = [0.052, 0.082, 0.088, 0.080, 0.062][i as usize]; h = h.min(cap(q, v(a.sin() * 0.03, 0.01, 0.0), v(a.sin() * l, a.cos() * l, 0.0), 0.0085)); } c = c.lerp(rgb(0x93998a) * 0.55, ss(0.004, -0.004, h) * (0.4 + 0.6 * f)); } Mat::new(c).spec(0.85, 0.04) }
            8 => Mat::new(rgb(0x2a3a32) * (0.55 + 0.6 * g)).spec(0.35, 0.35), 9 => Mat::new(rgb(0x1f3a2e) * (0.7 + 0.5 * g)).spec(0.4, 0.3),
            10 => { let r = ss(0.55, 0.68, fbm(p * 6.0, 4)); Mat::new(rgb(0x8f9788).lerp(rgb(0x5e3620), r) * (0.65 + 0.5 * g)).spec(0.4 * (1.0 - 0.7 * r), 0.35) } 11 => Mat::new(rgb(0x191a19)).spec(0.2, 0.5),
            12 => { let r = ss(0.60, 0.70, fbm(p * 7.0, 3)); Mat::new(rgb(0x9a9f98).lerp(rgb(0x5a3a22), r) * (0.7 + 0.4 * g)).spec(0.2, 0.4) } 13 => Mat::new(rgb(0x9aa0a0)).spec(0.6, 0.15), 14 => Mat::new(rgb(0x9a9d92) * (0.5 + 0.6 * f)), 19 => Mat::new(rgb(0x8a9088)).spec(0.6, 0.2),
            20 => { let r = ss(0.56, 0.68, fbm(p * 13.0, 3)); Mat::new(rgb(0xb4b8b4).lerp(rgb(0x5c3218), r * 0.75) * (0.75 + 0.4 * g)).spec(0.95 * (1.0 - 0.6 * r), 0.2) }
            21 => Mat::new(rgb(0x34322e) * (0.7 + 0.6 * f)).spec(0.3, 0.4), 22 => Mat::new(rgb(0x1c1b1a)).spec(0.4, 0.3),
            23 => { let cr = ss(0.62, 0.70, ridge(p * 16.0, 3)); let wo = ss(0.55, 0.62, fbm(p * 8.0, 3)); Mat::new(rgb(0x5a2f1c).lerp(rgb(0x9a8a68), wo * 0.6) * (0.7 + 0.5 * g) * (1.0 - 0.4 * cr)).spec(0.45 * (1.0 - wo), 0.3) } 24 => Mat::new(rgb(0x2e1a10)).spec(0.4, 0.35),
            25 => { let (i, e) = ring(p.z + 5.0, p.y - 0.7, 0.16, 5.0); let s = ss(0.55, 0.75, fbm(p * 5.0, 4)); Mat::new((rgb(0xb9bcae) * (0.75 + 0.3 * g)).lerp(rgb(0x7a6a44), s * 0.45).lerp(rgb(0x5a3a22), i * 0.35 + e * 0.35)) } 26 => Mat::new(rgb(0x3d4a44)).spec(0.3, 0.4), 27 => Mat::new(rgb(0xb6b8ae).lerp(rgb(0x6d7a7c), ss(0.45, 0.8, f) * 0.45)), 28 => Mat::new(rgb(0xe0d4a4)),
            29 => { let lv = p.y < 1.70; Mat::new(if lv { rgb(0x9a7a34) } else { rgb(0xa7ada2) } * (0.8 + 0.3 * f)).spec(0.8, 0.15) }
            30..=33 => { let l = LAMPS[(m - 30) as usize]; let e = (p.z - l.0).abs() / 0.6; let en = 1.0 - 0.75 * ss(0.86, 1.0, e); Mat::new(vs(0.6)).emis(v(0.80, 0.98, 1.0) * 38.0 * en * l.1.max(0.35), l.2) }
            40 => { let q = p - v(1.10, 2.28, -4.22); if q.z > 0.02 && q.x.abs() < 0.222 && q.y.abs() < 0.082 { let t = txt("МОРГ", 0.5 + q.x / 0.385, 0.5 - q.y / 0.125); Mat::new(vs(0.1)).emis(v(0.62, 0.035, 0.02).lerp(v(4.2, 1.5, 0.95), t), 2) } else { Mat::new(rgb(0x2f302c)) } }
            41 => { let q = p - v(-1.17, 2.06, -2.92); let t = txt("ПОСТ", 0.5 + q.x / 0.27, 0.5 - q.y / 0.105); let bd = ss(0.007, 0.004, b2(q.x, q.y, 0.15, 0.072).abs()); let ru = ss(0.10, 0.16, l2(q.x.abs() - 0.0, 0.0) + 0.08 * f); Mat::new(rgb(0xc4c8b8).lerp(rgb(0x14352a), t.max(bd)).lerp(rgb(0x5a3a22), ru * 0.2) * (0.75 + 0.35 * g)).spec(0.5, 0.22) }
            _ => { let _ = n; Mat::new(vs(0.1)) } }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { match m {
        1 => { let wt = wet(p); let (_, ix) = rep(p.x, 0.2); let (_, iz) = rep(p.z, 0.2); let t = v(h3(ix, iz, 31) - 0.5, 0.0, h3(ix, iz, 33) - 0.5) * 0.020; let rp = v(noise(p * 5.0) - 0.5, 0.0, noise(p * 5.0 + vs(7.0)) - 0.5) * 0.020; micro(p, 0.034, 0.085) * (1.0 - wt) + micro(p, 0.006, 0.022) * wt + t * (1.0 - wt) + rp * wt }
        2 | 3 => rough3(p, n, 22.0) * 0.20 + rough3(p, n, 6.0) * 0.10, 4 | 5 => rough3(p, n, 16.0) * 0.08, 10 | 12 => rough3(p, n, 30.0) * 0.1, 23 => rough3(p, n, 22.0) * 0.2, 25 => rough3(p, n, 26.0) * 0.16, _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.058).exp() }
}
fn main() {
    let dn = v(0., -1., 0.); let mut l = vec![]; let cold = v(0.80, 0.98, 1.0);
    for (z, e, la) in LAMPS { l.push(Light { c: v(0.0, H - 0.10, z), u: v(0.09, 0., 0.), w: v(0., 0., 0.59), n: dn, col: cold * 42.0 * e, layer: la }); }
    let mut s: Vec<Glare> = LAMPS.iter().map(|&(z, e, la)| Glare { c: v(0.0, H - 0.08, z), hx: 0.065, hz: 0.55, col: v(0.78, 0.97, 1.0) * 0.62 * e, layer: la }).collect(); s.push(Glare { c: v(1.10, 2.28, -4.18), hx: 0.20, hz: 0.02, col: v(1.0, 0.13, 0.07) * 0.34, layer: 2 });
    l.push(Light { c: v(1.10, 2.28, -4.17), u: v(0.20, 0., 0.), w: v(0., 0.075, 0.), n: v(-0.25, -0.35, 0.90).norm(), col: v(34.0, 3.4, 1.9), layer: 2 });
    l.push(Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(8.5, 7.3, 5.4), layer: 3 });
    run_world("hospital", &T { l, s }, CORR);
}
