//! Демон «Ползун»: ползёт на четвереньках, руки вдвое длиннее нормы, голова висит вывернутая темем вниз.
use art::prelude::*;
#[path = "../shared/dem1.rs"] mod dem1;
use dem1::*;
const CLOTH: u32 = 40; const HAIRS: u32 = 41; const RAG: u32 = 42; const NAIL: u32 = 43; const GUM: u32 = 44; const TONG: u32 = 45; const THREAD: u32 = 46; const WALL: u32 = 47;
const UA: f32 = 0.52; const FA: f32 = 0.88; const HK: f32 = 0.142; const FT: f32 = 0.40;
#[derive(Clone, Copy)]
struct Pose1 { chest: Bone, pelvis: Bone, head: Bone, open: f32, wr: [V3; 2], hd: [HandP; 2], pole: [V3; 2], an: [V3; 2], kp: [V3; 2], /// стекло: плоскость z, о которую плющится тело
    glass: f32, cam: V3, wind: V3, hairl: f32, seed: u32, fine: f32, eyes: V3, part: f32 }
struct Pz { p: Pose1, sh: [V3; 2], el: [V3; 2], ua: [Bone; 2], fa: [Bone; 2], hands: [HandG; 2], hip: [V3; 2], kn: [V3; 2], feet: [HandG; 2], neck: Vec<V3>, cords: Vec<(V3, V3, f32, f32)>, nc: V3, nr: f32, hair: Strands, rags: Strands, tb: (V3, f32) }

