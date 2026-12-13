use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHAIN_JACOBIAN: u32 = 0x00dd_0ad0;
fn transform_point(e: &Engine, v: Vec4, matrix: u32) -> Vec4 {
    let row = |index: u32| load_vec(e, matrix + 0x10 * index);
    let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
    std::array::from_fn(|lane| (v[1] * r1[lane] + v[0] * r0[lane]) + (v[2] * r2[lane] + r3[lane]))
}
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
// Typed from 00d53e80
pub fn hkp_ball_socket_chain_data_build_jacobian(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let this = this.addr();
    let (input, output) = (input.addr(), output.addr());
    e.with_stack(0x160, |e, frame| {
        let f = frame.addr();
        // Frame offsets (from the aligned frame base): `+0x0C` the output cursor, `+0x10` the
        // link index, `+0x14` the byte offset into the pivot array, `+0x18` and `+0x1C` the
        // current body's offset and pointer, `+0x20` the chain instance, `+0x24` the copy of
        // the input (0x80 bytes), `+0xA4` and `+0xB4` the two transformed pivots, `+0xC4` the
        // index array (data, size, capacity word, then 32 inline words from `+0xD0`).
        let copy = f + 0x24;
        let pivots = [f + 0xb4, f + 0xa4];
        let index_array = f + 0xc4;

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
        e.mem.set_u32(f + 0x20, instance);
        e.mem.set_u32(index_array, f + 0xd0);
        let instance_body = e.mem.u32(instance + 0x14);
        let link_count = e.mem.u32(instance + 0x3c);
        let bodies = e.mem.u32(instance + 0x38);
        let first_body = e.mem.u32(bodies);
        let base = chain_origin.wrapping_sub(e.mem.u32(instance_body + 0xa4));
        let first_offset = e.mem.u32(first_body + 0xa4).wrapping_add(base);
        e.mem.set_f32(copy + 0x24, 1.0);
        e.mem.set_u32(copy + 0x34, first_offset);
        let first_relative = first_offset.wrapping_sub(base);
        e.mem.set_u32(f + 0xd0, first_relative);
        let output_start = e.mem.u32(output);
        e.mem.set_u32(copy + 0x3c, first_body.wrapping_add(0xf0));
        let input_word_two = e.mem.u32(copy + 8);
        let links = link_count.wrapping_sub(1) as i32;
        e.mem.set_u32(index_array + 4, 1);
        e.mem.set_u32(copy + 0x20, input_word_two);
        let cursor = typed_call!(FAMILY,0x00dd_13c0, crate::havok::fields::object_offset_pointer_ov4(e, output_start));
        e.mem.set_u32(f + 0x0c, cursor);
        e.mem.set_u32(f + 0x10, 0);
        if links > 0 {
            e.mem.set_u32(f + 0x14, 0);
            loop {
                let index = e.mem.u32(f + 0x10);
                let previous_offset = e.mem.u32(copy + 0x34);
                let previous_matrix = e.mem.u32(copy + 0x3c);
                e.mem.set_u32(copy + 0x30, previous_offset);
                e.mem.set_u32(copy + 0x38, previous_matrix);
                let body_list = e.mem.u32(e.mem.u32(f + 0x20) + 0x38);
                let body = e.mem.u32(body_list + index * 4 + 4);
                e.mem.set_u32(f + 0x1c, body);
                let relative = e.mem.u32(body + 0xa4);
                e.mem.set_u32(copy + 0x34, relative.wrapping_add(base));
                e.mem.set_u32(f + 0x18, relative);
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
                let pairs = e.mem.u32(this + 0x18);
                let pair = e.mem.u32(f + 0x14).wrapping_add(pairs);
                let matrix = body.wrapping_add(0xf0);
                e.mem.set_u32(copy + 0x3c, matrix);
                let local = load_vec(e, pair);
                let moved = transform_point(e, local, previous_matrix);
                store_vec(e, f + 0xb4, moved);
                let local = load_vec(e, pair + 0x10);
                let moved = transform_point(e, local, matrix);
                store_vec(e, f + 0xa4, moved);
                typed_call!(FAMILY,0x00dc_ee70, crate::havok::registry::hk_load_velocity_accumulators(e, copy));
                let setting = x87_quiet_bits(e.mem.u32(this + 0x30));
                let cursor = e.mem.u32(f + 0x0c);
                typed_call!(FAMILY,0x00dc_fc00, crate::havok::collection_ops::hkp1dbilateralconstraintbuildjacobian::hk_stabilized_ball_socket_constraint_build_jacobian_no_schema(e, pivots[0], pivots[1], f32::from_bits(setting), copy, cursor));
                let index = e.mem.u32(f + 0x10);
                e.mem.set_u32(f + 0x0c, cursor.wrapping_add(0x90));
                let offset = e.mem.u32(f + 0x14);
                e.mem.set_u32(f + 0x14, offset.wrapping_add(0x20));
                e.mem.set_u32(f + 0x10, index.wrapping_add(1));
                if index.wrapping_add(1) as i32 >= links {
                    break;
                }
            }
        }
        let setting_2c = x87_quiet_bits(e.mem.u32(this + 0x2c));
        let setting_28 = x87_quiet_bits(e.mem.u32(this + 0x28));
        let setting_24 = x87_quiet_bits(e.mem.u32(this + 0x24));
        let data = e.mem.u32(index_array);
        let cursor = e.mem.u32(f + 0x0c);
        e.call(
            CHAIN_JACOBIAN,
            &args![
                links as u32,
                setting_24,
                setting_28,
                setting_2c,
                data,
                base,
                cursor,
                input,
                output
            ],
        );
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
