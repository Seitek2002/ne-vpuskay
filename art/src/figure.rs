//! Рендер фигур (людей и демонов) в кадры спрайтов.
//! На выходе у каждого кадра две картинки: `_a` — цвет (sRGB, с прозрачностью) и `_b` — отклик на три источника света
//! (R — лампа сверху-спереди, G — лампа сверху-сзади (контур), B — свет из кабины спереди). Свет складывает уже игра,
//! поэтому фигура проходит под лампами по-настоящему. Чистый белый в `_b` значит «светится само» (глаза).
use crate::{img::*, math::*};
use std::sync::atomic::{AtomicUsize, Ordering::*};

#[derive(Clone, Copy)]
pub struct Surf { pub alb: V3, pub spec: f32, pub gloss: f32, pub sss: f32, pub emis: f32 }
impl Surf {
    pub fn new(alb: V3) -> Surf { Surf { alb, spec: 0.05, gloss: 12.0, sss: 0.0, emis: 0.0 } }
    pub fn spec(mut self, s: f32, g: f32) -> Surf { self.spec = s; self.gloss = g; self }
    pub fn sss(mut self, s: f32) -> Surf { self.sss = s; self }
    pub fn emis(mut self, e: f32) -> Surf { self.emis = e; self }
}
pub trait Figure: Sync {
    /// расстояние и материал в точке (мировые координаты, метры; пол y=0, фигура смотрит в +z)
    fn map(&self, p: V3) -> D;
    /// цвет поверхности материала m
    fn surf(&self, p: V3, n: V3, m: u32) -> Surf;
}
#[derive(Clone, Copy)]
pub struct Cam { pub target: V3, pub dist: f32, pub yaw: f32, pub pitch: f32, pub ppm: f32, pub w: usize, pub h: usize, /// высота точки target в кадре (доля сверху)
    pub cy: f32 }
impl Cam {
    /// Стандартная камера шагающей фигуры: ступни внизу кадра. h_m — высота кадра в метрах, w_m — ширина.
    pub fn walk(w_m: f32, h_m: f32, back: bool) -> Cam {
        let ppm = 228.0; let h = (h_m * ppm) as usize; let w = (w_m * ppm) as usize;
        // точка на высоте глаз игрока 1.35 м, под ней 1.35 м + запас 0.12 м под ступни
        Cam { target: v(0.0, 1.35, 0.0), dist: 5.0, yaw: if back { std::f32::consts::PI } else { 0.0 }, pitch: 0.0, ppm, w, h, cy: 1.0 - (1.35 + 0.12) / h_m }
    }
    /// Крупный план: target — центр, size_m — высота кадра в метрах, px — высота кадра в пикселях
    pub fn close(target: V3, size_m: f32, dist: f32, w: usize, h: usize) -> Cam { Cam { target, dist, yaw: 0.0, pitch: 0.0, ppm: h as f32 / size_m, w, h, cy: 0.5 } }
    pub fn turn(mut self, yaw: f32, pitch: f32) -> Cam { self.yaw = yaw; self.pitch = pitch; self }
}
pub struct Frame { pub w: usize, pub h: usize, pub a: Vec<[f32; 4]>, pub b: Vec<[f32; 3]> }

pub fn threads() -> usize { std::env::var("ART_THREADS").ok().and_then(|s| s.parse().ok()).unwrap_or(5) }

