//! `CommandEffect` (the Xbox PDB unit `fallout shared/magic/commandeffect`, translated in
//! `commandeffect.rs`), native: the effect that puts its target under its caster's command,
//! with its copy, start, per-frame update, finish, the commanded actor's init and cleanup, the
//! command's upkeep and a forwarding vtable body.
//!
//! **Native.** Calls into this family go through `typed_call!`; the actor's vtable slots and
//! the package helpers stay by address.
//!
//! **Floats.** The two disposition constants are read as words and quieted; no arithmetic.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `00401290` (named `DetailedActorPathHandler::IsDetailedPathHandler` in the engine map):
/// the base body the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const ALWAYS_TRUE_TARGET: u32 = 0x0040_1290;
/// `operator new` (`00401000`, cdecl: size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `0080b560` (thiscall on a new 0x48-byte block: caster, spell, effect item; unnamed):
/// the `CommandEffect` constructor `Copy` uses.
const CONSTRUCTOR: u32 = 0x0080_b560;
/// `MagicTarget::GetTargetAsActor` (`00822b40`).
const MAGIC_TARGET_GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicCaster::GetCasterAsActor` (`00815410`).
const MAGIC_CASTER_GET_CASTER_AS_ACTOR: u32 = 0x0081_5410;
/// `ActiveEffect::Dispel` (`00804210`, thiscall: one byte).
const ACTIVE_EFFECT_DISPEL: u32 = 0x0080_4210;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `0041ca90` (thiscall on the slot +0x27c object, returns a word; unnamed).
const KIND: u32 = 0x0041_ca90;
/// `00493bb0` (thiscall on the actor, `AL`; unnamed, `animation`).
const ACTOR_TEST: u32 = 0x0049_3bb0;
/// `Actor::IsRunningRunOnce` (`00881570`, `AL`).
const ACTOR_IS_RUNNING_RUN_ONCE: u32 = 0x0088_1570;
/// `004534f0` (thiscall on the actor: the commander; unnamed, `tes`).
const ACTOR_FOLLOW: u32 = 0x0045_34f0;
/// `100.0` (`float`, `01016410`).
const PLUS_HUNDRED: u32 = 0x0101_6410;
/// `-100.0` (`float`, `01024100`).
const MINUS_HUNDRED: u32 = 0x0102_4100;

/// The effect's target as an actor (`00822b40` of `0059bb30`) and its caster as an actor
/// (`00815410` of `0045cd60`), null when missing.
fn actor_and_commander(e: &mut Engine, this: u32) -> (u32, u32) {
    let actor = if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        e.call(MAGIC_TARGET_GET_TARGET_AS_ACTOR, &args![target])
            .u32()
    };
    let commander = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        e.call(MAGIC_CASTER_GET_CASTER_AS_ACTOR, &args![caster])
            .u32()
    };
    (actor, commander)
}

// Typed from 0080b640
/// Unnamed in the engine map (vtable word 01079ae8, just before `CommandEffect::Start`):
/// forwards `this` and one word to `00401290`, a body shared by many slots that ignores both
/// and returns `MOV AL,1`. The wrapper returns that byte.
pub fn fn_0080b640(e: &mut Engine, this: Ptr, argument: u32) -> bool {
    e.call(ALWAYS_TRUE_TARGET, &args![this, argument]).bool()
}

// Typed from 0080b590
/// `CommandEffect::Copy` (Xbox PDB): a new 0x48-byte effect (`operator new`, then
/// `0080b560` with the caster +0x28, spell +8 and effect item +0xc; null when the
/// allocation fails), given this effect's data through `CopyData` (slot +0x44); returns it.
pub fn command_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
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

// Typed from 0080b660
/// `CommandEffect::Start` (Xbox PDB): with a target actor and a caster actor, the actor
/// is put under the caster's command (`InitCommandedActor`).
pub fn command_effect_start(e: &mut Engine, this: Ptr) {
    let (actor, commander) = actor_and_commander(e, this.addr());
    if actor != 0 && commander != 0 {
        typed_call!(
            FAMILY,
            0x0080_b850,
            command_effect_init_commanded_actor(e, actor, commander)
        );
    }
}

// Typed from 0080b6f0
/// `CommandEffect::Update` (Xbox PDB; the `float` argument is not read): with a target
/// actor and a caster actor, the effect is dispelled when the actor's slot +0x22c (with 0)
/// or +0x2e8 is true, otherwise the command is kept up (`0080b8f0`).
pub fn command_effect_update(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let (actor, commander) = actor_and_commander(e, this.addr());
    if actor == 0 || commander == 0 {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() || e.vcall(actor, 0x2e8, &[]).bool() {
        e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
    } else {
        typed_call!(FAMILY, 0x0080_b8f0, fn_0080b8f0(e, actor, commander));
    }
}

// Typed from 0080b7c0
/// `CommandEffect::Finish` (Xbox PDB): with a target actor and a caster actor, the command
/// ends (`CleanupCommandedActor` with 1).
pub fn command_effect_finish(e: &mut Engine, this: Ptr) {
    let (actor, commander) = actor_and_commander(e, this.addr());
    if actor != 0 && commander != 0 {
        typed_call!(
            FAMILY,
            0x0080_b9e0,
            command_effect_cleanup_commanded_actor(e, actor, commander, 1)
        );
    }
}

// Typed from 0080b850
/// `CommandEffect::InitCommandedActor` (Xbox PDB, cdecl: actor, commander): the actor's
/// slot +0x460 with the commander and 100.0 (`01016410`), its `008d8520` object's slot
/// +0x528 with the commander, its slot +0x3a0 with 1, 100, 0; then, unless the commander
/// is the player, `0041ca90` on the commander's `008d8520` object's slot +0x27c result when
/// it is set.
pub fn command_effect_init_commanded_actor(e: &mut Engine, actor: u32, commander: u32) {
    let disposition = x87_quiet_bits(e.global::<u32>(PLUS_HUNDRED));
    e.vcall(actor, 0x460, &args![commander, disposition]);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(object, 0x528, &args![commander]);
    e.vcall(actor, 0x3a0, &args![1u32, 0x64u32, 0u32]);
    let mut package = 0;
    if commander != e.global::<u32>(PLAYER_POINTER) {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, commander));
        package = e.vcall(object, 0x27c, &[]).u32();
    }
    if package != 0 {
        e.call(KIND, &args![package]);
    }
}

// Typed from 0080b8f0
/// Unnamed (`commandeffect`; cdecl: actor, commander): keeps the command up. Without
/// the actor's `008d8520` object nothing happens; its slot +0x528 gets the commander when
/// slot +0x52c is another. Unless `00493bb0` is true for the actor: when the commander
/// (not the player) has no slot +0x27c object or one whose `0041ca90` kind is 0x12, and
/// the actor has none or is not running a run-once package (`Actor::IsRunningRunOnce`),
/// `004534f0` runs on the actor with the commander.
pub fn fn_0080b8f0(e: &mut Engine, actor: u32, commander: u32) {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return;
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if e.vcall(object, 0x52c, &[]).u32() != commander {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(object, 0x528, &args![commander]);
    }
    if e.call(ACTOR_TEST, &args![actor]).bool() {
        return;
    }
    let mut commander_package = 0;
    if commander != e.global::<u32>(PLAYER_POINTER) {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, commander));
        commander_package = e.vcall(object, 0x27c, &[]).u32();
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let actor_package = e.vcall(object, 0x27c, &[]).u32();
    if commander_package != 0 && e.call(KIND, &args![commander_package]).u32() != 0x12 {
        return;
    }
    if actor_package != 0 && e.call(ACTOR_IS_RUNNING_RUN_ONCE, &args![actor]).bool() {
        return;
    }
    e.call(ACTOR_FOLLOW, &args![actor, commander]);
}

// Typed from 0080b9e0
/// `CommandEffect::CleanupCommandedActor` (Xbox PDB, cdecl: actor, commander, a byte):
/// with the byte set and the actor's `008d8520` object, that object's slot +0x528 gets
/// null; then the actor's slot +0x460 with the commander and -100.0 (`01024100`) and its
/// slot +0x3a0 with 1, -100, 0.
pub fn command_effect_cleanup_commanded_actor(
    e: &mut Engine,
    actor: u32,
    commander: u32,
    release: u8,
) {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 && release != 0 {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(object, 0x528, &args![0u32]);
    }
    let disposition = x87_quiet_bits(e.global::<u32>(MINUS_HUNDRED));
    e.vcall(actor, 0x460, &args![commander, disposition]);
    e.vcall(actor, 0x3a0, &args![1u32, 0xffff_ff9cu32, 0u32]);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_b640, fn_0080b640(Ptr, u32) -> bool),
        entry!(0x0080_b590, command_effect_copy(Ptr) -> u32),
        entry!(0x0080_b660, command_effect_start(Ptr)),
        entry!(0x0080_b6f0, command_effect_update(Ptr, u32)),
        entry!(0x0080_b7c0, command_effect_finish(Ptr)),
        entry!(0x0080_b850, command_effect_init_commanded_actor(u32, u32)),
        entry!(0x0080_b8f0, fn_0080b8f0(u32, u32)),
        entry!(
            0x0080_b9e0,
            command_effect_cleanup_commanded_actor(u32, u32, u8)
        ),
    ]
}
