//! The quantity menu unit (the Xbox PDB's `fallout/interface/menus/quantitymenu` source): the
//! menu's creation and close, its click, gamepad and idle steps, and the class number. The
//! translation is engine-fallout-interface's `quantitymenu.rs`, which these functions replace at
//! the same addresses.
//!
//! **Native.** The menu's own word (`QuantityMenu::pMe`) and the result callback are read and
//! written in place; the interface manager, the menus root, a menu by class, a setting's text and
//! value and a menu's tile are in place too (the interface unit's [`in_place`] helpers). The tiles'
//! getters and setters are the dispatch family's, `Interface::GetTopMenuID`,
//! `Interface::PlayMenuSound` and `Interface::GetCurrentRenderedMenu` are this family's (through
//! `typed_call!`), and what no family types stays a call by address (the menu file read, the menu
//! from a tile, the tile's depth and visibility preparation, the print, the audio handle, the
//! integer pair helpers, the float-to-int and the fades). JIP LN NVSE's seams at `0x7ABECC`
//! (`ShowQuantityMenu`) and `0x7AC179` (the wheel hook, G69) are kept where the translation has
//! them.
//!
//! **Floats.** The main thread's precision, each step through engine-core's x87 steps in the
//! exe's order (a sum, difference or product kept on the x87 stack keeps its wider exponent; a
//! store to a float rounds it once).

use super::interface_cpp::{in_place, interface_get_top_menu_id};
use super::interface_cpp_p2::interface_play_menu_sound;
use crate::{animation, dispatch, draw_f};
use engine_core::prelude::*;
use engine_core::typed_call;

/// The menu file, the creation failure message, `"UIPopUpMessageWindow"`,
/// `"QM_HowManyText"`, `"QM_Background"`.
const MENU_FILE_TEXT: u32 = 0x0107_58c4;
const CREATION_FAILED_TEXT: u32 = 0x0107_5870;
const POP_UP_SOUND_TEXT: u32 = 0x0107_5770;
const HOW_MANY_TEXT: u32 = 0x0107_5860;
const BACKGROUND_TEXT: u32 = 0x0107_5850;
/// The `double`s `6006.0`, `102.0` (the stacking types the depth is set for) and `255.0`, the
/// `float` `-1.0`.
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const TWO_FIFTY_FIVE_DOUBLE: u32 = 0x0101_e568;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// `QuantityMenu::pMe` (Xbox PDB static): the open menu; `fpResultCallback` (Xbox PDB static):
/// the `cdecl` function `DoClick` gives the chosen count to.
const QUANTITY_MENU: u32 = 0x011d_a618;
const RESULT_CALLBACK: u32 = 0x011d_a614;
/// The game settings: the question text, two button texts, the background alpha.
const QUESTION_TEXT_SETTING: u32 = 0x011d_3ac8;
const LEFT_BUTTON_SETTING: u32 = 0x011d_38b8;
const MIDDLE_BUTTON_SETTING: u32 = 0x011d_29f4;
const BACKGROUND_ALPHA_SETTING: u32 = 0x011d_3bc8;
/// JIP's `ShowQuantityMenu` seam in [`quantity_menu_do_click`] and the wheel hook in
/// [`quantity_menu_do_idle`].
const JIP_QUANTITY_CALLBACK: u32 = 0x007a_becc;
const JIP_WHEEL_HOOK: u32 = 0x007a_c179;
/// The calls by address no family types.
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// The audio object (`BSAudio::GetInstance`: the word at `011f6d98`) and the sound handle's
/// empty destructor (`00483710`, done in place).
const AUDIO: u32 = 0x011f_6d98;
const INT_PAIR_CLAMP: u32 = 0x0064_7b70;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const MENU_INSTANT_FADE_OUT: u32 = 0x00a1_d9e0;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;

/// The open menu.
#[inline]
fn quantity_me(e: &Engine) -> u32 {
    e.global::<u32>(QUANTITY_MENU)
}

/// The tile word at `offset` of the open menu.
#[inline]
fn quantity_tile(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(quantity_me(e).wrapping_add(offset))
}

