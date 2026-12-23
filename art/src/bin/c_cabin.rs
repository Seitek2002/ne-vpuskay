//! Кабина лифта целиком, проём насквозь (альфа 0). pv [spp] [x0 y0 w h] [увел] | all [spp] [next]
#[path = "../shared/cabin_rt.rs"] mod rt;
#[path = "../shared/cabin_geo.rs"] mod geo;
use art::world::View;
use geo::{Cabin, Part};
fn main() { rt::run_cab("cabin", &Cabin::new(Part::Cabin), View { x0: -500, y0: -440, w: 1000, h: 900, near: 0.05 }); }
