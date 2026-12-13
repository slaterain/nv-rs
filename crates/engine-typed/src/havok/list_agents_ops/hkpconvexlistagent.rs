use crate::havok::FAMILY;
use crate::havok::{quiet, quiet_bits};
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const CONVEX_LIST_FACTORY_VTABLE: u32 = 0x010c_ec68;
const GSKF_AGENT_VTABLE: u32 = 0x010c_eb94;
fn allocate_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let heap = e.mem.u32(router + 0x10);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_GSK_STEP: u32 = 0x010c_eca0;
const LABEL_PROCESS: u32 = 0x010c_eb84;
const LABEL_PROCESS_DETAIL: u32 = 0x010c_eb7c;
const LABEL_STREAM: u32 = 0x010c_eb70;
const PREDICTIVE_FRAME_VTABLE: u32 = 0x010c_eb44;
fn gsk_mode(e: &Engine, this: u32) -> bool {
    e.mem.u8(this + 0x84) != 0
}
fn monitor_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
fn monitor_start_record(e: &mut Engine, first: u32, second: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &args![index]).u32()
}
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const SIMPLE_AGENT_VTABLE: u32 = 0x010c_e8b0;
// Typed from 00d33dd0
pub fn create_convex_list_agent(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    let (a1, a2, a3) = (first.addr(), second.addr(), third.addr());
    if fourth == 0 {
        let block = allocate_block(e, 0x38);
        return typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a1, a2, a3, 0u32));
    }
    let owner = e.mem.u32(a3 + 0x10);
    match e.vcall(owner, 0xc, &args![a1, a2, a3]).u32() {
        0 => {
            let block = allocate_block(e, 0x90);
            typed_call!(
                FAMILY,
                0x00d3_3940,
                crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_ctor(
                    e,
                    Ptr::new(block),
                    second,
                    first,
                    third,
                    fourth
                )
            );
            e.mem.set_u32(block, CONVEX_LIST_FACTORY_VTABLE);
            Ptr::new(block)
        }
        1 => {
            let block = allocate_block(e, 0x38);
            typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a1, a2, a3, fourth))
        }
        2 => {
            let block = allocate_block(e, 0x80);
            typed_call!(
                FAMILY,
                0x00da_cbd0,
                crate::havok::dispatch_ops::hkpgskfagent::hkp_gskf_agent_construct(
                    e,
                    Ptr::new(block),
                    a1,
                    a2,
                    fourth
                )
            );
            e.mem.set_u32(block, GSKF_AGENT_VTABLE);
            Ptr::new(block)
        }
        _ => Ptr::new(0),
    }
}

