//! The controls' state the player's update asks every frame (`OSInputGlobals`, the engine's
//! `Controls`): a control's state by its bindings (`00a24660`) through each device's query (the
//! keyboard `00a24180`, the mouse `00a23a50`, the gamepad `00a23e10` and its button masks
//! `00a24080`, the dispatch `00a24560`), a control pressed by code (`00a24280`, the gamepad's
//! `00a23d40`) and a gamepad axis (`00a23390`). See the family's documentation ([`super`]) for the
//! rules.
//!
//! **Native.** One read of each byte the exe reads once; a binding read once per test, as the exe
//! does; the device queries are typed calls. The joysticks' button test (`00a234c0`) and bound key
//! (`00a235f0`) and the C runtime's `abs` (`00ec7d40`) stay by address; `_ftol2_sse` is the C
//! runtime family's typed call. The left stick's dead zone is JIP LN NVSE's when it rewrote it
//! ([`Engine::pad_dead_zone_left`]), as in the translation.

use super::FAMILY;
use crate::crt;
use engine_core::{args, typed_call, Engine};

/// The controls' keyboard state and the previous one (256 bytes each, bit 7 down).
const KEYBOARD_STATE: u32 = 0x18f8;
const KEYBOARD_STATE_PREVIOUS: u32 = 0x19f8;
/// The mouse buttons, the previous ones and the extra flags (one byte each).
const MOUSE_BUTTONS: u32 = 0x1b30;
const MOUSE_BUTTONS_PREVIOUS: u32 = 0x1b44;
const MOUSE_BUTTON_EXTRA: u32 = 0x1b58;
/// The mouse wheel (+0x1b2c), the buttons' swap (+0x1b4c), the flags word (+0x1b92).
const MOUSE_WHEEL: u32 = 0x1b2c;
const MOUSE_SWAPPED: u32 = 0x1b4c;
const CONTROL_FLAGS: u32 = 0x1b92;
/// The first joystick's buttons (+0x64) and hat (+0x54); the joysticks' count (+0x18f4).
const JOYSTICK_BUTTONS: u32 = 0x64;
const FIRST_HAT: u32 = 0x54;
const JOYSTICK_COUNT: u32 = 0x18f4;
/// The bindings: 0x1c a device (keyboard, mouse, joystick) from +0x1b94; the gamepad's at +0x1be8.
const BINDINGS: u32 = 0x1b94;
const BINDING_SLOTS: i32 = 0x1c;
const GAMEPAD_BINDINGS: u32 = 0x1be8;
const UNBOUND: u8 = 0xff;
/// The gamepad's state: buttons, triggers and the left stick, the previous buttons and triggers,
/// and whether a gamepad is active.
const GAMEPAD_BUTTONS: u32 = 0x011f_35ac;
const GAMEPAD_LEFT_TRIGGER: u32 = 0x011f_35ae;
const GAMEPAD_RIGHT_TRIGGER: u32 = 0x011f_35af;
const GAMEPAD_THUMB_LX: u32 = 0x011f_35b0;
const GAMEPAD_THUMB_LY: u32 = 0x011f_35b2;
const GAMEPAD_BUTTONS_PREVIOUS: u32 = 0x011f_35bc;
const GAMEPAD_LEFT_TRIGGER_PREVIOUS: u32 = 0x011f_35be;
const GAMEPAD_RIGHT_TRIGGER_PREVIOUS: u32 = 0x011f_35bf;
const GAMEPAD_ACTIVE: u32 = 0x011f_35c8;
/// The joysticks' button test and bound key, the C runtime's `abs`, the half (`01011588`).
const JOYSTICK_BUTTON_TEST: u32 = 0x00a2_34c0;
const JOYSTICK_BOUND_KEY: u32 = 0x00a2_35f0;
const ABSOLUTE_VALUE: u32 = 0x00ec_7d40;
const HALF: u32 = 0x0101_1588;

