use super::{increment_count, stream_transfer};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BALL_AND_SOCKET_APPLY_SCALE: u32 = 0x00cc_96b0;
const HINGE_APPLY_SCALE: u32 = 0x00cb_d9e0;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_MALLEABLE);
    increment_count(e, COUNT_MALLEABLE);
}
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const COUNT_MALLEABLE: u32 = 0x0126_830c;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
const ALLOCATE: u32 = 0x00aa_13e0;

const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
const DEFAULT_STRENGTH: u32 = 0x0101_3ea4;
const VTABLE_DATA: u32 = 0x010c_82a4;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const DATA_SET_CHILD: u32 = 0x00ca_9b40;
const MANAGER_LOAD_BINARY: u32 = 0x00cf_4af0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const MANAGER_SAVE_BINARY: u32 = 0x00cf_4bc0;
// Typed from 00ca9940
pub fn hk_malleable_constraint_cinfo_apply_scale(e: &mut Engine, scale: f32, info: Ptr) {
    if info.addr() == 0 {
        return;
    }
    let wrapped = e.mem.u32(info.addr() + 0xc);
    if wrapped == 0 || scale == 1.0 {
        return;
    }
    let kind = e.vcall(wrapped, 0x20, &args![]).u32();
    let bits = x87_quiet_bits(scale.to_bits());
    let data = e.mem.u32(info.addr() + 0xc);
    match kind {
        0 => {
            e.call(BALL_AND_SOCKET_APPLY_SCALE, &args![bits, data]);
        }
        1 | 2 | 7 => {
            e.call(HINGE_APPLY_SCALE, &args![bits, data]);
        }
        _ => {}
    }
}

// Typed from 00ca99f0
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00ca9aa0
pub fn ahkp_malleable_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me, VTABLE_DATA);
    e.mem.set_u16(me + 0x10, 1);
    e.mem.set_u32(me + 0xc, 0);
    e.call(BRIDGE_ATOM_INIT, &args![me + 0x10, me]);
    let strength = x87_quiet_bits(e.mem.u32(DEFAULT_STRENGTH));
    e.mem.set_u32(me + 0x1c, strength);
    this
}

// Typed from 00ca9ce0
pub fn hk_malleable_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    let loaded = e.call(MANAGER_LOAD_BINARY, &args![stream]).u32();
    e.call(DATA_SET_CHILD, &args![data, loaded]);
    e.call(BRIDGE_ATOM_INIT, &args![data + 0x10, data]);
    e.call(REMOVE_REFERENCE, &args![loaded]);
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, data + 0x1c, 4, true);
}

// Typed from 00ca9d50
pub fn hk_malleable_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    let wrapped = e.mem.u32(data + 0xc);
    e.call(MANAGER_SAVE_BINARY, &args![stream, wrapped]);
    let io = e.mem.u32(stream + 0x250);
    stream_transfer(e, io, 0xc, data + 0x1c, 4, true);
}

// Typed from 00ca9e50
pub fn hk_malleable_constraint_cinfo_set_wrapped_constraint_data(
    e: &mut Engine,
    this: Ptr,
    child: u32,
) {
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        e.call(DATA_SET_CHILD, &args![data, child]);
    }
}
