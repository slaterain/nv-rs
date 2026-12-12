use super::increment_count;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_ACTION);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_ACTION);
    e.mem.set_u32(object, VTABLE_BINARY_ACTION);
    increment_count(e, COUNT_BINARY_ACTION);
    e.mem.set_u32(object, VTABLE_SPRING_ACTION);
    increment_count(e, COUNT_SPRING_ACTION);
}
const COUNT_ACTION: u32 = 0x0126_8154;
const COUNT_BINARY_ACTION: u32 = 0x0126_8194;
const COUNT_SPRING_ACTION: u32 = 0x0126_85ac;
const VTABLE_ACTION: u32 = 0x0102_016c;
const VTABLE_BINARY_ACTION: u32 = 0x010c_5ef4;
const VTABLE_SPRING_ACTION: u32 = 0x010c_955c;
const ALLOCATE: u32 = 0x00aa_13e0;

const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const BINARY_COPY_MEMBERS: u32 = 0x00c8_a850;
fn scale_float(e: &mut Engine, address: u32, scale: f64) {
    let value = f64::from(x87_quiet(e.mem.f32(address)));
    e.mem
        .set_f32(address, crate::native::to_float(value * scale));
}
const BINARY_LOAD_BINARY: u32 = 0x00c8_a7a0;
fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for index in 0..11 {
        let word = e.mem.u32(info + 0x10 + 4 * index);
        e.mem.set_u32(info + 0x10 + 4 * index, word.swap_bytes());
    }
}
// Typed from 00cc2bc0
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00cc2c60
pub fn bhk_spring_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x10u32]).u32();
    let clone = if block != 0 {
        construct(e, block);
        block
    } else {
        0
    };
    e.vcall(this.addr(), 0xd0, &args![clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    clone
}

// Typed from 00cc2d20
pub fn bhk_spring_action_copy_members(e: &mut Engine, this: Ptr, clone: u32, process_info: u32) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    let scale = f64::from(x87_quiet(e.mem.f32(process_info + 0x10)));
    if scale != 1.0 {
        for offset in 0..8 {
            scale_float(e, info + 0x10 + 4 * offset, scale);
        }
    }
    e.call(BINARY_COPY_MEMBERS, &args![this, clone, process_info]);
}

// Typed from 00cc2dc0
pub fn bhk_spring_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BINARY_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}
