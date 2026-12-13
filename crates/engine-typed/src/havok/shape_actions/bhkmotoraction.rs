use super::increment_count;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_ACTION);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_ACTION);
    e.mem.set_u32(object, VTABLE_UNARY_ACTION);
    increment_count(e, COUNT_UNARY_ACTION);
    e.mem.set_u32(object, VTABLE_MOTOR_ACTION);
    increment_count(e, COUNT_MOTOR_ACTION);
}
const COUNT_ACTION: u32 = 0x0126_8154;
const COUNT_MOTOR_ACTION: u32 = 0x0126_85b8;
const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
const VTABLE_ACTION: u32 = 0x0102_016c;
const VTABLE_MOTOR_ACTION: u32 = 0x010c_9634;
const VTABLE_UNARY_ACTION: u32 = 0x0102_009c;
const ALLOCATE: u32 = 0x00aa_13e0;

const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
        let word = e.mem.u32(info + offset);
        e.mem.set_u32(info + offset, word.swap_bytes());
    }
}
const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const UNARY_COPY_MEMBERS: u32 = 0x00c8_6800;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cc33a0
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00cc3440
pub fn bhk_motor_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(UNARY_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}

// Typed from 00cc3540
pub fn bhk_motor_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x10u32]).u32();
    let clone = if block != 0 {
        construct(e, block);
        block
    } else {
        0
    };
    e.call(UNARY_COPY_MEMBERS, &args![this, clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}