/// Whether a gamepad is active.
#[inline]
fn gamepad_active(e: &Engine) -> bool {
    e.mem.u8(GAMEPAD_ACTIVE) != 0
}

/// The byte of a table at `this + offset + index`.
#[inline]
fn at(this: u32, offset: u32, index: i32) -> u32 {
    this.wrapping_add(offset).wrapping_add(index as u32)
}

/// The binding of `slot` on `device`.
#[inline]
fn binding(e: &Engine, this: u32, device: i32, slot: i32) -> u8 {
    e.mem.u8(at(
        this,
        BINDINGS,
        device.wrapping_mul(BINDING_SLOTS).wrapping_add(slot),
    ))
}

/// A state's answer by `mode` from the byte or word now and before: 0 held, 1 went down, 2 went
/// up, 3 changed, anything else false.
#[inline]
fn by_mode(now: bool, before: bool, mode: u32) -> bool {
    match mode {
        0 => now,
        1 => now && !before,
        2 => !now && before,
        3 => now != before,
        _ => false,
    }
}

/// Bit 7 of the byte at `address` set.
#[inline]
fn press(e: &mut Engine, address: u32) {
    let value = e.mem.u8(address);
    e.mem.set_u8(address, value | 0x80);
}

// Typed from 00a24660
/// `OSInputGlobals::GetControlState` (`thiscall`, two words: the control and the mode 0 held,
/// 1 went down, 2 went up, 3 changed). The controls from 0x1c are fixed keys: 0x1c key 1 or the
/// gamepad's control 6 (only the gamepad's with one active), 0x1d key 0x29, 0x1e key 0xb7, each
/// asked as gone down. Below, the gamepad binding's state with a gamepad active, else the sum of
/// the keyboard's and the mouse's bindings' states. Control 0xe (the quick keys' toggle) with a
/// state: when bit 3 of the flags word is set it is cleared and the answer is 0, the bit set again
/// for modes 0 and 1.
pub fn control_state(e: &mut Engine, this: u32, control: i32, mode: u32) -> i32 {
    let gamepad = gamepad_active(e);
    if control >= 0x1c {
        if gamepad {
            return i32::from(
                control == 0x1c && typed_call!(FAMILY, 0x00a2_3e10, gamepad_state(e, this, 6, 1)),
            );
        }
        return match control {
            0x1c => i32::from(
                typed_call!(FAMILY, 0x00a2_4180, keyboard_state(e, this, 1, 1))
                    || typed_call!(FAMILY, 0x00a2_3e10, gamepad_state(e, this, 6, 1)),
            ),
            0x1d => i32::from(typed_call!(
                FAMILY,
                0x00a2_4180,
                keyboard_state(e, this, 0x29, 1)
            )),
            0x1e => i32::from(typed_call!(
                FAMILY,
                0x00a2_4180,
                keyboard_state(e, this, 0xb7, 1)
            )),
            _ => 0,
        };
    }
    let mut total = 0i32;
    if gamepad {
        let key = e.mem.u8(at(this, GAMEPAD_BINDINGS, control));
        total = typed_call!(FAMILY, 0x00a2_4560, device_state(e, this, 3, key, mode));
    } else {
        for device in 0..2 {
            let key = binding(e, this, device, control);
            if key != UNBOUND {
                let state = typed_call!(
                    FAMILY,
                    0x00a2_4560,
                    device_state(e, this, device, key, mode)
                );
                total = total.wrapping_add(state);
            }
        }
    }
    if control == 0xe && total > 0 {
        let flags_at = this.wrapping_add(CONTROL_FLAGS);
        let flags = e.mem.u16(flags_at);
        if flags & 8 != 0 {
            e.mem.set_u16(flags_at, flags ^ 8);
            total = 0;
            if mode <= 1 {
                let flags = e.mem.u16(flags_at);
                e.mem.set_u16(flags_at, flags | 8);
            }
        }
    }
    total
}

