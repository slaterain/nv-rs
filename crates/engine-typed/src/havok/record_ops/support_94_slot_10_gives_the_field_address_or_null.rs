use super::layouts::ConvexListShape;
use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SLOT_VERTEX_COUNT: u32 = 0x2c;
fn child(e: &Engine, this: Ptr<ConvexListShape>, index: u32) -> u32 {
    let list = e.get(this, ConvexListShape::children);
    e.mem.u32(list.wrapping_add(index.wrapping_mul(4)))
}
const SLOT_COLLISION_SPHERES: u32 = 0x30;
const HALVES: u32 = 0x010c_71d0;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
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
const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
const SUPPORT_START: u32 = 0x0104_e148;
type Vec4 = [f32; 4];
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn tag_vertex(e: &mut Engine, vertex: u32, child_index: u32) {
    let w = e.mem.u32(vertex + 0xc);
    e.mem.set_u32(
        vertex + 0xc,
        ((w & 0xc0ff_ffff).wrapping_add(child_index << 8)) | 0x3f00_0000,
    );
}
const SLOT_GET_AABB: u32 = 0x1c;
const STORED_BOUNDS_A: u32 = 0x20;
const STORED_BOUNDS_B: u32 = 0x30;

// Typed from 00d5e0f0
pub fn slot_10_gives_the_field_address_or_null(_e: &mut Engine, this: Ptr<ConvexListShape>) -> u32 {
    if this.addr() == 0 {
        0
    } else {
        this.addr() + 0x14
    }
}

// Typed from 00d5e190
pub fn slot_2c_sums_the_children(e: &mut Engine, this: Ptr<ConvexListShape>) -> i32 {
    let mut total = 0i32;
    let mut index = 0i32;
    while index < e.get(this, ConvexListShape::child_count) {
        let target = child(e, this, index as u32);
        let n = e.vcall(target, SLOT_VERTEX_COUNT, &[]).u32() as i32;
        index += 1;
        total = total.wrapping_add(n);
    }
    total
}

// Typed from 00d5e1c0
pub fn collision_spheres_follow_each_other(
    e: &mut Engine,
    this: Ptr<ConvexListShape>,
    out: Ptr,
) -> Ptr {
    let mut destination = out.addr();
    let mut index = 0i32;
    while index < e.get(this, ConvexListShape::child_count) {
        let target = child(e, this, index as u32);
        e.vcall(target, SLOT_COLLISION_SPHERES, &args![destination]);
        let n = e.vcall(target, SLOT_VERTEX_COUNT, &[]).u32();
        index += 1;
        destination = destination.wrapping_add(n << 4);
    }
    out
}

// Typed from 00d5e210
pub fn without_children_or_flag(e: &mut Engine, this: Ptr, flag: u8) {
    let me = this.addr();
    e.mem.set_u8(me + 0x40, flag);
    if flag == 0 {
        return;
    }
    let mut minimum = [e.mem.f32(LARGEST_FLOAT); 4];
    let mut maximum = [e.mem.f32(SMALLEST_FLOAT); 4];
    if e.mem.i32(me + 0x48) > 0 {
        let mut index = 0i32;
        loop {
            let child = e
                .mem
                .u32(e.mem.u32(me + 0x44).wrapping_add(index as u32 * 4));
            e.with_stack(0x20, |e, area| {
                e.vcall(child, 0x1c, &args![IDENTITY_TRANSFORM, 0.0f32, area]);
                let low = [0u32, 1, 2, 3].map(|lane| e.mem.f32(area.addr() + lane * 4));
                let high = [0u32, 1, 2, 3].map(|lane| e.mem.f32(area.addr() + 0x10 + lane * 4));
                for lane in 0..4 {
                    minimum[lane] = minps(minimum[lane], low[lane]);
                    maximum[lane] = maxps(maximum[lane], high[lane]);
                }
            });
            index += 1;
            if index >= e.mem.i32(me + 0x48) {
                break;
            }
        }
    }
    let halves = [0u32, 1, 2, 3].map(|lane| e.mem.f32(HALVES + lane * 4));
    for lane in 0..4u32 {
        let index = lane as usize;
        let center = (maximum[index] + minimum[index]) * halves[index];
        e.mem.set_f32(me + 0x30 + lane * 4, center);
    }
    for lane in 0..4u32 {
        let index = lane as usize;
        let extent = (maximum[index] - minimum[index]) * halves[index];
        e.mem.set_f32(me + 0x20 + lane * 4, extent);
    }
}

// Typed from 00d5e300
pub fn supporting_vertex_takes_the_best_child_and_tags_its_index(
    e: &mut Engine,
    this: Ptr<ConvexListShape>,
    direction: Ptr,
    out: Ptr,
) {
    let mut best = x87_quiet(e.global::<f32>(SUPPORT_START));
    let mut best_index = 0u32;
    let mut index = 0i32;
    while index < e.get(this, ConvexListShape::child_count) {
        let target = child(e, this, index as u32);
        e.with_stack(0x10, |e, scratch| {
            e.vcall(target, SLOT_SUPPORTING_VERTEX, &args![direction, scratch]);
            let vertex = load_vec(e, scratch.addr());
            let direction_lanes = load_vec(e, direction.addr());
            let product: Vec4 = std::array::from_fn(|lane| direction_lanes[lane] * vertex[lane]);
            let dot = product[2] + (product[1] + product[0]);
            if best < dot {
                best = x87_quiet(dot);
                copy_vec(e, scratch.addr(), out.addr());
                best_index = index as u32;
            }
        });
        index += 1;
    }
    tag_vertex(e, out.addr(), best_index);
}

// Typed from 00d5e3c0
pub fn aabb_merges_the_childrens_boxes(
    e: &mut Engine,
    this: Ptr<ConvexListShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    if e.get(this, ConvexListShape::use_stored_bounds) != 0 {
        let radius = e.get(this, ConvexListShape::radius);
        let grown = x87_quiet(crate::native::to_float(radius as f64 + tolerance as f64));
        typed_call!(
            FAMILY,
            0x00d2_6230,
            crate::havok::bounds::calc_aabb(
                e,
                transform,
                Ptr::new(this.addr() + STORED_BOUNDS_A),
                Ptr::new(this.addr() + STORED_BOUNDS_B),
                grown,
                out
            )
        );
        return;
    }
    let first = child(e, this, 0);
    let quiet_tolerance = x87_quiet(tolerance);
    e.vcall(
        first,
        SLOT_GET_AABB,
        &args![transform, quiet_tolerance, out],
    );
    let mut index = 1i32;
    while e.get(this, ConvexListShape::child_count) > index {
        let target = child(e, this, index as u32);
        e.with_stack(0x20, |e, scratch| {
            e.vcall(
                target,
                SLOT_GET_AABB,
                &args![transform, quiet_tolerance, scratch],
            );
            let low = load_vec(e, out.addr());
            let scratch_low = load_vec(e, scratch.addr());
            let merged_low: Vec4 = std::array::from_fn(|lane| {
                if low[lane] < scratch_low[lane] {
                    low[lane]
                } else {
                    scratch_low[lane]
                }
            });
            store_vec(e, out.addr(), merged_low);
            let high = load_vec(e, out.addr() + 0x10);
            let scratch_high = load_vec(e, scratch.addr() + 0x10);
            let merged_high: Vec4 = std::array::from_fn(|lane| {
                if high[lane] > scratch_high[lane] {
                    high[lane]
                } else {
                    scratch_high[lane]
                }
            });
            store_vec(e, out.addr() + 0x10, merged_high);
        });
        index += 1;
    }
}
