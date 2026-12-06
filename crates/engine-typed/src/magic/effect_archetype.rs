//! `EffectArchetypes` (Xbox PDB unit `fallout shared/magic/effectarchetype`, translated in
//! `effectarchetype.rs`): `Activate`, which makes the active effect of an effect item through the
//! archetype table's row of its effect setting.
//!
//! **Native.** The effect item's setting (`00825c00`, the word at +0x14) is a typed call of the
//! scene family's folded body; the setting's archetype, the row's creation function and the new
//! effect's source setter stay by address. No floats.

use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The effect setting's archetype index (`00810fd0`, thiscall on the setting).
const SETTING_ARCHETYPE: u32 = 0x0081_0fd0;
/// The archetype table: 16-byte rows, each with its creation function (cdecl: caster, magic item,
/// effect item) at +0.
const ARCHETYPES: u32 = 0x0118_3324;
const ROW_SHIFT: u32 = 4;
/// The active effect's source setter (`008041c0`, thiscall: the source).
const SET_SOURCE: u32 = 0x0080_41c0;

// Typed from 00403ab0
/// `EffectArchetypes::Activate` (Xbox PDB, cdecl): the setting of `effect` (none for a null
/// `effect`), its archetype's row, and the row's creation function called with `caster`, `item`
/// and `effect` when it has one (else no effect); an effect made gets `source` (`008041c0`).
/// Answers the effect, 0 for none.
pub fn activate(e: &mut Engine, caster: u32, item: u32, effect: u32, source: u32) -> u32 {
    let setting = if effect == 0 {
        0
    } else {
        typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(effect))
        )
    };
    let archetype = e.call(SETTING_ARCHETYPE, &args![setting]).u32();
    let create = e.mem.u32(ARCHETYPES.wrapping_add(archetype << ROW_SHIFT));
    let created = if create == 0 {
        0
    } else {
        e.call(create, &args![caster, item, effect]).u32()
    };
    if created != 0 {
        e.call(SET_SOURCE, &args![created, source]);
    }
    created
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0040_3ab0,
        activate(u32, u32, u32, u32) -> u32
    )]
}
