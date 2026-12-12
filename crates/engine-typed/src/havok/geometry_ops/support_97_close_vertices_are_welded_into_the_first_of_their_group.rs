use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: u32 = 0x0101_1588;
fn ensure_capacity(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element_size: u32) {
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element_size as i32
            )
        );
    }
}
fn free_block(e: &mut Engine, allocator: u32, data: u32, bytes: u32) {
    e.vcall(allocator, 0x10, &args![data, bytes]);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}

fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
// Typed from 00da0f10
pub fn close_vertices_are_welded_into_the_first_of_their_group(
    e: &mut Engine,
    vertices: u32,
    unique: u32,
    remap: u32,
    tolerance: f32,
) {
    let count = e.mem.i32(vertices + 4);
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let allocator = router_allocator(e);
        ensure_capacity(e, allocator, remap, count, 4);
        e.mem.set_u32(remap + 4, count as u32);
        let records = count.wrapping_add(4);
        let allocator = router_allocator(e);
        let (block, capacity_word) = if records == 0 {
            (0, 0x8000_0000)
        } else {
            e.mem.set_u32(frame + 0x28, (records as u32) << 5);
            let block = e.vcall(allocator, 0xc, &args![frame + 0x28]).u32();
            let size = e.mem.i32(frame + 0x28);
            let slots = size.wrapping_add((size >> 31) & 0x1f) >> 5;
            (
                block,
                if slots == 0 {
                    0x8000_0000
                } else {
                    slots as u32
                },
            )
        };
        let half = store_float(rounded(x87_load32(tolerance.to_bits()) *  e.mem.f64(HALF)));
        let half_vector = [f32::from_bits(half); 4];
        let mut record = block;
        let mut offset = 0u32;
        for index in 0..count.max(0) as u32 {
            let data = e.mem.u32(vertices);
            let v = load_vec(e, data.wrapping_add(offset));
            store_vec(e, frame + 0x60, subps(v, half_vector));
            let again = load_vec(e, data.wrapping_add(offset));
            store_vec(e, frame + 0x70, addps(half_vector, again));
            typed_call!(FAMILY,0x00db_0060, crate::havok::sdk::support_98_box_corners_become_sortable_integers::box_corners_become_sortable_integers(e, record, frame + 0x60, index));
            record = record.wrapping_add(0x20);
            offset = offset.wrapping_add(0x10);
        }
        // The four sentinel records after the `count` real ones.
        let sentinels = block.wrapping_add((count as u32) << 5);
        e.mem.set_u32(frame + 0x60, 0xffff_ffff);
        for sentinel in 0..4u32 {
            for word in 0..8u32 {
                let value = e.mem.u32(frame + 0x60 + 4 * word);
                e.mem
                    .set_u32(sentinels.wrapping_add(0x20 * sentinel + 4 * word), value);
            }
        }
        typed_call!(FAMILY,0x00db_06c0, crate::havok::sdk::support_98_box_corners_become_sortable_integers::records_are_sorted_by_their_first_word_through_temporary_blocks(e, block, count as u32));
        let tolerance_squared = store_float(rounded(x87_load32(tolerance.to_bits()) *
            x87_load32(tolerance.to_bits())));
        e.mem.set_u32(frame + 0x60, tolerance_squared);
        for lane in 1..4u32 {
            e.mem.set_u32(frame + 0x60 + 4 * lane, 0);
        }
        if count > 0 {
            let mut pointer = block.wrapping_add(0xc);
            let mut remaining = count;
            let mut next_start = 1i32;
            loop {
                let index = e.mem.u32(pointer);
                if index != 0xffff_ffff {
                    let vertex_data = e.mem.u32(vertices);
                    let source = vertex_data.wrapping_add(index << 4);
                    for lane in 0..4u32 {
                        let word = e.mem.u32(source + 4 * lane);
                        e.mem.set_u32(frame + 0x40 + 4 * lane, word);
                    }
                    let remap_data = e.mem.u32(remap);
                    let position = e.mem.u32(unique + 4);
                    e.mem
                        .set_u32(remap_data.wrapping_add(index.wrapping_mul(4)), position);
                    let allocator = router_allocator(e);
                    let capacity = e.mem.u32(unique + 8) & 0x3fff_ffff;
                    if e.mem.u32(unique + 4) == capacity {
                        typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(unique), 0x10u32 as i32));
                    }
                    let slot = (e.mem.u32(unique + 4) << 4).wrapping_add(e.mem.u32(unique));
                    let vertex = load_vec(e, frame + 0x40);
                    store_vec(e, slot, vertex);
                    let size = e.mem.u32(unique + 4).wrapping_add(1);
                    e.mem.set_u32(unique + 4, size);
                    let mut other = next_start;
                    if other < count {
                        let squared_limit = e.mem.u32(frame + 0x60);
                        let mut candidate = pointer.wrapping_add(0x20);
                        loop {
                            let key = e.mem.u32(candidate.wrapping_sub(0xc));
                            if key > e.mem.u32(pointer + 4) {
                                break;
                            }
                            let other_index = e.mem.u32(candidate);
                            if other_index != 0xffff_ffff {
                                let vertex_data = e.mem.u32(vertices);
                                let near = vertex_data.wrapping_add(other_index << 4);
                                for lane in 0..4u32 {
                                    let word = e.mem.u32(near + 4 * lane);
                                    e.mem.set_u32(frame + 0x50 + 4 * lane, word);
                                }
                                let mine = load_vec(e, frame + 0x40);
                                let theirs = load_vec(e, frame + 0x50);
                                let difference = subps(mine, theirs);
                                let squares = mulps(difference, difference);
                                let part = addss(shufps(squares, squares, 0x55), squares);
                                let total = addss(shufps(squares, squares, 0xaa), part);
                                let distance = total[0].to_bits();
                                // `FCOMPP` of the squared limit against the squared distance:
                                // not merged when the limit is below it (or unordered).
                                let limit = x87_load32(squared_limit);
                                if fcom_status(limit, x87_load32(distance)) & 1 == 0 {
                                    let remap_data = e.mem.u32(remap);
                                    let kept =
                                        e.mem.u32(remap_data.wrapping_add(index.wrapping_mul(4)));
                                    e.mem.set_u32(
                                        remap_data.wrapping_add(other_index.wrapping_mul(4)),
                                        kept,
                                    );
                                    e.mem.set_u32(candidate, 0xffff_ffff);
                                }
                            }
                            other += 1;
                            candidate = candidate.wrapping_add(0x20);
                            if other >= count {
                                break;
                            }
                        }
                    }
                }
                next_start += 1;
                pointer = pointer.wrapping_add(0x20);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let allocator = router_allocator(e);
        if (capacity_word as i32) >= 0 {
            let bytes = (capacity_word & 0x3fff_ffff) << 5;
            free_block(e, allocator, block, bytes);
        }
    });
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
