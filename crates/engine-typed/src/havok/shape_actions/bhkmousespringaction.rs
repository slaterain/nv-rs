use super::increment_count;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_MOUSE_SPRING_ACTION: u32 = 0x0126_8124;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const UNARY_DESTRUCT: u32 = 0x00c8_6720;
const VTABLE_MOUSE_SPRING_ACTION: u32 = 0x0101_ffcc;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_ACTION);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_ACTION);
    e.mem.set_u32(object, VTABLE_UNARY_ACTION);
    increment_count(e, COUNT_UNARY_ACTION);
    e.mem.set_u32(object, VTABLE_MOUSE_SPRING_ACTION);
    increment_count(e, COUNT_MOUSE_SPRING_ACTION);
}
const COUNT_ACTION: u32 = 0x0126_8154;
const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
const VTABLE_ACTION: u32 = 0x0102_016c;
const VTABLE_UNARY_ACTION: u32 = 0x0102_009c;
const ALLOCATE: u32 = 0x00aa_13e0;

const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for index in 0..12 {
        let word = e.mem.u32(info + 0x10 + 4 * index);
        e.mem.set_u32(info + 0x10 + 4 * index, word.swap_bytes());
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
const POOL_FREE: u32 = 0x00aa_4060;
const POOL_OBJECT: u32 = 0x011f_6238;
// Typed from 00c86cb0
pub fn bhk_mouse_spring_action_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_MOUSE_SPRING_ACTION);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(COUNT_MOUSE_SPRING_ACTION);
    e.mem
        .set_u32(COUNT_MOUSE_SPRING_ACTION, count.wrapping_sub(1));
    e.call(UNARY_DESTRUCT, &args![this]);
}

// Typed from 00c86de0
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00c86e80
pub fn bhk_mouse_spring_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(UNARY_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}

// Typed from 00c87010
pub fn bhk_mouse_spring_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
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

// Typed from 00c871c0
pub fn gives_the_pool_block_back_only_when_asked(e: &mut Engine, this: Ptr, flag: u32) {
    let (word, saved) = enter_scope(e);
    if flag.to_le_bytes()[0] != 0 {
        let info = e.mem.u32(this.addr() + 0xc);
        if info != 0 {
            let pad = u32::from(e.mem.u8(info.wrapping_sub(1)));
            e.call(POOL_FREE, &args![POOL_OBJECT, info.wrapping_sub(pad)]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    e.mem.set_u32(word, saved);
}
