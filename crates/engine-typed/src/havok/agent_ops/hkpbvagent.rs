use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn set_cd_body(e: &mut Engine, body: u32, shape: u32, key: u32, motion: u32, parent: u32) {
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 4, key);
    e.mem.set_u32(body + 8, motion);
    e.mem.set_u32(body + 0xc, parent);
}
const BV_AGENT_VTABLE: u32 = 0x010c_f3cc;
fn create_function(e: &Engine, input: u32, type_a: u32, type_b: u32) -> u32 {
    let dispatcher = e.mem.u32(input);
    let row = if e.mem.u32(input + 0x14) == 0 {
        0x1a0
    } else {
        0x5a0
    };
    let index = u32::from(
        e.mem.u8((type_a << 5)
            .wrapping_add(dispatcher.wrapping_add(row))
            .wrapping_add(type_b)),
    );
    e.mem.u32(
        dispatcher
            .wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(0x9a0),
    )
}
fn shape_type(e: &Engine, shape: u32) -> u32 {
    e.mem.u32(shape + 0xc)
}
fn allocate_agent_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(4),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
const LABEL_BV_AGENT: u32 = 0x010c_f414;
const LABEL_CHECK_BV_SHAPE: u32 = 0x010c_f404;
const LABEL_CHILD: u32 = 0x010c_ec4c;
const LABEL_END: u32 = 0x0107_6f38;
fn flag_hit(e: &Engine, collector: u32) -> bool {
    e.mem.u8(collector + 4) != 0
}
fn init_flag_collector(e: &mut Engine, collector: u32) {
    e.mem.set_u32(collector, FLAG_COLLECTOR_VTABLE);
    e.mem.set_u8(collector + 4, 0);
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const FLAG_COLLECTOR_VTABLE: u32 = 0x010c_ebd0;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn init_closest_contact_collector(e: &mut Engine, collector: u32) {
    let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
    e.mem.set_u32(collector, CLOSEST_CONTACT_COLLECTOR_VTABLE);
    e.mem.set_u32(collector + 4, large);
    e.mem.set_u8(collector + 8, 0);
    e.mem.set_u32(collector + 0x2c, large);
}
const CLOSEST_CONTACT_COLLECTOR_VTABLE: u32 = 0x010c_ebe0;
const LARGE_FLOAT: u32 = 0x0104_da48;
fn static_function(e: &Engine, input: u32, type_a: u32, type_b: u32, slot: u32) -> u32 {
    let dispatcher = e.mem.u32(input);
    let index = u32::from(
        e.mem.u8((type_a.wrapping_add(0xd) << 5)
            .wrapping_add(dispatcher)
            .wrapping_add(type_b)),
    );
    e.mem.u32(
        dispatcher
            .wrapping_add(index.wrapping_mul(0x14))
            .wrapping_add(slot),
    )
}
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
fn with_flip_body_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_BODY_COLLECTOR_VTABLE);
        e.mem.set_u8(flip + 4, 0);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}
const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
fn with_flip_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_COLLECTOR_VTABLE);
        let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        e.mem.set_u32(flip + 4, large);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}
