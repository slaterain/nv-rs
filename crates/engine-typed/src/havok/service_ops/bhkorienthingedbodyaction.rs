use super::layouts::BhkOrientHingedBodyAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
const DEFAULT_FLOAT_30: u32 = 0x0101_6248;
const DEFAULT_FLOAT_34: u32 = 0x0101_e2bc;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
fn copy_aligned_vector(e: &mut Engine, from: u32, to: u32) {
    assert_eq!(
        from & 0xf,
        0,
        "MOVAPS source {from:#010x} is not 16-byte aligned"
    );
    assert_eq!(
        to & 0xf,
        0,
        "MOVAPS destination {to:#010x} is not 16-byte aligned"
    );
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
// Typed from 00cb86f0
pub fn bhk_orient_hinged_body_action_create_clone(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    process: Ptr,
) -> Ptr<BhkOrientHingedBodyAction> {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = e
        .call(0x00cb_84f0, &args![])
        .ptr::<BhkOrientHingedBodyAction>();
    e.vcall(this.addr(), 0xc8, &args![clone, process]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cb87e0
pub fn bhk_orient_hinged_body_action_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    created: Ptr,
) -> Ptr {
    let (word, saved) = enter_context(e);
    let empty = e.get(this, BhkOrientHingedBodyAction::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let raw = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x50u32])
            .u32();
        let float_30 = x87_quiet_bits(e.mem.u32(DEFAULT_FLOAT_30));
        let shift = 0x10 - (raw & 0xf) as u8;
        let block = raw.wrapping_add(u32::from(shift));
        e.mem.set_u8(block.wrapping_sub(1), shift);
        e.mem.set_u32(block, 0);
        e.mem.set_u32(block + 4, 0);
        copy_aligned_vector(e, DEFAULT_VECTOR, block + 0x10);
        copy_aligned_vector(e, DEFAULT_VECTOR, block + 0x20);
        e.mem.set_u32(block + 0x30, float_30);
        let float_34 = x87_quiet_bits(e.mem.u32(DEFAULT_FLOAT_34));
        e.mem.set_u32(block + 0x34, float_34);
        let has_havok_object = !e.get(this, BhkOrientHingedBodyAction::phkObject).is_null();
        e.set(this, BhkOrientHingedBodyAction::pInfo, Ptr::new(block));
        if has_havok_object {
            typed_call!(FAMILY,0x00cb_84a0, crate::havok::dispatch_ops::bhkorienthingedbodyaction::copies_the_vectors_and_the_quieted_floats(e, this.cast(), Ptr::new(block)));
        }
    }
    let info = e.get(this, BhkOrientHingedBodyAction::pInfo);
    e.mem.set_u32(word, saved);
    info
}