// Typed from 00a24560
/// `OSInputGlobals::GetDeviceState` (`thiscall`, three words: the device, the key, the mode): the
/// keyboard (0), the mouse (1), the gamepad (3), nothing (0xff); a device from 2 is joystick
/// `device - 2` when there is one: a key below 0x20 its button test (`00a234c0`), a larger one
/// whether its bound key (`00a235f0`, slot 0) is that key.
pub fn device_state(e: &mut Engine, this: u32, device: i32, key: u8, mode: u32) -> i32 {
    let key_word = i32::from(key);
    match device {
        3 => {
            return i32::from(typed_call!(
                FAMILY,
                0x00a2_3e10,
                gamepad_state(e, this, key_word, mode)
            ))
        }
        0 => {
            return i32::from(typed_call!(
                FAMILY,
                0x00a2_4180,
                keyboard_state(e, this, key_word, mode)
            ))
        }
        1 => {
            return i32::from(typed_call!(
                FAMILY,
                0x00a2_3a50,
                mouse_state(e, this, key_word, mode)
            ))
        }
        0xff => return 0,
        _ => {}
    }
    let joystick = device.wrapping_sub(2);
    if joystick >= e.mem.u32(this.wrapping_add(JOYSTICK_COUNT)) as i32 {
        return 0;
    }
    if key < 0x20 {
        e.call(
            JOYSTICK_BUTTON_TEST,
            &args![this, joystick, u32::from(key), mode],
        )
        .i32()
    } else {
        let bound = e
            .call(JOYSTICK_BOUND_KEY, &args![this, joystick, 0u32])
            .u32();
        i32::from(bound == u32::from(key))
    }
}

// Typed from 00a24180
/// `OSInputGlobals::GetKeyState` (`thiscall`, two words: the key and the mode): bit 7 of the key's
/// byte now and in the previous state, by the mode.
pub fn keyboard_state(e: &mut Engine, this: u32, key: i32, mode: u32) -> bool {
    let now = e.mem.u8(at(this, KEYBOARD_STATE, key)) & 0x80 != 0;
    let before = e.mem.u8(at(this, KEYBOARD_STATE_PREVIOUS, key)) & 0x80 != 0;
    by_mode(now, before, mode)
}

// Typed from 00a23a50
/// `OSInputGlobals::GetMouseState` (`thiscall`, two words: the button and the mode): buttons 8 and
/// 9 the wheel turned up or down; else the button (0 and 1 swapped with the buttons swapped) now
/// and before by the mode, or mode 4 its extra flag (buttons 0 to 7).
pub fn mouse_state(e: &mut Engine, this: u32, button: i32, mode: u32) -> bool {
    if button == 8 || button == 9 {
        let wheel = e.mem.u32(this.wrapping_add(MOUSE_WHEEL)) as i32;
        return (button == 8 && wheel > 0) || (button == 9 && wheel < 0);
    }
    let swapped = e.mem.u32(this.wrapping_add(MOUSE_SWAPPED)) != 0;
    let button = match button {
        0 if swapped => 1,
        1 if swapped => 0,
        other => other,
    };
    let now = e.mem.u8(at(this, MOUSE_BUTTONS, button)) & 0x80 != 0;
    let before = e.mem.u8(at(this, MOUSE_BUTTONS_PREVIOUS, button)) & 0x80 != 0;
    if mode == 4 {
        return (0..=7).contains(&button) && e.mem.u8(at(this, MOUSE_BUTTON_EXTRA, button)) != 0;
    }
    by_mode(now, before, mode)
}