const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
fn symmetric_linear_cast(
    e: &mut Engine,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
    perform_cast: impl FnOnce(&mut Engine, u32, u32, u32),
) {
    e.with_stack(0xc0, |e, frame| {
        let frame = frame.addr();
        let copy = frame;
        let first = frame + 0x70;
        let second = frame + 0x98;
        let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        let path = input.addr() + 0x50;

        let bytes = e.mem.bytes(input.addr(), 0x70);
        e.mem.write(copy, &bytes);
        for lane in 0..4u32 {
            let mask = e.mem.u32(NEGATE_ALL_MASK + 4 * lane);
            let value = e.mem.u32(path + 4 * lane) ^ mask;
            e.mem.set_u32(copy + 0x50 + 4 * lane, value);
        }

        e.mem.set_u32(first, FLIP_CAST_COLLECTOR_VTABLE);
        e.mem.set_u32(first + 4, large);
        for lane in 0..4u32 {
            let value = e.mem.u32(path + 4 * lane);
            e.mem.set_u32(first + 0x10 + 4 * lane, value);
        }
        e.mem.set_u32(first + 0x20, cast_collector);
        let second_argument = if start_collector != 0 {
            e.mem.set_u32(second, FLIP_CAST_COLLECTOR_VTABLE);
            e.mem.set_u32(second + 4, large);
            for lane in 0..4u32 {
                let value = e.mem.u32(path + 4 * lane);
                e.mem.set_u32(second + 0x10 + 4 * lane, value);
            }
            e.mem.set_u32(second + 0x20, start_collector);
            second
        } else {
            0
        };
        perform_cast(e, copy, first, second_argument);
    });
}
const FLIP_CAST_COLLECTOR_VTABLE: u32 = 0x010c_e80c;
const NEGATE_ALL_MASK: u32 = 0x010c_44d0;
fn symmetric_process_collision(
    e: &mut Engine,
    output: u32,
    process_contacts: impl FnOnce(&mut Engine),
) {
    let mut point = e.mem.u32(output);
    let old_time = e.mem.f32(output + 0x3030);
    process_contacts(e);
    while point < e.mem.u32(output) {
        let normal: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + 0x10 + offset));
        let position: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + offset));
        for lane in 0..4usize {
            e.mem.set_f32(
                point + 4 * u32::try_from(lane).expect("index fits in a game word"),
                normal[3] * normal[lane] + position[lane],
            );
        }
        negate_xyz(e, point + 0x10);
        point += 0x30;
    }
    let new_time = e.mem.f32(output + 0x3030);

    if old_time != new_time {
        negate_xyz(e, output + 0x3020);
        flip_toi_words(e, output + 0x3040);
    }
}
fn flip_toi_words(e: &mut Engine, base: u32) {
    let packed = e.mem.u8(base + 0xa);
    let swapped = (packed >> 4) | ((packed & 0xf) << 4);
    let old_9 = e.mem.u8(base + 9);
    e.mem.set_u8(base + 0xa, swapped);
    let old_8 = e.mem.u8(base + 8);
    e.mem.set_u8(base + 9, old_8);
    e.mem.set_u8(base + 8, old_9);
    let index = u32::from(old_9)
        .wrapping_add(u32::from(old_8))
        .wrapping_sub(1);
    let other_at = base.wrapping_add(index.wrapping_mul(2));
    let first = e.mem.u16(base);
    let other = e.mem.u16(other_at);
    e.mem.set_u16(base, other);
    e.mem.set_u16(other_at, first);
    if e.mem.u8(base + 8) & e.mem.u8(base + 9) == 2 {
        let at_2 = e.mem.u16(base + 2);
        let at_4 = e.mem.u16(base + 4);
        e.mem.set_u16(base + 2, at_4);
        e.mem.set_u16(base + 4, at_2);
    }
}
fn negate_xyz(e: &mut Engine, at: u32) {
    for lane in 0..4u32 {
        let mask = e.mem.u32(NEGATE_XYZ_MASK + 4 * lane);
        let value = e.mem.u32(at + 4 * lane) ^ mask;
        e.mem.set_u32(at + 4 * lane, value);
    }
}
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
// Typed from 00d45230
pub fn hkp_bv_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let first = e.mem.u32(this.addr() + 0xc);
    e.vcall(first, 0x1c, &args![param]);
    let second = e.mem.u32(this.addr() + 0x10);
    if second != 0 {
        e.vcall(second, 0x1c, &args![param]);
        e.mem.set_u32(this.addr() + 0x10, 0);
    }
    e.vcall(this.addr(), 0, &args![1u32]);
}

// Typed from 00d45270
pub fn hkp_bv_agent_invalidate_tim(e: &mut Engine, this: Ptr, param: u32) {
    let first = e.mem.u32(this.addr() + 0xc);
    e.vcall(first, 0x24, &args![param]);
    let second = e.mem.u32(this.addr() + 0x10);
    if second != 0 {
        e.vcall(second, 0x24, &args![param]);
    }
}

