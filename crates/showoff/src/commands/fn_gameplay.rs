//! `SHOWOFF-NVSE/functions/SO_fn_Gameplay.h` (ShowOff NVSE 1.84 at 3df48c8), the commands built
//! so far: whether a weapon, or an actor's equipped weapon, is melee or ranged (`IsWeaponMelee`,
//! `IsEquippedWeaponMelee`, `IsEquippedWeaponRanged`), whether an actor is aiming or blocking
//! (`IsAiming`, `IsBlockingOrAiming`), a weapon's flags read and written (`GetWeaponHasFlag`,
//! `SetWeaponFlag`), an actor base's flags read (`GetActorHasBaseFlag`), a reference's or a
//! cell's owner set for the run (`SetOwnershipTemp`), and the level-up menu's points
//! (`GetLevelUpMenuPoints`).

use super::Handlers;
use crate::game;
use engine_core::prelude::*;
use nvse::commands::{dynamic_cast, rtti, Read};
use nvse::{handled, CommandArgs, EvalArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (IS_WEAPON_MELEE, Some(is_weapon_melee), Some(is_weapon_melee_eval)),
    (IS_EQUIPPED_WEAPON_MELEE, Some(is_equipped_weapon_melee), Some(is_equipped_weapon_melee_eval)),
    (IS_EQUIPPED_WEAPON_RANGED, Some(is_equipped_weapon_ranged), Some(is_equipped_weapon_ranged_eval)),
    (GET_WEAPON_HAS_FLAG, Some(get_weapon_has_flag), Some(get_weapon_has_flag_eval)),
    (GET_ACTOR_HAS_BASE_FLAG, Some(get_actor_has_base_flag), Some(get_actor_has_base_flag_eval)),
    (GET_LEVEL_UP_MENU_POINTS, Some(get_level_up_menu_points), None),
    (SET_WEAPON_FLAG, Some(set_weapon_flag), None),
    (SET_OWNERSHIP_TEMP, Some(set_ownership_temp), None),
    (IS_AIMING, Some(is_aiming), None),
    (IS_BLOCKING_OR_AIMING, Some(is_blocking_or_aiming), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const IS_WEAPON_MELEE: u32 = 0x3c9d;
pub(crate) const IS_EQUIPPED_WEAPON_MELEE: u32 = 0x3c9e;
pub(crate) const IS_EQUIPPED_WEAPON_RANGED: u32 = 0x3ca0;
pub(crate) const GET_WEAPON_HAS_FLAG: u32 = 0x3cdf;
pub(crate) const GET_ACTOR_HAS_BASE_FLAG: u32 = 0x3ce0;
pub(crate) const GET_LEVEL_UP_MENU_POINTS: u32 = 0x3ce6;
pub(crate) const SET_WEAPON_FLAG: u32 = 0x3d0f;
pub(crate) const SET_OWNERSHIP_TEMP: u32 = 0x3d10;
pub(crate) const IS_AIMING: u32 = 0x3d4a;
pub(crate) const IS_BLOCKING_OR_AIMING: u32 = 0x3d4b;

/// `TESObjectWEAP::eWeaponType` (+0xF4), `weaponFlags1` (+0x100, 8 bits) and `weaponFlags2`
/// (+0x12C, 32 bits), as ShowOff's headers place them; the highest flag the commands take (8 of
/// the first set, 14 of the second).
const WEAPON_TYPE: u32 = 0xf4;
const WEAPON_FLAGS_1: u32 = 0x100;
const WEAPON_FLAGS_2: u32 = 0x12c;
const LAST_WEAPON_FLAG: u32 = 21;

/// `TESObjectWEAP::IsMelee`: its type is 0 to 2 (hand to hand, one-handed and two-handed melee).
fn is_melee(e: &Engine, weapon: u32) -> bool {
    e.mem.u8(weapon + WEAPON_TYPE) <= 2
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsWeaponMelee_Eval.
/// 1 when the form given, or without one the calling reference's base form, is a melee weapon;
/// 0 otherwise, and with neither.
fn weapon_melee(e: &mut Engine, this_obj: u32, form: u32) -> f64 {
    let form = if form != 0 {
        form
    } else if this_obj != 0 {
        e.mem.u32(this_obj + game::BASE_FORM)
    } else {
        return 0.0;
    };
    let weapon = game::as_weapon(e, form);
    f64::from(u8::from(weapon != 0 && is_melee(e, weapon)))
}

fn is_weapon_melee_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = weapon_melee(e, a.this_obj, a.arg1);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsWeaponMelee_Execute.
/// The optional weapon read, then the eval's answer; a failed read answers 0.
fn is_weapon_melee(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let v = weapon_melee(e, a.this_obj, read.form(0));
        a.set_result(e, v);
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsEquippedWeaponMelee_Eval.
/// For an actor (its virtual `IsActor`): 1 when its equipped weapon is a melee weapon, and 1
/// with no weapon equipped (taken as the fists); 0 for a ranged weapon, no reference, or a
/// reference that is no actor. (ShowOff's console line for the fists case prints only with its
/// debug switch, whose command is not built.)
fn equipped_weapon_melee(e: &mut Engine, this_obj: u32) -> f64 {
    if this_obj == 0 || !e.vcall(this_obj, game::IS_ACTOR, &args![]).bool() {
        return 0.0;
    }
    let weapon = game::equipped_weapon(e, this_obj);
    f64::from(u8::from(weapon == 0 || is_melee(e, weapon)))
}

fn is_equipped_weapon_melee_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = equipped_weapon_melee(e, a.this_obj);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsEquippedWeaponMelee_Execute.
fn is_equipped_weapon_melee(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let v = equipped_weapon_melee(e, a.this_obj);
    a.set_result(e, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsEquippedWeaponRanged_Eval.
/// 1 when the reference is an actor (its virtual `IsActor`) whose equipped weapon's type is 3 to
/// 13 (none of the melee and unarmed types); else 0.
fn equipped_weapon_ranged(e: &mut Engine, this_obj: u32) -> f64 {
    if this_obj == 0 || !e.vcall(this_obj, game::IS_ACTOR, &args![]).bool() {
        return 0.0;
    }
    let weapon = game::equipped_weapon(e, this_obj);
    if weapon == 0 {
        return 0.0;
    }
    let kind = e.mem.u8(weapon + WEAPON_TYPE);
    f64::from(u8::from((3..=13).contains(&kind)))
}

fn is_equipped_weapon_ranged_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = equipped_weapon_ranged(e, a.this_obj);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsEquippedWeaponRanged_Execute.
fn is_equipped_weapon_ranged(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    let v = equipped_weapon_ranged(e, a.this_obj);
    a.set_result(e, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_GetWeaponHasFlag_Eval.
/// Flag 0 to 7 of the weapon's first set, 8 to 21 its second's 0 to 13, of the weapon given or
/// the calling reference's base form; 0 for a flag above 21, no weapon, or neither.
fn weapon_has_flag(e: &mut Engine, this_obj: u32, flag: u32, weapon: u32) -> f64 {
    if flag > LAST_WEAPON_FLAG {
        return 0.0;
    }
    let form = if weapon != 0 {
        weapon
    } else if this_obj != 0 {
        e.mem.u32(this_obj + game::BASE_FORM)
    } else {
        return 0.0;
    };
    let weapon = game::as_weapon(e, form);
    if weapon == 0 {
        return 0.0;
    }
    let bit = if flag < 8 {
        u32::from(e.mem.u8(weapon + WEAPON_FLAGS_1)) >> flag
    } else {
        e.mem.u32(weapon + WEAPON_FLAGS_2) >> (flag - 8)
    };
    f64::from(bit & 1)
}

fn get_weapon_has_flag_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = weapon_has_flag(e, a.this_obj, a.arg1, a.arg2);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_GetWeaponHasFlag_Execute.
/// The flag and an optional weapon read; a failed read answers 0.
fn get_weapon_has_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let v = weapon_has_flag(e, a.this_obj, read.int(0, 0), read.form(1));
        a.set_result(e, v);
    }
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_SetWeaponFlag_Execute.
/// Flag 0 to 7 of the first set, 8 to 21 of the second (its 0 to 13) set (any non-zero value) or
/// cleared on the weapon given (a reference's base form) or the calling reference's base form;
/// the result 1. A failed read, a flag above 21 or no weapon: nothing written, the result 0.
fn set_weapon_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let (flag, on, weapon) = (read.int(0, 0), read.int(1, 0) != 0, read.form(2));
    if !read.ok || flag > LAST_WEAPON_FLAG {
        return handled(true);
    }
    let form = game::try_extract_base_form(e, weapon, a.this_obj);
    let weapon = game::as_weapon(e, form);
    if weapon == 0 {
        return handled(true);
    }
    if flag < 8 {
        let bits = e.mem.u8(weapon + WEAPON_FLAGS_1);
        let mask = 1u8 << flag;
        let bits = if on { bits | mask } else { bits & !mask };
        e.mem.set_u8(weapon + WEAPON_FLAGS_1, bits);
    } else {
        let bits = e.mem.u32(weapon + WEAPON_FLAGS_2);
        let mask = 1u32 << (flag - 8);
        let bits = if on { bits | mask } else { bits & !mask };
        e.mem.set_u32(weapon + WEAPON_FLAGS_2, bits);
    }
    a.set_result(e, 1.0);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_GetActorHasBaseFlag_Eval (its split of the flags into two halves is xNVSE's
// GetActorBaseFlagsLow and GetActorBaseFlagsHigh, [`nvse::commands::misc_ref::actor_base_flags`]).
/// Flag 0 to 15 of the actor base's low half, 16 to 31 its high half's 0 to 15, of the actor
/// base given or the calling reference's base form; 0 for a flag above 31, a form that is no
/// actor base, or neither.
fn actor_has_base_flag(e: &mut Engine, this_obj: u32, flag: u32, actor: u32) -> f64 {
    if flag > 31 {
        return 0.0;
    }
    let form = if actor != 0 {
        actor
    } else if this_obj != 0 {
        e.mem.u32(this_obj + game::BASE_FORM)
    } else {
        return 0.0;
    };
    let base = dynamic_cast(e, form, rtti::TES_FORM, rtti::TES_ACTOR_BASE);
    if base == 0 {
        return 0.0;
    }
    let (half, bit) = if flag < 16 {
        (false, flag)
    } else {
        (true, flag - 16)
    };
    let flags = nvse::commands::misc_ref::actor_base_flags(e, base, half);
    f64::from((flags >> bit) & 1)
}

fn get_actor_has_base_flag_eval(e: &mut Engine, w: &[u32]) -> Ret {
    let a = EvalArgs::new(w);
    let v = actor_has_base_flag(e, a.this_obj, a.arg1, a.arg2);
    e.mem.set_f64(a.result, v);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_GetActorHasBaseFlag_Execute.
/// The flag and an optional actor base read; a failed read answers 0.
fn get_actor_has_base_flag(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if read.ok {
        let v = actor_has_base_flag(e, a.this_obj, read.int(0, 0), read.form(1));
        a.set_result(e, v);
    }
    handled(true)
}

/// `ExtraDataList::SetOwnership` (`0x419700`, `thiscall`): the list's `ExtraOwnership` (type
/// 0x21) gets the owner, made and added when there is none.
const SET_OWNERSHIP: u32 = 0x0041_9700;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_SetOwnershipTemp_Execute.
/// The owner given (a reference's base form), or without one the player's base form, must be an
/// NPC, a creature or a faction; it becomes the owner of the cell given, or without a cell the
/// calling reference's, through the game's `ExtraDataList::SetOwnership`: the result 1. The setter
/// marks no change for the save (ShowOff's "non-savebaked"). A failed read,
/// another kind of owner, or neither a cell nor a reference: nothing written, the result 0.
fn set_ownership_temp(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let owner = match read.form(0) {
        0 => {
            let player = e.mem.u32(game::PLAYER);
            e.mem.u32(player + game::BASE_FORM)
        }
        given => given,
    };
    if owner == 0 {
        return handled(true);
    }
    let owner = game::try_get_refr_parent(e, owner);
    if !game::is_actor_alt(e, owner) && e.mem.u8(owner + game::FORM_TYPE) != game::TYPE_FACTION {
        return handled(true);
    }
    let cell = dynamic_cast(e, read.form(1), rtti::TES_FORM, game::RTTI_TES_OBJECT_CELL);
    let list = if cell != 0 {
        cell + game::CELL_EXTRA_LIST
    } else if a.this_obj != 0 {
        a.this_obj + game::REFR_EXTRA_LIST
    } else {
        return handled(true);
    };
    e.call(SET_OWNERSHIP, &args![list, owner]);
    a.set_result(e, 1.0);
    handled(true)
}

/// `LevelUpMenu`'s instance (`LevelUpMenu::GetSingleton`, `0x11D9FDC`) and its counts (ShowOff's
/// `decoding.h`, the exe's `LevelUpMenu::Create` 00784c80 writes them): the skill points and
/// perks assigned (+0x54, +0x58) and to assign (+0x5C, +0x60), and the list of perks the perk
/// page offers (+0xC4, a `tList`: its first item in place).
const LEVEL_UP_MENU: u32 = 0x011d_9fdc;
const ASSIGNED_SKILL_POINTS: u32 = 0x54;
const ASSIGNED_PERKS: u32 = 0x58;
const SKILL_POINTS_TO_ASSIGN: u32 = 0x5c;
const PERKS_TO_ASSIGN: u32 = 0x60;
const PERKS_LIST: u32 = 0xc4;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_GetLevelUpMenuPoints_Execute; the perk count's test of the offered perks from
// FalloutNV.exe 1.4.0.525's LevelUpMenu::Create (00784c80).
/// With the level-up menu open: its skill points (the first argument 0) or perks (non-zero) to
/// assign, or (the second argument non-zero) those assigned so far. The perks to assign are 0
/// while the perk page offers no perk: the exe sets the count to 1 whatever is offered
/// (`0078508c`), then shows no perk page when the list of offered perks is empty (`0078509f`
/// counts it, and with none the menu's `_EndPage` is 0); ShowOff tests the list's first item.
/// No menu, or a failed read: -1.
fn get_level_up_menu_points(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, -1.0);
    let read = Read::of(e, &a);
    if !read.ok {
        return handled(true);
    }
    let (perks, assigned) = (read.int(0, 0) != 0, read.int(1, 0) != 0);
    let menu = e.mem.u32(LEVEL_UP_MENU);
    if menu == 0 {
        return handled(true);
    }
    let count = match (perks, assigned) {
        (true, true) => e.mem.u32(menu + ASSIGNED_PERKS),
        (true, false) if e.mem.u32(menu + PERKS_LIST) == 0 => 0,
        (true, false) => e.mem.u32(menu + PERKS_TO_ASSIGN),
        (false, true) => e.mem.u32(menu + ASSIGNED_SKILL_POINTS),
        (false, false) => e.mem.u32(menu + SKILL_POINTS_TO_ASSIGN),
    };
    a.set_result(e, f64::from(count));
    handled(true)
}

/// `BaseProcess::IsAiming` (vtable +0x404; `HighProcess`'s `008d8840` reads the byte its setter at
/// +0x400 writes).
const PROCESS_IS_AIMING: u32 = 0x404;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsAiming_Execute.
/// 1 when the calling reference is an actor whose process is aiming; else 0 (no reference, not
/// an actor, no process).
fn is_aiming(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj != 0 && game::is_actor(e, a.this_obj) {
        let process = e.mem.u32(a.this_obj + game::BASE_PROCESS);
        if process != 0 {
            let aiming = e.vcall(process, PROCESS_IS_AIMING, &args![]).bool();
            a.set_result(e, f64::from(u8::from(aiming)));
        }
    }
    handled(true)
}

/// `BaseProcess::GetCurrentAnimAction` (vtable +0x3E4, a 16-bit action; `HighProcess`'s
/// `008da230` reads the word at +0x2EC) and its blocking action (7).
const PROCESS_CURRENT_ANIM_ACTION: u32 = 0x3e4;
const ANIM_ACTION_BLOCK: i16 = 7;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Gameplay.h:
// Cmd_IsBlockingOrAiming_Execute.
/// 1 when the calling reference is an actor whose process is aiming, or else whose current
/// animation action is blocking; else 0 (no reference, not an actor, no process).
fn is_blocking_or_aiming(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    if a.this_obj != 0 && game::is_actor(e, a.this_obj) {
        let process = e.mem.u32(a.this_obj + game::BASE_PROCESS);
        if process != 0 {
            let on = e.vcall(process, PROCESS_IS_AIMING, &args![]).bool()
                || e.vcall(process, PROCESS_CURRENT_ANIM_ACTION, &args![]).u32() as i16
                    == ANIM_ACTION_BLOCK;
            a.set_result(e, f64::from(u8::from(on)));
        }
    }
    handled(true)
}

#[cfg(test)]
#[path = "fn_gameplay_tests.rs"]
mod tests;
