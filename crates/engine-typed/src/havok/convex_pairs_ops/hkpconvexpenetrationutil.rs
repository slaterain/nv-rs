use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Lanes = [u32; 4];
const MULTI_RADIUS: u32 = 0x0101_41cc;
const MULTI_RADIUS_SQUARED: u32 = 0x010d_bb58;
const PAIR_SEARCH: u32 = 0x00e2_d6c0;
const RECORD_SIZE: u32 = 0x3000;
const SIGN_MASK: u32 = 0x010c_44d0;
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}
fn broadcast(lanes: Lanes, lane: usize) -> Lanes {
    [lanes[lane]; 4]
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
// Typed from 00dfaba0
pub fn hk_calc_multi_penetration_depth(
    e: &mut Engine,
    matrix: Ptr,
    reference: Ptr,
    shapes: Ptr,
    count: i32,
    transform: Ptr,
    outputs: Ptr,
) -> u32 {
    e.with_stack(0xa0, |e, frame| {
        let frame = frame.addr();
        let (matrix, reference, shapes, transform, outputs) = (
            matrix.addr(),
            reference.addr(),
            shapes.addr(),
            transform.addr(),
            outputs.addr(),
        );
        let mut count = count;
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let base = e.mem.u32(router);
        let area = (count.wrapping_mul(RECORD_SIZE as i32).wrapping_add(0x7f) as u32) & 0xffff_ff80;
        e.mem.set_u32(router, area.wrapping_add(base));
        let restore = |e: &mut Engine| {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.set_u32(router, base);
        };
        if count > 0 {
            let radius = crate::havok::quiet_bits(e.mem.u32(MULTI_RADIUS));
            let radius_squared = crate::havok::quiet_bits(e.mem.u32(MULTI_RADIUS_SQUARED));
            let output_offset = outputs.wrapping_sub(shapes);
            let mut record = base;
            let mut shape_cursor = shapes;
            let mut index = 0;
            loop {
                let shape = e.mem.u32(shape_cursor);
                e.mem.set_u32(record + 0x130, shape);
                let output = e.mem.u32(shape_cursor.wrapping_add(output_offset));
                e.mem.set_u32(record + 0x134, output);
                for row in 0..4 {
                    let lanes = load_lanes(e, transform + 0x10 * row);
                    store_lanes(e, record + 0x10 * row, lanes);
                }
                e.mem.set_u32(record + 0x50, radius_squared);
                e.mem.set_u32(record + 0x58, shape);
                e.mem.set_u32(record + 0x54, reference);
                e.mem.set_u32(record + 0x60, record + 0x70);
                e.mem.set_u32(record + 0x5c, 0);
                e.mem.set_u32(record + 0x6c, 0);
                e.mem.set_u32(record + 0x64, record + 0xb0);
                e.mem.set_u32(record + 0x68, record + 0xf0);
                store_lanes(e, record + 0x40, [radius; 4]);
                let settled = typed_call!(FAMILY,0x00df_9fe0, crate::havok::link_ops::support_102_more_than_four_points_end_the_round_with_status_three::more_than_four_points_end_the_round_with_status_three(e, Ptr::new(record), Ptr::new(frame + 0x70), Ptr::new(frame + 0x28)));
                if settled {
                    count -= 1;
                } else {
                    typed_call!(FAMILY,0x00df_af80, crate::havok::object_ops::support_102_fill_copies_the_columns_to_their_slots::fill_copies_the_columns_to_their_slots(e, Ptr::new(record + 0x140), Ptr::new(record + 0x70), Ptr::new(record + 0xb0), Ptr::new(record + 0xf0)));
                    record += RECORD_SIZE;
                }
                index += 1;
                shape_cursor = shape_cursor.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
        if count > 2 {
            count = 2;
        } else if count < 2 {
            restore(e);
            return 1;
        }
        e.mem.set_u32(frame + 0x28, 0);
        e.mem.set_u32(frame + 0x2c, 0);
        loop {
            e.call(
                PAIR_SEARCH,
                &args![
                    base + 0x140,
                    base + 0x140 + RECORD_SIZE,
                    frame + 0x40,
                    base + 0x2ff0,
                    base + 0x2ff0 + RECORD_SIZE
                ],
            );
            let mut undecided = false;
            let mut outcome = frame + 0x28;
            let mut header_count = base + 0x148;
            for _ in 0..count {
                let vertices = e.mem.i32(header_count);
                if e.mem.i32(outcome) != 2 && vertices >= 0x37 {
                    let state = header_count - 0x148;
                    let header = header_count - 8;
                    let vertex = header + 0x20 + ((vertices as u32) << 6);
                    e.mem.set_i32(header_count, vertices.wrapping_add(1));
                    e.mem.set_u32(vertex + 0x30, 0);
                    let direction = e.mem.u32(header_count + 0x2ea8);
                    typed_call!(FAMILY,0x00df_9b50, crate::havok::vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::the_support_point_of_the_difference_uses_both_shapes(e, Ptr::new(state), Ptr::new(direction), Ptr::new(vertex)));
                    let direction = e.mem.u32(header_count + 0x2ea8);
                    let decided = typed_call!(FAMILY,0x00df_9c90, crate::havok::vector_ops::support_102_the_support_point_of_the_difference_uses_both_shapes::expanding_stops_when_the_point_is_inside_the_tolerance(e, Ptr::new(state), Ptr::new(header), Ptr::new(direction), Ptr::new(vertex), Ptr::new(outcome)));
                    if decided == 1 {
                        if e.mem.i32(outcome) == 3 {
                            restore(e);
                            return 1;
                        }
                    } else {
                        undecided = true;
                    }
                }
                outcome += 4;
                header_count += RECORD_SIZE;
            }
            if !undecided {
                break;
            }
        }
        // The pair search's result vector, negated, rotated into every result record.
        let depth = crate::havok::quiet_bits(e.mem.u32(frame + 0x4c)) ^ 0x8000_0000;
        let mask = load_lanes(e, SIGN_MASK);
        let found = load_lanes(e, frame + 0x40);
        let vector: Lanes = std::array::from_fn(|lane| found[lane] ^ mask[lane]);
        let reference_float = crate::havok::quiet_bits(e.mem.u32(reference + 0x10));
        if count <= 0 {
            restore(e);
            return 0;
        }
        let offset = rounded(x87_load32(depth) -  x87_load32(reference_float));
        e.mem.set_f64(frame + 0x28, offset);
        let mut state_cursor = base + 0x134;
        for _ in 0..count {
            let state = state_cursor - 0x134;
            let direction = e.mem.u32(state_cursor + 0x2ebc);
            typed_call!(FAMILY,0x00df_9d90, crate::havok::sdk::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257::the_closest_face_is_found_without_walking(e, Ptr::new(state), Ptr::new(state_cursor + 0xc), Ptr::new(direction), Ptr::new(frame + 0x70)));
            let rows = [0, 0x10, 0x20, 0x30].map(|row| load_lanes(e, matrix + row));
            let output = e.mem.u32(state_cursor);
            let turned = lanes_op(
                lanes_op(
                    lanes_op(broadcast(vector, 1), rows[1], mul),
                    lanes_op(rows[0], broadcast(vector, 0), mul),
                    add_lanes,
                ),
                lanes_op(broadcast(vector, 2), rows[2], mul),
                add_lanes,
            );
            store_lanes(e, output + 0x10, turned);
            let contact = load_lanes(e, frame + 0x80);
            let shape = e.mem.u32(state_cursor - 4);
            let shape_float = crate::havok::quiet_bits(e.mem.u32(shape + 0x10));
            let lowered = rounded(e.mem.f64(frame + 0x28) -  x87_load32(shape_float));
            let sideways = lanes_op(
                lanes_op(broadcast(contact, 1), rows[1], mul),
                lanes_op(broadcast(contact, 0), rows[0], mul),
                add_lanes,
            );
            let forward = lanes_op(lanes_op(broadcast(contact, 2), rows[2], mul), rows[3], add_lanes);
            let point = lanes_op(sideways, forward, add_lanes);
            store_lanes(e, output, point);
            let output = e.mem.u32(state_cursor);
            e.mem.set_u32(output + 0x1c, crate::native::to_float(lowered).to_bits());
            state_cursor += RECORD_SIZE;
        }
        restore(e);
        0
    })
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
