//! Демон «Вдова»: парит над полом, истлевшее траурное платье, длинная вуаль, под ней белое вытянутое лицо,
//! которое раскрывается вертикальной пастью; изнутри её раздвигают чужие пальцы.
use art::prelude::*;
#[path = "../shared/dem1.rs"] mod dem1;
use dem1::*;
const DRESS: u32 = 40; const UNDER: u32 = 41; const VEIL: u32 = 42; const HAIRS: u32 = 43; const RAG: u32 = 44; const NAIL: u32 = 45; const TWIG: u32 = 46; const BEAD: u32 = 47; const FING: u32 = 48; const STRING: u32 = 49; const FNAIL: u32 = 50; const LACE: u32 = 51;
const HK: f32 = 0.150; const UA: f32 = 0.39; const FA: f32 = 0.43;
#[derive(Clone, Copy)]
struct Ps { f: f32, /// сдвиг тела по высоте
    dy: f32, lean: f32, sway: f32, head: Bone, /// раскрытие пасти 0..1.2 и вуали 0..1
    op: f32, vo: f32, wr: [V3; 2], hd: [HandP; 2], pole: [V3; 2], glass: f32, eye: V3, fine: f32, blow: f32, feet: bool, seed: u32, /// чужие пальцы в пасти 0..1
    fin: f32, /// сдвиг тела назад
    dz: f32 }
