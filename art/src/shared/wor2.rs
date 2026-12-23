//! Общее для w_archive / w_flats / w_lobby / w_hell: запуск с дымкой и свечением ламп, вытянутые блики пола, полезные формы.
#![allow(dead_code)]
use art::prelude::*;
/// Дымка: светящийся воздух слоя `layer`, густеет с глубиной от z0 (метры); y0 — высота, выше/ниже которой слабее, yw — ширина по высоте
#[derive(Clone, Copy)]
pub struct Haze { pub layer: usize, pub col: V3, pub k: f32, pub z0: f32, pub y0: f32, pub yw: f32, /// дальше этой глубины дымка не густеет
    pub zm: f32 }
pub struct Air { /// сила ореола вокруг ярких мест по слоям
    pub bloom: [f32; 4], pub haze: Vec<Haze>, /// какие лампы записать в json (для фигур); пусто — все из мира
    pub json: Vec<Light> }
struct Dull<'a>(&'a dyn World);
impl World for Dull<'_> { fn map(&self, p: V3) -> D { self.0.map(p) } fn surf(&self, p: V3, n: V3, m: u32) -> Mat { let mut a = self.0.surf(p, n, m); a.spec = 0.0; a } fn lights(&self) -> &[Light] { self.0.lights() } fn bump(&self, p: V3, n: V3, m: u32) -> V3 { self.0.bump(p, n, m) } fn fog(&self, t: f32) -> f32 { self.0.fog(t) } fn far(&self) -> f32 { self.0.far() } fn show(&self, m: u32) -> bool { self.0.show(m) } }
struct Pub<'a> { w: &'a dyn World, l: Vec<Light> }
impl World for Pub<'_> { fn map(&self, p: V3) -> D { self.w.map(p) } fn surf(&self, p: V3, n: V3, m: u32) -> Mat { self.w.surf(p, n, m) } fn lights(&self) -> &[Light] { &self.l } }
fn blur(a: &[V3], w: usize, h: usize, s: f32) -> Vec<V3> {
    let r = (s * 2.6).ceil() as i32; let k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * s * s)).exp()).collect(); let sum: f32 = k.iter().sum();
    let pass = |a: &[V3], hor: bool| -> Vec<V3> { let mut o = vec![vs(0.0); w * h]; for y in 0..h as i32 { for x in 0..w as i32 { let mut c = vs(0.0); for i in -r..=r { let (xx, yy) = if hor { (x + i, y) } else { (x, y + i) }; if xx < 0 || yy < 0 || xx >= w as i32 || yy >= h as i32 { continue; } c += a[(yy * w as i32 + xx) as usize] * k[(i + r) as usize]; } o[(y * w as i32 + x) as usize] = c / sum; } } o };
    pass(&pass(a, true), false)
}
/// то же, что run_world, но с дымкой и ореолами: `pv [spp]`, `all [spp]`
pub fn run_air(name: &str, w: &dyn World, vw: View, air: Air) {
    let a: Vec<String> = std::env::args().skip(1).collect(); let t0 = std::time::Instant::now(); let cmd = a.get(0).map(|s| s.as_str()).unwrap_or("pv"); let spp = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(if cmd == "all" { 144 } else { 16 });
    // проба куска кадра: WOR2_VIEW=x0,y0,w,h (только для pv)
    let vw = match std::env::var("WOR2_VIEW") { Ok(q) if cmd == "pv" => { let q: Vec<i32> = q.split(',').filter_map(|s| s.parse().ok()).collect(); View { x0: q[0], y0: q[1], w: q[2] as usize, h: q[3] as usize, near: vw.near } } _ => vw };
    let mut l = render_world(w, vw, spp); let (ww, hh) = (vw.w, vw.h);
    // чистка зерна в бликах: второй проход без бликов даёт чистую поверхность, разница (сами блики) сглаживается вдоль дорожек
    let df = render_world(&Dull(w), vw, (spp / 3).max(9).min(64)); let mk: Vec<f32> = l.mask.iter().map(|m| m.x).collect(); let md: Vec<f32> = l.mask.iter().map(|m| m.y).collect();
    for j in 0..4 { let mut sp: Vec<V3> = (0..ww * hh).map(|i| l.l[j][i] - df.l[j][i]).collect(); for it in 0..2 { let c = sp.clone(); for y in 0..hh as i32 { for x in 0..ww as i32 { let i = (y * ww as i32 + x) as usize; if mk[i] < 0.02 { continue; } let r = if it == 0 { 2 } else { 4 }; let (mut s, mut q) = (vs(0.0), 0.0f32);
        for dy in -r..=r { for dx in -1..=1i32 { let (xx, yy) = (x + dx, y + dy); if xx < 0 || yy < 0 || xx >= ww as i32 || yy >= hh as i32 { continue; } let e = (yy * ww as i32 + xx) as usize; if mk[e] < 0.02 { continue; } let k = (-(dy * dy) as f32 / (0.5 * (r * r) as f32)).exp() * if dx == 0 { 1.0 } else { 0.5 } * (-(md[e] / md[i].max(1e-4) - 1.0).abs() * 6.0).exp(); s += c[e] * (k / mk[e]); q += k; } } sp[i] = s / q * mk[i]; } } }
        for i in 0..ww * hh { if mk[i] >= 0.02 { let c = df.l[j][i] + sp[i]; l.l[j][i] = v(c.x.max(0.0), c.y.max(0.0), c.z.max(0.0)); } } }
    for q in &air.haze { for y in 0..hh { for x in 0..ww { let i = y * ww + x; let t = (l.mask[i].y * 30.0).min(q.zm); let dy = -(vw.y0 as f32 + y as f32) / FOC; let f = 1.0 - (-(t - q.z0).max(0.0) * q.k).exp(); if f <= 0.0 { continue; }
        // высота луча в середине пути сквозь дымку
        let ym = EYE_H + dy * (t + q.z0) * 0.5; let g = (-((ym - q.y0) / q.yw).powi(2)).exp(); l.l[q.layer][i] += q.col * (f * g); } } }
    for j in 0..4 { if air.bloom[j] <= 0.0 { continue; } let br: Vec<V3> = l.l[j].iter().map(|c| { let m = c.maxc(); if m > 0.45 { *c * ((m - 0.45) / m) * (3.0 / m.max(3.0)) } else { vs(0.0) } }).collect();
        let (b1, b2, b3) = (blur(&br, ww, hh, 2.5), blur(&br, ww, hh, 9.0), blur(&br, ww, hh, 28.0)); for i in 0..ww * hh { l.l[j][i] += (b1[i] * 0.10 + b2[i] * 0.16 + b3[i] * 0.22) * air.bloom[j]; } }
    if cmd == "all" { let p = Pub { w, l: if air.json.is_empty() { w.lights().to_vec() } else { air.json } }; l.save(&format!("out/world/{name}"), &p); }
    let mut o = Img::new(ww * 3, hh * 2, [0, 0, 0, 255]); let one = |i: usize| { let mut k = [0.0; 4]; k[i] = 1.4; k };
    for i in 0..4 { let im = l.lit(one(i)); for y in 0..hh { for x in 0..ww { let c = im.px[y * ww + x]; o.px[(y + (i / 2) * hh) * o.w + x + (i % 2) * ww] = c; } } } let im = l.lit([1.15; 4]); o.blit(&im, ww * 2, 0);
    let mut mk = Img::new(ww, hh, [0, 0, 0, 255]); for i in 0..ww * hh { let c = l.mask[i]; mk.px[i] = [l8(c.x * 2.4), l8(c.y), 0, 255]; } o.blit(&mk, ww * 2, hh);
    let p = format!("out/world/pv_{name}.png"); o.save(&p); println!("{p}  {:.1} c", t0.elapsed().as_secs_f32());
}
/// хеш точки 0..1 с очень высокой частотой — внутри пикселя он разный, получается «щётка»
#[inline(always)] pub fn grain(p: V3) -> f32 { h3((p.x * 5170.0) as i32, (p.y * 5170.0) as i32, (p.z * 5170.0) as i32) }
/// нормаль пола с вытянутыми вдоль коридора бликами: lz — длина размаза, lx — ширина, wav — волны/неровности
pub fn floor_n(p: V3, lz: f32, lx: f32, wav: f32) -> V3 {
    let a = grain(p) + grain(p + vs(3.3)) - 1.0; let b = grain(p + vs(7.7)) - 0.5;
    let q = v(p.x * 4.2, 0.0, p.z * 3.1); let wx = noise(q) - 0.5; let wz = noise(q + vs(31.0)) - 0.5; let q2 = q * 3.7; let ux = noise(q2) - 0.5; let uz = noise(q2 + vs(11.0)) - 0.5;
    v(b * lx + (wx + ux * 0.5) * wav * 0.6, 0.0, a * lz + (wz + uz * 0.5) * wav)
}
/// мелкий рельеф для стен
pub fn rough_n(p: V3, n: V3, f: f32, k: f32) -> V3 { let a = v(noise(p * f) - 0.5, noise(p * f + vs(9.1)) - 0.5, noise(p * f + vs(21.7)) - 0.5); (a - n * a.dot(n)) * k * 2.0 }
/// поворот вокруг y
#[inline(always)] pub fn ry(p: V3, c: V3, a: f32) -> V3 { (p - c).roty(a) }
/// коробка с поворотом вокруг y
#[inline(always)] pub fn bxr(p: V3, c: V3, b: V3, r: f32, a: f32) -> f32 { bx(ry(p, c, a), vs(0.0), b, r) }
/// номер материала с «зерном» (до 255): m + 256*g
#[inline(always)] pub fn mg(m: u32, g: f32) -> u32 { m + 256 * ((g * 255.0) as u32) }
#[inline(always)] pub fn mid(m: u32) -> (u32, f32) { (m & 255, (m >> 8) as f32 / 255.0) }
/// 4 лампы-грани вокруг точки: светят почти одинаково во все стороны (голая лампочка)
pub fn bulb(c: V3, r: f32, col: V3, layer: usize) -> Vec<Light> {
    let k = 0.57735f32; let ns = [v(k, k, k), v(-k, -k, k), v(-k, k, -k), v(k, -k, -k)];
    ns.iter().map(|&n| { let t = if n.y.abs() < 0.9 { v(0., 1., 0.) } else { v(1., 0., 0.) }; let u = n.cross(t).norm(); let w = n.cross(u).norm(); Light { c: c + n * r, u: u * r, w: w * r, n, col, layer } }).collect()
}
/// буквы табличек 3x5: только нужные цифры
pub fn digit(n: u32, x: f32, y: f32) -> bool { // x,y 0..1 внутри знакоместа, y вниз
    const G: [u32; 10] = [0b111101101101111, 0b010110010010111, 0b111001111100111, 0b111001111001111, 0b101101111001001, 0b111100111001111, 0b111100111101111, 0b111001001001001, 0b111101111101111, 0b111101111001111];
    if x < 0.0 || y < 0.0 || x >= 1.0 || y >= 1.0 { return false; } let (i, j) = ((x * 3.0) as u32, (y * 5.0) as u32); (G[(n % 10) as usize] >> (14 - (j * 3 + i))) & 1 == 1
}
