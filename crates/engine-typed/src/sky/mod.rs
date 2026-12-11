//! The sky: its atmosphere, clouds, moons, precipitation, stars, sun, the textures they load and
//! the tasks that load them.
//!
//! The main thread updates the sky inside the frame ([`Threads::Main`]). Floating-point math
//! follows the original x87 operations and stores, using the main thread's precision: a chain the
//! executable keeps in the x87 stack is worked out in `f64` and rounded to `f32` where it stores.
//!
//! The sky code is compiled without optimisation, so every `NiPointer` access is a call; the
//! native versions keep those calls as the executable makes them.

use engine_core::typed::{leaf, Family, FamilyId, Threads};
use engine_core::{typed_call, AbiFn, Engine, Ptr};

use crate::{animation, scene};

pub mod atmosphere;
pub mod clouds;
pub mod layout;
pub mod moon;
pub mod precipitation;
pub mod run_006368f0;
pub mod run_00639ce0;
pub mod run_0063fb70;
pub mod runs;
pub mod skyobject;
pub mod skytexturemanager;
pub mod stars;
pub mod sun;

pub const FAMILY: FamilyId = FamilyId::new(58);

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
    all.extend(run_00639ce0::funcs());
    all.extend(run_0063fb70::funcs());
    all.extend(skyobject::funcs());
    all.extend(skytexturemanager::funcs());
    all.extend(clouds::funcs());
    all.extend(atmosphere::funcs());
    all.extend(moon::funcs());
    all.extend(precipitation::funcs());
    all.extend(sun::funcs());
    all.extend(stars::funcs());
    all
}

/// `NiPointer<T>::get` on the pointer at `slot`.
pub(crate) fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// `NiPointer<T>::operator=` on the pointer at `slot`.
pub(crate) fn pointer_set(e: &mut Engine, slot: u32, object: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(object))
    );
}

/// The `NiPointer` constructor from a raw pointer on the pointer at `slot`.
pub(crate) fn pointer_make(e: &mut Engine, slot: u32) -> Ptr {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(slot), Ptr::new(0))
    )
}
