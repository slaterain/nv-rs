//! `DispelEffect` (the Xbox PDB unit `fallout/magic/dispeleffect`, translated in
//! `dispeleffect.rs`), native: the effect that dispels the target's cheaper effects, with its
//! copy and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's effect list, the
//! spell and caster accessors and the magnitude stay by address.
//!
//! **Floats.** The scaled magnitude and the spell's cost are compared on the x87 stack at the
//! running thread's precision (`x87_mul`, `x87_load32`); NaN keeps the effect.

use super::active_effect;
use super::magic_caster;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_mul};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0080d900` (thiscall on a new 0x48-byte block: caster, spell, effect item; unnamed):
/// the `DispelEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_d900;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `00403e20` (thiscall on a setting): the address of its `float` value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The setting whose value scales the magnitude (`011d1b20`).
const MAGNITUDE_SETTING: u32 = 0x011d_1b20;

// Typed from 0080d950
/// `DispelEffect::Copy` (Xbox PDB): a new 0x48-byte effect (`operator new`, then
/// `0080d900` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn dispel_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x48u32]).u32();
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

// Typed from 0080da00
/// `DispelEffect::Start` (Xbox PDB): walks the target's effects (slot 8) until an empty
/// node; each other effect whose spell is of type 0 (slot +0x18) is dispelled (`Dispel`
/// with 0) when the magnitude times the setting at `011d1b20` (`FMUL`) is not below the
/// spell's cost (slot 8 of its list at +0xc, with the caster actor when this effect's
/// effect item has a null +0xc word, otherwise null; `FCOMP`, NaN keeps it).
pub fn dispel_effect_start(e: &mut Engine, this: Ptr) {
    let target = e.call(EFFECT_TARGET, &args![this]).u32();
    let mut node = e.vcall(target, 8, &[]).u32();
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let with_caster = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == 0;
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        magic_caster::actor_of(e, Ptr::new(caster))
    };
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if effect != 0 && effect != this.addr() {
            let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect));
            if e.vcall(spell, 0x18, &[]).u32() == 0 {
                let caster_word = if with_caster { caster } else { 0 };
                let cost = e.vcall(spell + 0xc, 8, &args![caster_word]).f64();
                let magnitude = e.call(EFFECT_MAGNITUDE, &args![this]).f64();
                let value = e.call(SETTING_VALUE, &args![MAGNITUDE_SETTING]).u32();
                let scaled = x87_mul(x87_load32(e.mem.u32(value)), magnitude);
                // FCOMP; TEST AH,1; JNZ: kept when below or unordered.
                if !(scaled < cost || scaled.is_nan() || cost.is_nan()) {
                    typed_call!(
                        FAMILY,
                        0x0080_4210,
                        active_effect::active_effect_dispel(e, Ptr::new(effect), false)
                    );
                }
            }
        }
        node = next;
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_d950, dispel_effect_copy(Ptr) -> u32),
        entry!(0x0080_da00, dispel_effect_start(Ptr)),
    ]
}
