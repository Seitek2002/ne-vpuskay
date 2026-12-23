//! Технический этаж: бетон, трубы, кабельный лоток, мокрый пол, аварийная лампа вдали.
use art::prelude::*;
struct T { l: Vec<Light> }
const W: f32 = 1.25; const H: f32 = 2.55;
impl World for T {
    fn lights(&self) -> &[Light] { &self.l }
    fn map(&self, p: V3) -> D {
        let mut r = D::new(); let z = p.z; if z > -1.55 { return D { d: 0.02 + (z + 1.55).abs(), m: 0 }; }
        let pud = 0.0; r.add(p.y - pud, 1); r.add(H - p.y, 2);
        let wn = if W - p.x.abs() < 0.12 { 0.010 * (fbm(p * 2.2, 3) - 0.5) } else { 0.0 }; r.add(W - p.x.abs() + wn, 3); r.add(z + 27.0, 3);
        // пилястры и балки каждые 3 м
        let zz = (z + 100.0).rem_euclid(3.0) - 1.5; r.add(bx(v(p.x.abs(), p.y, zz), v(W, 1.3, 0.0), v(0.07, 1.4, 0.14), 0.012), 3); r.add(bx(v(p.x, p.y, zz), v(0.0, H, 0.0), v(W, 0.13, 0.12), 0.01), 2);
        // трубы слева
        let q = v(p.x + 1.02, p.y - 2.12, 0.0); let zf = (z + 100.0).rem_euclid(1.7) - 0.85; let pr = 0.115 + if zf.abs() < 0.035 { 0.022 } else { 0.0 }; r.add(((q.x * q.x + q.y * q.y).sqrt() - pr) * 0.9, 4);
        r.add((v(p.x + 1.13, p.y - 1.86, 0.0).len() - 0.045) * 0.95, 5); r.add((v(p.x + 1.16, p.y - 1.75, 0.0).len() - 0.028) * 0.95, 4);
        r.add((v(p.x - 1.04, p.y - 2.2, 0.0).len() - 0.085 - if zf.abs() < 0.03 { 0.018 } else { 0.0 }) * 0.9, 4); r.add((v(p.x - 1.12, p.y - 1.98, 0.0).len() - 0.05) * 0.95, 5);
        // отводы вниз
        r.add(cyl(p, v(-1.13, 0.9, -3.4), 0.05, 1.0), 5); r.add(cyl(p, v(-1.02, 2.12, -2.35), 0.135, 0.10), 4); for i in 0..3 { r.add(cyl(p, v(1.13, 1.6, -3.0 - 0.13 * i as f32), 0.035, 0.62), 5); r.add(cyl(p, v(1.13, 0.4, -3.0 - 0.13 * i as f32), 0.035, 0.42), 5); }
        // щитки
        r.add(bx(p, v(1.16, 1.15, -3.12), v(0.10, 0.34, 0.30), 0.012), 6); r.add(bx(p, v(-1.18, 1.25, -4.2), v(0.08, 0.20, 0.16), 0.012), 6); r.add(bx(p, v(1.18, 1.3, -7.6), v(0.08, 0.28, 0.2), 0.012), 6);
        // кабельный лоток на потолке
        let t = bx(v(p.x + 0.42, p.y - 2.36, 0.0), vs(0.0), v(0.19, 0.045, 9.0), 0.004); let inn = bx(v(p.x + 0.42, p.y - 2.40, 0.0), vs(0.0), v(0.175, 0.05, 9.0), 0.004); let ru = bx(v(p.x + 0.42, p.y - 2.33, (z + 100.0).rem_euclid(0.16) - 0.08), vs(0.0), v(0.18, 0.008, 0.012), 0.003); r.add(smax(t, -inn, 0.004).min(ru), 7);
        for i in 0..4 { let x = -0.55 + 0.075 * i as f32; r.add((v(p.x - x - 0.012 * (z * 1.7 + i as f32).sin(), p.y - 2.375 - 0.01 * (z * 1.1 + i as f32 * 2.0).sin(), 0.0).len() - 0.017) * 0.9, 8); }
        // светильники
        for i in 0..4 { let c = v(0.22, H - 0.16, -3.7 - 6.0 * i as f32); let b = (p - c).len() - 0.7; if b > r.d { continue; } r.add(bx(p, c + v(0., 0.035, 0.), v(0.36, 0.03, 0.07), 0.01), 7); r.add(cap(p, c - v(0.31, 0.012, 0.), c + v(0.31, -0.012, 0.), 0.026), 10 + i as u32); }
        r.add(bx(p, v(0.0, 2.2, -21.5), v(0.05, 0.05, 0.05), 0.02), 20);
        r
    }
    fn surf(&self, p: V3, _n: V3, m: u32) -> Mat {
        let g = fbm(p * 3.1, 4); let s = fbm(v(p.x * 2.0, p.y * 0.6, p.z * 2.0) + vs(7.0), 4); let f = noise(p * 40.0);
        match m {
            1 => { let wet = ss(0.46, 0.60, fbm(v(p.x * 0.9, 0.0, p.z * 0.7), 4)); let cr = ss(0.90, 0.97, ridge(v(p.x * 1.4, 0.0, p.z * 1.4), 3)); let jo = ss(0.02, 0.008, ((p.z + 100.0).rem_euclid(2.4) - 1.2).abs()); let c = rgb(0x5d5a52) * (0.55 + 0.6 * g) * (0.8 + 0.3 * f) * (1.0 - 0.6 * cr) * (1.0 - 0.7 * jo); Mat::new(c * (1.0 - 0.55 * wet)).spec(0.35 + 0.65 * wet, mix(0.60, 0.36, wet)) }
            2 => Mat::new(rgb(0x4c4a45) * (0.5 + 0.7 * g)), 
            3 => { let low = ss(0.95, 0.75, p.y + 0.2 * (s - 0.5)); let st = ss(0.52, 0.72, fbm(v(p.x * 9.0, p.y * 0.5, p.z * 9.0), 3)) * ss(0.2, 2.2, p.y); let rust = ss(0.62, 0.76, s); let c = rgb(0x8d897d).lerp(rgb(0x4e4a42), low * 0.8) * (0.62 + 0.55 * g) * (1.0 - 0.45 * st) * (0.88 + 0.2 * f); Mat::new(c.lerp(rgb(0x5a3420), rust * 0.5)) }
            4 => { let r = ss(0.42, 0.62, fbm(p * 6.0, 4)); Mat::new(rgb(0x6d665c).lerp(rgb(0x6a3a20), r) * (0.6 + 0.6 * g)).spec(0.5 * (1.0 - 0.7 * r), 0.42) }
            5 => Mat::new(rgb(0x77736a) * (0.5 + 0.7 * g)).spec(0.4, 0.4), 6 => { let e = ss(0.58, 0.72, fbm(p * 8.0, 3)); Mat::new(rgb(0x7f8078).lerp(rgb(0x55301c), e) * (0.6 + 0.5 * g)).spec(0.2, 0.5) }
            7 => Mat::new(rgb(0x3b3a37) * (0.6 + 0.6 * g)).spec(0.3, 0.5), 8 => Mat::new(rgb(0x1a1a1b)).spec(0.2, 0.5),
            10 => Mat::new(vs(0.8)).emis(v(9., 9.5, 10.), 0), 11 => Mat::new(vs(0.8)).emis(v(7., 7., 6.8), 1), 12..=13 => Mat::new(vs(0.5)).emis(vs(0.35), 1), 20 => Mat::new(vs(0.5)).emis(v(6.0, 1.3, 0.2), 2), _ => Mat::new(vs(0.1)) }
    }
    fn bump(&self, p: V3, n: V3, m: u32) -> V3 { let k = match m { 1 => 0.05, 3 => 0.18, 4 => 0.22, 6 => 0.05, _ => 0.0 }; if k == 0.0 { return vs(0.0); } let f = if m == 1 { 5.0 } else { 26.0 }; let a = v(noise(p * f) - 0.5, noise(p * f + vs(9.1)) - 0.5, noise(p * f + vs(21.7)) - 0.5); (a - n * a.dot(n)) * k * 2.0 }
    fn fog(&self, t: f32) -> f32 { (-t * 0.05).exp() }
}
fn main() {
    let dn = v(0., -1., 0.); let mut l = vec![]; let y = H - 0.21;
    l.push(Light { c: v(0.22, y, -3.7), u: v(0.31, 0., 0.), w: v(0., 0., 0.05), n: dn, col: v(62., 64., 66.), layer: 0 }); l.push(Light { c: v(0.22, y, -9.7), u: v(0.31, 0., 0.), w: v(0., 0., 0.05), n: dn, col: v(46., 46., 45.), layer: 1 });
    l.push(Light { c: v(0., 2.12, -21.4), u: v(0.08, 0., 0.), w: v(0., 0.08, 0.), n: v(0., -0.5, 0.86).norm(), col: v(90., 20., 3.), layer: 2 });
    // свет из кабины
    l.push(Light { c: v(0., 2.2, -1.62), u: v(0.6, 0., 0.), w: v(0., 0.12, 0.), n: v(0., -0.35, -0.93).norm(), col: v(5.0, 4.4, 3.3), layer: 3 });
    run_world("tech", &T { l }, CORR);
}