// Typed from 00d452a0
pub fn hkp_bv_agent_warp_time(e: &mut Engine, this: Ptr, old_time: f32, new_time: f32, third: u32) {
    let old_time = x87_quiet(old_time);
    let new_time = x87_quiet(new_time);
    let first = e.mem.u32(this.addr() + 0xc);
    e.vcall(first, 0x28, &args![old_time, new_time, third]);
    let second = e.mem.u32(this.addr() + 0x10);
    if second != 0 {
        e.vcall(second, 0x28, &args![old_time, new_time, third]);
    }
}

// Typed from 00d45350
pub fn hkp_bv_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x10, |e, body| {
        let body = body.addr();
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let first = e.mem.u32(this.addr() + 0xc);
        e.vcall(first, 0x20, &args![body, body_b, third, fourth]);
        let second = e.mem.u32(this.addr() + 0x10);
        if second != 0 {
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            e.vcall(second, 0x20, &args![body, body_b, third, fourth]);
        }
    });
}

// Typed from 00d453d0
pub fn constructor_makes_the_first_agent_for_the_bounding_volume(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), BV_AGENT_VTABLE);
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr() + 8, contact_mgr);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    let first = e.with_stack(0x10, |e, body| {
        let body = body.addr();
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let type_a = shape_type(e, bv_shape);
        let shape_b = e.mem.u32(body_b.addr());
        let type_b = shape_type(e, shape_b);
        let function = create_function(e, input.addr(), type_a, type_b);
        e.call(function, &args![body, body_b, input, contact_mgr])
            .u32()
    });
    e.mem.set_u32(this.addr() + 0xc, first);
    e.mem.set_u32(this.addr() + 0x10, 0);
    this
}

// Typed from 00d45480
pub fn allocates_the_agent_and_runs_the_constructor(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x14);
    typed_call!(FAMILY,0x00d4_53d0, crate::havok::agent_ops::hkpbvagent::constructor_makes_the_first_agent_for_the_bounding_volume(e, Ptr::new(agent), body_a, body_b, input, contact_mgr)).cast::<()>().addr()
}

// Typed from 00d454c0
pub fn hkp_bv_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x18, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        init_flag_collector(e, collector);
        let first = e.mem.u32(this.addr() + 0xc);
        e.vcall(first, 0xc, &args![body, body_b, input, collector]);
        if flag_hit(e, collector) {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            if e.mem.u32(this.addr() + 0x10) == 0 {
                let type_a = shape_type(e, child_shape);
                let shape_b = e.mem.u32(body_b.addr());
                let type_b = shape_type(e, shape_b);
                let function = create_function(e, input.addr(), type_a, type_b);
                let contact_mgr = e.mem.u32(this.addr() + 8);
                let second = e
                    .call(function, &args![body, body_b, input, contact_mgr])
                    .u32();
                e.mem.set_u32(this.addr() + 0x10, second);
            }
            let second = e.mem.u32(this.addr() + 0x10);
            e.vcall(second, 0x18, &args![body, body_b, input, output]);
        } else {
            let second = e.mem.u32(this.addr() + 0x10);
            if second != 0 {
                let owner = e.mem.u32(output.addr() + 4);
                e.vcall(second, 0x1c, &args![owner]);
                e.mem.set_u32(this.addr() + 0x10, 0);
            }
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45660
pub fn hkp_bv_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x40, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        init_closest_contact_collector(e, collector);
        let first = e.mem.u32(this.addr() + 0xc);
        e.vcall(
            first,
            0x14,
            &args![body, body_b, input, collector, collector],
        );
        if e.mem.u8(collector + 8) != 0 {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            if e.mem.u32(this.addr() + 0x10) == 0 {
                let shape_b = e.mem.u32(body_b.addr());
                let type_b = shape_type(e, shape_b);
                let type_a = shape_type(e, child_shape);
                let function = create_function(e, input.addr(), type_a, type_b);
                let contact_mgr = e.mem.u32(this.addr() + 8);
                let second = e
                    .call(function, &args![body, body_b, input, contact_mgr])
                    .u32();
                e.mem.set_u32(this.addr() + 0x10, second);
            }
            let second = e.mem.u32(this.addr() + 0x10);
            e.vcall(
                second,
                0x14,
                &args![body, body_b, input, cast_collector, start_collector],
            );
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45800
pub fn static_linear_cast_goes_through_the_static_table(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    e.with_stack(0x40, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let type_a = shape_type(e, bv_shape);
        let type_b = shape_type(e, shape_b);
        let function = static_function(e, input.addr(), type_a, type_b, 0x9ac);
        init_closest_contact_collector(e, collector);
        e.call(function, &args![body, body_b, input, collector, collector]);
        if e.mem.u8(collector + 8) != 0 {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            let type_a = shape_type(e, child_shape);
            let function = static_function(e, input.addr(), type_a, type_b, 0x9ac);
            e.call(
                function,
                &args![body, body_b, input, cast_collector, start_collector],
            );
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d45f30
pub fn exchanges_the_bodies_and_stores_the_flipped_vtable(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    let agent = allocate_agent_block(e, 0x14);
    typed_call!(FAMILY,0x00d4_53d0, crate::havok::agent_ops::hkpbvagent::constructor_makes_the_first_agent_for_the_bounding_volume(e, Ptr::new(agent), body_b, body_a, input, contact_mgr)).cast::<()>();
    e.mem.set_u32(agent, 0x010c_f428);
    agent
}

// Typed from 00d45f80
pub fn registration_hands_the_dispatcher_both_entries(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, flag_b, type_a, type_b) in [
            (
                [0x00d4_5f30, 0x00d4_6010, 0x00d4_6050, 0x00d4_6090],
                1u8,
                1u8,
                0xffff_ffffu32,
                0x1bu32,
            ),
            (
                [0x00d4_5480, 0x00d4_5dd0, 0x00d4_5af0, 0x00d4_5800],
                0,
                1,
                0x1b,
                0xffff_ffff,
            ),
        ] {
            for (index, word) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    entry + 4 * u32::try_from(index).expect("index fits in a game word"),
                    word,
                );
            }
            e.mem.set_u8(entry + 0x10, flag_a);
            e.mem.set_u8(entry + 0x11, flag_b);
            e.call(REGISTER_AGENT, &args![dispatcher, entry, type_a, type_b]);
        }
    });
}