// Typed from 00d33f40
pub fn hkp_convex_list_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    info: Ptr,
    result: Ptr,
) {
    let (this, a, b, info, result) = (
        this.addr(),
        body_a.addr(),
        body_b.addr(),
        info.addr(),
        result.addr(),
    );
    monitor_start_record(e, LABEL_PROCESS, LABEL_PROCESS_DETAIL);
    // The exe's frame is 0x1194 bytes; `f` is its lowest address.
    e.with_stack(0x1200, |e, frame| {
        let f = frame.addr();
        let transform_a = e.mem.u32(a + 8);
        let transform_b = e.mem.u32(b + 8);
        let collidable_b = e.mem.u32(b);
        let scale = quiet(e.mem.f32(info + 0x58));
        let scaled_a = crate::native::to_float(f64::from(e.mem.f32(transform_a + 0x5c)) * f64::from(scale));
        let scaled_b = crate::native::to_float(f64::from(scale) * f64::from(e.mem.f32(transform_b + 0x5c)));
        let mut relative = [0.0f32; 4];
        for (lane, slot) in relative.iter_mut().take(3).enumerate() {
            let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
            let toward_b =
                e.mem.f32(transform_b + 0x50 + offset) - e.mem.f32(transform_b + 0x40 + offset);
            let toward_a =
                e.mem.f32(transform_a + 0x40 + offset) - e.mem.f32(transform_a + 0x50 + offset);
            *slot = toward_b * scaled_b + toward_a * scaled_a;
        }
        let damping_a = f64::from(e.mem.f32(transform_a + 0x9c))
            * f64::from(scaled_a)
            * f64::from(e.mem.f32(transform_a + 0xa0));
        let damping_b = f64::from(e.mem.f32(transform_b + 0x9c))
            * f64::from(scaled_b)
            * f64::from(e.mem.f32(transform_b + 0xa0));
        relative[3] = crate::native::to_float(damping_a + damping_b);
        typed_call!(FAMILY,0x00d3_3670, crate::havok::object_ops::support_92_skips_the_copy_without_a_buffer::copies_the_record(e, Ptr::new(f + 0x114), Ptr::new(result)));

        let mut step = if gsk_mode(e, this) {
            ProcessStep::Distance
        } else {
            ProcessStep::Head
        };
        loop {
            match step {
                ProcessStep::Head => {
                    monitor_record(e, LABEL_STREAM);
                    let countdown = e.mem.u16(this + 0x86);
                    e.mem.set_u16(this + 0x86, countdown.wrapping_sub(1));
                    if (countdown as i16) >= 0 {
                        step = ProcessStep::Machine;
                        continue;
                    }
                    e.mem.set_u16(this + 0x86, 0x19);
                    let transform_a = e.mem.u32(a + 8);
                    let transform_b = e.mem.u32(b + 8);
                    typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(f + 0xd4), Ptr::new(transform_a), Ptr::new(transform_b)));
                    let collidable_a = e.mem.u32(a);
                    e.mem.set_u32(f + 0x24, collidable_a);
                    e.mem.set_u32(f + 0x1c, f + 0xd4);
                    let collidable_now = e.mem.u32(b);
                    e.mem.set_u32(f + 0x28, collidable_now);
                    let reach = quiet_bits(e.mem.u32(info + 8));
                    e.mem.set_u32(f + 0x2c, reach);
                    e.mem.set_u32(f + 0x20, transform_a);
                    let found = typed_call!(FAMILY,0x00da_bca0, crate::havok::gsk::closest_point(e, Ptr::new(f + 0x1c), Ptr::new(this + 0xc), Ptr::new(this + 0x20), Ptr::new(f + 0xc4)));
                    if found == 0 {
                        let distance = quiet(e.mem.f32(this + 0x2c));
                        e.mem.set_f32(this + 0x3c, -distance);
                        step = ProcessStep::Machine;
                        continue;
                    }
                    let key = e.mem.u32(result + 4);
                    typed_call!(FAMILY,0x00d3_3850, crate::havok::agent_ops::hkpconvexlistagent::leaving_multi_contact_mode_clears_the_machine(e, Ptr::new(this), key));
                    let owner = e.mem.u32(this + 8);
                    typed_call!(FAMILY,0x00d3_3600, crate::havok::object_ops::support_92_skips_the_copy_without_a_buffer::skips_the_copy_without_a_buffer(e, Ptr::new(f + 0x114), a, b, Ptr::new(result), Ptr::new(owner)));
                    step = ProcessStep::Distance;
                }
                ProcessStep::Distance => {
                    let reach = e.mem.f32(info + 8);
                    let distance = e.mem.f32(this + 0x2c);
                    if reach < distance {
                        let normal = [0u32, 1, 2, 3].map(|lane| e.mem.f32(this + 0x20 + 4 * lane));
                        let product = [0usize, 1, 2].map(|lane| normal[lane] * relative[lane]);
                        let projection = (product[2] + relative[3]) + (product[1] + product[0]);
                        let remaining = crate::native::to_float(f64::from(distance) - f64::from(projection));
                        e.mem.set_f32(this + 0x2c, remaining);
                        if e.mem.f32(info + 8) < e.mem.f32(this + 0x2c) {
                            if e.mem.u8(this + 0x32) != 0 {
                                let owner = e.mem.u32(this + 8);
                                let key = e.mem.u32(result + 4);
                                typed_call!(FAMILY,0x00da_d640, crate::havok::manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(e, Ptr::new(this + 0x30), Ptr::new(owner), key));
                            }
                            step = ProcessStep::End;
                            continue;
                        }
                    }
                    step = ProcessStep::Gsk;
                }
                ProcessStep::Gsk => {
                    monitor_record(e, LABEL_GSK_STEP);
                    let saved_owner = e.mem.u32(this + 8);
                    e.mem.set_u16(f + 0x22, 1);
                    e.mem.set_u32(f + 0x28, saved_owner);
                    e.mem.set_u32(f + 0x24, 2);
                    e.mem.set_u32(f + 0x1c, PREDICTIVE_FRAME_VTABLE);
                    e.mem.set_u8(f + 0x2c, 0);
                    e.mem.set_u32(this + 8, f + 0x1c);
                    typed_call!(FAMILY,0x00d4_2020, crate::havok::predictive_contacts_ops::hkppredgskfagent::pred_gskf_agent_process_collision(e, Ptr::new(this), Ptr::new(a), Ptr::new(b), Ptr::new(info), Ptr::new(result)));
                    let restored = e.mem.u32(f + 0x28);
                    let predicted = e.mem.u8(f + 0x2c);
                    e.mem.set_u32(this + 8, restored);
                    if predicted == 0 {
                        if e.mem.u8(this + 0x32) == 0 || e.mem.u8(this + 0x85) != 0 {
                            step = ProcessStep::End;
                            continue;
                        }
                        let mut root_b = b;
                        while e.mem.u32(root_b + 0xc) != 0 {
                            root_b = e.mem.u32(root_b + 0xc);
                        }
                        let value_b = quiet(e.mem.f32(root_b + 0x4c));
                        let mut root_a = a;
                        while e.mem.u32(root_a + 0xc) != 0 {
                            root_a = e.mem.u32(root_a + 0xc);
                        }
                        let value_a = quiet(e.mem.f32(root_a + 0x4c));
                        let smaller = if value_b > value_a { value_a } else { value_b };
                        let twice = crate::native::to_float(f64::from(smaller) + f64::from(smaller));
                        let distance = e.mem.f32(this + 0x2c);
                        if (-twice).partial_cmp(&distance) != Some(Ordering::Greater) {
                            step = ProcessStep::End;
                            continue;
                        }
                    }
                    typed_call!(FAMILY,0x00d3_3600, crate::havok::object_ops::support_92_skips_the_copy_without_a_buffer::skips_the_copy_without_a_buffer(e, Ptr::new(f + 0x114), a, b, Ptr::new(result), Ptr::new(restored)));
                    let key = e.mem.u32(result + 4);
                    typed_call!(FAMILY,0x00d3_3ef0, crate::havok::agent_ops::hkpconvexlistagent::re_entering_multi_contact_mode_resets_the_machine(e, Ptr::new(this), key));
                    step = ProcessStep::Head;
                }
                ProcessStep::Machine => {
                    let squares = [0usize, 1, 2].map(|lane| relative[lane] * relative[lane]);
                    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
                    let travelled = quiet(e.mem.f32(this + 0x3c));
                    e.mem.set_u32(f + 0x4c, 0);
                    let reduced = crate::native::to_float(f64::from(travelled) - f64::from(length));
                    e.mem.set_f32(this + 0x3c, reduced);
                    let owner = e.mem.u32(this + 8);
                    e.mem.set_u32(f + 0x54, owner);
                    e.mem.set_u32(f + 0x44, a);
                    e.mem.set_u32(f + 0x48, b);
                    e.mem.set_u32(f + 0x50, info);
                    for (lane, value) in relative.iter().enumerate() {
                        e.mem.set_f32(f + 0xb4 + 4 * u32::try_from(lane).expect("index fits in a game word"), *value);
                    }
                    let transform_a = e.mem.u32(a + 8);
                    let transform_b = e.mem.u32(b + 8);
                    typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(f + 0x64), Ptr::new(transform_a), Ptr::new(transform_b)));
                    let count = e.mem.i32(collidable_b + 0x48);
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let indices = e.mem.u32(router);
                    let reserved =
                        ((count as u32).wrapping_mul(4).wrapping_add(0x83)) & 0xffff_ff80;
                    e.mem.set_u32(router, reserved.wrapping_add(indices));
                    for index in 0..count.max(0) {
                        e.mem
                            .set_u32(indices.wrapping_add(4 * index as u32), index as u32);
                    }
                    e.mem.set_u32(
                        indices.wrapping_add((count as u32).wrapping_mul(4)),
                        0xffff_ffff,
                    );
                    typed_call!(FAMILY,0x00da_4aa0, crate::havok::agent_tracks_ops::hkpagent1nmachineprocess::hk_agent1n_machine_process(e, Ptr::new(this + 0x30), Ptr::new(f + 0x44), Ptr::new(collidable_b + 0x14), Ptr::new(indices), Ptr::new(result)));
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    e.mem.set_u32(router, indices);
                    step = ProcessStep::End;
                }
                ProcessStep::End => break,
            }
        }
    });
    e.mem.set_u8(this + 0x85, 1);
    monitor_record(e, LABEL_END);
}