pub fn grad(f: &dyn Figure, p: V3, e: f32) -> V3 {
    let k = [v(1., -1., -1.), v(-1., -1., 1.), v(-1., 1., -1.), v(1., 1., 1.)]; let mut n = vs(0.0);
    for q in k { n += q * f.map(p + q * e).d; } n.norm()
}
fn shadow(f: &dyn Figure, p: V3, l: V3, maxt: f32, k: f32) -> f32 {
    let mut t = 0.012; let mut r = 1.0f32;
    for _ in 0..40 { let d = f.map(p + l * t).d; r = r.min(0.5 + 0.5 * k * d / t); if r < 0.0 { return 0.0; } t += d.abs().max(0.008).min(0.12); if t > maxt { break; } }
    ss(0.0, 1.0, r)
}
pub fn render(f: &dyn Figure, c: &Cam, aa: usize) -> Frame {
    let (w, h) = (c.w, c.h); let next = AtomicUsize::new(0);
    let rows: Vec<std::sync::Mutex<(Vec<[f32; 4]>, Vec<[f32; 3]>)>> = (0..h).map(|_| std::sync::Mutex::new((vec![], vec![]))).collect();
    let rot = |q: V3| q.rotx(-c.pitch).roty(c.yaw);
    let eye = c.target + rot(v(0., 0., c.dist)); let (rx, ry, rz) = (rot(v(1., 0., 0.)), rot(v(0., 1., 0.)), rot(v(0., 0., -1.)));
    // свет живёт в пространстве камеры по yaw: лампы спереди/сзади относительно зрителя
    let yr = |q: V3| q.roty(c.yaw).norm();
    let ls = [(yr(v(0.18, 0.95, 0.62)), 1.6f32, 7.0f32), (yr(v(-0.22, 0.80, -0.78)), 1.6, 8.0), (yr(v(-0.12, 0.12, 1.0)), 1.2, 5.0)];
    std::thread::scope(|s| { for _ in 0..threads() { s.spawn(|| loop {
        let y = next.fetch_add(1, Relaxed); if y >= h { break; }
        let mut ra = Vec::with_capacity(w); let mut rb = Vec::with_capacity(w);
        for x in 0..w {
            let (mut col, mut resp, mut cov, mut em) = (vs(0.0), vs(0.0), 0.0f32, 0.0f32);
            for sy in 0..aa { for sx in 0..aa {
                let px = (x as f32 + (sx as f32 + 0.5) / aa as f32 - w as f32 * 0.5) / c.ppm;
                let py = (h as f32 * c.cy - (y as f32 + (sy as f32 + 0.5) / aa as f32)) / c.ppm;
                let rd = (rx * px + ry * py + rz * c.dist).norm();
                let mut t = (c.dist - 1.6).max(0.02); let tm = c.dist + 1.8; let mut hit = false; let mut m = 0;
                let mut prev = t; 
                for _ in 0..170 { let d = f.map(eye + rd * t); if d.d < 0.0007 { hit = true; m = d.m; break; } prev = t; t += d.d * 0.82; if t > tm { break; } }
                let _ = prev; if !hit { continue; }
                let p = eye + rd * t; let n = grad(f, p, 0.0012); let su = f.surf(p, n, m);
                let mut ao = 1.0f32; let mut k = 1.0; for i in 1..=5 { let q = 0.011 * (i * i) as f32 * 0.55 + 0.004; let d = f.map(p + n * q).d; ao -= (q - d).max(0.0) * k * 5.5; k *= 0.62; }
                let ao = ao.max(0.0).min(1.0); let ao = 0.18 + 0.82 * ao;
                let mut r = [0.0f32; 3];
                for (i, &(l, mt, kk)) in ls.iter().enumerate() {
                    let ndl = n.dot(l); let wr = su.sss * 0.45; let dif = sat((ndl + wr) / (1.0 + wr)); if dif <= 0.0 { continue; }
                    let sh = if i == 2 { 0.35 + 0.65 * shadow(f, p + n * 0.003, l, mt, kk) } else { shadow(f, p + n * 0.003, l, mt, kk) };
                    let sh = if su.sss > 0.0 { mix(sh, 1.0, su.sss * 0.12) } else { sh };
                    let hv = (l - rd).norm(); let sp = sat(n.dot(hv)).powf(su.gloss) * su.spec * (su.gloss * 0.12 + 0.6);
                    let fr = (1.0 - sat(-n.dot(rd))).powi(3); let rim = if i == 1 { 1.0 + 1.3 * fr } else { 1.0 };
                    // блик делим на яркость цвета, чтобы на тёмном материале он остался бликом
                    r[i] = (dif * rim + sp / (su.alb.lum() + 0.05)) * sh * ao;
                }
                col += su.alb * (0.35 + 0.65 * ao); resp += v(r[0], r[1], r[2]); cov += 1.0; em += su.emis;
            } }
            let n = (aa * aa) as f32;
            if cov > 0.0 { let e = sat(em / cov); let c1 = col / cov; let r1 = resp / cov; ra.push([c1.x, c1.y, c1.z, cov / n]);
                let enc = |q: f32| mix((q / 1.7).min(0.88), 1.0, e); rb.push([enc(r1.x), enc(r1.y), enc(r1.z)]); }
            else { ra.push([0.0; 4]); rb.push([0.0; 3]); }
        }
        *rows[y].lock().unwrap() = (ra, rb);
    }); } });
    let mut fr = Frame { w, h, a: Vec::with_capacity(w * h), b: Vec::with_capacity(w * h) };
    for r in rows { let (a, b) = r.into_inner().unwrap(); fr.a.extend(a); fr.b.extend(b); } fr
}
impl Frame {
    pub fn save(&self, base: &str) {
        let mut a = Img::new(self.w, self.h, [0; 4]); let mut b = Img::new(self.w, self.h, [0, 0, 0, 255]);
        for i in 0..self.w * self.h { let c = self.a[i]; a.px[i] = [g8(c[0]), g8(c[1]), g8(c[2]), l8(c[3])]; let r = self.b[i]; b.px[i] = [l8(r[0]), l8(r[1]), l8(r[2]), 255]; }
        a.save(&format!("{base}_a.png")); b.save(&format!("{base}_b.png"));
    }
    /// как это будет выглядеть в игре: k — сила трёх источников, bg — фон
    pub fn lit(&self, k: [f32; 3], bg: V3) -> Img {
        let mut o = Img::new(self.w, self.h, [0, 0, 0, 255]); let (lc, rc, cc) = (v(1.0, 0.95, 0.82), v(0.86, 0.93, 1.0), v(1.0, 0.90, 0.74));
        for i in 0..self.w * self.h { let c = self.a[i]; let r = self.b[i]; let al = v(c[0], c[1], c[2]);
            let e = ss(0.92, 0.99, r[0].min(r[1]).min(r[2])); let u = 1.7;
            let li = vs(0.045) + lc * (r[0] * u * k[0]) + rc * (r[1] * u * k[1]) + cc * (r[2] * u * k[2]);
            let q = (al * li).lerp(al * 2.2, e); let q = v(1.0 - (-q.x * 1.5).exp(), 1.0 - (-q.y * 1.5).exp(), 1.0 - (-q.z * 1.5).exp());
            let q = bg.lerp(q, c[3]); o.px[i] = [g8(q.x), g8(q.y), g8(q.z), 255]; } o
    }
}
/// Описание клипа: имя, число кадров, камера, построитель фигуры по фазе 0..1
pub struct Clip<'a> { pub name: &'a str, pub n: usize, pub cam: Cam, pub make: Box<dyn Fn(f32) -> Box<dyn Figure> + 'a> }
/// Точка входа для бинарника персонажа.
/// `prog pv <клип> <кадр> [увеличение]` — кадр в трёх вариантах света; `prog sheet <клип>` — все кадры мелко;
/// `prog head [yaw] [y] [size]` — крупный план лица; `prog all` — финальные кадры в out/<имя>/
pub fn run(name: &str, clips: Vec<Clip>) {
    let a: Vec<String> = std::env::args().skip(1).collect(); let t0 = std::time::Instant::now(); let cmd = a.get(0).map(|s| s.as_str()).unwrap_or("pv");
    let f = |i: usize, d: f32| a.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(d); let bg = v(0.012, 0.013, 0.014);
    let find = |n: &str| clips.iter().find(|c| c.name == n).unwrap_or(&clips[0]);
    match cmd {
        "pv" => { let c = find(a.get(1).map(|s| s.as_str()).unwrap_or("")); let i = f(2, 0.0); let fr = render(&*(c.make)(i / c.n as f32), &c.cam, 2);
            let im = [fr.lit([1.0, 0.45, 0.25], bg), fr.lit([0.12, 1.1, 0.10], bg), fr.lit([0.15, 0.2, 0.85], bg)];
            let mut o = Img::new(fr.w * 3, fr.h, [0, 0, 0, 255]); for (k, q) in im.iter().enumerate() { o.blit(q, k * fr.w, 0); }
            let z = f(3, 1.0) as usize; let p = format!("out/{name}/pv_{}.png", c.name); (if z > 1 { o.upscale(z) } else { o }).save(&p); println!("{p}"); }
        "sheet" => { let c = find(a.get(1).map(|s| s.as_str()).unwrap_or("")); let cols = c.n.min(6); let mut o: Option<Img> = None;
            for i in 0..c.n { let mut cc = c.cam; cc.ppm *= 0.6; cc.w = (cc.w as f32 * 0.6) as usize; cc.h = (cc.h as f32 * 0.6) as usize; let fr = render(&*(c.make)(i as f32 / c.n as f32), &cc, 2); let im = fr.lit([0.9, 0.5, 0.4], bg);
                let o = o.get_or_insert_with(|| Img::new(im.w * cols, im.h * ((c.n + cols - 1) / cols), [0, 0, 0, 255])); o.blit(&im, (i % cols) * im.w, (i / cols) * im.h); }
            let p = format!("out/{name}/sheet_{}.png", c.name); o.unwrap().save(&p); println!("{p}"); }
        "head" => { let c = &clips[0]; let fg = (c.make)(0.0); let (yaw, y, sz) = (f(1, 0.0), f(2, 1.62), f(3, 0.42)); let mut o = Img::new(1080, 480, [0, 0, 0, 255]);
            let cm = Cam::close(v(f(4, 0.0), y, 0.0), sz, 3.0, 360, 480).turn(yaw, 0.0); let fr = render(&*fg, &cm, 2);
            for (k, l) in [[1.0, 0.4, 0.3], [0.1, 1.0, 0.15], [0.1, 0.2, 1.0]].iter().enumerate() { o.blit(&fr.lit(*l, bg), k * 360, 0); }
            let p = format!("out/{name}/head.png"); o.save(&p); println!("{p}"); }
        "all" => { let only = a.get(1).cloned(); let mut js = String::from("{\n");
            for c in clips.iter() { if let Some(o) = &only { if o != c.name { continue; } }
                for i in 0..c.n { render(&*(c.make)(i as f32 / c.n as f32), &c.cam, 3).save(&format!("out/{name}/{}_{:02}", c.name, i)); }
                js += &format!("  \"{}\": {{\"n\":{},\"w\":{},\"h\":{},\"ppm\":{},\"cy\":{},\"ty\":{}}},\n", c.name, c.n, c.cam.w, c.cam.h, c.cam.ppm, c.cam.cy, c.cam.target.y); }
            js.pop(); js.pop(); js += "\n}\n"; if only.is_none() { std::fs::write(format!("out/{name}/meta.json"), js).unwrap(); } println!("out/{name}"); }
        _ => println!("команды: pv <клип> <кадр> [увеличение] | sheet <клип> | head [yaw] [y] [size] [x] | all [клип]"),
    }
    println!("{:.1} c", t0.elapsed().as_secs_f32());
}
