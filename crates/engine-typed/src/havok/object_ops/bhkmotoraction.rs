use super::enter_scope;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HK_MOTOR_ACTION_CONSTRUCT: u32 = 0x00d4_d720;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const MOTOR_ACTION_RTTI: u32 = 0x0126_85bc;
const NAME_GAIN: u32 = 0x0109_7d24;
const NAME_SPIN_RATE: u32 = 0x010c_96fc;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
fn havok_action(e: &Engine, this: Ptr) -> u32 {
    if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    }
}

// Typed from 00cc3710
pub fn bhk_motor_action_init(e: &mut Engine, this: Ptr, info: u32) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let block = allocate_sized(e, 0x40);
    let gain = x87_quiet_bits(e.mem.u32(info + 0x24));
    let spin = x87_quiet_bits(e.mem.u32(info + 0x20));
    let hk_object = e.mem.u32(info + 4);
    let action = e.with_stack(16, |e, vector| {
        for offset in [0, 4, 8, 12] {
            let lane = e.mem.u32(info + 0x10 + offset);
            e.mem.set_u32(vector.addr() + offset, lane);
        }
        e.call(
            HK_MOTOR_ACTION_CONSTRUCT,
            &args![block, hk_object, vector, spin, gain],
        )
        .u32()
    });
    e.vcall(me, 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(me, 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc3840
pub fn bhk_motor_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(UNARY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(MOTOR_ACTION_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let havok = havok_action(e, this);
    let spin = if havok != 0 {
        x87_quiet_bits(e.mem.u32(havok + 0x30))
    } else {
        0
    };
    let text = e
        .call(VIEWER_STRING_FLOAT, &args![NAME_SPIN_RATE, spin])
        .u32();
    push_viewer_string(e, strings, text);
    let havok = havok_action(e, this);
    let gain = if havok != 0 {
        x87_quiet_bits(e.mem.u32(havok + 0x34))
    } else {
        0
    };
    let text = e.call(VIEWER_STRING_FLOAT, &args![NAME_GAIN, gain]).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
