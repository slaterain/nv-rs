use super::layouts::BhkOrientHingedBodyAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_DESTRUCTOR_BODY: u32 = 0x00c8_6720;
const OBJECT_COUNT: u32 = 0x0126_83e8;
const VTABLE: u32 = 0x010c_8914;
const BASE_COPY_CINFO: u32 = 0x00c8_67d0;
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
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn construct(e: &mut Engine, this: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(this)));
    e.mem.set_u32(this, BASE_VTABLE_SERIALIZABLE);
    e.mem.set_u32(this + 0xc, 0);
    let count = e.mem.u32(SERIALIZABLE_COUNT);
    e.mem.set_u32(SERIALIZABLE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this, BASE_VTABLE_ACTION);
    let count = e.mem.u32(ACTION_COUNT);
    e.mem.set_u32(ACTION_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this, VTABLE);
}
const ACTION_COUNT: u32 = 0x0126_8118;
const BASE_VTABLE_ACTION: u32 = 0x0102_009c;
const BASE_VTABLE_SERIALIZABLE: u32 = 0x0102_016c;
const SERIALIZABLE_COUNT: u32 = 0x0126_8154;
// Typed from 00cb83f0
pub fn bhk_orient_hinged_body_action_destructor(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    e.call(BASE_DESTRUCTOR_BODY, &args![this]);
}

// Typed from 00cb84a0
pub fn copies_the_vectors_and_the_quieted_floats(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    cinfo: Ptr,
) {
    e.call(BASE_COPY_CINFO, &args![this, cinfo]);
    let havok = if this.is_null() {
        0
    } else {
        e.get(this, BhkOrientHingedBodyAction::phkObject).addr()
    };
    let dest = cinfo.addr();
    copy_aligned_vector(e, havok + 0x20, dest + 0x10);
    copy_aligned_vector(e, havok + 0x30, dest + 0x20);
    let value = x87_quiet_bits(e.mem.u32(havok + 0x50));
    e.mem.set_u32(dest + 0x30, value);
    let value = x87_quiet_bits(e.mem.u32(havok + 0x54));
    e.mem.set_u32(dest + 0x34, value);
}

// Typed from 00cb84f0
pub fn constructs_the_object_or_answers_null(e: &mut Engine) -> Ptr<BhkOrientHingedBodyAction> {
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block);
    Ptr::new(block)
}
