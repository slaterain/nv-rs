//! `SHOWOFF-NVSE/functions/SO_fn_Misc.h` (ShowOff NVSE 1.84 at 3df48c8), the commands built so
//! far: a reference disabled past its enable parent (`DisableAlt`), an actor's crippled limbs
//! (`IsLimbCrippled`) and its carry weight with its perks (`GetCalculatedMaxCarryWeight`), and a
//! reference's enable parent set, changed or removed (`SetEnableParent`).
//!
//! `IsLimbCrippled`'s structure is credited by ShowOff to JIP LN NVSE's `CrippleLimb` (JIP LN
//! NVSE, GPL-3.0).
//!
//! Where ShowOff reads through a null pointer (a game crash) the port answers 0:
//! `IsLimbCrippled` and `GetCalculatedMaxCarryWeight` with no reference.
//!
//! `SetEnableParent` takes what ShowOff takes but does not follow its code: it changes the two
//! records the exe links a child and its enable parent with (`ExtraEnableStateParent`, type
//! 0x37, on the child; `ExtraEnableStateChildren`, type 0x38, the list on the parent) with the
//! exe's own functions for them.

use super::Handlers;
use crate::{game, ShowOff};
use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use nvse::commands::Read;
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_LIMB_CRIPPLED, Some(is_limb_crippled), Some(is_limb_crippled_eval)),
    (GET_CALCULATED_MAX_CARRY_WEIGHT, Some(get_calculated_max_carry_weight), Some(get_calculated_max_carry_weight_eval)),
    (DISABLE_ALT, Some(disable_alt), None),
    (SET_ENABLE_PARENT, Some(set_enable_parent), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_LIMB_CRIPPLED: u32 = 0x3cc7;
pub(crate) const GET_CALCULATED_MAX_CARRY_WEIGHT: u32 = 0x3ccf;
pub(crate) const DISABLE_ALT: u32 = 0x3ce3;
pub(crate) const SET_ENABLE_PARENT: u32 = 0x3d30;

/// The game's `Disable` command (`Script::DisableFunction`, 005c45e0, `cdecl`, the command's
/// eight words).
const DISABLE: u32 = 0x005c_45e0;
/// The seam of DisableAlt's patch: `DisableFunction`'s branch on the reference's enable parent
/// (`0x5C465D`, `je 0x5C4740`), which ShowOff makes a plain jump while the command runs.
const ENABLE_PARENT_CHECK: SiteSlot = SiteSlot::new(Owner::ShowOff, 0x005c_465d);

/// The hook in, with ShowOff answering "installed": the seam answers only while `DisableAlt`
/// runs ([`ShowOff::disable_alt`]).
pub fn install_hooks(e: &mut Engine) {
    e.on_site(ENABLE_PARENT_CHECK, enable_parent_check);
}

/// The seam: with `DisableAlt` running, `DisableFunction` takes its disable path as if the
/// reference had no enable parent (ShowOff's `WriteRelJump(0x5C465D, 0x5C4740)`).
fn enable_parent_check(e: &mut Engine, _: &[u32]) -> Option<u32> {
    e.ext_get::<ShowOff>()
        .is_some_and(|s| s.disable_alt)
        .then_some(1)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Misc.h:
// Cmd_DisableAlt_Execute.
/// The game's `Disable` on the same words, its check of an enable parent passed over: the patch
/// in place for the call only, then undone ([`ShowOff::disable_alt`]); `Disable`'s answer.
fn disable_alt(e: &mut Engine, w: &[u32]) -> Ret {
    e.ext::<ShowOff>().disable_alt = true;
    let done = e.call(DISABLE, w).bool();
    e.ext::<ShowOff>().disable_alt = false;
    handled(done)
}

/// The limbs' condition actor values (`kAVCode_PerceptionCondition` 0x19 to
/// `kAVCode_BrainCondition` 0x1F), and the highest limb index the command takes (6).
const FIRST_LIMB: u32 = 0x19;
const LAST_LIMB: u32 = 0x1f;
const LAST_LIMB_INDEX: u32 = 6;
/// "Any limb" (the default when no limb is given).
const ANY_LIMB: u32 = u32::MAX;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Misc.h:
// Cmd_IsLimbCrippled_Eval.
/// For an actor (`IS_ACTOR`): 1 when the limb's condition (0 the head to 6 the brain, by its
/// actor value `GetActorValue`) is at or below the threshold, or for -1 when any limb's is; 0
/// for a limb above 6, none at or below, no reference or a reference that is no actor. The
/// threshold compares as a `float`.
fn limb_crippled(e: &mut Engine, this_obj: u32, limb: u32, threshold: u32) -> f64 {
    if this_obj == 0 || !game::is_actor(e, this_obj) {
        return 0.0;
    }
    let threshold = threshold as f32;
    let at_or_below = |e: &mut Engine, code: u32| {
        let value = e
            .vcall(this_obj + game::AV_OWNER, game::GET_ACTOR_VALUE, &args![code])
            .f64() as f32;
        value <= threshold
    };
    let crippled = if limb == ANY_LIMB {
        (FIRST_LIMB..=LAST_LIMB).any(|code| at_or_below(e, code))
    } else {
        limb <= LAST_LIMB_INDEX && at_or_below(e, FIRST_LIMB + limb)
    };
    f64::from(u8::from(crippled))
}

fn is_limb_crippled_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = limb_crippled(e, a.this_obj, a.arg1, a.arg2);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Misc.h:
// Cmd_IsLimbCrippled_Execute.
/// The optional limb (-1, any, without it) and threshold (0 without it) read, then the eval's
/// answer; a failed read answers 0.
fn is_limb_crippled(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let v = limb_crippled(e, a.this_obj, read.int(0, ANY_LIMB), read.int(1, 0));
        a.set_result(e, v);
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Misc.h:
// Cmd_GetCalculatedMaxCarryWeight_Eval.
/// An actor's (`IS_ACTOR`) carry weight with its perks applied (the game's
/// `Actor::GetMaxCarryWeightPerkModified`); 0 for no reference or a reference that is no actor.
fn calculated_max_carry_weight(e: &mut Engine, this_obj: u32) -> f64 {
    if this_obj == 0 || !game::is_actor(e, this_obj) {
        return 0.0;
    }
    e.call(game::MAX_CARRY_WEIGHT, &args![this_obj]).f64()
}

fn get_calculated_max_carry_weight_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = calculated_max_carry_weight(e, a.this_obj);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Misc.h:
// Cmd_GetCalculatedMaxCarryWeight_Execute.
fn get_calculated_max_carry_weight(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let v = calculated_max_carry_weight(e, a.this_obj);
    a.set_result(e, v);
    handled(true)
}

/// The exe's enable parent functions (`thiscall`): a reference's parent
/// (`TESObjectREFR::GetEnableParent` 0056a9f0); and on an extra data list, a child taken out of
/// the parent's children (0041dda0: the children's record dropped once empty), the parent's
/// record set or removed (0041da40: a null parent removes it, an existing record keeps its flags,
/// a new one's are 0), and a child added to the children (0041dcd0: the record made when there is
/// none, a child already there not added twice).
const GET_ENABLE_PARENT: u32 = 0x0056_a9f0;
const REMOVE_ENABLE_STATE_CHILD: u32 = 0x0041_dda0;
const SET_ENABLE_PARENT_RECORD: u32 = 0x0041_da40;
const ADD_ENABLE_STATE_CHILD: u32 = 0x0041_dcd0;

// After ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Misc.h:
// Cmd_SetEnableParent_Execute (its arguments and what it accepts); the changes to the records
// are the exe's own steps: TESObjectREFR's parent setter 0056aa10 (0041dda0 on the old parent,
// then 0041da40) without its refusal of a parent that does not persist, which ShowOff does not
// have, and the child then added to the new parent's children with 0041dcd0, as
// TESObjectREFR::PostDuplicateProcess (0055b9c0) does.
/// The calling reference's enable parent becomes the reference given (any reference, as ShowOff
/// takes it, the reference itself or one below it too): the reference is taken out of its old
/// parent's children (their record dropped once empty), the new parent stored (the record's
/// flags kept, a new record's 0) and the reference added to the new parent's children, once.
/// Without a reference given, an old parent is removed the same way. A form that is no reference
/// (ShowOff writes into it as one), a failed read or no calling reference: nothing changes. The
/// result is not written, and nothing is saved (the save keeps no enable parent records).
fn set_enable_parent(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let (this, parent) = (a.this_obj, read.form(0));
    if !read.ok || this == 0 || (parent != 0 && !game::is_reference(e, parent)) {
        return handled(true);
    }
    let old = e.call(GET_ENABLE_PARENT, &args![this]).u32();
    if parent == 0 && old == 0 {
        return handled(true);
    }
    if old != 0 {
        e.call(
            REMOVE_ENABLE_STATE_CHILD,
            &args![old + game::REFR_EXTRA_LIST, this],
        );
    }
    e.call(
        SET_ENABLE_PARENT_RECORD,
        &args![this + game::REFR_EXTRA_LIST, parent],
    );
    if parent != 0 {
        e.call(
            ADD_ENABLE_STATE_CHILD,
            &args![parent + game::REFR_EXTRA_LIST, this],
        );
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_misc_tests.rs"]
mod tests;