struct Vd { p: Ps, sh: [V3; 2], el: [V3; 2], ua: [Bone; 2], fa: [Bone; 2], hands: [HandG; 2], fing: Vec<HandG>, feet: Vec<HandG>, hair: Strands, rags: Strands, neck: [V3; 3], twig: Strands }
// профиль платья: высота, полуширина по x и z
const PR: [(f32, f32, f32); 12] = [(0.02, 0.345, 0.330), (0.35, 0.285, 0.275), (0.75, 0.200, 0.195), (1.05, 0.136, 0.132), (1.20, 0.090, 0.086), (1.29, 0.069, 0.064), (1.40, 0.090, 0.078), (1.52, 0.122, 0.092), (1.60, 0.122, 0.084), (1.67, 0.080, 0.064), (1.735, 0.047, 0.047), (2.3, 0.04, 0.04)];
fn prof(y: f32) -> (f32, f32) { if y <= PR[0].0 { return (PR[0].1, PR[0].2); } for i in 1..12 { if y < PR[i].0 { let a = PR[i - 1]; let b = PR[i]; let t = (y - a.0) / (b.0 - a.0); let t = mix(t, t * t * (3.0 - 2.0 * t), 0.6); return (mix(a.1, b.1, t), mix(a.2, b.2, t)); } } (0.04, 0.04) }
fn dn0(hy: f32, y: f32) -> f32 { (hy - y) / 0.95 }
fn sharp(n: f32) -> f32 { 1.0 - (n * 2.0 - 1.0).abs() }
// ---------------- лицо (единицы головы) ----------------
/// полуширина разрыва на высоте y
fn slit0(y: f32, op: f32) -> f32 { let t = (y + 0.12) / 0.90; let l = (1.0 - t * t).max(0.0).powf(0.85) * (1.0 + 0.10 * (y * 3.0 + 1.0).sin()); op * (0.36 * l) }
fn slit(y: f32, op: f32) -> f32 { if op < 0.004 { return 0.0; } let t = (y + 0.12) / 0.90; let l = (1.0 - t * t).max(0.0).powf(0.85) * (1.0 + 0.10 * (y * 3.0 + 1.0).sin()); op * (0.36 * l) + (0.030 * (noise(v(y * 9.0, 3.0, 0.0)) - 0.5) + 0.022 * (noise(v(y * 25.0, 9.0, 0.0)) - 0.5)) * sat(op * 3.0) * l }
/// лицевая поверхность: z на средней линии
fn zf(y: f32) -> f32 { let a = 1.0 - ((y - 0.22) / 0.88).powi(2); let b = 1.0 - ((y + 0.44) / 0.70).powi(2); (-0.10 + 0.66 * a.max(0.0).sqrt()).max(0.10 + 0.43 * b.max(0.0).sqrt()) }
fn warp(q: V3, op: f32) -> V3 { let a = q.x.abs(); let h = slit(q.y, op); let k = mix(1.0, 0.80, ss(0.0, 0.50, a - h)); v(a - h * k, q.y, q.z + 0.10 * op * bell(a, h, 0.35) * ss(0.0, 0.3, q.z)) }
fn socket(m: V3) -> f32 { let e = (m - v(0.215, 0.085, 0.60)).rotz(-0.42); let a = ell(e, vs(0.0), v(0.120, 0.185, 0.36)); smin(a, cone(m, v(0.235, -0.04, 0.56), v(0.262, -0.44, 0.44), 0.050, 0.006), 0.06) }
fn vface(q: V3, op: f32, hi: bool) -> D {
    let mut r = D::new(); let b = (q * v(1.0 / (1.0 + 0.35 * op), 1.0, 1.0)).len() - 1.32; if b > 0.35 { return D { d: b, m: SKIN }; } let m = warp(q, op);
    let mut d = ell(m, v(0., 0.22, -0.10), v(0.500, 0.880, 0.660)); d = smin(d, ell(m, v(0., -0.44, 0.10), v(0.315, 0.700, 0.430)), 0.18); d = smin(d, ell(m, v(0., -1.02, 0.30), v(0.12, 0.13, 0.12)), 0.14);
    d = smin(d, cone(m, v(0.17, -0.20, 0.470), v(0.41, -0.06, 0.16), 0.055, 0.060), 0.10); d = smin(d, cone(m, v(0.05, 0.29, 0.555), v(0.36, 0.22, 0.34), 0.040, 0.045), 0.09);
    d = smax(d, -ell(m, v(0.45, -0.48, 0.32), v(0.13, 0.32, 0.24)), 0.14); d = smax(d, -ell(m, v(0.62, 0.30, 0.25), v(0.17, 0.28, 0.24)), 0.12);
    d = smax(d, -socket(m), 0.035);
    d = smin(d, cone(m, v(0.0, 0.20, 0.555), v(0.0, -0.16, 0.600), 0.030, 0.034), 0.07); d = smax(d, -cone(m, v(0.026, -0.165, 0.625), v(0.040, -0.235, 0.575), 0.008, 0.016), 0.012);
    if d < 0.08 { let cr = cell(m * 3.6 + vs(0.5) * noise(m * 6.0)); let near = ss(0.45, 0.0, m.x) * sat(op * 1.5) + 0.35; d += 0.012 * ss(0.045, 0.0, cr.1) * near; d += 0.008 * (ridge(v(m.x * 10.0, m.y * 4.0, m.z * 10.0), 2) - 0.5) - 0.006 * vein(q * 0.15);
        d += 0.010 * bell(m.y, 0.55, 0.25) * (0.5 + 0.5 * (m.y * 60.0 + 4.0 * m.x).sin()).powi(3); if hi { let c = cell(q * 27.0); d += 0.004 * ss(0.4, 0.1, c.0) * noise(q * 6.0) - 0.004 * (ridge(v(q.x * 24.0, q.y * 14.0, q.z * 24.0), 2) - 0.5); }
        // шов, пока пасть закрыта
        let sm = ss(0.012, 0.0, q.x.abs() - 0.004) * ss(0.62, 0.50, q.y) * ss(0.40, 0.44, q.z) * (1.0 - sat(op * 6.0)); d += 0.022 * sm; }
    let h = slit(q.y, op); let cav = smax((q.x.abs() - h) * 0.75, -(q.z + 0.42 - 0.35 * (q.y + 0.17).abs()), 0.08); if op > 0.01 { d = smax(d, -cav, 0.022); }
    r.add(d, SKIN);
    if op > 0.04 && q.z > -0.5 && r.d > (q.x.abs() - h - 0.12).max((q.z - 1.0) * 0.8).max(-1.0) { let s = if q.x < 0.0 { 0 } else { 1 }; let a = v(q.x.abs(), q.y, q.z); let rows = [(0.0f32, 0.074f32, 1.0f32), (0.14, 0.082, 0.9), (0.30, 0.090, 0.85)];
        for (ri, (dz, sp, ln)) in rows.iter().enumerate() { let i = (q.y / sp).round() as i32; for j in i - 1..=i + 1 { let sd = j * 7 + ri as i32 * 101 + s * 53; let y = (j as f32 + 0.5 * (ri % 2) as f32 + 0.25 * (h3(sd, 1, 1) - 0.5)) * sp; let hh = slit0(y, op); if hh < 0.02 || h3(sd, 3, 3) > 0.94 { continue; } let l = (0.06 + 0.22 * h3(sd, 2, 2).powi(3) + 0.12 * hh) * ln * sat(hh * 6.0); let z = zf(y) - 0.085 - dz + 0.10 * op * 0.6; let bs = v(hh + 0.045, y, z - 0.02); let tp = v(hh - l, y + 0.05 * (h3(sd, 4, 4) - 0.5) - 0.12 * l, z + 0.35 * l); let md = bs.lerp(tp, 0.55) + v(0.0, 0.0, 0.16 * l); let t = cone(a, bs, md, 0.026 - 0.006 * h3(sd, 8, 8), 0.015).min(cone(a, md, tp, 0.015, 0.0020)); r.add(t * 0.9, TEETH); } }
        // тяжи поперёк пасти
        if op > 0.2 { for i in 0..5 { let y = 0.44 - 0.23 * i as f32 + 0.12 * h3(i, 5, 5); let ha = slit0(y, op) + 0.02; let y2 = y + 0.34 * (h3(i, 6, 6) - 0.5); let hb = slit0(y2, op) + 0.02; let z = zf(y) - 0.16 - 0.10 * h3(i, 7, 7); let w = 0.004 + 0.007 * h3(i, 8, 8); r.add(bez(q, v(-ha, y, z), v(0.16 * (h3(i, 9, 9) - 0.5), 0.5 * (y + y2) - 0.05 - 0.10 * op, z - 0.03), v(hb, y2, z), w * 2.0, w), STRING); } } }
    r
}
impl Vd {
    fn new(p: Ps) -> Vd {
        let mut sh = [vs(0.0); 2]; let mut el = sh; let mut ua = [Bone::default(); 2]; let mut fa = ua; let mut hands = vec![]; let mut p = p; let h = p.head; let base = Vd::axis(&p, 1.60);
        for i in 0..2 { let s = SG[i]; sh[i] = v(base.x + s * 0.135, 1.605 + p.dy, base.z - 0.012); let r = (p.wr[i] - sh[i]).norm(); sh[i] += r * 0.02; let (e, w) = ik(sh[i], p.wr[i], UA, FA, p.pole[i]); el[i] = e; p.wr[i] = w; ua[i] = limb(sh[i], e, v(0., 0., 1.)); fa[i] = limb(e, w, p.hd[i].nrm + v(0.001, 0., 0.)); let mut q = p.hd[i]; q.w = w; q.sg = s; hands.push(mkhand(&q)); }
        let mut feet = vec![]; if p.feet { let c = Vd::axis(&p, 0.2); for i in 0..2 { let s = SG[i]; let a = 0.05 * (p.f * TAU + i as f32 * 1.4).sin(); feet.push(mkhand(&HandP { w: v(c.x + s * 0.070, 0.285 + p.dy, c.z + 0.10 + a * 0.4), dir: v(s * 0.12, -0.93, 0.36 + a), nrm: v(0.0, 0.36, 0.93), sg: s, sz: 1.12, flen: 0.55, palm: 1.35, spread: 0.10, c: [[0.05, 0.25, 0.2]; 4], th: [0.25, 0.1, 0.05], thin: 1.12, nail: 0.6, ..Default::default() })); } }
        let mut fing = vec![]; if p.fin > 0.0 { for i in 0..2 { let s = SG[i]; let y = if i == 0 { -0.13 } else { -0.38 }; let hs = slit(y, p.op); let o = 1.0 - p.fin; let w = v(s * (hs - 0.10), y, zf(y) - 0.50 - 0.42 * o) * HK; let k = p.fin; let mut c = [[0.22, 1.02, 0.95], [0.18, 1.16, 0.85], [0.30, 1.20, 0.90], [0.46, 1.10, 1.00]]; for (j, a) in c.iter_mut().enumerate() { a[0] += 0.22 * (h3(j as i32, i as i32, (p.f * 4.0) as i32) - 0.5); a[1] += 0.25 * (h3(j as i32, i as i32 + 5, 2) - 0.5); a[0] *= mix(0.5, 1.0, k); }
            let hm = |a: V3| h.wd(a); fing.push(mkhand(&HandP { w: h.w(w), dir: hm(v(s * 0.16, 0.22 - 0.36 * i as f32, 0.95)), nrm: hm(v(-s * 0.97, 0.0, 0.18)), sg: 1.0, sz: 0.80, flen: 1.50, palm: 0.85, spread: 0.19, c, th: [0.35, 0.2, 0.2], thin: 0.86, nail: 1.0, ..Default::default() })); } }
        let n0 = v(base.x, 1.69 + p.dy, base.z - 0.005); let n2 = h.w(v(0.0, -0.55, -0.22) * HK); let neck = [n0, n0.lerp(n2, 0.5) + v(0.0, 0.0, -0.012), n2];
        let e = Strands::build(vec![], 0.03); let mut s = Vd { p, sh, el, ua, fa, hands: [hands[0].clone(), hands[1].clone()], fing, feet, hair: Strands::build(vec![], 0.02), rags: Strands::build(vec![], 0.03), neck, twig: e }; s.grow(); s
    }
    /// ось платья на высоте y (без dy): наклон, шлейф, волна по подолу
    fn axis(p: &Ps, y: f32) -> V3 { let s = sat((1.30 - y) / 1.25); let w = p.f * TAU; let up = (y - 1.29).max(0.0); v(p.sway * (1.0 - 0.5 * s) + (0.044 + 0.030 * p.blow * p.vo) * s * s * (w - 2.2 * s).sin(), 0.0, p.dz + up * p.lean - (0.10 + 0.13 * p.blow) * s.powf(1.7) + 0.022 * s * (w * 1.0 - 2.6 * s + 1.0).cos()) }
    fn hemo(&self, a: V3) -> f32 { 0.17 + 0.20 * noise(a * 1.9 + vs(3.0)) + 0.13 * noise(a * 5.5 + vs(9.0)) + 0.50 * ss(0.60, 0.78, noise(a * 3.7 + vs(21.0))) }
    /// верхнее платье и нижняя юбка
    fn dress(&self, p: V3) -> (f32, f32, f32) {
        let y = p.y - self.p.dy; if y > 1.88 { return (y - 1.79, y - 1.5, 0.0); } let c = Vd::axis(&self.p, y); let (x, z) = (p.x - c.x, p.z - c.z); let (rx, rz) = prof(y); let l = v(x / rx, 0.0, z / rz).len(); let mut d = (l - 1.0) * rx.min(rz) * 0.86; if d > 0.10 { return (d - 0.045, d - 0.03, 0.0); }
        let s = sat((1.29 - y) / 1.25); let r = (x * x + z * z).sqrt().max(1e-4); let a = v(x / r, 0.0, z / r); let (sn, cs) = (self.p.f * TAU).sin_cos();
        let am = 0.10 + 0.90 * ss(0.0, 0.55, s); let q = v(a.x * 2.9, y * 0.55, a.z * 2.9); let f1 = sharp(noise(q + v(0.14 * cs * s, 0.14 * sn * s, 4.0))); let f2 = sharp(noise(v(a.x * 7.5 + 0.2 * cs * s, y * 0.9 + 0.2 * sn * s, a.z * 7.5 + 8.0))); let f3 = noise(v(a.x * 21.0, y * 9.0, a.z * 21.0));
        let mut fold = am * (0.060 * f1 * f1 + 0.020 * f2 * f2 - 0.028) + 0.0022 * (f3 - 0.5); fold += 0.021 * s * (a.x * 2.0 + y * 6.5 + self.p.f * TAU).sin();
        if y > 1.24 { let an = x.atan2(z); fold += 0.0035 * (an * 16.0).cos() * ss(1.70, 1.60, y) * ss(1.24, 1.30, y); fold += 0.008 * (sharp(noise(v(x * 26.0, y * 34.0 + x * 16.0, 2.0))) - 0.5) * bell(y, 1.31, 0.10); }
        let un = d + 0.030 * s + 0.004 - am * (0.030 * sharp(noise(q * 1.6 + vs(33.0))) - 0.012); d -= fold; let cr = f1 * f1 * 0.7 + f2 * f2 * 0.3;
        d = smin(d, { let q = v(p.x - c.x, y, p.z - c.z); cone(q.mx(), v(0.0, 1.655, -0.012), v(0.135, 1.605, -0.012), 0.050, 0.046) }, 0.05);
        if y > 1.69 { let col = r - 0.050 + 0.0035 * (x.atan2(z) * 22.0).cos() * ss(1.72, 1.80, y); d = smin(d, col, 0.02); } let top = 1.802 - 0.012 * noise(a * 5.0); d = smax(d, y - top, 0.006);
        // дыры и подол
        let hl = noise(v(p.x * 13.0, y * 8.0, p.z * 13.0) + vs(2.0)) * 0.6 + noise(v(p.x * 31.0, y * 21.0, p.z * 31.0)) * 0.4; d = smax(d, (hl - mix(0.90, 0.665, ss(0.1, 0.9, s))) * 0.10, 0.004);
        let he = self.hemo(a); d = smax(d, (he - y) * 0.75, 0.005); let un = smax(un, (0.13 + 0.16 * noise(a * 4.3 + vs(40.0)) + 0.05 * noise(a * 15.0) - y) * 0.7, 0.005); let un = smax(un, y - 1.2, 0.01); (d * 0.85, un * 0.85, cr)
    }
    fn arm(&self, i: usize, p: V3) -> f32 { let (s, e, w) = (self.sh[i], self.el[i], self.p.wr[i]); let b = cap(p, s, e, 0.07).min(cap(p, e, w, 0.06)); if b > 0.05 { return b; } let f = &self.fa[i]; let mut d = cone3(p, s, e, 0.032, 0.026, 0.022); d = smin(d, sph(p, e, 0.025), 0.02); let sd = f.x; d = smin(d, smin(cone3(p, e + sd * 0.008, w + sd * 0.011, 0.018, 0.018, 0.0105), cone3(p, e - sd * 0.008, w - sd * 0.011, 0.017, 0.015, 0.0100), 0.008), 0.015); d = smin(d, sph(p, w - sd * 0.013 + f.z * 0.005, 0.0095), 0.008); d }
    /// рукав: узкий до локтя, дальше рваный раструб
    fn sleeve(&self, i: usize, p: V3) -> f32 { let (s, e) = (self.sh[i], self.el[i]); let a = self.ua[i].l(p); let f = self.fa[i].l(p); let b = cap(p, s, e, 0.09).min((p - e).len() - 0.24); if b > 0.05 { return b; } let mut d = cone3(p, s, e, 0.046, 0.038, 0.034); d = smin(d, ell(a, v(0., -0.055, 0.), v(0.058, 0.085, 0.058)), 0.03); let k = sat(-f.y / 0.18); let dn = self.fa[i]; let g = v(dn.x.y, 0.0, dn.z.y) * -1.0; let o = g * (0.045 * k * k); let q = v(f.x - o.x, 0.0, f.z - o.z); let fl = smax(q.len() - (0.034 + 0.040 * k), (f.y + 0.09).abs() - 0.09, 0.01); d = smin(d, fl, 0.03);
        if d < 0.04 { let an = f.x.atan2(f.z); d -= 0.010 * sharp(noise(v(a.x * 14.0, a.y * 26.0 + a.x * 12.0, a.z * 14.0))).powi(2) + 0.010 * k * sharp(noise(v(an.sin() * 3.0, f.y * 3.0, an.cos() * 3.0))).powi(2) - 0.005; d = smax(d, -(f.y + 0.10 + 0.08 * noise(v(an.sin() * 3.0, 5.0, an.cos() * 3.0 + i as f32)) + 0.03 * noise(v(an * 8.0, 0.0, 0.0))), 0.004); d = smax(d, (noise(p * 24.0) * 0.6 + noise(p * 55.0) * 0.4 - 0.70) * 0.08, 0.004); } d * 0.8 }
    /// вуаль (низ насыщается плавно, иначе на ткани видна горизонтальная складка): тонкая ткань; возвращает расстояние и «складчатость»
    fn veil(&self, p: V3) -> (f32, f32) {
        let ps = &self.p; let h = ps.head; let y = p.y - ps.dy; if y < 0.62 { return (0.62 - y + 0.02, 0.0); } let t = ps.f * TAU; let hy = h.o.y - ps.dy; let q = h.l(p) / HK;
        let dn = sat((hy - y) / 0.95); let dn = if dn0(hy, y) < 0.62 { dn } else { 0.62 + 0.34 * (1.0 - (-(dn0(hy, y) - 0.62) / 0.34).exp()) }; let bx0 = Vd::axis(ps, smax(y, 1.29, 0.22)); let k = ss(0.02, 0.40, dn); let cx = mix(h.o.x, bx0.x, k); let cz = mix(h.o.z, bx0.z, k) - 0.012 - (0.05 + 0.13 * ps.blow) * dn * dn; let (x, z) = (p.x - cx, p.z - cz); let r = (x * x + z * z).sqrt().max(1e-4); let a = v(x / r, 0.0, z / r); let an = x.atan2(z);
        let wv = dn * (0.030 + 0.075 * ps.blow * ps.vo); let (sn, cs) = t.sin_cos(); let rad = 0.092 + 0.125 * ss(0.08, 0.42, dn) + (0.070 + 0.33 * ps.blow * ps.vo * dn * (1.0 + 0.40 * (x.atan2(z) * 2.0 + t).sin())) * dn; let rz = rad * mix(1.05, 0.92, k);
        let mut d0 = (v(x / rad, 0.0, z / rz).len() - 1.0) * rad.min(rz) * 0.88; d0 = smax(d0, y - hy - 0.02, 0.05);
        let hd = ell(q, v(0., 0.20, -0.10), v(0.575, 0.965, 0.760)) * HK; let hf = ell(q, v(0., -0.42, 0.08), v(0.40, 0.76, 0.52)) * HK; d0 = smin(d0, smin(hd, hf, 0.03), 0.075); let mxa = ss(0.02, 0.45, dn) * 0.040 + wv * 0.6 + 0.005; if d0.abs() > mxa + 0.030 { return ((d0.abs() - mxa) * 0.85, 0.0); }
        let f1 = sharp(noise(v(a.x * 2.6 + 0.16 * cs, y * 0.9 + 0.16 * sn, a.z * 2.6 + 1.0))); let f2 = sharp(noise(v(a.x * 7.0 + 0.16 * cs, y * 1.3 + 0.16 * sn, a.z * 7.0 + 9.0))); let am = ss(0.02, 0.45, dn); d0 -= am * (0.040 * f1 * f1 + 0.020 * f2 * f2 - 0.024) + wv * 0.6 * (y * 9.0 + t + 1.6 * an.sin()).sin() + 0.0035 * sharp(noise(v(a.x * 17.0, y * 2.0, a.z * 17.0))) * ss(0.12, 0.35, dn);
        let th = 0.0020; let mut d = d0.abs() - th; let cr = f1 * f1 * 0.65 + f2 * f2 * 0.35;
        // нижний край: спереди выше кистей, сзади до пояса, рваный
        let he = mix(1.13, 1.40, ss(1.25, 0.15, an.abs())) - 0.22 * ss(1.7, 2.8, an.abs()) + 0.10 * (noise(a * 2.6 + vs(5.0)) - 0.5) + 0.07 * (noise(a * 9.0) - 0.5) + 0.10 * ss(0.62, 0.8, noise(a * 5.0 + vs(12.0))); let he = he + ps.vo * ps.blow * (0.42 * (tnoise(a * 2.4 + vs(7.0), ps.f, 0.35) - 0.35) + 0.20 * (noise(a * 8.0 + vs(1.0)) - 0.4)); let he = he.max(0.74 + 0.16 * noise(a * 9.0)); d = smax(d, (he - y) * 0.8, 0.003);
        if ps.vo > 0.0 { let edge = 0.10 * (noise(v(y * 9.0, an.signum(), 0.0)) - 0.5) + 0.05 * (noise(v(y * 31.0, an.signum(), 3.0)) - 0.5); let a0 = mix(0.0, 1.45, ps.vo) + edge + 0.25 * (y * 5.0 + t).sin() * dn; let yt = hy + 0.118 + 0.03 * noise(v(an * 5.0, 0.0, 0.0)); d = smax(d, ((a0 - an.abs()) * r).min((yt - y) * 0.9), 0.003); }
        let hl = noise(p * 19.0 + vs(6.0)) * 0.55 + noise(p * 47.0) * 0.45; d = smax(d, (hl - mix(0.80, 0.655, dn)) * 0.08, 0.002); (d * 0.72, cr)
    }
    fn grow(&mut self) {
        let mut r = Rng::new(self.p.seed); let ps = self.p; let h = ps.head; let t = ps.f * TAU; let mut out = vec![]; let gz = ps.glass; let cl = move |mut p: V3| { if p.z > gz - 0.008 { p.z = gz - 0.008; } p }; let bl = ps.blow;
        // подол: лоскуты и нитки
        for i in 0..64 { let a = i as f32 / 64.0 * TAU + r.r(-0.04, 0.04); let u = v(a.sin(), 0.0, a.cos()); let he = self.hemo(u) + 0.02; let un = r.f() < 0.4; let y0 = if un { 0.24 + 0.05 * r.f() } else { he + 0.03 }; let (rx, rz) = prof(y0); let c = Vd::axis(&ps, y0); let k = if un { 0.88 } else { 0.985 }; let p0 = v(c.x + u.x * rx * k, y0 + ps.dy, c.z + u.z * rz * k); let l = r.r(0.08, 0.30).min(p0.y - 0.015); if l < 0.03 { continue; } let ph = a * 2.0; let wd = if r.f() < 0.55 { r.r(0.006, 0.020) } else { 0.0015 };
            rag(&mut out, &mut r, p0, v(u.x * 0.25, -1.0, u.z * 0.25 - 0.2), v(u.z, 0.0, -u.x), l, wd, 0.0015, 8, 0.55, 0.45, RAG, &cl, &|p, s| v(0.45 * s * (t - p.y * 9.0 + ph * 0.3).sin(), 0.05, -0.25 * s - 0.5 * bl * s + 0.30 * s * (t + ph - p.y * 7.0).cos())); }
        // рукава
        for i in 0..2 { let f = self.fa[i]; for k in 0..16 { let a = k as f32 / 16.0 * TAU; let p0 = f.w(v(a.sin() * 0.050, -0.10 - 0.05 * r.f(), a.cos() * 0.050)); let l = r.r(0.10, 0.42); let wd = if r.f() < 0.5 { r.r(0.006, 0.017) } else { 0.0014 }; let sd = f.wd(v(a.cos(), 0.0, -a.sin())); rag(&mut out, &mut r, p0, v(0.0, -1.0, 0.0) - f.y * 0.3, sd, l, wd, 0.0014, 10, 0.55, 0.5, RAG, &cl, &|p, s| v(0.40 * s * (t - p.y * 8.0 + a).sin(), 0.10 * bl, -0.9 * bl * s + 0.3 * s * (t + a).cos())); } }
        // края вуали
        for i in 0..30 { let sg = if i % 2 == 0 { -1.0f32 } else { 1.0 }; let an = if ps.vo > 0.0 && i < 20 { sg * (1.45 * ps.vo + r.r(0.0, 0.15)) } else { r.r(-3.1, 3.1) }; let y = if ps.vo > 0.0 && i < 20 { r.r(1.35, 1.85) } else { mix(1.16, 1.42, ss(1.25, 0.15, an.abs())) }; let dn = sat((h.o.y - ps.dy - y) / 0.95); let rad = 0.092 + 0.125 * ss(0.08, 0.42, dn) + (0.070 + 0.26 * bl * ps.vo * dn) * dn; let ax = Vd::axis(&ps, y.max(1.29)); let k = ss(0.02, 0.40, dn); let p0 = v(mix(h.o.x, ax.x, k) + an.sin() * rad, y + ps.dy, mix(h.o.z, ax.z, k) - 0.012 - (0.05 + 0.13 * bl) * dn * dn + an.cos() * rad); let l = r.r(0.10, 0.34); let wd = if r.f() < 0.45 { r.r(0.006, 0.016) } else { 0.0013 };
            rag(&mut out, &mut r, p0, v(an.sin() * (0.3 + bl), -0.8, -0.4 * bl), v(an.cos(), 0.0, -an.sin()), l, wd, 0.0013, 9, 0.6, 0.5, LACE, &cl, &|p, s| v((0.35 * (t - p.y * 7.0 + an).sin() + 0.9 * bl * an.sin()) * s, 0.75 * bl * s, -0.9 * bl * s + 0.3 * s * (t + an).cos())); }
        self.rags = Strands::build(out, 0.03);
        // волосы: редкие длинные пряди
        if ps.vo > 0.0 { let mut out = vec![]; let push = |p: V3| { let mut q = h.l(p) / HK; let wx = 1.0 + 0.45 * ps.op; for (c, e) in [(v(0., 0.22, -0.10), v(0.53 * wx, 0.91, 0.70)), (v(0., -0.44, 0.10), v(0.38 * wx, 0.75, 0.50))] { let a = q - c; let k = v(a.x / e.x, a.y / e.y, a.z / e.z).len(); if k < 1.0 { q = c + a * (1.0 / k.max(0.2)); } } cl(h.w(q * HK)) };
            let n = (62.0 * ps.fine.sqrt()) as usize; for _ in 0..n { let a = r.r(-3.14, 3.14); let y = r.r(0.25, 0.98); let k = (1.0 - y * y).sqrt(); let u = v(k * a.sin(), y, k * a.cos()); if u.z > 0.0 && y < 0.62 { continue; } let c = v(0., 0.22, -0.10) + v(u.x * 0.50, u.y * 0.88, u.z * 0.66); let len = r.r(0.35, 0.75); let cs = r.0; let m = (8.0 * ps.fine) as usize; let wv = r.r(0.15, 0.5);
                for i in 0..m { let o = v(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)) * 0.045; let mut g = Rng(cs | 1); let mut one = vec![]; let l = len * r.r(0.6, 1.1); let w0 = h.wd(u); strand(&mut one, &mut g, h.w((c + o) * HK), (w0 * 0.4 + v(w0.x * 0.8, -0.6, 0.0)).norm(), l, 0.0021 / ps.fine.powf(0.4), 15, 0.66, wv, HAIRS, &push, &|p, s| v(0.35 * bl * s * w0.x.signum() + 0.25 * s * (t - p.y * 7.0 + a).sin(), 0.35 * bl * s, -0.5 * bl * s) + v(noise(p * 23.0 + vs(i as f32)) - 0.5, 0.0, noise(p * 23.0 + vs(i as f32 + 40.0)) - 0.5) * 0.7);
                    if one.iter().any(|g| { let q = h.l(g.b) / HK; q.z > 0.30 && q.x.abs() < 0.24 + slit(q.y, ps.op) + 0.10 && q.y < 0.50 && q.y > -1.1 }) && r.f() < 0.965 { continue; } let id = r.f(); for s in &mut one { s.id = id; } out.extend(one); } } self.hair = Strands::build(out, 0.013 / ps.fine.powf(0.6)); }
        // венок из сухих веток держит вуаль
        let mut out = vec![]; let mut g = Rng::new(3); for i in 0..34 { let a = i as f32 / 34.0 * TAU; let c = v(a.sin() * 0.585, 0.66 + 0.05 * (a * 3.0).sin(), -0.10 + a.cos() * 0.73); let a2 = a + g.r(0.25, 0.5); let e = v(a2.sin() * 0.60, 0.68 + g.r(-0.09, 0.10), -0.10 + a2.cos() * 0.75); let m = (c + e) * 0.5 + v(a.sin(), 0.6, a.cos()) * 0.05; let w = |q: V3| h.w(q * HK); out.push(Seg::hair(w(c), w(m), 0.0042, 0.0036, TWIG, g.f(), 0.0)); out.push(Seg::hair(w(m), w(e), 0.0036, 0.0028, TWIG, g.f(), 0.0)); if g.f() < 0.75 { let up = v(a.sin() * g.r(0.2, 0.7), g.r(0.35, 1.0), a.cos() * g.r(0.2, 0.6)).norm(); let l = g.r(0.18, 0.52); let k1 = m + up * (l * 0.5) + v(g.r(-0.05, 0.05), 0.0, g.r(-0.05, 0.05)); let k2 = m + up * l + v(g.r(-0.12, 0.12), 0.0, g.r(-0.1, 0.1)); out.push(Seg::hair(w(m), w(k1), 0.0034, 0.0024, TWIG, g.f(), 0.0)); out.push(Seg::hair(w(k1), w(k2), 0.0024, 0.0008, TWIG, g.f(), 0.0)); let k3 = k1 + v(g.r(-0.16, 0.16), g.r(0.05, 0.18), g.r(-0.1, 0.1)); out.push(Seg::hair(w(k1), w(k3), 0.0018, 0.0006, TWIG, g.f(), 0.0)); } }
        self.twig = Strands::build(out, 0.02);
    }
    /// всё, что под вуалью
    fn inner(&self, p: V3, head: bool) -> D {
        let mut r = D::new(); let y = p.y - self.p.dy; if head { let q = self.p.head.l(p) / HK; let mut f = vface(q, self.p.op, self.p.fine > 2.5); f.d *= HK * 0.82; r.join(f); }
        if y < 1.95 { let (d, u, _) = self.dress(p); r.add(d, DRESS); r.add(u, UNDER); if (p - self.neck[1]).len() < 0.25 { let n = bez(p, self.neck[0], self.neck[1], self.neck[2], 0.034, 0.030); r.adds(n, SKIN, 0.02); }
            // пуговицы
            if y > 1.30 && y < 1.68 { let c = Vd::axis(&self.p, y); let (_, rz) = prof(y); let yy = (y * 26.0).fract() / 26.0 - 0.5 / 26.0; r.add((v(p.x - c.x, yy, p.z - c.z - rz - 0.006).len() - 0.0062) * 0.8, BEAD); } }
        for i in 0..2 { let s = self.sleeve(i, p); r.adds(s, DRESS, 0.02); let a = self.arm(i, p); r.add(a * 0.95, SKIN); let h = &self.hands[i]; let b = h.bound(p); if b < r.d { if b > 0.05 { r.add(b, SKIN); } else { let e = h.d(p); r.adds(e * 0.92, SKIN, 0.012); r.add(h.nail(p), NAIL); } } }
        for h in &self.feet { let b = h.bound(p); if b < r.d { if b > 0.05 { r.add(b, SKIN); } else { let e = smin(h.d(p), cone(p, h.wrist, h.wrist + v(0., 0.2, -0.03), 0.026, 0.032), 0.02); r.add(e * 0.92, SKIN); r.add(h.nail(p), NAIL); } } }
        if head { for h in &self.fing { let b = h.bound(p); if b < r.d { if b > 0.04 { r.add(b, FING); } else { r.add(h.d(p) * 0.92, FING); r.add(h.nail(p), FNAIL); } } } }
        let (d, _) = self.rags.q(p); r.add(d, RAG); r
    }
    /// ткань: мокрая, пыльная по гребням
    fn silk(&self, p: V3, c: V3, cr: f32) -> Surf { let y = p.y - self.p.dy; let g = fbm(p * 7.0, 3); let du = ss(0.45, 0.75, fbm(p * 3.4 + vs(8.0), 3)); let we = 0.80 + 0.40 * noise(p * 310.0); let mut k = c.lerp(rgb(0x5a5551), 0.26 * cr + 0.26 * du); k = k.lerp(rgb(0x33291f), ss(0.65, 0.12, y + 0.4 * (g - 0.5)) * 0.65); Surf::new(k * (0.55 + 0.75 * g) * we).spec(0.16, 16.0) }
    fn isurf(&self, p: V3, m: u32) -> Surf {
        let q = self.p.head.l(p) / HK; let flat = if self.p.glass < 9.0 { ss(self.p.glass - 0.0045, self.p.glass - 0.0010, p.z) * 0.7 } else { 0.0 };
        match m {
            DRESS => { let (_, _, cr) = self.dress(p); self.silk(p, rgb(0x2b2a30), cr) } UNDER => self.silk(p, rgb(0x3d3935), 0.2), BEAD => Surf::new(rgb(0x17161a)).spec(1.5, 60.0),
            RAG | LACE => { let (_, i) = self.rags.q(p); let s = self.rags.s[i as usize]; if s.m == LACE { return self.lace(p, 0.3); } self.silk(p, rgb(0x302e32) * (0.6 + 0.7 * s.id), s.id * 0.6) }
            NAIL => Surf::new(rgb(0x4a4438) * (0.4 + 0.8 * fbm(p * 90.0, 2))).spec(0.5, 30.0), FNAIL => Surf::new(rgb(0x5a4a34) * (0.5 + 0.7 * noise(p * 200.0))).spec(0.7, 30.0),
            TEETH => { let k = ss(-0.01, 0.075, slit(q.y, self.p.op) - q.x.abs()); let n = fbm(q * 26.0, 2); Surf::new(rgb(0x2c1c12).lerp(rgb(0xb5a884), k) * (0.6 + 0.6 * n)).spec(0.7, 50.0) }
            STRING => Surf::new(rgb(0x3a1512) * (0.5 + 0.8 * noise(q * 30.0))).spec(1.2, 50.0), FING => { let mut j = 0.0f32; let mut lp = p; for h in &self.fing { if h.bound(p) < 0.01 { j = h.joint(p) * 0.6 + h.tip(p); lp = p - h.wrist; } } let c = skin(lp, rgb(0xa29788), 0.75); let c = c.lerp(rgb(0x120c0a), sat(j - 0.45) * 0.9); let dp = ss(-0.16, 0.04, q.z - zf(q.y)); Surf::new(c * (0.10 + 0.90 * dp)).spec(0.8, 36.0).sss(0.2) }
            _ => { let hd = q.len() < 1.36 && !self.hands.iter().any(|h| h.bound(p) < 0.0 && h.d(p) < 0.004); if !hd { let mut j = 0.0; let mut lp = p; for i in 0..2 { if cap(p, self.el[i], self.p.wr[i], 0.07) < 0.0 { lp = self.fa[i].l(p); } let h = &self.hands[i]; if h.bound(p) < 0.0 { j = h.joint(p) * 0.55 + h.tip(p) * 1.1; lp = self.fa[i].l(p) + vs(3.0); } } for h in &self.feet { if h.bound(p) < 0.03 { j = 0.35 + h.tip(p); lp = p - h.wrist; } }
                    let mut c = skin(lp, rgb(0xb3aca2), 0.55); c = c.lerp(rgb(0x2a2126), sat(j - 0.25) * 0.85); c = c.lerp(rgb(0xd8c8b0), flat); return Surf::new(c).spec(0.28, 20.0).sss(0.4); }
                let m = warp(q, self.p.op); let h = slit(q.y, self.p.op); let op = self.p.op; let ins = h - q.x.abs();
                if op > 0.01 && ins > -0.012 && q.z < zf(q.y) + 0.02 { let k = ss(0.05, 0.55, zf(q.y) - q.z); return Surf::new(rgb(0x4a1511).lerp(rgb(0x060102), k) * (0.5 + 0.8 * fbm(q * 13.0, 3))).spec(1.0, 42.0); }
                let n1 = fbm(q * 5.0, 3); let mut c = rgb(0xcfc8bb) * (1.0 - 0.75 * ss(-0.98, -1.14, q.y - 0.4 * q.z + 0.12)) * (0.72 + 0.40 * n1 + 0.10 * (noise(q * 60.0) - 0.5)); c = c.lerp(c * v(0.62, 0.64, 0.72), ss(0.50, 0.70, fbm(q * 3.0 + vs(7.0), 3)) * 0.7); c = c.lerp(c * v(0.55, 0.55, 0.66), vein(q * 0.17 + vs(1.0)) * 0.6);
                let cr = cell(m * 3.6 + vs(0.5) * noise(m * 6.0)); let near = ss(0.40, 0.0, m.x) * sat(op * 1.5) + 0.30; c = c.lerp(rgb(0x1c1512), ss(0.055, 0.004, cr.1) * near * 0.8);
                let e = socket(m) + 0.02 * (noise(q * 14.0) - 0.5); c = c.lerp(rgb(0x1a151d), ss(0.17, 0.01, e) * 0.88); c = c.lerp(rgb(0x020202), ss(0.020, -0.020, e));
                let tr = ss(0.055, 0.015, (m.x - 0.245 - 0.03 * (noise(v(q.y * 7.0, q.x.signum(), 0.0)) - 0.5)).abs()) * ss(0.0, -0.1, m.y) * ss(-1.0, -0.35, m.y); c = c.lerp(rgb(0x0a0808), tr * (0.45 + 0.55 * noise(v(q.x * 70.0, q.y * 5.0, 0.0))) * 0.9);
                if op > 0.01 { c = c.lerp(rgb(0x3a0f0c), ss(0.085, 0.0, -ins + 0.05 * (noise(q * 16.0) - 0.4)) * sat(op * 4.0)); } else { c = c.lerp(rgb(0x120c0b), ss(0.020, 0.004, q.x.abs()) * ss(0.62, 0.5, q.y)); let st = ((q.y * 11.0).fract() - 0.5).abs(); c = c.lerp(rgb(0x0b0909), ss(0.10, 0.05, st) * ss(0.085, 0.07, q.x.abs()) * ss(0.45, 0.40, q.y) * 0.9); }
                c = c.lerp(rgb(0xd8c8b0), flat); let wet = ss(0.12, 0.0, -ins) * sat(op * 3.0); Surf::new(c).spec(0.22 + 0.7 * wet, 24.0 + 16.0 * wet).sss(0.45) }
        }
    }
    fn lace(&self, p: V3, cr: f32) -> Surf { let we = 0.75 + 0.5 * noise(p * 260.0); Surf::new(rgb(0x26252a).lerp(rgb(0x4a4646), cr * 0.45) * we).spec(0.10, 12.0) }
}
impl Figure for Vd {
    fn map(&self, p: V3) -> D {
        let y = p.y - self.p.dy; let ax = Vd::axis(&self.p, y.min(1.9)); let far = v(p.x - ax.x, 0.0, p.z - ax.z).len() - 0.46 - 0.46 * self.p.blow * self.p.vo; let arms = cap(p, self.sh[0], self.el[0], 0.1).min(cap(p, self.sh[1], self.el[1], 0.1)).min(cap(p, self.el[0], self.p.wr[0], 0.1)).min(cap(p, self.el[1], self.p.wr[1], 0.1)).min(self.hands[0].bound(p)).min(self.hands[1].bound(p)).min(self.rags.q(p).0); if far > 0.1 && arms > 0.12 { return D { d: far.min(arms - 0.03), m: DRESS }; }
        let open = self.p.vo > 0.0; let mut r = self.inner(p, open); let (d, _) = self.veil(p); r.add(d, VEIL); if open { let (d, _) = self.hair.q(p); r.add(d, HAIRS); } let (d, _) = self.twig.q(p); r.add(d, TWIG);
        if self.p.glass < 9.0 { r.d = smax(r.d, p.z - self.p.glass, 0.006); } r.d = r.d.max(0.012 - p.y); r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        if self.p.op > 0.1 && matches!(m, VEIL | DRESS | HAIRS | UNDER | SKIN) { let q = self.p.head.l(p) / HK; let z = zf(q.y); if slit(q.y, self.p.op) - q.x.abs() > 0.03 && q.z < z - 0.14 && q.z > -1.3 { return Surf::new(rgb(0x3a100d).lerp(rgb(0x060102), ss(0.05, 0.75, z - q.z)) * (0.5 + 0.8 * fbm(q * 13.0, 3))).spec(1.0, 42.0); } }
        match m {
            VEIL => { let (_, cr) = self.veil(p); let rd = (p - self.p.eye).norm(); let c = n.dot(rd).abs().max(0.22); let y = p.y - self.p.dy; let mut s = self.lace(p, cr);
                // кружевная кайма
                let an = p.x.atan2(p.z); let q = v(an * 9.0, y * 26.0, 0.0); let fl = cell(q); let ed = ss(1.60, 1.44, y); s.alb = s.alb * (1.0 + 0.55 * ed * ss(0.10, 0.03, fl.1)); let tr = mix(0.62, 0.34, ed).powf(1.0 / c) * (1.0 - 0.45 * cr) * (0.80 + 0.35 * noise(v(p.x * 180.0, p.y * 180.0, p.z * 180.0)));
                let hq = self.p.head.l(p) / HK; let tr = tr * (1.0 - 0.82 * ss(0.56, 0.72, hq.y)); let mut t = 0.004; let mut hit = None; for _ in 0..46 { let d = self.inner(p + rd * t, true); if d.d < 0.0012 { hit = Some(d.m); break; } t += d.d * 0.9; if t > 0.55 { break; } }
                if let Some(im) = hit { let q = p + rd * t; let e = 0.0015; let k = [v(1., -1., -1.), v(-1., -1., 1.), v(-1., 1., -1.), v(1., 1., 1.)]; let mut nn = vs(0.0); for a in k { nn += a * self.inner(q + a * e, true).d; } let nn = nn.norm(); let lg = 0.22 + 0.95 * sat(nn.dot(v(0.18, 0.55, 0.80).norm())); let ao = sat(self.inner(q + nn * 0.03, true).d / 0.024) * 0.6 + 0.4; let u = self.isurf(q, im); let fade = (-t * 2.2).exp(); s.alb = s.alb * (1.0 - tr) + u.alb * (lg * ao * tr * fade * 1.15); } else { s.alb = s.alb * (1.0 - tr * 0.7); } s }
            HAIRS => { let (_, i) = self.hair.q(p); let s = &self.hair.s[i as usize]; Surf::new(rgb(0x2a2726).lerp(rgb(0x8a8580), ss(0.6, 0.95, s.id) * 0.7) * (0.5 + 0.9 * s.id)).spec(0.45, 24.0) }
            TWIG => Surf::new(rgb(0x2a221c) * (0.5 + 0.9 * noise(p * 130.0))).spec(0.1, 10.0), _ => self.isurf(p, m)
        }
    }
}
// ---------------- позы ----------------
fn hp(dir: V3, nrm: V3) -> HandP { HandP { dir, nrm, sz: 1.16, flen: 1.80, palm: 1.08, spread: 0.10, thin: 0.80, nail: 1.0, c: [[0.16, 0.20, 0.15]; 4], th: [0.45, 0.15, 0.1], ..Default::default() } }
fn base(f: f32) -> Ps { Ps { f, dy: 0.0, lean: 0.05, sway: 0.0, head: Bone { o: v(0.0, 1.985, 0.045), ..Default::default() }, op: 0.0, vo: 0.0, wr: [vs(0.); 2], hd: [hp(v(0., -1., 0.), v(0., 0., 1.)); 2], pole: [vs(0.); 2], glass: 99.0, eye: v(0., 1.35, 5.0), fine: 1.0, blow: 0.25, feet: true, seed: 4, fin: 0.0, dz: 0.0 } }
fn glide(f: f32) -> Ps {
    let mut p = base(f); let w = f * TAU; p.dy = 0.012 * w.sin(); p.sway = 0.012 * (w + 0.8).sin(); let jerk = if (f * 12.0).round() as i32 == 7 { 1.0 } else if (f * 12.0).round() as i32 == 8 { 0.45 } else { 0.0 };
    p.head = Bone { o: v(p.sway + 0.012 * jerk, 1.985 + p.dy, 0.050), ..Default::default() }.child(vs(0.), 0.10 + 0.03 * (w + 1.0).sin(), 0.05 * w.sin(), 0.09 + 0.05 * (w + 0.5).sin() + 0.17 * jerk);
    for i in 0..2 { let s = SG[i]; p.wr[i] = v(p.sway + s * 0.088, 1.335 + p.dy - 0.022 * i as f32, 0.150 - 0.022 * i as f32); p.hd[i] = hp(v(-s * 0.80, -0.58, 0.10), v(s * 0.18, 0.12, 1.0)); let k = 0.5 + 0.5 * (w * 2.0 + i as f32 * 1.7).sin(); for (j, c) in p.hd[i].c.iter_mut().enumerate() { c[0] += 0.10 * k * ((j as f32 * 1.9 + w).sin()); c[1] += 0.10 * (w + j as f32 * 1.3).sin(); } p.pole[i] = v(s * 0.36, -0.75, -0.95); } p
}
fn fury(f: f32) -> Ps {
    let mut p = base(f); let w = f * TAU; p.dy = 0.035 * (w * 2.0 + 0.4).sin() - 0.04; p.sway = 0.045 * w.sin(); p.lean = 0.34 + 0.08 * (w * 2.0).cos(); p.blow = 1.0; p.vo = 1.0; p.op = 0.92 + 0.20 * (w * 2.0).sin(); p.fin = 1.0;
    p.head = Bone { o: v(p.sway * 1.6, 1.940 + p.dy, 0.225 + 0.035 * (w * 2.0).cos()), ..Default::default() }.child(vs(0.), -0.12, 0.12 * w.cos(), 0.16 * (w + 1.0).sin() + 0.04 * (w * 3.0).sin());
    for i in 0..2 { let s = SG[i]; let k = (w + i as f32 * 3.14159).sin(); let k2 = (w + i as f32 * 3.14159 + 1.1).sin(); p.wr[i] = v(p.sway + s * (0.60 - 0.10 * k), 1.63 + 0.17 * k2, 0.42 + 0.22 * k); p.hd[i] = hp(v(s * (0.40 - 0.25 * k), 0.42 + 0.30 * k2, 0.72), v(s * 0.10, 0.85, -0.60 - 0.2 * k2)); p.hd[i].sz = 1.50; p.hd[i].spread = 0.30 + 0.05 * k; let g = 0.5 - 0.5 * k; p.hd[i].c = [[-0.10 + 0.3 * g, 0.36, 0.40], [-0.17 + 0.3 * g, 0.38, 0.40], [-0.10 + 0.3 * g, 0.44, 0.42], [0.02 + 0.3 * g, 0.50, 0.45]]; p.hd[i].th = [0.95, 0.2, 0.2]; p.pole[i] = v(s * 0.55, -1.0, -0.4); } p
}
/// у стекла (плоскость z=0): лицо на x=0, y≈1.6; вторая ладонь на x=0.78 — в соседнем окне, если ставить фигуру на x=-0.39
fn glass(f: f32) -> Ps {
    let i = (f * 4.0).round() as i32 % 4; let j = |k: i32| h3(i, k, 91) * 2.0 - 1.0; let mut p = base(f); p.dy = -0.40 + 0.006 * j(1); p.glass = 0.0; p.vo = 0.86; p.op = [0.16, 0.30, 0.46, 0.24][i as usize]; p.fin = [0.75, 0.85, 1.0, 0.8][i as usize]; p.blow = 0.35; p.lean = 0.10; p.fine = 1.3; p.dz = -0.27;
    p.head = Bone { o: v(0.006 * j(2), 1.600 + 0.006 * j(3), -0.078), ..Default::default() }.child(vs(0.), 0.02, 0.05 * j(4), 0.20 + 0.10 * j(5)); 
    p.wr = [v(-0.175, 1.00 + 0.01 * j(6), -0.045), v(0.735, 1.20 + 0.01 * j(7), -0.045)]; for k in 0..2 { let s = SG[k]; let mut h = hp(v([-0.10, 0.12][k], 1.0, 0.03), v(0., 0., -1.)); h.sz = 1.35; h.spread = 0.22; h.th = [0.85, 0.15, 0.1]; h.c = [[0.03, 0.08, -0.03]; 4]; for (n, c) in h.c.iter_mut().enumerate() { let t = 0.5 + 0.5 * j(20 + n as i32 + 5 * k as i32); c[0] += 0.05 * t; c[1] += 0.25 * t * t; } p.hd[k] = h; p.pole[k] = v(s * 1.0, -1.2, -0.4); } p
}
fn scare(f: f32) -> Ps {
    let i = ((f * 4.0).round() as usize).min(3); let t = i as f32 / 3.0; let mut p = base(f); p.vo = [0.80, 0.92, 1.0, 1.0][i]; p.op = [0.07, 0.38, 0.80, 1.18][i]; p.fin = [0.55, 0.85, 1.0, 1.0][i]; p.blow = [0.2, 0.5, 0.9, 1.1][i]; p.fine = 2.8; p.feet = false; p.lean = 0.10;
    p.head = Bone { o: v([-0.006, 0.004, 0.0, 0.0][i], 1.985 + [0.0, 0.0, 0.006, 0.010][i], [0.0, 0.035, 0.070, 0.105][i]), ..Default::default() }.child(vs(0.), [0.10, 0.02, -0.08, -0.14][i], [0.10, -0.05, 0.05, 0.0][i], [0.16, -0.05, 0.09, 0.03][i]); let _ = t;
    for k in 0..2 { let s = SG[k]; p.wr[k] = v(s * 0.34, 1.60, 0.0); p.hd[k] = hp(v(s * 0.3, 0.9, 0.3), v(0., 0.3, -0.9)); p.pole[k] = v(s * 1.0, -1.0, -0.4); } p.eye = v(0., 1.985, 0.60); p
}
fn portrait() -> Ps { let mut p = glide(0.0); p.head = Bone { o: v(0.0, 1.985, 0.050), ..Default::default() }.child(vs(0.), 0.04, -0.10, 0.12); p.eye = v(0., 1.93, 3.0); p.fine = 1.4; p }
const SK: f32 = 2.6;
fn main() {
    let sq = if std::env::var("QK").is_ok() { 240 } else { 480 };
    let clips = vec![Clip { name: "walk", n: 12, cam: Cam::walk(1.15, 2.45, false), make: Box::new(|f| Box::new(Vd::new(glide(f)))) }, Clip { name: "rage", n: 8, cam: Cam::walk(2.30, 2.45, false), make: Box::new(|f| Box::new(Vd::new(fury(f)))) },
        Clip { name: "glass", n: 4, cam: Cam::walk(2.10, 2.10, false), make: Box::new(|f| Box::new(Vd::new(glass(f)))) }, Clip { name: "scare", n: 4, cam: Cam::close(v(0., 1.972, 0.12) * SK, 0.345 * SK, 0.46 * SK, sq, sq), make: Box::new(|f| Box::new(Big { f: Vd::new(scare(f)), k: SK })) },
        Clip { name: "face", n: 1, cam: Cam::close(v(0., 1.925, 0.), 0.50, 3.0, 96, 112), make: Box::new(|_| Box::new(Vd::new(portrait()))) }];
    std::fs::create_dir_all("out/vdova").ok(); run2("vdova", clips);
}