// Typed from 00d343f0
pub fn create_symmetric_list_agent(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    let (a1, a2, a3) = (first.addr(), second.addr(), third.addr());
    if fourth == 0 {
        let block = allocate_block(e, 0x38);
        typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a2, a1, a3, 0u32));
        e.mem.set_u32(block, SIMPLE_AGENT_VTABLE);
        return Ptr::new(block);
    }
    let owner = e.mem.u32(a3 + 0x10);
    match e.vcall(owner, 0xc, &args![a2, a1, a3]).u32() {
        0 => {
            let block = allocate_block(e, 0x90);
            typed_call!(
                FAMILY,
                0x00d3_3940,
                crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_ctor(
                    e,
                    Ptr::new(block),
                    first,
                    second,
                    third,
                    fourth
                )
            )
        }
        1 => {
            let block = allocate_block(e, 0x38);
            typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a2, a1, a3, fourth));
            e.mem.set_u32(block, SIMPLE_AGENT_VTABLE);
            Ptr::new(block)
        }
        2 => {
            let block = allocate_block(e, 0x80);
            typed_call!(
                FAMILY,
                0x00da_cbd0,
                crate::havok::dispatch_ops::hkpgskfagent::hkp_gskf_agent_construct(
                    e,
                    Ptr::new(block),
                    a1,
                    a2,
                    fourth
                )
            );
            e.mem.set_u32(block, GSKF_AGENT_VTABLE);
            Ptr::new(block)
        }
        _ => Ptr::new(0),
    }
}

