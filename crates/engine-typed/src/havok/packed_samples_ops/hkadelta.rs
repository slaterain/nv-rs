use engine_core::prelude::*;
fn add_delta(first: u32, second: u32) -> u32 {
    store_float(rounded(super::combine(
        f64::from(f32::from_bits(super::quiet(first))),
        second,
        |a, b| a + b,
    )))
}
// Typed from 00e592a0
pub fn hk_inverse_delta_transform(e: &mut Engine, values: Ptr, count: u32) {
    let base = values.addr();
    let mut running = super::quiet(e.mem.u32(base));
    let mut at = base.wrapping_add(4);
    let mut next_index = 1u32;
    if (count.wrapping_sub(1) as i32) >= 4 {
        let groups = (count.wrapping_sub(5) >> 2).wrapping_add(1);
        next_index = groups.wrapping_mul(4).wrapping_add(1);
        for _ in 0..groups {
            running = add_delta(e.mem.u32(at), running);
            e.mem.set_u32(at, running);
            for lane in 1..4u32 {
                let slot = at.wrapping_add(4 * lane);
                running = add_delta(running, e.mem.u32(slot));
                e.mem.set_u32(slot, running);
            }
            at = at.wrapping_add(16);
        }
    }
    if next_index < count {
        for _ in 0..count - next_index {
            running = add_delta(e.mem.u32(at), running);
            e.mem.set_u32(at, running);
            at = at.wrapping_add(4);
        }
    }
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
