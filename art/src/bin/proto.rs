use art::prelude::*;
fn mk(f: f32, k: i32) -> Human {
    let g = Gait { arms: if k == 1 { 0.25 } else { 0.36 }, ..Default::default() };
    let b = if k == 1 { Body::woman() } else { Body::man() }; let p = walk(f, &g); let mut h = Human::new(b, skel(&b, &p));
    if k == 0 { h.o.tie = true; h.o.vlow = -0.03; h.h.k = HK::Side; h.h.bang = 0.12; h.f.stubble = 0.5; h.f.tired = 0.9; }
    if k == 1 { h.f.fem = 1.0; h.f.browk = 0.6; h.f.jaw = 0.85; h.f.nose = 0.8; h.f.nosew = 0.85; h.f.eye = 1.1; h.h.k = HK::Bob; h.h.bang = 0.55; h.o.low = Low::Skirt; h.o.top = rgb(0x5a3d36); h.o.bot = rgb(0x3a3633); h.o.heel = 0.02; h.o.lapel = 0.0; }
    if k == 2 { h.f.age = 1.0; h.h.k = HK::Bald; h.h.grey = 1.0; h.o.top = rgb(0x4c4a3a); h.o.vneck = 0.0; h.b.belly = 0.03; h.f.stubble = 0.6; }
    h }
fn main() { let k: i32 = std::env::var("K").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    run(&format!("proto{k}"), vec![Clip { name: "walk", n: 12, cam: Cam::walk(1.0, 2.0, false), make: Box::new(move |f| Box::new(mk(f, k))) }]); }