/// A tile's float trait (`Tile::GetFloat`, the dispatch family's).
#[inline]
fn get_float(e: &mut Engine, tile: u32, id: i32) -> f32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), id)
    )
}

/// [`get_float`] as the double on the x87 stack.
#[inline]
fn get_float64(e: &mut Engine, tile: u32, id: i32) -> f64 {
    f64::from(get_float(e, tile, id))
}

/// `Tile::SetFloat` with the flag 1 (the dispatch family's), the float's bits.
#[inline]
fn set_float(e: &mut Engine, tile: u32, id: i32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), id, f32::from_bits(bits), 1)
    );
}

/// `Tile::SetInt` (the dispatch family's).
#[inline]
fn set_int(e: &mut Engine, tile: u32, id: i32, value: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(tile), id, value as i32)
    );
}

/// `Tile::SetString` with the flag 1 (the dispatch family's).
#[inline]
fn set_string(e: &mut Engine, tile: u32, id: i32, text: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1350,
        dispatch::tile::set_string(e, Ptr::new(tile), id, Ptr::new(text), 1)
    );
}

/// `Tile::GetChildByName` (the dispatch family's).
#[inline]
fn child_by_name(e: &mut Engine, tile: u32, name: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_3da0,
        dispatch::tile::child_by_name(e, Ptr::new(tile), Ptr::new(name))
    )
    .addr()
}

/// `004a8f20`: the smaller of two signed words (the second when they are equal).
#[inline(always)]
fn smaller(a: i32, b: i32) -> i32 {
    if a >= b {
        b
    } else {
        a
    }
}

/// `0040ebd0`: the smaller of two floats as the exe's `FCOMPP` picks it: `b` unless it is above
/// `a` (so `b` for a NaN).
#[inline(always)]
fn smaller_float(a: f32, b: f32) -> f32 {
    if b > a {
        a
    } else {
        b
    }
}

/// `00403e20` on a constant setting object: the setting's value address (its `+4`).
#[inline]
fn setting_value(at: u32) -> u32 {
    at.wrapping_add(4)
}

