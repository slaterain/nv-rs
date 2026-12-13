use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const COINCIDENT_DIRECTION: u32 = 0x0126_8370;
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
// Typed from 00e3b0f0
pub fn hkp_stiff_spring_chain_data_build_jacobian(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let this = this.addr();
    let (input, output) = (input.addr(), output.addr());
    e.with_stack(0x1c0, |e, frame| {
        let f = frame.addr();
        // Frame offsets: `+0x30` the three vectors handed to the link jacobian (the two world
        // points and the direction), `+0x60` the copy of the input (0x80 bytes), `+0x110` the
        // index array (data, size, capacity word, then 32 inline words from `+0x11C`).
        let points = f + 0x30;
        let copy = f + 0x60;
        let index_array = f + 0x110;

        let prepare_words = e.mem.u32(input + 0x64);
        typed_call!(FAMILY,0x00d6_f2b0, crate::havok::sweep_ops::hkpbuildjacobianfromatoms::both_header_records_hold_the_ids_the_value_and_the_flag(e, Ptr::new(input), Ptr::new(output), f32::from_bits(prepare_words), 8u8));
        e.mem.set_u32(index_array + 4, 0);
        let input_bytes = e.mem.bytes(input, 0x80);
        e.mem.write(copy, &input_bytes);
        let chain_origin = e.mem.u32(input + 0x30);
        e.mem.set_u32(copy + 0x60, 0);
        e.mem.set_u32(copy + 0x64, 0);
        let instance = e.mem.u32(input + 0x60);
        e.mem.set_u32(index_array + 8, 0x8000_0020);
        e.mem.set_u32(index_array, f + 0x11c);
        let instance_body = e.mem.u32(instance + 0x14);
        let link_count = e.mem.u32(instance + 0x3c);
        let bodies = e.mem.u32(instance + 0x38);
        let first_body = e.mem.u32(bodies);
        let base = chain_origin.wrapping_sub(e.mem.u32(instance_body + 0xa4));
        let first_offset = e.mem.u32(first_body + 0xa4).wrapping_add(base);
        e.mem.set_f32(copy + 0x24, 1.0);
        e.mem.set_u32(copy + 0x34, first_offset);
        let first_relative = first_offset.wrapping_sub(base);
        e.mem.set_u32(f + 0x11c, first_relative);
        let output_start = e.mem.u32(output);
        e.mem.set_u32(copy + 0x3c, first_body.wrapping_add(0xf0));
        let links = link_count.wrapping_sub(1) as i32;
        e.mem.set_u32(index_array + 4, 1);
        let input_word_two = e.mem.u32(copy + 8);
        e.mem.set_u32(copy + 0x20, input_word_two);
        let mut cursor = typed_call!(FAMILY,0x00dd_13b0, crate::havok::fields::object_offset_pointer_ov3(e, output_start));
        let mut link_offset = 0u32;
        for index in 0..links.max(0) as u32 {
            let previous_offset = e.mem.u32(copy + 0x34);
            let previous_matrix = e.mem.u32(copy + 0x3c);
            e.mem.set_u32(copy + 0x30, previous_offset);
            e.mem.set_u32(copy + 0x38, previous_matrix);
            let body_list = e.mem.u32(instance + 0x38);
            let body = e.mem.u32(body_list + index * 4 + 4);
            let relative = e.mem.u32(body + 0xa4);
            e.mem.set_u32(copy + 0x34, relative.wrapping_add(base));
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(index_array + 8) & 0x3fff_ffff;
            if e.mem.u32(index_array + 4) == capacity {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(index_array), 4u32 as i32));
            }
            let size = e.mem.u32(index_array + 4);
            let slot = e.mem.u32(index_array).wrapping_add(size.wrapping_mul(4));
            if slot != 0 {
                e.mem.set_u32(slot, relative);
            }
            e.mem.set_u32(index_array + 4, size.wrapping_add(1));
            let matrix = body.wrapping_add(0xf0);
            e.mem.set_u32(copy + 0x3c, matrix);
            let links_data = e.mem.u32(this + 0x18);
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(points), Ptr::new(previous_matrix), Ptr::new(links_data.wrapping_add(link_offset))));
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(points + 0x10), Ptr::new(matrix), Ptr::new(links_data.wrapping_add(link_offset).wrapping_add(0x10))));
            let delta = sub(load_vec(e, points), load_vec(e, points + 0x10));
            let squared = sum3(mul(delta, delta));
            let scale = inverse_length(e, squared);
            let length = x87_quiet(squared * scale);
            // The x87 compare against 0 jumps to the fallback unless the length is above 0.
            let length = if length > 0.0 {
                store_vec(e, points + 0x20, mul([scale; 4], delta));
                length
            } else {
                let direction = load_vec(e, COINCIDENT_DIRECTION);
                store_vec(e, points + 0x20, direction);
                0.0
            };
            typed_call!(FAMILY,0x00dc_ee70, crate::havok::registry::hk_load_velocity_accumulators(e, copy));
            let links_data = e.mem.u32(this + 0x18);
            let distance = x87_quiet(e.mem.f32(links_data.wrapping_add(link_offset) + 0x20));
            let remaining = crate::native::to_float(f64::from(distance) - f64::from(length));
            typed_call!(FAMILY,0x00dc_f720, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::scaled_records_agree_and_differ_in_the_header_and_cursor_ov3(e, points, copy, cursor, remaining));
            cursor = cursor.wrapping_add(0x30);
            link_offset = link_offset.wrapping_add(0x30);
        }
        let setting_2c = x87_quiet_bits(e.mem.u32(this + 0x2c));
        let setting_28 = x87_quiet_bits(e.mem.u32(this + 0x28));
        let setting_24 = x87_quiet_bits(e.mem.u32(this + 0x24));
        let data = e.mem.u32(index_array);
        typed_call!(FAMILY,0x00dd_1180, crate::havok::vector_ops::support_98_two_blocks_carry_the_coupling_into_the_second::a_record_is_built_with_its_header_copied_words_and_first_block(e, links as u32, f32::from_bits(setting_24), f32::from_bits(setting_28), f32::from_bits(setting_2c), data, base, cursor, input, output));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(index_array + 8);
        e.mem.set_u32(index_array + 4, 0);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(index_array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
    });
}
