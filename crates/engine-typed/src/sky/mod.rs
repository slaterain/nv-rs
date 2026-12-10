//! The sky: its atmosphere, clouds, moons, precipitation, stars, sun, the textures they load and
//! the tasks that load them.
//!
//! The main thread updates the sky inside the frame ([`Threads::Main`]). Floating-point math
//! follows the original x87 operations and stores, using the main thread's precision: a chain the
//! executable keeps in the x87 stack is worked out in `f64` and rounded to `f32` where it stores.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod run_006368f0;
pub mod run_0063fb70;
pub mod runs;
pub mod skyobject;
pub mod skytexturemanager;

pub const FAMILY: FamilyId = FamilyId::new(55);

pub static SKY: Family = Family {
    name: "sky",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Main,
    stage2: false,
    funcs,
};

fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = runs::funcs();
    all.extend(run_006368f0::funcs());
    all.extend(run_0063fb70::funcs());
    all.extend(skyobject::funcs());
    all.extend(skytexturemanager::funcs());
    all
}
