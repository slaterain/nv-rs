//! The small readers and setters the player's update asks every frame (`0093e860`): the settings'
//! values (`00403e20`, `00408d60`, `00403df0`), the audio and controls singletons (`00453a70`,
//! `00877720`), the time (`00457fe0`), the world root (`0045c670`) and a cell's first child
//! (`00558310`), the player's view and control bytes (`004eaf60`, `005a03f0`, `005a03d0`,
//! `005a1e50`, `005721e0`, `004d1360`), the actors' moving tests (`004938e0`, `004997b0`), an
//! animation's speed (`0088b030`), the platform swap (`004b71d0`, `004b7210`, `004b9930`), the
//! world's flag `011c3c0d` (`00456c70`), a weapon's tests (`00525430`, `00524b60`, `006450c0`), a
//! light's and a biped model's flag (`0050d4a0`, `004ad030`). See the family's documentation
//! ([`super`]) for the rules.
//!
//! **Native.** Each reads its word in place; `Controls::GetInstance` (`007fdf30`, the word at
//! `011f35cc`) is read in place; the actor mover's flags (`008846e0`) and a node's child
//! (`0045bc00`) are the AI and multibound families' typed calls. `GetTickCount` is the import.

use super::FAMILY;
use crate::{ai, multibound};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The value a null setting answers (`01202800`: a float of 0 for `00403e20`, a byte of 0 for
/// `00408d60`).
const EMPTY_VALUE: u32 = 0x0120_2800;
/// The audio manager (`011f6d98`), the controls (`011f35cc`), the world root (`011deb7c`).
const AUDIO: u32 = 0x011f_6d98;
const CONTROLS: u32 = 0x011f_35cc;
const WORLD_ROOT: u32 = 0x011d_eb7c;
/// The platform swap: enabled (`011d8a84`), its word (`011d8a80`), its setting (`011d8c4c`).
const PLATFORM_SWAP_ENABLED: u32 = 0x011d_8a84;
const PLATFORM_SWAP_WORD: u32 = 0x011d_8a80;
const PLATFORM_SWAP_SETTING: u32 = 0x011d_8c4c;
/// The world's flag the free flight reads (`011c3c0d`).
const WORLD_FLAG: u32 = 0x011c_3c0d;
/// `GetTickCount`.
const GET_TICK_COUNT: u32 = 0x00fd_f060;
/// The player's control flags (+0x680), its third-person byte (+0x64a), its first-person and
/// third-person temporary bytes (+0x64f, +0x64d), the byte at +0x658, the weight mode (+0x7bc).
const CONTROL_FLAGS: u32 = 0x680;
const THIRD_PERSON: u32 = 0x64a;
const TEMP_FIRST_PERSON: u32 = 0x64f;
const TEMP_THIRD_PERSON: u32 = 0x64d;
const BYTE_658: u32 = 0x658;
const WEIGHT_MODE: u32 = 0x7bc;
/// An animation's speed (+0x114).
const ANIMATION_SPEED: u32 = 0x114;
/// A weapon's type (+0xf4) and its ammunition per shot (the data at +0xf4, +0xe).
const WEAPON_TYPE: u32 = 0xf4;
const AMMO_PER_SHOT: u32 = 0x102;

// Typed from 00403e20
/// A float setting's value: the setting's address +4, or, for no setting, `01202800` set to 0.
pub fn setting_float(e: &mut Engine, setting: u32) -> u32 {
    if setting == 0 {
        e.mem.set_f32(EMPTY_VALUE, 0.0);
        return EMPTY_VALUE;
    }
    setting.wrapping_add(4)
}

// Typed from 00408d60
/// A byte setting's value: the setting's address +4, or, for no setting, `01202800` set to 0.
pub fn setting_byte(e: &mut Engine, setting: u32) -> u32 {
    if setting == 0 {
        e.mem.set_u8(EMPTY_VALUE, 0);
        return EMPTY_VALUE;
    }
    setting.wrapping_add(4)
}

// Typed from 00403df0
/// A string setting's value (its word +4), 0 for no setting.
pub fn setting_string(e: &mut Engine, setting: u32) -> u32 {
    if setting == 0 {
        return 0;
    }
    e.mem.u32(setting.wrapping_add(4))
}

// Typed from 00453a70
/// `BSAudio::GetInstance`: the word at `011f6d98`.
pub fn audio(e: &mut Engine) -> u32 {
    e.mem.u32(AUDIO)
}

// Typed from 00877720
/// `Main`'s controls (`thiscall`, the object unused): `Controls::GetInstance`, the word at
/// `011f35cc`.
pub fn controls(e: &mut Engine, _this: u32) -> u32 {
    e.mem.u32(CONTROLS)
}

// Typed from 00457fe0
/// The time in milliseconds (`GetTickCount`).
pub fn ticks(e: &mut Engine) -> u32 {
    e.call(GET_TICK_COUNT, &args![]).u32()
}

// Typed from 0045c670
/// The world's root node: the word at `011deb7c`.
pub fn world_root(e: &mut Engine) -> u32 {
    e.mem.u32(WORLD_ROOT)
}

// Typed from 00558310
/// A cell's (a node's) first child: the node's child 0 (`0045bc00`).
pub fn first_child(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_bc00,
        multibound::getters::node_child(e, Ptr::new(node), 0)
    )
}

// Typed from 004eaf60
/// The player's third-person byte (+0x64a).
pub fn third_person(e: &mut Engine, player: u32) -> u8 {
    e.mem.u8(player.wrapping_add(THIRD_PERSON))
}

