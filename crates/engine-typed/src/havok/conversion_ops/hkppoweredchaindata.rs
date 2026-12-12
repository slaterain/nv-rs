use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const FRAME_DIFFERENCE: u32 = 0x94;
const FRAME_DIFFERENCE_B: u32 = 0x114;
const FRAME_INDEX_ARRAY: u32 = 0x1b4;
const FRAME_INDEX_STORAGE: u32 = 0x1c0;
const FRAME_INPUT_COPY: u32 = 0x134;
const FRAME_LENGTH_SQUARED: u32 = 0x50;
const FRAME_MOTOR_OUT: u32 = 0xfc;
const FRAME_MOTOR_QUERY: u32 = 0x6c;
const FRAME_MOTOR_TABLE: u32 = 0x68;
const FRAME_PERSISTED: u32 = 0x124;
const FRAME_PIVOT_A: u32 = 0x274;
const FRAME_PIVOT_B: u32 = 0x284;
const FRAME_PRODUCT_A: u32 = 0x244;
const FRAME_PRODUCT_B: u32 = 0x254;
const FRAME_PRODUCT_Q: u32 = 0x264;
const FRAME_QUATERNION_A: u32 = 0x34;
const FRAME_QUATERNION_B: u32 = 0x54;
const FRAME_ROTATION: u32 = 0xb4;
const FRAME_ROW_ARRAY: u32 = 0x294;
const FRAME_ROW_COPY: u32 = 0xa4;
const FRAME_ROW_STORAGE: u32 = 0x2a0;
const FRAME_SIZE: u32 = 0xb00;
const FRAME_SWAP: u32 = 0x84;
const MOTOR_BEGIN_JACOBIAN: u32 = 0x00d6_cd70;
const NEGATE_XYZ: u32 = 0x010c_4c00;
const STABILIZED_BALL_SOCKET: u32 = 0x00dc_fc00;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn copy_bits(e: &mut Engine, from: u32, to: u32) {
    let v = load_bits(e, from);
    store_bits(e, to, v);
}
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let value = x87_quiet(e.mem.f32(from));
    e.mem.set_f32(to, value);
}
fn push_index(e: &mut Engine, array: u32, word: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        e.mem.set_u32(slot, word);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = allocator(e);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & DONT_DEALLOCATE == 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn transform_point(e: &Engine, matrix: u32, point: Vec4) -> Vec4 {
    let rows: [Vec4; 4] = std::array::from_fn(|row| {
        load_vec(
            e,
            matrix + 0x10 * u32::try_from(row).expect("index fits in a game word"),
        )
    });
    let along = |lane: usize, row: Vec4| zip_with([point[lane]; 4], row, |a, b| a * b);
    let first = zip_with(along(1, rows[1]), along(0, rows[0]), |a, b| a + b);
    let second = zip_with(along(2, rows[2]), rows[3], |a, b| a + b);
    zip_with(first, second, |a, b| a + b)
}
const DONT_DEALLOCATE: u32 = 0x8000_0000;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00e3ba40
pub fn powered_chain_build_jacobian(e: &mut Engine, this: Ptr, input: u32, output: u32) {
    let data = this.addr();
    let record = e.mem.u32(input + 0x64);
    typed_call!(FAMILY,0x00d6_f2b0, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::both_header_records_hold_the_ids_the_value_and_the_flag(e, Ptr::new(input), Ptr::new(output), f32::from_bits(record), 8u8));
    e.with_stack(FRAME_SIZE, |e, frame| {
        let m = frame.addr();
        let copy = m + FRAME_INPUT_COPY;
        for word in 0..0x20 {
            let value = e.mem.u32(input + 4 * word);
            e.mem.set_u32(copy + 4 * word, value);
        }
        let chain = e.mem.u32(input + 0x60);
        let index_array = m + FRAME_INDEX_ARRAY;
        let row_array = m + FRAME_ROW_ARRAY;
        e.mem.set_u32(copy + 0x60, 0);
        e.mem.set_u32(copy + 0x64, 0);
        e.mem.set_u32(index_array, m + FRAME_INDEX_STORAGE);
        e.mem.set_u32(index_array + 4, 0);
        e.mem.set_u32(index_array + 8, 0x8000_0020);
        let first_body = e.mem.u32(chain + 0x14);
        let base = e
            .mem
            .u32(input + 0x30)
            .wrapping_sub(e.mem.u32(first_body + 0xa4));
        let links = e.mem.i32(chain + 0x3c).wrapping_sub(1);
        e.mem.set_u32(row_array, m + FRAME_ROW_STORAGE);
        e.mem.set_u32(row_array + 4, 0);
        e.mem.set_u32(row_array + 8, 0x8000_0020);
        let allocator = allocator(e);
        let capacity = (e.mem.u32(row_array + 8) & CAPACITY_MASK) as i32;
        if capacity < links {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if links < doubled { doubled } else { links };
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(row_array), wanted, 0x40u32 as i32));
        }
        e.mem.set_i32(row_array + 4, links);
        let bodies = e.mem.u32(chain + 0x38);
        let body = e.mem.u32(bodies);
        let body_word = e.mem.u32(body + 0xa4);
        e.mem.set_u32(copy + 0x34, body_word.wrapping_add(base));
        let slot = e
            .mem
            .u32(index_array)
            .wrapping_add(e.mem.u32(index_array + 4).wrapping_mul(4));
        if slot != 0 {
            e.mem.set_u32(slot, body_word);
        }
        let size = e.mem.u32(index_array + 4);
        e.mem.set_u32(index_array + 4, size.wrapping_add(1));
        e.mem.set_f32(copy + 0x24, 1.0);
        e.mem.set_u32(copy + 0x3c, body.wrapping_add(0xf0));
        let word = e.mem.u32(copy + 8);
        e.mem.set_u32(copy + 0x20, word);
        let mut ball_cursor = typed_call!(FAMILY,0x00dd_13d0, crate::havok::fields::object_offset_pointer_ov5(e, e.mem.u32(output)));
        let mut motor_cursor = typed_call!(FAMILY,0x00dd_13e0, crate::havok::scalar::indexed_record_offset(e, e.mem.u32(output), links as u32));
        let mut link_offset = 0u32;
        let mut pair_start = 0x18u32;
        for link in 0..links.max(0) as u32 {
            e.mem.set_u32(copy + 0x30, e.mem.u32(copy + 0x34));
            e.mem.set_u32(copy + 0x38, e.mem.u32(copy + 0x3c));
            let next_body = e.mem.u32(e.mem.u32(chain + 0x38) + 4 + 4 * link);
            let next_word = e.mem.u32(next_body + 0xa4);
            e.mem.set_u32(copy + 0x34, next_word.wrapping_add(base));
            push_index(e, index_array, next_word);
            e.mem.set_u32(copy + 0x3c, next_body.wrapping_add(0xf0));
            let entry = e.mem.u32(data + 0x18).wrapping_add(link_offset);
            let previous_matrix = e.mem.u32(copy + 0x38);
            let this_matrix = e.mem.u32(copy + 0x3c);
            let pivot_a = transform_point(e, previous_matrix, load_vec(e, entry));
            store_vec(e, m + FRAME_PIVOT_A, pivot_a);
            let pivot_b = transform_point(e, this_matrix, load_vec(e, entry + 0x10));
            store_vec(e, m + FRAME_PIVOT_B, pivot_b);
            typed_call!(FAMILY,0x00dc_ee70, crate::havok::registry::hk_load_velocity_accumulators(e, copy));
            let damping = x87_quiet(e.mem.f32(data + 0x3c));
            e.call(
                STABILIZED_BALL_SOCKET,
                &args![
                    m + FRAME_PIVOT_A,
                    m + FRAME_PIVOT_B,
                    damping,
                    copy,
                    ball_cursor
                ],
            );
            ball_cursor = ball_cursor.wrapping_add(0x90);
            let (quaternion_a, quaternion_b) = (m + FRAME_QUATERNION_A, m + FRAME_QUATERNION_B);
            typed_call!(FAMILY,0x00cb_26e0, crate::havok::link_ops::hkquaternion::hk_quaternion_set(e, Ptr::new(quaternion_a), Ptr::new(e.mem.u32(copy + 0x38))));
            typed_call!(FAMILY,0x00cb_26e0, crate::havok::link_ops::hkquaternion::hk_quaternion_set(e, Ptr::new(quaternion_b), Ptr::new(e.mem.u32(copy + 0x3c))));
            if e.mem.u8(entry + 0x4c) != 0 {
                copy_bits(e, quaternion_a, m + FRAME_SWAP);
                copy_bits(e, quaternion_b, quaternion_a);
                copy_bits(e, m + FRAME_SWAP, quaternion_b);
            }
            typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(m + FRAME_PRODUCT_Q), Ptr::new(quaternion_b), Ptr::new(entry + 0x30)));
            copy_bits(e, m + FRAME_PRODUCT_Q, quaternion_b);
            let cells = e.mem.u32(input + 0x64);
            let count = e.mem.u32(data + 0x1c);
            let cell = link
                .wrapping_add(count.wrapping_mul(3))
                .wrapping_mul(16)
                .wrapping_add(count.wrapping_add(3) & !3)
                .wrapping_add(cells);
            let persisted = m + FRAME_PERSISTED;
            copy_bits(e, cell, persisted);
            let squares = load_vec(e, persisted);
            let squares = zip_with(squares, squares, |a, b| a * b);
            let pairs = zip_with(shufps(squares, squares, 0x4e), squares, |a, b| a + b);
            let length = zip_with(shufps(pairs, pairs, 0xb1), pairs, |a, b| a + b)[0];
            e.mem.set_f32(m + FRAME_LENGTH_SQUARED, length);
            if e.mem.f32(m + FRAME_LENGTH_SQUARED) == 0.0 {
                copy_bits(e, entry + 0x20, persisted);
            }
            typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(m + FRAME_PRODUCT_A), Ptr::new(quaternion_a), Ptr::new(entry + 0x20)));
            typed_call!(FAMILY,0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(m + FRAME_PRODUCT_B), Ptr::new(quaternion_a), Ptr::new(persisted)));
            for lane in 0..4 {
                copy_float(e, entry + 0x20 + 4 * lane, cell + 4 * lane);
            }
            let (difference, difference_b) = (m + FRAME_DIFFERENCE, m + FRAME_DIFFERENCE_B);
            typed_call!(FAMILY,0x00e3_b680, crate::havok::dispatch_ops::hkppoweredchaindata::quaternion_difference_flips_when_the_dot_product_is_negative(e, m + FRAME_PRODUCT_A, quaternion_b, difference));
            typed_call!(FAMILY,0x00e3_b680, crate::havok::dispatch_ops::hkppoweredchaindata::quaternion_difference_flips_when_the_dot_product_is_negative(e, m + FRAME_PRODUCT_B, quaternion_b, difference_b));
            let first = zip_with(
                load_vec(e, difference),
                load_vec(e, difference_b),
                |a, b| a - b,
            );
            store_vec(e, difference, first);
            if e.mem.u8(entry + 0x4c) != 0 {
                let mask = load_bits(e, NEGATE_XYZ);
                let flip = |v: Vec4| -> [u32; 4] {
                    std::array::from_fn(|lane| v[lane].to_bits() ^ mask[lane])
                };
                let second = load_vec(e, difference_b);
                store_bits(e, difference, flip(first));
                store_bits(e, difference_b, flip(second));
            }
            let rotation = m + FRAME_ROTATION;
            typed_call!(FAMILY,0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, Ptr::new(rotation), Ptr::new(quaternion_b)));
            let mut row_bytes = link << 6;
            let mut motor_slot = link_offset.wrapping_add(0x40);
            let mut pair = pair_start;
            for axis in 0..3u32 {
                copy_bits(e, rotation + 0x10 * axis, m + FRAME_ROW_COPY);
                let argument = e.mem.u32(e.mem.u32(chain + 0x30) + 0x1c);
                let table = e.vcall(data, 0x28, &args![argument]).u32();
                e.mem.set_u32(m + FRAME_MOTOR_TABLE, table);
                let query = m + FRAME_MOTOR_QUERY;
                e.mem.set_f32(query + 8, 0.0);
                e.mem.set_f32(query + 0xc, 0.0);
                e.call(
                    MOTOR_BEGIN_JACOBIAN,
                    &args![m + FRAME_ROW_COPY, copy, motor_cursor, query],
                );
                copy_float(e, difference + 4 * axis, query + 0x10);
                copy_float(e, difference_b + 4 * axis, query + 0x14);
                e.mem.set_u32(query + 4, copy);
                let low = e.mem.u32(pair.wrapping_add(table));
                let high = e.mem.u32(pair.wrapping_add(table).wrapping_add(4));
                e.mem.set_u32(query + 8, low);
                e.mem.set_u32(query + 0xc, high);
                let motor = e.mem.u32(e.mem.u32(data + 0x18).wrapping_add(motor_slot));
                typed_call!(FAMILY,0x00dc_fff0, crate::havok::sdk::hkpmotorbuildjacobian::hk_calc_motor_data(e, Ptr::new(motor), Ptr::new(query), Ptr::new(m + FRAME_MOTOR_OUT)));
                let out: [f32; 6] =
                    std::array::from_fn(|i| e.mem.f32(m + FRAME_MOTOR_OUT + 4 * u32::try_from(i).expect("index fits in a game word")));
                let row = e.mem.u32(row_array).wrapping_add(row_bytes).wrapping_add(4);
                let first_out = e.mem.f32(copy + 4) * out[2];
                e.mem.set_f32(row, first_out);
                pair = pair.wrapping_add(8);
                motor_slot = motor_slot.wrapping_add(4);
                let second_out = out[3] * e.mem.f32(copy + 4);
                row_bytes = row_bytes.wrapping_add(0x14);
                e.mem.set_f32(row + 4, second_out);
                e.mem.set_f32(row + 8, x87_quiet(out[1]));
                e.mem.set_f32(row + 0xc, x87_quiet(out[4]));
                e.mem.set_f32(row + 0x10, x87_quiet(out[5]));
                motor_cursor = motor_cursor.wrapping_add(0x20);
                let last = e.mem.f32(copy + 8) * out[0];
                e.mem.set_f32(motor_cursor.wrapping_sub(4), last);
            }
            link_offset = link_offset.wrapping_add(0x50);
            pair_start = pair_start.wrapping_add(0x30);
        }
        let flags_base = e
            .mem
            .u32(e.mem.u32(chain + 0x30) + 0x1c)
            .wrapping_add(e.mem.u32(data + 0x1c).wrapping_mul(0x30));
        for link in 0..links.max(0) as u32 {
            let flag = e.mem.u8(flags_base.wrapping_add(link));
            let slot = e.mem.u32(row_array).wrapping_add(link.wrapping_mul(0x40));
            e.mem.set_u8(slot, flag);
        }
        let block = m + FRAME_ROTATION;
        e.mem.set_u32(block, links as u32);
        for word in 0..6 {
            copy_float(e, data + 0x24 + 4 * word, block + 4 + 4 * word);
        }
        let indices = e.mem.u32(index_array);
        e.mem.set_u32(block + 0x1c, indices);
        e.mem.set_u32(block + 0x20, base);
        let rows = e.mem.u32(row_array);
        e.mem.set_u32(block + 0x24, rows);
        e.mem.set_f32(block + 0x28, 0.0);
        e.mem.set_u32(block + 0x2c, flags_base);
        e.mem.set_u32(block + 0x30, motor_cursor);
        typed_call!(FAMILY,0x00df_21c0, crate::havok::agent_ops::support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction::a_chain_block_is_written_into_the_output_buffer(e, Ptr::new(block), input, Ptr::new(output)));
        release_array(e, row_array, 0x40);
        release_array(e, index_array, 4);
    });
}
