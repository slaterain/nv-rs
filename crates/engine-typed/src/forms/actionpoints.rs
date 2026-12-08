//! The action points unit of `fallout shared` (batch forms-002): the attack action an animation
//! maps to, the cost of each action (a table of 22 game settings at `0119baf8`), the weapon's cost
//! and the settings `fActionPointsRunAndGunMult` and `fActionPointsRestoreRate`, each as the exe
//! does it.
//!
//! **Native.** The pure bodies (the action tables and the flag tests) are done in place, and calls
//! inside this batch are `typed_call!`s. The addresses outside it stay calls by address, exactly as
//! the translation makes them: the setting accessors (`00403e20`, `00403df0`), the weapon's byte
//! and float getters (`00446390`, `00821660`) and `BGSEntryPoint::HandleEntryPoint` (`005e58f0`).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the combat and loading threads run
//! these too, so the float maths is the exe's x87 maths (`x87::*`), each result stored as the
//! `f32` the exe stores.

use super::FAMILY;
use engine_core::x87::{x87_m32, x87_mul, x87_quiet, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Returns the address of a float setting's value (`Setting` +4), or of a zeroed scratch float
/// (`01202800`) when the setting pointer is null (`00403e20`, fastcall on the setting).
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
/// Returns a setting's value word (`Setting` +4), or 0 when the setting pointer is null
/// (`00403df0`, fastcall on the setting).
const SETTING_VALUE_WORD: u32 = 0x0040_3df0;
/// The cost settings, one `Setting*` per action, 22 entries (`0119baf8`).
const ACTION_COST_SETTINGS: u32 = 0x0119_baf8;
/// A second table of 22 `Setting*` per action (`0119bb50`), read as words.
const ACTION_WORD_SETTINGS: u32 = 0x0119_bb50;
/// Number of entries in both tables.
const ACTION_COUNT: i32 = 0x16;
/// `fActionPointsRunAndGunMult` (its initializer `00f83410` passes that name, string `0106732c`).
const RUN_AND_GUN_MULT: u32 = 0x011d_5f88;
/// `fActionPointsRestoreRate` (its initializer `00f834a0` passes that name, string `01067384`).
const RESTORE_RATE: u32 = 0x011d_5ff4;
/// Returns the signed byte at +0xF4 of the weapon (`00446390`, fastcall).
const WEAPON_BYTE_F4: u32 = 0x0044_6390;
/// Returns the float at +0x138 of the weapon in ST0 (`00821660`, fastcall).
const WEAPON_FLOAT_138: u32 = 0x0082_1660;
/// `BGSEntryPoint::HandleEntryPoint` (`005e58f0`, cdecl).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The entry point number `0066dce0` passes.
const ENTRY_POINT_NUMBER: u32 = 0x28;
/// The actor `0066dce0` passes to the entry point (`011dea3c`, read as a word; other units name it
/// the player character pointer).
const ENTRY_POINT_ACTOR: u32 = 0x011d_ea3c;
/// The form passed to the entry point when the weapon is null (`011ca278`, read as a word).
const DEFAULT_WEAPON: u32 = 0x011c_a278;

/// `FLD a; FMUL b; FSTP float`: the product rounded once to a float. NaNs follow the x87 rules: a
/// NaN operand comes out quiet; of two NaNs, a quiet one wins over a signalling one, then the
/// larger significand, then the positive one (the shared x87 choice). `a` is loaded (`FLD`,
/// quiet), `b` is the memory operand.
fn multiply(a: f32, b: f32) -> f32 {
    f32::from_bits(x87_store32(x87_mul(
        f64::from(x87_quiet(a)),
        x87_m32(b.to_bits()),
    )))
}

/// The float a setting holds, through `00403e20`.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = e.call(SETTING_FLOAT_ADDRESS, &args![setting]).u32();
    e.mem.f32(value)
}

// Typed from 0066dba0
/// `ActionPoints::GetAttackAction` (Xbox PDB): the action an attack animation number maps to
/// (jump table `0066dc30`): 0, 1, 2 to themselves, 3-4 to 3, 5-7 to 4, 8-11 to 5-8, 13 to 0x13;
/// negative numbers, 12 and 14 and above give 0x16.
pub fn action_points_get_attack_action(_e: &mut Engine, animation: i32) -> i32 {
    match animation {
        0 => 0,
        1 => 1,
        2 => 2,
        3 | 4 => 3,
        5..=7 => 4,
        8 => 5,
        9 => 6,
        10 => 7,
        11 => 8,
        13 => 0x13,
        _ => 0x16,
    }
}

// Typed from 0066dc70
/// The action-point cost of `action`: the float of its setting in the table at `0119baf8`, or 0
/// when `action` is outside 0..22.
pub fn fn_0066dc70(e: &mut Engine, action: i32) -> f32 {
    let mut cost = 0.0f32;
    if (0..ACTION_COUNT).contains(&action) {
        let setting = e.mem.u32(ACTION_COST_SETTINGS + action as u32 * 4);
        cost = x87_quiet(setting_float(e, setting));
    }
    cost
}

