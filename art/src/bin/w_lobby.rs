//! Первый этаж, финал: вестибюль, стеклянные двери на предрассветную улицу, голые деревья, фонарь, мокрый плиточный пол.
use art::prelude::*;
#[path = "../shared/wor2.rs"] mod wor2; use wor2::*;
struct T { l: Vec<Light>, tr: Vec<(V3, V3, f32)>, lv: Vec<(V3, V3, V3)> }
const W: f32 = 1.60; const H: f32 = 2.80; const GZ: f32 = 12.0; const BZ: f32 = 27.0; const COL: [f32; 3] = [5.05, 7.7, 10.35];
/// окно вахтёра в левой стене
const VZ0: f32 = 3.45; const VZ1: f32 = 4.70; const VY0: f32 = 1.00; const VY1: f32 = 1.98;
fn seg2(p: V3, a: V3, b: V3) -> (f32, f32) { let pa = v(p.x - a.x, p.y - a.y, 0.0); let ba = v(b.x - a.x, b.y - a.y, 0.0); let h = sat(pa.dot(ba) / ba.dot(ba).max(1e-6)); ((pa - ba * h).len(), h) }
/// дерево из отрезков в плоскости x,y
fn tree(o: &mut Vec<(V3, V3, f32)>, a: V3, an: f32, len: f32, r: f32, lev: u32, seed: i32) {
    let b = a + v(an.sin() * len, an.cos() * len, 0.0); o.push((a, b, r)); if lev == 0 { return; } let n = if lev > 3 { 3 } else { 2 };
    for i in 0..n { let h = h3(seed, i, lev as i32); let q = h3(seed + 7, i, lev as i32 + 9); let sd = if i % 2 == 0 { 1.0 } else { -1.0 }; let t = if i == 2 { 0.62 } else { 1.0 }; tree(o, a.lerp(b, t), an * 0.86 + sd * (0.22 + 0.42 * h), len * (0.62 + 0.22 * q), r * 0.66, lev - 1, seed * 3 + i + 1); }
}
impl T {
    /// задник: предрассветное небо, дома, деревья
    fn sky(&self, p: V3) -> V3 {
        let y = p.y; let x = p.x; let h = sat((y - 1.2) / 4.0);
        let mut c = v(0.30, 0.56, 0.86).lerp(v(0.07, 0.19, 0.50), h.powf(0.65)); // тёплая полоса рассвета у горизонта
        let dawn = bell(y, 1.45, 1.35) * bell(x, -0.35, 3.4); c = c.lerp(v(1.05, 0.56, 0.30), dawn * 0.72); let cl = ss(0.48, 0.70, fbm(v(x * 0.7, y * 2.6, 3.0), 4)); c = c * (1.0 - 0.28 * cl * h);
        // дальние дома
        let hs: [(f32, f32, f32); 5] = [(-3.6, 0.95, 3.15), (-2.15, 0.42, 2.35), (1.75, 0.55, 2.55), (3.1, 0.62, 3.45), (0.62, 0.34, 1.95)];
        for (i, &(cx, hw, top)) in hs.iter().enumerate() { if (x - cx).abs() < hw && y < top { let f = 0.55 + 0.25 * (i % 2) as f32; c = v(0.050, 0.095, 0.19) * f + c * 0.10; let (u, w) = ((x - cx + hw) / 0.20, (top - y) / 0.23); let (iu, iw) = (u.floor() as i32, w.floor() as i32); let (fu, fw) = (u - u.floor(), w - w.floor()); if fu > 0.25 && fu < 0.80 && fw > 0.30 && fw < 0.80 && iw > 0 { let g = h3(iu, iw, i as i32 + 3); if g > 0.84 { c = v(1.5, 0.92, 0.36) * (0.45 + 0.5 * h3(iu, iw, 77)); } else { c = c * 0.6; } } } }
        // деревья
        let mut k = 0.0f32; for &(a, b, r) in &self.tr { let (d, h) = seg2(p, a, b); let r = r * (1.0 - 0.3 * h); k = k.max(ss(r + 0.055, r - 0.005, d) * sat(0.45 + r * 20.0)); } c = c.lerp(v(0.012, 0.022, 0.045), k);
        // земля
        if y < 1.12 { c = c.lerp(v(0.05, 0.10, 0.19), ss(1.12, 0.95, y)); } c
    }
    fn ficus(&self, p: V3) -> D { let mut r = D::new(); let b = bx(p, v(0., 0.85, 0.), v(0.33, 0.87, 0.33), 0.0); if b > 0.2 { r.add(b, 33); return r; }
        let cr = mix(0.13, 0.175, sat(p.y / 0.36)); let l = (p.x * p.x + p.z * p.z).sqrt(); r.add(((l - cr).max((p.y - 0.18).abs() - 0.18)) * 0.92, 31); r.add((l - 0.15).max((p.y - 0.345).abs() - 0.02), 32);
        r.add(bez(p, v(0.01, 0.34, 0.), v(-0.06, 0.8, 0.03), v(0.05, 1.30, 0.), 0.018, 0.012), 34); r.add(bez(p, v(0.0, 0.6, 0.0), v(0.10, 0.85, -0.06), v(0.14, 1.12, -0.04), 0.011, 0.007), 34);
        for (i, &(a, b, n)) in self.lv.iter().enumerate() { let c = (a + b) * 0.5; let q = p - c; let hl = (b - a).len() * 0.5; if q.len() - hl > r.d { continue; } let u = (b - a).norm(); let s = u.cross(n).norm(); let z = q.dot(u) / hl; let e = v(q.dot(s), q.dot(n) + 0.03 * z * z, q.dot(u)); r.add(ell(e, vs(0.0), v(0.046, 0.007, hl)) * 0.8, if i % 7 == 0 { 35 } else { 33 }); } r }
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn far(&self) -> f32 { 34.0 }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; } let zz = -z; let ax = p.x.abs();
        if zz > GZ + 0.35 { // улица
            r.add(p.y + 0.12, 2); r.add(BZ - zz, 3); r.add(9.0 - ax, 9); r.add(zz - GZ - 0.30, 9); r.add(9.0 - p.y, 9);
            r.add(bx(p, v(0.0, -0.06, -GZ - 0.6), v(2.6, 0.06, 0.9), 0.01), 4); // крыльцо
            let q = v(p.x - 1.02, p.y, p.z + 17.0); r.add(cyl(q, v(0., 1.25, 0.), 0.045, 1.45), 5); r.add(cap(q, v(0., 2.68, 0.), v(-0.42, 2.78, 0.), 0.035), 5); r.add(ell(q, v(-0.52, 2.74, 0.), v(0.19, 0.085, 0.13)), 6);
            // лавка и урна у крыльца
            r.add(bx(p, v(-1.75, 0.36, -15.4), v(0.55, 0.03, 0.17), 0.01).min(bx(p, v(-1.75, 0.70, -15.6), v(0.55, 0.10, 0.02), 0.01)).min(bx(v((p.x + 1.75).abs(), p.y, p.z), v(0.42, 0.15, -15.4), v(0.04, 0.22, 0.15), 0.01)), 5); r.add(cyl(p, v(1.75, 0.18, -13.4), 0.14, 0.26), 5); return r; }
        r.add(p.y, 1); r.add(H - p.y, 8);
        // стены; слева окно вахтёра с комнатой
        if p.x < 0.0 && zz > 2.6 && zz < 7.2 { let win = bx(p, v(-W - 0.1, (VY0 + VY1) * 0.5, -(VZ0 + VZ1) * 0.5), v(0.3, (VY1 - VY0) * 0.5, (VZ1 - VZ0) * 0.5), 0.0); let room = bx(p, v(-2.40, 1.3, -4.95), v(0.72, 1.25, 1.95), 0.0); r.add((W - ax).max(-win).max(-room), 10);
            // рама, стойка, форточка
            let q = v(p.x + W, p.y, p.z + (VZ0 + VZ1) * 0.5); let hw = (VZ1 - VZ0) * 0.5; let fo = bx(q, v(0.0, (VY0 + VY1) * 0.5, 0.0), v(0.045, (VY1 - VY0) * 0.5 + 0.07, hw + 0.07), 0.006); let fi = bx(q, v(0.0, (VY0 + VY1) * 0.5, 0.0), v(0.2, (VY1 - VY0) * 0.5 - 0.01, hw - 0.01), 0.0); r.add(smax(fo, -fi, 0.003), 11); r.add(bx(q, v(0.0, (VY0 + VY1) * 0.5, 0.05), v(0.018, 0.5, 0.022), 0.003), 11); r.add(bx(q, v(0.06, VY0 - 0.035, 0.0), v(0.17, 0.02, hw + 0.10), 0.006), 11);
            if ax > W - 0.25 { // внутри: стол, настольная лампа, доска с ключами, штора
                r.add(bx(p, v(-2.05, 0.90, -4.4), v(0.42, 0.02, 0.9), 0.004), 11); r.add(cyl(p, v(-1.86, 1.02, -4.42), 0.012, 0.11), 12); r.add(cyl(p, v(-1.86, 0.93, -4.42), 0.07, 0.012), 12); let l = v(p.x + 1.86, p.y - 1.19, p.z + 4.42); let lr = (l.x * l.x + l.z * l.z).sqrt(); r.add(((lr - 0.12 + 0.55 * (l.y + 0.05)).abs() - 0.006).max(l.y.abs() - 0.065) * 0.8, 13); r.add(sph(p, v(-1.86, 1.165, -4.42), 0.035), 14);
                r.add(bx(p, v(-2.80, 1.56, -6.87), v(0.30, 0.30, 0.02), 0.004), 15); r.add(cone(p, v(-2.36, 1.66, -6.80), v(-2.36, 1.02, -6.80), 0.10, 0.165) * 0.8, 18); r.add(sph(p, v(-2.36, 1.86, -6.84), 0.095), 18); let w = 0.02 * (zz * 46.0).sin(); r.add((bx(p, v(-1.70 + w, 1.52, -3.60), v(0.012, 0.50, 0.16), 0.004)) * 0.6, 16); r.add(cyl(p, v(-1.70, 0.975, -4.12), 0.032, 0.05), 17); } }
        else { r.add(W - ax, 10); }
        // колонны и балки
        for &cz in &COL { let b = bx(v(ax, p.y, zz), v(1.24, 1.4, cz), v(0.17, 1.5, 0.17), 0.012); r.add(b, 20); if b < 0.2 { r.add(bx(v(ax, p.y, zz), v(1.24, 0.07, cz), v(0.19, 0.07, 0.19), 0.008), 21); r.add(bx(v(ax, p.y, zz), v(1.24, H - 0.17, cz), v(0.20, 0.03, 0.20), 0.006), 21); } r.add(bx(v(p.x, p.y, zz), v(0.0, H, cz), v(W, 0.14, 0.13), 0.01), 8); }
        r.add(bx(v(ax, p.y, 0.0), v(1.24, H, 0.0), v(0.11, 0.10, 99.0), 0.01), 8); r.add(bx(v(ax, p.y, 0.0), v(W, 0.06, 0.0), v(0.02, 0.06, 99.0), 0.004), 21);
        // плафоны
        for (i, &(lz, k)) in [(3.75f32, 0u32), (9.05, 1)].iter().enumerate() { let _ = i; r.add(cyl(p, v(0.0, H - 0.015, -lz), 0.24, 0.02), 21); r.add(ell(p, v(0.0, H - 0.04, -lz), v(0.205, 0.085, 0.205)), 40 + k); }
        // стеклянная стена
        let g = v(p.x, p.y, zz - GZ); if g.z.abs() < 0.5 { let t = 0.032; r.add(bx(g, v(0.0, H - 0.05, 0.0), v(W, 0.06, 0.05), 0.004), 22); r.add(bx(g, v(0.0, 2.20, 0.0), v(W, 0.045, 0.05), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(0.90, 1.4, 0.0), v(0.045, 1.4, 0.05), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(W - 0.03, 1.4, 0.0), v(0.04, 1.4, 0.05), 0.004), 22);
            r.add(bx(v(ax, g.y, g.z), v(0.035, 1.1, 0.0), v(0.030, 1.1, 0.03), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(0.83, 1.1, 0.0), v(0.028, 1.1, 0.03), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(0.43, 0.14, 0.0), v(0.42, 0.14, 0.03), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(0.43, 2.13, 0.0), v(0.42, 0.04, 0.03), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(1.25, 0.60, 0.0), v(0.35, 0.03, 0.03), 0.004), 22); r.add(bx(v(ax, g.y, g.z), v(0.0, 2.5, 0.0), v(0.028, 0.3, 0.03), 0.004), 22);
            r.add(cap(v(ax, g.y, g.z), v(0.135, 0.82, -0.075), v(0.135, 1.42, -0.075), t * 0.7), 23); } else { r.add(g.z.abs() - 0.4, 22); }
        // коврик-решётка, скамья, фикус, часы
        r.add(bx(p, v(0.0, 0.004, -11.0), v(0.95, 0.010, 0.62), 0.004), 24);
        let fc = self.ficus(p - v(1.24, 0.0, -6.45)); r.join(fc); let fc = self.ficus(ry(p, v(-1.27, 0.0, -9.0), 2.1)); r.join(fc);
        r.add(bx(p, v(-1.33, 0.43, -6.4), v(0.20, 0.025, 0.72), 0.008).min(bx(v(p.x, p.y, (p.z + 6.4).abs()), v(-1.33, 0.21, 0.55), v(0.17, 0.21, 0.03), 0.006)).min(bx(p, v(-1.55, 0.70, -6.4), v(0.02, 0.13, 0.72), 0.008)), 11);
        r.add(cyl(v(p.x, p.z + GZ - 0.16, p.y - 2.48), vs(0.0), 0.135, 0.03), 25);
        // ведро с мокрой тряпкой и швабра у правой стены — кто-то уже мыл пол
        r.add((cyl(p, v(1.38, 0.14, -3.95), 0.115, 0.14).max(-cyl(p, v(1.38, 0.2, -3.95), 0.105, 0.16))) * 0.95, 26); r.add(cap(p, v(1.30, 0.03, -3.86), v(1.57, 1.32, -4.05), 0.013), 27);
        r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Mat {
        let (m, _) = mid(m); let g = fbm(p * 2.9, 4); let f = noise(p * 40.0); let zz = -p.z;
        match m {
            1 => { // плитка: шашка с крошкой, вода
                let s = 0.40; let (a, b) = (p.x / s + 0.5, p.z / s); let (ia, ib) = (a.floor() as i32, b.floor() as i32); let e = (0.5 - (a - a.floor() - 0.5).abs()).min(0.5 - (b - b.floor() - 0.5).abs()) * s; let jo = ss(0.010, 0.004, e); let t = h3(ia, 5, ib); let ch = (ia + ib).rem_euclid(2) == 0; let crumb = ss(0.55, 0.75, noise(p * 60.0)) * 0.35;
                let c = if ch { rgb(0x8d8674) } else { rgb(0x4f4a48) }; let wet = ss(0.36, 0.56, fbm(v(p.x * 0.9 + 2.0, 0.0, p.z * 0.42), 4) + 0.10 * bell(p.x, 0.0, 1.1)); let crk = ss(0.93, 0.975, ridge(v(p.x * 1.1, 0.0, p.z * 1.1), 3)); let dirt = ss(0.9, 1.5, p.x.abs());
                let c = c * (0.55 + 0.45 * g) * (0.78 + 0.3 * t + crumb) * (1.0 - 0.65 * jo) * (1.0 - 0.5 * crk) * (1.0 - 0.35 * dirt) * (1.0 - 0.35 * wet); Mat::new(c).spec((1.0 + 2.1 * wet) * (1.0 - 0.55 * jo) * (1.0 - 0.25 * dirt), mix(0.24, 0.06, wet)) }
            2 => { let wet = ss(0.42, 0.55, fbm(v(p.x * 0.7, 0.0, p.z * 0.5), 3)); Mat::new(rgb(0x2a2f36) * (0.5 + 0.6 * g)).spec(0.5 + 1.3 * wet, mix(0.3, 0.08, wet)) }
            3 => Mat::new(vs(0.0)).emis(self.sky(p) * 1.75, 2), 4 => Mat::new(rgb(0x565a5e) * (0.5 + 0.6 * g)).spec(0.8, 0.2), 5 => Mat::new(rgb(0x15191f)), 6 => Mat::new(vs(0.5)).emis(v(9.5, 6.6, 3.4), 2),
            8 => { let st = ss(0.55, 0.72, fbm(v(p.x * 1.6 + 5.0, 0.0, p.z * 1.6), 5)); Mat::new(rgb(0x9f9a8c).lerp(rgb(0x6a5638), st * 0.7) * (0.55 + 0.5 * g)) }
            10 => { // стена: плитка до 1.25, выше штукатурка; справа мозаика «солнце и птицы»
                if p.x < -W - 0.05 { return Mat::new(rgb(0x9a8a62) * (0.6 + 0.4 * g)); }
                if p.x > 0.0 && zz > 3.25 && zz < 4.72 && p.y > 0.62 && p.y < 2.42 { let q = v(zz - 3.98, p.y - 1.50, 0.0); let bd = (0.735 - q.x.abs()).min(0.90 - (q.y - 0.02).abs()); let cs = 0.034; let (i, j) = ((p.y / cs).floor(), (zz / cs).floor()); let jo = ((p.y / cs).fract() - 0.5).abs().max(((zz / cs).fract() - 0.5).abs()); let h = h3(i as i32, j as i32, 3); let qq = v((j + 0.5) * cs - 3.98, (i + 0.5) * cs - 1.50, 0.0); let l = qq.len(); let an = qq.x.atan2(qq.y);
                    if bd < 0.0 { return Mat::new(rgb(0x4a4238)); } let ray = ((an * 9.0 / 3.14159 + 0.3).floor() as i32).rem_euclid(2) == 0; let mut c = if l < 0.23 { rgb(0xb4472a) } else if l < 0.29 { rgb(0xd6b45c) } else if ray { rgb(0xb98a3a).lerp(rgb(0x7a4a2c), ss(0.3, 1.0, l)) } else { rgb(0x3a6a72).lerp(rgb(0x24405a), ss(0.3, 1.0, l)) };
                    let w = -0.62 + 0.10 * (qq.x * 7.0).sin(); if qq.y < w { c = if qq.y < w - 0.12 { rgb(0x2c4a3a) } else { rgb(0x4c7050) }; } for &(bx0, by, s) in [(-0.34f32, 0.52f32, 0.20f32), (0.10, 0.70, 0.17), (0.42, 0.44, 0.22)].iter() { let u = (qq.x - bx0) / s; let w = (qq.y - by) / s; if u.abs() < 1.0 && (w - 0.55 * u.abs().sqrt() * (1.0 - u.abs() * 0.6) + 0.1).abs() < 0.17 * (1.05 - u.abs()) { c = rgb(0xd2cdbb); } }
                    let gone = ss(0.66, 0.68, fbm(p * 3.4 + vs(2.0), 4)); c = c * (0.62 + 0.6 * h) * (1.0 - 0.6 * ss(0.40, 0.48, jo)); return Mat::new(c.lerp(rgb(0x6f685c) * (0.6 + 0.4 * g), gone)).spec(0.8 * (1.0 - gone) * (0.4 + h), 0.25); }
                let st = ss(0.52, 0.75, fbm(v(p.x * 9.0, p.y * 0.45, p.z * 9.0), 3)); let low = ss(0.30, 0.0, p.y);
                if p.y < 1.26 { let (a, b) = (zz / 0.30, p.y / 0.18); let e = (0.5 - (a.rem_euclid(1.0) - 0.5).abs()).min((0.5 - (b.rem_euclid(1.0) - 0.5).abs()) * 0.6); let t = h3(a.floor() as i32, b.floor() as i32, 9); let gone = t > 0.95; let c = if gone { rgb(0x5a544a) } else { rgb(0x7a5a48).lerp(rgb(0x64483c), t) }; Mat::new(c * (0.6 + 0.5 * g) * (1.0 - 0.55 * ss(0.03, 0.012, e)) * (1.0 - 0.5 * low) * (1.0 - 0.3 * st)).spec(if gone { 0.0 } else { 0.75 }, 0.30) }
                else { let e = fbm(p * 4.0, 4); let peel = ss(0.66, 0.69, e); let edge = bell(e, 0.655, 0.012); let c = rgb(0xa8a390).lerp(rgb(0x6c6656), peel); let c = if p.y < 1.30 { rgb(0x3c2a22) } else { c }; Mat::new(c * (0.6 + 0.5 * g) * (1.0 - 0.38 * st) * (1.0 - 0.4 * edge) * (0.92 + 0.14 * f)) } }
            11 => { let gr = noise(v(p.x * 30.0, p.y * 30.0, p.z * 3.0)); Mat::new(rgb(0x5f4128) * (0.5 + 0.5 * g) * (0.75 + 0.4 * gr)).spec(0.5, 0.35) } 12 => Mat::new(rgb(0x2a2620)).spec(0.6, 0.3), 13 => Mat::new(vs(0.2)).emis(v(0.07, 0.34, 0.13) * (0.35 + 1.1 * ss(1.255, 1.13, p.y)), 1), 14 => Mat::new(vs(0.5)).emis(v(7.0, 5.0, 2.4), 1),
            18 => Mat::new(rgb(0x2a2824) * (0.6 + 0.5 * g)), 15 => { // доска с ключами: крючки, ключи, картонные бирки
                let (a, b) = ((p.x / 0.118).rem_euclid(1.0) - 0.5, (p.y / 0.150).rem_euclid(1.0) - 0.5); let h = h3((p.x / 0.118).floor() as i32, (p.y / 0.150).floor() as i32, 6); let fr = (p.x + 2.80).abs() > 0.27 || (p.y - 1.56).abs() > 0.27; let key = a.abs() < 0.11 && b < 0.30 && b > -0.30 && h > 0.3; let tag = h > 0.62 && (a - 0.16).abs() < 0.13 && b < 0.02 && b > -0.30; Mat::new(if fr { rgb(0x3a2414) } else if tag { rgb(0xb8a884) } else if key { rgb(0xc09a48) } else { rgb(0x6e4c2e) * (0.7 + 0.4 * g) }) } 16 => Mat::new(rgb(0x9a5a3a) * (0.6 + 0.5 * g)), 17 => Mat::new(rgb(0xa06a30)).spec(1.0, 0.2),
            20 => { // колонна: тёмная плитка
                let (a, b) = ((p.x + p.z) / 0.085, p.y / 0.085); let e = (0.5 - (a.rem_euclid(1.0) - 0.5).abs()).min(0.5 - (b.rem_euclid(1.0) - 0.5).abs()); let t = h3(a.floor() as i32, b.floor() as i32, 13); let gone = t > 0.965; let c = if gone { rgb(0x6a6458) } else { rgb(0x3f5a62).lerp(rgb(0x2c4048), t) }; Mat::new(c * (0.65 + 0.5 * g) * (1.0 - 0.45 * ss(0.12, 0.05, e))).spec(if gone { 0.0 } else { 0.95 }, 0.22) }
            21 => Mat::new(rgb(0x6f6a60) * (0.5 + 0.5 * g)).spec(0.3, 0.4), 22 => Mat::new(rgb(0x2e3134) * (0.6 + 0.4 * g)).spec(1.0, 0.25), 23 => Mat::new(rgb(0xa0a4a8)).spec(1.6, 0.2), 24 => { let q = (p.z / 0.055).rem_euclid(1.0); Mat::new(rgb(0x2c2a28) * if q < 0.5 { 1.0 } else { 0.35 }).spec(0.5, 0.35) }
            25 => { let q = v(p.x, p.y - 2.48, 0.0); let l = q.len(); let hand = cap(q, vs(0.0), v(-0.035, 0.055, 0.0), 0.010) < 0.0 || cap(q, vs(0.0), v(0.015, -0.095, 0.0), 0.008) < 0.0; let c = if l > 0.118 { rgb(0x2a2622) } else if hand { rgb(0x15120f) } else { rgb(0xcac4b0) }; Mat::new(c).emis(if l < 0.118 && !hand { v(0.10, 0.10, 0.08) } else { vs(0.0) }, 1) }
            26 => Mat::new(rgb(0x6f7a78) * (0.6 + 0.4 * g)).spec(1.2, 0.28), 27 => Mat::new(rgb(0x8a6a44) * (0.7 + 0.3 * g)), 31 => { let ru = ss(0.55, 0.7, g); Mat::new(rgb(0x7a4a34).lerp(rgb(0x5a4a40), ru) * (0.7 + 0.4 * f)) } 32 => Mat::new(rgb(0x1c1510)), 33 => Mat::new(rgb(0x2f5a30) * (0.6 + 0.6 * g)).spec(0.9, 0.28), 34 => Mat::new(rgb(0x4a3a28)), 35 => Mat::new(rgb(0x8a7a34) * (0.6 + 0.5 * g)).spec(0.3, 0.4),
            40 => Mat::new(vs(0.8)).emis(v(2.6, 2.3, 1.6), 0), 41 => Mat::new(vs(0.8)).emis(v(1.7, 1.5, 1.05), 1), _ => Mat::new(vs(0.03)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { let (m, _) = mid(m); match m { 1 => { let z = -p.z; let b = ((1.7 / (GZ - z).max(1.0)).atan() - (1.35 / z).atan()) * 0.5; floor_n(p, 0.13, 0.022, 0.035) + v(0.0, 0.0, (b * 0.8).min(0.0)) }, 2 => floor_n(p, 0.10, 0.03, 0.05), 10 => rough_n(p, n, 19.0, 0.10), 20 => { let t = h3(((p.x + p.z) / 0.085).floor() as i32, (p.y / 0.085).floor() as i32, 21) - 0.5; let u = h3((p.y / 0.085).floor() as i32, ((p.x + p.z) / 0.085).floor() as i32, 22) - 0.5; let a = v(t * 0.10, u * 0.10, t * 0.10); a - n * a.dot(n) } 11 => rough_n(p, n, 26.0, 0.08), _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.018).exp() }
}
fn main() {
    let mut tr = vec![]; tree(&mut tr, v(-1.55, 0.9, 0.0), 0.05, 1.05, 0.13, 6, 11); tree(&mut tr, v(1.35, 0.9, 0.0), -0.08, 0.95, 0.11, 6, 29); tree(&mut tr, v(-2.9, 0.9, 0.0), 0.12, 0.9, 0.10, 5, 41);
    let mut lv = vec![]; for i in 0..26 { let t = i as f32 / 25.0; let a = i as f32 * 2.399; let y = 0.72 + 0.72 * t; let c = v(-0.02 + 0.07 * t, y, 0.0); let r = 0.27 * (1.0 - 0.45 * t); let up = 0.10 + 0.16 * h1(i as f32 * 3.0 + 1.0); let d = v(a.cos(), 0.0, a.sin()); let e = c + d * r + v(0.0, up - 0.10 * (1.0 - t), 0.0); let n = (v(0., 1., 0.) - d * 0.5).norm(); lv.push((c + d * 0.05, e, n)); }
    let dn = v(0., -1., 0.); let mut l = vec![];
    let l0 = Light { c: v(0., H - 0.135, -3.75), u: v(0.17, 0., 0.), w: v(0., 0., 0.17), n: dn, col: v(24., 21., 14.5), layer: 0 }; l.push(l0); let l1 = Light { c: v(0., H - 0.135, -9.05), u: v(0.17, 0., 0.), w: v(0., 0., 0.17), n: dn, col: v(13., 11.4, 8.0), layer: 1 }; l.push(l1);
    let lv1 = Light { c: v(-1.86, 1.12, -4.42), u: v(0.07, 0., 0.), w: v(0., 0., 0.07), n: dn, col: v(70., 50., 24.), layer: 1 }; l.push(lv1); l.push(Light { c: v(-1.95, 1.75, -4.75), u: v(0.0, 0.2, 0.), w: v(0., 0., 0.4), n: v(1., -0.1, 0.).norm(), col: v(3.4, 2.4, 1.1), layer: 1 }); l.extend(bulb(v(-2.35, 1.95, -4.9), 0.05, v(260., 168., 70.), 1));
    // улица: большое холодное окно
    let st = Light { c: v(0., 1.45, -11.86), u: v(1.45, 0., 0.), w: v(0., 1.25, 0.), n: v(0., -0.05, 1.).norm(), col: v(6.6, 14.5, 30.0), layer: 2 }; l.push(st);
    l.push(Light { c: v(0.5, 2.62, -17.0), u: v(0.14, 0., 0.), w: v(0., 0., 0.12), n: dn, col: v(260., 190., 105.), layer: 2 });
    let cab = Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(5.0, 4.4, 3.3), layer: 3 }; l.push(cab);
    let js = Light { col: st.col * 0.36, ..st }; // фигурам — контровой, вполсилы
    run_air("lobby", &T { l, tr, lv }, CORR, Air { bloom: [0.5, 0.6, 0.75, 0.0], haze: vec![Haze { layer: 2, col: v(0.022, 0.058, 0.13), k: 0.055, z0: 4.5, y0: 1.5, yw: 1.6, zm: 12.5 }], json: vec![l0, l1, js, cab] });
}
