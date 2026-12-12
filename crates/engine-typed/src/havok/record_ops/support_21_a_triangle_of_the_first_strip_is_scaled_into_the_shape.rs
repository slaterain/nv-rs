use super::layouts::TriStripsShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DATA_STRIP_COUNT: u32 = 0x44;
const DATA_STRIP_LENGTHS: u32 = 0x48;
const DATA_VERTICES: u32 = 0x20;
const GET_STRIP_LISTS: u32 = 0x00a7_5f10;
const VERTEX_SCALE: u32 = 0x0126_82c8;
// Typed from 00ca45b0
pub fn a_triangle_of_the_first_strip_is_scaled_into_the_shape(
    e: &mut Engine,
    this: Ptr<TriStripsShape>,
    key: u32,
    shape: Ptr,
) -> Ptr {
    let table = e.get(this, TriStripsShape::m_entries).addr();
    let data = e.mem.u32(table.wrapping_add((key >> 20).wrapping_mul(8)));
    let strip_count = e.mem.u16(data + DATA_STRIP_COUNT);
    let mut lists = e.call(GET_STRIP_LISTS, &args![data]).u32();
    let lengths = e.mem.u32(data + DATA_STRIP_LENGTHS);
    let vertices = e.mem.u32(data + DATA_VERTICES);

    let mut offset = key & 0xfffff;
    let mut strip: u16 = 0;
    if strip_count != 0 {
        loop {
            let length = u32::from(e.mem.u16(lengths.wrapping_add(u32::from(strip) * 2)));
            if offset < length.wrapping_sub(2) {
                break;
            }
            strip = strip.wrapping_add(1);
            offset = offset.wrapping_add(2u32.wrapping_sub(length));
            lists = lists.wrapping_add(length * 2);
            if strip >= strip_count {
                break;
            }
        }
    }

    let indices = lists.wrapping_add(offset.wrapping_mul(2));
    let first = e.mem.u16(indices);
    let second = e.mem.u16(indices.wrapping_add(2));
    let third = e.mem.u16(indices.wrapping_add(4));
    if first == second || first == third || second == third {
        return Ptr::NULL;
    }
    let corners = [first, second, third].map(|index| vertices.wrapping_add(u32::from(index) * 12));

    let triangle: Ptr = if shape.is_null() {
        Ptr::NULL
    } else {
        let radius = x87_quiet(e.get(this, TriStripsShape::m_radius));
        typed_call!(
            FAMILY,
            0x00ca_39a0,
            crate::havok::shapes::triangle_construct(e, shape, radius)
        )
    };

    // The `float` scale is on the x87 stack: each product is formed in extended precision and
    // rounded once on the store, then the SSE multiply by the +0x70 vector rounds again.
    let scale: f32 = e.global(VERTEX_SCALE);
    let factors = [
        e.get(this, TriStripsShape::m_scale_x),
        e.get(this, TriStripsShape::m_scale_y),
        e.get(this, TriStripsShape::m_scale_z),
        e.get(this, TriStripsShape::m_scale_w),
    ];
    for (n, corner) in corners.into_iter().enumerate() {
        let target = triangle
            .addr()
            .wrapping_add(0x20 + 0x10 * u32::try_from(n).expect("index fits in a game word"));
        for (lane, factor) in factors.iter().take(3).enumerate() {
            let coordinate = e
                .mem
                .f32(corner + 4 * u32::try_from(lane).expect("index fits in a game word"));
            let scaled = crate::native::to_float(coordinate as f64 * scale as f64);
            e.mem.set_f32(
                target + 4 * u32::try_from(lane).expect("index fits in a game word"),
                scaled * factor,
            );
        }
        e.mem.set_f32(target + 12, 0.0f32 * factors[3]);
    }
    triangle
}

// Typed from 00ca4780
pub fn the_second_word_of_the_record_is_picked_by_the_top_bits(
    e: &mut Engine,
    this: Ptr<TriStripsShape>,
    key: u32,
) -> u32 {
    let table = e.get(this, TriStripsShape::m_entries).addr();
    e.mem.u32(
        table
            .wrapping_add(4)
            .wrapping_add((key >> 20).wrapping_mul(8)),
    )
}
