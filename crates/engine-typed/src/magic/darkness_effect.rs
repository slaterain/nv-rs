//! `DarknessEffect` (the Xbox PDB unit `fallout shared/magic/darknesseffect`, translated in
//! `darknesseffect.rs`), native: the effect that forces its target's 3D into darkness by its
//! modified value, with its constructor and copy, start, finish, load and revert, and the
//! darkness computation they share.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the actor's vtable slots and the renderer stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0082ba60` (thiscall: three words; unnamed): the `ValueModifierEffect` constructor.
const VALUE_MODIFIER_EFFECT_CONSTRUCTOR: u32 = 0x0082_ba60;
/// `DarknessEffect`'s vtable (stored by its constructor).
const DARKNESS_EFFECT_VTABLE: u32 = 0x0107_9d2c;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::FinishInitLoadGame` (`0082cd10`, thiscall: one word).
const VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0082_cd10;
/// `004534f0` (thiscall: one word; unnamed, `tes`): the base `Revert`.
const BASE_REVERT: u32 = 0x0045_34f0;
/// `BSShaderManager::RecursiveSetForcedDarkness` (`00b55b00`, cdecl: node, `float`).
const RECURSIVE_SET_FORCED_DARKNESS: u32 = 0x00b5_5b00;
/// `0043fcd0` (thiscall on the actor, returns a node; unnamed, `modelloader`).
const ACTOR_NODE: u32 = 0x0043_fcd0;
/// `100.0` (`double`, `01017a40`).
const HUNDRED: u32 = 0x0101_7a40;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;
/// `1.0` (`double`, `01012070`).
const ONE: u32 = 0x0101_2070;

/// The darkness of the actor: one minus its value (slot +0xc of its object at +0xa4 with
/// the effect's +0x48 word) over 100, stored as a `float`, raised to 0 when below 0 and
/// lowered to 1 when above 1 (`FCOMP`; NaN stays).
fn darkness(e: &mut Engine, this: u32, actor: u32) -> u32 {
    let value_index = e.mem.u32(this + 0x48);
    let value = e.vcall(actor + 0xa4, 0xc, &args![value_index]).f64();
    let hundred: f64 = e.global(HUNDRED);
    let mut darkness = x87_store32(x87_sub(1.0, x87_div(value, hundred)));
    let zero: f64 = e.global(ZERO);
    // FCOMP; TEST AH,5; JP: raised only when below.
    if x87_load32(darkness) < zero {
        darkness = 0;
    }
    let one: f64 = e.global(ONE);
    // FCOMP; TEST AH,0x41; JNZ: lowered only when above.
    if x87_load32(darkness) > one {
        darkness = 1.0f32.to_bits();
    }
    darkness
}

/// The darkness of a target actor's 3D (slot +0x1d0, when set) set from its value
/// (`RecursiveSetForcedDarkness`).
fn darken(e: &mut Engine, this: u32, actor: u32) {
    if actor == 0 || e.vcall(actor, 0x1d0, &[]).u32() == 0 {
        return;
    }
    let darkness = darkness(e, this, actor);
    let node = e.vcall(actor, 0x1d0, &[]).u32();
    e.call(
        RECURSIVE_SET_FORCED_DARKNESS,
        &args![node, x87_quiet_bits(darkness)],
    );
}

/// The effect's target as an actor (`00822b40` of `0059bb30`), null without a target.
fn target_actor(e: &mut Engine, this: u32) -> u32 {
    if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    }
}

// Typed from 0080c460
/// Unnamed (`darknesseffect`; thiscall, three words): the `DarknessEffect` constructor:
/// the `ValueModifierEffect` part (`0082ba60` with the three words), then its vtable;
/// returns `this`.
pub fn fn_0080c460(e: &mut Engine, this: Ptr, caster: u32, spell: u32, item: u32) -> u32 {
    e.call(
        VALUE_MODIFIER_EFFECT_CONSTRUCTOR,
        &args![this, caster, spell, item],
    );
    e.mem.set_u32(this.addr(), DARKNESS_EFFECT_VTABLE);
    this.addr()
}

// Typed from 0080c4c0
/// `DarknessEffect::Copy` (Xbox PDB): a new 0x4c-byte effect (`operator new`, then
/// `0080c460` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn darkness_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            FAMILY,
            0x0080_c460,
            fn_0080c460(e, Ptr::new(block), caster, spell, item)
        )
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080c570
/// `DarknessEffect::Start` (Xbox PDB): `ValueModifierEffect::Start`, then the target
/// actor's 3D gets its darkness.
pub fn darkness_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this.addr());
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    darken(e, this.addr(), actor);
}

// Typed from 0080c650
/// `DarknessEffect::Finish` (Xbox PDB): `ValueModifierEffect::Finish`, then the target
/// actor's 3D gets its darkness again.
pub fn darkness_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
    let actor = target_actor(e, this.addr());
    darken(e, this.addr(), actor);
}

// Typed from 0080c730
/// Unnamed (`darknesseffect`; cdecl, three words): a new 0x4c-byte `DarknessEffect`
/// (`0080c460` with the three words; null when the allocation fails).
pub fn fn_0080c730(e: &mut Engine, caster: u32, spell: u32, item: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0080_c460,
            fn_0080c460(e, Ptr::new(block), caster, spell, item)
        )
    }
}

// Typed from 0080c7b0
/// `DarknessEffect::FinishInitLoadGame` (Xbox PDB; the word is the actor):
/// `ValueModifierEffect::FinishInitLoadGame`, then the actor's node (`0043fcd0`), when set,
/// gets its darkness.
pub fn darkness_effect_finish_init_load_game(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(
        VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME,
        &args![this, actor],
    );
    let darkness = darkness(e, this.addr(), actor);
    if e.call(ACTOR_NODE, &args![actor]).u32() != 0 {
        let node = e.call(ACTOR_NODE, &args![actor]).u32();
        e.call(
            RECURSIVE_SET_FORCED_DARKNESS,
            &args![node, x87_quiet_bits(darkness)],
        );
    }
}

// Typed from 0080c850
/// `DarknessEffect::Revert` (Xbox PDB; the word is the actor): the base revert
/// (`004534f0`), then the actor's node (`0043fcd0`), when set, gets darkness 1.0.
pub fn darkness_effect_revert(e: &mut Engine, this: Ptr, actor: u32) {
    e.call(BASE_REVERT, &args![this, actor]);
    if e.call(ACTOR_NODE, &args![actor]).u32() != 0 {
        let node = e.call(ACTOR_NODE, &args![actor]).u32();
        e.call(RECURSIVE_SET_FORCED_DARKNESS, &args![node, 1.0f32]);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_c460, fn_0080c460(Ptr, u32, u32, u32) -> u32),
        entry!(0x0080_c4c0, darkness_effect_copy(Ptr) -> u32),
        entry!(0x0080_c570, darkness_effect_start(Ptr)),
        entry!(0x0080_c650, darkness_effect_finish(Ptr)),
        entry!(0x0080_c730, fn_0080c730(u32, u32, u32) -> u32),
        entry!(0x0080_c7b0, darkness_effect_finish_init_load_game(Ptr, u32)),
        entry!(0x0080_c850, darkness_effect_revert(Ptr, u32)),
    ]
}
