use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn bv_agent_get_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
    second_slot: u32,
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
            e.vcall(second, second_slot, &args![body, body_b, input, output]);
        }
    });
    profile_record(e, LABEL_END);
}
const LABEL_BV_AGENT: u32 = 0x010c_f414;
const LABEL_CHECK_BV_SHAPE: u32 = 0x010c_f404;
const LABEL_CHILD: u32 = 0x010c_ec4c;
const LABEL_END: u32 = 0x0107_6f38;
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
fn set_cd_body(e: &mut Engine, body: u32, shape: u32, key: u32, motion: u32, parent: u32) {
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 4, key);
    e.mem.set_u32(body + 8, motion);
    e.mem.set_u32(body + 0xc, parent);
}
fn shape_type(e: &Engine, shape: u32) -> u32 {
    e.mem.u32(shape + 0xc)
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
fn static_get_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
    second_slot: u32,
) {
    profile_start_record(e, LABEL_BV_AGENT, LABEL_CHECK_BV_SHAPE);
    let shape = e.mem.u32(body_a.addr());
    let motion = e.mem.u32(body_a.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    e.with_stack(0x18, |e, frame| {
        let body = frame.addr();
        let collector = body + 0x10;
        let bv_shape = e.mem.u32(shape + 0x10);
        set_cd_body(e, body, bv_shape, 0xffff_ffff, motion, body_a.addr());
        let type_a = shape_type(e, bv_shape);
        let type_b = shape_type(e, shape_b);
        let function = static_function(e, input.addr(), type_a, type_b, 0x9a4);
        init_flag_collector(e, collector);
        e.call(function, &args![body, body_b, input, collector]);
        if flag_hit(e, collector) {
            profile_record(e, LABEL_CHILD);
            let child_shape = e.mem.u32(shape + 0x18);
            e.mem.set_u32(body, child_shape);
            e.mem.set_u32(body + 4, 0);
            let type_a = shape_type(e, child_shape);
            let function = static_function(e, input.addr(), type_a, type_b, second_slot);
            e.call(function, &args![body, body_b, input, output]);
        }
    });
    profile_record(e, LABEL_END);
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
const LARGE_FLOAT: u32 = 0x0104_da48;
// Typed from 00d452f0
pub fn hkp_bv_agent_remove_point(e: &mut Engine, this: Ptr, param: u32) {
    let second = e.mem.u32(this.addr() + 0x10);
    if second != 0 {
        e.vcall(second, 0x2c, &args![param]);
    }
}

// Typed from 00d45310
pub fn hkp_bv_agent_commit_potential(e: &mut Engine, this: Ptr, param: u32) {
    let second = e.mem.u32(this.addr() + 0x10);
    if second != 0 {
        e.vcall(second, 0x30, &args![param]);
    }
}

// Typed from 00d45330
pub fn hkp_bv_agent_create_zombie(e: &mut Engine, this: Ptr, param: u32) {
    let second = e.mem.u32(this.addr() + 0x10);
    if second != 0 {
        e.vcall(second, 0x34, &args![param]);
    }
}

// Typed from 00d45970
pub fn hkp_bv_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    bv_agent_get_points(e, this, body_a, body_b, input, output, 0x10);
}

// Typed from 00d45af0
pub fn static_point_queries_use_their_table_slots_1(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    static_get_points(e, body_a, body_b, input, output, 0x9a8);
}

// Typed from 00d45c50
pub fn hkp_bv_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    bv_agent_get_points(e, this, body_a, body_b, input, output, 0xc);
}

// Typed from 00d45dd0
pub fn static_point_queries_use_their_table_slots_2(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    static_get_points(e, body_a, body_b, input, output, 0x9a4);
}

// Typed from 00d461a0
pub fn hkp_symmetric_agent_linear_cast_bv_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d4_5c50,
            crate::havok::forward_ops::hkpbvagent::hkp_bv_agent_get_penetrations(
                e, this, body_b, body_a, input, flip
            )
        );
    });
}

// Typed from 00d461e0
pub fn hkp_symmetric_agent_linear_cast_bv_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d4_5970,
            crate::havok::forward_ops::hkpbvagent::hkp_bv_agent_get_closest_points(
                e, this, body_b, body_a, input, flip
            )
        );
    });
}
