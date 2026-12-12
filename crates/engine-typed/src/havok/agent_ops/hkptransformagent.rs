use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHILD_AGENT_NAME: u32 = 0x010c_f270;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_TRANSFORM: u32 = 0x010c_f2b8;
fn set_cd_body(e: &mut Engine, body: u32, shape: u32, key: u32, motion: u32, parent: u32) {
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 4, key);
    e.mem.set_u32(body + 8, motion);
    e.mem.set_u32(body + 0xc, parent);
}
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
fn static_call(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, slot: u32, rest: &[u32]) {
    with_child_body(e, body_a, |e, body| {
        let child = e.mem.u32(body);
        let type_a = e.mem.u32(child + 0xc);
        let other_shape = e.mem.u32(body_b.addr());
        let type_b = e.mem.u32(other_shape + 0xc);
        let function = static_function(e, input.addr(), type_a, type_b, slot);
        let mut words = vec![body, body_b.addr(), input.addr()];
        words.extend_from_slice(rest);
        e.call(function, &words);
    });
}
fn with_child_body<R>(e: &mut Engine, body_a: Ptr, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0x50, |e, frame| {
        let body = frame.addr();
        let product = body + 0x10;
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(product),
                Ptr::new(motion),
                Ptr::new(shape + 0x30)
            )
        );
        let child = e.mem.u32(shape + 0x14);
        set_cd_body(e, body, child, 0, product, body_a.addr());
        f(e, body)
    })
}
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
const LARGE_FLOAT: u32 = 0x0104_da48;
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
// Typed from 00d429c0
pub fn hkp_transform_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let child = e.mem.u32(this.addr() + 0xc);
    e.vcall(child, 0x1c, &args![param]);
    e.vcall(this.addr(), 0, &args![1u32]);
}

// Typed from 00d429e0
pub fn hkp_transform_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_1: u32,
) {
    let child = e.mem.u32(this.addr() + 0xc);
    e.vcall(collector.addr(), 0xc, &args![CHILD_AGENT_NAME, child, 0u32]);
}

// Typed from 00d42a10
pub fn hkp_transform_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    old_time: f32,
    new_time: f32,
    third: u32,
) {
    let child = e.mem.u32(this.addr() + 0xc);
    e.vcall(
        child,
        0x28,
        &args![x87_quiet(old_time), x87_quiet(new_time), third],
    );
}

// Typed from 00d42b50
pub fn hkp_transform_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, LABEL_TRANSFORM);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    e.with_stack(0xe0, |e, frame| {
        let body = frame.addr() + 0x10;
        let state = frame.addr() + 0x24;
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(state),
                Ptr::new(motion),
                Ptr::new(shape + 0x30)
            )
        );
        let motion = e.mem.u32(body_a.addr() + 8);
        let low = e.mem.bytes(motion + 0x40, 0x10);
        e.mem.write(state + 0x40, &low);
        let high = e.mem.bytes(motion + 0x50, 0x10);
        e.mem.write(state + 0x50, &high);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(state + 0x60),
                Ptr::new(motion + 0x60),
                Ptr::new(shape + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(state + 0x70),
                Ptr::new(motion + 0x70),
                Ptr::new(shape + 0x20)
            )
        );
        let lanes = [0u32, 4, 8, 12];
        let load = |e: &Engine, address: u32| lanes.map(|lane| e.mem.f32(address + lane));
        let position = load(&*e, motion + 0x80);
        let translation = load(&*e, shape + 0x60);
        let (c0, c1, c2) = (
            load(&*e, shape + 0x30),
            load(&*e, shape + 0x40),
            load(&*e, shape + 0x50),
        );
        let difference = [0, 1, 2, 3].map(|lane| position[lane] - translation[lane]);
        let x_terms = [c0[0], c1[0], c2[0], c2[1]];
        let y_terms = [c0[1], c1[1], c2[1], c2[3]];
        let z_terms = [c0[2], c1[2], c2[2], c2[3]];
        for lane in 0..4 {
            let sum = difference[1] * y_terms[lane] + difference[0] * x_terms[lane];
            let value = sum + difference[2] * z_terms[lane];
            e.mem.set_f32(
                state + 0x80 + 4 * u32::try_from(lane).expect("index fits in a game word"),
                value,
            );
        }
        let last = e.mem.bytes(motion + 0x90, 0x10);
        e.mem.write(state + 0x90, &last);
        let end = x87_quiet(e.mem.f32(motion + 0xa0));
        e.mem.set_f32(state + 0xa0, end);
        let child_shape = e.mem.u32(shape + 0x14);
        set_cd_body(e, body, child_shape, 0, state, body_a.addr());
        let child = e.mem.u32(this.addr() + 0xc);
        e.vcall(child, 0x18, &args![body, body_b, input, output]);
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d42d60
pub fn static_linear_cast_passes_both_collectors(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    static_call(
        e,
        body_a,
        body_b,
        input,
        0x9ac,
        &[cast_collector, start_collector],
    );
}

// Typed from 00d42fc0
pub fn hkp_transform_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    with_child_body(e, body_a, |e, body| {
        let child = e.mem.u32(this.addr() + 0xc);
        e.vcall(child, 0x20, &args![body, body_b, third, fourth]);
    });
}

// Typed from 00d43370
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
            typed_call!(FAMILY,0x00d4_2d60, crate::havok::agent_ops::hkptransformagent::static_linear_cast_passes_both_collectors(e, body_b, body_a, Ptr::new(copy), first, second));
        },
    );
}

// Typed from 00d434e0
pub fn hkp_symmetric_agent_linear_cast_transform_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        typed_call!(
            FAMILY,
            0x00d4_2b50,
            crate::havok::agent_ops::hkptransformagent::hkp_transform_agent_process_collision(
                e, this, body_b, body_a, input, output
            )
        );
    });
}

// Typed from 00d43600
pub fn hkp_symmetric_agent_linear_cast_transform_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    typed_call!(FAMILY,0x00d4_2fc0, crate::havok::agent_ops::hkptransformagent::hkp_transform_agent_update_shape_collection_filter(e, this, body_b, body_a, third, fourth));
}

// Typed from 00d43620
pub fn hkp_symmetric_agent_transform_agent_linear_cast(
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
                0x00d4_2cf0,
                crate::havok::dispatch_ops::hkptransformagent::hkp_transform_agent_linear_cast(
                    e,
                    this,
                    body_b,
                    body_a.addr(),
                    copy,
                    first,
                    second
                )
            );
        },
    );
}