// Typed from 0066dca0
/// The cost of `action` (`0066dc70`), multiplied by `fActionPointsRunAndGunMult` when `unscaled`
/// is false.
pub fn fn_0066dca0(e: &mut Engine, action: i32, unscaled: bool) -> f32 {
    let cost = x87_quiet(typed_call!(FAMILY, 0x0066_dc70, fn_0066dc70(e, action)));
    if unscaled {
        return cost;
    }
    let mult = setting_float(e, RUN_AND_GUN_MULT);
    multiply(cost, mult)
}

// Typed from 0066dce0
/// `ActionPoints::GetWeaponAttackActionPoints` (Xbox PDB): the action-point cost of an attack with
/// `weapon`. The action comes from the weapon's signed byte at +0xF4 (`00446390`; 0 without a
/// weapon) through `GetAttackAction`. When the weapon has bit 3 of the word at +0x12C
/// (`0066dd80`), the cost is its float at +0x138 (`00821660`), otherwise the action's cost
/// (`0066dc70`). Entry point 0x28 then adjusts the cost (`BGSEntryPoint::HandleEntryPoint` with
/// the actor at `011dea3c`, the weapon or the form at `011ca278` without one, and the cost's
/// address).
pub fn action_points_get_weapon_attack_action_points(e: &mut Engine, weapon: Ptr) -> f32 {
    let animation = if weapon.is_null() {
        0
    } else {
        e.call(WEAPON_BYTE_F4, &args![weapon]).i32()
    };
    let action = typed_call!(
        FAMILY,
        0x0066_dba0,
        action_points_get_attack_action(e, animation)
    );
    e.with_stack(4, |e, cost| {
        let value = if !weapon.is_null() && typed_call!(FAMILY, 0x0066_dd80, fn_0066dd80(e, weapon))
        {
            x87_quiet(e.call(WEAPON_FLOAT_138, &args![weapon]).f32())
        } else {
            x87_quiet(typed_call!(FAMILY, 0x0066_dc70, fn_0066dc70(e, action)))
        };
        e.mem.set_f32(cost.addr(), value);
        let form = if weapon.is_null() {
            e.global::<u32>(DEFAULT_WEAPON)
        } else {
            weapon.addr()
        };
        let actor: u32 = e.global(ENTRY_POINT_ACTOR);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![ENTRY_POINT_NUMBER, actor, form, cost],
        );
        x87_quiet(e.mem.f32(cost.addr()))
    })
}

// Typed from 0066dd80
/// Whether bit 3 of the word at +0x12C of `weapon` is set.
pub fn fn_0066dd80(e: &mut Engine, weapon: Ptr) -> bool {
    e.mem.u32(weapon.addr() + 0x12c) & 8 != 0
}

// Typed from 0066dda0
/// The value of `fActionPointsRestoreRate`.
pub fn fn_0066dda0(e: &mut Engine) -> f32 {
    x87_quiet(setting_float(e, RESTORE_RATE))
}

// Typed from 0066ddc0
/// The value word of `action`'s setting in the table at `0119bb50` (`00403df0`; its result is left
/// in EAX, which callers use). The index is not range-checked.
pub fn fn_0066ddc0(e: &mut Engine, action: i32) -> u32 {
    let setting = e
        .mem
        .u32(ACTION_WORD_SETTINGS.wrapping_add((action as u32).wrapping_mul(4)));
    e.call(SETTING_VALUE_WORD, &args![setting]).u32()
}

// Typed from 0066dde0
/// `ActionPoints::IsAttackAction` (Xbox PDB): true for actions 0-8, 0x10, 0x11 and 0x13-0x15
/// (byte table `0066de14`).
pub fn action_points_is_attack_action(_e: &mut Engine, action: u32) -> bool {
    matches!(action, 0..=8 | 0x10 | 0x11 | 0x13..=0x15)
}

// Typed from 0066de30
/// `ActionPoints::IsMeleeAttackAction` (Xbox PDB): true for actions 0-2, 0x10, 0x11, 0x14 and 0x15
/// (byte table `0066de64`).
pub fn action_points_is_melee_attack_action(_e: &mut Engine, action: u32) -> bool {
    matches!(action, 0..=2 | 0x10 | 0x11 | 0x14 | 0x15)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0066_dba0, action_points_get_attack_action(i32) -> i32),
        entry!(0x0066_dc70, fn_0066dc70(i32) -> f32),
        entry!(0x0066_dca0, fn_0066dca0(i32, bool) -> f32),
        entry!(
            0x0066_dce0,
            action_points_get_weapon_attack_action_points(Ptr) -> f32
        ),
        entry!(0x0066_dd80, fn_0066dd80(Ptr) -> bool),
        entry!(0x0066_dda0, fn_0066dda0() -> f32),
        entry!(0x0066_ddc0, fn_0066ddc0(i32) -> u32),
        entry!(0x0066_dde0, action_points_is_attack_action(u32) -> bool),
        entry!(0x0066_de30, action_points_is_melee_attack_action(u32) -> bool),
    ]
}
