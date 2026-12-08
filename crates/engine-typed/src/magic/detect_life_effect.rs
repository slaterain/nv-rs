//! `DetectLifeEffect` (the Xbox PDB unit `fallout shared/magic/detectlifeeffect`, translated in
//! `detectlifeeffect.rs`), native: the effect that shows living things, with its destructor and
//! scalar deleting destructor, its copy, start and finish (the last clearing the player's
//! detection).
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's vtable slot and
//! the base-class methods stay by address.
//!
//! **Floats.** None.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete` (`00401030`, cdecl: the block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `0080cd30` (thiscall on a new 0x4c-byte block: caster, spell, effect item; unnamed):
/// the `DetectLifeEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_cd30;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `0080cec0` (no arguments; unnamed): clears the byte at `011dc034`.
const CLEAR: u32 = 0x0080_cec0;

// Typed from 0080cd90
/// Stores the vtable `01079e7c` (RTTI `.?AVDetectLifeEffect@@`) at `+0` of `this` (`ECX`), then
/// hands `this` to `0080d930`. One word, plain `RET`, returns nothing.
pub fn fn_0080cd90(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_9e7c);
    e.call(0x0080_d930, &args![this]);
}

// Typed from 0080cd60
/// `DetectLifeEffect::__scalar_deleting_destructor` (Xbox PDB): the destructor
/// (`0080cd90`), then `operator delete` when bit 0 of `flags` is set; returns `this`.
pub fn detect_life_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0080_cd90, fn_0080cd90(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this.addr()
}

// Typed from 0080cdb0
/// `DetectLifeEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then
/// `0080cd30` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn detect_life_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        e.call(CONSTRUCTOR, &args![block, caster, spell, item])
            .u32()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

/// `0080cec0` when the effect's target's reference (slot +4) is the player.
fn clear_for_the_player(e: &mut Engine, this: Ptr) {
    let target = e.call(EFFECT_TARGET, &args![this]).u32();
    if e.vcall(target, 4, &[]).u32() == e.global::<u32>(PLAYER_POINTER) {
        e.call(CLEAR, &[]);
    }
}

// Typed from 0080ce60
/// `DetectLifeEffect::Start` (Xbox PDB): `ValueModifierEffect::Start`, then `0080cec0`
/// when the target's reference is the player.
pub fn detect_life_effect_start(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    clear_for_the_player(e, this);
}

// Typed from 0080d0e0
/// `DetectLifeEffect::Finish` (Xbox PDB): `ValueModifierEffect::Finish`, then `0080cec0`
/// when the target's reference is the player.
pub fn detect_life_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
    clear_for_the_player(e, this);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_cd90, fn_0080cd90(Ptr)),
        entry!(
            0x0080_cd60,
            detect_life_effect_scalar_deleting_destructor(Ptr, u32) -> u32
        ),
        entry!(0x0080_cdb0, detect_life_effect_copy(Ptr) -> u32),
        entry!(0x0080_ce60, detect_life_effect_start(Ptr)),
        entry!(0x0080_d0e0, detect_life_effect_finish(Ptr)),
    ]
}
