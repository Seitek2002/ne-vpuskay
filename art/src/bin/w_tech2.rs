//! Технический этаж, доработка w_tech: бетон с опалубкой, трубы с вентилем, щитовая, бочка, сигнальный фонарь, мокрый пол.
use art::prelude::*;
#[path = "../shared/worldkit.rs"] mod kit;
use kit::*;
struct T { l: Vec<Light>, s: Vec<Glare> }
const W: f32 = 1.27; const H: f32 = 2.6; const LX: f32 = 0.08;
/// лампы: центр z, яркость, слой
const LAMPS: [(f32, f32, usize); 5] = [(-4.55, 1.0, 0), (-7.5, 0.9, 1), (-10.6, 0.7, 1), (-14.4, 0.40, 1), (-19.0, 0.12, 1)];
const PUD: [(f32, f32, f32, f32); 6] = [(0.10, -2.55, 0.62, 0.85), (0.62, -2.05, 0.55, 0.45), (-0.55, -3.9, 0.5, 0.7), (0.15, -4.8, 0.60, 1.2), (0.0, -7.6, 0.8, 1.5), (0.1, -11.5, 0.8, 2.2)];
fn wet(p: V3) -> f32 { ss(0.0, 0.05, puddles(p, &PUD)) }
fn pipe(p: V3, x: f32, y: f32) -> f32 { l2(p.x - x, p.y - y) }
impl T {
    fn valve(p: V3, r: &mut D) { // вертикальная труба с красным вентилем лицом к зрителю
        let e = p - v(-1.10, 0.0, -3.55); if e.len() > 2.9 { r.add(e.len() - 2.6, 5); return; } r.add(l2(e.x, e.z).max(e.y - 2.15) - 0.052, 5); for y in [0.62f32, 1.62] { r.add(cyl(e, v(0.0, y, 0.0), 0.088, 0.016), 4); r.add(cyl(e, v(0.0, y + 0.045, 0.0), 0.088, 0.016), 4); }
        let c = v(0.0, 1.16, 0.0); r.add(smin(sph(e, c, 0.088), cyl(e, c, 0.062, 0.14), 0.04), 4); r.add(cap(e, c, c + v(0.02, 0.0, 0.19), 0.017), 9); let w = e - c - v(0.02, 0.0, 0.18); let w = w.roty(-0.12); let rr = l2(w.x, w.y); r.add(l2(rr - 0.118, w.z) - 0.0135, 21); let a = w.y.atan2(w.x) - 0.4; let st = 6.28318 / 5.0; let da = a - (a / st).round() * st; r.add(l2(rr * da.sin(), w.z).max(rr - 0.115) - 0.010, 21); r.add(sph(w, vs(0.0), 0.026), 21); }
    fn cabinet(p: V3, r: &mut D) { let e = p - v(1.115, 1.12, -3.42); if e.x < -0.9 || e.z.abs() > 1.4 { r.add((e.abs() - v(0.17, 0.75, 0.42)).maxc().max(0.05), 6); return; }
        r.add(bx(e, vs(0.0), v(0.155, 0.62, 0.36), 0.010), 6); r.add(bx(e, v(-0.160, 0.0, 0.0), v(0.012, 0.60, 0.34), 0.006), 6); r.add(bx(e, v(0.0, 0.632, 0.0), v(0.175, 0.014, 0.385), 0.006), 6); let (gy, _) = rep(e.y + 0.40, 0.030); if (e.y + 0.40).abs() < 0.11 { r.cut(bx(v(e.x, gy, e.z), v(-0.02, 0.0, 0.36), v(0.085, 0.007, 0.012), 0.0), 0.003); }
        r.add(bx(e, v(-0.182, -0.02, 0.27), v(0.014, 0.05, 0.012), 0.006), 9);
        for (i, y) in [0.44f32, 0.38].iter().enumerate() { r.add(sph(e, v(-0.075 + 0.055 * i as f32, *y - 0.0 + 0.06 * i as f32, 0.362), 0.013), 24 + i as u32); }
        for i in 0..4 { let x = -0.10 + 0.062 * i as f32; r.add(cyl(e, v(x, 0.98, 0.10 - 0.05 * i as f32), 0.019, 0.36), if i % 2 == 0 { 8 } else { 5 }); r.add(cyl(e, v(x, -0.86, 0.10 - 0.05 * i as f32), 0.019, 0.30), if i == 1 { 5 } else { 8 }); }
        r.add(bez(e, v(-0.10, -0.60, 0.22), v(-0.12, -1.02, 0.36), v(-0.02, -1.09, 0.62), 0.013, 0.013), 8); r.add(bez(e, v(-0.02, -1.09, 0.62), v(0.04, -1.10, 0.80), v(-0.10, -1.09, 0.95), 0.013, 0.013), 8); }
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let q = p.mx(); let b = W - q.x; r.add(p.y, 1); r.add(H - p.y, 2); r.add(z + 27.0, 3);
        let (zz, _) = rep(z + 2.62, 3.0); let wn = if b < 0.12 { 0.012 * (fbm(p * 2.2, 3) - 0.5) + 0.020 * ss(0.60, 0.66, fbm(p * 1.8 + vs(4.0), 4)) } else { 0.0 }; r.add((b + wn) * 0.95, 3);
        // пилястры и балки
        r.add(bx(v(q.x, p.y, zz), v(W, 1.3, 0.0), v(0.125, 1.4, 0.15), 0.012), 3); r.add(bx(v(p.x, p.y, zz), v(0.0, H, 0.0), v(W, 0.12, 0.13), 0.01), 2);
        // трубы: большая в обмотке слева, тонкие, справа
        let (zf, _) = rep(z + 0.4, 1.5); let jo = if zf.abs() < 0.10 { let (f2, _) = rep(zf, 0.056); 0.030 * ss(0.022, 0.018, f2.abs()) * ss(0.055, 0.050, zf.abs()) } else { 0.0 }; let wr = if z < -5.2 || z > -2.9 { 0.012 * ((z * 11.0 + 0.8 * (p.y - 2.1).atan2(p.x + 1.0)).sin().abs()) } else { 0.0 };
        r.add((pipe(p, -1.02, 2.13) - 0.115 - jo - wr) * 0.8, if wr > 0.0 { 22 } else { 4 }); r.add(pipe(p, -1.15, 1.86) - 0.045 - if zf.abs() < 0.02 { 0.014 } else { 0.0 }, 5); r.add(pipe(p, -1.18, 1.75) - 0.026, 4);
        r.add((pipe(p, 1.05, 2.24) - 0.082 - jo * 0.7) * 0.85, 4); r.add(pipe(p, 1.14, 2.06) - 0.048, 5); r.add(pipe(p, 1.19, 1.95) - 0.020, 4); let (zh, _) = rep(z + 1.0, 1.5); if zh.abs() < 0.2 { r.add(bx(v(p.x, p.y, zh), v(-1.12, 1.95, 0.0), v(0.14, 0.016, 0.02), 0.003), 7); r.add(bx(v(p.x, p.y, zh), v(1.12, 2.145, 0.0), v(0.14, 0.012, 0.02), 0.003), 7); r.add(bx(v(p.x, p.y, zh), v(-0.90, 2.36, 0.0), v(0.008, 0.25, 0.015), 0.002), 7); } else { r.add(zh.abs() - 0.15, 7); }
        Self::valve(p, &mut r); Self::cabinet(p, &mut r);
        // кабельный лоток и кабели
        let t = b2(p.x + 0.52, p.y - 2.40, 0.17, 0.045); let inn = b2(p.x + 0.52, p.y - 2.45, 0.158, 0.075); let (rz, _) = rep(z, 0.17); let ru = bx(v(p.x + 0.52, p.y - 2.36, rz), vs(0.0), v(0.165, 0.008, 0.012), 0.002); r.add(smax(t, -inn, 0.004).min(ru), 7); for i in 0..5 { let f = i as f32; r.add((l2(p.x + 0.64 - 0.058 * f - 0.012 * (z * 1.7 + f).sin(), p.y - 2.385 - 0.008 * (z * 1.1 + f * 2.0).sin()) - 0.016) * 0.92, if i == 2 { 23 } else { 8 }); }
        { let e = p - v(-0.45, 2.36, -6.0); if e.len() >= 1.6 { r.add(e.len() - 1.25, 99); } else { r.add(bez(p, v(-0.40, 2.38, -5.0), v(-0.36, 2.10, -6.0), v(-0.50, 2.38, -6.9), 0.015, 0.015), 8); r.add(bez(p, v(-0.52, 2.38, -5.3), v(-0.60, 2.16, -5.8), v(-0.56, 2.38, -6.5), 0.012, 0.012), 23); } }
        // светильники с решёткой
        for (i, l) in LAMPS.iter().enumerate() { let e = p - v(LX, H - 0.15, l.0); if e.len() > 1.0 { r.add(e.len() - 0.5, 7); continue; } r.add(bx(e, v(0., 0.045, 0.), v(0.36, 0.028, 0.095), 0.012), 6); r.add(cap(v(e.x, e.y, e.z.abs()), v(-0.30, 0.0, 0.042), v(0.30, 0.0, 0.042), 0.020), 10 + i as u32); r.add(cap(v(e.x.abs(), e.y, e.z), v(0.20, 0.05, 0.0), v(0.20, 0.16, 0.0), 0.007), 7); let (cx, _) = rep(e.x, 0.118); if e.x.abs() < 0.37 { r.add(l2(l2(e.z, e.y - 0.02) - 0.088, cx).max(e.y - 0.03) - 0.0035, 7); } }
        // сигнальный фонарь
        for (i, c) in [v(1.12, 2.40, -5.02), v(0.0, 2.36, -21.0)].iter().enumerate() { let e = p - *c; if e.len() > 0.6 { r.add(e.len() - 0.3, 20); continue; } let e = if i == 0 { e + v(0.0, 0.62, 0.0) } else { e }; let e = if i == 0 { e } else { e }; r.add(cyl(e, v(0.0, 0.075, 0.0), 0.062, 0.022), 7); r.add(cap(e, v(0.0, 0.03, 0.0), v(0.0, -0.055, 0.0), 0.054), 20); let a = e.z.atan2(e.x); let st = 6.28318 / 6.0; let da = a - (a / st).round() * st; let rr = l2(e.x, e.z); r.add((l2(rr - 0.070, rr * da.sin()).max((e.y + 0.015).abs() - 0.09) - 0.0035).min(l2(rr - 0.070, e.y + 0.05) - 0.0035), 7); }
        r.add(bx(p, v(1.20, 1.88, -5.02), v(0.075, 0.014, 0.03), 0.003), 7);
        // бочка, ведро, ящик
        { let e = p - v(-1.00, 0.0, -5.02); if e.len() >= 1.6 { r.add(e.len() - 1.25, 99); } else { let (yy, _) = rep(e.y - 0.31, 0.27); let ri = 0.010 * ss(0.030, 0.012, yy.abs()) * ss(0.2, 0.25, (e.y - 0.42).abs().max(0.21) ); let _ = ri; let rib = if (e.y - 0.31).abs() < 0.03 || (e.y - 0.58).abs() < 0.03 || (e.y - 0.87).abs() < 0.02 { 0.010 } else { 0.0 }; r.add(((l2(e.x, e.z) - 0.205 - rib).max((e.y - 0.44).abs() - 0.44) * 0.85).max(-(l2(e.x, e.z) - 0.19).max(0.855 - e.y)), 25 + 1); } }
        { let e = p - v(-0.98, 0.0, -2.86); if e.len() >= 0.8 { r.add(e.len() - 0.45, 99); } else { let h = sat(e.y / 0.25); let rr = l2(e.x, e.z) - mix(0.088, 0.120, h); r.add((rr.abs() - 0.004).max((e.y - 0.125).abs() - 0.125) * 0.9, 27); r.add(rr.max((e.y - 0.09).abs() - 0.08), 28); let t = e.rotz(0.0); r.add(bez(t, v(-0.118, 0.24, 0.0), v(-0.02, 0.10, 0.27), v(0.118, 0.24, 0.0), 0.004, 0.004).max(-1.0), 9); } }
        { let e = (p - v(0.99, 0.0, -4.55)).roty(0.25); if e.len() >= 0.8 { r.add(e.len() - 0.45, 99); } else { r.add(bx(e, v(0.0, 0.10, 0.0), v(0.15, 0.095, 0.20), 0.008), 29); r.add(bx(e, v(0.0, 0.205, 0.0), v(0.155, 0.016, 0.205), 0.008), 29); r.add(bez(e, v(0.0, 0.215, 0.09), v(0.0, 0.32, 0.0), v(0.0, 0.215, -0.09), 0.009, 0.009), 9); } }
        // табличка на цепочках
        { let e = p - v(0.62, 2.405, -3.95); if e.len() >= 0.6 { r.add(e.len() - 0.25, 99); } else { r.add(bx(e.rotz(0.05), v(0.0, 0.0, 0.0), v(0.20, 0.085, 0.005), 0.003), 30); r.add(cap(e, v(-0.15, 0.08, 0.0), v(-0.16, 0.20, 0.0), 0.004).min(cap(e, v(0.15, 0.08, 0.0), v(0.16, 0.20, 0.0), 0.004)), 7); } }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let g = fbm(p * 3.1, 4); let s = fbm(v(p.x * 2.0, p.y * 0.6, p.z * 2.0) + vs(7.0), 4); let f = noise(p * 40.0); let sd = if p.x < 0.0 { 0.0 } else { 40.0 };
        match m {
            1 => { let wt = wet(p); let da = ss(-0.45, -0.02, puddles(p, &PUD)); let ri = bell(puddles(p, &PUD), -0.03, 0.05); let cr = cracks(v(p.x, 0.0, p.z), 1.0, 0.016); let jo = ss(0.016, 0.007, (rep(p.z + 1.6, 2.4).0).abs()); let agg = ss(0.70, 0.80, noise(p * 70.0)); let oil = ss(0.60, 0.70, fbm(p * 1.3 + vs(17.0), 4)); let mut c = rgb(0x6f6b60) * (0.58 + 0.6 * g) * (0.82 + 0.3 * f) * (1.0 + 0.25 * agg) * (1.0 - 0.7 * cr) * (1.0 - 0.7 * jo) * (1.0 - 0.5 * oil);
                let (e2, la) = glare(p, (noise(p * 4.5) - 0.5) * 0.04 + (noise(p * 19.0) - 0.5) * 0.03 * (1.0 - wt), (noise(p * 4.5 + vs(7.0)) - 0.5) * 0.06, mix((0.22 + 0.5 * da + 0.3 * oil) * (0.7 + 0.6 * f), 1.1, wt), mix(0.040, 0.026, wt), mix(0.095, 0.060, wt), &self.s);
                // решётка водостока справа
                let (gx, gz) = (p.x - 0.62, rep(p.z, 0.045).0); let gr = b2(gx, 0.0, 0.11, 1.0); if gr < 0.0 { let bar = gz.abs() < 0.011 || gx.abs() > 0.092 || (rep(p.z, 1.0).0).abs() < 0.014; c = if bar { rgb(0x6a5f52).lerp(rgb(0x5a3018), ss(0.45, 0.6, g)) * (0.6 + 0.5 * f) } else { vs(0.004) }; return Mat::new(c).spec(if bar { 1.2 } else { 0.0 }, 0.2); }
                // стёртая жёлтая полоса
                let ye = ss(0.045, 0.038, (p.x + 0.72).abs()) * ss(0.40, 0.56, fbm(p * 7.0, 3)); c = c.lerp(rgb(0x9a7a20) * (0.6 + 0.5 * g), ye * 0.75); let ed = ss(0.45, 0.05, W - p.x.abs()); c = c * (1.0 - 0.5 * ed);
                Mat::new(c * (1.0 - 0.38 * da) * (1.0 - 0.68 * wt) * (1.0 - 0.35 * ri)).spec(mix(0.45 + 0.75 * da + 0.7 * oil, 3.0, wt), mix(0.16, 0.05, wt)).emis(e2, la) }
            2 => { let bo = ss(0.012, 0.004, (rep(p.z, 0.28).0).abs()); let (i, e) = ring(p.x - 0.35, p.z + 3.3, 0.45, 3.0); let ef = ss(0.62, 0.70, fbm(p * 2.2 + vs(9.0), 4)); Mat::new((rgb(0x605d55) * (0.5 + 0.7 * g) * (1.0 - 0.4 * bo)).lerp(rgb(0x3a2a18), i * 0.4 + e * 0.5).lerp(rgb(0x9a988c), ef * 0.4)) }
            3 => { let zz = rep(p.z + 2.62, 3.0).0; let pil = zz.abs() < 0.16 && p.x.abs() < W - 0.01; let ch = ss(0.60, 0.63, fbm(p * 1.8 + vs(4.0), 4)); let bo = ss(0.010, 0.003, (rep(p.y - 0.1, 0.42).0).abs()).max(ss(0.010, 0.004, (rep(p.z, 1.05).0).abs())); let (ty, tz) = (rep(p.y - 0.31, 0.84).0, rep(p.z + 0.52, 1.05).0); let ho = ss(0.022, 0.016, l2(ty, tz)); let low = ss(1.02, 0.86, p.y + 0.24 * (s - 0.5)); let st = drips(p.z + sd, p.y, 2.6, 3.0 + sd); let ef = ss(0.60, 0.72, fbm(v(p.x * 2.0, p.y * 0.8, p.z * 2.0) + vs(21.0 + sd), 4)); let cr = cracks(p + vs(sd), 1.3, 0.022);
                let mut c = rgb(0x9b978a) * (0.62 + 0.55 * g) * (0.88 + 0.2 * f); if !pil { c = c * (1.0 - 0.35 * bo) * (1.0 - 0.8 * ho); } c = c.lerp(rgb(0x4c5548) * (0.7 + 0.5 * g), low * 0.85); c = c.lerp(rgb(0x3c2c1a), st * 0.6).lerp(rgb(0xb0ae9f), ef * 0.35) * (1.0 - 0.6 * cr); c = c.lerp(rgb(0x6d675a) * (0.5 + 0.7 * f), ch * 0.8);
                if !pil && p.x < 0.0 { let u = (-3.10 - p.z) / 2.10; let w = (1.62 - p.y) / 0.32; let t = txt("ЩИТОВАЯ", u, w) * ss(0.30, 0.46, fbm(p * 8.0, 3)); c = c.lerp(rgb(0x1d1a14), t * 0.8); }
                if pil && p.y < 1.25 && p.z > -9.0 { let h = ((p.y + (p.x + p.z).abs() * 0.8) * 5.2).fract(); let wo = ss(0.36, 0.5, fbm(p * 6.0, 3)); c = c.lerp(if h < 0.5 { rgb(0xa9821c) } else { rgb(0x15130f) } * (0.65 + 0.5 * g), wo * 0.9); } Mat::new(c * 1.15).spec(0.25 * low, 0.35) }
            4 => { let r = ss(0.42, 0.62, fbm(p * 6.0, 4)); Mat::new(rgb(0x7d776b).lerp(rgb(0x6a3a20), r) * (0.6 + 0.6 * g)).spec(0.7 * (1.0 - 0.7 * r), 0.35) }
            5 => { let r = ss(0.56, 0.70, fbm(p * 5.0 + vs(3.0), 4)); Mat::new(rgb(0x74806f).lerp(rgb(0x5c3018), r) * (0.55 + 0.6 * g)).spec(0.55 * (1.0 - 0.7 * r), 0.32) }
            6 => { let e = ss(0.58, 0.70, fbm(p * 7.0, 4)); let st = drips(p.z + p.x, p.y, 1.75, 5.0); let mut c = rgb(0x82877c).lerp(rgb(0x55301c), e) * (0.62 + 0.5 * g); c = c.lerp(rgb(0x4a2a16), st * 0.6);
                if n.z > 0.5 && p.x > 0.9 && p.z > -4.0 && p.y < 2.0 { let q = v(p.x - 1.115, p.y - 1.30, 0.0); let tr = (q.x.abs() * 0.866 + q.y * 0.5).max(-q.y) - 0.056; let bd = ss(0.004, 0.0, tr); let inn = ss(0.0, -0.004, tr + 0.012); let bo = cap(q, v(0.012, 0.062, 0.0), v(-0.016, 0.006, 0.0), 0.008).min(cap(q, v(-0.016, 0.006, 0.0), v(0.016, 0.012, 0.0), 0.007)).min(cap(q, v(0.016, 0.012, 0.0), v(-0.010, -0.040, 0.0), 0.007)); c = c.lerp(rgb(0x14120e), bd).lerp(rgb(0xc99a18) * (0.75 + 0.3 * g), inn).lerp(rgb(0x14120e), ss(0.002, -0.002, bo) * inn); let t = txt("380В", 0.5 + q.x / 0.20, 0.5 - (p.y - 1.14) / 0.085); c = c.lerp(rgb(0x16140f), t); } Mat::new(c).spec(0.40 * (1.0 - e), 0.32) }
            7 => Mat::new(rgb(0x4a4844) * (0.6 + 0.6 * g)).spec(0.5, 0.35), 8 => Mat::new(rgb(0x1a1a1b) * (0.8 + 0.5 * f)).spec(0.35, 0.35), 9 => Mat::new(rgb(0x8a857a) * (0.6 + 0.5 * g)).spec(0.8, 0.22),
            10..=14 => { let l = LAMPS[(m - 10) as usize]; let e = (p.x - LX).abs() / 0.3; let en = 1.0 - 0.7 * ss(0.84, 1.0, e); Mat::new(vs(0.7)).emis(v(0.93, 1.0, 0.76) * 36.0 * en * l.1.max(0.3), l.2) }
            20 => { let far = p.z < -15.0; Mat::new(vs(0.4)).emis(v(1.0, 0.24, 0.03) * if far { 14.0 } else { 26.0 }, 2) }
            21 => { let r = ss(0.52, 0.64, fbm(p * 12.0, 3)); Mat::new(rgb(0x9a1c12).lerp(rgb(0x4a2414), r * 0.8) * (0.75 + 0.4 * g)).spec(0.7, 0.25) }
            22 => { let h = ss(0.60, 0.68, fbm(p * 4.0, 4)); Mat::new(rgb(0x8f8a78).lerp(rgb(0x4a3a22), h) * (0.55 + 0.6 * g)).spec(0.15, 0.5) } 23 => Mat::new(rgb(0x6a1f16) * (0.8 + 0.5 * f)).spec(0.35, 0.35),
            24 => Mat::new(vs(0.2)).emis(v(3.0, 0.25, 0.10), 2), 25 => Mat::new(vs(0.2)).emis(v(0.2, 2.2, 0.5), 2),
            26 => { let r = ss(0.44, 0.60, fbm(p * 5.0, 4)); let ba = (p.y - 0.445).abs() < 0.085; let c = if ba { rgb(0xb0a888) } else { rgb(0x2f5560) }; Mat::new(c.lerp(rgb(0x6a3418), r) * (0.6 + 0.6 * g)).spec(0.55 * (1.0 - 0.7 * r), 0.3) }
            27 => Mat::new(rgb(0x8d9290).lerp(rgb(0x5a3a22), ss(0.55, 0.7, fbm(p * 14.0, 3))) * (0.65 + 0.5 * g)).spec(0.8, 0.25), 28 => Mat::new(rgb(0x14120d)).spec(2.2, 0.03), 29 => { let r = ss(0.56, 0.66, fbm(p * 11.0, 3)); Mat::new(rgb(0x35503a).lerp(rgb(0x5a3018), r) * (0.7 + 0.5 * g)).spec(0.5, 0.3) }
            30 => { let q = (p - v(0.62, 2.405, -3.95)).rotz(0.05); let t = txt("СТОЙ", 0.5 + q.x / 0.335, 0.5 - q.y / 0.108); let bd = ss(0.008, 0.004, b2(q.x, q.y, 0.187, 0.073).abs()); let r = ss(0.58, 0.68, fbm(p * 14.0, 3)); Mat::new(rgb(0xc8a42a).lerp(rgb(0x15120c), t.max(bd)).lerp(rgb(0x5a3018), r * 0.6) * (0.75 + 0.4 * g)).spec(0.4, 0.3) }
            _ => Mat::new(vs(0.1)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { match m {
        1 => { let wt = wet(p); micro(p, 0.036, 0.090) * (1.0 - wt) + rough3(p, n, 24.0) * 0.10 * (1.0 - wt) + micro(p, 0.011, 0.038) * wt + v(noise(p * 4.5) - 0.5, 0.0, noise(p * 4.5 + vs(7.0)) - 0.5) * 0.022 * wt }
        2 => rough3(p, n, 20.0) * 0.25, 3 => rough3(p, n, 26.0) * 0.30 + rough3(p, n, 8.0) * 0.12, 4 | 26 => rough3(p, n, 26.0) * 0.28, 5 => rough3(p, n, 26.0) * 0.12, 22 => rough3(p, n, 30.0) * 0.4, 6 | 29 => rough3(p, n, 26.0) * 0.08, _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.052).exp() }
}
fn main() {
    let dn = v(0., -1., 0.); let mut l = vec![]; let c = v(0.93, 1.0, 0.76);
    for (z, e, la) in LAMPS { l.push(Light { c: v(LX, H - 0.185, z), u: v(0.30, 0., 0.), w: v(0., 0., 0.06), n: dn, col: c * 110.0 * e, layer: la }); }
    let mut s: Vec<Glare> = LAMPS.iter().map(|&(z, e, la)| Glare { c: v(LX, H - 0.17, z), hx: 0.23, hz: 0.05, col: v(0.92, 1.0, 0.74) * 0.50 * e, layer: la }).collect(); s.push(Glare { c: v(1.12, 1.76, -5.02), hx: 0.04, hz: 0.04, col: v(1.0, 0.24, 0.03) * 0.48, layer: 2 }); s.push(Glare { c: v(0.0, 2.33, -21.0), hx: 0.04, hz: 0.04, col: v(1.0, 0.24, 0.03) * 0.22, layer: 2 });
    l.push(Light { c: v(1.05, 1.76, -4.95), u: v(0.05, 0., 0.04), w: v(0., 0.05, 0.), n: v(-0.75, -0.10, 0.65).norm(), col: v(1.0, 0.24, 0.03) * 230.0, layer: 2 });
    l.push(Light { c: v(0., 2.30, -20.9), u: v(0.08, 0., 0.), w: v(0., 0.06, 0.), n: v(0., -0.5, 0.86).norm(), col: v(90., 20., 3.), layer: 2 });
    l.push(Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(8.5, 7.3, 5.4), layer: 3 });
    run_world("tech2", &T { l, s }, CORR);
}
