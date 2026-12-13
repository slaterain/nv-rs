use engine_core::prelude::*;
use engine_core::sse::{add as add_lanes, addps, mulps, subps};
const BLEND_ONES: u32 = 0x010e_c7f0;
const SAVED_VECTORS_A: u32 = 0x0126_89a0;
const SAVED_VECTORS_B: u32 = 0x0126_89c0;
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Lanes = [f32; 4];
fn moving_surface_term(e: &Engine, atom: Ptr, record: Ptr) -> Lanes {
    let factor = load_lanes(e, atom.addr() + 0x20);
    let vector = load_lanes(e, record.addr() + 0x10);
    let product = mulps(vector, factor);
    let dot = add_lanes(product[2], add_lanes(product[1], product[0]));
    subps(factor, mulps([dot; 4], factor))
}
// Typed from 00d21d10
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn soft_contact_saves_the_vectors_and_blends_with_them(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    first: Ptr,
    _unused_4: u32,
    second: Ptr,
) {
    let factor = x87_quiet(e.mem.f32(this.addr() + 0x20));
    for (saved, target) in [
        (SAVED_VECTORS_A, first.addr()),
        (SAVED_VECTORS_A + 0x10, first.addr() + 0x10),
        (SAVED_VECTORS_B, second.addr()),
        (SAVED_VECTORS_B + 0x10, second.addr() + 0x10),
    ] {
        let ones = load_lanes(e, BLEND_ONES);
        let weights = load_lanes(e, saved);
        let current = load_lanes(e, target);
        // `SUBPS`, `MULPS`, `ADDPS` with the SSE NaN rules, the destination first.
        let splat = [factor; 4];
        let blended = addps(mulps(subps(ones, splat), weights), mulps(current, splat));
        store_lanes(e, target, blended);
    }
}

// Typed from 00d21f50
pub fn moving_surface_adds_and_removes_the_same_term(
    e: &mut Engine,
    this: Ptr,
    record: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    target: Ptr,
) {
    let term = moving_surface_term(e, this, record);
    let current = load_lanes(e, target.addr());
    store_lanes(e, target.addr(), addps(term, current));
}

// Typed from 00d21fc0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn moving_surface_adds_and_removes_the_same_term_ov2(
    e: &mut Engine,
    this: Ptr,
    record: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    target: Ptr,
) {
    let term = moving_surface_term(e, this, record);
    let current = load_lanes(e, target.addr());
    store_lanes(e, target.addr(), subps(current, term));
}