// Typed from 00d34510
pub fn select_list_agent_twice(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    let (a1, a2, a3) = (first.addr(), second.addr(), third.addr());
    if fourth == 0 {
        let block = allocate_block(e, 0x38);
        return typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a1, a2, a3, 0u32));
    }
    let owner = e.mem.u32(a3 + 0x10);
    match e.vcall(owner, 0xc, &args![a1, a2, a3]).u32() {
        0 => {
            let block = allocate_block(e, 0x90);
            typed_call!(
                FAMILY,
                0x00d3_3940,
                crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_ctor(
                    e,
                    Ptr::new(block),
                    second,
                    first,
                    third,
                    fourth
                )
            );
            e.mem.set_u32(block, CONVEX_LIST_FACTORY_VTABLE);
            Ptr::new(block)
        }
        1 => {
            let block = allocate_block(e, 0x38);
            typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a1, a2, a3, fourth))
        }
        2 => {
            let owner = e.mem.u32(a3 + 0x10);
            match e.vcall(owner, 0xc, &args![a2, a1, a3]).u32() {
                0 => {
                    let block = allocate_block(e, 0x90);
                    typed_call!(
                        FAMILY,
                        0x00d3_3940,
                        crate::havok::agent_ops::hkpconvexlistagent::hkp_convex_list_agent_ctor(
                            e,
                            Ptr::new(block),
                            first,
                            second,
                            third,
                            fourth
                        )
                    )
                }
                1 => {
                    let block = allocate_block(e, 0x38);
                    typed_call!(FAMILY,0x00d4_40f0, crate::havok::dispatch_ops::support_93_with_no_keys_returns_this_without_checking::with_no_keys_returns_this_without_checking(e, Ptr::new(block), a2, a1, a3, fourth));
                    e.mem.set_u32(block, SIMPLE_AGENT_VTABLE);
                    Ptr::new(block)
                }
                2 => {
                    let block = allocate_block(e, 0x80);
                    typed_call!(
                        FAMILY,
                        0x00da_cbd0,
                        crate::havok::dispatch_ops::hkpgskfagent::hkp_gskf_agent_construct(
                            e,
                            Ptr::new(block),
                            a1,
                            a2,
                            fourth
                        )
                    );
                    e.mem.set_u32(block, GSKF_AGENT_VTABLE);
                    Ptr::new(block)
                }
                _ => Ptr::new(0),
            }
        }
        _ => Ptr::new(0),
    }
}
#[derive(Clone, Copy)]
enum ProcessStep {
    /// The countdown and the GSK closest-point query (`00d3403f`).
    Head,
    /// The distance test (`00d34124`).
    Distance,
    /// The predictive GSK step (`00d34180`).
    Gsk,
    /// The 1-n machine pass (`00d342df`).
    Machine,
    /// The closing flag and timer record (`00d343a4`).
    End,
}