// Typed from 00d46010
pub fn symmetric_get_penetrations_swaps_the_bodies_and_flips_the_collector(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        e.call(0x00d4_5dd0, &args![body_b, body_a, input, flip]);
    });
}

// Typed from 00d46050
pub fn symmetric_get_closest_points_swaps_the_bodies_and_flips_the_collector(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        e.call(0x00d4_5af0, &args![body_b, body_a, input, flip]);
    });
}

// Typed from 00d46090
pub fn symmetric_static_linear_cast_negates_the_path_and_wraps_both_collectors(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            typed_call!(FAMILY,0x00d4_5800, crate::havok::agent_ops::hkpbvagent::static_linear_cast_goes_through_the_static_table(e, body_b, body_a, Ptr::new(copy), first, second));
        },
    );
}

// Typed from 00d46180
pub fn hkp_symmetric_agent_linear_cast_bv_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    typed_call!(
        FAMILY,
        0x00d4_5350,
        crate::havok::agent_ops::hkpbvagent::hkp_bv_agent_update_shape_collection_filter(
            e, this, body_b, body_a, third, fourth
        )
    );
}

// Typed from 00d46220
pub fn hkp_symmetric_agent_linear_cast_bv_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let output = output.addr();
    symmetric_process_collision(e, output, |e| {
        typed_call!(
            FAMILY,
            0x00d4_54c0,
            crate::havok::agent_ops::hkpbvagent::hkp_bv_agent_process_collision(
                e,
                this,
                body_b,
                body_a,
                input,
                Ptr::new(output)
            )
        );
    });
}

// Typed from 00d46340
pub fn hkp_symmetric_agent_bv_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            typed_call!(
                FAMILY,
                0x00d4_5660,
                crate::havok::agent_ops::hkpbvagent::hkp_bv_agent_linear_cast(
                    e,
                    this,
                    body_b,
                    body_a,
                    Ptr::new(copy),
                    first,
                    second
                )
            );
        },
    );
}
