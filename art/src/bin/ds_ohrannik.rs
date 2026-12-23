//! Охранник, 55 лет: чёрная форма, фуражка без эмблем, седые усы, живот, фонарь в правой руке, рация, связка ключей.
use art::prelude::*;
#[path = "../shared/hum1.rs"] mod hum1; use hum1::*;
const CAP: u32 = 60; const VIS: u32 = 61; const LENS: u32 = 62; const TORCH: u32 = 63; const LEA: u32 = 64; const MET: u32 = 65; const SHR: u32 = 66; const TIEM: u32 = 67; const RAD: u32 = 68; const LTR: u32 = 69; const CORD: u32 = 70; const HR: u32 = 71; const MUS: u32 = 72; const EPA: u32 = 73; const LED: u32 = 74; const JCOL: u32 = 75;
const PR: [N; 10] = [[-0.17, 0.176, 0.128, -0.006], [-0.08, 0.190, 0.142, -0.002], [-0.03, 0.192, 0.150, 0.010], [0.01, 0.194, 0.158, 0.018], [0.08, 0.222, 0.194, 0.042], [0.16, 0.228, 0.202, 0.046], [0.24, 0.218, 0.186, 0.032], [0.33, 0.206, 0.154, 0.010], [0.42, 0.186, 0.124, -0.006], [0.50, 0.155, 0.098, -0.014]];
const DROP: f32 = 0.024;
struct O { r: R1, f: Fc, ph: f32, fz: f32 }
fn body() -> Body { let mut b = Body::man().scale(0.99); b.sh = 0.182; b.limb = 1.08; b.head = 1.08; b }
fn look() -> Fc { Fc { w: 1.08, jaw: 1.13, chin: 1.0, cheek: 1.05, fat: 0.95, hollow: 0.10, brow: 1.10, nl: 1.05, nw: 1.38, hump: 0.0, lip: 0.85, mw: 1.0, eye: 1.0, open: 0.95, droop: 0.9, worry: 0.95, age: 1.0, bags: 1.0, tired: 0.75, part: 0.2, corner: -0.25, stub: 0.22, browk: 1.45, dirt: 0.0, red: 1.0, skin: rgb(0xdcb098), iris: rgb(0x38281a), browc: rgb(0x7d776e), ..Default::default() } }
impl O {
    fn deco(&self, q: V3) -> Dc {
        let mut c = Dc::default(); let (x, h) = (q.x, q.y); let ax = x.abs();
        // манжет куртки и шов над ним
        c.line((h - 0.030).abs(), 0.005, 0.004); if h < 0.028 && h > -0.03 { c.h += 0.0025 * (x.atan2(q.z) * 90.0).sin(); }
        if q.z > 0.0 {
            let vy = sat((h - 0.285) / 0.19); let vw = 0.056 * vy; let sd = ax - vw; if h > 0.28 { c.patch(sd, -0.017, SHR); if sd < 0.0 && h < 0.462 && ax < mix(0.022, 0.012, vy) { c.h += 0.009; c.m = TIEM; } if sd > 0.0 { let lw = 0.036 * vy.sqrt(); c.patch(sd - lw, 0.004, 0); } }
            else if h > -0.03 { c.line(x.abs(), 0.0055, 0.004); if ((h * 70.0).fract().abs() - 0.5).abs() < 0.25 && ax < 0.0035 { c.m = MET; } }
            c.patch(rect2(ax, h, 0.112, 0.225, 0.048, 0.055, 0.008), 0.004, 0); c.patch(rect2(ax, h, 0.112, 0.268, 0.051, 0.017, 0.005), 0.0045, 0); c.dot(((ax - 0.112).powi(2) + (h - 0.260).powi(2)).sqrt(), 0.0060, 0.002, MET);
            c.line(seg2(ax, h, 0.105, 0.075, 0.150, 0.150), 0.0055, 0.004);
            // бирка с именем и нашивка
            if x < 0.0 { c.patch(rect2(x, h, -0.110, 0.305, 0.034, 0.010, 0.002), 0.002, MET); }
        } else {
            c.patch(rect2(x, h, 0.0, 0.318, 0.152, 0.043, 0.004), 0.001, 0); if text("ОХРАНА", -x, h - 0.318, 0.0078) { c.m = LTR; } c.line((h - 0.395 + 0.05 * ax).abs(), 0.004, 0.0025); c.line((ax - 0.120).abs().max(h - 0.26), 0.004, 0.003);
        }
        c
    }
    fn trunk(&self, p: V3) -> (f32, V3, f32, Dc) {
        let q = self.r.bend(p); let mut d = lathe(q, spl(&PR, q.y), 0.38); d = smax(d, (q.y - 0.475).max(-0.030 - q.y), 0.030); d = smin(d, self.r.yoke(p, 0.022, DROP), 0.05); let mut cv = 1.0; let mut dc = Dc::default();
        if d < 0.034 {
            let wst = bell(q.y, 0.065, 0.055); let r = rings(q, 4.7, 22.0); let an = q.x.atan2(q.z); let g = creases(an * 6.0, q.y * 6.0, if q.z > 0.0 { 3.0 } else { 7.0 });
            let ax = q.x.abs() - 0.178; let ay = q.y - 0.385; let rr = (ax * ax + ay * ay).sqrt(); let ap = creases(ay.atan2(-ax) * 5.0 + if q.x > 0.0 { 9.0 } else { 0.0 }, rr * 9.0, 5.0); let wa = bell(rr, 0.095, 0.075) * 0.75; let wb = bell(q.y, 0.20, 0.12);
            d -= 0.0070 * wst * (g - 0.4) + 0.0050 * wst * (r - 0.4) + 0.0070 * wa * (ap - 0.4) + 0.0050 * wb * (rings(q, 8.0, 14.0) - 0.4);
            cv = 1.0 - (1.0 - g) * wst * 0.8 - (1.0 - ap) * wa * 0.8; dc = self.deco(q); d -= dc.h; }
        (d, q, cv.max(0.0), dc)
    }
    const SL: Sl = Sl { r: [0.077, 0.065, 0.049], len: 0.92, k: 1.0, sd: 4.0 }; const LG: Lg = Lg { r: [0.108, 0.080, 0.066], cut: 0.010, k: 1.05, sd: 6.0 }; const SH: Sh = Sh { w: 1.14, l: 1.05, toe: 0.7, sole: 0.018, heel: 0.010, shaft: 0.0 };
    /// брюки: таз (ниже манжета куртки)
    fn hips(&self, p: V3) -> f32 { let e = self.r.s.pelvis.l(p); let d = ell(e, v(0., -0.045, 0.004), v(0.186, 0.125, 0.140)); let (x, y) = (e.x.abs(), e.y + 0.13); d - 0.006 * bell(e.y, -0.09, 0.10) * (creases(y.atan2(x + 0.02) * 6.0 + if e.x > 0.0 { 5.0 } else { 0.0 }, (x * x + y * y).sqrt() * 8.0, 7.0) - 0.4) }
    fn cap(&self, q0: V3) -> D {
        let mut r = D::new(); let q = v(q0.x, q0.y - 0.36, q0.z).rotx(0.07); let bd = (q - v(0., 0.20, 0.10)).len() - 1.32; if bd > 0.3 { r.add(bd, CAP); return r; } let w = self.f.w; let z = q.z + 0.08;
        let nrm = |rx: f32, rz: f32| { let (a, b) = (q.x / rx, z / rz); let k = (a * a + b * b).sqrt(); (k - 1.0) * rx.min(rz) };
        r.add(smax(nrm(0.715 * w, 0.895), (q.y - 0.115).abs() - 0.125, 0.02), CAP);
        // тулья: расширяется кверху, перед приподнят, слегка примята
        let y = q.y - 0.10 * z; let s = ss(0.16, 0.56, y); let s2 = ss(0.78, 0.56, y); let fl = 1.0 + 0.30 * s * (0.35 + 0.65 * s2); let wr = 0.018 * (creases(q.x.atan2(z) * 5.0, y * 3.0, 2.0) - 0.4) * ss(0.2, 0.35, y); let d = smax(nrm(0.725 * w * fl, 0.905 * fl) - wr, (y - 0.67 - 0.05 * (1.0 - (q.x * q.x + z * z).min(1.0))).max(0.17 - y), 0.07); r.add(d * 0.72, CAP);
        r.add(smax(nrm(0.735 * w * 1.30, 0.915 * 1.30).abs() - 0.012, (y - 0.575).abs() - 0.016, 0.01) * 0.75, CORD);
        // козырёк
        if q.z > 0.2 { let zz = q.z - 0.28; let (a, b) = (q.x / (0.70 * w), zz / 0.82); let k = ((a * a + b * b).sqrt() - 1.0) * 0.70; let ys = q.y + 0.005 + 0.42 * (q.z - 0.72).max(-0.2) + 0.30 * q.x * q.x; r.add(smax(k, (ys * 0.90).abs() - 0.020, 0.02) * 0.85, VIS); }
        // шнур над козырьком и гладкая бляха
        if q.z > 0.0 { let c = (nrm(0.735 * w, 0.915).abs()).max((q.y - 0.050 - 0.06 * q.x * q.x).abs()) - 0.026; r.add(c * 0.9, CORD); r.add(sph(q.mx(), v(0.655 * w, 0.055, 0.32), 0.045), MET); }
        let b = q - v(0.0, 0.40, 0.97); r.add(ell(b.rotx(0.15), vs(0.0), v(0.095, 0.115, 0.045)), MET); r
    }
    fn must(&self, q: V3) -> f32 {
        let m = q.mx(); let mut d = cone(m, v(0.015, -0.432, 0.715), v(0.165, -0.475, 0.645), 0.058, 0.060); d = smin(d, cone(m, v(0.165, -0.475, 0.645), v(0.285, -0.585, 0.505), 0.058, 0.026), 0.03); if d > 0.12 { return d - 0.02; }
        let st = noise(v(m.x * 30.0 - q.y * 12.0, q.y * 9.0 + m.x * 6.0, if q.x > 0.0 { 1.0 } else { 6.0 })) * 0.65 + 0.35 * noise(v(m.x * 70.0 - q.y * 30.0, q.y * 15.0, 2.0)); d += (st - 0.5) * 0.040; if self.f.dbl || self.f.mouth > 0.02 { let (_, sd, _) = mouthy(m.x, q.y, &self.f); d = smax(d, 0.018 - sd, 0.02); } d
    }
    fn hairs(&self, q: V3) -> f32 { hair(q, &Hair { k: HK::Short, bang: 0.0, vol: -0.01, ..Default::default() }, &Face { wide: self.f.w, ..Default::default() }).max(q.y - 0.48).max((q.z - 0.12) * 0.9) }
    /// пояс, ключи, рация, погоны
    fn gear(&self, p: V3) -> D {
        let q = self.r.bend(p); let mut r = D::new(); let e = self.r.s.pelvis.l(p); let pr = spl(&PR, -0.055);
        let h = e.y + 0.052; let base = lathe(e, [pr[0] - 0.004, pr[1] - 0.004, pr[2] + 0.004], 0.38); r.add(smax(base - 0.004, h.abs() - 0.021, 0.004), LEA); if e.z > 0.0 { let z = pr[1] + pr[2] + 0.006; r.add(bx(e, v(0.0, -0.052, z), v(0.027, 0.025, 0.007), 0.004).max(-bx(e, v(0.004, -0.052, z), v(0.014, 0.013, 0.03), 0.003)), MET); }
        // ключи на кольце
        { let sw = 0.10 * (self.ph * TAU2).sin(); let a = Bone { o: v(0.125, -0.080, 0.128), ..Default::default() }.child(vs(0.0), -0.10, 0.45, sw); let l = a.l(e); if l.len() < 0.20 { let c = (l.x * l.x + (l.y + 0.020).powi(2)).sqrt(); r.add((((c - 0.022).powi(2) + l.z * l.z).sqrt() - 0.0035) * 0.9, MET); for i in 0..3 { let t = -0.35 + 0.35 * i as f32; let k = (l - v(0.0, -0.040, 0.004 * i as f32)).rotz(-t); r.add(cyl(v(k.x, k.z, k.y + 0.012), vs(0.0), 0.0115, 0.0025), MET); r.add(bx(k, v(0.0, -0.040, 0.0), v(0.0045, 0.022, 0.0022), 0.001), MET); r.add(bx(k, v(0.006, -0.055, 0.0), v(0.004, 0.005, 0.002), 0.001), MET); } } else { r.add(l.len() - 0.10, MET); } }
        // кобура для дубинки: кожаный чехол на правом боку
        { let l = e - v(-0.188, -0.105, 0.040); if l.len() < 0.2 { r.add(cone(l, v(0., 0.05, 0.), v(0., -0.070, 0.004), 0.026, 0.021), LEA); } }
        // рация на груди
        { let z = 0.186; let a = Bone { o: v(0.118, 0.345, 0.136), ..Default::default() }.child(vs(0.0), -0.22, 0.42, -0.05); let _ = z; let l = a.l(q); if l.len() < 0.25 { let mut d = bx(l, vs(0.0), v(0.028, 0.050, 0.019), 0.007); if l.z > 0.0 { d += 0.003 * ss(0.35, 0.5, ((l.y * 130.0).fract().abs() - 0.5).abs()) * ss(0.021, 0.019, l.x.abs()) * ss(0.012, 0.006, l.y); } r.add(d, RAD); r.add(cone(l, v(-0.016, 0.045, 0.0), v(-0.017, 0.150, -0.006), 0.0075, 0.0055), RAD); r.add(cyl(l, v(0.014, 0.055, 0.0), 0.0075, 0.010), RAD); r.add(sph(l, v(0.014, 0.036, 0.018), 0.0048), LED); } else { r.add(l.len() - 0.17, RAD); } }
        r
    }
    fn epaul(&self, p: V3) -> f32 { let c = self.r.s.chest.l(p).mx(); let y = 0.1325 * 0.99 - DROP; let a = Bone { o: v(0.133, y + 0.0705, -0.012), ..Default::default() }.child(vs(0.0), 0.0, 0.0, -0.06); let l = a.l(c); bx(l, vs(0.0), v(0.056, 0.0065, 0.027), 0.004) }
    /// фонарь: ось z кисти
    fn torch(&self, p: V3) -> D { let mut r = D::new(); let l = self.r.s.hand[0].l(p) - v(0.024, -0.076, 0.0); let bd = l.len() - 0.21; if bd > 0.05 { return D { d: bd, m: TORCH }; } let c = (l.x * l.x + l.y * l.y).sqrt(); let z = l.z * self.fz; let rad = 0.0165 + 0.0145 * ss(0.095, 0.135, z) + 0.0012 * ((z * 420.0).sin()) * ss(0.09, 0.07, z); let mut d = smax((c - rad) * 0.85, (z - 0.035).abs() - 0.145, 0.004); d = smax(d, -(c - 0.0262).max(0.168 - z), 0.002); r.add(d, TORCH); r.add((c - 0.0265).max((z - 0.164).abs() - 0.006), LENS); r }
}
const TAU2: f32 = 6.2831855;
impl Figure for O {
    fn map(&self, p: V3) -> D {
        let r1 = &self.r; let mut r = D::new(); let bt = cap(p, r1.s.pelvis.o, r1.s.chest.o + r1.s.chest.y * 0.05, 0.30); let mut d = if bt > 0.12 { bt } else { self.trunk(p).0 }; let mut m = TR;
        for i in 0..2 { let (s, _, _) = r1.sleeve(i, p, &Self::SL); if s < d { m = A0 + i as u32; } d = smin(d, s, 0.030); } r.add(d * 0.86, m);
        let mut d = if near(p, r1.s.pelvis.o, 0.24, r.d) { self.hips(p) } else { 9.0 }; let mut m = L0; for i in 0..2 { let (s, _, _) = r1.leg(i, p, &Self::LG); if s < d { m = L0 + i as u32; } d = smin(d, s, 0.040); } r.add(d * 0.86, m);
        if near(p, r1.s.spine.o, 0.42, r.d) { r.join(self.gear(p)); } if near(p, r1.s.chest.o, 0.33, r.d) { r.add(self.epaul(p), EPA); }
        for i in 0..2 { if near(p, r1.s.foot[i].o, 0.21, r.d) { r.join(r1.shoe(i, p, &Self::SH)); } } r1.hands_to(p, &mut r); r.join(self.torch(p));
        if !near(p, r1.s.head.o, 0.40, r.d) { return r; }
        let n = r1.s.neck.l(p); if n.len() < 0.30 { r.add(collar_f(n, 0.069, 0.044, 0.050, 0.024, 0.010, 0.0, 0.1), COL); r.add(collar(n, 0.082, 0.030, 0.056, 0.016, 0.066, 0.0), JCOL); r.add(smin(ell(n, v(0., -0.014, 0.080), v(0.017, 0.020, 0.012)), cone(n, v(0., -0.02, 0.082), v(0., -0.082, 0.102), 0.010, 0.0135), 0.01), TIEM); }
        r.join(r1.head(p, &self.f)); let q = r1.hq(p); let k = HU * r1.b.head; let mut h = self.cap(q); h.d *= k; r.join(h); r.add(self.hairs(q) * k, HR); r.add(self.must(q) * k * 0.8, MUS); r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let r1 = &self.r; let blk = rgb(0x34373e); let q = r1.hq(p); let met = |a: V3| Surf::new(rgb(0xa7a49b) * (0.7 + 0.5 * noise(a * 90.0))).spec(1.0, 22.0); let shr = |q: V3| Surf::new(cloth(rgb(0xa9b6bd), q, 1.0, 0.0, 0.3)).spec(0.04, 8.0); let tie = |q: V3| Surf::new(cloth(rgb(0x1b1c20), q, 1.0, 0.0, 0.2)).spec(0.10, 10.0);
        match m {
            TR => { let (_, q, cv, dc) = self.trunk(p); match dc.m { MET => met(q), SHR => shr(q), TIEM => tie(q), LTR => Surf::new(rgb(0xcfcdc2) * (0.75 + 0.35 * noise(q * 70.0))).spec(0.2, 8.0), _ => Surf::new(cloth(blk, q, cv, dc.e * 0.8, 0.5)).spec(0.10, 9.0) } }
            41 | 42 => { let (_, q, cv) = r1.sleeve((m - A0) as usize, p, &Self::SL); let e = gv(q.y + r1.b.uarm + r1.b.farm * 0.74, 0.0055); Surf::new(cloth(blk, q, cv, e, 0.5)).spec(0.10, 9.0) }
            43 | 44 => { let (_, q, cv) = r1.leg((m - L0) as usize, p, &Self::LG); let cr = gv(q.x, 0.005) * ss(0.0, 0.03, q.z) * ss(-0.10, -0.2, q.y); let c = cloth(rgb(0x2b2d33), q, cv, 0.0, 0.7) * (1.0 + 0.35 * cr); Surf::new(c.lerp(rgb(0x5a564c) * 0.7, 0.30 * ss(-0.62, -0.86, q.y) * fbm(q * 12.0, 2))).spec(0.05, 7.0) }
            EPA => { let c = r1.s.chest.l(p).mx(); let b = rect2(c.x, c.z, 0.133, -0.012, 0.047, 0.018, 0.003); if ((c.x - 0.098).powi(2) + (c.z + 0.012).powi(2)).sqrt() < 0.007 { return met(c); } Surf::new(if b > 0.0 { rgb(0x8f9196) } else { rgb(0x202227) }).spec(0.1, 9.0) }
            JCOL => Surf::new(cloth(blk * 1.25, r1.s.neck.l(p), 1.0, 0.0, 0.3)).spec(0.10, 9.0), COL => shr(r1.s.neck.l(p)), TIEM => tie(p), LENS => Surf::new(rgb(0xfff2d0) * 0.70).emis(1.0), LED => Surf::new(rgb(0xc02010)).spec(0.8, 20.0), TORCH => Surf::new(rgb(0x3a3b3d)).spec(0.9, 22.0),
            CAP => { let g = fbm(q * 4.0, 3); let band = ss(0.60, 0.585, q.y - 0.36 + 0.36); Surf::new(rgb(0x34373e).lerp(rgb(0x4a1f20), band * 0.85) * (0.8 + 0.35 * g) * (0.92 + 0.14 * noise(q * 40.0))).spec(0.08, 8.0) }
            VIS => Surf::new(rgb(0x17181a)).spec(0.9, 26.0), CORD => Surf::new(rgb(0x7f807c) * (0.65 + 0.5 * noise(q * 45.0))).spec(0.4, 14.0), MET => met(q), RAD => Surf::new(rgb(0x26272a) * (0.8 + 0.4 * noise(p * 70.0))).spec(0.35, 16.0),
            LEA => Surf::new(rgb(0x1e1b19) * (0.7 + 0.6 * noise(r1.s.pelvis.l(p) * 50.0))).spec(0.35, 16.0), SHOE => Surf::new(rgb(0x1b1a1a)).spec(0.6, 22.0), SOLE => Surf::new(rgb(0x111010)).spec(0.05, 8.0),
            HR => hair_surf(q, &Hair { col: rgb(0x55504a), grey: 1.3, ..Default::default() }), MUS => { let m = q.mx(); let s = noise(v(m.x * 30.0 - q.y * 12.0, q.y * 9.0 + m.x * 6.0, if q.x > 0.0 { 1.0 } else { 6.0 })); Surf::new(rgb(0xb5b0a6) * (0.42 + 0.85 * s)).spec(0.15, 12.0) }
            HAND => Surf::new(rgb(0xc4937b) * (0.74 + 0.35 * noise(p * 70.0))).spec(0.12, 14.0).sss(0.45),
            NECK => { let l = r1.s.neck.l(p); let nsk = look().skin.lerp(self.f.skin, ss(-0.005, 0.055, l.y)); Surf::new(nsk * v(0.97, 0.84, 0.80) * (0.72 + 0.3 * fbm(l * 40.0, 2)) * (0.75 + 0.25 * ss(0.10, 0.04, l.y))).spec(0.12, 14.0).sss(0.5) }
            _ => { let _ = n; skin1(q, &self.f, m) }
        }
    }
}
fn mk(md: Md, f: f32) -> O {
    let b = body(); let g = Gait { step: 0.27, arms: 0.24, knee: 0.85, sway: 0.034, elbow: 0.30, lean: -0.015, hunch: 0.05, ab: 0.21, bob: 1.0, limp: 0.12, twist: 1.1 }; let mut fc = look(); let mut ph = f; let mut fz = 1.0;
    let mut r = match md { Md::Bang(k) => { ph = 0.0; fc = fc.scream(if k % 2 == 1 { 1.0 } else { 0.8 }); let mut r = bang(b, DROP, k, 0.05); fz = -1.0; r.curl[0] = 1.0; if k < 2 { let y = v(0.05, -1.0, -0.15).norm(); let z = v(0.12, 0.0, -1.0).norm(); let x = y.cross(z).norm(); let z = x.cross(y); r.s.hand[0] = Bone { o: r.s.hand[0].o + v(0.0, 0.0, -0.05), x, y, z }; } r } Md::Face => { fc.worry = 0.4; ph = 0.0; R1::new(b, &stand2(), DROP) }
        _ => { let mut p = walk(f, &g); p.proll *= 1.5; p.hy = 0.10 * (f * TAU2).sin(); let s = (f * TAU2).cos(); p.arm[0] = Arm { fl: 0.30 - 0.05 * s, ab: 0.20, tw: -0.15, el: 0.95 + 0.05 * (f * TAU2 * 2.0).sin(), wr: 0.0 }; R1::new(b, &p, DROP) } };
    // фонарь смотрит вперёд и чуть вниз
    match md { Md::Bang(_) => {} _ => { let ph2 = f * TAU2; let z = v(0.10 + 0.05 * ph2.sin(), -0.16 + 0.03 * (2.0 * ph2).sin(), 1.0).norm(); let y0 = v(0.25, 0.85, -0.10); let x = y0.cross(z).norm(); let y = z.cross(x); let o = r.s.hand[0].o; r.s.hand[0] = Bone { o, x, y, z }; r.curl[0] = 1.0; } }
    fc.gaze = look_at(&r.s); if md == Md::Dbl { fc = fc.twin(); } O { r, f: fc, ph, fz }
}
fn stand2() -> Pose { let mut p = stand(); p.arm[0].el = 0.9; p.arm[0].fl = 0.3; p }
fn main() { let hc: V3 = mk(Md::Face, 0.0).r.s.head.o + v(0.0, 0.020, 0.0); let pr = std::env::var("PROBE").is_ok(); let o: Vec<f32> = std::env::var("DC").unwrap_or("0,0".into()).split(',').map(|x| x.parse().unwrap()).collect(); let t = hc + v(o[0], o[1], 0.0);
    let cam = if pr { Cam::close(t, 1.0, 0.95, 100, 100) } else { Cam::close(t, 0.320, 0.95, 384, 384) };
    run("ohrannik_ds", vec![Clip { name: if pr { "probe" } else { "dscare" }, n: if pr { 1 } else { 2 }, cam, make: Box::new(move |f| Box::new(mk(Md::Dbl, f))) }]); }
