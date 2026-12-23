//! Базовая математика: вектор, кости, примитивы SDF, шум. Единицы — метры, y вверх, персонаж смотрит в +z.
use std::ops::*;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[inline(always)] pub const fn v(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
#[inline(always)] pub const fn vs(a: f32) -> V3 { V3 { x: a, y: a, z: a } }
/// Цвет из 0xRRGGBB (sRGB) в линейное пространство
pub fn rgb(h: u32) -> V3 {
    let f = |c: u32| { let c = (c & 255) as f32 / 255.0; c.powf(2.2) };
    v(f(h >> 16), f(h >> 8), f(h))
}
impl Add for V3 { type Output = V3; #[inline(always)] fn add(self, o: V3) -> V3 { v(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; #[inline(always)] fn sub(self, o: V3) -> V3 { v(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; #[inline(always)] fn mul(self, o: f32) -> V3 { v(self.x * o, self.y * o, self.z * o) } }
impl Mul<V3> for V3 { type Output = V3; #[inline(always)] fn mul(self, o: V3) -> V3 { v(self.x * o.x, self.y * o.y, self.z * o.z) } }
impl Div<f32> for V3 { type Output = V3; #[inline(always)] fn div(self, o: f32) -> V3 { self * (1.0 / o) } }
impl Neg for V3 { type Output = V3; #[inline(always)] fn neg(self) -> V3 { v(-self.x, -self.y, -self.z) } }
impl AddAssign for V3 { #[inline(always)] fn add_assign(&mut self, o: V3) { *self = *self + o } }
impl V3 {
    #[inline(always)] pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    #[inline(always)] pub fn cross(self, o: V3) -> V3 { v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    #[inline(always)] pub fn len(self) -> f32 { self.dot(self).sqrt() }
    #[inline(always)] pub fn norm(self) -> V3 { self * (1.0 / self.len().max(1e-9)) }
    #[inline(always)] pub fn abs(self) -> V3 { v(self.x.abs(), self.y.abs(), self.z.abs()) }
    /// зеркально по x (для симметричных деталей)
    #[inline(always)] pub fn mx(self) -> V3 { v(self.x.abs(), self.y, self.z) }
    #[inline(always)] pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
    #[inline(always)] pub fn maxc(self) -> f32 { self.x.max(self.y).max(self.z) }
    #[inline(always)] pub fn lum(self) -> f32 { self.x * 0.3 + self.y * 0.59 + self.z * 0.11 }
    #[inline(always)] pub fn rotx(self, a: f32) -> V3 { let (s, c) = a.sin_cos(); v(self.x, c * self.y - s * self.z, s * self.y + c * self.z) }
    #[inline(always)] pub fn roty(self, a: f32) -> V3 { let (s, c) = a.sin_cos(); v(c * self.x + s * self.z, self.y, -s * self.x + c * self.z) }
    #[inline(always)] pub fn rotz(self, a: f32) -> V3 { let (s, c) = a.sin_cos(); v(c * self.x - s * self.y, s * self.x + c * self.y, self.z) }
}
#[inline(always)] pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
#[inline(always)] pub fn sat(x: f32) -> f32 { x.max(0.0).min(1.0) }
#[inline(always)] pub fn ss(a: f32, b: f32, x: f32) -> f32 { let t = sat((x - a) / (b - a)); t * t * (3.0 - 2.0 * t) }
/// колокол: 1 в центре c, 0 дальше w
#[inline(always)] pub fn bell(x: f32, c: f32, w: f32) -> f32 { let t = sat(1.0 - (x - c).abs() / w); t * t * (3.0 - 2.0 * t) }

/// Кость: локальная система координат. l() — из мира в кость, w() — из кости в мир.
#[derive(Clone, Copy, Debug)]
pub struct Bone { pub o: V3, pub x: V3, pub y: V3, pub z: V3 }
impl Default for Bone { fn default() -> Self { Bone { o: vs(0.0), x: v(1., 0., 0.), y: v(0., 1., 0.), z: v(0., 0., 1.) } } }
impl Bone {
    #[inline(always)] pub fn l(&self, p: V3) -> V3 { let d = p - self.o; v(d.dot(self.x), d.dot(self.y), d.dot(self.z)) }
    #[inline(always)] pub fn w(&self, q: V3) -> V3 { self.o + self.x * q.x + self.y * q.y + self.z * q.z }
    #[inline(always)] pub fn wd(&self, q: V3) -> V3 { self.x * q.x + self.y * q.y + self.z * q.z }
    /// дочерняя кость: смещение в локальных координатах + поворот (рад): rx>0 наклон вперёд (к +z), ry>0 поворот влево от персонажа, rz>0 наклон к -x
    pub fn child(&self, off: V3, rx: f32, ry: f32, rz: f32) -> Bone {
        let r = |a: V3| a.rotz(rz).rotx(rx).roty(ry);
        Bone { o: self.w(off), x: self.wd(r(v(1., 0., 0.))), y: self.wd(r(v(0., 1., 0.))), z: self.wd(r(v(0., 0., 1.))) }
    }
}
/// Двухзвенная ИК: возвращает точку локтя/колена. pole — куда сгибать.
pub fn ik(a: V3, t: V3, l1: f32, l2: f32, pole: V3) -> (V3, V3) {
    let mut d = t - a; let mut len = d.len();
    let mx = (l1 + l2) * 0.999; let mut e = t;
    if len > mx { d = d * (mx / len); e = a + d; len = mx; }
    let u = d / len.max(1e-6);
    let c = ((l1 * l1 + len * len - l2 * l2) / (2.0 * l1 * len)).max(-1.0).min(1.0);
    let s = (1.0 - c * c).max(0.0).sqrt();
    let pp = (pole - u * pole.dot(u)).norm();
    (a + u * (l1 * c) + pp * (l1 * s), e)
}
/// Кость, у которой -y направлена от a к b (как у конечностей), z близко к fwd
pub fn limb(a: V3, b: V3, fwd: V3) -> Bone {
    let y = (a - b).norm(); let x = y.cross(fwd).norm(); let z = x.cross(y); Bone { o: a, x, y, z }
}

// ---------- примитивы ----------
#[inline(always)] pub fn sph(p: V3, c: V3, r: f32) -> f32 { (p - c).len() - r }
#[inline(always)] pub fn ell(p: V3, c: V3, r: V3) -> f32 {
    let q = p - c; let a = v(q.x / r.x, q.y / r.y, q.z / r.z); let k0 = a.len();
    if k0 < 0.05 { return -r.x.min(r.y).min(r.z); }
    let b = v(a.x / r.x, a.y / r.y, a.z / r.z); k0 * (k0 - 1.0) / b.len()
}
#[inline(always)] pub fn cap(p: V3, a: V3, b: V3, r: f32) -> f32 {
    let pa = p - a; let ba = b - a; let h = sat(pa.dot(ba) / ba.dot(ba)); (pa - ba * h).len() - r
}
/// капсула с переменным радиусом
#[inline(always)] pub fn cone(p: V3, a: V3, b: V3, r1: f32, r2: f32) -> f32 {
    let pa = p - a; let ba = b - a; let h = sat(pa.dot(ba) / ba.dot(ba)); (pa - ba * h).len() - mix(r1, r2, h)
}
/// то же, но с тремя радиусами (начало, середина, конец) — для мышц
#[inline(always)] pub fn cone3(p: V3, a: V3, b: V3, r1: f32, rm: f32, r2: f32) -> f32 {
    let pa = p - a; let ba = b - a; let h = sat(pa.dot(ba) / ba.dot(ba));
    let r = mix(r1, r2, h) + (rm - (r1 + r2) * 0.5) * 4.0 * h * (1.0 - h); (pa - ba * h).len() - r
}
#[inline(always)] pub fn bx(p: V3, c: V3, b: V3, r: f32) -> f32 {
    let q = (p - c).abs() - b + vs(r);
    v(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).len() + q.maxc().min(0.0) - r
}
/// цилиндр вдоль y
#[inline(always)] pub fn cyl(p: V3, c: V3, r: f32, h: f32) -> f32 {
    let q = p - c; let dx = (q.x * q.x + q.z * q.z).sqrt() - r; let dy = q.y.abs() - h;
    dx.max(dy).min(0.0) + (dx.max(0.0) * dx.max(0.0) + dy.max(0.0) * dy.max(0.0)).sqrt()
}
/// тор в плоскости xz
#[inline(always)] pub fn torus(p: V3, c: V3, r: f32, t: f32) -> f32 {
    let q = p - c; let a = (q.x * q.x + q.z * q.z).sqrt() - r; (a * a + q.y * q.y).sqrt() - t
}
/// трубка по квадратичной кривой Безье (6 отрезков), радиус от r1 к r2
pub fn bez(p: V3, a: V3, b: V3, c: V3, r1: f32, r2: f32) -> f32 {
    let mut d = 1e9f32; let mut q0 = a; let n = 7;
    for i in 1..=n { let t = i as f32 / n as f32; let q1 = a.lerp(b, t).lerp(b.lerp(c, t), t);
        d = d.min(cone(p, q0, q1, mix(r1, r2, (i - 1) as f32 / n as f32), mix(r1, r2, t))); q0 = q1; }
    d
}
#[inline(always)] pub fn smin(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
#[inline(always)] pub fn smax(a: f32, b: f32, k: f32) -> f32 { -smin(-a, -b, k) }

