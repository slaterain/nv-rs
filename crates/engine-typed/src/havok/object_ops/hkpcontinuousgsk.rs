use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EPSILON: u32 = 0x010c_9300;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = load_lanes(e, from);
    store_lanes(e, to, lanes);
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Lanes = [u32; 4];
// Typed from 00db53f0
pub fn state_setup_copies_the_blocks_and_builds_the_inertia_sums(
    e: &mut Engine,
    input: Ptr,
    state: Ptr,
) {
    let input = input.addr();
    let state = state.addr();
    let first = e.mem.u32(input);
    let second = e.mem.u32(input + 4);
    let object = e.mem.u32(first);
    let first_block = e.mem.u32(first + 8);
    let other = e.mem.u32(second);
    let second_block = e.mem.u32(second + 8);
    e.mem.set_u32(state, first_block);
    e.mem.set_u32(state + 4, second_block);
    let radii = rounded(x87_load32(e.mem.u32(other + 0x10)) + x87_load32(e.mem.u32(object + 0x10)));
    e.mem.set_u32(state + 0x14, store_float(radii));
    copy_vector(e, input + 0x70, state + 0x50);
    let base = e.mem.u32(input + 0xc).wrapping_add(0x50);
    e.mem.set_u32(state + 0x40, base);
    let count = e.vcall(object, 0x2c, &args![]).u32();
    e.mem.set_u32(state + 0x10, count);
    e.mem.set_u32(state + 0xc, count);
    let allocator = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let cursor = e.mem.u32(allocator);
    let size = (count.wrapping_mul(16).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(cursor);
    e.mem.set_u32(allocator, size);
    e.mem.set_u32(state + 8, cursor);
    e.vcall(object, 0x30, &args![cursor]);

    let second_term = rounded(
        rounded(x87_load32(e.mem.u32(second_block + 0xa0)) * x87_load32(e.mem.u32(state + 0x7c)))
            * x87_load32(e.mem.u32(state + 0x7c)),
    );
    let second_term = x87_load32(store_float(second_term));
    let first_term = store_float(rounded(
        rounded(x87_load32(e.mem.u32(first_block + 0xa0)) * x87_load32(e.mem.u32(state + 0x6c)))
            * x87_load32(e.mem.u32(state + 0x6c)),
    ));
    let total = store_float(rounded(second_term + x87_load32(first_term)));
    e.mem.set_u32(state + 0x18, total);
    let divisor = rounded(x87_load32(total) + e.mem.f64(EPSILON));
    e.mem
        .set_u32(state + 0x1c, store_float(rounded(1.0 / divisor)));
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
