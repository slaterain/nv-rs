//! The small form functions at the start of the exe (translated in engine-fallout-unplaced-a's
//! `run_00401000.rs`): `BGSDehydrationStage`'s constructor, two form vtable slots shared by most
//! form classes (the forwarder to slot +0x20 and the five-word slot that answers false), the byte
//! at +4 with its forwarder, and the tests of one flag of the form's flag word at +8 that identical
//! code folding left to many callers.
//!
//! The constructor's exception-unwinding frame and security cookie are left out, as in the
//! translation: they only matter when a constructor it calls throws.

use super::FAMILY;
use crate::forms;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BGSDehydrationStage`'s vtable (its RTTI names the class) and form type.
const DEHYDRATION_STAGE_VTABLE: u32 = 0x0101_144c;
const DEHYDRATION_STAGE_TYPE: u32 = 0x76;
/// The component at +0x18 and its constructor (`thiscall`).
const COMPONENT: u32 = 0x18;
const COMPONENT_NEW: u32 = 0x0040_19f0;
/// `TESForm`'s form-type setter (`thiscall(type)`; JIP LN NVSE overrides it).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// The stage's own field initialiser (`thiscall`).
const INIT_FIELDS: u32 = 0x0040_1b20;
/// The vtable slot [`forward_to_slot_20`] calls.
const SLOT_20: u32 = 0x20;
/// The byte [`byte_at_4`] reads and the flag word the flag tests read.
const BYTE_4: u32 = 4;
const FLAGS: u32 = 8;

// Typed from 004010b0
/// `BGSDehydrationStage`'s constructor (`thiscall`): the `TESForm` base, the vtable, the component
/// at +0x18, the form type 0x76, the fields. Returns `this`.
pub fn dehydration_stage_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        forms::FAMILY,
        0x0048_3370,
        forms::tesform::construct(e, this.addr())
    );
    e.mem.set_u32(this.addr(), DEHYDRATION_STAGE_VTABLE);
    e.call(COMPONENT_NEW, &args![this.addr().wrapping_add(COMPONENT)]);
    e.call(SET_FORM_TYPE, &args![this, DEHYDRATION_STAGE_TYPE]);
    e.call(INIT_FIELDS, &args![this]);
    this
}

// Typed from 00401130
/// A form vtable slot (+0x30) shared by about a hundred form classes (`thiscall`, `RET 4`): hands
/// its word to the object's own slot +0x20.
pub fn forward_to_slot_20(e: &mut Engine, this: Ptr, word: u32) {
    e.vcall(this.addr(), SLOT_20, &args![word]);
}

// Typed from 00401150
/// `thiscall`: [`byte_at_4`]'s answer (the call leaves `EAX` as it is).
pub fn byte_at_4_forwarded(e: &mut Engine, this: Ptr) -> u8 {
    typed_call!(FAMILY, 0x0040_1170, byte_at_4(e, this))
}

// Typed from 00401170
/// `thiscall`: the byte at +4, zero-extended (`MOVZX`).
pub fn byte_at_4(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(BYTE_4))
}

/// Whether the flag word at +8 has a bit of `mask` (`AND`, `SETNE AL`).
fn flagged(e: &Engine, this: Ptr, mask: u32) -> bool {
    e.mem.u32(this.addr().wrapping_add(FLAGS)) & mask != 0
}

// Typed from 00401190
/// `thiscall`: flag 0x400 of the word at +8.
pub fn flag_400(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x400)
}

// Typed from 004011b0
/// `thiscall`: flag 0x10000 of the word at +8.
pub fn flag_10000(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x0001_0000)
}

// Typed from 004011d0
/// `thiscall`: flag 0x20000 of the word at +8.
pub fn flag_20000(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x0002_0000)
}

// Typed from 004011f0
/// `thiscall`: flag 0x80000 of the word at +8.
pub fn flag_80000(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x0008_0000)
}

// Typed from 00401210
/// `thiscall`: flag 0x2000000 of the word at +8.
pub fn flag_2000000(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x0200_0000)
}

// Typed from 00401230
/// `thiscall`: flag 0x40000000 of the word at +8.
pub fn flag_40000000(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x4000_0000)
}

// Typed from 00401250
/// `thiscall`: flag 0x200 of the word at +8.
pub fn flag_200(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 0x200)
}

// Typed from 004013e0
/// `thiscall`: flag 8 of the word at +8.
pub fn flag_8(e: &mut Engine, this: Ptr) -> bool {
    flagged(e, this, 8)
}

// Typed from 00401270
/// A form vtable slot (+0x124) shared by about ninety form classes (`thiscall`, `RET 0x14`): reads
/// none of its five words and answers false (`XOR AL, AL`).
pub fn no_five(
    _e: &mut Engine,
    _this: Ptr,
    _first: u32,
    _second: u32,
    _third: u32,
    _fourth: u32,
    _fifth: u32,
) -> bool {
    false
}
