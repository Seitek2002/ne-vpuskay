//! Общие детали коридоров (office, hotel, hospital, tech2): шрифт 5x7, микрорельеф пола, дерево, потёки, 2D-SDF.
#![allow(dead_code)]
use art::prelude::*;
/// повтор с шагом per: (локальная координата -per/2..per/2, номер)
#[inline(always)] pub fn rep(x: f32, per: f32) -> (f32, i32) { let k = (x / per).round(); (x - k * per, k as i32) }
/// прямоугольник (расстояние со знаком)
#[inline(always)] pub fn b2(x: f32, y: f32, hx: f32, hy: f32) -> f32 { let (a, b) = (x.abs() - hx, y.abs() - hy); let (c, d) = (a.max(0.0), b.max(0.0)); a.max(b).min(0.0) + (c * c + d * d).sqrt() }
/// вытягивание 2D-формы: h = |ось| - половина толщины
#[inline(always)] pub fn ext(d: f32, h: f32) -> f32 { let (c, e) = (d.max(0.0), h.max(0.0)); d.max(h).min(0.0) + (c * c + e * e).sqrt() }
#[inline(always)] pub fn l2(a: f32, b: f32) -> f32 { (a * a + b * b).sqrt() }
#[inline(always)] pub fn rnd(p: V3, s: i32) -> f32 { h3((p.x * 7000.0).floor() as i32 + s * 7919, (p.y * 7000.0).floor() as i32 - s * 131, (p.z * 7000.0).floor() as i32 + s * 977) }
/// случайный наклон микрограни: ax поперёк коридора, az вдоль. Большой az даёт вертикально вытянутые блики.
pub fn micro(p: V3, ax: f32, az: f32) -> V3 {
    let g = |s: i32| (rnd(p, s) + rnd(p, s + 1) + rnd(p, s + 2) - 1.5) * 2.0; let r = rnd(p, 11); let k = if r < 0.22 { 2.3 } else if r < 0.6 { 1.0 } else { 0.55 };
    v(g(1) * ax * k, 0.0, g(5) * az * k)
}
/// мелкий рельеф: шум частоты f
pub fn rough3(p: V3, n: V3, f: f32) -> V3 { let a = v(noise(p * f) - 0.5, noise(p * f + vs(9.1)) - 0.5, noise(p * f + vs(21.7)) - 0.5); a - n * a.dot(n) }
/// древесина: u поперёк волокон, w вдоль, s — затравка. 0..1
pub fn wood(u: f32, w: f32, s: f32) -> f32 {
    let n = fbm(v(u * 7.0, w * 0.9, s * 3.7), 3); let r = ((u * 60.0 + n * 26.0 + s * 5.0).sin() * 0.5 + 0.5).powf(1.6); let f = noise(v(u * 260.0, w * 7.0, s)); sat(0.30 + 0.45 * r * (0.5 + n) + 0.30 * f)
}
/// потёки: полосы вниз от y0, 0..1 (a — координата вдоль стены)
pub fn drips(a: f32, y: f32, y0: f32, s: f32) -> f32 {
    let t = y0 - y; if t < 0.0 { return 0.0; } let n = fbm(v(a * 5.0, s, y * 0.25), 3); let h = fbm(v(a * 17.0, s + 3.0, y * 0.4), 3); let len = 0.25 + 2.2 * fbm(v(a * 2.3, s + 9.0, 0.0), 2);
    ss(0.44, 0.66, n * 0.5 + h * 0.5) * ss(len, len * 0.2, t)
}
/// трещины 0..1
pub fn cracks(p: V3, f: f32, w: f32) -> f32 { let q = p * f + (v(fbm(p * f * 1.7, 2), fbm(p * f * 1.7 + vs(4.0), 2), fbm(p * f * 1.7 + vs(8.0), 2)) - vs(0.5)) * 0.50; let c = cell(q); ss(w, w * 0.2, c.1) * ss(0.48, 0.64, noise(p * f * 0.6 + vs(3.3))) }
/// ржавое/мокрое кольцевое пятно вокруг центра: (внутри, кромка)
pub fn ring(a: f32, b: f32, r: f32, s: f32) -> (f32, f32) { let d = l2(a, b) + (fbm(v(a * 6.0, b * 6.0, s), 3) - 0.5) * r * 1.1; (ss(r, r * 0.8, d), ss(r * 0.16, 0.0, (d - r * 0.9).abs())) }
fn glyph(c: char) -> [u8; 7] { match c {
    '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E], '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E], '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F], '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
    '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02], '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E], '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E], '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E], '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
    'А' => [0x04, 0x0A, 0x11, 0x11, 0x1F, 0x11, 0x11], 'Б' => [0x1F, 0x10, 0x10, 0x1E, 0x11, 0x11, 0x1E], 'В' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E], 'Г' => [0x1F, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10],
    'Д' => [0x06, 0x0A, 0x0A, 0x0A, 0x0A, 0x1F, 0x11], 'Е' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F], 'Ж' => [0x15, 0x15, 0x0E, 0x04, 0x0E, 0x15, 0x15], 'И' => [0x11, 0x11, 0x13, 0x15, 0x19, 0x11, 0x11],
    'К' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11], 'Л' => [0x07, 0x09, 0x09, 0x09, 0x09, 0x09, 0x11], 'М' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11], 'Н' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
    'О' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], 'П' => [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11], 'Р' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10], 'С' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
    'Т' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04], 'У' => [0x11, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x1C], 'Х' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11], 'Щ' => [0x15, 0x15, 0x15, 0x15, 0x15, 0x1F, 0x01],
    'Ы' => [0x11, 0x11, 0x11, 0x19, 0x15, 0x15, 0x19], 'Э' => [0x0E, 0x11, 0x01, 0x07, 0x01, 0x11, 0x0E], 'Я' => [0x0F, 0x11, 0x11, 0x0F, 0x05, 0x09, 0x11], 'Й' => [0x0A, 0x04, 0x11, 0x13, 0x15, 0x19, 0x11], '-' => [0, 0, 0, 0x1F, 0, 0, 0], _ => [0; 7] } }
