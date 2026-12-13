//! `LockEffect` (the Xbox PDB unit `fallout/magic/lockeffect`, translated in `lockeffect.rs`),
//! native: the effect that locks its target reference, with its copy and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the effect's target lookup, the
//! reference's lock methods and the magnitude stay by address. The lock level is the magnitude
//! truncated by the CRT's `_ftol2`.
//!
//! **Floats.** The magnitude is an `f64` from `ST0`, truncated by `_ftol2` as the exe does.

use super::active_effect;
use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `00401000`: the game's `operator new` (`cdecl`, one word).
const ALLOCATE: u32 = 0x0040_1000;
/// The `LockEffect` constructor `0080f390` (`thiscall`, `RET 0xC`: caster, spell, effect
/// item).
const LOCK_EFFECT_CONSTRUCTOR: u32 = 0x0080_f390;
/// `0059bb30` (`thiscall`): the effect's magic target.
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
/// `__RTDynamicCast` and the RTTI type descriptors `.?AVMagicTarget@@` and
/// `.?AVNonActorMagicTarget@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
const TYPE_NON_ACTOR_MAGIC_TARGET: u32 = 0x0118_444c;
/// `TESObjectREFR::GetLock` (`00569160`), `AddLock` (`005690a0`), `AddLockChange`
/// (`005789b0`) and `Lock` (`00569250`) (engine map names; `thiscall`, no stack words).
const GET_LOCK: u32 = 0x0056_9160;
const ADD_LOCK: u32 = 0x0056_90a0;
const ADD_LOCK_CHANGE: u32 = 0x0057_89b0;
const LOCK: u32 = 0x0056_9250;
/// The active effect's magnitude (`00495460`: the `float` at +0x1C, in `ST0`).
const MAGNITUDE: u32 = 0x0049_5460;

/// The reference of a `NonActorMagicTarget`: its `MagicTarget` part (+0xC) slot +4
/// (`GetTargetStatsObject`).
fn target_reference(e: &mut Engine, target: u32) -> u32 {
    e.vcall(target.wrapping_add(0xc), 4, &[]).u32()
}

// Typed from 0080f3c0
/// `LockEffect::Copy` (Xbox PDB): a new `LockEffect` (0x48 bytes, `00401000`, constructed by
/// `0080f390`) with this effect's caster (+0x28), spell (+8) and effect item (+0xC), or
/// null when the allocation failed; this effect's slot +0x44 (`CopyData`) copies itself into
/// it. Returns it.
pub fn lock_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = e.call(ALLOCATE, &args![0x48u32]).u32();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        e.call(
            LOCK_EFFECT_CONSTRUCTOR,
            &args![block, caster, spell, effect],
        )
        .u32()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080f470
/// `LockEffect::Start` (Xbox PDB). Only for a non-actor target (the magic target cast to
/// `NonActorMagicTarget`) with a reference: when the reference has a lock whose flags byte
/// (+8) lacks bit 1 or has bit 0, the effect dispels itself (`ActiveEffect::Dispel(0)`).
/// Otherwise it adds a lock (`AddLock`) whose level byte is the magnitude truncated
/// (`_ftol2`), key word (+4) 0 and flags 2, then records the change (`AddLockChange`) and
/// locks the reference (`Lock`).
pub fn lock_effect_start(e: &mut Engine, this: Ptr) {
    let magic_target = e.call(GET_MAGIC_TARGET, &args![this]).u32();
    let target = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                magic_target,
                0u32,
                TYPE_MAGIC_TARGET,
                TYPE_NON_ACTOR_MAGIC_TARGET,
                0u32
            ],
        )
        .u32();
    if target == 0 || target_reference(e, target) == 0 {
        return;
    }
    let reference = target_reference(e, target);
    let lock = e.call(GET_LOCK, &args![reference]).u32();
    if lock != 0 {
        let flags = e.mem.u8(lock.wrapping_add(8));
        if flags & 2 == 0 || flags & 1 != 0 {
            typed_call!(
                FAMILY,
                0x0080_4210,
                active_effect::active_effect_dispel(e, Ptr::new(this.addr()), false)
            );
            return;
        }
    }
    let reference = target_reference(e, target);
    let lock = e.call(ADD_LOCK, &args![reference]).u32();
    let magnitude = e.call(MAGNITUDE, &args![this]).f64();
    let level = crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, magnitude)
    ));
    e.mem.set_u8(lock, level.to_le_bytes()[0]);
    e.mem.set_u32(lock.wrapping_add(4), 0);
    e.mem.set_u8(lock.wrapping_add(8), 2);
    let reference = target_reference(e, target);
    e.call(ADD_LOCK_CHANGE, &args![reference]);
    let reference = target_reference(e, target);
    e.call(LOCK, &args![reference]);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_f3c0, lock_effect_copy(Ptr) -> u32),
        entry!(0x0080_f470, lock_effect_start(Ptr)),
    ]
}
