use super::{load_bits, load_vec, store_bits, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn item_address(table: u32, index: i32) -> u32 {
    table.wrapping_add((index as u32).wrapping_mul(4))
}
fn item_at(e: &Engine, table: u32, index: i32) -> u32 {
    e.mem.u32(item_address(table, index))
}
fn uid_at(e: &Engine, table: u32, index: i32) -> u32 {
    let record = item_at(e, table, index);
    e.mem.u32(record + 0x14)
}
const CAST_RECORD_EPSILON: u32 = 0x0104_da4c;
const TOLERANCE_SCALE: u32 = 0x0101_1588;
const UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;
fn collision_function(
    e: &Engine,
    base: u32,
    index: i32,
    dispatcher: u32,
    offset: u32,
) -> (u32, u32) {
    let own_shape = e.mem.u32(base + 0x10);
    let own_type = e.mem.u32(own_shape + 0xc);
    let other = item_at(e, e.mem.u32(base + 0x160), index);
    let other_shape = e.mem.u32(other);
    let other_type = e.mem.u32(other_shape + 0xc);
    let cell = own_type
        .wrapping_add(0xd)
        .wrapping_shl(5)
        .wrapping_add(other_type);
    let kind = u32::from(e.mem.u8(dispatcher.wrapping_add(cell)));
    let function = e.mem.u32(
        dispatcher
            .wrapping_add(kind.wrapping_mul(20))
            .wrapping_add(offset),
    );
    (function, other)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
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

const SHAPE_PHANTOM_CONSTRUCT: u32 = 0x00c9_ea40;
const SIMPLE_SHAPE_PHANTOM_VTABLE: u32 = 0x010c_e15c;
const PHANTOM_DESTRUCTOR: u32 = 0x00d0_8130;
fn free_pointer_array(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00cf2ed0
pub fn hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    order: u32,
) {
    visit_hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(
        e, array, low, high, order,
    )
}

#[allow(clippy::only_used_in_recursion)] // Forward the complete argument list to child calls.
fn visit_hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    order: u32,
) {
    let table = array.addr();
    let mut low = low;
    loop {
        let mut left = low;
        let mut right = high;
        let pivot = item_at(e, table, low.wrapping_add(high) >> 1);
        loop {
            let pivot_uid = e.mem.u32(pivot + 0x14);
            while uid_at(e, table, left) < pivot_uid {
                left = left.wrapping_add(1);
            }
            while pivot_uid < uid_at(e, table, right) {
                right = right.wrapping_sub(1);
            }
            if right < left {
                break;
            }
            if right != left {
                let first = item_at(e, table, left);
                let second = item_at(e, table, right);
                e.mem.set_u32(item_address(table, right), first);
                e.mem.set_u32(item_address(table, left), second);
            }
            right = right.wrapping_sub(1);
            left = left.wrapping_add(1);
            if left > right {
                break;
            }
        }
        if low < right {
            visit_hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(
                e, array, low, right, order,
            );
        }
        if left >= high {
            break;
        }
        low = left;
    }
}

// Typed from 00d1f270
pub fn hkp_simple_shape_phantom_set_position_and_linear_cast(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    let base = this.addr();
    let position_bits = load_bits(e, position.addr());
    let shape = e.mem.u32(base + 0x10);
    let world = e.mem.u32(base + 8);
    store_bits(e, base + 0xe0, position_bits);
    let collision_input = e.mem.u32(world + 0x78);
    let scale = x87_quiet(e.mem.f32(collision_input + 8));
    let half: f64 = e.global(TOLERANCE_SCALE);
    let scaled = crate::native::to_float(f64::from(scale) * half);
    let extra = x87_quiet(e.mem.f32(input.addr() + 0x14));
    let tolerance = x87_quiet(crate::native::to_float(
        f64::from(scaled) + f64::from(extra),
    ));
    e.with_stack(0xb0, |e, frame| {
        let aabb = frame.addr();
        let record = aabb + 0x20;
        let path_slot = aabb + 0x90;
        e.vcall(shape, 0x1c, &args![base + 0xb0, tolerance, aabb]);
        let start = load_vec(e, position.addr());
        let end = load_vec(e, input.addr());
        let aabb_min = load_vec(e, aabb);
        let path = zip_with(end, start, |end, start| end - start);
        let lower = path.map(|lane| minps(0.0, lane));
        let upper = path.map(|lane| maxps(0.0, lane));
        store_vec(e, path_slot, path);
        let aabb_max = load_vec(e, aabb + 0x10);
        let widened_min = zip_with(lower, aabb_min, |lower, minimum| lower + minimum);
        let widened_max = zip_with(upper, aabb_max, |upper, maximum| upper + maximum);
        store_vec(e, aabb, widened_min);
        store_vec(e, aabb + 0x10, widened_max);
        e.call(UPDATE_BROAD_PHASE, &args![this, aabb]);
        let epsilon = x87_quiet(e.global::<f32>(CAST_RECORD_EPSILON));
        e.mem.set_f32(record + 0x60, epsilon);
        let world = e.mem.u32(base + 8);
        e.mem.set_u32(record + 4, 0);
        let collision_input = e.mem.u32(world + 0x78);
        for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
            let word = e.mem.u32(collision_input + offset);
            e.mem.set_u32(record + offset, word);
        }
        for offset in [0x20u32, 0x30, 0x40] {
            copy_vec(e, collision_input + offset, record + offset);
        }
        let last_word = e.mem.u32(collision_input + 0x70);
        let path = load_vec(e, path_slot);
        store_vec(e, record + 0x50, path);
        e.mem.set_u32(record + 0x68, last_word);
        let length = sum3(path.map(|lane| lane * lane)).sqrt();
        e.mem
            .set_u32(record + 0x64, x87_quiet_bits(length.to_bits()));
        let extra_word = x87_quiet_bits(e.mem.u32(input.addr() + 0x14));
        e.mem.set_u32(record + 8, extra_word);
        let cast_word = x87_quiet_bits(e.mem.u32(input.addr() + 0x10));
        e.mem.set_u32(record + 0x60, cast_word);
        let mut index = e.mem.i32(base + 0x164).wrapping_sub(1);
        let dispatcher = e.mem.u32(world + 0x80);
        while index >= 0 {
            let (function, other) = collision_function(e, base, index, dispatcher, 0x9ac);
            e.call(
                function,
                &args![base + 0x10, other, record, cast_collector, start_collector],
            );
            index = index.wrapping_sub(1);
        }
    });
}

// Typed from 00d1f730
pub fn the_constructor_builds_the_shape_phantom_then_the_empty_array(
    e: &mut Engine,
    this: Ptr,
    shape: u32,
    transform: u32,
    collision_filter_info: u32,
) -> Ptr {
    let base = this.addr();
    e.call(SHAPE_PHANTOM_CONSTRUCT, &args![this, shape, transform]);
    e.mem.set_u32(base, SIMPLE_SHAPE_PHANTOM_VTABLE);
    e.mem.set_u32(base + 0x160, 0);
    e.mem.set_u32(base + 0x164, 0);
    e.mem.set_u32(base + 0x168, 0x8000_0000);
    e.mem.set_u8(base + 0x16c, 0);
    e.mem.set_u32(base + 0x2c, collision_filter_info);
    this
}

// Typed from 00d1f780
pub fn hkp_simple_shape_phantom_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SIMPLE_SHAPE_PHANTOM_VTABLE);
    free_pointer_array(e, base + 0x160);
    e.call(PHANTOM_DESTRUCTOR, &args![this]);
}