// Typed from 007abdb0
/// Whether all six tile slots at +0x28 (one word each) are set: false at the first null slot.
pub fn fn_007abdb0(e: &mut Engine, this: Ptr) -> bool {
    let mut index = 0u32;
    while index < 6 {
        let slot = this.addr().wrapping_add(0x28).wrapping_add(index * 4);
        if e.mem.u32(slot) == 0 {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 007abda0
/// The menu class number `0x3f8`, without an object (no `this`).
pub fn fn_007abda0(_e: &mut Engine) -> u32 {
    0x3f8
}

// Typed from 007aba00
/// `QuantityMenu::Create` (Xbox PDB, `cdecl`: count, callback, maximum). Deletes an open menu of
/// the class, notes whether a menu is on top, reads the menu file and takes its menu as `pMe`.
/// For a menu of this class: attaches the tile; with a tile missing prints the failure message
/// and answers 0; otherwise plays `"UIPopUpMessageWindow"`, sets the depth for the two stacking
/// types, gives the tile at +0x28 the count (`0x1004`), `004a8f20(maximum, count)` (`0x1006`),
/// the step `00647b70(count / 20, 1)` rounded down to tens above 10 (`0x1007`), the step
/// `00647b70(count / 4, 1)` (`0x1008`) and `0.0` (`0xff0`), keeps the callback, shows the three
/// setting texts and, with a menu on top, the background alpha (setting `011d3bc8` times 255),
/// and prepares the menu for showing. Returns the root tile. A menu of another class is deleted
/// (when it has a tile) and the result is 0.
pub fn quantity_menu_create(e: &mut Engine, count: i32, callback: u32, maximum: u32) -> u32 {
    let interface = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x007a_bda0, fn_007abda0(e));
    let old = in_place::menu_by_class(e, class as i32);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let on_top = typed_call!(super::FAMILY, 0x0070_23c0, interface_get_top_menu_id(e)) != 0;
    let reader = in_place::menus_root(e, interface);
    let root = e.call(TILE_READ_FILE, &args![reader, MENU_FILE_TEXT]).u32();
    let menu = e.call(TILE_GET_MENU, &args![root]).u32();
    e.set_global(QUANTITY_MENU, menu);
    if quantity_me(e) != 0 {
        let class = e.vcall(quantity_me(e), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x007a_bda0, fn_007abda0(e)) {
            let menu = quantity_me(e);
            e.call(MENU_SET_MENU_TILE, &args![menu, root, 0u32]);
            if !typed_call!(
                super::FAMILY,
                0x007a_bdb0,
                fn_007abdb0(e, Ptr::new(quantity_me(e)))
            ) {
                e.call(PRINT_MESSAGE, &args![CREATION_FAILED_TEXT]);
                return 0;
            }
            e.with_stack(0xc, |e, handle| {
                let audio = e.mem.u32(AUDIO);
                let found = e
                    .call(
                        AUDIO_GET_SOUND_HANDLE_BY_NAME,
                        &args![audio, handle, POP_UP_SOUND_TEXT, 0x121u32],
                    )
                    .u32();
                e.call(SOUND_HANDLE_PLAY, &args![found, 0u32]);
            });
            // `FCOMP double; TEST AH,0x44`: equal (and ordered) to either stacking type.
            let kind = get_float64(e, root, 0xfa7);
            let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
                let again = get_float64(e, root, 0xfa7);
                again == e.global::<f64>(STACKING_TYPE_TWO)
            };
            if matches {
                let depth = e.call(TILE_GET_MAXIMUM_DEPTH, &args![]).f64();
                set_float(e, root, 0xfad, x87_store32(depth));
            }
            let limit = smaller(maximum as i32, count) as u32;
            let mut step = e.call(INT_PAIR_CLAMP, &args![count / 0x14, 1i32]).i32();
            let quarter = e.call(INT_PAIR_CLAMP, &args![count / 4, 1i32]).i32();
            if step > 10 {
                step -= step % 10;
            }
            for (trait_id, value) in [
                (0x1004u32, count as u32),
                (0x1006, limit),
                (0x1007, step as u32),
                (0x1008, quarter as u32),
            ] {
                let tile = quantity_tile(e, 0x28);
                set_int(e, tile, trait_id as i32, value);
            }
            let tile = quantity_tile(e, 0x28);
            set_float(e, tile, 0xff0, 0.0f32.to_bits());
            e.set_global(RESULT_CALLBACK, callback);
            let text = in_place::setting_text(e, QUESTION_TEXT_SETTING);
            let child = child_by_name(e, root, HOW_MANY_TEXT);
            set_string(e, child, 0xfc4, text);
            for (setting, offset) in [
                (LEFT_BUTTON_SETTING, 0x38u32),
                (MIDDLE_BUTTON_SETTING, 0x3c),
            ] {
                let text = in_place::setting_text(e, setting);
                let tile = quantity_tile(e, offset);
                set_string(e, tile, 0xfc4, text);
            }
            if on_top {
                let value = setting_value(BACKGROUND_ALPHA_SETTING);
                let total: f64 = e.global(TWO_FIFTY_FIVE_DOUBLE);
                let alpha = x87_store32(x87_mul(x87_m32(e.mem.u32(value)), total));
                let menu_tile = e.mem.u32(quantity_me(e).wrapping_add(4));
                let background = child_by_name(e, menu_tile, BACKGROUND_TEXT);
                set_float(e, background, 0xfa9, x87_quiet_bits(alpha));
            }
            let menu = quantity_me(e);
            e.call(MENU_PREP_FOR_VISIBILITY, &args![menu, 0u32]);
            return root;
        }
    }
    if quantity_me(e) != 0 && e.mem.u32(quantity_me(e).wrapping_add(4)) != 0 && quantity_me(e) != 0
    {
        let menu = quantity_me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

// Typed from 007abdf0
/// `QuantityMenu::Close` (Xbox PDB, no arguments): with an open menu, gives its tile trait
/// `0x1772` the value 1 and fades it out, at once (`Menu::InstantFadeOut`) when
/// `Interface::GetCurrentRenderedMenu` answers, else `Menu::StartFadeOut`.
pub fn quantity_menu_close(e: &mut Engine) {
    if quantity_me(e) == 0 {
        return;
    }
    let tile = e.mem.u32(quantity_me(e).wrapping_add(4));
    set_int(e, tile, 0x1772, 1);
    let menu = quantity_me(e);
    if e.call(0x0070_7ad0, &args![]).u32() != 0 {
        e.call(MENU_INSTANT_FADE_OUT, &args![menu]);
    } else {
        e.call(MENU_START_FADE_OUT, &args![menu]);
    }
}

/// `DoClick`'s and `DoGamepad`'s step: the tile at +0x28 gets the current value (`0xfc4` of
/// the tile at +0x34) plus `delta`, kept at or above `0.0` (`00404010`) and at or below the
/// count (`0040ebd0` with trait `0x1004`), as `0x1006`, and `0.0` as `0xff0`.
fn step_value(e: &mut Engine, this: Ptr, current: u32, maximum: u32, delta: u32) {
    let sum = x87_store32(x87_add(x87_load32(current), x87_m32(delta)));
    let low = f64::from(typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, f32::from_bits(x87_quiet_bits(sum)), 0.0)
    ));
    let value = f64::from(smaller_float(
        f32::from_bits(x87_store32(low)),
        f32::from_bits(x87_quiet_bits(maximum)),
    ));
    let tile = e.mem.u32(this.addr() + 0x28);
    set_float(e, tile, 0x1006, x87_store32(value));
    let tile = e.mem.u32(this.addr() + 0x28);
    set_float(e, tile, 0xff0, 0.0f32.to_bits());
}

// Typed from 007abe40
/// `QuantityMenu::DoClick` (Xbox PDB; `RET 8`: id, tile; without a tile an id below 6 reads
/// `pTiles[id]`, unused). Reads the current value (`0xfc4` of the tile at +0x34) first. The
/// switch (table `007abf6c`): ids 1 and 2 step the value down and up by 1 (`-1.0` from
/// `01012054`); ids 4 and 5 call the callback (when there is one) with the value converted
/// by `00406d90` for 4 and 0 for 5, then close the menu; id 3 and others do nothing.
pub fn quantity_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let field = e.mem.u32(this.addr() + 0x34);
    let current = x87_store32(get_float64(e, field, 0xfc4));
    let _tile = if tile == 0 && (0..6).contains(&id) {
        e.mem.u32(this.addr().wrapping_add(0x28 + 4 * id as u32))
    } else {
        tile
    };
    match id {
        4 | 5 => {
            if e.global::<u32>(RESULT_CALLBACK) != 0 {
                let chosen = if id == 4 {
                    e.call(FLOAT_TO_INT, &args![x87_quiet_bits(current)]).u32()
                } else {
                    0
                };
                let callback = e.global::<u32>(RESULT_CALLBACK);
                // `0x7ABECC` (JIP LN NVSE's `ShowQuantityMenu`, with JIP installed): JIP's
                // `QuantityMenuCallback` reads this function's id from the caller's frame
                // (`[ebp+8]`), which the call cannot carry; the seam is handed the callback, the
                // count and the id, and an answer means JIP's routine was run (this call skipped).
                let taken = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
                    && e.site(JIP_QUANTITY_CALLBACK, &[callback, chosen, id as u32])
                        .is_some();
                if !taken {
                    e.call(callback, &args![chosen]);
                }
            }
            typed_call!(super::FAMILY, 0x007a_bdf0, quantity_menu_close(e));
        }
        1 | 2 => {
            let tile = e.mem.u32(this.addr() + 0x28);
            let maximum = x87_store32(get_float64(e, tile, 0x1004));
            let delta = if id == 2 {
                1.0f32.to_bits()
            } else {
                x87_quiet_bits(e.global::<u32>(MINUS_ONE_FLOAT))
            };
            step_value(e, this, current, maximum, delta);
        }
        _ => {}
    }
}

