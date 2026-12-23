//! Кабина старого грузопассажирского лифта: геометрия, материалы, лампы. Общая для c_cabin, c_door_l, c_door_r.
//! Передняя стена z=-1.6 (156.25 пикс/м), створки z=-1.65 (151.5 пикс/м).
use crate::rt::*;
use art::{math::*, world::{Light, EYE_H}};
pub const W: f32 = 1.5; pub const H: f32 = 2.35; pub const ZF: f32 = -1.6; pub const ZB: f32 = 1.2; pub const ZD: f32 = -1.65;
// материалы кабины
const FLOOR: u32 = 1; const CEIL: u32 = 2; const WOOD: u32 = 3; const WALL: u32 = 4; const TRIM: u32 = 5; const BACK: u32 = 6; const PLATE: u32 = 7; const BEZ: u32 = 8; const GLASS: u32 = 9; const CAP: u32 = 10; const RING: u32 = 16; const CLOSE: u32 = 17; const BOLT: u32 = 18;
const FRAME: u32 = 19; const CELL: u32 = 20; const BASE: u32 = 21; const TITLE: u32 = 22; const DIFF: u32 = 23; const GRILL: u32 = 24; const HOUS: u32 = 25; const REDG: u32 = 26; const CAGE: u32 = 27; const RAIL: u32 = 28; const SIGN: u32 = 29; const SILL: u32 = 30; const KICK: u32 = 31; const LOCK: u32 = 32; const STRIP: u32 = 33; const VENT: u32 = 34; const RIM: u32 = 35;
const OUT: u32 = 60;
// материалы створок: левая 40.., правая 50..
const SHEET: u32 = 40; const WFR: u32 = 41; const RUB: u32 = 42; const DKICK: u32 = 43; const DBOLT: u32 = 44; const EDGE: u32 = 45; const PATCH: u32 = 46; const WELD: u32 = 47;
/// пересчёт точки так, чтобы на глубине z она попала в тот же пиксель, что (x,y) на передней стене
#[inline(always)] fn kz(z: f32) -> f32 { -z / 1.6 }
/// брусок от z0 до z1 (лицевая грань z1), координаты лицевой грани заданы «как на стене z=-1.6»
#[inline(always)] fn bk(p: V3, cx: f32, cy: f32, hx: f32, hy: f32, z0: f32, z1: f32, r: f32) -> f32 { let k = kz(z1); bx(p, v(cx * k, EYE_H + (cy - EYE_H) * k, (z0 + z1) * 0.5), v(hx * k, hy * k, (z1 - z0) * 0.5), r) }
#[inline(always)] fn cz(p: V3, x: f32, y: f32, z0: f32, z1: f32, r: f32, e: f32) -> f32 { let dx = ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt() - r; let dz = (p.z - (z0 + z1) * 0.5).abs() - (z1 - z0) * 0.5; let (a, b) = (dx + e, dz + e); a.max(b).min(0.0) + (a.max(0.0).powi(2) + b.max(0.0).powi(2)).sqrt() - e }
#[inline(always)] fn r2(x: f32, y: f32, hx: f32, hy: f32) -> f32 { let (a, b) = (x.abs() - hx, y.abs() - hy); a.max(b).min(0.0) + (a.max(0.0).powi(2) + b.max(0.0).powi(2)).sqrt() }
/// плоская голова болта с прорезью читается как точка: полусфера
#[inline(always)] fn bolt(p: V3, x: f32, y: f32, z: f32, r: f32) -> f32 { ell(p, v(x, y, z), v(r, r, r * 0.55)) }
pub const BTN: [(f32, f32); 6] = [(1.04, 1.48), (1.26, 1.48), (1.04, 1.35), (1.26, 1.35), (1.04, 1.22), (1.26, 1.22)];
/// болты передней стены (x со знаком, y) — от них ржавчина и потёки
const WB: [(f32, f32); 22] = [(0.905, 1.855), (1.395, 1.855), (0.905, 0.805), (1.395, 0.805), (0.92, 0.265), (1.19, 0.265), (1.44, 0.265), (0.98, 0.62), (1.32, 0.62), (0.98, 0.42), (1.32, 0.42),
    (-0.92, 0.265), (-1.19, 0.265), (-1.44, 0.265), (-1.33, 2.115), (-0.97, 2.115), (-1.33, 1.985), (-0.97, 1.985), (-1.375, 0.815), (-0.925, 0.815), (-1.375, 0.455), (-0.925, 0.455)];
#[derive(Clone, Copy, PartialEq)] pub enum Part { Cabin, Left, Right }
pub struct Cabin { pub part: Part, pub l: Vec<Light> }
/// ячейки доски в пикселях кадра: x0 столбцов, y0 строк, размер
pub const CX: [f32; 3] = [-219.0, -192.0, -165.0]; pub const CY: [f32; 4] = [-55.0, -27.0, 1.0, 29.0]; pub const CS: (f32, f32) = (24.0, 26.0);
const PX: f32 = 1.0 / 156.25;

