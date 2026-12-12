use super::load_vec;
use engine_core::prelude::*;
fn call_phantom_listeners(e: &mut Engine, this: Ptr, slot: u32) {
    let me = this.addr();
    let mut index = e.mem.i32(me + 0x9c).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(me + 0x98);
        let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if listener != 0 {
            e.vcall(listener, slot, &args![this]);
        }
        index -= 1;
    }
}

fn store_quantized(e: &mut Engine, to: u32, offset: Vec4, bounds: Vec4, scale: Vec4) {
    let upper = load_vec(e, BOUNDING_UPPER_CLAMP);
    let lower = load_vec(e, BOUNDING_LOWER_CLAMP);
    for lane in 0..4 {
        let scaled = (offset[lane] + bounds[lane]) * scale[lane];
        let clamped = maxps(minps(scaled, upper[lane]), lower[lane]);
        let quantized = fistp(x87_quiet(clamped));
        e.mem.set_i32(
            to + 4 * u32::try_from(lane).expect("index fits in a game word"),
            quantized,
        );
    }
}
const BOUNDING_LOWER_CLAMP: u32 = 0x0126_7e30;
const BOUNDING_UPPER_CLAMP: u32 = 0x011b_6d70;
type Vec4 = [f32; 4];
fn fistp(value: f32) -> i32 {
    engine_core::x87::fistp(f64::from(value))
}
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn remove_null_entries(e: &mut Engine, array: u32) {
    let mut index = e.mem.i32(array + 4).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(array);
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == 0 {
            remove_word_at(e, array, index);
        }
        index -= 1;
    }
}
fn remove_word_at(e: &mut Engine, array: u32, index: i32) {
    let size = e.mem.i32(array + 4).wrapping_sub(1);
    e.mem.set_i32(array + 4, size);
    let bytes = size.wrapping_sub(index).wrapping_mul(4);
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add((index as u32).wrapping_mul(4));
    if bytes > 0 {
        let words = ((bytes - 1) as u32 >> 2) + 1;
        for _ in 0..words {
            let next = e.mem.u32(slot.wrapping_add(4));
            e.mem.set_u32(slot, next);
            slot = slot.wrapping_add(4);
        }
    }
}
// Typed from 00d07910
pub fn the_unnamed_listener_call_does_not_sweep_nulls(e: &mut Engine, this: Ptr) {
    call_phantom_listeners(e, this, 0x10);
}

// Typed from 00d07950
pub fn hkp_phantom_set_bounding_volume_data(e: &mut Engine, this: Ptr, aabb: Ptr) {
    let me = this.addr();
    let world = e.mem.u32(me + 8);
    let input = e.mem.u32(world + 0x78);
    let scale = load_vec(e, input + 0x40);
    let minimum_offset = load_vec(e, input + 0x20);
    let minimum = load_vec(e, aabb.addr());
    store_quantized(e, me + 0x30, minimum_offset, minimum, scale);
    let maximum_offset = load_vec(e, input + 0x30);
    let maximum = load_vec(e, aabb.addr() + 0x10);
    store_quantized(e, me + 0x40, maximum_offset, maximum, scale);
    for offset in [0x3f, 0x3c, 0x3d, 0x3e, 0x4c, 0x4d, 0x4e] {
        e.mem.set_u8(me + offset, 0);
    }
}

// Typed from 00d07a90
pub fn hkp_phantom_remove_null_overlap_listeners(e: &mut Engine, this: Ptr) {
    remove_null_entries(e, this.addr() + 0x8c);
}

// Typed from 00d07af0
pub fn null_phantom_listeners_are_swept_out(e: &mut Engine, this: Ptr) {
    remove_null_entries(e, this.addr() + 0x98);
}