/// `DoGamepad`'s step: the value (`0xfc4` of the tile at +0x34), the count (`0x1004`) and
/// the step trait of the tile at +0x28, negated unless `up`.
fn gamepad_step(e: &mut Engine, this: Ptr, step_trait: i32, up: bool) {
    let field = e.mem.u32(this.addr() + 0x34);
    let current = x87_store32(get_float64(e, field, 0xfc4));
    let tile = e.mem.u32(this.addr() + 0x28);
    let maximum = x87_store32(get_float64(e, tile, 0x1004));
    let tile = e.mem.u32(this.addr() + 0x28);
    let step = x87_store32(get_float64(e, tile, step_trait));
    let delta = if up {
        x87_quiet_bits(step)
    } else {
        // `FLD; FCHS; FSTP`: the sign flipped.
        x87_store32(-x87_load32(step))
    };
    step_value(e, this, current, maximum, delta);
}

// Typed from 007abf80
/// `QuantityMenu::DoGamepad` (Xbox PDB; `RET 8`: a button code and an unused word). The
/// switch (table `007ac120`): codes 13 and 14 step the value down and up by trait `0x1008`,
/// codes 15 and 16 by trait `0x1007`. Returns whether the code was handled.
pub fn quantity_menu_do_gamepad(e: &mut Engine, this: Ptr, code: u32, _unused_2: u32) -> bool {
    match code {
        13 | 14 => {
            gamepad_step(e, this, 0x1008, code == 14);
            true
        }
        15 | 16 => {
            gamepad_step(e, this, 0x1007, code == 16);
            true
        }
        _ => false,
    }
}

