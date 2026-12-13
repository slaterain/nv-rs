use crate::havok::quiet;
use engine_core::prelude::*;
const PRIMITIVE_SIZE: u32 = 0x14;
fn extents_pair(e: &Engine, this: u32, axis_offset: u32, key: u32) -> (f32, f32) {
    let base = e.mem.u32(this + 8);
    let at = key
        .wrapping_mul(RECORD_SIZE)
        .wrapping_add(axis_offset)
        .wrapping_add(base);
    (quiet(e.mem.f32(at + 4)), quiet(e.mem.f32(at + 8)))
}
fn fold_extents(low: &mut f32, high: &mut f32, value_low: f32, value_high: f32) {
    if !(*low)
        .partial_cmp(&(value_low))
        .is_some_and(|order| order.is_lt())
    {
        *low = value_low;
    }
    if !(*high)
        .partial_cmp(&(value_high))
        .is_some_and(|order| order.is_gt())
    {
        *high = value_high;
    }
}
const RECORD_SIZE: u32 = 0x6c;
// Typed from 00dd5670
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_mopp_cached_shape_mediator_project_primitives(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    axis: i32,
    primitives: Ptr,
    count: i32,
    out_min: Ptr,
    out_max: Ptr,
) {
    let me = this.addr();
    let axis_offset = (axis as u32).wrapping_mul(8);
    let start = primitives.addr();
    let key = e.mem.u32(start + 4);
    let (mut low, mut high) = extents_pair(e, me, axis_offset, key);
    e.mem.set_f32(start + 8, low);
    e.mem.set_f32(start + 0xc, high);
    for index in 1..count.max(1) as u32 {
        let entry = start + 4 + PRIMITIVE_SIZE * index;
        let key = e.mem.u32(entry);
        let (value_low, value_high) = extents_pair(e, me, axis_offset, key);
        e.mem.set_f32(entry + 4, value_low);
        e.mem.set_f32(entry + 8, value_high);
        fold_extents(&mut low, &mut high, value_low, value_high);
    }
    e.mem.set_f32(out_min.addr(), low);
    e.mem.set_f32(out_max.addr(), high);
}

// Typed from 00dd58d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_mopp_cached_shape_mediator_find_extents(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    axis: i32,
    primitives: Ptr,
    count: i32,
    out_min: Ptr,
    out_max: Ptr,
) {
    let me = this.addr();
    let axis_offset = (axis as u32).wrapping_mul(8);
    let start = primitives.addr();
    let key = e.mem.u32(start + 4);
    let (mut low, mut high) = extents_pair(e, me, axis_offset, key);
    for index in 1..count.max(1) as u32 {
        let key = e.mem.u32(start + 4 + PRIMITIVE_SIZE * index);
        let (value_low, value_high) = extents_pair(e, me, axis_offset, key);
        fold_extents(&mut low, &mut high, value_low, value_high);
    }
    e.mem.set_f32(out_min.addr(), low);
    e.mem.set_f32(out_max.addr(), high);
}