/// складки мокрой ткани, м. u — координата поперёк складок, p — точка (вдоль складок шум вытянут)
fn folds(u: f32, p: V3) -> f32 { let w = noise(p * 5.0) * 1.6 + noise(p * 13.0) * 0.5; let a = 1.0 - (noise(v(u * 17.0 + w, p.x * 3.5 + p.z * 3.0, 1.0)) * 2.0 - 1.0).abs(); let b = 1.0 - (noise(v(u * 41.0 - w * 1.7, p.x * 7.0, p.z * 7.0 + 4.0)) * 2.0 - 1.0).abs(); let k = ss(0.30, 0.65, noise(p * 7.0 + vs(17.0))); 0.013 * a * a * (0.35 + 0.65 * k) + 0.006 * b * b * k + 0.0012 * (noise(p * 60.0) - 0.5) - 0.006 }
// ---------------- голова (единицы головы: подбородок -1, темя +1) ----------------
const JR: f32 = 0.70; const JD: V3 = v(0.0, -0.30, 0.02); const JH: V3 = v(0.0, -0.10, -0.06);
/// из пространства головы в пространство челюсти и обратно
fn jaw(q: V3, op: f32) -> V3 { (q - JH - JD * op).rotx(-op * JR) + JH }
fn unjaw(a: V3, op: f32) -> V3 { (a - JH).rotx(op * JR) + JH + JD * op }
const ARC_U: V3 = v(0.285, 0.13, 0.420); const ARC_L: V3 = v(0.268, 0.13, 0.400);
/// полость рта (SDF): внутри отрицательная
fn mouth_cut(q: V3, qj: V3, op: f32) -> f32 {
    let c = (q.x / 0.36).powi(2); let yu = -0.365 + 0.045 * op + 0.13 * c + 0.05 * bell(q.x, 0.0, 0.10) + 0.030 * (noise(v(q.x * 11.0, 2.0, 0.0)) - 0.5); let yl = -0.530 - 0.085 * op + 0.17 * (qj.x / 0.36).powi(2) + 0.035 * (noise(v(q.x * 10.0, 7.0, 0.0)) - 0.5);
    let w = 0.375 + 0.005 * op + 0.02 * (noise(v(1.0, q.y * 12.0, 4.0)) - 0.5); let a = smax(q.y - yu, yl - qj.y, 0.06); smax(a, smax(q.x.abs() - w, -(q.z - 0.05 + 0.25 * op), 0.05), 0.07)
}
fn throat(q: V3, op: f32) -> f32 { let a = v(0., -0.44 - 0.36 * op, 0.25); let b = v(0., -0.62 - 0.45 * op, -0.55); let t = sat((q - a).dot(b - a) / (b - a).dot(b - a)); cone(q, a, b, 0.25 * op + 0.02, 0.08) - 0.026 * (t * 40.0 + 2.0 * noise(q * 5.0)).sin() }
fn eyeo(x: f32) -> f32 { if x < 0.0 { 1.0 } else { 0.72 } }
const EC: V3 = v(0.255, 0.010, 0.480); const ER: f32 = 0.142;
fn phead(q0: V3, op: f32, hi: bool) -> D {
    let mut r = D::new(); let b = (q0 - v(0., -0.25 * op, 0.0)).len() - 1.40 - 0.45 * op; if b > 0.35 { return D { d: b, m: SKIN }; }
    let q = v(q0.x + 0.035 * (q0.y * 2.2).sin(), q0.y, q0.z); let m = q.mx(); let qj = jaw(q, op); let mj = qj.mx();
    // череп: вытянутый, с шишкой и острым гребнем
    let mut d = ell(q, v(0.01, 0.29, -0.16), v(0.60, 0.70, 0.78)); d = smin(d, ell(q, v(0.12, 0.58, -0.24), v(0.38, 0.38, 0.46)), 0.10); d = smin(d, ell(m, v(0.17, 0.42, 0.36), v(0.24, 0.20, 0.20)), 0.16);
    d = smin(d, ell(q, v(0., -0.06, 0.14), v(0.36, 0.40, 0.46)), 0.14);
    // надбровья, скулы
    d = smin(d, cone3(m, v(0.06, 0.150, 0.640), v(0.46, 0.13, 0.36), 0.060, 0.090, 0.060), 0.08);
    d = smin(d, cone3(m, v(0.20, -0.175, 0.560), v(0.585, -0.07, 0.04), 0.060, 0.078, 0.045), 0.06);
    d = smax(d, -ell(m, v(0.80, 0.20, 0.34), v(0.25, 0.30, 0.30)), 0.10);
    d = smin(d, ell(q, v(0., -0.31, 0.40), v(0.335, 0.150, 0.255)), 0.09);
    // нижняя челюсть
    let mut j = cone(mj, v(0.375, -0.54, -0.02), v(0.12, -0.84, 0.42), 0.070, 0.085); j = smin(j, cone(mj, v(0.43, -0.12, -0.08), v(0.375, -0.54, -0.03), 0.050, 0.075), 0.05); j = smin(j, ell(qj, v(0.01, -0.86, 0.45), v(0.155, 0.120, 0.105)), 0.07); j = smin(j, ell(qj, v(0., -0.665, 0.28), v(0.305, 0.145, 0.290)), 0.08); j = smin(j, ell(qj, v(0., -0.78, 0.10), v(0.24, 0.06, 0.28)), 0.08);
    d = smin(d, j, 0.08);
    // щёки: кожа, натянутая между скулой и челюстью
    let up = v(0.40, -0.17, 0.26); let lo = unjaw(v(0.345, -0.60, 0.14), op); d = smin(d, cone3(m, up, lo, 0.070, 0.040, 0.060), 0.10);
    d = smax(d, -ell(m, v(0.560, -0.40, 0.40), v(0.150, 0.215, 0.25)), 0.09);
    // глазницы и провалившийся нос
    d = smax(d, -ell(m, v(0.265, 0.010, 0.760), v(0.190, 0.150, 0.27)), 0.06);
    d = smin(d, cone(q, v(0.005, 0.12, 0.640), v(0.020, -0.09, 0.715), 0.036, 0.040), 0.065);
    d = smax(d, -cone(m, v(0.032, -0.105, 0.745), v(0.060, -0.225, 0.680), 0.022, 0.042), 0.022);
    // морщины
    if d < 0.075 { let fh = bell(q.y, 0.44, 0.32) * bell(m.x, 0.0, 0.55) * ss(0.05, 0.35, q.z); let ph = q.y + 0.06 * (q.x * 7.0 + 0.6).cos() + 0.06 * noise(q * 5.0); d += 0.030 * fh * (0.5 + 0.5 * (ph * 46.0).sin()).powi(3);
        let fr = bell(m.x, 0.05, 0.07) * bell(q.y, 0.17, 0.13); d += 0.020 * fr * (0.5 + 0.5 * (m.x * 85.0).cos());
        let e = m - v(EC.x, EC.y, 0.0); let ea = e.y.atan2(e.x); let er = (e.x * e.x + e.y * e.y).sqrt(); d += 0.014 * bell(er, 0.25, 0.13) * ss(0.1, 0.35, q.z) * (0.5 + 0.5 * (er * 95.0 + 2.0 * (ea * 3.0).sin() + 3.0 * noise(q * 8.0)).sin()) * ss(0.4, -0.5, e.y / er.max(0.01)); d += 0.012 * bell(er, 0.30, 0.13) * ss(0.0, 0.3, q.z) * ss(0.2, 0.7, e.x / er.max(0.01)) * (0.5 + 0.5 * (ea * 17.0 + 2.0 * noise(q * 9.0)).sin());
        let k = m - v(0.37, -0.40, 0.34); let kr = k.len(); d += 0.016 * bell(kr, 0.17, 0.17) * (0.5 + 0.5 * (kr * 72.0 + 2.5 * noise(q * 7.0)).sin()); let vl = (bell(q.y, -0.27, 0.13) * ss(0.35, 0.5, q.z)).max(bell(qj.y, -0.63, 0.14) * ss(0.30, 0.42, qj.z)); d += 0.016 * vl * (0.5 + 0.5 * (q.x * 62.0 + 3.0 * noise(q * 8.0)).sin());
        d -= 0.013 * vein(q * 0.13 + vs(2.0)) + 0.014 * (ridge(q * 8.0, 2) - 0.5) + 0.005 * (noise(q * 34.0) - 0.5);
        if hi && d.abs() < 0.03 { let c = cell(q * 24.0 + vs(0.6) * noise(q * 9.0)); d += 0.0065 * ss(0.45, 0.10, c.0) * noise(q * 5.0 + vs(3.0)) - 0.0060 * (ridge(v(q.x * 26.0, q.y * 40.0, q.z * 26.0), 2) - 0.5) - 0.005 * vein(q * 0.30 + vs(5.0)) + 0.0015 * (noise(q * 95.0) - 0.5); } }
    // рот
    let mc = mouth_cut(q, qj, op); d = smax(d, -mc, 0.030);
    if op > 0.05 { d = smax(d, -throat(q, op), 0.06); }
    r.add(d, SKIN);
    // уши: сморщенные
    let e = m - v(0.590, 0.02, -0.12); if e.len() < 0.5 { let e = e.roty(-0.35).rotz(-0.12); let k = if q.x > 0.0 { 0.55 } else { 1.0 }; let ear = smax(ell(e, v(0.0, 0.05 * (1.0 - k), 0.0), v(0.045, 0.160 * k, 0.095)), -ell(e, v(0.05, 0.01, 0.015), v(0.045, 0.11 * k, 0.06)), 0.03) + 0.014 * noise(q * 14.0); r.adds(ear, SKIN, 0.05); }
    // глаза навыкате; левый распахнут, правое веко сползло
    let eo = eyeo(q.x); let tl = (m.x - EC.x) * mix(-0.25, 0.10, ss(0.7, 1.0, eo)); let lid = sph(m, EC, ER + 0.024) + 0.008 * (noise(q * 24.0) - 0.3); let hole = ell(m, v(EC.x, EC.y - 0.012 + tl - 0.02 * (1.0 - eo), 0.72), v(0.122, 0.082 * eo, 0.32)) + 0.006 * (noise(q * 30.0) - 0.5); let lid = smax(lid, -hole, 0.014); let mut l2 = smin(r.d, lid, 0.040); l2 = smax(l2, -hole, 0.010); r.d = l2; r.add(sph(m, EC, ER), EYE);
    // дёсны и зубы
    if mc < 0.25 { let gum = |a: V3, y: f32, q: V3| { let t = ((q.x / a.x).powi(2) + ((q.z - a.y) / a.z).powi(2)).sqrt(); let l = (t - 1.0).abs() * a.x; let h = (q.y - y).abs() - 0.05; let an = (q.x / a.x).atan2((q.z - a.y) / a.z); let bumps = 0.008 * (an * TAU / 0.20).cos() * ss(0.06, 0.0, (q.y - y).abs() - 0.02) + 0.012 * (noise(q * 24.0) - 0.5); (v(l.max(0.0), h.max(0.0), 0.0).len() - 0.030 - bumps) * 0.8 };
        r.add(smax(smax(gum(ARC_U, -0.265, q), -(q.z - 0.1), 0.02), mc - 0.004, 0.02), GUM); r.add(smax(smax(gum(ARC_L, -0.640, qj), -(qj.z - 0.1), 0.02), mc - 0.004, 0.02), GUM);
        r.add(teeth(q, -0.300, -1.0, 0.160, ARC_U, 0.200, 1.35, 11), TEETH); r.add(teeth(qj, -0.605, 1.0, 0.145, ARC_L, 0.190, 1.35, 23), TEETH);
        // язык: распухший, тянется наружу
        let k = op; let a = v(0.02, -0.66, -0.05); let b = v(0.03, -0.60 + 0.10 * k, 0.24); let c = v(0.05, -0.53 + 0.05 * k, 0.42 + 0.16 * k); let mut t = cone(qj, a, b, 0.12, 0.105); t = smin(t, cone(qj, b, c, 0.105, 0.060), 0.05); t = smax(t, -ell(qj, v(0.035, -0.45 + 0.08 * k, 0.30), v(0.022, 0.07, 0.30)), 0.05); r.add((t + 0.014 * (noise(q * 26.0) - 0.5)) * 0.85, TONG);
        if op > 0.10 { // задняя стенка глотки
            let c = v(0.0, -0.46 - 0.42 * op, -0.24); let w = smax(ell(q, c, v(0.335, 0.26 + 0.44 * op, 0.20)), -(qj.y + 0.70), 0.05); if w < 0.10 { let w = smax(w, -throat(q, op), 0.06) - 0.020 * ((q.y * 34.0 + 5.0 * q.x.abs() + 3.0 * noise(q * 4.0)).sin()) * ss(0.02, 0.12, q.x.abs()) - 0.012 * (noise(q * 20.0) - 0.5); r.add(w * 0.8, WALL); } else { r.add(w, WALL); } }
        if op > 0.15 { // нити слюны и рваной кожи
            for i in 0..6 { let x = [-0.24, -0.19, -0.10, 0.07, 0.19, 0.23][i]; if i == 3 && op > 0.9 { continue; } let z = |a: V3| a.y + a.z * (1.0 - (x / a.x) * (x / a.x)).max(0.0).sqrt(); let a = v(x, -0.45, z(ARC_U)); let b = unjaw(v(x * 0.93 + 0.03 * (i as f32 * 2.1).sin(), -0.47, z(ARC_L)), op); let mid = a.lerp(b, 0.5) + v(0.0, 0.0, -0.03); let w = 0.0018 + 0.0011 * ((i * 7) % 3) as f32; let (mid, b) = if i == 2 || i == 4 { (a.lerp(b, 0.22), a.lerp(b, 0.45) + v(0.01, 0.0, 0.0)) } else { (mid + v(0.03 * (i as f32 * 1.7).sin(), -0.05 * op, 0.0), b) }; r.add(bez(q, a, mid, b, w * 2.6, w).min(ell(q, a.lerp(mid, 0.3 + 0.12 * i as f32), v(0.0075, 0.020, 0.0075))), THREAD); }
            for s in [-1.0f32, 1.0] { for i in 0..4 { let t = i as f32 / 3.0; let a = v(s * (0.365 - 0.05 * t), -0.27 - 0.03 * t, 0.12 + 0.20 * t); let b = unjaw(v(s * (0.35 - 0.05 * t), -0.52, 0.10 + 0.20 * t), op); r.adds(cone3(q, a, b, 0.034, 0.008 + 0.006 * ((i + (s > 0.0) as usize) % 2) as f32, 0.030) + 0.010 * (noise(q * 22.0) - 0.5), GUM, 0.02); } } }
    }
    r
}
fn head_surf(q: V3, m: u32, op: f32, eyes: V3) -> Surf {
    let a = q.mx(); let qj = jaw(q, op);
    match m {
        EYE => { let s = if q.x < 0.0 { -1.0 } else { 1.0 }; let n = (q - v(s * EC.x, EC.y, EC.z)).norm(); let g = (eyes + v(-s * 0.05, if s > 0.0 { 0.10 } else { 0.0 }, 0.0)).norm(); let k = n.dot(g); let t = n - g * k; let an = t.y.atan2(t.x); let bl = (ss(0.78, 0.97, 1.0 - (noise(v(an * 5.0 + 1.6 * noise(n * 9.0), k * 5.0, s)) * 2.0 - 1.0).abs()) + 0.7 * ss(0.84, 0.98, 1.0 - (noise(v(an * 12.0 + 2.0 * noise(n * 17.0), k * 9.0, s + 5.0)) * 2.0 - 1.0).abs())).min(1.0) * ss(0.96, 0.80, k); let w = rgb(0xa89a76).lerp(rgb(0x7c1a10), bl * 0.80).lerp(rgb(0x5a3020), ss(0.80, 0.35, k)) * (0.62 + 0.38 * ss(0.55, -0.1, n.y));
            let c = if k > 0.9935 { vs(0.004) } else if k > 0.945 { rgb(0x9aa39a).lerp(rgb(0x2e3836), ss(0.978, 0.947, k)) * (0.65 + 0.6 * noise(v(an * 9.0, 0.0, 1.0))) } else { w }; Surf::new(c).spec(1.8, 130.0) }
        TEETH => { let u = (q.y + 0.300).abs().min((qj.y + 0.605).abs()); let n = fbm(v(q.x * 26.0, q.y * 6.0, q.z * 26.0), 3); let c = rgb(0xb09c72).lerp(rgb(0x3a2412), ss(0.085, 0.0, u) * 0.9 + ss(0.45, 0.75, n) * 0.7); Surf::new(c * (0.65 + 0.5 * n)).spec(0.60, 45.0) }
        GUM => Surf::new(rgb(0x4a2320).lerp(rgb(0x241310), ss(0.4, 0.7, fbm(q * 7.0, 2))) * (0.45 + 0.9 * fbm(q * 14.0, 3))).spec(0.8, 45.0).sss(0.3),
        TONG => Surf::new(rgb(0x4e2628).lerp(rgb(0x2a1a22), ss(0.45, 0.65, fbm(q * 6.0, 2))) * (0.5 + 0.9 * fbm(q * 18.0, 2))).spec(0.9, 40.0).sss(0.3),
        THREAD => Surf::new(rgb(0x75685a)).spec(2.0, 70.0), WALL => { let k = ss(-0.02, 0.22, throat(q, op)) * (0.35 + 0.65 * ss(0.0, 0.30, q.x.abs())); Surf::new(rgb(0x030101).lerp(rgb(0x34110f), k) * (0.5 + 0.9 * fbm(q * 11.0, 3))).spec(1.0, 40.0) }
        _ => { let mut c = skin(q * 0.125, rgb(0xa99c8a) * (0.72 + 0.50 * fbm(q * 2.7 + vs(1.0), 3)), 0.62); c = c.lerp(c * v(0.62, 0.36, 0.36), vein(q * 0.34 + vs(5.0)) * 0.45); let sp = cell(q * 13.0); c = c.lerp(rgb(0x3a2a20), ss(0.24, 0.10, sp.0) * ss(0.55, 0.9, sp.2) * 0.6); let c0 = c; let wv = 0.03 * (noise(q * 12.0) - 0.5);
            // запавшие чёрные глазницы
            let e = ell(a, v(0.262, -0.01, 0.72), v(0.225, 0.190, 0.34)) + wv; c = c.lerp(c * v(0.20, 0.15, 0.17), ss(0.07, -0.05, e)); let rim = ss(0.030, 0.004, sph(a, EC, ER)); c = c.lerp(rgb(0x4e1a14) * (0.6 + 0.8 * noise(q * 30.0)), rim * 0.9);
            // потёки из глаз
            let tx = a.x - 0.235 + 0.05 * (noise(v(q.y * 6.0, q.x.signum(), 0.0)) - 0.5); let tr = ss(0.045, 0.012, tx.abs()) * ss(-0.05, -0.12, q.y) * ss(-0.75, -0.25, q.y) * ss(0.25, 0.4, q.z); c = c.lerp(rgb(0x1a0f0c), tr * 0.75 * (0.5 + 0.5 * noise(v(q.x * 60.0, q.y * 6.0, 0.0))));
            let mc = mouth_cut(q, qj, op); c = c.lerp(c0 * v(0.34, 0.19, 0.18), ss(0.11, 0.010, mc + wv) * 0.9); if mc < 0.012 || (op > 0.05 && throat(q, op) < 0.02) { c = rgb(0x33120f).lerp(rgb(0x050102), ss(0.42, 0.0, q.z)) * (0.6 + 0.6 * noise(q * 16.0)); return Surf::new(c).spec(0.7, 35.0); }
            let ns = ell(a, v(0.048, -0.165, 0.72), v(0.045, 0.085, 0.09)); c = c.lerp(rgb(0x0c0504), ss(0.025, -0.015, ns)); let hol = ell(a, v(0.560, -0.40, 0.40), v(0.19, 0.25, 0.28)) + wv; c = c.lerp(c * v(0.42, 0.38, 0.42), ss(0.07, -0.08, hol)); let tm = ell(a, v(0.74, 0.20, 0.34), v(0.25, 0.28, 0.30)); c = c.lerp(c * v(0.62, 0.58, 0.64), ss(0.06, -0.08, tm));
            // корни волос
            let sc = ss(0.45, 0.75, q.y - 0.25 * q.z) * (0.4 + 0.6 * noise(q * 30.0)); c = c.lerp(rgb(0x1d1713), sc * 0.55); let wet = sat(ss(0.22, 0.02, mc) + ss(0.08, -0.02, e) + ss(0.50, 0.70, fbm(q * 4.0, 2))); Surf::new(c).spec(0.25 + 0.75 * wet, 20.0 + 26.0 * wet).sss(0.40) }
    }
}
impl Pz {
    fn new(p: Pose1) -> Pz {
        let mut p = p; { let h = p.head; let d = (p.cam - h.o).norm(); let e = v(d.dot(h.x), d.dot(h.y), d.dot(h.z)); p.eyes = v(e.x.max(-0.45).min(0.45), e.y.max(-0.35).min(0.35), e.z.max(0.6)) + p.eyes * 0.0; } let mut sh = [vs(0.0); 2]; let mut el = sh; let mut ua = [Bone::default(); 2]; let mut fa = ua; let mut hip = sh; let mut kn = sh; let mut feet = vec![]; let mut hands = vec![]; let bk = -p.chest.z;
        for i in 0..2 { let s = SG[i]; sh[i] = p.chest.w(v(s * 0.205, 0.150, 0.005)); let rch = (p.wr[i] - sh[i]).norm(); sh[i] += rch * 0.035; let (e, h) = ik(sh[i], p.wr[i], UA, FA, p.pole[i]); el[i] = e; p.wr[i] = h; ua[i] = limb(sh[i], e, bk); fa[i] = limb(e, h, p.hd[i].nrm + v(0.001, 0.0, 0.0)); let mut hd = p.hd[i]; hd.w = h; hd.sg = s; hands.push(mkhand(&hd));
            hip[i] = p.pelvis.w(v(s * 0.090, -0.03, 0.0)); let (k, a) = ik(hip[i], p.an[i], 0.44, 0.45, p.kp[i]); kn[i] = k; p.an[i] = a; let fd = v(s * 0.45, if p.glass < 9.0 { 0.0 } else { -0.10 }, 0.9); feet.push(mkhand(&HandP { w: a + v(0., -0.045, 0.), dir: fd, nrm: v(0., 1., 0.), sg: s, sz: 1.25, flen: 0.62, palm: 1.25, spread: 0.20, c: [[-0.12, 0.45, 0.3]; 4], th: [0.5, 0.2, 0.1], thin: 1.15, nail: 1.0, ..Default::default() })); }
        // шея: перекрученная, с жилами
        let n0 = p.chest.w(v(0.0, 0.20, -0.015)); let n1 = p.head.w(v(0.0, -0.32, -0.42) * HK); let md = n0.lerp(n1, 0.5) + p.chest.y * 0.10 + v(0.0, 0.03, 0.0); let mut neck = vec![]; for i in 0..=7 { let t = i as f32 / 7.0; neck.push(n0.lerp(md, t).lerp(md.lerp(n1, t), t)); }
        let mut cords = vec![]; for c in 0..5 { for i in 0..7 { let f = |i: usize| { let t = i as f32 / 7.0; let y = (neck[(i + 1).min(7)] - neck[i.max(1) - 1]).norm(); let x = y.cross(v(0.0, 0.2, 1.0)).norm(); let z = x.cross(y); let a = c as f32 * 1.2566 + t * 2.6; let r = mix(0.043, 0.032, sat(t * 1.3)); (neck[i] + (x * a.cos() + z * a.sin()) * r, mix(0.012, 0.009, t)) }; let (a, b) = (f(i), f(i + 1)); cords.push((a.0, b.0, a.1, b.1)); } }
        let nc = neck[3]; let nr = neck.iter().map(|q| (*q - nc).len()).fold(0.0, f32::max) + 0.08;
        let mut s = Pz { p, sh, el, ua, fa, hands: [hands[0].clone(), hands[1].clone()], hip, kn, feet: [feet[0].clone(), feet[1].clone()], neck, cords, nc, nr, hair: Strands::build(vec![], 0.02), rags: Strands::build(vec![], 0.03), tb: ((p.chest.o + p.pelvis.o) * 0.5, (p.chest.o - p.pelvis.o).len() * 0.5 + 0.36) };
        s.grow_hair(); s.grow_rags(); s
    }
    fn grow_hair(&mut self) {
        let h = self.p.head; let mut r = Rng::new(self.p.seed); let mut out = vec![]; let fine = self.p.fine; let wind = self.p.wind; let gz = self.p.glass;
        let push = |p: V3| { let mut q = h.l(p) / HK; for (c, e) in [(v(0.01, 0.27, -0.14), v(0.66, 0.77, 0.84)), (v(0., -0.15, 0.16), v(0.50, 0.55, 0.60))] { let a = q - c; let k = v(a.x / e.x, a.y / e.y, a.z / e.z).len(); if k < 1.0 { q = c + a * (1.0 / k.max(0.2)); } } let mut w = h.w(q * HK); if w.z > gz - 0.004 { w.z = gz - 0.004; } w };
        let cl = if std::env::var("NOHAIR").is_ok() { 0 } else { (78.0 * fine.sqrt()) as usize }; for _ in 0..cl {
            // кожа головы: лысины между пучками
            let (a, y) = (r.r(0.0, TAU), r.r(-0.25, 1.0)); let k = (1.0 - y * y).max(0.0).sqrt(); let n = v(k * a.cos(), y, k * a.sin()); if n.y < 0.30 + 0.62 * n.z.max(0.0) { if !(n.z < -0.1 && n.y > -0.25) { continue; } } if noise(n * 3.1 + vs(4.0)) < 0.36 { continue; } if self.p.part > 0.0 && n.z > -0.05 && r.f() < self.p.part * ss(0.75, 0.30, n.x.abs()) { continue; }
            let c = v(0.01, 0.27, -0.14) + v(n.x * 0.625, n.y * 0.735, n.z * 0.80); let len = r.r(0.26, 0.52) * self.p.hairl; let wv = r.r(0.25, 0.75); let cs = r.0; let nh = (9.0 * fine) as usize;
            for i in 0..nh { let o = v(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)) * 0.055; let q0 = c + o; let mut g = Rng(cs | 1); let l = len * r.r(0.65, 1.1); let mut one = vec![]; let nn = { let w = h.wd((n + v(0.0, 0.0, -0.3)).norm()); (w * 0.45 + v(0.0, -0.75, 0.0) - w * (w.y * -0.75).max(0.0)).norm() }; let sp = o * HK * 0.5;
                strand(&mut one, &mut g, h.w(q0 * HK), nn, l, 0.0026 / fine.powf(0.40), 14, 0.62, wv, HAIRS, &push, &|p, t| wind * t + h.wd(sp) * (22.0 * (1.0 - t)) + v(noise(p * 21.0 + vs(i as f32)) - 0.5, 0.0, noise(p * 21.0 + vs(i as f32 + 40.0)) - 0.5) * 0.9); let id = r.f(); if self.p.part > 0.0 && r.f() < self.p.part && one.iter().any(|g| { let q = h.l(g.b) / HK; q.z > 0.25 && q.x.abs() < 0.40 && q.y < 0.40 && q.y > -1.0 - self.p.open * 0.5 }) { continue; } for s in &mut one { s.id = id; } out.extend(one); } }
        self.hair = Strands::build(out, 0.013 / fine.powf(0.6));
    }
    fn grow_rags(&mut self) {
        let mut r = Rng::new(self.p.seed + 77); let mut out = vec![]; let (c, e) = (self.p.chest, self.p.pelvis); let w = self.p.wind; let gz = self.p.glass; let id = move |mut p: V3| { if p.z > gz - 0.01 { p.z = gz - 0.01; } p }; let down = v(0., -1., 0.);
        // низ робы: лоскуты с живота, боков и таза
        for i in 0..44 { let t = i as f32 / 43.0; let x = r.r(-1.0, 1.0); let p = if i < 24 { c.w(v(x * 0.15, mix(-0.20, 0.10, r.f()), 0.115 * (1.0 - x * x * 0.7))) } else { e.w(v(x * 0.15, r.r(-0.08, 0.10), 0.09 * (1.0 - x * x * 0.8))) }; let l = r.r(0.14, 0.52); let l = l.min(p.y - 0.03); if l < 0.05 { continue; } let _ = t; let r0 = r.f();
            rag(&mut out, &mut r, p, down, v(1.0, 0.0, 0.4), l, 0.012 + 0.024 * r0, 0.0018, 14, 0.55, 0.65, RAG, &id, &|_, t| w * t); }
        // рукава
        for i in 0..2 { for k in 0..15 { let a = k as f32 / 15.0 * TAU; let y = -UA * (0.42 + 0.16 * r.f()); let p = self.ua[i].w(v(a.cos() * 0.055, y, a.sin() * 0.055)); let l = r.r(0.05, 0.27); let t = self.ua[i].wd(v(-a.sin(), 0.0, a.cos())); rag(&mut out, &mut r, p, -self.ua[i].y, t, l, 0.016, 0.0018, 9, 0.6, 0.7, RAG, &id, &|_, t| w * t); } }
        // нитки поперёк разрыва на спине
        for i in 0..9 { let y = mix(-0.22, 0.12, i as f32 / 8.0) + r.r(-0.01, 0.01); let x = r.r(0.05, 0.10); let z = -0.125; let a = c.w(v(-x, y, z)); let b = c.w(v(x, y + r.r(-0.05, 0.05), z)); let m = c.w(v(0.0, y, z - 0.035)) ; if r.f() < 0.4 { out.push(Seg::hair(a, m, 0.0016, 0.0013, RAG, 0.5, 0.0)); out.push(Seg::hair(m, b, 0.0013, 0.0016, RAG, 0.5, 0.0)); } else { strand(&mut out, &mut r, a, c.wd(v(-0.4, 0.0, -1.0)), 0.09, 0.0014, 5, 0.6, 0.8, RAG, &id, &|_, _| vs(0.0)); } }
        self.rags = Strands::build(out, 0.03);
    }
    /// голое тело (гладкое, как у манекена) без кистей
    fn torso(&self, p: V3) -> f32 {
        let c = self.p.chest.l(p); let e = self.p.pelvis.l(p); let m = c.mx();
        let mut d = ell(c, v(0., 0.0, 0.0), v(0.160, 0.235, 0.128)); d = smin(d, cap(c, v(-0.165, 0.150, -0.01), v(0.165, 0.150, -0.01), 0.042), 0.07);
        let dors = ss(0.02, -0.07, c.z); let (i, py) = { let i = (c.y / 0.047).round().max(-5.0).min(4.0); (i, i * 0.047) };
        d += 0.010 * bell(m.x, 0.036, 0.030) * dors * ss(0.26, 0.18, c.y.abs());
        if d < 0.08 { let ph = (c.y - 0.55 * c.z + 0.16 * m.x) / 0.036; let k = ss(0.035, 0.075, m.x) * ss(0.24, 0.15, (c.y + 0.03).abs()); d += 0.0085 * k * (0.5 - 0.5 * (ph * TAU).cos()); }
        // лопатки торчат, как обломки крыльев
        let s = m - v(0.112, 0.070, -0.132); let s = s.roty(0.75).rotz(0.30); d = smin(d, ell(s, vs(0.0), v(0.062, 0.120, 0.015)), 0.026); d = smin(d, cone(m, v(0.06, 0.135, -0.135), v(0.19, 0.160, -0.045), 0.012, 0.022), 0.022);
        // позвонки
        let zb = -0.128 * (1.0 - (py / 0.31).powi(2)).max(0.0).sqrt() - 0.004; let h = 0.8 + 0.4 * h3(i as i32, 5, 1); d = smin(d, cone(c, v(0.003 * i.sin(), py, zb), v(0.0, py - 0.012, zb - 0.032 * h), 0.017, 0.0085), 0.020);
        // поясница и таз
        let a = self.p.chest.w(v(0., -0.13, -0.02)); let b = self.p.pelvis.w(v(0., 0.03, -0.02)); d = smin(d, cone3(p, a, b, 0.100, 0.070, 0.095), 0.07); let bk = -(self.p.chest.z + self.p.pelvis.z).norm(); for i in 0..5 { let t = 0.18 + 0.17 * i as f32; let q = a.lerp(b, t) + bk * (0.080 - 0.018 * bell(t, 0.5, 0.5)); d = smin(d, sph(p, q, 0.019), 0.022); }
        d = smin(d, ell(e, v(0., 0.0, 0.0), v(0.135, 0.105, 0.100)), 0.06); d = smin(d, sph(e.mx(), v(0.118, 0.070, -0.030), 0.026), 0.035); d
    }
    fn neck_d(&self, p: V3) -> f32 { let b = (p - self.nc).len() - self.nr; if b > 0.06 { return b; } let mut d = 1e9f32; for i in 0..7 { let t = i as f32 / 7.0; d = smin(d, cone(p, self.neck[i], self.neck[i + 1], mix(0.044, 0.030, t), mix(0.044, 0.030, t + 0.14)), 0.01); } for c in &self.cords { d = smin(d, cone(p, c.0, c.1, c.2, c.3), 0.009); } d }
    fn arm_d(&self, i: usize, p: V3) -> f32 {
        let (s, e, w) = (self.sh[i], self.el[i], self.p.wr[i]); let b = cap(p, s, e, 0.10).min(cap(p, e, w, 0.09)); if b > 0.06 { return b; } let u = &self.ua[i]; let f = &self.fa[i];
        let mut d = cone3(p, s, e, 0.040, 0.029, 0.028); d = smin(d, cone(p, u.w(v(0.0, 0.012, 0.0)), u.w(v(0.0, -0.085, 0.0)), 0.047, 0.036), 0.045); d = smin(d, cone3(p, u.w(v(0.0, -0.07, -0.026)), u.w(v(0.0, -0.43, -0.012)), 0.012, 0.031, 0.010), 0.018); d = smin(d, cone3(p, u.w(v(0.010, -0.09, 0.024)), u.w(v(0.0, -0.40, 0.014)), 0.010, 0.026, 0.008), 0.014);
        let out = (e - s.lerp(w, 0.45)).norm(); d = smin(d, sph(p, e, 0.037), 0.030); d = smin(d, cone(p, e, e + out * 0.040, 0.026, 0.012), 0.018);
        let sd = f.x; let l = FA; let q = f.l(p); let mm = e.lerp(w, 0.52) + out * 0.014; let br = |k: f32, r0: f32| { let a = e + sd * (0.012 * k); let m = mm + sd * (0.021 * k); let b = w + sd * (0.015 * k); smin(cone(p, a, m, r0, 0.0145), cone(p, m, b, 0.0145, 0.0135), 0.01) }; let r1 = br(1.0, 0.022); let r2 = br(-1.0, 0.021); d = smin(d, smin(r1, r2, 0.014), 0.02); d = smin(d, cone3(p, f.w(v(0.012, -0.03, 0.012)), f.w(v(0.004, -l * 0.52, 0.010)), 0.022, 0.034, 0.006), 0.020); d = smin(d, cone3(p, f.w(v(-0.010, -0.03, -0.012)), f.w(v(0.0, -l * 0.60, -0.010)), 0.020, 0.030, 0.006), 0.018);
        for k in [-0.010f32, 0.0, 0.010] { d = smin(d, cone(p, f.w(v(k * 1.6, -l * 0.45, 0.024)), f.w(v(k, -l, 0.016)), 0.005, 0.0045), 0.008); }
        d = smin(d, sph(p, w - sd * 0.020 + f.z * 0.008, 0.014), 0.012); if d < 0.03 { d -= skin_rel(q, 1.2) + 0.0010 * bell(q.y, 0.0, 0.06) * (q.y * 300.0 + 3.0 * noise(q * 40.0)).sin(); } d
    }
    fn leg_d(&self, i: usize, p: V3) -> f32 { let (s, e, w) = (self.hip[i], self.kn[i], self.p.an[i]); let b = cap(p, s, e, 0.12).min(cap(p, e, w, 0.09)); if b > 0.06 { return b; } let mut d = cone3(p, s, e, 0.066, 0.056, 0.038); d = smin(d, sph(p, e, 0.043), 0.03); d = smin(d, cone3(p, e, w, 0.038, 0.036, 0.022), 0.02); d = smin(d, sph(p, w, 0.028), 0.02); d }
    fn cloth(&self, p: V3, t: f32) -> f32 {
        let c = self.p.chest.l(p); let mut d = t - 0.014; if d > 0.05 { return d - 0.018; }
        d -= folds(c.y + 0.35 * c.x.abs(), c) * 1.25;
        // разрыв вдоль хребта, вырез у шеи и дыры
        let tw = 0.045 + 0.055 * noise(v(c.y * 13.0, 3.0, c.x.signum())) + 0.05 * ss(-0.02, 0.16, c.y); let tear = if c.z < 0.0 && c.y > -0.27 { tw - c.x.abs() } else { -0.1 }; d = smax(d, tear * 0.8, 0.006); d = smax(d, c.y - 0.135 - 0.05 * noise(v(c.x * 18.0, 1.0, 0.0)), 0.008);
        let h = fbm(c * 10.0 + vs(3.0), 3); d = smax(d, (h - 0.60 - 0.4 * ss(-0.16, -0.24, c.y)) * 0.11, 0.004); d
    }
    fn sleeve(&self, i: usize, p: V3) -> f32 { let a = self.ua[i].l(p); let b = (p - self.sh[i]).len() - UA * 0.75; if b > 0.08 { return b; } let mut d = cone(a, v(0., 0.02, 0.), v(0., -UA * 0.6, 0.), 0.066, 0.062); if d > 0.07 { return d - 0.045; } let sag = self.ua[i].wd(v(1.0, 0.0, 0.0)).y * a.x + self.ua[i].wd(v(0.0, 0.0, 1.0)).y * a.z; d -= 0.030 * ss(0.0, -0.07, sag) + folds(a.y + 0.25 * sag, a) * 1.3; let an = a.x.atan2(a.z); d = smax(d, -(a.y + UA * 0.46 + 0.07 * (noise(v(an * 3.0, 1.0, i as f32)) - 0.5) + 0.03 * noise(v(an * 11.0, 1.0, 5.0))), 0.004); d = smax(d, a.y + 0.030 + 0.05 * noise(v(an.sin() * 2.5, 9.0, an.cos() * 2.5 + i as f32)) + 0.02 * noise(v(an * 9.0, 2.0, 5.0)), 0.010); d = smax(d, (fbm(a * 12.0 + vs(8.0), 2) - 0.66) * 0.10, 0.004); d }
}
impl Figure for Pz {
    fn map(&self, p: V3) -> D {
        let mut r = D::new();
        // голова
        let q = self.p.head.l(p) / HK; let mut h = phead(q, self.p.open, self.p.fine > 2.5); h.d *= HK * 0.88; r.join(h);
        // торс, роба
        let tb = (p - self.tb.0).len() - self.tb.1; if tb < r.d { if tb > 0.12 { r.add(tb, CLOTH); } else { let mut t = self.torso(p); if t < 0.02 { t -= skin_rel(self.p.chest.l(p), 1.3); } r.adds(t * 0.85, SKIN, 0.02); r.add(self.cloth(p, t) * 0.75, CLOTH);
            } }
        for i in 0..2 { if cap(p, self.hip[i], self.kn[i], 0.12).min(cap(p, self.kn[i], self.p.an[i], 0.09)) > r.d + 0.03 { continue; } let l = self.leg_d(i, p); if l > 0.10 { r.add(l - 0.03, SKIN); } else if l < r.d + 0.05 { r.adds(l * 0.9, SKIN, 0.03); let k = limb(self.hip[i], self.kn[i], v(0., 1., 0.)).l(p); let mut s = l - 0.016 - folds(k.y, k); s = smax(s, -(k.y + 0.30 + 0.08 * noise(v(k.x * 22.0, i as f32, k.z * 22.0))), 0.005); s = s.max(cap(p, self.hip[i], self.kn[i], 0.095)); r.add(s * 0.75, CLOTH); } }
        r.adds(self.neck_d(p) * 0.95, SKIN, 0.025);
        for i in 0..2 { let a = if cap(p, self.sh[i], self.el[i], 0.10).min(cap(p, self.el[i], self.p.wr[i], 0.09)) < r.d + 0.03 { self.arm_d(i, p) } else { 9.0 }; r.adds(a * 0.9, SKIN, 0.025); if a < r.d + 0.15 { r.add(self.sleeve(i, p) * 0.75, CLOTH); } for h in [&self.hands[i], &self.feet[i]] { let b = h.bound(p); if b > r.d + 0.02 { continue; } if b > 0.05 { r.add(b, SKIN); continue; } let e = h.d(p); r.adds(e * 0.92 - if e < 0.02 { skin_rel(p - h.wrist, 0.5) } else { 0.0 }, SKIN, 0.018); r.add(h.nail(p), NAIL); } }
        let (d, _) = self.hair.q(p); r.add(d, HAIRS); let (d, _) = self.rags.q(p); r.add(d - 0.0006, RAG);
        if self.p.glass < 9.0 { r.d = smax(r.d, p.z - self.p.glass, 0.006); } r
    }
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf {
        let q = self.p.head.l(p) / HK; let flat = if self.p.glass < 9.0 { ss(self.p.glass - 0.0045, self.p.glass - 0.0010, p.z) * 0.7 } else { 0.0 };
        let cl = |c: V3, wet: f32| { let g = fbm(p * 8.0, 3); let st = fbm(p * 3.3 + vs(3.0), 3); let we = 0.82 + 0.36 * noise(v(p.x * 330.0, p.y * 330.0, p.z * 330.0)); let c = c.lerp(rgb(0x2c1d14), ss(0.44, 0.62, st) * 0.85) * (0.55 + 0.75 * g) * we; Surf::new(c * mix(1.0, 0.45, wet)).spec(0.05 + 0.22 * wet, 14.0) }; let low = ss(0.55, 0.10, p.y);
        let onh = m == SKIN && self.hands.iter().any(|h| h.bound(p) < 0.0 && h.d(p) < 0.004);
        if m == SKIN && !onh && self.p.open > 0.3 { let a = v(q.x + 0.035 * (q.y * 2.2).sin(), q.y, q.z); let qj = jaw(a, self.p.open); let ins = (a.x / 0.30).powi(2) + ((a.z.max(0.13) - 0.13) / 0.40).powi(2) < 1.0; if ins && a.y < -0.36 && qj.y > -0.82 && a.z > -1.2 { let k = (0.5 + 0.7 * fbm(a * 9.0, 2)) * (0.35 + 0.65 * ss(0.0, 0.34, a.x.abs())); return Surf::new(rgb(0x3a1512) * k).spec(0.8, 40.0); } }
        match m {
            HAIRS => { let (_, i) = self.hair.q(p); let s = &self.hair.s[i as usize]; Surf::new(rgb(0x241c17) * (0.5 + 1.0 * s.id)).spec(0.55, 26.0) }
            RAG => { let (_, i) = self.rags.q(p); let s = &self.rags.s[i as usize]; cl(rgb(0x545041) * (0.65 + 0.5 * s.id), sat(low + 0.3 * s.t)) }
            CLOTH => cl(rgb(0x57513f), low * 0.8), NAIL => Surf::new(rgb(0x6e6146) * (0.4 + 0.8 * fbm(p * 90.0, 2))).spec(0.5, 30.0),
            SKIN if onh || (q - v(0., -0.2 * self.p.open, 0.)).len() > 1.32 + 0.3 * self.p.open => { let mut lp = self.p.chest.l(p); let mut ex = 0.0; let mut j = 0.0; for i in 0..2 { let a = (p - self.el[i]).len(); if cap(p, self.sh[i], self.el[i], 0.07) < 0.0 { lp = self.ua[i].l(p); } if cap(p, self.el[i], self.p.wr[i], 0.06) < 0.0 { lp = self.fa[i].l(p) + vs(3.0); } ex = f32::max(ex, 1.0 - a / 0.09); if self.hands[i].bound(p) < 0.0 { lp = self.fa[i].l(p) + vs(3.0); j = self.hands[i].joint(p) * 0.8 + self.hands[i].tip(p); } if self.feet[i].bound(p) < 0.0 { j = 0.7; } }
                let mut c = skin(lp, rgb(0xb0a493), 0.80); c = c.lerp(c * v(0.72, 0.42, 0.38), sat(ex.max(j)) * 0.75); c = c.lerp(rgb(0x1a1410), ss(0.16, 0.0, p.y) * 0.45 + sat(j - 0.75) * 0.8); c = c.lerp(rgb(0xd8c8b0), flat * 0.75); let _ = n; Surf::new(c).spec(0.30, 18.0).sss(0.4) }
            _ => { let mut s = head_surf(q, m, self.p.open, self.p.eyes); if m == SKIN { s.alb = s.alb.lerp(rgb(0xd8c8b0), flat * 0.75); } s }
        }
    }
}
// ---------------- позы ----------------
fn hp(dir: V3, nrm: V3) -> HandP { HandP { dir, nrm, sz: 1.72, flen: 1.32, palm: 1.0, spread: 0.36, c: [[-0.30, 0.62, 0.42], [-0.34, 0.62, 0.40], [-0.32, 0.64, 0.42], [-0.24, 0.66, 0.45]], th: [1.0, 0.25, 0.2], thin: 0.92, nail: 1.25, ..Default::default() } }
fn base() -> Pose1 { let b = Bone::default(); Pose1 { chest: b, pelvis: b, head: b, open: 0.0, wr: [vs(0.); 2], hd: [hp(v(0., 0., 1.), v(0., 1., 0.)); 2], pole: [vs(0.); 2], an: [vs(0.); 2], kp: [vs(0.); 2], glass: 99.0, cam: v(0., 1.35, 5.0), wind: vs(0.0), hairl: 1.0, seed: 5, fine: 1.0, eyes: v(0., 0.1, 1.), part: 0.0 } }
fn frac(a: f32) -> f32 { a.rem_euclid(1.0) }
fn crawl(f: f32) -> Pose1 {
    let mut p = base(); let c = (f * TAU).cos(); let s = (f * TAU).sin(); let s2 = (f * TAU * 2.0 - 0.7).sin(); let b = Bone::default();
    // f=0 — шлепок руки 0 (слева для зрителя); тело переваливается на опорную руку
    let sw = -0.055 * (f * TAU - 0.6).sin(); p.chest = Bone { o: v(sw, 0.885 + 0.022 * s2, -0.06), ..b }.child(vs(0.), 2.02 + 0.05 * s2, 0.10 * c, 0.11 * (f * TAU - 0.5).sin()); p.pelvis = Bone { o: v(-sw * 0.6, 0.635 - 0.012 * s2, -0.47), ..b }.child(vs(0.), 1.25, -0.10 * c, -0.05 * s);
    let hs = (f * TAU - 1.3).sin(); p.head = Bone { o: v(0.03 + sw * 1.2 + 0.030 * hs, 0.505 + 0.022 * (f * TAU * 2.0 - 1.6).sin(), 0.335), ..b }.child(vs(0.), -0.16 + 0.05 * s2, 0.10 * hs, 2.52 + 0.16 * hs);
    for i in 0..2 { let q = frac(f + 0.5 * i as f32); let sg = SG[i]; let (zf, zb) = (0.42, -0.10); let st = 0.62; let (z, y, k) = if q < st { (mix(zf, zb, q / st), 0.0, 0.0) } else { let t = (q - st) / (1.0 - st); let e = t * t * (3.0 - 2.0 * t); (mix(zb, zf + 0.05, e) - 0.05 * ss(0.8, 1.0, t), 0.30 * (t * 3.14159).sin().powf(0.8) * (1.0 - 0.35 * t), (t * 3.14159).sin()) };
        p.wr[i] = v(sg * (0.49 + 0.10 * k), 0.070 + y, z); let slap = if q < 0.10 { 1.0 - q / 0.10 } else { 0.0 }; let up = if q >= st { let t = (q - st) / (1.0 - st); mix(-0.9, 0.55, ss(0.1, 0.8, t)) * (t * 3.14159).sin() } else { 0.0 }; p.hd[i] = hp(v(sg * 0.40, up - 0.12, 0.85), v(0., 1., 0.) + v(0., 0.0, -up)); if q >= st { let t = (q - st) / (1.0 - st); let cu = bell(t, 0.30, 0.45); for a in &mut p.hd[i].c { a[0] += 0.75 * cu; a[1] += 0.3 * cu; } p.hd[i].spread += 0.10 * bell(t, 0.8, 0.3); } p.hd[i].spread += 0.08 * slap; for a in &mut p.hd[i].c { a[0] += 0.18 * slap; a[1] -= 0.32 * slap; }
        p.pole[i] = v(sg * 0.95, 1.75 + 0.25 * k, -0.45);
        let q = frac(q + 0.42); let (z, y) = if q < st { (mix(-0.30, -0.66, q / st), 0.0) } else { let t = (q - st) / (1.0 - st); (mix(-0.66, -0.30, t * t * (3.0 - 2.0 * t)), 0.10 * (t * 3.14159).sin()) }; p.an[i] = v(sg * 0.33, 0.085 + y, z); p.kp[i] = v(sg * 1.0, 0.55, 0.45); }
    p.wind = v(0.35 * (f * TAU - 2.0).cos(), 0.0, -0.25 + 0.2 * s2); p
}
/// прыжок: руки выбрасываются к игроку и бьют в пол, спина складывается
fn leap(f: f32) -> Pose1 {
    let mut p = base(); let b = Bone::default(); let k = |a: f32, c: f32, w: f32| { let mut d = (a - c).rem_euclid(1.0); if d > 0.5 { d -= 1.0; } let t = sat(1.0 - d.abs() / w); t * t * (3.0 - 2.0 * t) };
    let fly = k(f, 0.80, 0.36); let slam = k(f, 0.06, 0.20); let gath = k(f, 0.45, 0.28); let sw = 0.02 * (f * TAU).sin();
    p.chest = Bone { o: v(sw, 0.86 + 0.20 * fly - 0.09 * slam + 0.05 * gath, -0.06 + 0.10 * fly - 0.05 * gath), ..b }.child(vs(0.), 2.02 - 0.55 * fly + 0.22 * gath, 0.05 * (f * TAU).sin(), 0.10 * (f * TAU + 1.0).sin()); p.pelvis = Bone { o: v(-sw, 0.62 + 0.14 * fly + 0.10 * gath, -0.50 - 0.08 * fly + 0.12 * gath), ..b }.child(vs(0.), 1.30 - 0.25 * fly + 0.3 * gath, 0., 0.);
    let nb = p.chest.w(v(0.0, 0.24, 0.0)); let dir = v(0.10 * (f * TAU * 2.0).sin() + 0.05, -0.85 + 0.62 * fly, 0.52 + 0.45 * fly).norm(); p.head = Bone { o: nb + dir * 0.335, ..b }.child(vs(0.), -0.30 - 0.15 * fly, 0.14 * (f * TAU * 2.0).cos(), 2.45 + 0.30 * (f * TAU * 2.0 + 0.6).sin()); p.open = 0.45 + 0.65 * fly;
    for i in 0..2 { let q = frac(f - 0.05 * i as f32); let sg = SG[i]; let st = 0.38; let (pos, air) = if q < st { (v(sg * 0.52, 0.075, mix(0.42, -0.12, q / st)), 0.0) } else { let t = (q - st) / (1.0 - st); let e = ss(0.0, 0.78, t); let dn = ss(0.74, 1.0, t); (v(sg * mix(mix(0.52, 0.60, e), 0.52, dn), 0.075 + mix(0.0, 0.98, e) * (1.0 - dn) + 0.10 * (t * 3.14159).sin(), mix(mix(-0.12, 0.66, e), 0.42, dn)), (1.0 - dn) * ss(0.0, 0.35, t)) };
        p.wr[i] = pos; let dn = v(sg * 0.35, -0.12, 0.90); let upd = v(sg * 0.30, 0.78, 0.55); p.hd[i] = hp(dn.lerp(upd, air), v(0., 1., 0.).lerp(v(0., 0.55, -0.85), air)); p.hd[i].spread = 0.38 + 0.10 * air; for a in &mut p.hd[i].c { a[0] += 0.34 * air; a[1] -= 0.10 * air; a[2] += 0.10 * air; }
        p.pole[i] = v(sg * 1.0, 1.6 - 1.2 * air, -0.45); let q = frac(f + 0.58 + 0.04 * i as f32); let st = 0.45; let (z, y) = if q < st { (mix(-0.22, -0.72, q / st), 0.0) } else { let t = (q - st) / (1.0 - st); (mix(-0.72, -0.22, ss(0.15, 1.0, t)), 0.26 * (t * 3.14159).sin()) }; p.an[i] = v(sg * 0.34, 0.085 + y, z); p.kp[i] = v(sg * 1.0, 0.55, 0.45); }
    p.wind = v(0.25 * (f * TAU).sin(), 0.9 * slam, -0.9 * fly); p.eyes = v(0., -0.05, 1.); p
}
/// прижался к стеклу (плоскость z=0): лицо на x=0, одна ладонь под ним, вторая на x=0.78 (попадает в соседнее окно, если фигуру ставить на x=-0.39)
fn glass(f: f32) -> Pose1 {
    let mut p = base(); let b = Bone::default(); let i = (f * 4.0).round() as i32; let j = |k: i32| h3(i, k, 77) * 2.0 - 1.0; p.glass = 0.0; let hx = 0.006 * j(1);
    p.head = Bone { o: v(hx, 1.605 + 0.008 * j(2), -0.090), ..b }.child(vs(0.), -0.05, 0.16 + 0.06 * j(3), 0.40 + 0.10 * j(4)); p.open = [0.10, 0.22, 0.45, 0.16][i as usize % 4]; p.chest = Bone { o: v(0.10, 1.19, -0.30), ..b }.child(vs(0.), 0.30, 0.1, 0.10); p.pelvis = Bone { o: v(0.12, 0.72, -0.42), ..b };
    p.wr = [v(-0.165, 1.035 + 0.010 * j(5), -0.050), v(0.755, 1.27 + 0.012 * j(6), -0.050)]; for k in 0..2 { let sg = SG[k]; let mut h = hp(v([-0.16, 0.10][k] + 0.03 * j(7 + k as i32), 1.0, 0.03), v(0., 0.0, -1.0)); h.sz = 1.62; h.c = [[0.04, 0.10, -0.06], [0.03, 0.12, -0.08], [0.05, 0.10, -0.05], [0.04, 0.14, -0.05]]; for (n, c) in h.c.iter_mut().enumerate() { let t = 0.5 + 0.5 * j(20 + n as i32 + 4 * k as i32); c[0] += 0.05 * t; c[1] += 0.22 * t * t; } h.spread = 0.26 + 0.03 * j(9); p.hd[k] = h; p.pole[k] = v(sg * 0.35, -1.1, -1.0); p.an[k] = v(sg * 0.24 + 0.1, 0.09, -0.35); p.kp[k] = v(sg * 0.5, 0.2, 1.0); }
    p.hairl = 0.9; p.fine = 1.3; p.part = 0.9; p.eyes = v(0.0, -0.10, 1.0); p
}
/// скример: голова с хрустом доворачивается, пасть раскрывается на зрителя. Центр головы в (0,0,0)
fn scare(f: f32) -> Pose1 {
    let i = ((f * 4.0).round() as usize).min(3); let mut p = base(); let b = Bone::default(); let t = i as f32 / 3.0; p.open = [0.03, 0.36, 0.80, 1.18][i];
    let o = v(0.0, 1.6, 0.0); p.head = Bone { o: o + v([0.0, -0.02, 0.0, 0.0][i], [-0.015, 0.01, 0.040, 0.078][i], [0.00, 0.03, 0.045, 0.055][i]), ..b }.child(vs(0.), -0.06 - 0.20 * t, [0.22, 0.12, -0.06, 0.03][i], [2.35, 1.30, 0.42, 0.13][i]);
    p.chest = Bone { o: o + v(0.02, -0.40, -0.40), ..b }.child(vs(0.), 0.75, 0.1, 0.0); p.pelvis = Bone { o: o + v(0.0, -0.75, -0.7), ..b };
    for k in 0..2 { let sg = SG[k]; let e = ss(0.0, 1.0, t); p.wr[k] = o + v(sg * mix(0.21, 0.158, e), mix(-0.42, -0.262, e) + 0.02 * k as f32, mix(0.02, 0.075, e)); let mut h = hp(v(-sg * 0.10, 0.84, 0.36), v(sg * 0.25, 0.40, -0.85)); h.sz = 1.0; h.spread = 0.27; h.c = [[0.02, 0.34, 0.40], [-0.06, 0.36, 0.38], [0.0, 0.40, 0.40], [0.10, 0.46, 0.42]]; p.hd[k] = h; p.pole[k] = v(sg * 1.0, -0.6, -0.4); p.an[k] = o + v(sg * 0.2, -1.4, -0.7); p.kp[k] = v(sg * 1.0, 0.2, 0.6); }
    p.cam = o + v(0.0, 0.0, 0.5);
    p.hairl = 0.85; p.fine = 3.0; p.seed = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(9); p.part = 0.95; p.eyes = v(0.0, 0.10 + 0.10 * t, 1.0); p.wind = v(0.0, 0.0, -0.5 * t); p
}
fn portrait() -> Pose1 { let mut p = scare(0.0); let b = Bone::default(); p.open = 0.05; p.head = Bone { o: v(0.0, 1.60, 0.0), ..b }.child(vs(0.), 0.02, -0.12, 0.42); p.chest = Bone { o: v(0.0, 1.235, -0.16), ..b }.child(vs(0.), 0.55, 0.0, -0.05); p.pelvis = Bone { o: v(0.0, 0.8, -0.3), ..b }; for k in 0..2 { p.wr[k] = v(SG[k] * 0.7, 0.8, 0.1); p.an[k] = v(SG[k] * 0.2, 0.1, -0.3); p.pole[k] = v(SG[k], 0.3, -0.4); } p.fine = 1.5; p.hairl = 1.0; p.part = 0.97; p.eyes = v(0., 0., 1.); p }
const SK: f32 = 2.6;
fn main() {
    let cam = |w: f32, h: f32, bot: f32| { let mut c = Cam::walk(w, h, false); c.cy = 1.0 - (1.35 + bot) / h; c };
    let sq = if std::env::var("QK").is_ok() { 240 } else { 480 };
    let mut clips = vec![Clip { name: "walk", n: 12, cam: cam(1.90, 1.62, 0.32), make: Box::new(|f| Box::new(Pz::new(crawl(f)))) }, Clip { name: "rage", n: 8, cam: cam(2.05, 1.90, 0.28), make: Box::new(|f| Box::new(Pz::new(leap(f)))) },
        Clip { name: "glass", n: 4, cam: cam(2.10, 2.05, 0.12), make: Box::new(|f| Box::new(Pz::new(glass(f)))) }, Clip { name: "scare", n: 4, cam: Cam::close(v(0., 1.6, 0.10) * SK, 0.315 * SK, 0.46 * SK, sq, sq), make: Box::new(|f| Box::new(Big { f: Pz::new(scare(f)), k: SK })) },
        Clip { name: "face", n: 1, cam: Cam::close(v(0., 1.575, 0.), 0.44, 3.0, 96, 112), make: Box::new(|_| Box::new(Pz::new(portrait()))) }];
    // отладка: K=раскрытие рта, голова прямо
    if std::env::var("DBG").is_ok() { let k: f32 = std::env::var("K").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0); clips = vec![Clip { name: "dbg", n: 1, cam: Cam::close(v(0., 1.6, 0.), 0.36, 3.0, 480, 480), make: Box::new(move |_| { let mut p = crawl(0.0); p.head = Bone { o: v(0., 1.62, 0.), ..Default::default() }; p.chest = Bone { o: v(0., 1.22, -0.05), ..Default::default() }; p.pelvis = Bone { o: v(0., 0.8, -0.05), ..Default::default() }; p.open = k; p.fine = 2.0; p.eyes = v(0., 0., 1.); for i in 0..2 { p.wr[i] = v(SG[i] * 0.6, 0.6, 0.2); p.an[i] = v(SG[i] * 0.2, 0.1, 0.0); p.kp[i] = v(0., 0., 1.); } Box::new(Pz::new(p)) }) }]; }
    std::fs::create_dir_all("out/polzun").ok(); run2("polzun", clips);
}
