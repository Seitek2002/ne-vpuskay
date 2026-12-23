//! Архив: стеллажи до потолка, коробки и папки, картотека, бумаги на полу, лампы в решётках, зелёный указатель выхода.
use art::prelude::*;
#[path = "../shared/wor2.rs"] mod wor2; use wor2::*;
struct T { l: Vec<Light> }
const W: f32 = 1.40; const H: f32 = 2.70; const F: f32 = 0.97; const PI2: f32 = 0.42; const Y0: f32 = 0.10;
const LZ: [f32; 4] = [-3.5, -9.3, -15.1, -20.9];
/// координата вдоль ряда: слева стеллажи сдвинуты на 0.4 м
fn sz(s: i32, zz: f32) -> f32 { if s == 0 { zz + 0.4 } else { zz } }
/// что стоит на полке: 0 папки, 1 коробки, 2 связки бумаг, 3 почти пусто
fn kind(s: i32, k: i32, j: i32) -> u32 { let h = h3(k * 7 + 3, j * 5 + 1, s * 11 + 5); if j == 5 { return if h < 0.75 { 1 } else { 2 }; } if h < 0.42 { 0 } else if h < 0.76 { 1 } else if h < 0.90 { 2 } else { 3 } }
/// промежутки в рядах: слева у картотеки, справа боковой проход
fn gap(s: i32, zz: f32) -> bool { (s == 0 && zz > 3.0 && zz < 5.0) || (s == 1 && zz > 5.0 && zz < 6.0) }
fn goods(s: i32, k: i32, j: i32, u: f32, h: f32, dx: f32) -> D {
    let mut r = D::new(); let top = if j == 5 { H - Y0 - PI2 * 5.0 } else { PI2 - 0.02 }; let u = u - 0.03; let un = 0.94;
    match kind(s, k, j) {
        0 | 3 => { let e = kind(s, k, j) == 3; let wb = 0.0588; let b = (u / wb).floor() as i32; for i in b - 1..=b + 1 { if i < 0 || i > 15 { continue; } let a = h3(i, k * 31 + j, s * 3 + 7); let g = h3(i * 3 + 1, k + j * 17, s + 77); let run = h3(i / 5, k * 5 + j, s + 9); if e && (i > 4 || run < 0.3) { continue; } if !e && run < 0.10 { continue; }
                let hh = 0.235 + 0.10 * ((run * 3.0).floor() / 3.0) + 0.03 * a; let ln = (a - 0.5) * 0.10 * if g > 0.8 { 1.6 } else { 0.4 }; let c = v((i as f32 + 0.5) * wb, hh * 0.5, 0.18 + 0.045 * g + if g > 0.93 { -0.06 } else { 0.0 }); let q = (v(u, h, dx) - c).rotz(ln);
                r.add(bx(q, vs(0.0), v(wb * 0.46, hh * 0.5, 0.15), 0.006) * 0.95, mg(40, h3(i / 3 + 5, k * 3 + j * 7, s + 21) * 0.8 + 0.2 * a)); } }
        1 => { let n = if h3(k, j, s + 40) < 0.6 { 2 } else { 3 }; let wb = un / n as f32; let b = (u / wb).floor() as i32; for i in b - 1..=b + 1 { if i < 0 || i >= n { continue; } let a = h3(i + 9, k * 13 + j, s * 3 + 2); let g = h3(i + 4, k * 3 + j * 23, s + 61); if a < 0.09 { continue; } let hh = (0.24 + 0.13 * g).min(top - 0.01); let c = v((i as f32 + 0.5) * wb, hh * 0.5, 0.19 + 0.05 * a - if g > 0.72 { 0.09 } else { 0.0 }); let q = (v(u, h, dx) - c).roty((g - 0.5) * 0.16);
                let hw = wb * 0.5 - 0.022; let mut d = bx(q, vs(0.0), v(hw, hh * 0.5, 0.17), 0.006); // крышка
                d = d.min(bx(q, v(0.0, hh * 0.5 - 0.035, 0.0), v(hw + 0.007, 0.035, 0.177), 0.006)); r.add(d * 0.95, mg(41, a * 0.6 + g * 0.4)); } }
        _ => { let wb = un / 3.0; let b = (u / wb).floor() as i32; for i in b - 1..=b + 1 { if i < 0 || i > 2 { continue; } let a = h3(i + 2, k * 19 + j, s + 5); if a < 0.15 { continue; } let hh = (0.10 + 0.26 * a).min(top - 0.02); let lay = (h / 0.052).floor(); let q = v(u, h, dx) - v((i as f32 + 0.5) * wb + 0.012 * (h1(lay + a * 90.0) - 0.5), hh * 0.5, 0.17 + 0.03 * (h1(lay * 3.0 + a * 50.0) - 0.5)); r.add(bx(q, vs(0.0), v(0.125, hh * 0.5, 0.15), 0.008) * 0.8, mg(42, a)); } }
    } r
}
/// листы бумаги на полу: (покрытие, тон, край)
fn papers(p: V3) -> Option<(f32, f32)> {
    let g = 0.42; let (cx, cz) = ((p.x / g).floor() as i32, (p.z / g).floor() as i32); let mut best: Option<(f32, f32)> = None; let mut bz = -1.0;
    for i in -1..=1 { for k in -1..=1 { for n in 0..2 { let (a, b) = (cx + i, cz + k); let r = h3(a, b, 50 + n); let xc = (a as f32 + h3(a, b, 60 + n)) * g; let zc = (b as f32 + h3(a, b, 70 + n)) * g;
        // густо под стеллажами и у картотеки, редко на дорожке
        let den = 0.05 + 0.50 * ss(0.45, 0.95, xc.abs()) + 0.6 * bell(zc, -3.4, 1.3) * ss(0.1, -0.8, xc) + 0.4 * bell(zc, -6.6, 1.2) * ss(0.2, 0.8, xc); if r > den { continue; }
        let an = h3(a, b, 80 + n) * 6.28; let q = v(p.x - xc, 0.0, p.z - zc).roty(an); let (hx, hz) = if h3(a, b, 90 + n) < 0.75 { (0.105, 0.148) } else { (0.15, 0.21) }; let e = (hx - q.x.abs()).min(hz - q.z.abs()); if e > 0.0 && r * 7.0 + n as f32 > bz { bz = r * 7.0 + n as f32;
            let t = h3(a, b, 33 + n); let line = if hx < 0.12 && e > 0.02 && (q.z * 150.0).sin() > 0.2 && q.x < 0.05 * h1(q.z * 24.0 + t * 90.0) + 0.035 { 0.66 } else { 1.0 }; best = Some((t, line * ss(0.0, 0.006, e))); } } } } best
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn far(&self) -> f32 { 27.0 }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let zz = -z; let ax = p.x.abs(); let s = if p.x < 0.0 { 0 } else { 1 }; r.add(p.y, 1); r.add(H - p.y, 2); r.add(z + 25.0, 3);
        let zw = zz; let zz = sz(s, zz); let g = gap(s, zz); let pas = s == 1 && zz > 4.9 && zz < 6.1;
        if pas && ax > W - 0.2 { // боковой проход
            let c = bx(p, v(2.2, 1.35, -5.5), v(1.0, 1.4, 0.5), 0.0); r.add((W - ax).max(-c), 3); if ax > W { r.add((0.5 - (zz - 5.5).abs()).abs().max(0.004), 3); r.add((3.1 - ax).abs(), 3); } } else { r.add(W - ax, 3); }
        // стеллажи
        if ax < F - 0.13 { r.add(F - 0.10 - ax, 9); } else if p.y < H {
            let k = zz.floor() as i32; let u = zz - k as f32; let j = (((p.y - Y0) / PI2).floor() as i32).max(-1).min(5); let h = p.y - Y0 - PI2 * j as f32; let dx = ax - F;
            let du = u.min(1.0 - u); let dg = if s == 0 { (zz - 4.0).abs() - 1.0 } else { (zz - 5.5).abs() - 0.5 }; // расстояние до промежутка
            if !g { // полки с отбортовкой
                for q in [h, h - PI2] { if q > 1.0 { continue; } let jj = if q == h { j } else { j + 1 }; if jj < 0 || jj > 5 { continue; } let sag = 0.012 * (u - 0.5) * (u - 0.5) * 4.0 - 0.012; let b = v(dx - 0.21, q + 0.010 - sag * h3(k, jj, s), 0.0); let mut d = bx(b, vs(0.0), v(0.205, 0.004, 9.0), 0.001); d = d.min(bx(b, v(-0.2, -0.014, 0.0), v(0.005, 0.020, 9.0), 0.001)); r.add(smax(d, -dg.min(9.0), 0.002).max(-dg), 5); }
                if j >= 0 && dg > 0.0 { let c = goods(s, k, j, u, h, dx); r.join(c); }
                if du > 0.012 { r.add(du + 0.012, 9); } if j < 0 { r.add((Y0 - p.y).max(0.004) + 0.03, 9); }
            } else { r.add((-dg) .max(0.0) + 0.006, 9); }
            // стойки: уголок спереди и сзади, на торцах — раскосы
            let near_end = dg.abs() < 0.10; if !g || near_end { let pz = if g { if s == 0 { if zz < 4.0 { 3.0 } else { 5.0 } } else if zz < 5.5 { 5.0 } else { 6.0 } } else { zz.round() }; let q = v(dx, 0.0, zz - pz); let mut d = bx(q, v(0.0, 0.0, 0.0), v(0.004, 9.0, 0.022), 0.001).min(bx(q, v(0.022, 0.0, 0.0), v(0.022, 9.0, 0.004), 0.001)); d = d.min(bx(q, v(0.405, 0.0, 0.0), v(0.006, 9.0, 0.020), 0.001)); r.add(d, 5);
                // раскосы на торце
                if q.z.abs() < 0.12 { let yy = (p.y - 0.1).rem_euclid(0.84); let a = cap(v(dx, yy, q.z), v(0.0, 0.0, 0.0), v(0.41, 0.84, 0.0), 0.007).min(cap(v(dx, yy, q.z), v(0.41, 0.0, 0.0), v(0.0, 0.84, 0.0), 0.007)); if near_end { r.add(a * 0.9, 5); } } }
        }
        // картотека слева, повёрнута ящиками к лифту
        if s == 0 && zw > 2.6 && zw < 5.2 { let c = v(-1.13, 0.68, -4.27); let b0 = bx(p, c + v(0., 0., 0.2), v(0.27, 0.75, 0.55), 0.0); if b0 > 0.15 { r.add(b0, 6); } else {
            r.add(bx(p, c, v(0.25, 0.66, 0.29), 0.008), 6); for i in 0..4 { let y = 0.19 + 0.325 * i as f32; let o = if i == 2 { 0.30 } else if i == 0 { 0.05 } else { 0.0 }; let f = v(c.x, y, c.z + 0.295 + o); r.add(bx(p, f, v(0.228, 0.148, 0.010), 0.005), 6); r.add(bx(p, f + v(0., 0.02, 0.022), v(0.055, 0.010, 0.012), 0.005), 7); r.add(bx(p, f + v(0., 0.075, 0.010), v(0.050, 0.022, 0.004), 0.001), 8);
                if o > 0.1 { let sd = bx(p, f + v(0.0, -0.02, -0.15), v(0.215, 0.115, 0.15), 0.003); let inn = bx(p, f + v(0.0, 0.03, -0.15), v(0.207, 0.13, 0.142), 0.003); r.add(smax(sd, -inn, 0.002), 6); // папки в ящике
                    let q = p - f; let i = ((-q.z - 0.02) / 0.026).floor().max(0.0).min(9.0); for k in [i, (i + 1.0).min(9.0)] { let hh = 0.02 * h1(k * 3.0 + 5.0); r.add(bx(q, v(0.02 * (h1(k + 40.0) - 0.5), 0.02 + hh, -0.035 - k * 0.026), v(0.185, 0.125, 0.004), 0.002).max(-0.0) * 0.8, mg(42, h1(k * 7.0))); } } }
            // наверху коробка и кипа папок
            r.add(bxr(p, c + v(-0.04, 0.79, -0.05), v(0.17, 0.125, 0.15), 0.006, 0.3), mg(41, 0.4)); r.add(bxr(p, c + v(-0.04, 0.885, -0.05), v(0.178, 0.035, 0.158), 0.006, 0.3), mg(41, 0.4));
            for i in 0..4 { r.add(bxr(p, c + v(0.10, 0.675 + 0.032 * i as f32, 0.15), v(0.11, 0.015, 0.15), 0.004, 0.5 - 0.4 * h1(i as f32 + 3.0)), mg(40, h1(i as f32 * 5.0 + 1.0))); } } }
        // стопки у ног стеллажей
        for (i, &(x, zc, n, a)) in [(0.93f32, -3.05f32, 6, 0.3f32), (0.90, -3.42, 3, -0.4), (-1.12, -3.35, 7, 0.2), (0.93, -7.2, 8, 0.1), (-0.92, -7.9, 4, 0.5), (-1.20, -3.0, 3, 1.1), (0.92, -4.55, 2, 0.9)].iter().enumerate() { let hh = 0.045 * n as f32; let b = (p - v(x, hh * 0.5, zc)).len() - 0.22 - hh * 0.5; if b > r.d { continue; } if b > 0.1 { r.add(b, 42); continue; } let l = (p.y / 0.045).floor().max(0.0).min(n as f32 - 1.0); let o = h3(l as i32, i as i32, 5); r.add(bxr(p, v(x + 0.02 * (o - 0.5), l * 0.045 + 0.022, zc + 0.03 * (h3(l as i32, i as i32, 8) - 0.5)), v(0.115, 0.021, 0.16), 0.004, a + 0.5 * (o - 0.5)) * 0.8, mg(if o < 0.5 { 40 } else { 42 }, o)); r.add(((p.y / 0.045 - l - 0.5).abs() * -0.045 + 0.0225).abs() + 0.012, 9); }
        // лампы в решётках
        for (i, &lz) in LZ.iter().enumerate() { let c = v(0.0, H - 0.13, lz); let b = (p - c).len() - 0.62; if b > r.d { continue; } if b > 0.2 { r.add(b, 7); continue; } r.add(bx(p, c + v(0., 0.075, 0.), v(0.40, 0.045, 0.10), 0.012), 5); for sg in [-1.0f32, 1.0] { r.add(cap(p, c + v(-0.36, 0.0, 0.045 * sg), c + v(0.36, 0.0, 0.045 * sg), 0.021), 20 + i as u32); r.add(bx(p, c + v(0.385 * sg, 0.01, 0.0), v(0.012, 0.045, 0.085), 0.004), 5); }
            let q = p - c; let xr = (q.x / 0.12).round().max(-3.0).min(3.0) * 0.12; let u = v(q.x - xr, q.y + 0.005, q.z); let ring = ((u.y * u.y + u.z * u.z).sqrt() - 0.098).abs(); let ring = ((ring * ring + u.x * u.x).sqrt() - 0.0045).max(q.y - 0.05); r.add(ring * 0.9, 7); for a in [-0.075f32, 0.0, 0.075] { r.add(cap(p, c + v(-0.39, -0.005 - (0.0096 - a * a).max(0.0).sqrt(), a), c + v(0.39, -0.005 - (0.0096 - a * a).max(0.0).sqrt(), a), 0.0045), 7); } }
        // короб кабеля и балки
        r.add(bx(v(p.x + 0.62, p.y - H + 0.035, 0.0), vs(0.0), v(0.06, 0.035, 40.0), 0.004), 5); { let q = (zw + 2.2).rem_euclid(2.9) - 1.45; r.add(bx(v(p.x, p.y, q), v(0., H, 0.), v(W, 0.10, 0.09), 0.012), 2); }
        // указатель выхода
        r.add(bx(p, v(0.50, 2.43, -5.05), v(0.21, 0.095, 0.025), 0.006), 30); r.add(cap(p, v(0.36, 2.5, -5.05), v(0.36, 2.7, -5.05), 0.007).min(cap(p, v(0.64, 2.5, -5.05), v(0.64, 2.7, -5.05), 0.007)), 7);
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let (m, a) = mid(m); let g = fbm(p * 3.1, 4); let f = noise(p * 38.0); let s = if p.x < 0.0 { 0 } else { 1 }; let zw = -p.z; let zz = sz(s, zw);
        // пыль сверху
        let du = if n.y > 0.6 { 0.35 } else { 0.0 };
        match m {
            1 => { if let Some((t, e)) = papers(p) { let c = rgb(0xb9ad8e).lerp(rgb(0x9a8a66), t) * (0.75 + 0.35 * g) * e; return Mat::new(c * (1.0 - 0.35 * ss(0.5, 0.65, fbm(p * 9.0, 3)))).spec(0.03, 0.6); }
                let worn = bell(p.x, 0.0, 0.95); let wet = ss(0.44, 0.60, fbm(v(p.x * 1.1 + 4.0, 0.0, p.z * 0.55), 4)); let cr = ss(0.90, 0.97, ridge(v(p.x * 1.3 + 2.0, 0.0, p.z * 1.3), 3)); let jo = ss(0.022, 0.008, ((zw + 0.4).rem_euclid(2.0) - 1.0).abs());
                let c = rgb(0x6f6a5c) * (0.45 + 0.7 * g) * (0.82 + 0.3 * f) * (1.0 - 0.6 * cr) * (1.0 - 0.7 * jo) * (1.0 - 0.45 * wet) * (0.75 + 0.25 * worn); Mat::new(c).spec((0.6 + 1.6 * worn + 2.4 * wet) * (1.0 - 0.6 * jo), mix(0.30, 0.12, wet)) }
            2 => Mat::new(rgb(0x5f5b50) * (0.45 + 0.7 * g)),
            3 => { let st = ss(0.5, 0.72, fbm(v(p.x * 9.0, p.y * 0.5, p.z * 9.0), 3)); Mat::new(rgb(0x7d7768) * (0.45 + 0.6 * g) * (1.0 - 0.45 * st)) }
            5 => { // крашеный металл стеллажа: отверстия, сколы
                let hole = if p.x.abs() < F + 0.03 && (zz - zz.round()).abs() < 0.024 { let y = (p.y / 0.05).fract() - 0.5; ss(0.30, 0.20, (y * y + ((zz - zz.round()) / 0.05).powi(2)).sqrt()) } else { 0.0 }; let ru = ss(0.60, 0.74, fbm(p * 5.0, 4)); let c = rgb(0x5c6b66).lerp(rgb(0x5a3118), ru * 0.8) * (0.6 + 0.6 * g) * (1.0 - 0.8 * hole); Mat::new(c.lerp(rgb(0x8a8474) * 0.6, du)).spec(0.35 * (1.0 - ru), 0.42) }
            6 => { let ru = ss(0.60, 0.72, fbm(p * 6.0, 4)); let ed = ss(0.05, 0.0, p.y); Mat::new(rgb(0x6f7560).lerp(rgb(0x4e2a16), ru.max(ed * 0.7)) * (0.62 + 0.55 * g)).spec(0.30 * (1.0 - ru), 0.40) }
            7 => Mat::new(rgb(0x8a8578) * (0.4 + 0.5 * g)).spec(0.6, 0.3), 8 => Mat::new(rgb(0xc9bd98) * (0.6 + 0.4 * g)),
            40 | 41 | 42 => {
                let ax = p.x.abs(); let onsh = ax > F - 0.09 && !gap(s, zz) && p.y > Y0; let k = zz.floor() as i32; let u = zz - k as f32 - 0.03; let j = ((p.y - Y0) / PI2).floor().max(0.0).min(5.0); let h = p.y - Y0 - PI2 * j; let front = n.x.abs() > 0.8 && onsh;
                match m {
                    40 => { const C: [u32; 9] = [0x4a2420, 0x2f3d33, 0x6b5a34, 0x2b3140, 0x7d7460, 0x54422c, 0x3a3a38, 0x6e3a26, 0x8d8468]; let c = rgb(C[((a * 9.0) as usize).min(8)]) * (0.65 + 0.5 * g); let mut c = c; if front { let q = (u / 0.0588).fract() - 0.5; if q.abs() < 0.32 && h > 0.10 && h < 0.185 { c = rgb(0xb8aa84) * (0.6 + 0.4 * g); if (h * 150.0).sin() > 0.5 && q.abs() < 0.22 { c = c * 0.45; } } if h > 0.045 && h < 0.062 && q.abs() < 0.14 { c = c * 0.25; } } Mat::new(c.lerp(rgb(0x8f8872) * 0.6, du * 1.2)).spec(0.10, 0.5) }
                    41 => { let w = ss(0.55, 0.75, fbm(p * 4.0 + vs(a * 9.0), 4)); let mut c = rgb(0x8f6c45).lerp(rgb(0x77664e), a) * (0.60 + 0.5 * g) * (0.9 + 0.2 * f) * (1.0 - 0.5 * w); if front { let nb = if h3(k, j as i32, s + 40) < 0.6 { 2.0 } else { 3.0 }; let q = (u / (0.94 / nb)).fract() - 0.5; if q.abs() < 0.24 && h > 0.075 && h < 0.175 { c = rgb(0xbfb18c) * (0.55 + 0.45 * g); if (h * 230.0).sin() > 0.45 && q.abs() < 0.19 && q < 0.19 * h1(h * 37.0 + k as f32) { c = c * 0.35; } } } Mat::new(c.lerp(rgb(0x8f8872) * 0.6, du)) }
                    _ => { let l = 0.72 + 0.28 * noise(v(p.x * 3.0, p.y * 210.0, p.z * 3.0)); let tie = if onsh && (((u / 0.3133).fract() - 0.5).abs() < 0.035) { 0.35 } else { 1.0 }; Mat::new(rgb(0xb5a582).lerp(rgb(0x8c7a58), a) * (0.6 + 0.4 * g) * l * tie) }
                } }
            20 => Mat::new(vs(0.8)).emis(v(9.5, 9.0, 6.6), 0), 21 => Mat::new(vs(0.8)).emis(v(8.0, 7.4, 5.2), 1), 22 => Mat::new(vs(0.8)).emis(v(3.2, 2.9, 2.0), 1), 23 => Mat::new(vs(0.5)).emis(vs(0.06), 1),
            30 => { if n.z > 0.7 { let q = v(p.x - 0.50, p.y - 2.43, 0.0); let ar = (q.x > 0.03 && q.x < 0.10 && q.y.abs() < 0.016) || (q.x >= 0.09 && q.x < 0.155 && q.y.abs() < (0.155 - q.x) * 0.85); // человечек
                    let mn = (q - v(-0.085, 0.047, 0.0)).len() < 0.016 || cap(q, v(-0.095, 0.02, 0.0), v(-0.11, -0.018, 0.0), 0.013) < 0.0 || cap(q, v(-0.11, -0.018, 0.), v(-0.075, -0.035, 0.), 0.009) < 0.0 || cap(q, v(-0.075, -0.035, 0.), v(-0.085, -0.066, 0.), 0.009) < 0.0 || cap(q, v(-0.11, -0.018, 0.), v(-0.155, -0.045, 0.), 0.009) < 0.0 || cap(q, v(-0.095, 0.02, 0.), v(-0.055, 0.0, 0.), 0.008) < 0.0;
                    let bd = q.x.abs() > 0.195 || q.y.abs() > 0.082; if bd { Mat::new(rgb(0x202420)) } else if ar || mn { Mat::new(vs(0.5)).emis(v(2.2, 3.2, 2.4), 2) } else { Mat::new(vs(0.3)).emis(v(0.05, 0.85, 0.30), 2) } } else { Mat::new(rgb(0x2a2e2a)).spec(0.2, 0.4) } }
            _ => Mat::new(vs(0.06)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { let (m, _) = mid(m); match m { 1 => floor_n(p, 0.13, 0.020, 0.045), 2 | 3 => rough_n(p, n, 24.0, 0.16), 5 | 6 => rough_n(p, n, 9.0, 0.05), 41 => rough_n(p, n, 7.0, 0.10), 40 | 42 => rough_n(p, n, 30.0, 0.10), _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.045).exp() }
}
fn main() {
    let dn = v(0., -1., 0.); let mut l = vec![]; let y = H - 0.245;
    for (i, &(p, la)) in [(1.0f32, 0usize), (0.85, 1), (0.35, 1)].iter().enumerate() { l.push(Light { c: v(0., y, LZ[i]), u: v(0.36, 0., 0.), w: v(0., 0., 0.06), n: dn, col: v(80., 74., 52.) * p, layer: la }); }
    // зелёный свет бокового прохода и указателя
    l.push(Light { c: v(2.9, 1.7, -5.5), u: v(0., 0.5, 0.), w: v(0., 0., 0.35), n: v(-1., 0., 0.), col: v(0.7, 9.0, 3.8), layer: 2 }); l.push(Light { c: v(0.50, 2.43, -5.0), u: v(0.18, 0., 0.), w: v(0., 0.08, 0.), n: v(0., 0., 1.), col: v(0.3, 5.5, 2.0), layer: 2 });
    l.push(Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(5.0, 4.4, 3.3), layer: 3 });
    run_air("archive", &T { l }, CORR, Air { bloom: [0.5, 0.5, 0.7, 0.0], haze: vec![Haze { layer: 1, col: v(0.020, 0.018, 0.012), k: 0.10, z0: 5.0, y0: 2.0, yw: 1.4, zm: 30.0 }], json: vec![] });
}
