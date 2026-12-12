use super::{increment_count, stream_transfer};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const COUNT_STIFF_SPRING: u32 = 0x0126_85f4;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_STIFF_SPRING);
    increment_count(e, COUNT_STIFF_SPRING);
}
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
const ALLOCATE: u32 = 0x00aa_13e0;

const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const CINFO_SIZE: u32 = 0x14;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
const VTABLE_CINFO: u32 = 0x010c_5398;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

// Typed from 00cc58c0
pub fn bhk_stiff_spring_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_STIFF_SPRING);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(COUNT_STIFF_SPRING);
    e.mem.set_u32(COUNT_STIFF_SPRING, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00cc5930
pub fn builds_the_object_and_counts_it(e: &mut Engine) -> u32 {
    let object = e.call(ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    construct(e, object);
    object
}

// Typed from 00cc5b90
pub fn bhk_stiff_spring_constraint_create_clone(
    e: &mut Engine,
    this: Ptr,
    process_info: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x10u32]).u32();
    let clone = if block != 0 {
        construct(e, block);
        block
    } else {
        0
    };
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc5c70
pub fn bhk_stiff_spring_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, CINFO_SIZE]).u32();
        let mut info = 0;
        if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO);
            e.mem.set_u32(block + 4, 0);
            info = block + 4;
        }
        e.mem.set_u32(me + 0xc, info);
        if e.mem.u32(me + 8) != 0 {
            let cinfo = if info != 0 { info - 4 } else { 0 };
            e.call(CONSTRAINT_COPY_CINFO, &args![this, cinfo]);
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cc5d40
pub fn hk_stiff_spring_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x10), (0x30, 0x10), (0x44, 4)] {
        let io = e.mem.u32(stream + 0x24c);
        stream_transfer(e, io, 8, data + offset, size, true);
    }
}
