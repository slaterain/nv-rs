use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GSK_MANIFOLD_CLEANUP: u32 = 0x00da_d640;
const GSK_AGENT_UTIL_PROCESS_COLLISION_NO_TIM: u32 = 0x00db_4180;
const LABEL_GSK: u32 = 0x010c_eca0;
const LABEL_GSK_AGENT: u32 = 0x010d_525c;
const LABEL_TIM: u32 = 0x010c_eb7c;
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
const LABEL_END: u32 = 0x0107_6f38;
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
const GSK_MANIFOLD_REMOVE_POINT: u32 = 0x00da_e220;
// Typed from 00dacaf0
pub fn hkp_gskf_agent_cleanup(e: &mut Engine, this: Ptr, flag: u32) {
    let me = this.addr();
    let motion = e.mem.u32(me + 8);
    e.call(GSK_MANIFOLD_CLEANUP, &args![me + 0x30, motion, flag]);
    e.vcall(me, 0, &args![1u32]);
}

// Typed from 00dacc00
pub fn the_creation_function_builds_a_gskf_agent_or_a_base_agent(
    e: &mut Engine,
    first: u32,
    second: u32,
    _unused_1: u32,
    fourth: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if fourth != 0 {
        let agent = e.vcall(allocator, 4, &args![0x80u32]).u32();
        e.mem.set_u16(agent + 4, 0x80);
        typed_call!(
            FAMILY,
            0x00da_cbd0,
            crate::havok::dispatch_ops::hkpgskfagent::hkp_gskf_agent_construct(
                e,
                Ptr::new(agent),
                first,
                second,
                fourth
            )
        )
        .cast::<()>()
        .addr()
    } else {
        let agent = e.vcall(allocator, 4, &args![0x30u32]).u32();
        e.mem.set_u16(agent + 4, 0x30);
        typed_call!(
            FAMILY,
            0x00da_bf10,
            crate::havok::sdk::hkpgskbaseagent::hkp_gsk_base_agent_hkp_gsk_base_agent(
                e,
                Ptr::new(agent),
                Ptr::new(first),
                Ptr::new(second),
                0u32
            )
        )
        .addr()
    }
}

// Typed from 00daccd0
pub fn hkp_gskf_agent_process_collision_no_tim(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    // The exe's frame: two scratch areas (4 and 12 bytes), the collision description
    // (0x14 bytes) and, 0x20 bytes after its start, the transform (0x40 bytes).
    e.with_stack(0x70, |e, frame| {
        let scratch = frame.addr();
        let collision = scratch + 0x10;
        let transform = scratch + 0x30;
        let motion = e.mem.u32(me + 8);
        e.mem.set_u32(collision + 0x10, motion);
        e.mem.set_u32(collision + 0xc, input);
        e.mem.set_u32(collision + 8, 0);
        e.mem.set_u32(collision, body_a);
        e.mem.set_u32(collision + 4, body_b);
        let transform_a = e.mem.u32(body_a + 8);
        let transform_b = e.mem.u32(body_b + 8);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(transform),
                Ptr::new(transform_a),
                Ptr::new(transform_b)
            )
        );
        e.call(
            GSK_AGENT_UTIL_PROCESS_COLLISION_NO_TIM,
            &args![
                collision,
                scratch,
                scratch + 4,
                me + 0xc,
                me + 0x30,
                me + 0x20,
                output
            ],
        );
    });
}

// Typed from 00dacd50
pub fn hkp_gskf_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    profile_start_record(e, LABEL_GSK_AGENT, LABEL_TIM);
    let mut run_query = true;
    if e.mem.f32(me + 0x18) != e.mem.f32(input + 0x50)
        && e.mem.f32(input + 8) < e.mem.f32(me + 0x2c)
    {
        let motion_a = e.mem.u32(body_a + 8);
        let motion_b = e.mem.u32(body_b + 8);
        let step = f64::from(e.mem.f32(input + 0x58));
        let weight_a = crate::native::to_float(f64::from(e.mem.f32(motion_a + 0x5c)) * step);
        let weight_b = crate::native::to_float(step * f64::from(e.mem.f32(motion_b + 0x5c)));
        let mut moved = [0.0f32; 3];
        for (lane, value) in moved.iter_mut().enumerate() {
            let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
            let a = (e.mem.f32(motion_a + 0x40 + offset) - e.mem.f32(motion_a + 0x50 + offset))
                * weight_a;
            let b = (e.mem.f32(motion_b + 0x50 + offset) - e.mem.f32(motion_b + 0x40 + offset))
                * weight_b;
            *value = a + b;
        }
        let angular_a = f64::from(e.mem.f32(motion_a + 0x9c))
            * f64::from(weight_a)
            * f64::from(e.mem.f32(motion_a + 0xa0));
        let angular_b = f64::from(e.mem.f32(motion_b + 0x9c))
            * f64::from(weight_b)
            * f64::from(e.mem.f32(motion_b + 0xa0));
        let angular = crate::native::to_float(angular_a + angular_b);
        let along: [f32; 3] = std::array::from_fn(|lane| {
            e.mem
                .f32(me + 0x20 + 4 * u32::try_from(lane).expect("index fits in a game word"))
                * moved[lane]
        });
        let closed = (along[2] + angular) + (along[1] + along[0]);
        let remaining =
            crate::native::to_float(f64::from(e.mem.f32(me + 0x2c)) - f64::from(closed));
        e.mem.set_f32(me + 0x2c, remaining);
        if e.mem.f32(input + 8) < e.mem.f32(me + 0x2c) {
            run_query = false;
        }
    }
    if run_query {
        profile_record(e, LABEL_GSK);
        let time = x87_quiet_bits(e.mem.u32(input + 0x54));
        e.mem.set_u32(me + 0x18, time);
        typed_call!(
            FAMILY,
            0x00da_ccd0,
            crate::havok::scene_ops::hkpgskfagent::hkp_gskf_agent_process_collision_no_tim(
                e, this, body_a, body_b, input, output
            )
        );
    }
    profile_record(e, LABEL_END);
}

// Typed from 00dae340
pub fn hkp_gskf_agent_remove_point(e: &mut Engine, manifold: Ptr, index: u32) {
    let m = manifold.addr();
    let count = u32::from(e.mem.u8(m + 2));
    let last = count.wrapping_sub(1);
    e.mem.set_u8(m + 2, last.to_le_bytes()[0]);
    let tail = m.wrapping_add(last.wrapping_mul(8)).wrapping_add(4);
    let first_word = e.mem.u32(tail);
    let slot = m.wrapping_add(index.wrapping_mul(8));
    e.mem.set_u32(slot.wrapping_add(4), first_word);
    let second_word = e.mem.u32(tail.wrapping_add(4));
    e.mem.set_u32(slot.wrapping_add(8), second_word);
    let following = (i32::from(e.mem.u8(m + 1)) + i32::from(e.mem.u8(m)) - 1) >> 1;
    let source = m.wrapping_add(count.wrapping_mul(8)).wrapping_add(4);
    for word in 0..(following + 1).max(0) as u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(tail.wrapping_add(4 * word), value);
    }
    e.call(GSK_MANIFOLD_REMOVE_POINT, &args![manifold]);
}