/// Расстояние + номер материала
#[derive(Clone, Copy, Debug)]
pub struct D { pub d: f32, pub m: u32 }
impl D {
    pub fn new() -> D { D { d: 1e9, m: 0 } }
    #[inline(always)] pub fn add(&mut self, d: f32, m: u32) { if d < self.d { self.d = d; self.m = m; } }
    /// гладкое соединение; материал — у ближайшей детали
    #[inline(always)] pub fn adds(&mut self, d: f32, m: u32, k: f32) { if d < self.d { self.m = m; } self.d = smin(self.d, d, k); }
    /// вычесть форму
    #[inline(always)] pub fn cut(&mut self, d: f32, k: f32) { self.d = smax(self.d, -d, k); }
    #[inline(always)] pub fn join(&mut self, o: D) { if o.d < self.d { *self = o; } }
}

// ---------- шум ----------
#[inline(always)] pub fn h3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ (z as u32).wrapping_mul(0xcb1ab31f);
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1e995); h ^= h >> 15; h = h.wrapping_mul(0x2c1b3c6d); h ^= h >> 12;
    (h & 0xffffff) as f32 / 16777215.0
}
#[inline(always)] pub fn h1(x: f32) -> f32 { h3(x.floor() as i32, 17, 91) }
/// value noise 0..1
#[inline(always)] pub fn noise(p: V3) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor()); let (x, y, z) = (fx as i32, fy as i32, fz as i32);
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, w, q) = (s(p.x - fx), s(p.y - fy), s(p.z - fz));
    let l = |zz: i32| mix(mix(h3(x, y, zz), h3(x + 1, y, zz), u), mix(h3(x, y + 1, zz), h3(x + 1, y + 1, zz), u), w);
    mix(l(z), l(z + 1), q)
}
/// фрактальный шум, среднее ~0.5
#[inline(always)] pub fn fbm(p: V3, oct: u32) -> f32 {
    let mut a = 0.5; let mut s = 0.0; let mut q = p; let mut n = 0.0;
    for _ in 0..oct { s += a * noise(q); n += a; a *= 0.5; q = v(q.x * 2.03 + 11.3, q.y * 2.01 + 5.7, q.z * 2.02 + 3.1); } s / n
}
/// гребни: острые складки 0..1
#[inline(always)] pub fn ridge(p: V3, oct: u32) -> f32 {
    let mut a = 0.5; let mut s = 0.0; let mut q = p; let mut n = 0.0;
    for _ in 0..oct { let r = 1.0 - (noise(q) * 2.0 - 1.0).abs(); s += a * r * r; n += a; a *= 0.5; q = v(q.x * 2.03 + 1.3, q.y * 2.01 + 7.7, q.z * 2.02 + 4.1); } s / n
}
/// ячейки Вороного: (расстояние до ближайшей точки, расстояние до границы, случайное число ячейки)
pub fn cell(p: V3) -> (f32, f32, f32) {
    let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
    let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
    for i in -1..=1 { for j in -1..=1 { for k in -1..=1 {
        let (cx, cy, cz) = (x + i, y + j, z + k);
        let q = v(cx as f32 + h3(cx, cy, cz), cy as f32 + h3(cx + 57, cy, cz), cz as f32 + h3(cx, cy + 113, cz));
        let d = (q - p).len(); if d < a { b = a; a = d; id = h3(cx, cy, cz + 7); } else if d < b { b = d; }
    } } }
    (a, b - a, id)
}
