//! Правая створка дверей. pv [spp] | all [spp] [next]
#[path = "../shared/cabin_rt.rs"] mod rt;
#[path = "../shared/cabin_geo.rs"] mod geo;
use art::world::View;
use geo::{Cabin, Part};
fn main() { rt::run_cab("door_r", &Cabin::new(Part::Right), View { x0: -6, y0: -132, w: 137, h: 344, near: 0.05 }); }
