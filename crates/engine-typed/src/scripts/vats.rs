//! The VATS value script functions: the condition function that answers one VATS value, and the
//! script command that parses its two arguments and calls it.

use super::script_args::ScriptArgs;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_load64;
use engine_core::{args, typed_call, Engine};

/// The VATS singleton (`thiscall` target of `0044ddc0` and `009c71c0`).
const VATS: u32 = 0x011f_2250;
/// The player character pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `"GetVATSValue %d, %d -> %0.2f"`.
const DEBUG_FORMAT: u32 = 0x0103_4044;
/// `VATS::GetCurrentAction` (`009c71c0`) and the VATS menu's action data (`007f5280`).
const VATS_CURRENT_ACTION: u32 = 0x009c_71c0;
const MENU_ACTION: u32 = 0x007f_5280;
/// The form list's contains test (`005f65d0`, `RET 4`).
const LIST_CONTAINS: u32 = 0x005f_65d0;
/// `CombatUtilities::GetDistanceBetweenFacingActors` (`009a64d0`, cdecl: actor, other, 0).
const DISTANCE_BETWEEN_FACING_ACTORS: u32 = 0x009a_64d0;
/// `0058cba0` (`RET 4`): whether the object has the flag.
const HAS_FLAG: u32 = 0x0058_cba0;
/// `Interface::IsConsoleVisible` (`00703d50`) and the console print (`00703c00`).
const IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
const CONSOLE_PRINT: u32 = 0x0070_3c00;

/// 1.0 or 0.0 from a byte test, as the code builds it (`FLD1`/`FLDZ`, a `float` local, then
/// `FSTP double`).
#[inline]
fn one_or_zero(value: bool) -> f64 {
    if value {
        1.0
    } else {
        0.0
    }
}

/// `005f65d0` on the form's list (`00500940`) with the address of a local holding `item`.
fn form_list_contains(e: &mut Engine, form: u32, item: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        let list = typed_call!(FAMILY, 0x0050_0940, super::run::plus_18(e, Ptr::new(form)));
        e.call(LIST_CONTAINS, &args![list, slot]).bool()
    })
}