/// надпись: u,w в 0..1 по всей ширине/высоте (w вниз). 1 — буква
pub fn txt(s: &str, u: f32, w: f32) -> f32 {
    if u < 0.0 || u >= 1.0 || w < 0.0 || w >= 1.0 { return 0.0; } let n = s.chars().count() as f32; let x = u * (6.0 * n - 1.0); let c = (x / 6.0) as usize; let k = (x - c as f32 * 6.0) as u32; if k > 4 { return 0.0; }
    let g = glyph(s.chars().nth(c).unwrap_or(' ')); if g[(w * 7.0) as usize] >> (4 - k) & 1 == 1 { 1.0 } else { 0.0 }
}
/// лист бумаги со строчками текста: (0..1, 0..1) → цвет-множитель
pub fn page(u: f32, w: f32, s: f32) -> f32 { let l = (w * 24.0).floor(); let t = (w * 24.0).fract(); let ink = if t > 0.3 && t < 0.75 && u > 0.1 && u < 0.5 + 0.42 * h3(l as i32, s as i32, 3) && w > 0.08 && w < 0.86 { 0.45 } else { 0.0 }; 1.0 - ink }
/// расстояние до верёвки/провода с провисом между точками (квадратичная Безье), дёшево
pub fn wire(p: V3, a: V3, b: V3, sag: f32, r: f32) -> f32 { bez(p, a, (a + b) * 0.5 - v(0., sag * 2.0, 0.), b, r, r) }
/// лужи: список (x, z, rx, rz); >0 внутри, ~0 на кромке
pub fn puddles(p: V3, l: &[(f32, f32, f32, f32)]) -> f32 {
    let mut m = -1.0f32; for q in l { m = m.max(1.0 - l2((p.x - q.0) / q.2, (p.z - q.1) / q.3)); }
    m + 0.95 * (fbm(v(p.x * 2.6, 3.0, p.z * 1.7), 4) - 0.5)
}
/// источник размазанного блика на полу: центр, полуразмер по x и z, цвет*сила, слой
#[derive(Clone, Copy)] pub struct Glare { pub c: V3, pub hx: f32, pub hz: f32, pub col: V3, pub layer: usize }
/// Вертикальный блик ламп на мокром полу, посчитанный аналитически (без шума трассировки). Слой выбирается случайно для каждого луча,
/// поэтому в среднем каждый слой получает свою долю. tx/tz — наклон микрорельефа, gl — глянец 0..1.3, ax/az — ширина и вытянутость.
pub fn glare(p: V3, tx: f32, tz: f32, gl: f32, ax: f32, az: f32, src: &[Glare]) -> (V3, usize) {
    let r = rnd(p, 77); let (la, q) = if r < 0.42 { (0, 0.42) } else if r < 0.84 { (1, 0.42) } else { (2, 0.16) }; let e = v(0.0, EYE_H, 0.0); let d = p - e; let vv = (-d).norm(); let mut o = vs(0.0);
    for s in src { if s.layer != la { continue; } let t = (s.c.y - p.y) / (-d.y).max(0.05); let q = p + v(d.x, -d.y, d.z) * t; let c = v(q.x.clamp(s.c.x - s.hx, s.c.x + s.hx), s.c.y, q.z.clamp(s.c.z - s.hz, s.c.z + s.hz)); let h = (c - p).norm() + vv; let sx = h.x / h.y - tx; let sz = h.z / h.y - tz; let a = (sx / ax) * (sx / ax) + (sz / az) * (sz / az); o += s.col / ((1.0 + a) * (1.0 + a)); }
    let fr = 0.12 + 0.88 * (1.0 - vv.y).powi(4); let o = o * (gl * (0.45 + 1.3 * fr) / q); let m = o.maxc(); (if m > 0.49 { o * (0.49 / m) } else { o }, la)
}