// Typed from 005a03f0
/// Whether the player's control flags (+0x680) hold any bit of `mask`. With xNVSE's
/// `DisablePlayerControlsAlt` on (its `ModifyPlayerControlFlags`, a jump at `005a03f7`), the mods'
/// disabled controls are ORed in first, only the seven vanilla bits.
pub fn controls_disabled(e: &mut Engine, player: u32, mask: u32) -> bool {
    let flags = u32::from(e.mem.u8(player.wrapping_add(CONTROL_FLAGS)));
    let alt = e.controls_alt();
    if alt != 0 {
        return (flags | (alt & engine_core::extend::controls_alt::VANILLA)) & mask != 0;
    }
    flags & mask != 0
}

// Typed from 005a03d0
/// The player's control flags byte (+0x680).
pub fn control_flags(e: &mut Engine, player: u32) -> u8 {
    e.mem.u8(player.wrapping_add(CONTROL_FLAGS))
}

// Typed from 005a1e50
/// The player's byte at +0x658.
pub fn byte_658(e: &mut Engine, player: u32) -> u8 {
    e.mem.u8(player.wrapping_add(BYTE_658))
}

// Typed from 005721e0
/// Whether the player is in a temporary view: first person (+0x64f) or third person (+0x64d).
pub fn temporary_view(e: &mut Engine, player: u32) -> bool {
    e.mem.u8(player.wrapping_add(TEMP_FIRST_PERSON)) != 0
        || e.mem.u8(player.wrapping_add(TEMP_THIRD_PERSON)) != 0
}

// Typed from 004d1360
/// Whether the player's weight mode (+0x7bc) is 1.
pub fn weight_mode_one(e: &mut Engine, player: u32) -> bool {
    e.mem.u32(player.wrapping_add(WEIGHT_MODE)) == 1
}

// Typed from 004938e0
/// Whether an actor moves: any of the four direction bits of its mover's flags (`008846e0`).
pub fn is_moving(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0088_46e0,
        ai::actor_frame::mover_flags(e, Ptr::new(actor))
    ) & 0xf
        != 0
}

// Typed from 004997b0
/// Whether an actor walks (`008846e0`'s bit 0x400 set and then, asked again, 0x800 clear).
pub fn is_walking(e: &mut Engine, actor: u32) -> bool {
    if typed_call!(
        ai::FAMILY,
        0x0088_46e0,
        ai::actor_frame::mover_flags(e, Ptr::new(actor))
    ) & 0x400
        == 0
    {
        return false;
    }
    typed_call!(
        ai::FAMILY,
        0x0088_46e0,
        ai::actor_frame::mover_flags(e, Ptr::new(actor))
    ) & 0x800
        == 0
}

// Typed from 0088b030
/// An animation's speed (+0x114): the float as the x87 stores it (a signalling NaN quieted).
pub fn set_animation_speed(e: &mut Engine, animation: u32, speed: f32) {
    e.mem.set_u32(
        animation.wrapping_add(ANIMATION_SPEED),
        x87_quiet_bits(speed.to_bits()),
    );
}

// Typed from 004b71d0
/// Whether the platform's buttons are swapped: with the swap enabled (`011d8a84`), its word read
/// (`004b7210`), then whether its setting (`011d8c4c`) is off ([`setting_off`]).
pub fn platform_swap(e: &mut Engine) -> bool {
    if e.mem.u8(PLATFORM_SWAP_ENABLED) == 0 {
        return false;
    }
    typed_call!(FAMILY, 0x004b_7210, platform_swap_word(e));
    typed_call!(FAMILY, 0x004b_9930, setting_off(e, PLATFORM_SWAP_SETTING))
}

// Typed from 004b7210
/// The platform swap's word (`011d8a80`).
pub fn platform_swap_word(e: &mut Engine) -> u32 {
    e.mem.u32(PLATFORM_SWAP_WORD)
}

// Typed from 004b9930
/// Whether a byte setting is off (its byte +4 is 0).
pub fn setting_off(e: &mut Engine, setting: u32) -> bool {
    e.mem.u8(setting.wrapping_add(4)) == 0
}

// Typed from 00456c70
/// The world's flag at `011c3c0d`.
pub fn world_flag(e: &mut Engine) -> u8 {
    e.mem.u8(WORLD_FLAG)
}

// Typed from 00525430
/// Whether an object's word +8 is set (V.A.T.S.'s mode, a weapon's data).
pub fn word_8_set(e: &mut Engine, object: u32) -> bool {
    e.mem.u32(object.wrapping_add(8)) != 0
}

// Typed from 00524b60
/// A weapon's ammunition per shot (its data's byte +0xe).
pub fn ammo_per_shot(e: &mut Engine, weapon: u32) -> u8 {
    e.mem.u8(weapon.wrapping_add(AMMO_PER_SHOT))
}

// Typed from 006450c0
/// Whether a weapon is a melee one: its type (+0xf4, signed) 0 to 2.
pub fn is_melee(e: &mut Engine, weapon: u32) -> bool {
    (0..=2).contains(&(e.mem.u8(weapon.wrapping_add(WEAPON_TYPE)) as i8))
}

// Typed from 0050d4a0
/// Whether a form's flag 0x10 (its word +8) is set.
pub fn flag_10(e: &mut Engine, form: u32) -> bool {
    e.mem.u32(form.wrapping_add(8)) & 0x10 != 0
}

// Typed from 004ad030
/// Whether a biped model's flags (+0x12c) hold 0x2000.
pub fn biped_flag_2000(e: &mut Engine, form: u32) -> bool {
    e.mem.u32(form.wrapping_add(0x12c)) & 0x2000 != 0
}