// Typed from 007ac130
/// `QuantityMenu::DoGamepadUpEvent` (Xbox PDB; `RET 8`: a button code and an unused word):
/// code 10 clicks (vtable +0xc) id 5. Returns whether it did.
pub fn quantity_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    code: u32,
    _unused_2: u32,
) -> bool {
    if code == 10 {
        e.vcall(this.addr(), 0xc, &args![5u32, 0u32]);
        return true;
    }
    false
}

// Typed from 007ac170
/// `QuantityMenu::DoIdle` (Xbox PDB): when `00408820` of the change of the value (`0xfc4` of
/// the tile at +0x34) since `fPrevQuantity` (+0x40) is at or above the step (`0x1007` of
/// the tile at +0x28), plays menu sound 4 and takes the value as `fPrevQuantity`.
pub fn quantity_menu_do_idle(e: &mut Engine, this: Ptr) {
    // `0x7AC179` (JIP LN NVSE's `QttMenuEnableWheelHook`, G69, with the fix row on): a moved
    // mouse wheel clicks the plus or minus button (the menu's slot +0xC) first; the answer is
    // not used. One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(JIP_WHEEL_HOOK, &[this.addr()]);
    }
    let field = e.mem.u32(this.addr() + 0x34);
    let value = get_float64(e, field, 0xfc4);
    let previous = e.mem.u32(this.addr() + 0x40);
    let change = x87_store32(x87_sub(value, x87_m32(previous)));
    let moved = f64::from(typed_call!(
        animation::FAMILY,
        0x0040_8820,
        animation::bone::abs_of(e, f32::from_bits(x87_quiet_bits(change)))
    ));
    let tile = e.mem.u32(this.addr() + 0x28);
    let step = get_float64(e, tile, 0x1007);
    // `FCOMP double; TEST AH,0x41; JP`: on when the step is at or below the change
    // (ordered).
    if step <= moved {
        typed_call!(super::FAMILY, 0x0070_6f30, interface_play_menu_sound(e, 4));
        let field = e.mem.u32(this.addr() + 0x34);
        let value = get_float64(e, field, 0xfc4);
        e.mem.set_u32(this.addr() + 0x40, x87_store32(value));
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007a_bdb0, fn_007abdb0(Ptr) -> bool),
        entry!(0x007a_bda0, fn_007abda0() -> u32),
        entry!(0x007a_ba00, quantity_menu_create(i32, u32, u32) -> u32),
        entry!(0x007a_bdf0, quantity_menu_close()),
        entry!(0x007a_be40, quantity_menu_do_click(Ptr, i32, u32)),
        entry!(0x007a_bf80, quantity_menu_do_gamepad(Ptr, u32, u32) -> bool),
        entry!(0x007a_c130, quantity_menu_do_gamepad_up_event(Ptr, u32, u32) -> bool),
        entry!(0x007a_c170, quantity_menu_do_idle(Ptr)),
    ]
}
