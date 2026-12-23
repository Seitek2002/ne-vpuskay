//! Жилой этаж панельки: двери с дерматином и глазками, почтовые ящики, велосипед, санки, коврики, провода, голая лампочка,
//! из приоткрытой двери — синий свет телевизора.
use art::prelude::*;
#[path = "../shared/wor2.rs"] mod wor2; use wor2::*;
struct T { l: Vec<Light> }
const W: f32 = 1.38; const H: f32 = 2.60; const DW: f32 = 0.43; const DH: f32 = 2.03;
/// двери: сторона, центр по z, вид обивки, номер
const DOORS: [(f32, f32, u32, u32); 9] = [(-1.0, 3.30, 0, 46), (-1.0, 6.70, 1, 47), (1.0, 9.6, 2, 49), (-1.0, 10.2, 3, 48), (1.0, 13.1, 0, 50), (-1.0, 13.9, 2, 51), (1.0, 16.9, 1, 52), (-1.0, 17.6, 3, 53), (1.0, 20.5, 2, 54)];
/// приоткрытая дверь справа: петля у ближнего края
const OZ: f32 = 6.05; const OA: f32 = 0.62;
/// стёганый дерматин: высота подушки 0..1 по (u,y)
fn quilt(u: f32, y: f32) -> f32 { let s = 0.205; let a = (u + y * 0.72) / s; let b = (u - y * 0.72) / s; let f = |t: f32| { let q = (t - t.floor() - 0.5).abs() * 2.0; 1.0 - q * q * q }; (f(a) * f(b)).max(0.0).sqrt() }
/// дверное полотно в своих координатах: u вдоль (−DW..DW), y, n — наружу в коридор
fn leaf(u: f32, y: f32, n: f32, kd: u32) -> D {
    let mut r = D::new(); let b = v(u, y - DH * 0.5, n); if b.len() > 1.7 { r.add(b.len() - 1.5, 40); return r; }
    let pad = if kd != 3 && n > -0.02 && n < 0.09 { 0.028 * quilt(u, y - 0.1) * ss(DW - 0.02, DW - 0.10, u.abs()) * ss(0.03, 0.12, y) * ss(DH - 0.03, DH - 0.12, y) } else if kd == 3 { let e = (DW - 0.10 - u.abs()).min(0.30 - ((y - 0.62).abs() - 0.10).max(0.0)).max((DW - 0.10 - u.abs()).min(0.42 - (y - 1.48).abs())); -0.010 * ss(0.0, 0.02, e) } else { 0.0 };
    r.add((bx(b, vs(0.0), v(DW, DH * 0.5, 0.022), 0.006) - pad.max(-0.012)) * 0.8, 40 + kd);
    // глазок, ручка, замок, номер
    r.add((v(u, y - 1.52, (n - 0.044) * 0.8).len() - 0.022) * 0.9, 45); r.add(bx(v(u - DW + 0.075, y - 1.0, n - 0.034), vs(0.0), v(0.022, 0.10, 0.012), 0.004), 45); r.add(cap(v(u, y, n), v(DW - 0.075, 1.03, 0.08), v(DW - 0.19, 1.03, 0.08), 0.011).min(cap(v(u, y, n), v(DW - 0.075, 1.03, 0.03), v(DW - 0.075, 1.03, 0.08), 0.011)), 45); r.add(bx(v(u, y - 1.70, n - 0.046), vs(0.0), v(0.062, 0.042, 0.014), 0.004), 46);
    r
}
fn wheel(q: V3, r0: f32) -> D { // колесо в плоскости yz
    let mut r = D::new(); let l = (q.y * q.y + q.z * q.z).sqrt(); if (l - r0).max(q.x.abs() - 0.05).max(0.0) > 0.15 { r.add((l - r0).max(q.x.abs() - 0.05), 50); return r; }
    let a = l - r0 + 0.017; r.add((a * a + q.x * q.x).sqrt() - 0.019, 50); r.add(((l - r0 + 0.045) * (l - r0 + 0.045) + q.x * q.x).sqrt() - 0.010, 51); r.add((l - 0.022).max(q.x.abs() - 0.045), 51);
    let n = 14.0; let an = q.z.atan2(q.y); let k = 6.28318 / n; let a = an - (an / k).round() * k; let s = v(q.x, l * a.sin(), 0.0).len() - 0.0032; if l < r0 - 0.03 { r.add(s * 0.9, 51); } r
}
fn bike(p: V3) -> D { // x — от стены в коридор (0 у стены), z вперёд к лифту
    let mut r = D::new(); let b = bx(p, v(0.14, 0.55, 0.0), v(0.36, 0.62, 0.95), 0.0); if b > 0.2 { r.add(b, 52); return r; } let q = p.rotz(0.10); let x0 = 0.10;
    let rw = v(q.x - x0, q.y - 0.33, q.z + 0.52); r.join(wheel(rw, 0.33)); // передняя вилка чуть повёрнута
    let hd = v(x0, 0.0, 0.42); let f = ry(q, hd, -0.38); r.join(wheel(v(f.x, f.y - 0.33, f.z - 0.12), 0.33)); let t = |a: V3, b: V3, k: f32| cap(q, a, b, k); let tf = |a: V3, b: V3, k: f32| cap(f, a, b, k);
    let (bb, st, ht, hb, ra) = (v(x0, 0.29, -0.09), v(x0, 0.80, -0.26), v(x0, 0.82, 0.36), v(x0, 0.68, 0.40), v(x0, 0.33, -0.52));
    let fr = t(bb, st, 0.016).min(t(st, ht, 0.016)).min(t(bb, hb, 0.018)).min(t(ra + v(0.03, 0., 0.), bb, 0.010)).min(t(ra + v(-0.03, 0., 0.), bb, 0.010)).min(t(ra + v(0.03, 0., 0.), st, 0.009)).min(t(ra + v(-0.03, 0., 0.), st, 0.009)); r.add(fr, 52);
    r.add(tf(v(0., 0.92, -0.08), v(0., 0.66, 0.0), 0.017), 52); for s in [-1.0f32, 1.0] { r.add(tf(v(0.035 * s, 0.66, 0.0), v(0.035 * s, 0.33, 0.12), 0.011), 52); let g = v(0.29 * s, 0.98, -0.20); r.add(bez(f, v(0., 0.97, -0.06), v(0.22 * s, 1.05, 0.02), g, 0.010, 0.011), 51); r.add(tf(g, g + v(0.02 * s, -0.01, -0.09), 0.016), 50); }
    r.add(smax(ell(q, v(x0, 0.90, -0.30), v(0.085, 0.035, 0.14)), -(q.y - 0.875), 0.02), 50); r.add(cyl(v(q.z + 0.09, q.x - x0, q.y - 0.29), vs(0.0), 0.085, 0.008), 51); r.add(t(v(x0 + 0.03, 0.29, -0.09), v(x0 + 0.05, 0.14, -0.02), 0.009), 51); r.add(bx(q, v(x0 + 0.09, 0.14, -0.02), v(0.045, 0.012, 0.04), 0.004), 50);
    // фара и крыло
    r.add(sph(f, v(0.0, 0.80, 0.10), 0.045), 53); let l = v(0.0, f.y - 0.33, f.z - 0.12); let fl = l.len() - 0.375; r.add(((fl * fl + (f.x.abs() - 0.02).max(0.0).powi(2)).sqrt() - 0.004).max(-(f.y - 0.42 + (f.z - 0.12) * 0.3)) * 0.8, 52); r
}
fn sled(p: V3) -> D { // санки стоят у стены полозьями к коридору: x от стены, y вверх, z вдоль
    let mut r = D::new(); let b = bx(p, v(0.10, 0.48, 0.0), v(0.18, 0.55, 0.26), 0.0); if b > 0.2 { r.add(b, 55); return r; } let q = p.rotz(0.13) - v(0.03, 0.0, 0.0);
    for i in 0..5 { r.add(bx(q, v(0.02, 0.50, -0.14 + 0.07 * i as f32), v(0.009, 0.36, 0.024), 0.004), 55 + (i % 3) as u32 * 256 * 90); } for y in [0.24f32, 0.72] { r.add(cap(q, v(0.04, y, -0.17), v(0.04, y, 0.17), 0.010), 56); }
    for s in [-1.0f32, 1.0] { let z = 0.17 * s; r.add(cap(q, v(0.17, 0.10, z), v(0.17, 0.80, z), 0.011), 56); r.add(bez(q, v(0.17, 0.80, z), v(0.17, 1.02, z), v(0.03, 0.98, z), 0.011, 0.011), 56); for y in [0.24f32, 0.72] { r.add(cap(q, v(0.04, y, z), v(0.17, y + 0.02, z), 0.009), 56); } }
    // верёвка
    r.add(bez(q, v(0.03, 0.98, -0.17), v(0.26, 0.55, 0.0), v(0.03, 0.98, 0.17), 0.007, 0.007), 57); r
}
fn boxes(p: V3) -> D { // блок почтовых ящиков: x от стены
    let mut r = D::new(); let c = v(0.075, 1.36, 0.0); let b = bx(p, c, v(0.075, 0.42, 0.62), 0.0); if b > 0.15 { r.add(b, 60); return r; }
    r.add(bx(p, c - v(0.012, 0., 0.), v(0.075, 0.42, 0.62), 0.006), 60); r.add(bx(p, c + v(0.01, 0.435, 0.0), v(0.10, 0.012, 0.64), 0.004), 60);
    let (cz, cy) = (0.31, 0.28); let i = ((p.z + 0.62) / cz).floor().max(0.0).min(3.0); let j = ((p.y - 0.94) / cy).floor().max(0.0).min(2.0); let q = v(p.x - 0.150, p.y - 0.94 - (j + 0.5) * cy, p.z + 0.62 - (i + 0.5) * cz);
    let g = h3(i as i32, j as i32, 4); let open = i == 1.0 && j == 2.0; if !open { let bent = if g > 0.8 { 0.10 } else { 0.0 }; r.add(bx(q.rotz(-bent), vs(0.0), v(0.006, 0.125, 0.140), 0.004), 61); r.add(bx(q, v(0.010, 0.085, 0.0), v(0.007, 0.012, 0.085), 0.003), 60); r.add(cyl(v(q.y + 0.02, q.x - 0.012, q.z - 0.10), vs(0.0), 0.014, 0.006), 45);
        if g > 0.52 && g < 0.72 { r.add(bx(q.rotz(0.75), v(0.075, 0.062, 0.01), v(0.055, 0.014, 0.06), 0.004), 62); } }
    else { let dz = q.z + 0.14; let d = v(q.x, q.y, dz).roty(-1.25); r.add(bx(d, v(0.0, 0.0, 0.14), v(0.005, 0.125, 0.14), 0.003), 61); }
    r
}
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn far(&self) -> f32 { 27.0 }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let zz = -z; let ax = p.x.abs(); let sg = if p.x < 0.0 { -1.0f32 } else { 1.0 }; r.add(p.y, 1); r.add(H - p.y, 2); r.add(z + 24.5, 3);
        // правая стена с открытым проёмом
        let wn = if W - ax < 0.1 { 0.006 * (fbm(p * 1.7, 2) - 0.5) } else { 0.0 }; let mut wl = W - ax + wn; if sg > 0.0 && (zz - OZ).abs() < 1.2 { let hole = bx(p, v(W + 0.8, DH * 0.5, -OZ), v(1.0, DH * 0.5, DW), 0.0); wl = wl.max(-hole); if ax > W { r.add((2.6 - ax).abs() + 0.01, 4); } } r.add(wl, 3);
        if ax > 0.55 || p.y > 1.8 || p.y < 0.3 {
            // плинтус, стык панелей
            r.add(bx(v(ax, p.y, 0.0), v(W, 0.05, 0.0), v(0.018, 0.05, 99.0), 0.004).max(if sg > 0.0 { DW + 0.02 - (zz - OZ).abs() } else { -9.0 }), 5);
            // двери
            for &(s, dz, kd, _) in DOORS.iter() { if s != sg { continue; } let u = zz - dz; let b = (u.abs() - DW - 0.12).max(W - 0.2 - ax); if b > 0.4 { r.add(b - 0.1, 5); continue; } let n = W - ax; r.add(frame(u, p.y, n), 5); let mut l = leaf(-u * 1.0, p.y, n - 0.012, kd); l.m = if l.m == 46 || l.m == 45 { l.m } else { l.m }; r.join(l); }
            if sg > 0.0 { let u = zz - OZ; let n = W - ax; if (u.abs() - DW).max(-n) < 0.8 { r.add(frame(u, p.y, n), 5); let q = p - v(W - 0.01, 0.0, -(OZ - DW)); let (s, c) = OA.sin_cos(); // полотно: направление вдоль от петли (−sin, −cos) в (x,z)
                let al = -q.x * s - q.z * c; let nn = -q.x * c + q.z * s; r.join(leaf(al - DW, p.y, nn, 2)); } }
            // коврики
            for &(s, dz, a) in [(-1.0f32, 3.30f32, 0.05f32), (-1.0, 6.70, -0.12), (1.0, 9.6, 0.1)].iter() { if s == sg { r.add(bxr(p, v(s * 1.06, 0.008, -dz), v(0.20, 0.011, 0.33), 0.006, a) * 0.9, 6); } }
            // предметы у стен
            if sg > 0.0 { let mut b = bike(v(W - p.x, p.y, p.z + 4.55)); b.d *= 0.95; r.join(b); let mut b = boxes(v(W - p.x, p.y, p.z + 3.02)); b.d *= 0.95; r.join(b); } else { let mut b = sled(v(W + p.x, p.y, p.z + 4.42)); b.d *= 0.95; r.join(b); 
                // электрощит
                let c = v(-W + 0.03, 1.45, -5.35); let b = bx(p, c, v(0.05, 0.42, 0.34), 0.008); r.add(b, 7); if b < 0.1 { r.add(bx(p, c + v(0.052, 0.0, 0.0), v(0.006, 0.39, 0.31), 0.004), 7); r.add(bx(p, c + v(0.062, 0.02, 0.24), v(0.012, 0.05, 0.012), 0.004), 45); } 
                // трость и галоши у второй двери
                r.add(bx(p, v(-1.12, 0.05, -7.35), v(0.13, 0.05, 0.05), 0.03), 50); r.add(bx(p, v(-1.13, 0.05, -7.50), v(0.13, 0.05, 0.05), 0.03), 50); }
            // стояк и труба у потолка справа
            r.add((v(p.x + 1.27, p.y - 2.47, 0.0).len() - 0.032) * 0.95, 8); if sg < 0.0 { r.add(cyl(p, v(-1.28, 1.3, -8.35), 0.045, 1.4), 8); } else { r.add(cyl(p, v(1.27, 1.3, -7.6), 0.055, 1.4), 8); }
        } else { r.add(0.55 - ax + 0.02, 9); }
        // провода под потолком: провисают между скобами
        if p.y > 2.0 { let zf = (zz - 1.4).rem_euclid(1.6) / 1.6 - 0.5; for i in 0..4 { let fi = i as f32; let x = 0.93 + 0.055 * fi + 0.02 * (zz * 1.3 + fi * 2.0).sin(); let sag = (0.05 + 0.035 * h3(i, ((zz - 1.4) / 1.6).floor() as i32, 3)) * (1.0 - 4.0 * zf * zf); r.add((v(p.x - x, p.y - H + 0.05 + 0.02 * fi + sag, 0.0).len() - 0.010) * 0.85, 9); } r.add(bx(v(p.x, p.y, (zf.abs() - 0.5) * 1.6), v(1.01, H - 0.05, 0.0), v(0.14, 0.05, 0.012), 0.004), 8);
            // оборванная петля
            r.add(bez(p, v(0.98, H - 0.1, -4.0), v(0.70, 1.75, -4.55), v(1.05, H - 0.1, -5.1), 0.009, 0.009) * 0.95, 9);
            // балки-стыки плит
            let q = (zz + 0.3).rem_euclid(3.2) - 1.6; r.add(bx(v(p.x, p.y, q), v(0., H, 0.), v(W, 0.012, 0.05), 0.006), 2);
            // лампочка на шнуре
            r.add(cap(p, v(0.02, H, -3.75), v(0.05, 2.33, -3.75), 0.006), 9); r.add(cyl(p, v(0.05, 2.30, -3.75), 0.021, 0.035), 9); r.add(cone(p, v(0.05, 2.245, -3.75), v(0.05, 2.18, -3.75), 0.018, 0.036), 20);
            // плафоны дальше
            for (i, &lz) in [-9.3f32, -14.6, -20.0].iter().enumerate() { r.add(cyl(p, v(0.0, H - 0.02, lz), 0.15, 0.022), 8); r.add(ell(p, v(0.0, H - 0.05, lz), v(0.125, 0.07, 0.125)), 21 + i as u32); } } else { r.add(2.08 - p.y, 9); }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let (m, a) = mid(m); let g = fbm(p * 2.9, 4); let f = noise(p * 40.0); let zz = -p.z; let sg = if p.x < 0.0 { -1.0f32 } else { 1.0 };
        match m {
            1 => { // линолеум «под паркет», стёртый посередине, мокрые следы
                let w = 0.115; let c = (p.x / w).floor(); let sh = h1(c + 3.0) * 0.6; let k = ((p.z + sh) / 0.62).floor(); let e = ((p.x / w).rem_euclid(1.0) - 0.5).abs(); let e2 = (((p.z + sh) / 0.62).rem_euclid(1.0) - 0.5).abs(); let ed = ss(0.44, 0.49, e).max(ss(0.485, 0.498, e2)); let t = h3(c as i32, k as i32, 7); let gr = noise(v(p.x * 60.0, t * 40.0, p.z * 4.0));
                let worn = ss(0.42, 0.62, fbm(v(p.x * 1.5, 3.0, p.z * 0.6), 4) + 0.10 * bell(p.x, 0.0, 0.7)); let wet = ss(0.50, 0.62, fbm(v(p.x * 1.2 + 9.0, 0.0, p.z * 0.6), 4)); let dirt = ss(0.75, 1.35, p.x.abs());
                let c = rgb(0x7a4a2c).lerp(rgb(0x5c3620), t) * (0.75 + 0.4 * gr) * (1.0 - 0.5 * ed); let c = c.lerp(rgb(0x6d6252), worn * 0.75) * (0.55 + 0.6 * g) * (1.0 - 0.45 * dirt) * (1.0 - 0.3 * wet); Mat::new(c).spec((1.3 + 2.0 * wet) * (1.0 - 0.45 * dirt) * (1.0 - 0.3 * ed), mix(0.26, 0.12, wet)) }
            2 => { let st = ss(0.52, 0.72, fbm(v(p.x * 1.6 + 5.0, 0.0, p.z * 1.6), 5)); let rim = bell(fbm(v(p.x * 1.6 + 5.0, 0.0, p.z * 1.6), 5), 0.53, 0.03); Mat::new(rgb(0xa39c86).lerp(rgb(0x6d5530), st * 0.6 + rim * 0.4) * (0.55 + 0.5 * g)) }
            3 | 4 => { // масляная краска до 1.45 м, побелка выше
                let line = 1.45; let e = fbm(v(p.x * 5.0, p.y * 5.0, p.z * 5.0), 4); let e = e + 0.09 * ss(0.6, 0.0, p.y) + 0.16 * (noise(p * 0.9 + vs(4.0)) - 0.62); let peel = ss(0.63, 0.66, e); let st = ss(0.52, 0.75, fbm(v(p.x * 9.0, p.y * 0.45, p.z * 9.0), 3)); let low = p.y < line; let low_d = ss(0.35, 0.0, p.y);
                let mut c = if low { rgb(0x4e7068).lerp(rgb(0x3e5c57), g) } else { rgb(0xb3a888).lerp(rgb(0x968a68), g) }; if (p.y - line).abs() < 0.016 { c = rgb(0x5a3026); } c = c.lerp(rgb(0x9c927c), peel * 0.9); let edge = bell(e, 0.628, 0.012); c = c * (1.0 - 0.5 * edge) * (0.62 + 0.5 * g) * (1.0 - 0.42 * st) * (1.0 - 0.55 * low_d) * (0.92 + 0.14 * f);
                // исцарапанные надписи и следы у дверей
                let j = ss(0.016, 0.006, ((zz + 0.3).rem_euclid(3.2) - 1.6).abs()); c = c * (1.0 - 0.55 * j); Mat::new(c).spec(if low { 0.55 * (1.0 - peel) } else { 0.0 }, 0.42) }
            5 => { let ru = ss(0.60, 0.70, fbm(p * 7.0, 4)); Mat::new(rgb(0x5d4433).lerp(rgb(0x9a8c74), ru * 0.6) * (0.6 + 0.5 * g)).spec(0.35, 0.42) }
            6 => { let q = ((p.z * 34.0).sin() * (p.x * 34.0).sin()).abs(); Mat::new(rgb(0x5a3d30).lerp(rgb(0x3b4a3c), ss(0.24, 0.27, ((-p.z - 3.3).abs() - 0.0).min(((-p.z - 6.7)).abs()))) * (0.4 + 0.5 * q) * (0.6 + 0.5 * g)) }
            7 => { let warn = v(0.0, p.y - 1.62, zz - 5.33); let c = rgb(0x6f7a70) * (0.6 + 0.5 * g); let tri = warn.y > -0.06 && warn.z.abs() < (0.07 - warn.y) * 0.6 && warn.y < 0.07; let c = if tri && n.x > 0.7 { if warn.z.abs() < (0.045 - warn.y) * 0.5 && warn.y > -0.045 && !(warn.z.abs() < 0.012) { rgb(0xb89a2a) } else { rgb(0x1a1810) } } else { c }; let ru = ss(0.62, 0.74, fbm(p * 6.0, 4)); Mat::new(c.lerp(rgb(0x55301a), ru)).spec(0.3, 0.42) }
            8 => { let ru = ss(0.55, 0.70, fbm(p * 6.0, 4)); Mat::new(rgb(0x8f8a78).lerp(rgb(0x5a351c), ru * 0.8) * (0.55 + 0.5 * g)).spec(0.35, 0.42) } 9 => Mat::new(rgb(0x17171a)).spec(0.25, 0.4),
            40 | 41 | 42 | 43 => { // дерматин: коричневый, бордо, чёрно-синий; 43 — крашеное дерево
                let mut u = 0.0; let mut y = p.y; let mut best = 9.0; for &(s, dz, _, _) in DOORS.iter() { if s == sg && (zz - dz).abs() < best { best = (zz - dz).abs(); u = -(zz - dz); } } if sg > 0.0 && (zz - OZ).abs() < 0.8 { let q = p - v(W - 0.01, 0.0, -(OZ - DW)); let (s, c) = OA.sin_cos(); u = -q.x * s - q.z * c - DW; y = p.y; }
                if m == 43 { let gr = noise(v(u * 40.0, y * 2.5, 1.0)); return Mat::new(rgb(0x6b6a50) * (0.5 + 0.45 * g) * (0.85 + 0.2 * gr)).spec(0.4, 0.4); }
                let c = rgb([0x5a3220, 0x5a1c1e, 0x2c3a35][(m - 40) as usize]); let q = quilt(u, y - 0.1); let s = 0.205; let (qa, qb) = ((u + (y - 0.1) * 0.72) / s, (u - (y - 0.1) * 0.72) / s); let ed = u.abs() < DW - 0.07 && y > 0.10 && y < DH - 0.1; let nail = ed && ((qa - qa.round()).abs() * s < 0.017 && (qb - qb.round()).abs() * s < 0.017); let rim = ((u.abs() - (DW - 0.045)).abs() < 0.010 && (y / 0.075).fract() < 0.35) || ((y - DH + 0.05).abs() < 0.010 && (u / 0.075).rem_euclid(1.0) < 0.35);
                let cr = ss(0.62, 0.72, ridge(v(u * 7.0, y * 7.0, 3.0), 4)); let tear = ss(0.80, 0.82, fbm(v(u * 5.0 + m as f32 * 3.0, y * 5.0, 8.0), 3) + 0.10 * ss(0.5, 0.0, y)); if nail || rim { return Mat::new(rgb(0xb08a48) * 0.9).spec(1.2, 0.25); }
                Mat::new((c * (0.55 + 0.75 * g) * (0.16 + 0.98 * q * q) * (1.0 - 0.35 * cr)).lerp(rgb(0xa8946a), tear * 0.8)).spec(0.95 * (1.0 - tear), 0.34) }
            45 => Mat::new(rgb(0xa08a58) * (0.5 + 0.5 * g)).spec(1.4, 0.24),
            46 => { let mut num = 0; let mut u = 0.0; let mut best = 9.0; for &(s, dz, _, k) in DOORS.iter() { if s == sg && (zz - dz).abs() < best { best = (zz - dz).abs(); u = sg * (zz - dz) * -1.0; num = k; } } let mut x = -u * sg / 0.09 + 0.5; if sg > 0.0 && (zz - OZ).abs() < 0.8 { let q = p - v(W - 0.01, 0.0, -(OZ - DW)); let (s, c) = OA.sin_cos(); x = (q.x * s + q.z * c + DW) / 0.09 + 0.5; num = 45; } let y = (1.735 - p.y) / 0.07; let on = digit(num / 10, x * 2.0 / 0.9, y) || digit(num % 10, (x - 0.5) * 2.0 / 0.9, y); Mat::new(if on { rgb(0x20201c) } else { rgb(0xbdb08a) * (0.6 + 0.4 * g) }).spec(0.4, 0.35) }
            50 => Mat::new(rgb(0x1c1b1a) * (0.7 + 0.5 * g)).spec(0.25, 0.45), 51 => { let ru = ss(0.50, 0.68, fbm(p * 14.0, 3)); Mat::new(rgb(0xa8a69c).lerp(rgb(0x6a3a1c), ru) * 0.7).spec(1.3 * (1.0 - 0.7 * ru), 0.28) } 52 => { let ru = ss(0.58, 0.70, fbm(p * 11.0, 3)); Mat::new(rgb(0x8a2a1c).lerp(rgb(0x4e2a16), ru) * (0.7 + 0.5 * g)).spec(0.9, 0.32) } 53 => Mat::new(rgb(0xc0bcb0)).spec(2.0, 0.15),
            55 => { const C: [u32; 3] = [0xa8402a, 0xb8923a, 0x3f7a86]; Mat::new(rgb(C[((a * 2.9) as usize).min(2)]).lerp(rgb(0x7a6a50), ss(0.52, 0.66, fbm(p * 12.0, 3)) * 0.8) * (0.6 + 0.5 * g)).spec(0.3, 0.4) } 56 => Mat::new(rgb(0x9a988e) * (0.5 + 0.5 * g)).spec(1.2, 0.28), 57 => Mat::new(rgb(0xb0a488) * 0.7),
            60 | 61 => { let ru = ss(0.60, 0.72, fbm(p * 7.0, 4)); let q = v(0.0, p.y - 0.94, p.z + 3.02 + 0.62); let (i, j) = ((q.z / 0.31).floor(), (q.y / 0.28).floor()); let mut c = rgb(0x3f6f86).lerp(rgb(0x35586a), h3(i as i32, j as i32, 2)) * (0.6 + 0.5 * g); if m == 61 { let (x, y) = (((q.z / 0.31).fract() - 0.30) / 0.36, (0.62 - (q.y / 0.28).fract()) / 0.30); let nn = 45 + (i + (2.0 - j) * 4.0) as u32; if n.x < -0.5 && (digit(nn / 10, x * 2.1, y) || digit(nn % 10, (x - 0.5) * 2.1, y)) { c = rgb(0xd8d2bc) * 0.85; } } let brn = if i == 3.0 && j == 0.0 { ss(0.35, 0.65, noise(p * 9.0)) } else { 0.0 }; Mat::new(c.lerp(rgb(0x55301a), ru).lerp(rgb(0x14120f), brn)).spec(0.6, 0.36) }
            62 => { let l = if (p.z * 160.0).sin() > 0.2 { 0.6 } else { 1.0 }; Mat::new(rgb(0x9a9078) * l * (0.6 + 0.4 * g)) }
            20 => Mat::new(vs(0.8)).emis(v(13.0, 10.2, 5.6), 0), 21 => Mat::new(vs(0.8)).emis(v(5.2, 4.3, 2.6), 1), 22 => Mat::new(vs(0.8)).emis(v(0.10, 0.08, 0.05), 1), 23 => Mat::new(vs(0.8)).emis(v(2.4, 2.0, 1.2), 1), _ => Mat::new(vs(0.05)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { let (m, _) = mid(m); match m { 1 => floor_n(p, 0.13, 0.022, 0.045), 3 => rough_n(p, n, 17.0, 0.11), 40..=42 => rough_n(p, n, 42.0, 0.14), 60 | 61 | 7 => rough_n(p, n, 7.0, 0.10), 8 => rough_n(p, n, 24.0, 0.16), 6 => rough_n(p, n, 70.0, 0.4), _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.05).exp() }
}
/// наличник и порог
fn frame(u: f32, y: f32, n: f32) -> f32 { let b = v(u, y, n); let o = bx(b, v(0.0, DH * 0.5, 0.0), v(DW + 0.10, DH * 0.5 + 0.10, 0.034), 0.006); let i = bx(b, v(0.0, DH * 0.5 - 0.3, 0.0), v(DW + 0.006, DH * 0.5 + 0.306, 0.5), 0.0); smax(o, -i, 0.003).min(bx(b, v(0.0, 0.012, 0.0), v(DW, 0.018, 0.06), 0.004)) }
fn main() {
    let dn = v(0., -1., 0.); let bc = v(0.05, 2.19, -3.75); let mut l = bulb(bc, 0.03, v(660., 505., 275.), 0);
    let l1 = Light { c: v(0., H - 0.13, -9.3), u: v(0.11, 0., 0.), w: v(0., 0., 0.11), n: dn, col: v(98., 80., 48.), layer: 1 }; l.push(l1); let l2 = Light { c: v(0., H - 0.13, -20.0), u: v(0.11, 0., 0.), w: v(0., 0., 0.11), n: dn, col: v(50., 41., 25.), layer: 1 }; l.push(l2);
    // телевизор в квартире: светит сквозь проём наружу
    let tv = Light { c: v(2.4, 1.15, -6.35), u: v(0., 0.42, 0.), w: v(0.10, 0., 0.5), n: v(-1.0, 0.0, 0.10).norm(), col: v(24., 50., 96.), layer: 2 }; l.push(tv);
    let cab = Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(5.0, 4.4, 3.3), layer: 3 }; l.push(cab);
    // для фигур: лампочка одной лампой
    let j0 = Light { c: bc, u: v(0.5, 0., 0.), w: v(0., 0., 0.5), n: dn, col: v(4.4, 3.4, 1.85), layer: 0 }; let jt = Light { c: v(1.2, 1.2, -6.2), ..tv }; let jt = Light { col: tv.col * 0.15, ..jt };
    run_air("flats", &T { l }, CORR, Air { bloom: [1.0, 0.7, 0.4, 0.0], haze: vec![Haze { layer: 1, col: v(0.020, 0.017, 0.011), k: 0.10, z0: 5.0, y0: 2.0, yw: 1.4, zm: 30.0 }], json: vec![j0, l1, l2, jt, cab] });
}