// Typed from 00a23e10
/// `OSInputGlobals::GetGamepadState` (`thiscall`, two words: the control and the mode; false
/// without an active gamepad): 0x13 and 0x14 the left stick's y past the dead zone up or down, 0x16
/// and 0x17 its x; 0x10 and 0x11 the left and right trigger's byte by the mode (3: the byte
/// changed); any other control its button mask ([`button_mask`]) in the buttons now and before by
/// the mode (a pushed stick answers true whatever the mode).
pub fn gamepad_state(e: &mut Engine, this: u32, control: i32, mode: u32) -> bool {
    if !gamepad_active(e) {
        return false;
    }
    let dead_zone = e.pad_dead_zone_left();
    let stick = |e: &Engine, axis: u32| i32::from(e.mem.u16(axis) as i16);
    let mut mask = 0;
    let pushed = match control {
        0x13 => stick(e, GAMEPAD_THUMB_LY) > dead_zone,
        0x14 => stick(e, GAMEPAD_THUMB_LY) < dead_zone.wrapping_neg(),
        0x16 => stick(e, GAMEPAD_THUMB_LX) > dead_zone,
        0x17 => stick(e, GAMEPAD_THUMB_LX) < dead_zone.wrapping_neg(),
        _ => {
            mask = typed_call!(FAMILY, 0x00a2_4080, button_mask(e, this, control as u32));
            false
        }
    };
    let trigger = match control {
        0x10 => Some((GAMEPAD_LEFT_TRIGGER, GAMEPAD_LEFT_TRIGGER_PREVIOUS)),
        0x11 => Some((GAMEPAD_RIGHT_TRIGGER, GAMEPAD_RIGHT_TRIGGER_PREVIOUS)),
        _ => None,
    };
    if let Some((now, before)) = trigger {
        let now = e.mem.u8(now);
        let before = e.mem.u8(before);
        // 3: the two raw bytes, so a pull that moves counts as changed.
        let state = if mode == 3 {
            now != before
        } else {
            by_mode(now != 0, before != 0, mode)
        };
        return pushed || state;
    }
    if pushed {
        return true;
    }
    let now = u32::from(e.mem.u16(GAMEPAD_BUTTONS)) & mask;
    let before = u32::from(e.mem.u16(GAMEPAD_BUTTONS_PREVIOUS)) & mask;
    if mode == 3 {
        return now != before;
    }
    by_mode(now != 0, before != 0, mode)
}

// Typed from 00a24080
/// The gamepad button mask of a control (`thiscall`, one word; the object unused): the exe's table
/// of `XINPUT_GAMEPAD` bits, 0 for the controls without a button.
pub fn button_mask(_e: &mut Engine, _this: u32, control: u32) -> u32 {
    match control {
        1 => 1,
        2 => 2,
        4 => 8,
        5 => 4,
        6 => 0x10,
        7 => 0x20,
        8 => 0x40,
        9 => 0x80,
        10 => 0x1000,
        11 => 0x2000,
        12 => 0x4000,
        13 => 0x8000,
        14 => 0x200,
        15 => 0x100,
        _ => 0,
    }
}