impl Cabin {
    pub fn new(part: Part) -> Cabin {
        let dn = v(0., -1., 0.); let fw = v(0., 0., 1.); let mut l = vec![]; let warm = v(1.0, 0.82, 0.55);
        // слой 0: плафон (виден в портрете) и второй, за спиной игрока
        l.push(Light { c: v(0., H - 0.078, -1.0), u: v(0.42, 0., 0.), w: v(0., 0., 0.15), n: dn, col: warm * 9.0, layer: 0 });
        l.push(Light { c: v(0., H - 0.03, 0.50), u: v(1.42, 0., 0.), w: v(0., 0.033, -0.044), n: v(0., -0.8, -0.6), col: v(1.0, 0.80, 0.52) * 28.0, layer: 0 });
        l.push(Light { c: v(0., 0.98, 1.10), u: v(1.35, 0., 0.), w: v(0., 0.030, 0.), n: -fw, col: warm * 4.0, layer: 0 });
        // слой 1: коридор через проём
        l.push(Light { c: v(0., 1.15, -1.98), u: v(0.80, 0., 0.), w: v(0., 0.98, 0.), n: fw, col: vs(1.1), layer: 1 }); // и мягкий отражённый свет от задней стены
        l.push(Light { c: v(0., 1.30, 1.08), u: v(1.0, 0., 0.), w: v(0., 0.45, 0.), n: -fw, col: vs(0.16), layer: 1 });
        // слой 2: аварийная лампа над панелью
        let rc = v(1.15 * 0.975, EYE_H + 0.72 * 0.975, -1.543); let red = v(1.0, 0.045, 0.02) * 115.0;
        l.push(Light { c: rc + v(0., 0., 0.050), u: v(0.034, 0., 0.), w: v(0., 0.034, 0.), n: fw, col: red, layer: 2 });
        for i in 0..8 { let (b, a) = (i as f32 * 0.785398).sin_cos(); let n = v(a, b, 0.0); l.push(Light { c: rc + n * 0.064 + v(0., 0., 0.008), u: v(-b, a, 0.) * 0.024, w: v(0., 0., 0.018), n, col: red * 0.8, layer: 2 }); }
        l.push(Light { c: v(0., H - 0.03, 0.42), u: v(1.0, 0., 0.), w: v(0., 0.033, -0.044), n: v(0., -0.8, -0.6), col: v(1.0, 0.04, 0.02) * 9.0, layer: 2 });
        // слой 3: табло и большая кнопка (вперёд) + мягкий ореол на самой панели
        let or = v(1.0, 0.34, 0.05); let k = kz(-1.57);
        l.push(Light { c: v(1.15 * k, EYE_H + 0.35 * k, -1.570), u: v(0.19, 0., 0.), w: v(0., 0.075, 0.), n: fw, col: or * 3.4, layer: 3 });
        l.push(Light { c: v(1.15 * k, EYE_H - 0.35 * k, -1.558), u: v(0.19, 0., 0.), w: v(0., 0.065, 0.), n: fw, col: v(1.0, 0.16, 0.05) * 1.6, layer: 3 });
        l.push(Light { c: v(1.15, 1.70, -1.46), u: v(0.15, 0., 0.), w: v(0., 0.05, 0.), n: -fw, col: or * 2.6, layer: 3 });
        l.push(Light { c: v(1.15, 1.00, -1.46), u: v(0.15, 0., 0.), w: v(0., 0.05, 0.), n: -fw, col: v(1.0, 0.2, 0.06) * 0.30, layer: 3 });
        Cabin { part, l }
    }
    /// правая половина передней стены
    fn right(&self, p: V3, fine: bool, r: &mut D) {
        // пластина панели с утопленным табло
        if p.y > 0.70 && p.y < 1.96 {
            let mut pl = bk(p, 1.15, 1.33, 0.27, 0.55, -1.61, -1.586, 0.006); let k = kz(-1.586); pl = smax(pl, -r2(p.x - 1.15 * k, p.y - EYE_H - 0.35 * k, 0.204, 0.094), 0.003); r.add(pl, PLATE);
            // рамка табло: скос внутрь
            let k = kz(-1.572); let (qx, qy) = (p.x - 1.15 * k, p.y - EYE_H - 0.35 * k); let o = r2(qx, qy, 0.222 * k, 0.112 * k); let i = r2(qx, qy, 0.202 * k, 0.092 * k); let top = p.z + 1.572; let bev = top + (0.009 - i.max(0.0)).max(0.0) * 0.7 + (o + 0.006).max(0.0) * 0.8; let b = smax(smax(o, -i, 0.002), bev, 0.004).max(-1.605 - p.z); r.add(b * 0.85, BEZ);
            r.add(bk(p, 1.15, 1.70, 0.212, 0.102, -1.61, -1.583, 0.001), GLASS);
            // большая кнопка: гнездо, рамка, выпуклая крышка с фаской
            let k = kz(-1.574); let (qx, qy) = (p.x - 1.15 * k, p.y - EYE_H + 0.35 * k); let o = r2(qx, qy, 0.215 * k, 0.090 * k) - 0.022; let i = r2(qx, qy, 0.200 * k, 0.075 * k) - 0.016; r.add(smax(smax(o, -i, 0.003), p.z + 1.574, 0.005).max(-1.605 - p.z), BEZ);
            let k = kz(-1.550); let (qx, qy) = (p.x - 1.15 * k, p.y - EYE_H + 0.35 * k); let e = r2(qx, qy, 0.186 * k, 0.061 * k) - 0.024 * k; let dome = 0.004 * (qx / 0.21).powi(2) + 0.010 * (qy / 0.085).powi(2); let ch = e + (p.z + 1.550 + dome) + 0.012; r.add(smax(smax(e, p.z + 1.550 + dome, 0.003), ch * 0.7071, 0.004).max(-1.605 - p.z) * 0.9, CLOSE);
            // круглые кнопки
            for (n, (x, y)) in BTN.iter().enumerate() { let q = (p.x - x).abs().max((p.y - y).abs()); if q > 0.12 { r.add(q - 0.07, PLATE); continue; } let zc = [-1.566, -1.566, -1.568, -1.566, -1.576, -1.566][n]; let k = kz(-1.574); let (cx, cy) = (x * k, EYE_H + (y - EYE_H) * k); let rr = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt();
                let ring = smax(smax(rr - 0.0585, 0.0475 - rr, 0.002), (p.z + 1.574) + (rr - 0.053).abs() * 0.5, 0.004).max(-1.605 - p.z); r.add(ring * 0.9, RING);
                let k = kz(zc); let (cx, cy) = (x * k, EYE_H + (y - EYE_H) * k); let r2 = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt(); let cap = smax(r2 - 0.0445, p.z - zc + 3.6 * r2 * r2, 0.007).max(-1.605 - p.z); r.add(cap * 0.92, CAP + n as u32); }
            if fine { // прорези динамика и замок
                let k = kz(-1.586); let (qx, qy) = (p.x - 1.15 * k, (p.y - EYE_H - 0.115 * k) / k); let s = ((qy + 0.055) / 0.0225).round().max(0.0).min(4.0) * 0.0225 - 0.055; let sl = bx(v(qx, qy - s, p.z), v(0., 0., -1.586), v(0.036, 0.0052, 0.010), 0.004); r.cut(sl, 0.002); if sl < 0.003 && r.m == PLATE { r.m = CELL; }
                let (lx, ly) = (1.15 * k, EYE_H - 0.085 * k); let q = ((p.x - lx).powi(2) + (p.y - ly).powi(2)).sqrt(); r.add(cz(p, lx, ly, -1.60, -1.572, 0.030, 0.007), LOCK); let key = bx(p, v(lx, ly - 0.004, -1.572), v(0.0045, 0.014, 0.010), 0.001).min((q - 0.0085).max(-1.584 - p.z)); if key < 0.0015 && r.m == LOCK { r.m = CELL; } r.cut(key, 0.001);
                for (sx, sy) in [(-0.245f32, 0.525f32), (0.245, 0.525), (-0.245, -0.525), (0.245, -0.525)] { let k = kz(-1.586); r.add(bolt(p, (1.15 + sx) * k, EYE_H + (1.33 + sy - EYE_H) * k, -1.586, 0.0125), BOLT); }
            } }
        // аварийная лампа
        if p.y > 1.86 { let c = v(1.15 * 0.985, EYE_H + 0.72 * 0.985, -1.575); r.add(cz(p, c.x, c.y, -1.61, -1.572, 0.092, 0.008), HOUS); let q = v(p.x - 1.15 * 0.975, p.y - EYE_H - 0.72 * 0.975, p.z + 1.572); r.add(smax(ell(q, vs(0.0), v(0.060, 0.060, 0.052)), -q.z, 0.003), REDG);
            if fine { let sh = (ell(q, vs(0.0), v(0.078, 0.078, 0.066)).abs()) - 0.0045; let bars = smax(sh, ((q.x + 0.025).abs() - 0.024).abs() - 0.0036, 0.002); let ring = ((((q.x * q.x + q.y * q.y).sqrt() - 0.078).powi(2) + (q.z - 0.010).powi(2)).sqrt()) - 0.0065; r.add(smax(bars, -q.z, 0.002).min(ring) * 0.9, CAGE);
                for i in 0..3 { let a = 0.5 + i as f32 * 2.094; r.add(bolt(p, c.x + 0.078 * a.cos(), c.y + 0.078 * a.sin(), -1.572, 0.010), BOLT); } } }
        // табличка внизу
        if p.y < 0.74 && p.y > 0.3 { r.add(bk(p, 1.15, 0.52, 0.19, 0.125, -1.61, -1.593, 0.003), SIGN); if fine { for (x, y) in [(0.98, 0.62), (1.32, 0.62), (0.98, 0.42), (1.32, 0.42)] { r.add(bolt(p, x, y, -1.593, 0.0095), BOLT); } } }
    }
    fn left(&self, p: V3, fine: bool, r: &mut D) {
        // доска жильцов
        if p.y > 0.88 && p.y < 1.92 {
            let base = bk(p, -1.15, 1.40, 0.30, 0.45, -1.61, -1.586, 0.004); let zt = -1.566; let k = kz(zt); let (qx, qy) = (p.x + 1.15 * k, p.y - EYE_H - 0.05 * k); let o = r2(qx, qy, 0.30 * k, 0.45 * k); let i = r2(qx, qy, 0.270 * k, 0.420 * k); let mid = (o.max(-i) + 0.015).abs(); let _ = mid; let prof = (p.z - zt) + (o + 0.014).max(0.0) * 0.8 + (0.010 - i).max(0.0) * 0.5; r.add(smax(smax(o, -i, 0.003), prof, 0.005).max(-1.605 - p.z) * 0.8, FRAME);
            let mut b = D { d: base, m: BASE }; // ячейки: утоплены, с тонким ободком
            let zc = -1.584; let k = kz(zc) * PX; let (ux, uy) = (p.x / k, (EYE_H - p.y) / k); // пиксели кадра
            let c = ((ux - CX[0] - 12.0) / 27.0).round().max(0.0).min(2.0); let w = ((uy - CY[0] - 13.0) / 28.0).round().max(0.0).min(3.0); let (qx, qy) = ((ux - CX[0] - 12.0 - c * 27.0) * PX, (uy - CY[0] - 13.0 - w * 28.0) * PX); let e = r2(qx, qy, CS.0 * 0.5 * PX, CS.1 * 0.5 * PX);
            if fine { b.add(smax((e - 0.0032).abs() - 0.0036, p.z + 1.581, 0.0015).max(-1.60 - p.z), RIM); } b.d = smax(b.d, -(e.max(-1.5955 - p.z)), 0.001); if e < 0.0004 && p.z < -1.5925 { b.m = CELL; } r.join(b);
            // пластинка заголовка
            let (tx, ty) = ((ux + 180.0) * PX, (uy + 64.5) * PX); let t = r2(tx, ty, 39.0 * PX, 6.0 * PX); r.add(smax(t, p.z + 1.581, 0.002).max(-1.60 - p.z), TITLE); if fine { for s in [-36.0f32, 36.0] { r.add(bolt(p, (s - 180.0) * k, EYE_H + 64.5 * k, -1.581, 0.0075), BOLT); } }
        }
        if p.y > 1.90 { r.add(bk(p, -1.15, 2.05, 0.21, 0.085, -1.61, -1.592, 0.003), SIGN); if fine { for (x, y) in [(-1.33, 2.115), (-0.97, 2.115), (-1.33, 1.985), (-0.97, 1.985)] { r.add(bolt(p, x, y, -1.592, 0.0095), BOLT); } } }
        // вентиляционная решётка с жалюзи
        if p.y < 0.92 && p.y > 0.3 { let mut b = bk(p, -1.15, 0.635, 0.25, 0.205, -1.61, -1.588, 0.005); let (qx, qy) = (p.x + 1.15, p.y - 0.635); let i = r2(qx, qy, 0.185, 0.142); b = smax(b, -i.max(-1.66 - p.z), 0.004); r.add(b, VENT); if fine { if i > -0.02 { for (x, y) in [(-1.375, 0.815), (-0.925, 0.815), (-1.375, 0.455), (-0.925, 0.455)] { r.add(bolt(p, x, y, -1.588, 0.011), BOLT); } } }
            let n = ((qy + 0.1136) / 0.0568).round().max(0.0).min(4.0); let y = qy + 0.1136 - n * 0.0568; let bent = if n == 2.0 { 0.35 * bell(qx, 0.03, 0.10) } else { 0.0 }; let q = v(qx, y + 0.012 * bent, p.z + 1.602 - 0.016 * bent).rotx(0.72 + bent); r.add(bx(q, vs(0.0), v(0.186, 0.026, 0.0028), 0.002) * 0.9, VENT); r.add((p.z + 1.655).max(i - 0.02).max(-1.70 - p.z), CELL); }
    }
    fn doors(&self, p: V3, fine: bool, r: &mut D) {
        let (off, sg) = if p.x < 0.0 { (0, -1.0f32) } else { (10, 1.0) }; let ax = p.x.abs(); let y = p.y;
        // полотно с окном
        let hole = r2(ax - 0.40, y - 1.45, 0.205, 0.485) - 0.015; let mut sh = bx(v(ax, y, p.z), v(0.41, 1.095, ZD - 0.022), v(0.41, 1.095, 0.022), 0.003); sh = smax(sh, -hole, 0.002);
        // штампованная филёнка внизу
        let pn = r2(ax - 0.405, y - 0.575, 0.27, 0.215) - 0.03; sh = sh.max((p.z - ZD + 0.010 * ss(0.012, -0.012, pn)) * 0.8); r.add(sh, SHEET + off);
        // рама окна со скосом
        let o = r2(ax - 0.40, y - 1.45, 0.248, 0.528) - 0.016; let top = p.z - ZD - 0.020; let bev = top + (0.018 - hole).max(0.0) * 0.95 + (o + 0.010).max(0.0) * 0.8; r.add(smax(smax(o, -hole, 0.002), bev * 0.75, 0.004).max(ZD - 0.044 - p.z), WFR + off);
        // резина и кромка у стыка
        r.add(bx(v(ax, y, p.z), v(0.0095, 1.09, ZD - 0.014), v(0.0095, 1.09, 0.020), 0.004), RUB + off); r.add(bx(v(ax, y, p.z), v(0.042, 1.09, ZD - 0.012), v(0.021, 1.09, 0.021), 0.007), EDGE + off);
        // нижний отбойник
        if y < 0.36 { r.add(bx(v(ax, y, p.z), v(0.435, 0.145, ZD), v(0.365, 0.115, 0.007), 0.004), DKICK + off); }
        if sg > 0.0 && y < 0.9 { let q = v(ax - 0.47, y - 0.60, p.z).rotz(0.09); r.add(bx(q, v(0., 0., ZD - 0.004), v(0.118, 0.108, 0.0105), 0.004), PATCH + off); if fine { let e = r2(q.x, q.y, 0.121, 0.111); if e.abs() < 0.03 { let lu = noise(v(q.x * 85.0, q.y * 85.0, 3.0)); r.add((v(e + 0.004 * (noise(v(q.x * 30.0, q.y * 30.0, 8.0)) - 0.5), p.z - ZD - 0.002, 0.).len() - 0.0060 - 0.0050 * lu) * 0.7, WELD + off); } } }
        if fine { let bz = ZD + 0.020; let qx = (ax - 0.40).abs(); let qy = y - 1.45; let fx = 0.243; let fy = 0.523; // болты рамы
            let yy = (qy / 0.2615).round().max(-2.0).min(2.0) * 0.2615; let mut b = bolt(v(qx, qy, p.z), v(fx, yy, 0.0).x, yy, bz, 0.0115); b = b.min(bolt(v(qx, qy.abs(), p.z), 0.0, fy, bz, 0.0115)); if sg > 0.0 && (y - (1.45 - 0.523)).abs() < 0.05 && ax > 0.55 { b = 9.0; } r.add(b, DBOLT + off);
            if y < 0.36 { let i = ((ax - 0.12) / 0.205).round().max(0.0).min(3.0) * 0.205 + 0.12; r.add(bolt(v(ax, (y - 0.145).abs(), p.z), i, 0.088, ZD + 0.007, 0.0105), DBOLT + off); }
            if y > 2.02 { let i = ((ax - 0.10) / 0.10).round().max(0.0).min(6.0) * 0.10 + 0.10; r.add(bolt(v(ax, y, p.z), i, 2.085, ZD, 0.0085), DBOLT + off); }
        }
    }
}
// ---------- материалы ----------
struct St { dif: V3, f0: V3, ax: f32, ay: f32, hu: f32, hv: f32 }
fn grad(u: f32, v0: f32, f: impl Fn(f32, f32) -> f32) -> (f32, f32) { let e = 0.0025; let c = f(u, v0); ((f(u + e, v0) - c) / e, (f(u, v0 + e) - c) / e) }
/// длинные тонкие царапины под углом a: 0..1
fn scr(u: f32, w: f32, a: f32, f: f32, th: f32, sd: f32) -> f32 { let (s, c) = a.sin_cos(); let (x, y) = (u * c + w * s, -u * s + w * c); let n = noise(v(x * 3.2 + sd, y * f + sd * 7.0, sd)); ss(th, th + 0.06, n) * ss(0.45, 0.60, noise(v(u * 5.0 + sd * 3.0, w * 5.0, sd + 4.0))) }
/// рваная борозда от a к b: (маска 0..1, поперечная координата -1..1)
fn gouge(u: f32, w: f32, a: (f32, f32), b: (f32, f32), wd: f32, sd: f32) -> (f32, f32) { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt(); let (dx, dy) = (dx / l, dy / l); let t = (u - a.0) * dx + (w - a.1) * dy; if t < -0.02 || t > l + 0.02 { return (0.0, 0.0); } let s = -(u - a.0) * dy + (w - a.1) * dx + 0.010 * (noise(v(t * 9.0, sd, 1.0)) - 0.5) + 0.05 * (t / l) * (1.0 - t / l) * l; let q = t / l; let wd = wd * (ss(-0.03, 0.12, q) * ss(1.03, 0.6, q) * 0.8 + 0.2) * (0.7 + 0.6 * noise(v(t * 40.0, sd, 3.0))); (ss(wd, wd * 0.55, s.abs()) * ss(-0.01, 0.02, t) * ss(l + 0.01, l - 0.03, t), s / wd) }
/// ржавчина вокруг болтов и потёки вниз
fn brust(u: f32, w: f32, bs: &[(f32, f32)], len: f32) -> f32 { let mut r = 0.0f32; for (i, b) in bs.iter().enumerate() { let du = u - b.0; let dv = w - b.1; if du.abs() > 0.06 || dv > 0.06 || dv < -len - 0.05 { continue; } let k = 0.35 + 0.65 * h3(i as i32, 5, 9); let d = (du * du + dv * dv).sqrt() + 0.012 * (noise(v(u * 60.0, w * 60.0, 2.0)) - 0.5); r = r.max(ss(0.030, 0.013, d) * (0.5 + 0.5 * k)); if dv < 0.0 { let l = len * k; let q = -dv / l; if q < 1.0 { let x = du + 0.006 * (noise(v(w * 14.0, i as f32 * 3.0, 0.0)) - 0.5); r = r.max(ss(0.013 * (1.0 - 0.5 * q), 0.003, x.abs()) * (1.0 - q).powf(0.7) * (0.45 + 0.55 * noise(v(u * 160.0, w * 7.0, 3.0))) * k * 1.1); } } } r }
fn rustc(u: f32, w: f32) -> V3 { let a = fbm(v(u * 30.0, w * 30.0, 4.0), 3); let b = noise(v(u * 110.0, w * 110.0, 9.0)); let c = noise(v(u * 9.0, w * 9.0, 14.0)); rgb(0x2a190d).lerp(rgb(0x7e4820), ss(0.33, 0.74, a) * (0.55 + 0.6 * c)).lerp(rgb(0xa8743a), ss(0.72, 0.95, b) * 0.4) * (0.72 + 0.5 * b) }
/// потёртая шлифованная сталь. dirt — общая грязь, rust 0..1 — готовая маска, tone — светлота
fn steel(u: f32, w: f32, sd: f32, dirt: f32, rust: f32, tone: V3) -> St {
    let big = fbm(v(u * 2.7 + sd, w * 2.7, sd), 3); let run = fbm(v(u * 24.0 + sd, w * 1.2, sd + 2.0), 3); let sm = fbm(v(u * 8.0, w * 5.5, sd + 9.0), 3); let br = noise(v(u * 170.0, w * 2.6, sd)); let fine = noise(v(u * 520.0, w * 30.0, sd + 1.0));
    let film = sat(ss(0.46, 0.70, run) * 0.55 + ss(0.48, 0.72, big) * 0.65) * dirt; let s1 = scr(u, w, 0.35, 150.0, 0.86, sd + 1.0); let s2 = scr(u, w, -0.62, 130.0, 0.885, sd + 5.0); let s3 = scr(u, w, 1.35, 140.0, 0.86, sd + 8.0); let sc = sat(s1 + s2 + s3) * 0.7;
    let f0 = tone * 0.84 * (0.62 + 0.62 * br) * (1.0 - 0.60 * film) * (1.0 + 0.30 * sc); let dif = v(0.021, 0.022, 0.025) + v(0.050, 0.039, 0.027) * film + vs(0.07) * sc; let ay = 0.070 + 0.16 * sm + 0.16 * film; let ax = ay + 0.27;
    let r = sat(rust); let rc = rustc(u, w); let k = ss(0.36, 0.70, r); let st = ss(0.02, 0.42, r) * (1.0 - k); St { dif: dif.lerp(v(0.050, 0.026, 0.011), st * 0.75).lerp(rc * 0.62, k), f0: (f0 * v(1.0 - 0.34 * st, 1.0 - 0.52 * st, 1.0 - 0.68 * st)).lerp(vs(0.03), k), ax: mix(ax, 0.75, k), ay: mix(ay, 0.75, k), hu: (fine - 0.5) * 0.10 * (1.0 - k) + (s1 - s2) * 0.10 + k * (noise(v(u * 190.0, w * 190.0, 1.0)) - 0.5) * 0.9, hv: (s3 - s1) * 0.08 + k * (noise(v(u * 190.0, w * 190.0, 7.0)) - 0.5) * 0.9 }
}
/// вмятины: (x, y, радиус, глубина)
fn dents(u: f32, w: f32, ds: &[(f32, f32, f32, f32)]) -> f32 { let mut h = 0.0; for (i, d) in ds.iter().enumerate() { let q = ((u - d.0).powi(2) + (w - d.1).powi(2)).sqrt() / d.2; if q < 2.4 { let a = (w - d.1).atan2(u - d.0); let q = q * (1.0 + 0.22 * (a * 3.0 + i as f32).sin() + 0.12 * (a * 5.0).cos()); h -= d.3 * (-q * q * 1.3).exp(); } } h }
fn wave(u: f32, w: f32, sd: f32) -> f32 { 0.0170 * fbm(v(u * 1.6 + sd, w * 4.2, sd), 2) + 0.0019 * noise(v(u * 5.0, w * 31.0, sd + 5.0)) }
const RD: [(f32, f32, f32, f32); 7] = [(0.27, 0.65, 0.070, -0.036), (0.17, 0.83, 0.050, -0.026), (0.66, 0.86, 0.05, 0.014), (0.24, 0.44, 0.085, -0.034), (0.12, 1.25, 0.035, 0.006), (0.70, 0.22, 0.08, 0.012), (0.58, 2.06, 0.05, 0.006)];
const LD: [(f32, f32, f32, f32); 7] = [(-0.60, 0.42, 0.075, 0.030), (-0.14, 0.62, 0.045, 0.018), (-0.70, 0.75, 0.05, 0.014), (-0.30, 0.18, 0.07, 0.020), (-0.72, 1.30, 0.04, 0.007), (-0.10, 1.62, 0.03, 0.005), (-0.28, 2.05, 0.05, 0.006)];
const WD: [(f32, f32, f32, f32); 9] = [(1.33, 0.72, 0.05, 0.008), (0.95, 2.18, 0.05, 0.008), (1.42, 2.15, 0.06, 0.009), (1.05, 0.14, 0.08, 0.012), (1.36, 0.10, 0.06, 0.010), (-1.42, 1.93, 0.05, 0.007), (-0.95, 0.90, 0.04, 0.007), (-1.08, 0.13, 0.09, 0.014), (-1.36, 0.17, 0.05, 0.008)];
const CT: [(f32, f32); 3] = [(0.905, 1.9), (0.9, 1.9), (0.9, 1.9)];
fn side_n(n: V3, hx: f32, hy: f32) -> V3 { if n.z > 0.75 { (n - v(hx, hy, 0.0)).norm() } else { n } }
/// рельеф «чечевица» рифлёного листа, шаг 46 мм: 0..1
fn lens(x: f32, z: f32) -> f32 { let a = 0.046f32; let (i, j) = ((x / a).floor(), (z / a).floor()); let s = if ((i + j) as i32).rem_euclid(2) == 0 { 0.7071f32 } else { -0.7071 }; let (fx, fz) = (x / a - i - 0.5, z / a - j - 0.5); let (l, q) = ((fx + fz * s * 1.41421) * 0.7071 * a, (fx * s * 1.41421 - fz) * 0.7071 * a); (1.0 - (l / 0.021).powi(2) - (q / 0.0078).powi(2)).max(0.0) }
impl Cabin {
    fn wood(&self, z: f32, y: f32, sd: f32, n: V3, fine: bool) -> Mt {
        if !fine { return Mt::new(rgb(0x5f3d22) * 0.38, n).sp(vs(0.03), 0.4, 0.4); }
        let wr = fbm(v(z * 4.0 + sd, y * 0.8, sd), 3); let a = noise(v(z * 46.0 + wr * 16.0, y * 1.1, sd + 1.0)); let b = noise(v(z * 170.0 + wr * 24.0, y * 5.0, sd + 2.0)); let g = fbm(v(z * 5.0, y * 4.0, sd + 5.0), 3); let run = fbm(v(z * 22.0, y * 1.3, sd + 7.0), 3);
        let arc = ((z + 0.9) * 42.0 + 9.0 * fbm(v(z * 2.2 + sd, y * 1.5, sd + 11.0), 3)).sin() * 0.5 + 0.5; let po = noise(v(z * 120.0 + wr * 22.0, y * 7.0, sd + 9.0));
        let mut c = rgb(0x301b0e).lerp(rgb(0x80593a), ss(0.22, 0.80, 0.40 * a + 0.25 * b + 0.35 * arc)) * (0.36 + 0.54 * g); c = c * (1.0 - 0.50 * ss(0.64, 0.80, po)); let dirt = sat(ss(0.52, 0.72, run) * 0.6 + ss(1.0, 0.2, y) * 0.55 + ss(1.95, 2.3, y) * 0.5); c = c.lerp(rgb(0x1d1610), dirt * 0.72); let mut ro = 0.22 + 0.25 * g + 0.3 * dirt; let mut f = 0.045f32; let mut nn = n;
        // процарапанные полосы: до светлой древесной плиты
        let gs: &[((f32, f32), (f32, f32), f32)] = if n.x > 0.0 { &[((-1.52, 1.545), (-1.02, 1.44), 0.0075), ((-1.49, 1.490), (-0.98, 1.38), 0.0100), ((-1.51, 1.430), (-1.06, 1.33), 0.0090), ((-1.46, 1.375), (-1.12, 1.30), 0.0065), ((-1.55, 0.66), (-0.9, 0.70), 0.006), ((-1.40, 0.52), (-1.0, 0.50), 0.004), ((-1.55, 2.02), (-1.2, 1.96), 0.004)] }
            else { &[((-1.55, 1.10), (-0.95, 1.17), 0.0065), ((-1.50, 1.135), (-1.0, 1.215), 0.005), ((-1.54, 1.70), (-1.18, 1.78), 0.0045), ((-1.45, 0.74), (-0.9, 0.72), 0.0065), ((-1.56, 0.60), (-1.05, 0.56), 0.006), ((-1.52, 0.55), (-1.1, 0.515), 0.0045), ((-1.35, 1.95), (-1.05, 1.90), 0.005)] };
        let mut gm = 0.0f32; for (i, q) in gs.iter().enumerate() { let (m, s) = gouge(z, y, q.0, q.1, q.2, i as f32 * 3.3 + sd); let m = m * (0.35 + 0.65 * ss(0.30, 0.55, noise(v(z * 31.0, i as f32 * 5.0, sd)))); if m > gm { gm = m; nn = (n + v(0.0, s * 0.35, 0.0)).norm(); } }
        // зарубки «считал поездки» на правой стене
        if n.x < 0.0 { for g in 0..3 { for i in 0..5 { let x0 = -1.50 + g as f32 * 0.150 + i as f32 * 0.024; let y0 = 1.50 - 0.012 * h3(i, g, 3); let (a, b) = if i < 4 { ((x0, y0 + 0.045 + 0.02 * h3(g, i, 1)), (x0 + 0.008, y0 - 0.055)) } else { ((x0 - 0.112, y0 - 0.026), (x0 - 0.004, y0 + 0.028)) }; if g == 2 && i > 1 { continue; } let (m, _) = gouge(z, y, a, b, 0.0062, (g * 7 + i) as f32); gm = gm.max(m); } } }
        // сколы у нижней кромки и у профиля
        let e = (y - 0.315).min(z + 1.565).abs(); let chip = ss(0.030, 0.0, e + 0.05 * (fbm(v(z * 26.0, y * 26.0, sd), 3) - 0.42)); gm = gm.max(chip * 0.8);
        // отслоившийся ламинат внизу справа: видна плита
        if n.x < 0.0 { let tz = fbm(v(z * 19.0, 4.0, 41.0), 2); let top = 0.40 + 0.30 * bell(z, -1.36, 0.17) * (0.45 + 1.1 * tz) + 0.05 * noise(v(z * 75.0, 1.0, 7.0)); let e = (y - top).max((z + 1.36).abs() - 0.165 + 0.05 * noise(v(y * 26.0, 2.0, 9.0))); let m = ss(0.004, -0.004, e); let lipd = bell(e, 0.008, 0.010) * (1.0 - m); let und = ss(-0.045, 0.0, e) * m; let chip = noise(v(z * 95.0, y * 80.0, 2.0)) * 0.55 + noise(v(z * 210.0, y * 170.0, 5.0)) * 0.45; let wet = ss(0.50, 0.32, y + 0.1 * tz);
            c = c.lerp(rgb(0x5d4733).lerp(rgb(0x7f6a50), ss(0.45, 0.85, chip)) * (0.42 + 0.30 * chip) * (1.0 - 0.70 * und) * (1.0 - 0.55 * wet), m); c = c * (1.0 + 1.3 * lipd); ro = mix(ro, 0.8, m); f *= 1.0 - m; gm *= 1.0 - m; }
        c = c.lerp(rgb(0x9a8262) * (0.40 + 0.6 * b), gm * 0.8); ro = mix(ro, 0.8, gm); f *= 1.0 - gm;
        if n.x > 0.0 && y > 1.45 && y < 2.0 { // выцветшее объявление с фотографией: оторван угол
            let (dz, dy) = (z + 1.355, y - 1.735); let (qx, qy) = (dz * 0.9986 - dy * 0.052, dy * 0.9986 + dz * 0.052); let jag = 0.010 * (noise(v(qx * 45.0, qy * 45.0, 6.0)) - 0.5) + 0.018 * (noise(v(qx * 14.0, qy * 14.0, 7.0)) - 0.5); let e = r2(qx, qy, 0.112, 0.152) + 0.004 * noise(v(qx * 60.0, qy * 60.0, 1.0)); let e = e.max((qx * 0.62 - qy * 0.78 - 0.105 + jag) * 1.0); let pm = ss(0.0015, -0.0015, e); let shd = ss(0.016, 0.0, r2(qx - 0.004, qy + 0.007, 0.112, 0.152)); c = c * (1.0 - 0.55 * shd * (1.0 - pm));
            let g = fbm(v(qx * 13.0, qy * 13.0, 12.0), 3); let mut k = rgb(0xb3a27c) * (0.42 + 0.42 * g); k = k.lerp(rgb(0x4d3920), ss(0.50, 0.70, fbm(v(qx * 7.0, qy * 5.0, 19.0), 3)) * 0.65); let ph = r2(qx, qy - 0.038, 0.066, 0.080); let pc = { let hd = (qx / 0.026).hypot((qy - 0.056) / 0.034); let nk = r2(qx, qy - 0.018, 0.011, 0.020); let sh = ((qx) / 0.052).hypot((qy + 0.050) / 0.052); let fig = ss(1.06, 0.94, hd.min(sh).min(1.0 + nk * 40.0)); let hair = ss(1.02, 0.95, hd) * ss(0.064, 0.072, qy + 0.3 * qx.abs()); let ey = ss(0.0050, 0.0030, ((qx.abs() - 0.0105).powi(2) + (qy - 0.058).powi(2)).sqrt()); let face = ss(1.02, 0.95, hd) * (1.0 - hair); v(0.105, 0.094, 0.074).lerp(v(0.024, 0.021, 0.018), fig).lerp(v(0.150, 0.128, 0.098), face * 0.9).lerp(v(0.015, 0.012, 0.010), hair.max(ey)) * (0.55 + 0.75 * g) }; k = k.lerp(pc, ss(0.0015, -0.0015, ph)); k = k * (1.0 - 0.45 * bell(ph, 0.002, 0.003));
            for (i, l) in [-0.066f32, -0.084, -0.102, -0.120, 0.134].into_iter().enumerate() { let hw = [0.088f32, 0.074, 0.084, 0.050, 0.070][i]; let th = [0.0042f32, 0.0028, 0.0028, 0.0028, 0.0062][i]; let ln = ss(0.0012, -0.0012, r2(qx, qy - l, hw, th)) * ss(0.34, 0.42, noise(v(qx * 95.0, i as f32 * 7.0, 3.0))) * (0.4 + 0.6 * noise(v(qx * 20.0, l * 60.0, 8.0))); k = k.lerp(v(0.022, 0.018, 0.015), ln * 0.75); }
            let fold = bell(qy, 0.004, 0.004).max(bell(qx, -0.002, 0.003) * 0.7); k = k * (1.0 + 0.30 * fold - 0.35 * bell(qy, -0.004, 0.005)); for (a, b2) in [(-0.100f32, 0.140f32), (0.100, 0.140), (-0.100, -0.138)] { let q = (qx - a).hypot(qy - b2); k = k.lerp(rustc(z, y) * 0.5, ss(0.018, 0.004, q)); }
            c = c.lerp(k, pm); ro = mix(ro, 0.75, pm); f = mix(f, 0.02, pm); nn = (nn.lerp(n, pm) + v(0.0, 0.0, 0.22 * (fbm(v(qx * 16.0, qy * 9.0, 3.0), 2) - 0.5) * pm)).norm(); }
        let wv = 0.02 * (fbm(v(z * 3.0, y * 3.0, sd), 2) - 0.5); Mt::new(c, (nn + v(0., wv, wv)).norm()).sp(vs(f), ro, ro) }
    fn plate_sign(&self, p: V3, n: V3, x: f32, y: f32, hx: f32, hy: f32, fine: bool) -> Mt {
        let (qx, qy) = (p.x - x, p.y - y); let e = -r2(qx, qy, hx, hy); if !fine { return Mt::new(rgb(0x9a8c68) * 0.7, n); } let g = fbm(v(p.x * 9.0, p.y * 9.0, 3.0), 3); let run = fbm(v(p.x * 30.0, p.y * 3.0, 5.0), 3); let top = y > 1.5;
        let field = if top { rgb(0xa89a74) } else { rgb(0xa39a7e) }; let bord = if top { rgb(0x6a1a14) } else { rgb(0x7a2016) }; let mut c = field; let b = ss(0.0075, 0.0095, e) * ss(0.0225, 0.0205, e); c = c.lerp(bord, b * 0.92); if !top { let hd = ss(hy - 0.072, hy - 0.069, qy) * ss(0.026, 0.028, e); c = c.lerp(bord, hd * 0.9); }
        c = c * (0.55 + 0.6 * g); c = c.lerp(c * v(0.55, 0.42, 0.28), ss(0.45, 0.72, run) * 0.75); let sc = scr(p.x, p.y, 0.3, 150.0, 0.80, 31.0) + scr(p.x, p.y, -0.9, 140.0, 0.82, 37.0); c = c.lerp(rgb(0x3c352c), sat(sc) * 0.5);
        let mut r = ss(0.018, 0.0, e + 0.03 * (fbm(v(p.x * 28.0, p.y * 28.0, 1.0), 3) - 0.40)); r = r.max(brust(p.x, p.y, &WB, 0.10)); let cp = ss(0.62, 0.70, fbm(v(p.x * 17.0, p.y * 17.0, 21.0), 3)) * ss(0.040, 0.022, e); r = r.max(cp); let mut ink = 0.0f32; let mut red = 0.0f32; let mut bare = 0.0f32; let pw = 0.0035f32;
        if top { // пять человечков «вместимость», троих кто-то выцарапал
            let i = (qx / 0.064).round().max(-2.0).min(2.0); let x = qx - i * 0.064; let hd = (x * x + (qy - 0.030).powi(2)).sqrt() - 0.0118; let bd = r2(x, qy + 0.012, 0.0100, 0.022) - 0.0055; let leg = r2(x, qy + 0.030, 0.0018, 0.013); ink = ss(pw, -pw, hd.min(bd.max(-leg)));
            if i == -1.0 || i == 0.0 || i == 2.0 { let j = i as f32 * 5.0; for (n, a) in [((-0.020f32, 0.042f32), (0.022f32, -0.036f32)), ((0.021, 0.040), (-0.018, -0.040)), ((-0.024, 0.012), (0.020, -0.018)), ((0.004, 0.050), (-0.006, -0.046))].into_iter().enumerate() { let o = 0.006 * h3(n as i32, i as i32 + 3, 5); let (g, _) = gouge(x, qy, (a.0.0 + o, a.0.1), (a.1.0 - o, a.1.1), 0.0052, j + n as f32 * 1.7); bare = bare.max(g); } } }
        else { // «стоп»: светлая ладонь на красном круге
            let (x, y) = (qx + 0.092, qy + 0.026); let q = (x * x + y * y).sqrt(); red = ss(pw, -pw, q - 0.069); let mut h = r2(x - 0.002, y + 0.022, 0.0200, 0.0190) - 0.007; for (i, (fx, ft)) in [(-0.0225f32, 0.028f32), (-0.0065, 0.043), (0.0095, 0.046), (0.0255, 0.036)].into_iter().enumerate() { let t = (i as f32 - 1.5) * 0.05; h = h.min(cap(v(x, y, 0.0), v(fx - t * 0.02, -0.010, 0.0), v(fx + t * 0.10, ft, 0.0), 0.0056)); } h = h.min(cap(v(x, y, 0.0), v(-0.018, -0.032, 0.0), v(-0.045, -0.004, 0.0), 0.0060)); red *= ss(-0.0022, 0.0022, h); }
        let wear = 1.0 - 0.55 * ss(0.52, 0.74, fbm(v(p.x * 21.0, p.y * 21.0, 33.0), 3)); c = c.lerp(rgb(0x120e0b), ink * 0.96 * wear); c = c.lerp(v(0.24, 0.022, 0.014), red * 0.95 * wear); c = c.lerp(v(0.52, 0.50, 0.46), bare * 0.95); c = c.lerp(rustc(p.x, p.y) * 0.7, r); let ro = mix(0.26 + 0.2 * g, 0.8, r);
        let (hu, hv) = grad(p.x, p.y, |a, b| 0.004 * fbm(v(a * 9.0, b * 9.0, 2.0), 2)); Mt::new(c * 0.85, side_n(n, hu, hv)).sp(vs(0.045 * (1.0 - r)), ro, ro) }
    fn door_mat(&self, p: V3, n: V3, m: u32, fine: bool) -> Mt {
        let right = m >= 50; let m = if right { m - 10 } else { m }; let sd = if right { 41.0 } else { 23.0 }; let (u, w) = (p.x, p.y); let ax = u.abs(); let tone = v(0.455, 0.495, 0.555); let ty = v(1., 0., 0.);
        if !fine { return match m { RUB => Mt::new(vs(0.015), n), _ => Mt::new(vs(0.05), n).sp(tone * 0.75, 0.5, 0.3) }; }
        let hole = r2(ax - 0.40, w - 1.45, 0.205, 0.485) - 0.015; let o = r2(ax - 0.40, w - 1.45, 0.248, 0.528) - 0.016; let fz = fbm(v(u * 13.0, w * 13.0, sd), 3); let st = noise(v(u * 75.0, w * 2.2, sd)) * 0.6 + noise(v(u * 200.0, w * 5.0, sd)) * 0.4;
        match m {
            RUB => { let g = fbm(v(u * 40.0, w * 9.0, 1.0), 2); Mt::new(vs(0.012 + 0.018 * g), n).sp(vs(0.035), 0.4, 0.4) }
            DBOLT => { let r = ss(0.35, 0.75, noise(v(u * 31.0, w * 31.0, 2.0))); Mt::new(rustc(u, w).lerp(vs(0.05), 1.0 - r) * 0.7, n).sp(tone * mix(0.8, 0.06, r), 0.4, 0.4) }
            WELD => { let g = noise(v(u * 120.0, w * 120.0, 4.0)); let r = ss(0.45, 0.75, noise(v(u * 40.0, w * 40.0, 6.0))) * 0.75; Mt::new(v(0.030, 0.027, 0.025).lerp(rustc(u, w) * 0.6, r), n).sp(v(0.42, 0.40, 0.37) * (0.5 + 0.7 * g) * (1.0 - 0.85 * r), 0.34, 0.34) }
            _ => {
                // маска ржавчины: низ, рама окна, потёки из-под рамы
                let low = ss(0.17, 0.0, w + 0.22 * (fz - 0.5)) * 0.95; let mut r = low; let mut bs: Vec<(f32, f32)> = vec![]; let s = if right { 1.0 } else { -1.0 };
                for i in -2i32..=2 { for a in [-0.243f32, 0.243] { bs.push((s * (0.40 + a), 1.45 + i as f32 * 0.2615)); } } bs.push((s * 0.40, 1.45 - 0.523)); bs.push((s * 0.40, 1.45 + 0.523)); for i in 0..4 { for y in [0.057, 0.233] { bs.push((s * (0.12 + 0.205 * i as f32), y)); } } for i in 1..=7 { bs.push((s * 0.1 * i as f32, 2.085)); }
                r = r.max(brust(u, w, &bs, 0.16) * 0.9);
                if m == SHEET { r = r.max(ss(0.034, 0.0, o + 0.050 * (fz - 0.38)) * 0.9); // у рамы
                    if w < 0.93 && o > 0.0 { let q = (0.93 - w) / (0.10 + 0.42 * noise(v(u * 21.0, sd, 0.0)).powi(2)); if q < 1.0 && ax > 0.12 && ax < 0.70 { r = r.max((1.0 - q).powf(0.8) * ss(0.50, 0.78, st) * 0.95); } }
                    r = r.max(ss(0.02, 0.0, (w - 0.262).max(0.0) + 0.04 * (fz - 0.35)) * 0.8 * ss(0.255, 0.262, w)); r = r.max(ss(0.57, 0.74, fbm(v(u * 6.0, w * 6.0, sd + 3.0), 4)) * 0.8); }
                if m == WFR { r = r.max(ss(0.56, 0.72, fz) * (0.35 + 0.65 * ss(1.5, 0.95, w))); } if m == EDGE { r = r.max(ss(0.52, 0.74, fz) * 0.75); } if m == DKICK { r = r.max(ss(0.50, 0.72, fz) * 0.8); } if m == PATCH { r = r.max(ss(0.52, 0.74, fz) * 0.75); }
                let tn = match m { WFR => tone * 0.86, EDGE => tone * 1.05, DKICK => tone * 0.78, PATCH => tone * 1.12, _ => tone }; let dirt = if m == SHEET { 0.55 + 0.45 * ss(1.0, 0.2, w) } else { 0.7 }; let mut s = steel(u, w, sd + m as f32 * 3.0, dirt, sat(r), tn);
                // темнее к полу, тень в филёнке и вокруг рамы (въевшаяся грязь)
                let pn = r2(ax - 0.405, w - 0.575, 0.27, 0.215) - 0.03; let seam = if m == SHEET { bell(pn, 0.0, 0.022) * 0.55 + ss(0.03, 0.0, o) * 0.45 + ss(0.115, 0.063, ax) * 0.35 + ss(0.30, 0.262, w) * 0.4 } else { 0.0 }; let k = (1.0 - 0.72 * sat(seam)) * mix(0.60, 1.0, ss(0.0, 1.15, w)); s.f0 = s.f0 * k; s.dif = s.dif * (0.4 + 0.6 * k);
                let ds: &[(f32, f32, f32, f32)] = if right { &RD } else { &LD }; let hs = m == SHEET || m == DKICK; let (hu, hv) = grad(u, w, |a, b| (if hs { dents(a, b, ds) } else { 0.0 }) + wave(a, b, sd) * if hs { 1.0 } else { 0.35 } + if m == DKICK { 0.0016 * ((b - 0.03) * 105.0).sin() } else { 0.0 }); let (mut hu, mut hv) = (hu + s.hu, hv + s.hv);
                // следы когтей на левой створке, отметины ударов на правой
                if hs { let (_, dv) = grad(u, w, |a, b| dents(a, b, ds)); let sh = (1.0 - 1.9 * dv).max(0.30).min(2.1); s.f0 = s.f0 * sh; s.dif = s.dif * (0.4 + 0.6 * sh); hu -= 0.25 * grad(u, w, |a, b| dents(a, b, ds)).0; hv -= 0.35 * dv; }
                if m == SHEET && right { let q = v(ax - 0.47, w - 0.60, 0.0).rotz(0.09); let e = r2(q.x, q.y, 0.121, 0.111); let h = ss(0.045, 0.004, e + 0.018 * (fz - 0.5)); let bl = bell(e, 0.028, 0.016); s.f0 = (s.f0 * (1.0 - 0.80 * h)).lerp(v(0.10, 0.13, 0.24), bl * 0.35); s.dif = s.dif * (1.0 - 0.6 * h); } // окалина вокруг сварки
                if m == SHEET || m == EDGE { let gr = ss(0.45, 0.75, fbm(v(u * 9.0, w * 6.0, sd + 21.0), 3)) * bell(w, 1.18, 0.55) * ss(0.24, 0.05, ax); s.f0 = s.f0 * (1.0 - 0.50 * gr); s.ay += 0.12 * gr; } // захватано у стыка
                let gs: &[((f32, f32), (f32, f32), f32)] = if right { &[((0.68, 0.70), (0.52, 0.34), 0.0045), ((0.13, 1.92), (0.155, 1.60), 0.0035), ((0.09, 0.50), (0.20, 0.33), 0.004)] } else { &[((-0.645, 0.800), (-0.440, 0.41), 0.0150), ((-0.565, 0.885), (-0.330, 0.31), 0.0200), ((-0.480, 0.895), (-0.235, 0.35), 0.0190), ((-0.395, 0.850), (-0.165, 0.47), 0.0145), ((-0.15, 1.40), (-0.105, 1.10), 0.0035), ((-0.72, 1.85), (-0.685, 1.45), 0.0035)] };
                if m == SHEET || m == DKICK { for (i, q) in gs.iter().enumerate() { let (g, x) = gouge(u, w, q.0, q.1, q.2, i as f32 * 2.7 + sd); if g > 0.0 { let core = if q.2 > 0.007 { ss(0.72, 0.42, (x + 0.22 + 0.25 * (noise(v(w * 55.0, i as f32, 2.0)) - 0.5)).abs()) } else { 0.0 }; s.f0 = s.f0.lerp(tone * 1.25 * (1.0 - 0.98 * core), g * 0.92); s.dif = s.dif.lerp(vs(0.20).lerp(v(0.004, 0.003, 0.003), core), g * 0.97); hu += g * x * 0.8; s.ax = mix(s.ax, 0.45, g); s.ay = mix(s.ay, 0.4, g); } } }
                if m == PATCH { let q = v(ax - 0.47, w - 0.60, 0.0).rotz(0.09); let l0 = lens(q.x, q.y); let e = 0.0012; hu += (lens(q.x + e, q.y) - l0) / e * 0.0034; hv += (lens(q.x, q.y + e) - l0) / e * 0.0034; let up = ss(0.0, 0.45, l0); s.f0 = s.f0 * v(0.92, 0.90, 0.86) * (0.42 + 0.95 * up); s.dif = s.dif * (0.6 + 0.5 * up); }
                let _ = hole; Mt::new(s.dif, side_n(n, hu, hv)).sp(s.f0, s.ax, s.ay).tan(ty)
            } }
    }
}
impl Scene for Cabin {
    fn lights(&self) -> &[Light] { &self.l }
    fn show(&self, m: u32) -> bool { match self.part { Part::Cabin => m < 40, Part::Left => m >= 40 && m < 50, Part::Right => m >= 50 && m < 60 } }
    fn map(&self, p: V3, fine: bool) -> D {
        let mut r = D::new(); let ax = p.x.abs(); if p.z < -1.76 { return D { d: (p.z + 2.6).min(p.y + 0.4).min(0.5), m: OUT }; }
        // створка для картинки видна целиком, даже там, где её прикрывает наличник (тени от него остаются)
        if fine && self.part != Part::Cabin { if p.z > -1.5 { return D { d: p.z + 1.62, m: SHEET }; } self.doors(p, true, &mut r); r.add((p.z + 1.72).max(0.004), OUT); return r; }
        r.add(W - ax, WOOD); r.add(H - p.y, CEIL); r.add(ZB - p.z, BACK); r.add(p.y.max(-(p.z + 1.585)), FLOOR); r.add(p.y + 0.4, OUT); r.add(p.z + 2.6, OUT);
        // порог с направляющими
        if p.z < -1.4 { let q = v(p.x, p.y, p.z); let mut s = bx(q, v(0., -0.012, -1.6235), v(1.4, 0.0155, 0.0365), 0.003); if fine { s = smax(s, -bx(q, v(0., 0.006, -1.605), v(1.4, 0.010, 0.005), 0.001), 0.001); s = smax(s, -bx(q, v(0., 0.006, -1.628), v(1.4, 0.010, 0.005), 0.001), 0.001); } r.add(s, SILL); }
        // боковые стены: цоколь, верхняя полоса, вертикальные профили, поручень
        let sd = W - ax; if sd < 0.16 { r.add(bx(v(ax, p.y, p.z), v(W, 0.15, -0.2), v(0.010, 0.15, 1.42), 0.004), KICK); r.add(bx(v(ax, p.y, p.z), v(W, 2.30, -0.2), v(0.012, 0.055, 1.42), 0.004), STRIP);
            let zz = p.z - ((p.z + 0.95) / 0.70).round().max(0.0).min(2.0) * 0.70 + 0.95; r.add(bx(v(ax, p.y, zz), v(W, 1.17, 0.0), v(0.007, 1.17, 0.018), 0.004), STRIP); r.add(cap(v(ax, 0.0, p.z), v(W, 0., -1.6), v(W, 0., -1.6001), 0.030), STRIP);
            r.add(cap(v(ax, p.y, p.z), v(1.43, 0.95, -1.47), v(1.43, 0.95, 1.05), 0.0195).min(cap(v(ax, p.y, p.z), v(1.43, 0.95, -1.47), v(1.51, 0.95, -1.535), 0.0195)), RAIL); let zz = p.z - ((p.z + 1.38) / 0.8).round().max(0.0).min(2.0) * 0.8 + 1.38; let br = cap(v(ax, p.y, zz), v(1.43, 0.945, 0.), v(1.50, 0.925, 0.), 0.011); let ros = (v(ax - 1.5, 0.0, 0.0).len() - 0.010).max(v(0.0, p.y - 0.925, zz).len() - 0.034); let mu = (v(ax - 1.43, p.y - 0.95, 0.0).len() - 0.0245).max(zz.abs() - 0.021); r.add(br.min(ros).min(mu), RAIL); }
        else { r.add(sd - 0.10, RAIL); }
        // плафоны
        if p.y > 2.1 && p.z < -0.6 { let q = v(p.x, p.y, p.z + 1.0); let ho = bx(q, v(0., H - 0.02, 0.), v(0.50, 0.052, 0.225), 0.012); let inn = r2(q.x, q.z, 0.445, 0.170); r.add(smax(ho, -inn, 0.012), HOUS); let df = p.y - (H - 0.060); r.add((-df).max(inn - 0.01).max(p.y - H), DIFF);
            if fine { let gx = (q.x / 0.099).round().max(-4.0).min(4.0) * 0.099; let a = v(q.x - gx, p.y - (H - 0.066), 0.0).len() - 0.0062; let gz = v(0.0, p.y - (H - 0.071), q.z.abs() - 0.062).len() - 0.0062; r.add(a.max(inn - 0.012).min(gz.max(inn - 0.012)), GRILL); for s in 0..1 { let _ = s; r.add(ell(v(q.x.abs(), p.y, q.z.abs()), v(0.473, H - 0.072, 0.198), v(0.013, 0.008, 0.013)), BOLT); } } }
        else if p.y > 2.1 { r.add((p.y - (H - 0.012)).abs().max(r2(p.x, p.z - 0.62, 1.44, 0.03)) - 0.006, HOUS); if p.z < -0.3 { r.add((p.z + 0.6).max(0.02), HOUS); } }
        // передняя стена и наличник
        let op = r2(p.x, p.y - 0.575, 0.80, 1.575); let wall = (p.z - ZF).max(0.02 - op); r.add(wall.max(-1.655 - p.z), WALL); r.add(((p.z + 1.67).abs() - 0.006).max(0.004 - op), OUT);
        if p.z < -1.42 { let out = r2(p.x, p.y - 0.60, 0.853, 1.603); let top = p.z + 1.572; let prof = top + (out + 0.012).max(0.0) * 0.7 + (0.008 - op).max(0.0) * 0.6; r.add(smax(smax(out, -op, 0.002), prof * 0.85, 0.005).max(-1.662 - p.z), TRIM);
            if ax > 0.83 { if p.y < 0.36 { r.add(bx(v(ax, p.y, p.z), v(1.18, 0.15, -1.6), v(0.325, 0.148, 0.008), 0.004), KICK); if fine { let i = ((ax - 0.92) / 0.262).round().max(0.0).min(2.0); let x = [0.92, 1.19, 1.44][i as usize]; r.add(bolt(v(ax, p.y, p.z), x, 0.265, -1.592, 0.011), BOLT); } } if p.x > 0.0 { self.right(p, fine, &mut r) } else { self.left(p, fine, &mut r) } } else { r.add(0.86 - ax, WALL); }
            if p.y > 2.13 && fine { let i = (p.x / 0.2).round().max(-3.0).min(3.0) * 0.2; r.add(bolt(p, i, 2.275, ZF, 0.0105), BOLT); } }
        else { r.add(p.z + 1.45, WALL); }
        if self.part != Part::Cabin { if p.z < -1.5 && ax < 0.9 { self.doors(p, fine, &mut r); } else { r.add((p.z + 1.62).max(ax - 0.83).max(0.02), SHEET); } }
        r
    }
    fn mat(&self, p: V3, n: V3, m: u32, fine: bool) -> Mt {
        if m >= 40 && m < 60 { return self.door_mat(p, n, m, fine); }
        let tone = v(0.455, 0.495, 0.555); let (u, w) = (p.x, p.y); let b2 = fbm(p * 3.0, 3);
        match m {
            FLOOR => { if !fine { return Mt::new(vs(0.045), n).sp(tone * 0.25, 0.45, 0.45); } let (x, z) = (p.x, p.z); // рифлёный лист
                let l0 = lens(x, z); let e = 0.0015; let (gx, gz) = ((lens(x + e, z) - l0) / e, (lens(x, z + e) - l0) / e); let up = ss(0.0, 0.45, l0); let path = ss(1.05, 0.15, (x + 0.12 * (z * 2.0).sin()).abs()) * (0.45 + 0.75 * b2); let g = fbm(v(x * 3.5, 1.0, z * 3.5), 4); let fzz = fbm(v(x * 19.0, 4.0, z * 19.0), 3); let dirt = sat(ss(0.34, 0.66, g) * 0.75 + 0.42 - 0.42 * path + ss(1.15, 1.48, x.abs()) * 0.6 + ss(-1.42, -1.57, z) * 0.5 + 0.35 * (fzz - 0.5)) * (1.0 - 0.60 * up);
                let r = sat(ss(0.55, 0.76, fbm(v(x * 5.0, 7.0, z * 5.0), 4) + 0.16 * (fzz - 0.5)) * 0.72 + ss(1.30, 1.50, x.abs() + 0.2 * (fzz - 0.5)) * 0.5) * (1.0 - 0.45 * up); let rk = ss(0.36, 0.66, r); let rs = ss(0.02, 0.42, r) * (1.0 - rk);
                let c = x + 0.17 + 0.09 * (z * 3.4).sin(); let st = noise(v(x * 75.0, 0.0, z * 5.0)) * 0.6 + noise(v(x * 26.0, 3.0, z * 11.0)) * 0.4; let two = ss(0.050, 0.018, (c - 0.055).abs()).max(ss(0.040, 0.012, (c + 0.050).abs()) * 0.85).max(ss(0.13, 0.05, c.abs()) * 0.45); let smear = sat(two * ss(0.24, 0.56, st) * (0.55 + 0.75 * noise(v(1.0, 5.0, z * 6.0)))) * (1.0 - 0.55 * up);
                let sc = sat(scr(x, z, 0.5, 130.0, 0.78, 3.0) + scr(x, z, 1.3, 130.0, 0.80, 6.0)); let f0 = v(0.47, 0.47, 0.455) * mix(0.10 + 0.12 * path, 0.40 + 0.75 * noise(v(x * 6.0, 9.0, z * 6.0)), up) * (1.0 - 0.80 * dirt) * (1.0 + 0.5 * sc); let mut d = v(0.016, 0.0140, 0.0115).lerp(v(0.031, 0.0245, 0.0170), dirt * (0.5 + fzz)); d = d.lerp(v(0.036, 0.018, 0.008), rs * 0.7).lerp(rustc(x, z) * 0.24, rk); d = d.lerp(v(0.024, 0.0022, 0.0016), smear * 0.96); let ro = 0.24 + 0.30 * dirt + 0.3 * rk;
                let k = 0.0034; Mt::new(d, (n - v(gx * k, 0.0, gz * k)).norm()).sp((f0 * v(1.0 - 0.3 * rs, 1.0 - 0.45 * rs, 1.0 - 0.6 * rs) * (1.0 - rk)).lerp(v(0.030, 0.012, 0.010), smear), mix(ro, 0.36, smear * 0.7), mix(ro, 0.36, smear * 0.7)) }
            CEIL => { if !fine { return Mt::new(rgb(0x8f866c) * 0.16, n); } let (x, z) = (p.x, p.z); let st = fbm(v(x * 2.3 + 4.0, 0.0, z * 2.3), 4); let ring = bell(st, 0.56, 0.035) * 0.5 + ss(0.54, 0.70, st) * 0.45; let pf = fbm(v(x * 6.0, 3.0, z * 6.0), 4) + 0.05 * (noise(v(x * 60.0, 3.0, z * 60.0)) - 0.5); let pe = ss(0.665, 0.685, pf); let hal = ss(0.54, 0.665, pf) * (1.0 - pe); let lip = bell(pf, 0.660, 0.012); let soot = ss(0.30, 0.02, r2(x, z + 1.0, 0.50, 0.225)) * (0.5 + 0.7 * fbm(v(x * 9.0, 5.0, z * 9.0), 3)); let sx = ((x + 0.62).abs()).min((x - 0.62).abs()).min((z + 1.36).abs()); let seam = ss(0.006, 0.003, sx); let mut c = rgb(0x9a9072) * (0.55 + 0.45 * b2) * (0.85 + 0.15 * noise(p * 40.0)); c = c.lerp(rgb(0x4a3018), ring * 0.85).lerp(rgb(0x553a20), hal * 0.55); c = c * (1.0 + 0.55 * lip) * (1.0 - 0.60 * soot); c = c.lerp(rustc(x, z) * 0.55, sat(pe + ss(0.03, 0.0, sx + 0.05 * (fbm(p * 20.0, 3) - 0.42)) * 0.7)); c = c * (1.0 - 0.8 * seam); let sl = if (z + 1.46).abs() < 0.035 && x.abs() < 0.42 { ss(0.004, 0.002, ((x / 0.028).fract().abs() - 0.5).abs() * 0.028 - 0.003) } else { 0.0 }; c = c * (1.0 - 0.9 * sl); Mt::new(c * 0.8, n).sp(vs(0.035), 0.5, 0.5) }
            WOOD | BACK => { let u = if m == BACK { p.x } else { p.z }; let mut q = self.wood(u, w, if p.x > 0.0 { 3.0 } else { 17.0 }, n, fine); q.t = v(0., 1., 0.); q }
            WALL => { if !fine { return Mt::new(vs(0.06), n).sp(tone * 0.7, 0.5, 0.3); } let fz = fbm(v(u * 12.0, w * 12.0, 3.0), 3); let ax = u.abs(); let mut r = brust(u, w, &WB, 0.17); let seam = (1.47 - ax).min(ax - 0.853).abs(); r = r.max(ss(0.030, 0.0, seam + 0.06 * (fz - 0.36)) * 0.85); r = r.max(ss(0.07, 0.0, (w - 0.298).abs() + 0.12 * (fz - 0.36)) * 0.8); r = r.max(ss(0.60, 0.77, fbm(v(u * 5.0, w * 5.0, 12.0), 4)) * 0.8); r = r.max(ss(0.08, 0.0, 2.34 - w + 0.12 * (fz - 0.4)) * 0.6);
                let mut s = steel(u, w, 5.0, 0.85, sat(r), tone * 0.80); // грязь вокруг накладных деталей
                let bd = r2(u - 1.15, w - 1.33, 0.27, 0.55).min(r2(u + 1.15, w - 1.40, 0.30, 0.45)).min(r2(u + 1.15, w - 2.05, 0.21, 0.085)).min(r2(u - 1.15, w - 0.52, 0.19, 0.125)).min(r2(u + 1.15, w - 0.635, 0.25, 0.205)).min(((u - 1.13).powi(2) + (w - 2.06).powi(2)).sqrt() - 0.092); let k = (1.0 - 0.55 * ss(0.035, 0.0, bd)) * mix(0.60, 1.0, ss(0.0, 1.15, w)); s.f0 = s.f0 * k; s.dif = s.dif * k; let (hu, hv) = grad(u, w, |a, b| dents(a, b, &WD) + wave(a, b, 2.0)); Mt::new(s.dif, side_n(n, hu + s.hu, hv + s.hv)).sp(s.f0, s.ax, s.ay) }
            TRIM | KICK | STRIP | HOUS | VENT | PLATE => { if !fine { return Mt::new(vs(0.06), n).sp(tone * 0.7, 0.45, 0.3); } let reveal = m == TRIM && n.z < 0.35 && p.x.abs() < 0.815 && p.y < 2.165; let side = n.x.abs() > 0.8 && (m != TRIM || reveal); let u = if side { p.z } else { p.x }; let real_w = w; let w = if m == HOUS && n.y.abs() > 0.6 { p.z * 1.7 + 6.0 } else { w }; let fz = fbm(v(u * 14.0, w * 14.0, 6.0 + m as f32), 3); let mut r = brust(p.x, w, &WB, if m == KICK { 0.2 } else { 0.12 }); let mut tn = tone; let mut dirt = 0.7;
                match m { TRIM => { tn = tone * 1.05; r = r.max(ss(0.30, 0.0, w + 0.34 * (fz - 0.5)) * 0.95).max(ss(0.60, 0.76, fz) * 0.75); } KICK => { tn = tone * 0.62; r = r.max(ss(0.13, 0.0, w + 0.22 * (fz - 0.5))).max(ss(0.48, 0.70, fz) * 0.75); } STRIP => { tn = tone * 0.9; r = r.max(ss(0.50, 0.70, fz) * 0.8); } HOUS => { let q = p.y > 2.2; tn = if q { v(0.20, 0.195, 0.175) } else { tone * 0.6 }; r = r.max(ss(0.50, 0.70, fz) * 0.75); if q { dirt = 0.9; } } VENT => { tn = tone * 0.66; let e = -r2(p.x + 1.15, w - 0.635, 0.25, 0.205); r = r.max(ss(0.54, 0.70, fz) * 0.75).max(ss(0.02, 0.0, e + 0.03 * (fz - 0.4)) * 0.8); }
                    _ => { tn = v(0.40, 0.42, 0.45); dirt = 0.6; let e = -r2(p.x - 1.15, w - 1.33, 0.27, 0.55); r = (r * 0.8).max(ss(0.018, 0.0, e + 0.035 * (fz - 0.40)) * 0.75).max(ss(0.12, 0.0, (w - 0.78) + 0.25 * (fz - 0.45)) * 0.8); let _ = CT; } }
                let _ = real_w; let mut s = steel(u, w, m as f32 * 4.1, dirt, sat(r), tn); if reveal { let t = if side { w } else { p.x + 3.0 }; let g = fbm(v(t * 7.0, p.z * 26.0, 5.0), 3); let ch = ss(0.50, 0.62, fbm(v(t * 16.0, p.z * 55.0, 9.0), 3)); let rub = ss(-1.588, -1.575, p.z); let paz = bell(p.z, -1.618, 0.013); let low = if side { ss(0.55, 0.0, w) } else { 0.0 }; let k = (1.0 - 0.88 * paz) * (0.55 + 0.9 * g) * (1.0 - 0.45 * low);
                    let c = v(0.050, 0.045, 0.030).lerp(rustc(t, p.z * 3.0) * 0.55, sat(ch * 0.85 + low * ss(0.35, 0.6, g))); s.dif = c * k; s.f0 = vs(0.022).lerp(v(0.26, 0.25, 0.23), rub * (0.35 + 0.65 * ss(0.4, 0.6, g))) * k; s.ay = 0.42; s.ax = 0.48; s.hu *= 0.4; s.hv *= 0.4; } // без этого коридор выбеливает торец в сплошную рамку
                if m == PLATE { // затёрто пальцами вокруг кнопок, чёрные ореолы грязи у рамок
                    let mut a = 9.0f32; for (x, y) in BTN { a = a.min(((p.x - x).powi(2) + (w - y).powi(2)).sqrt() - 0.058); } a = a.min(r2(p.x - 1.15, w - 1.0, 0.235, 0.11)).min(r2(p.x - 1.15, w - 1.70, 0.226, 0.116)); let k = 1.0 - 0.60 * ss(0.020, 0.0, a); s.f0 = s.f0 * k; s.dif = s.dif * k; let wear = bell(a, 0.03, 0.05) * ss(1.60, 1.4, w); s.ay = mix(s.ay, 0.16, wear * 0.6); s.ax = mix(s.ax, 0.24, wear * 0.6); }
                let rib = if m == KICK && n.y.abs() < 0.5 { 0.0022 } else { 0.0 }; let (hu, hv) = grad(u, w, |a, b| wave(a, b, m as f32) * 0.6 + if m == KICK { dents(p.x + a - u, b, &WD) + rib * ((b - 0.02) * 78.0).sin() } else { 0.0 }); let nn = if side { (n - v(0.0, hv + s.hv, hu + s.hu) * 0.8).norm() } else { side_n(n, hu + s.hu, hv + s.hv) }; Mt::new(s.dif, nn).sp(s.f0, s.ax, s.ay).tan(if side { v(0., 0., 1.) } else { v(1., 0., 0.) }) }
            BEZ => { let r = ss(0.55, 0.72, fbm(v(u * 22.0, w * 22.0, 2.0), 3)) * 0.8; let g = noise(v(u * 90.0, w * 90.0, 4.0)); Mt::new(vs(0.035).lerp(rustc(u, w) * 0.6, r), n).sp(tone * mix(0.85 * (0.7 + 0.5 * g), 0.05, r), 0.26, 0.26) }
            RAIL => { let ax = p.x.abs(); let tube = ax < 1.462; let a = fbm(v(p.z * 7.0, p.y * 3.0, 4.0), 3); let sp = fbm(v(p.z * 34.0, p.y * 26.0, ax * 30.0), 3); let zz = p.z - ((p.z + 1.38) / 0.8).round().max(0.0).min(2.0) * 0.8 + 1.38; let r = sat(ss(0.52, 0.72, sp) * 0.7 + ss(0.055, 0.018, (zz.abs() - 0.02).abs() + 0.03 * (sp - 0.4)) * 0.75 + if tube { 0.0 } else { 0.35 }); let k = ss(0.36, 0.70, r); let st = ss(0.02, 0.42, r) * (1.0 - k); let gr = ss(0.45, 0.70, a) * 0.55;
                Mt::new(vs(0.030).lerp(v(0.050, 0.026, 0.011), st).lerp(rustc(p.z, p.y) * 0.6, k), n).sp(v(0.60, 0.585, 0.55) * (1.0 - gr) * (1.0 - 0.45 * st) * (1.0 - 0.95 * k) * (0.8 + 0.35 * noise(v(p.z * 160.0, 2.0, 2.0))), 0.16 + 0.22 * gr + 0.4 * k, 0.16 + 0.22 * gr + 0.4 * k) }
            RING | LOCK | CAGE | GRILL | RIM => { let q = noise(p * 60.0); let r = ss(0.50, 0.74, fbm(p * 17.0, 3)) * match m { CAGE => 0.35, GRILL => 0.8, _ => 0.45 }; let t = match m { RIM => 0.55, CAGE => 0.8, GRILL => 0.5, _ => 1.0 }; let tc = if m == RIM { v(0.55, 0.44, 0.27) } else { tone }; Mt::new(vs(0.04).lerp(rustc(u + p.z, w) * 0.6, r), n).sp(tc * t * (0.75 + 0.4 * q) * (1.0 - 0.9 * r), 0.22 + 0.3 * r, 0.22 + 0.3 * r) }
            BOLT => { let r = ss(0.35, 0.75, noise(v(u * 31.0, w * 31.0, 2.0))) * 0.85; Mt::new(vs(0.05).lerp(rustc(u, w) * 0.7, r), n).sp(tone * mix(0.95, 0.06, r), 0.33, 0.33) }
            SILL => { let r = ss(0.50, 0.66, fbm(p * 14.0, 3)) * 0.8; Mt::new(vs(0.05).lerp(rustc(u, p.z) * 0.6, r), n).sp(v(0.19, 0.184, 0.172) * (1.0 - 0.9 * r) * (0.25 + 0.95 * b2) * (0.6 + 0.6 * noise(v(u * 34.0, 2.0, p.z * 3.0))), 0.36 + 0.4 * r, 0.32 + 0.4 * r) }
            GLASS => { let sm = fbm(v(u * 14.0, w * 9.0, 3.0), 3); let d = ss(0.5, 0.75, sm); let e = -r2(u - 1.15 * kz(-1.59), w - EYE_H - 0.35 * kz(-1.59), 0.20, 0.09); let gr = ss(0.022, 0.0, e) * 0.02; Mt::new(vs(0.004 + 0.010 * d + gr), n).sp(vs(0.045), 0.05 + 0.18 * d, 0.05 + 0.18 * d) }
            CELL => Mt::new(v(0.007, 0.0065, 0.006) * (0.6 + 0.8 * b2), n).sp(vs(0.012), 0.5, 0.5),
            BASE => { let g = fbm(p * 24.0, 3); Mt::new(rgb(0x27332b) * (0.5 + 0.9 * g), n).sp(vs(0.03), 0.6, 0.6) }
            FRAME => { let (qx, qy) = (p.x + 1.15 * 0.979, p.y - EYE_H - 0.05 * 0.979); let vert = (qx.abs() - 0.27) > (qy.abs() - 0.42); let (a, c) = if vert { (p.x, p.y) } else { (p.y, p.x) }; let g = noise(v(a * 190.0, c * 7.0, 2.0)) * 0.6 + noise(v(a * 420.0, c * 16.0, 5.0)) * 0.4; let wear = ss(0.55, 0.75, fbm(p * 13.0, 3)) * 0.6; Mt::new(rgb(0x3a1f10).lerp(rgb(0x6d4224), g).lerp(rgb(0x8f6a42), wear) * (0.55 + 0.6 * b2), n).sp(vs(0.045), 0.28, 0.28) }
            TITLE => { let g = fbm(v(u * 24.0, w * 24.0, 1.0), 3); let d = ss(0.52, 0.75, fbm(v(u * 11.0, w * 30.0, 8.0), 3)); Mt::new(rgb(0xb3a37a).lerp(rgb(0x5a4326), d * 0.35) * (0.55 + 0.6 * g) * 0.9, n).sp(vs(0.045), 0.35, 0.35) }
            DIFF => { let (x, z) = (p.x, p.z + 1.0); let tube = (-(((z.abs() - 0.075) / 0.045).powi(2))).exp(); let dirt = ss(0.42, 0.75, fbm(v(x * 6.0, 1.0, z * 9.0), 4)); let bug = ss(0.80, 0.86, noise(v(x * 80.0, 3.0, z * 80.0))) * ss(0.06, 0.15, z.abs()); let e = r2(x, z, 0.445, 0.17); let k = (0.75 + 1.1 * tube) * (1.0 - 0.45 * dirt) * (1.0 - 0.7 * bug) * (0.5 + 0.5 * ss(0.0, -0.06, e)); Mt::new(rgb(0xa09070) * 0.5, n).em(v(1.0, 0.82, 0.52) * (1.15 * k), 0, true) }
            REDG => { let c = sat(n.z); let q = v(p.x - 1.15 * 0.975, p.y - EYE_H - 0.72 * 0.975, 0.0); let rr = q.len(); let rib = 0.62 + 0.38 * (rr * 440.0).cos(); let hl = ss(0.017, 0.006, ((q.x + 0.018).powi(2) + (q.y - 0.026).powi(2)).sqrt()); Mt::new((v(0.27, 0.014, 0.010) * rib * (1.0 - 0.55 * ss(0.030, 0.060, rr))).lerp(v(0.55, 0.30, 0.26), hl * 0.8), n).sp(vs(0.05), 0.10, 0.10).em(v(1.0, 0.030, 0.012) * ((0.40 + 1.0 * c * c) * (0.8 + 0.2 * rib)), 2, true) }
            CLOSE => { let k = kz(-1.550); let (qx, qy) = (p.x - 1.15 * k, p.y - EYE_H + 0.35 * k); if !fine { return Mt::new(rgb(0x7c1812), n); } let g = fbm(v(qx * 16.0, qy * 16.0, 2.0), 3); let e = r2(qx, qy, 0.186, 0.061) - 0.024; let edge = ss(-0.020, -0.006, e); let wear = sat(ss(0.52, 0.70, g) * 0.35 + edge * ss(0.38, 0.62, fbm(v(qx * 30.0, qy * 30.0, 7.0), 3)) * 0.8); let sc = sat(scr(qx, qy, 0.25, 160.0, 0.78, 71.0) + scr(qx, qy, -0.5, 150.0, 0.80, 75.0)); let mut c = rgb(0x8a1a12) * (0.70 + 0.5 * g); c = c.lerp(rgb(0xb0604a), wear * 0.55 + sc * 0.18); let bv = ss(0.95, 0.80, n.z) * ss(0.30, 0.55, n.z); c = c.lerp(rgb(0xc0705a), bv * (0.35 + 0.5 * ss(0.4, 0.6, g))); if n.z < 0.4 { c = c * 0.45; }
                let gl = (1.0 - (qx / 0.24).powi(2)).max(0.0) * (1.0 - (qy / 0.10).powi(2)).max(0.0); Mt::new(c * 0.8, n).sp(vs(0.055), 0.12 + 0.16 * g, 0.12 + 0.16 * g).em(v(0.055, 0.006, 0.002) * (0.25 + 0.75 * gl) * (0.8 + 0.4 * g), 3, true) }
            SIGN => if p.y > 1.5 { self.plate_sign(p, n, -1.15, 2.05, 0.21, 0.085, fine) } else { self.plate_sign(p, n, 1.15, 0.52, 0.19, 0.125, fine) },
            10..=15 => { let i = (m - CAP) as usize; let (x, y) = BTN[i]; let k = kz(-1.568); let (qx, qy) = (p.x - x * k, p.y - EYE_H - (y - EYE_H) * k); let rr = (qx * qx + qy * qy).sqrt(); let g = fbm(v(p.x * 26.0, p.y * 26.0, i as f32), 3); let mut c = rgb(0xbcae88) * [0.95, 0.88, 1.0, 0.82, 0.78, 0.92][i] * (0.72 + 0.42 * g); c = c.lerp(rgb(0x4a3a24), ss(0.030, 0.045, rr) * 0.6); c = c.lerp(rgb(0x5a4526), ss(0.55, 0.75, g) * 0.6);
                if i == 4 { let b = ss(0.030, 0.012, (qx - 0.012).hypot(qy + 0.008) + 0.012 * (g - 0.5)); c = c.lerp(v(0.012, 0.009, 0.007), b * 0.95); } // прожжённая кнопка
                Mt::new(c * 0.85, n).sp(vs(0.045), 0.25, 0.25) }
            _ => Mt::new(vs(0.0), n) }
    }
}
