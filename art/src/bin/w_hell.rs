//! Подвал ниже первого этажа: бетон прорастает плотью и корнями, рёбра-арки, сосуды на стенах, красное свечение из глубины, чёрная вода на полу.
use art::prelude::*;
#[path = "../shared/wor2.rs"] mod wor2; use wor2::*;
struct T { l: Vec<Light>, /// таблица корней по глубине, шаг 1 см: отступ от стены, высота, толщина
    rt: Vec<[V3; 9]> }
const W: f32 = 1.36; const H: f32 = 2.62; const RIB: f32 = 1.62; const RZ: f32 = 2.42;
/// сколько плоти в этом месте 0..1: чем глубже, тем больше
fn flesh(p: V3) -> f32 { let zz = -p.z; let deep = ss(1.0, 11.0, zz); let n = fbm(v(p.x * 1.1 + 3.0, p.y * 1.3, p.z * 0.95), 3); ss(0.60 - 0.42 * deep, 0.70 - 0.40 * deep, n + 0.10 * ss(1.7, 2.5, p.y) + 0.10 * ss(0.5, 0.0, p.y)) }
/// толщина нароста на стене
fn grow(p: V3, k: f32) -> f32 { if k <= 0.0 { return 0.0; } let a = noise(v(p.x * 3.0, p.y * 3.2, p.z * 2.6)); let b = noise(v(p.x * 7.0 + 5.0, p.y * 6.0, p.z * 7.0)); k * (0.050 + 0.115 * a * a + 0.035 * b) }
/// сеть вен: 1 на жиле
fn veins(p: V3, f: f32) -> f32 { let w = v(noise(p * 2.2) - 0.5, noise(p * 2.2 + vs(5.0)) - 0.5, noise(p * 2.2 + vs(9.0)) - 0.5) * 0.35; let r = ridge((p + w) * f, 2); ss(0.86, 0.97, r) }
/// корень вдоль коридора: стена sg, базовая высота, размах, толщина, фаза
const ROOTS: [(f32, f32, f32, f32, f32, f32); 9] = [(-1.0, 1.95, 0.20, 0.060, 0.3, 0.9), (-1.0, 2.35, 0.10, 0.085, 2.0, 0.6), (-1.0, 0.62, 0.26, 0.042, 4.0, 1.1), (-1.0, 0.16, 0.08, 0.070, 1.2, 0.8), (1.0, 2.22, 0.16, 0.080, 1.0, 0.7), (1.0, 1.55, 0.30, 0.040, 3.1, 1.0), (1.0, 0.20, 0.10, 0.075, 5.0, 0.75), (1.0, 0.85, 0.22, 0.034, 0.6, 1.3), (-1.0, 1.30, 0.32, 0.030, 5.4, 1.2)];
/// светящиеся пузыри: место и радиус
const SAC: [(f32, f32, f32, f32); 7] = [(1.15, 1.02, -4.72, 0.135), (1.20, 0.78, -4.98, 0.085), (-1.14, 1.72, -4.85, 0.125), (-1.05, 2.28, -7.6, 0.15), (1.15, 0.75, -8.3, 0.15), (-1.15, 1.6, -10.6, 0.16), (1.1, 2.1, -12.4, 0.17)];
fn roots() -> Vec<[V3; 9]> { (0..2800).map(|i| { let zz = i as f32 * 0.01; let mut o = [vs(0.0); 9]; for (j, &(_, y, am, th, ph, fr)) in ROOTS.iter().enumerate() { let f = zz * fr; let yy = y + am * (f * 1.3 + ph).sin() + am * 0.45 * (f * 3.1 + ph * 2.0).sin(); let xx = W - 0.05 - 0.05 * (f * 1.9 + ph * 3.0).sin() - th * 0.4; o[j] = v(xx, yy, th * (0.55 + 0.75 * noise(v(zz * 1.4, j as f32 * 7.0, 1.0))) * ss(1.0, 5.0, zz + 2.0)); } o }).collect() }
fn rib(ax: f32, y: f32, dz: f32, s: f32, h: f32) -> f32 { // арка-ребро: от пола по стене к середине потолка
    let q = v(ax, y, dz); let w = 0.055 * (s * 2.0 - 1.0); let a = v(1.16, -0.1, 0.02 + w); let b = v(1.13, 1.35, -0.05); let c = v(0.93, 2.20, 0.0 + w); let e = v(0.20 + 0.22 * h, 2.47, 0.06 - w);
    let d1 = cone3(q, a, b, 0.115, 0.075, 0.082); let d2 = cone(q, b, c, 0.082, 0.070); let d3 = if y < 1.75 { 2.12 - y } else { bez(q, c, v(0.72, 2.50, 0.02), e, 0.070, 0.022) }; let m = smin(smin(d1, d2, 0.10), d3, 0.05); m }
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn far(&self) -> f32 { 27.0 }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; } let zz = -z; let ax = p.x.abs(); let sg = if p.x < 0.0 { -1.0f32 } else { 1.0 };
        r.add(p.y, 1);
        // середина коридора пуста: короткий путь
        let core = (0.62 - ax).min(2.02 - p.y); let far = zz > 18.6; if core > 0.12 && !far { r.add(core + 0.02, 9); r.add((20.6 - zz).abs().max(0.02), 9); if p.y > 0.35 { return r; } }
        // стены и потолок с наростами
        let wall = (W - ax).min(H - p.y); if wall < 0.27 { let k = flesh(p); let gr = grow(p, k); let sq = smin(W - ax, H - p.y, 0.05 + 0.30 * k); let vn = if sq - gr < 0.04 && k > 0.0 { 0.014 * veins(p, 1.9) } else { 0.0 }; r.add((sq - gr - vn) * 0.72, if gr + vn > 0.014 { 11 } else if W - ax < H - p.y { 3 } else { 2 }); } else { r.add((wall - 0.21) * 0.95, 9); }
        // подъём плоти у пола
        { let k = ss(3.0, 9.0, zz); let e = (W + 0.02 - ax).max(0.0); if p.y > 0.75 { r.add(p.y - 0.4, 9); } let d = if k <= 0.0 || e > 0.45 || p.y > 0.75 { 9.0 } else { 0.75 } * (p.y - (0.16 + 0.16 * k) * (1.0 - e / (0.30 + 0.12 * k)).max(0.0).powi(2) * (0.4 + 0.9 * if e > 0.45 || p.y > 0.75 { 0.5 } else { noise(p * 2.7) })); if k > 0.0 && e < 0.45 && p.y <= 0.75 { r.adds(d, if d < p.y - 0.01 { 11 } else { r.m }, 0.03); } }
        // рёбра-арки
        let q = (zz - RZ) / RIB; let i = q.round().max(0.0); let dz = (q - i) * RIB; let s = h3(i as i32, if sg > 0.0 { 1 } else { 2 }, 9); if zz < 20.0 { let b = dz.abs() - 0.26; if b > 0.25 { r.add(b, 12); } else { let d = rib(ax, p.y, dz, s, h3(i as i32, if sg > 0.0 { 4 } else { 6 }, 3)); let d = if d < 0.05 { d + 0.010 * (noise(p * 13.0) - 0.5) } else { d }; r.adds(d * 0.88, 12, 0.10 * ss(0.0, 8.0, zz) + 0.035);
            // перепонка между ребром и стеной вверху
            let mb = bx(v(ax, p.y, dz), v(1.25, 2.42, 0.0), v(0.35, 0.26, 0.02), 0.01); if mb < 0.4 { let c = (v(ax, p.y, 0.0) - v(0.60, 1.72, 0.0)).len() - 0.74; let th = (dz + 0.05 * (p.y * 5.0).sin()).abs() - 0.012; r.adds(smax(smax(th, -c, 0.05), 0.5 - ax, 0.05) * 0.8, 13, 0.06); } } if b <= 0.25 { r.add((RIB * 0.5 - dz.abs()).max(0.0) + 0.05, 9); } }
        // корни вдоль стен
        if ax > 0.70 { let row = &self.rt[((zz * 100.0) as usize).min(self.rt.len() - 1)]; for j in 0..9 { if ROOTS[j].0 != sg { continue; } let q = row[j]; let (a, b) = (ax - q.x, p.y - q.y); let l = (a * a + b * b).sqrt(); if l > 0.35 { r.add((l - 0.14) * 0.72, 9); } else { r.adds((l - q.z) * 0.72, 14, 0.035); } } } else { r.add(0.84 - ax, 9); }
        // свисающие корешки с потолка у стен
        if p.y > 1.1 && ax > 0.45 { let c = 0.52; let k = (zz / c).floor(); for m in [k - 1.0, k, k + 1.0] { let h = h3(m as i32, sg as i32 + 3, 31); if h < 0.38 || m < 5.0 { continue; } let zc = (m + 0.5) * c + 0.12 * (h - 0.5); let xc = 0.86 + 0.34 * h1(m * 3.0 + sg); let ln = 0.30 + 0.62 * h1(m * 7.0 + sg * 2.0); let far = ((ax - xc).abs().max((zz - zc).abs()) - 0.13).max(H - ln - p.y - 0.05); if far > 0.12 { r.add(far, 9); continue; } let w = v(0.05 * (p.y * 5.0 + m).sin(), 0.0, 0.05 * (p.y * 4.0 + m * 2.0).cos()); let d = cone(v(ax, p.y, zz) + w, v(xc, H, zc), v(xc - 0.03, H - ln, zc + 0.05), 0.030, 0.006) * 0.8; r.adds(d, 14, 0.03); } }
        // поглощённая дверь слева и щиток справа
        if sg < 0.0 && (zz - 3.72).abs() < 0.8 { let c = v(-W + 0.02, 1.0, -3.69); let d = bx(p, c, v(0.055, 1.02, 0.44), 0.01); let fr = bx(p, c, v(0.085, 1.10, 0.52), 0.01); r.adds(smax(fr, -bx(p, c, v(0.2, 1.03, 0.45), 0.0), 0.01), 21, 0.02); r.adds(d, 20, 0.02); r.add(bx(p, c + v(0.06, 0.52, 0.0), v(0.006, 0.10, 0.17), 0.003), 22); r.add(cap(p, c + v(0.10, 0.02, 0.33), c + v(0.10, 0.02, 0.20), 0.014), 23);
            // щупальца, стянувшие дверь
            r.adds(bez(p, v(-1.34, 2.3, -4.19), v(-1.10, 1.25, -3.87), v(-1.32, 0.42, -3.19), 0.062, 0.040), 11, 0.05); r.adds(bez(p, v(-1.34, 0.05, -4.12), v(-1.14, 0.75, -3.57), v(-1.33, 1.62, -3.17), 0.050, 0.022), 11, 0.05); r.adds(bez(p, v(-1.34, 1.18, -3.12), v(-1.18, 1.00, -3.67), v(-1.33, 1.15, -4.27), 0.034, 0.026), 14, 0.03); }
        if sg > 0.0 && (zz - 3.45).abs() < 0.7 { let c = v(W - 0.03, 1.42, -3.42); r.adds(bx(p, c, v(0.10, 0.30, 0.24), 0.012), 20, 0.012); r.add(bx(p, c + v(-0.10, 0.0, 0.0), v(0.008, 0.27, 0.21), 0.004), 20); for i in 0..4 { let f = i as f32; r.adds(bez(p, c + v(-0.03, -0.28, -0.15 + 0.10 * f), v(1.18 - 0.03 * f, 0.72, -3.50 + 0.07 * f), v(1.34, 0.12 + 0.05 * f, -3.15 - 0.24 * f), 0.026, 0.018), 14, 0.02); } }
        // светящиеся пузыри
        for (i, &(x, y, zc, rr)) in SAC.iter().enumerate() { let c = v(x, y, zc); let b = (p - c).len() - rr; if b > r.d + 0.1 { continue; } let d = ell(p, c, v(rr * 0.9, rr * 1.15, rr)); r.adds(d * 0.9 + 0.006 * (noise(p * 16.0) - 0.5), 30 + i as u32, 0.05); }
        // лампа повисла на проводе
        { let c = v(0.10, 2.36, -3.45); if (p - c).len() < 0.9 { let q = (p - c).rotz(0.22); r.add(bx(q, v(0., 0.035, 0.), v(0.36, 0.028, 0.06), 0.008), 24); r.add(cap(q, v(-0.31, -0.012, 0.), v(0.31, -0.012, 0.), 0.024), 40); r.add(cap(p, c + v(0.33, 0.12, 0.0), v(0.44, H, -3.45), 0.006), 25); r.add(bez(p, c + v(-0.33, -0.04, 0.0), v(-0.42, 2.25, -3.55), v(-0.36, H, -3.5), 0.007, 0.007), 25); } else { r.add((p - c).len() - 0.6, 24); } }
        { let c = v(-0.12, 2.42, -10.6); let b = (p - c).len(); if b < 0.8 { r.add(bx(p, c + v(0., 0.05, 0.), v(0.34, 0.04, 0.07), 0.01), 24); r.add(cap(p, c - v(0.29, 0.012, 0.), c + v(0.29, -0.012, 0.), 0.026), 41); r.adds(bez(p, c + v(0.40, 0.2, 0.05), c + v(0.12, -0.12, 0.02), c + v(0.02, 0.22, -0.02), 0.055, 0.045), 11, 0.04); } else { r.add(b - 0.5, 24); } }
        // глотка в конце: воронка с зубцами-рёбрами, за ней свет
        if zz > 14.5 { let q = v(p.x, p.y - 1.20, 0.0); let l = (q.x * q.x + q.y * q.y * 0.80).sqrt(); let an = q.y.atan2(q.x); let ring = 1.12 - 0.42 * ss(16.0, 20.0, zz) + 0.07 * (an * 9.0 + zz * 1.1).sin() * ss(15.0, 18.0, zz) + 0.05 * (zz * 5.2).sin(); r.adds((ring - l) * 0.62, 11, 0.16); r.add(21.6 - zz, 50); r.add(p.y.max(0.0) + 0.0, 1); }
        r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Mat {
        let g = fbm(p * 3.1, 4); let f = noise(p * 38.0); let zz = -p.z;
        match m {
            1 => { let w = ss(0.40, 0.56, fbm(v(p.x * 1.0 + 5.0, 0.0, p.z * 0.5), 4) + 0.12 * bell(p.x, 0.0, 1.0)); let v0 = veins(v(p.x, 0.0, p.z), 1.7) * ss(3.0, 8.0, zz); let c = rgb(0x3a3630).lerp(rgb(0x3a1a18), ss(2.5, 8.0, zz) * 0.7) * (0.35 + 0.5 * g) * (0.85 + 0.25 * f) * (1.0 - 0.5 * w); Mat::new(c.lerp(rgb(0x140708), v0 * 0.7)).spec((1.1 + 2.3 * w) * (1.0 - 0.3 * v0), mix(0.24, 0.07, w)) }
            2 | 3 => { let st = ss(0.50, 0.72, fbm(v(p.x * 9.0, p.y * 0.5, p.z * 9.0), 3)); let k = flesh(p); let vn = veins(p + vs(0.3), 1.5) * ss(0.0, 7.0, zz + 1.0); let cr = ss(0.90, 0.97, ridge(p * 1.6, 3)); let paint = if m == 3 && p.y < 1.4 { rgb(0x56645a) } else { rgb(0x857f70) }; let e = ss(0.56, 0.62, fbm(p * 4.2, 4)); let c = paint.lerp(rgb(0x6f695c), e) * (0.5 + 0.6 * g) * (1.0 - 0.5 * st) * (1.0 - 0.6 * cr) * (0.9 + 0.2 * f);
                // бетон краснеет и темнеет к наростам, под поверхностью — сосуды
                let c = c.lerp(rgb(0x4a1f1a) * (0.6 + 0.5 * g), sat(k * 6.0 + 0.0).min(0.85)).lerp(rgb(0x3a0c0e), vn * 0.75); Mat::new(c).spec(0.25 + 0.5 * k, 0.4) }
            11 | 13 => { let vn = veins(p, 1.9); let v2 = veins(p * 1.0 + vs(2.0), 4.6); let fat = ss(0.56, 0.72, fbm(p * 5.0 + vs(3.0), 3)); let fib = noise(v(p.x * 16.0, p.y * 5.0, p.z * 16.0)); let c = rgb(0x8a3a30).lerp(rgb(0x541f26), g).lerp(rgb(0xa87458), fat * 0.6) * (0.66 + 0.55 * fib); let c = c.lerp(rgb(0x25090f), sat(vn * 0.85 + v2 * 0.35)); let c = if m == 13 { let (a, b) = (p.x.abs() - 0.60, p.y - 1.72); let an = b.atan2(a); let l = (a * a + b * b).sqrt(); let fb = noise(v(an * 15.0, l * 2.0, p.z)); let hole = ss(0.60, 0.70, fbm(v(an * 5.0, l * 6.0, p.z * 0.3), 3)); rgb(0x7a3a30).lerp(rgb(0x2c0d10), sat(ss(0.35, 0.75, fb) * 0.8 + vn)).lerp(rgb(0xa8705a), hole * 0.5) * (0.55 + 0.6 * ss(0.78, 1.15, l)) } else { c }; Mat::new(c * (0.55 + 0.45 * ss(0.0, 0.5, p.y))).spec(1.0, 0.36) }
            12 => { let st = fbm(v(p.x * 6.0, p.y * 3.0, p.z * 6.0), 4); let low = ss(0.9, 0.0, p.y); let gr = noise(v(p.x * 34.0, p.y * 3.0, p.z * 34.0)); let crk = ss(0.86, 0.95, ridge(v(p.x * 5.0, p.y * 1.5, p.z * 5.0 + 3.0), 3)); let ri = ((zz - RZ) / RIB).round() * 2.0 + if p.x > 0.0 { 1.0 } else { 0.0 }; // сухожилия рваными языками, у каждого ребра свои
                let tg = noise(v(p.x * 26.0, ri * 3.7, p.z * 26.0)); let tg2 = noise(v(p.x * 30.0, ri * 5.1 + 9.0, p.z * 30.0)); let y1 = 1.02 + 0.75 * h1(ri * 3.0 + 1.0); let on = if h1(ri * 7.0 + 2.0) > 0.35 { 1.0 } else { 0.0 }; let band = |c: f32, up: f32, dn: f32| { let d = p.y - c; if d > 0.0 { 1.0 - d / (up * (0.15 + 1.5 * tg * tg)) } else { 1.0 + d / (dn * (0.15 + 1.5 * tg2 * tg2)) } };
                let sin = ss(0.0, 0.25, (band(y1, 0.26, 0.34) * on).max(band(0.0, 0.30, 0.3)).max(band(2.30, 0.2, 0.30)) - 0.35 * noise(p * 21.0));
                let c = rgb(0xc2ae8c).lerp(rgb(0x6a4030), sat(ss(0.42, 0.66, st) * 0.8 + low * 0.6)) * (0.50 + 0.62 * gr) * (1.0 - 0.72 * crk); let c = c.lerp(rgb(0x2a1010), ss(0.60, 0.72, st) * 0.6); Mat::new(c.lerp(rgb(0x6e2a26) * (0.55 + 0.7 * noise(v(p.x * 12.0, p.y * 60.0, p.z * 12.0))), sin * 0.9)).spec(0.75 + 0.4 * sin, 0.34) }
            14 => { let b = noise(v(p.x * 34.0, p.y * 34.0, p.z * 5.0)); let vn = ss(0.55, 0.7, fbm(p * 7.0, 3)); Mat::new(rgb(0x3a2620).lerp(rgb(0x5a2a24), vn) * (0.45 + 0.8 * b)).spec(0.9, 0.34) }
            20 => { let ru = ss(0.46, 0.62, fbm(p * 5.0, 4)); Mat::new(rgb(0x66706a).lerp(rgb(0x55291a), ru) * (0.55 + 0.6 * g)).spec(0.4 * (1.0 - ru), 0.4) } 21 => Mat::new(rgb(0x3c3a34) * (0.6 + 0.6 * g)).spec(0.3, 0.45),
            22 => { let (u, y) = ((-(p.z + 3.69)) * 1.0, 1.52 - p.y); let mn = u > -0.115 && u < -0.045 && y.abs() < 0.012; let one = (u > 0.0 && u < 0.026 && y.abs() < 0.062) || (u > -0.022 && u <= 0.0 && (y + 0.045).abs() < 0.013); let _ = n; Mat::new(if mn || one { rgb(0x1c1412) } else { rgb(0xb8ac86) * (0.45 + 0.6 * g) }).spec(0.3, 0.4) } 23 => Mat::new(rgb(0x9a948a)).spec(1.4, 0.25), 24 => Mat::new(rgb(0x4a4a46) * (0.6 + 0.5 * g)).spec(0.4, 0.4), 25 => Mat::new(rgb(0x141213)),
            30..=36 => { let (x, y, zc, rr) = SAC[(m - 30) as usize]; let q = (p - v(x, y, zc)) / rr; let vn = ss(0.72, 0.95, ridge(p * 9.0 + vs(1.0), 2)); let core = ss(1.35, 0.30, (q - v(0.0, -0.25, 0.0)).len()); let e = v(0.80, 0.105, 0.022) * (0.06 + 1.0 * core * core * core) * (1.0 - 0.88 * vn); Mat::new(rgb(0x5e1f16) * (1.0 - 0.75 * vn) * (0.5 + 0.8 * noise(p * 22.0))).spec(1.4, 0.22).emis(if (p - v(x, y, zc)).len() < rr * 1.18 { e } else { vs(0.0) }, 2) }
            40 => Mat::new(vs(0.8)).emis(v(8.0, 9.4, 8.6), 0), 41 => Mat::new(vs(0.8)).emis(v(4.6, 4.6, 3.8), 1),
            50 => { let q = v(p.x, p.y - 1.2, 0.0); let l = q.len(); let sw = fbm(v(p.x * 2.0, p.y * 2.0, l * 3.0), 3); Mat::new(vs(0.0)).emis(v(5.2, 0.62, 0.14) * ss(1.2, 0.0, l) * (0.55 + 0.8 * sw), 2) } _ => Mat::new(vs(0.02)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { match m { 1 => { let z = -p.z; let b = ((1.4 / (21.0 - z).max(1.0)).atan() - (1.35 / z).atan()) * 0.5; floor_n(p, 0.13, 0.030, 0.07) + v(0.0, 0.0, (b * 0.55).min(0.0)) } 2 | 3 => rough_n(p, n, 22.0, 0.17), 11 | 13 => rough_n(p, n, 19.0, 0.20) + rough_n(p, n, 7.0, 0.08), 12 => rough_n(p, n, 25.0, 0.12) + rough_n(v(p.x, p.y * 0.12, p.z), n, 38.0, 0.20), 14 => rough_n(p, n, 28.0, 0.26), 20 => rough_n(p, n, 8.0, 0.10), 30..=36 => rough_n(p, n, 14.0, 0.10), _ => vs(0.0) } }
    fn fog(&self, t: f32) -> f32 { (-t * 0.040).exp() }
}
fn main() {
    let dn = v(0.10, -1., 0.).norm(); let mut l = vec![];
    let l0 = Light { c: v(0.10, 2.315, -3.45), u: v(0.31, 0.07, 0.), w: v(0., 0., 0.05), n: dn, col: v(70., 81., 73.), layer: 0 }; l.push(l0); let l1 = Light { c: v(-0.12, 2.375, -10.6), u: v(0.29, 0., 0.), w: v(0., 0., 0.05), n: v(0., -1., 0.), col: v(34., 34., 28.), layer: 1 }; l.push(l1);
    let red = Light { c: v(0., 1.15, -19.6), u: v(0.62, 0., 0.), w: v(0., 0.62, 0.), n: v(0., 0., 1.), col: v(66., 7.5, 1.8), layer: 2 }; l.push(red);
    for &(x, y, z, r) in SAC.iter() { let s = if x > 0.0 { -1.0 } else { 1.0 }; l.push(Light { c: v(x + s * (r + 0.03), y, z), u: v(0., r * 0.8, 0.), w: v(0., 0., r * 0.8), n: v(s, 0., 0.25).norm(), col: v(15., 2.2, 0.5), layer: 2 }); }
    let cab = Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(5.0, 4.4, 3.3), layer: 3 }; l.push(cab);
    let sj = Light { c: v(0.95, 1.0, -4.8), u: v(0., 0.2, 0.), w: v(0., 0., 0.2), n: v(-1., 0., 0.), col: v(7., 1.5, 0.4), layer: 2 }; let rj = Light { col: red.col * 0.55, ..red };
    run_air("hell", &T { l, rt: roots() }, CORR, Air { bloom: [0.6, 0.7, 0.9, 0.0], haze: vec![Haze { layer: 2, col: v(0.24, 0.022, 0.007), k: 0.065, z0: 5.5, y0: 1.1, yw: 1.3, zm: 30.0 }], json: vec![l0, l1, rj, sj, cab] });
}
