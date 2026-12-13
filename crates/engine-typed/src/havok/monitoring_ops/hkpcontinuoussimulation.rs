use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_MOTION: u32 = 0xe0;
const EVENT_CONTACT_MANAGER: u32 = 0x14;
const EVENT_ENTITY_A: u32 = 0xc;
const EVENT_ENTITY_B: u32 = 0x10;
const EVENT_SEPARATING_VELOCITY: u32 = 4;
const EVENT_TIME: u32 = 0;
const FLOAT_TABLE: u32 = 0x010c_7948;
const SIMPLE_RESPONSE_DEFAULT: u32 = 0x0104_da48;
const SIMPLE_RESPONSE_SCALE: u32 = 0x010c_c8d0;
const SIMPLE_RESPONSE_TOLERANCE: u32 = 0x0101_e2bc;
fn is_fixed_or_keyframed(e: &Engine, body: u32) -> bool {
    let kind = e.mem.u8(body + ENTITY_MOTION_TYPE);
    kind == 5 || kind == 4
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(e.mem.u32(array) + 4 * size, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const ENTITY_MOTION_TYPE: u32 = 0xe8;
// Typed from 00d0c480
pub fn hk_ls_do_simple_collision_response(
    e: &mut Engine,
    world: u32,
    event: u32,
    extra_float: f32,
    output: u32,
) {
    let body_a = e.mem.u32(event + EVENT_ENTITY_A);
    let body_b = e.mem.u32(event + EVENT_ENTITY_B);
    let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
    e.with_stack(0xa0, |e, block| {
        let settings = block.addr();
        let result = settings + 0x20;
        let report = settings + 0x70;
        let byte_out = settings + 0x80;
        let table_value =
            |e: &Engine, index: u8| x87_quiet_bits(e.mem.u32(FLOAT_TABLE + 4 * index as u32));
        let index_24 = e.mem.u8(event + 0x24);
        let scale_25 = e.mem.u8(event + 0x25);
        let selector_26 = e.mem.u8(event + 0x26);
        let separating_velocity = x87_quiet_bits(e.mem.u32(event + EVENT_SEPARATING_VELOCITY));
        let tolerance = x87_quiet_bits(e.mem.u32(SIMPLE_RESPONSE_TOLERANCE));
        let extra = x87_quiet_bits(extra_float.to_bits());
        let first_setting = table_value(e, index_24);
        let scale: f64 = e.global(SIMPLE_RESPONSE_SCALE);
        e.mem.set_u32(settings, first_setting);
        e.mem
            .set_f32(settings + 4, crate::native::to_float(scale_25 as f64 * scale));
        let third = if selector_26 == 0 {
            x87_quiet_bits(e.mem.u32(SIMPLE_RESPONSE_DEFAULT))
        } else {
            table_value(e, selector_26)
        };
        e.mem.set_u32(settings + 8, third);
        e.mem.set_u32(settings + 0xc, separating_velocity);
        e.mem.set_u32(settings + 0x10, tolerance);
        e.mem.set_u32(settings + 0x14, extra);
        let time = x87_quiet_bits(e.mem.u32(event + EVENT_TIME));
        typed_call!(FAMILY,0x00d9_f250, crate::havok::agent_ops::hkpsimplecollisionresponse::hk_simple_collision_response_solve_single_contact(e, event + 0x50, f32::from_bits(time), settings, body_a + ENTITY_MOTION, body_b + ENTITY_MOTION, manager, result));
        if e.mem.u8(result + 0x38) != 0 {
            e.mem.set_u16(report, 2);
            e.mem.set_u16(report + 2, 1);
            e.mem.set_u32(report + 4, manager + 0x44);
            e.mem.set_u32(report + 8, event + 0x18);
            e.mem.set_u32(report + 0xc, event + 0x50);
            typed_call!(FAMILY,0x00d0_1700, crate::havok::callbacks::fire_contact_impulse_limit_breached(e, Ptr::new(world), report, 1u32));
            return;
        }
        let first = e.mem.f32(result + 4);
        let second = e.mem.f32(result + 8);
        let movable = |e: &Engine, body: u32| !is_fixed_or_keyframed(e, body);
        // The branch that every case without its own rule ends in.
        let pair_rule = |e: &mut Engine| {
            if !movable(e, body_a) {
                push_word(e, output, body_b);
            } else if !movable(e, body_b) {
                push_word(e, output, body_a);
            } else if second < first {
                push_word(e, output, body_b);
            } else {
                push_word(e, output, body_a);
            }
        };
        if first < 0.0 {
            if second < 0.0 {
                if movable(e, body_a) {
                    push_word(e, output, body_a);
                }
                if movable(e, body_b) {
                    push_word(e, output, body_b);
                }
            } else if second >= 0.0 {
                if movable(e, body_a) {
                    push_word(e, output, body_a);
                } else {
                    push_word(e, output, body_b);
                }
            } else {
                pair_rule(e);
            }
        } else if first >= 0.0 && second < 0.0 {
            let flag = typed_call!(FAMILY,0x00c7_61f0, crate::havok::query_ops::bhkragdollcontroller::flags_the_kinds_four_and_five(e, Ptr::new(body_b), Ptr::new(byte_out))).addr();
            if e.mem.u8(flag) != 0 {
                push_word(e, output, body_a);
            } else {
                push_word(e, output, body_b);
            }
        } else {
            pair_rule(e);
        }
    });
}