// Typed from 00594e40
/// `FOScriptFunctions::GetVATSValueConditionFunction` (`cdecl`, four words, answer in `AL`;
/// the first word is not read). The result starts at 0. The action is VATS's current action in
/// mode 4, the menu's in modes 2 and 3, none otherwise; with an action and `value` from 0 to
/// 0x11, the result is set for that value and the answer is true:
/// - 0: 1.0 when `form` is the action's target (action[+0x14] +0x30);
/// - 1: 1.0 when that target is in `form`'s list;
/// - 2: 1.0 when the action's actor (+0xc) has a base form and `form`'s slot +0x10c answers
///   false for it;
/// - 3: 1.0 when the actor's base form is in `form`'s list;
/// - 4: the distance between the player and the actor;
/// - 5, 6: 1.0 when `form` is the word at +0x10, at +0;
/// - 7: the byte at +4 as 1.0 or 0.0;
/// - 8, 11, 12, 13, 14: the target data's flag 4, 0x10, 0x40, 0x20, 0x80 as 1.0 or 0.0;
/// - 9: 1.0 when the target data's word at +0x50 is set and `form`'s slot +0x10c answers
///   false for it; 10: 1.0 when it is in `form`'s list;
/// - 15: 1.0 when `form` is the first word of the target, or when there is no target and no
///   `form`;
/// - 16: the byte at +6 as 1.0 or 0.0, then 1.0 when the byte at +0x24 is set;
/// - 17: the byte at +7 as 1.0 or 0.0.
///
/// With the console open the value is printed.
pub fn get_vats_value_condition_function(
    e: &mut Engine,
    _unused_0: u32,
    value: i32,
    form: u32,
    result: Ptr,
) -> bool {
    let result = result.addr();
    e.mem.set_f64(result, 0.0);
    let mut answered = false;
    let action = if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 4 {
        e.call(VATS_CURRENT_ACTION, &args![VATS]).u32()
    } else if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 2
        || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 3
    {
        e.call(MENU_ACTION, &args![]).u32()
    } else {
        0
    };
    if action != 0 && (0..0x12).contains(&value) {
        let target_data = |e: &Engine| e.mem.u32(action + 0x14);
        match value {
            0 => {
                let target = e.mem.u32(target_data(e) + 0x30);
                if form != 0 && form == target {
                    e.mem.set_f64(result, 1.0);
                }
            }
            1 => {
                let target = e.mem.u32(target_data(e) + 0x30);
                if form != 0 && target != 0 && form_list_contains(e, form, target) {
                    e.mem.set_f64(result, 1.0);
                }
            }
            2 => {
                if form != 0 && e.mem.u32(action + 0xc) != 0 {
                    let actor = e.mem.u32(action + 0xc);
                    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor)) != 0 {
                        let actor = e.mem.u32(action + 0xc);
                        let base =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
                        if !e.vcall(form, 0x10c, &args![base]).bool() {
                            e.mem.set_f64(result, 1.0);
                        }
                    }
                }
            }
            3 => {
                if e.mem.u32(action + 0xc) != 0 && form != 0 {
                    let actor = e.mem.u32(action + 0xc);
                    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
                    if form_list_contains(e, form, base) {
                        e.mem.set_f64(result, 1.0);
                    }
                }
            }
            4 => {
                let player = e.global::<u32>(PLAYER_POINTER);
                let actor = e.mem.u32(action + 0xc);
                let distance = e
                    .call(DISTANCE_BETWEEN_FACING_ACTORS, &args![player, actor, 0u32])
                    .f64();
                e.mem.set_f64(result, distance);
            }
            5 => {
                if form == e.mem.u32(action + 0x10) {
                    e.mem.set_f64(result, 1.0);
                }
            }
            6 => {
                if form == e.mem.u32(action) {
                    e.mem.set_f64(result, 1.0);
                }
            }
            7 => {
                let set = e.mem.u8(action + 4) != 0;
                e.mem.set_f64(result, one_or_zero(set));
            }
            9 => {
                if form != 0 && e.mem.u32(target_data(e) + 0x50) != 0 {
                    let item = e.mem.u32(target_data(e) + 0x50);
                    if !e.vcall(form, 0x10c, &args![item]).bool() {
                        e.mem.set_f64(result, 1.0);
                    }
                }
            }
            10 => {
                if e.mem.u32(target_data(e) + 0x50) != 0 && form != 0 {
                    let item = e.mem.u32(target_data(e) + 0x50);
                    if form_list_contains(e, form, item) {
                        e.mem.set_f64(result, 1.0);
                    }
                }
            }
            8 | 11 | 12 | 13 | 14 => {
                let flag: u32 = match value {
                    8 => 4,
                    11 => 0x10,
                    12 => 0x40,
                    13 => 0x20,
                    _ => 0x80,
                };
                let data = target_data(e);
                let set = e.call(HAS_FLAG, &args![data, flag]).bool();
                e.mem.set_f64(result, one_or_zero(set));
            }
            15 => {
                if e.mem.u32(target_data(e) + 0x30) != 0 {
                    let target = e.mem.u32(target_data(e) + 0x30);
                    if e.call(0x0044_6390, &args![target]).u32() == form {
                        e.mem.set_f64(result, 1.0);
                    }
                } else if form == 0 {
                    e.mem.set_f64(result, 1.0);
                }
            }
            16 => {
                let set = e.mem.u8(action + 6) != 0;
                e.mem.set_f64(result, one_or_zero(set));
                let combined = if e.mem.u8(action + 0x24) != 0 {
                    1.0
                } else {
                    x87_load64(e.mem.u64(result))
                };
                e.mem
                    .set_u64(result, x87_load64(combined.to_bits()).to_bits());
            }
            _ => {
                let set = e.mem.u8(action + 7) != 0;
                e.mem.set_f64(result, one_or_zero(set));
            }
        }
        answered = true;
    }
    if e.call(IS_CONSOLE_VISIBLE, &args![]).bool() {
        let shown = x87_load64(e.mem.u64(result));
        e.call(CONSOLE_PRINT, &args![DEBUG_FORMAT, value, form, shown]);
    }
    answered
}

// Typed from 00594dc0
/// `FOScriptFunctions::GetVATSValueFunction`, the `GetVATSValue` script command: parses its two
/// word arguments (both starting at 0) and answers `get_vats_value_condition_function` with
/// `thisObj`, the two words and the result pointer; false when they do not parse.
pub fn get_vats_value_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value, form]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    e.call(
        0x0059_4e40,
        &args![a.this_obj.addr(), value as i32, form, a.result],
    )
    .bool()
}