// Typed from 00a24280
/// `OSInputGlobals::SetControlHeld` (`thiscall`, one word: the control, 0 to 12): the first of the
/// keyboard's, the mouse's and the joystick's bindings that is bound (none: nothing), or the
/// gamepad's with one active ([`gamepad_press`]), is pressed: the key's or the button's bit 7 (the
/// mouse's first two swapped with the buttons swapped), a joystick binding from 0x20 the first
/// hat's direction `(binding - 0x20) * 4500`, an opposite direction (difference 9000) moving half
/// way between, a difference of 27000 giving 31500.
pub fn set_control_held(e: &mut Engine, this: u32, control: i32) {
    if control >= 0xd {
        return;
    }
    let mut device = i32::from(binding(e, this, 0, control) == UNBOUND);
    if binding(e, this, device, control) == UNBOUND {
        device += 1;
    }
    if binding(e, this, device, control) == UNBOUND {
        return;
    }
    if gamepad_active(e) {
        device = 3;
    }
    match device {
        0 => {
            let key = binding(e, this, 0, control);
            press(e, at(this, KEYBOARD_STATE, i32::from(key)));
        }
        1 => {
            let button = binding(e, this, 1, control);
            let swapped = e.mem.u32(this.wrapping_add(MOUSE_SWAPPED)) != 0;
            let button = match button {
                0 if swapped => 1,
                1 if swapped => 0,
                other => other,
            };
            press(e, at(this, MOUSE_BUTTONS, i32::from(button)));
        }
        3 => {
            let control = e.mem.u8(at(this, GAMEPAD_BINDINGS, control));
            typed_call!(
                FAMILY,
                0x00a2_3d40,
                gamepad_press(e, this, i32::from(control))
            );
        }
        _ => {
            let key = binding(e, this, device, control);
            if key < 0x20 {
                press(e, at(this, JOYSTICK_BUTTONS, i32::from(key)));
                return;
            }
            let hat_at = this.wrapping_add(FIRST_HAT);
            let old = e.mem.u32(hat_at) as i32;
            let mut direction = (i32::from(key) - 0x20) * 0x1194;
            if old != -1 {
                let difference = old.wrapping_sub(direction);
                if e.call(ABSOLUTE_VALUE, &args![difference]).i32() == 9000 {
                    let scaled = f64::from(difference) * e.mem.f64(HALF);
                    let half =
                        typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, scaled));
                    direction = direction.wrapping_add(crt::low_word(half) as i32);
                } else if e.call(ABSOLUTE_VALUE, &args![difference]).i32() == 27000 {
                    direction = 0x7b0c;
                }
            }
            e.mem.set_u32(hat_at, direction as u32);
        }
    }
}

// Typed from 00a23d40
/// `OSInputGlobals::SetGamepadControlHeld` (`thiscall`, one word; nothing without an active
/// gamepad): the triggers 0x10 and 0x11 full, the left stick's y (0x13, 0x14) and x (0x16, 0x17)
/// pushed all the way, any other control below 0x1d its button mask set in the buttons.
pub fn gamepad_press(e: &mut Engine, this: u32, control: i32) {
    if !gamepad_active(e) {
        return;
    }
    match control {
        0x10 => e.mem.set_u8(GAMEPAD_LEFT_TRIGGER, 0xff),
        0x11 => e.mem.set_u8(GAMEPAD_RIGHT_TRIGGER, 0xff),
        0x13 => e.mem.set_u16(GAMEPAD_THUMB_LY, 0x7fff),
        0x14 => e.mem.set_u16(GAMEPAD_THUMB_LY, 0x8001),
        0x16 => e.mem.set_u16(GAMEPAD_THUMB_LX, 0x7fff),
        0x17 => e.mem.set_u16(GAMEPAD_THUMB_LX, 0x8001),
        _ if control < 0x1d => {
            let mask = typed_call!(FAMILY, 0x00a2_4080, button_mask(e, this, control as u32));
            let buttons = e.mem.u16(GAMEPAD_BUTTONS);
            let [low, high, ..] = mask.to_le_bytes();
            e.mem
                .set_u16(GAMEPAD_BUTTONS, buttons | u16::from_le_bytes([low, high]));
        }
        _ => {}
    }
}

// Typed from 00a23390
/// A joystick's axis value (`thiscall`, two words: the joystick and the axis): axes 1 to 6 the
/// joystick's state words +0 to +0x14 (the 0xa0-byte states from +0x34); 7 to 10 the gamepad's
/// sticks (the signed 16-bit words from `011f35b0`) with a gamepad active, else 0; any other 0.
pub fn axis_value(e: &mut Engine, this: u32, joystick: i32, axis: u32) -> i32 {
    match axis {
        1..=6 => {
            let state = this
                .wrapping_add((joystick as u32).wrapping_mul(0xa0))
                .wrapping_add(0x34);
            e.mem.u32(state.wrapping_add(4 * (axis - 1))) as i32
        }
        7..=10 if gamepad_active(e) => {
            i32::from(e.mem.u16(GAMEPAD_THUMB_LX.wrapping_add(2 * (axis - 7))) as i16)
        }
        _ => 0,
    }
}
