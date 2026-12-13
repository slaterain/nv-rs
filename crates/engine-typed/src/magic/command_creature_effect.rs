//! `CommandCreatureEffect` (the Xbox PDB unit `fallout shared/magic/commandcreatureeffect`,
//! translated in `commandcreatureeffect.rs`), native: the effect that commands a creature,
//! with its copy and its target check against the level formula.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's methods stay by
//! address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0080b370` (thiscall on a new 0x48-byte block: caster, spell, effect item; unnamed):
/// the `CommandCreatureEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_b370;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `00495460` (thiscall on the effect, returns `ST0`; unnamed): its magnitude.
const EFFECT_MAGNITUDE: u32 = 0x0049_5460;
/// `0087f9f0` (thiscall on the actor, returns `AX`; unnamed, `actor`): its level.
const ACTOR_LEVEL: u32 = 0x0087_f9f0;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;

// Typed from 0080b3a0
/// `CommandCreatureEffect::Copy` (Xbox PDB): a new 0x48-byte effect (`operator new`, then
/// `0080b370` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn command_creature_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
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

// Typed from 0080b450
/// `CommandCreatureEffect::CheckTarget` (Xbox PDB): for a target actor whose slot +0x21c
/// is true (otherwise false), the answer of `CheckTargetLevelMagnitude` for its level
/// (`0087f9f0`) and the effect's magnitude (`00495460`, stored as a `float`).
pub fn command_creature_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    };
    let creature = if actor != 0 && e.vcall(actor, 0x21c, &[]).bool() {
        actor
    } else {
        0
    };
    if creature == 0 {
        return false;
    }
    let magnitude = x87_store32(e.call(EFFECT_MAGNITUDE, &args![this]).f64());
    let level = u32::from(e.call(ACTOR_LEVEL, &args![creature]).u16());
    e.call(CHECK_TARGET_LEVEL_MAGNITUDE, &args![level, magnitude])
        .bool()
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_b3a0, command_creature_effect_copy(Ptr) -> u32),
        entry!(
            0x0080_b450,
            command_creature_effect_check_target(Ptr, u32) -> bool
        ),
    ]
}
