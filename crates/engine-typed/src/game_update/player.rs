//! `PlayerCharacter::Update` (`0093e860`), the player's per-frame update on main: the V.A.T.S. and
//! slow-motion bookkeeping and sounds, the cool-downs, the queued weapon attach, the warning
//! timers, a forced activation, the process flags, the view switch, the controlled player, the
//! input (crouch, movement from the keys or the stick, activation, the menus), the camera orbit
//! and idle timers, then the combat, ammunition, item alert and hello timers. See the family's
//! documentation ([`super`]) for the rules.
//!
//! **Native.** The exe's order of work and every call that does work stay the exe's; the player's
//! fields are read and written in place. The controls' state (`00a24660`, every key the update
//! asks, about 30 a frame), the controls' presses and axes (`00a24280`, `00a23390`), the player's
//! control flags (`005a03f0`, with xNVSE's `DisablePlayerControlsAlt`), the moving tests
//! (`004938e0`, `004997b0`), the platform swap (`004b71d0`), the time (`00457fe0`), a node's first
//! child (`00558310`), the cell test (`00425fd0`) and the image-space update (`0086fd90`) are this
//! family's typed calls; the other families' typed functions (the point maths, the interface's
//! menu tests and setters, the actor mover's flags and the actor's update, the process lists'
//! sort, the object lighting, the extra data's sounds and trespass package, the lock level, the
//! form lookup, the float maximum) are their typed calls. The one-instruction readers are read in
//! place: a setting's value (`00403e20`, `00408d60`, `00403df0`, `0043d4d0`: the word at +4), the
//! audio, controls and world root singletons (`00453a70`, `00877720`, `0045c670`), a reference's
//! cell, position and extra list (`008d6f30`, `00436aa0`, `005d43c0`), a cell's reference list
//! (`009604f0`), a form's type (`00401170`), the frame timer's seconds (`0084d030`), the player's
//! bytes (`004eaf60`, `005a03d0`, `005a1e50`, `005721e0`, `004d1360`), the world's flag
//! (`00456c70`), V.A.T.S.'s mode (`00525430`), a weapon's tests (`00524b60`, `006450c0`), a form's
//! flags (`0050d4a0`, `004ad030`, `004b9930`), a matrix's address (`006a9540`), a reference's words
//! (`004f8960`, `005a2030`) and an animation's speed (`0088b030`, stored as the x87 does).
//!
//! The player's per-frame steps of [`player_steps`] (its animations and their movement, the
//! temporary views and the view switch, the action list, the picked and dropped references, the
//! controller's bodies, the border region, the combat state, the greeting timer, its small readers
//! and the mover's side vector) are this family's typed calls; a reader's float the exe loads
//! through the x87 is quieted as it was by address.
//!
//! What stays by address: the AI family's area (the player's, the actors' and the processes'
//! functions of `engine-fallout-ai` not typed, the AI lane's: `0093a5d0`, `0093a5f0`, `0093a640`,
//! `0093a6f0`, `0093a740`, `0093dd80`, `0093df50`, `0093e750`, `0093e770`, `0093e840`, the player's
//! other update steps from `00943xxx` to `00967xxx`, the actor's from `0088xxxx` to `008dxxxx`), the
//! sounds, V.A.T.S., the menus not yet typed, the activation (`00573170`), the weapon's current
//! ammunition (`00525980`) and the item's mod effect (`004bda70`) (both in `overridable.tsv`), the
//! entry points (`005e58f0`), every virtual call (the slots of the player and its process are the
//! AI family's bodies) and the scope guard (`00404eb0`, `00404ee0`).
//!
//! **JIP LN NVSE and xNVSE.** The three seams inside are kept at the same points: the ammunition
//! switch's weapon test (`0x940998`, JIP's `PCAmmoSwitchHook`), the activation
//! (`0x943279`, JIP's `InteractionDisabled`) and the cells' seen bits (`0x9438f6`, JIP's
//! `UpdateCellsSeenBitsHook`), each asked only where the translation asks it. xNVSE's
//! `DisablePlayerControlsAlt` reads (running, aiming, jumping, waiting, V.A.T.S.) are made at the
//! same tests, and the gamepad's dead zones are JIP's when it rewrote them.
//!
//! **Floats.** Main only (24-bit x87 precision). A single sum, difference or product of two floats
//! (or of a float and a double constant that a float holds exactly: 1.5, 64, 128) is the
//! translation's step: widened to `f64` and rounded once to the `f32` the exe stores, which is the
//! x87's result for every value in the float's normal range. The steps where that is not so go
//! through the x87 helpers at the running thread's precision, in the translation too: the chains
//! the exe keeps on the x87 stack (the camera orbit's zoom, angle and heading), the values it
//! compares without storing (the hello timer's elapsed time and threshold), and the product and
//! quotient that can fall below the float's normal range (the turbo's speed `1 / ratio`, the
//! stick's weighting). The animation speed (`0088b030`) is copied through the x87 and quieted as
//! the exe does. The other floats the exe only copies through `FLD`/`FSTP` (the settings and
//! timers stored into the player's fields and globals, the frame's delta handed to the steps)
//! are copied as they are, as the translation does: a signalling NaN in one is not quieted (the
//! game's settings parser and timers never make one).

use super::{aim, controls, frame, image_space, player_steps, readers, FAMILY};
use crate::magic::{self, magic_target};
use crate::scene;
use crate::{
    ai, animation, cell_refs, dispatch, draw_f, extra_data, forms, interface, multibound, pathing,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player's fields (the AI crate's `PlayerCharacter` and `Actor` layouts).
const F_ACTION_TIMER: u32 = 0x154;
const F_ACTION_VALUE: u32 = 0x150;
const F_MOVER: u32 = 0x190;
const F_PROCESS: u32 = 0x68;
const F_PENETRATION: u32 = 0xb0;
const F_BEAM: u32 = 0x1a0;
const F_ON_ELEVATOR: u32 = 0x205;
const F_QUEUED_WEAPON_ATTACH: u32 = 0x1f0;
const F_STEAL_TIMER: u32 = 0x22c;
const F_PICKPOCKET_TIMER: u32 = 0x234;
const F_GRAB_SPRING: u32 = 0x634;
const F_GRAB_TYPE: u32 = 0x63c;
const F_GRAB_WEIGHT: u32 = 0x640;
const F_THIRD_PERSON_SAVED: u32 = 0x649;
const F_THIRD_PERSON: u32 = 0x64a;
const F_ACTUALLY_THIRD_PERSON: u32 = 0x64b;
const F_WANT_THIRD_PERSON: u32 = 0x64c;
const F_TEMP_THIRD_PERSON: u32 = 0x64d;
const F_TEMP_SWITCH_BACK: u32 = 0x64e;
const F_TEMP_FIRST_PERSON: u32 = 0x64f;
const F_ALWAYS_RUN: u32 = 0x651;
const F_AUTO_MOVE: u32 = 0x652;
const F_SECONDS_RUNNING: u32 = 0x660;
const F_SECONDS_SWIMMING: u32 = 0x664;
const F_SECONDS_SNEAKING: u32 = 0x668;
const F_IN_SNEAK_RANGE: u32 = 0x66c;
const F_BLOCK_ACTIVATE: u32 = 0x681;
const F_BLOCK_ACTIVATE_TIMER: u32 = 0x684;
const F_SORT_TIMER: u32 = 0x6e0;
const F_AI_ACTIVATE: u32 = 0x79a;
const F_RETURN_TO_GOOD_POSITION: u32 = 0x79d;
const F_MUSIC_TYPE: u32 = 0x7b4;
const F_KILL_CAMERA_SETTING: u32 = 0x7c0;
const F_BEING_CHASED: u32 = 0x7c4;
const F_DROP_ANGLE: u32 = 0x870;
const F_LAST_DROP_ANGLE: u32 = 0x874;
const F_TARGETED_3D: u32 = 0xd3c;
const F_TARGET_DISTANT: u32 = 0xd40;
const F_AMMO_SWAP_TIMER: u32 = 0xd50;
const F_COMBAT_TIMER: u32 = 0xd6c;
const F_YIELD_TIMER: u32 = 0xd70;
const F_NIGHT_VISION: u32 = 0xe08;
const F_REPUTATION_UPDATE: u32 = 0xe0c;
const F_SLOW_MO_TIME: u32 = 0xe18;
const F_KILL_CAM_COOLDOWN: u32 = 0xe1c;
const F_IGNORES_TIME_MULTIPLIER: u32 = 0xe20;
const F_TURBO: u32 = 0xe21;
const F_LAST_HELLO: u32 = 0xe24;
const F_CATEYE: u32 = 0xe2d;
const F_SPOTTER: u32 = 0xe2e;
const F_CHECK_FOR_ITEMS: u32 = 0xe30;
/// The player's actor value owner (+0xa4) and magic target (+0x94).
const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
const MAGIC_TARGET_BASE: u32 = 0x94;

/// The singletons and globals the update reads and writes.
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const TES_SINGLETON: u32 = 0x011d_ea10;
const MAIN_SINGLETON: u32 = 0x011d_ea0c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const VATS_OBJECT: u32 = 0x011f_2250;
const GAME_TIMER: u32 = 0x011f_6394;
const IO_MANAGER: u32 = 0x0120_2d98;
const AUDIO: u32 = 0x011f_6d98;
const CONTROLS: u32 = 0x011f_35cc;
const WORLD_ROOT: u32 = 0x011d_eb7c;
const WORLD_FLAG: u32 = 0x011c_3c0d;
const FAST_TRAVEL_REACTOR: u32 = 0x011d_e134;
const CELL_TRACKER: u32 = 0x011c_3b3c;
const ZERO_VECTOR: u32 = 0x011f_426c;
const VATS_SOUND_HANDLE: u32 = 0x011f_6df0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TIMER_RESET: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
const EFFECT_PARAMETER: u32 = 0x0101_7868;
const AXIS_DIVISOR: u32 = 0x0101_7a40;
const LOOK_SCALE: u32 = 0x0101_6ff0;
const HELLO_SCALE: u32 = 0x0101_7b70;
const ORBIT_SCALE: u32 = 0x0102_3128;
const FACE_RELAX: u32 = 0x0101_6248;
const SLOW_MOTION_TIME_SCALE: u32 = 0x0101_7870;
const SLOW_MOTION_ANIMATION_SPEED: u32 = 0x0108_b084;
const AUDIO_LEVEL_LIMIT: u32 = 0x0106_d508;
const KEY_AXIS_LIMIT: u32 = 0x0106_6808;
const CONTROL_COUNTER_LIMIT: u32 = 0x0101_5a38;
const STICK_FACTOR: u32 = 0x0108_b044;
const STICK_REMAP_A: u32 = 0x0101_8238;
const STICK_REMAP_C: u32 = 0x0103_0ff0;
const STICK_REMAP_D: u32 = 0x0101_e2bc;
const STICK_REMAP_E: u32 = 0x0105_3154;
const STICK_THRESHOLD_HIGH: u32 = 0x0107_d1b8;
const STICK_THRESHOLD_LOW: u32 = 0x0102_17d8;
const MARKER_OFFSET_XY: u32 = 0x0102_40c0;
const MARKER_OFFSET_Z: u32 = 0x0102_e430;
const INTERACT_DISTANCE: u32 = 0x0108_4d20;
const FAST_TRAVEL_ICON: u32 = 0x0102_08a0;
const UPDATE_GUARD_FILE: u32 = 0x0108_a8e0;
const TURBO_MODIFIER_NAME: u32 = 0x0108_b078;
const VATS_SOUND_NAME: u32 = 0x0108_b088;
const CROUCH_DOWN_SOUND_NAME: u32 = 0x0108_b050;
const CROUCH_UP_SOUND_NAME: u32 = 0x0108_b064;
const QUICK_MENU_SOUND_NAME: u32 = 0x0107_7d84;
const CELL_CHANGE_STRING: u32 = 0x0108_b028;
const FORM_ID_8CD8C: u32 = 0x0008_cd8c;
/// The settings.
const ACTIVATE_INTERVAL_SETTING: u32 = 0x011c_d5c8;
const AMMO_SWAP_SETTING: u32 = 0x011c_d158;
const FAST_TRAVEL_PROMPT_DELAY: u32 = 0x011c_d62c;
const VIEW_TOGGLE_HOLD_TIME: u32 = 0x011c_de8c;
const CHASE_SETTING: u32 = 0x011d_0b08;
const COMBAT_YIELD_WINDOW: u32 = 0x011c_e3a8;
const FREE_FLIGHT_SETTING: u32 = 0x011e_0b64;
const ATTACK_HOLD_TIME: u32 = 0x011c_dfcc;
const HELLO_INTERVAL: u32 = 0x011d_03a0;
const AUTO_VANITY_DELAY: u32 = 0x011c_cf50;
const AUTO_VANITY_DISABLED: u32 = 0x011e_09e0;
const BUMP_ACTION_VALUE: u32 = 0x011c_dde0;
const ITEM_CHECK_INTERVAL_SETTING: u32 = 0x011d_0658;
const ORBIT_TURN_SPEED: u32 = 0x011c_d198;
const ORBIT_ZOOM_SPEED: u32 = 0x011c_d4cc;
const ORBIT_AMPLITUDE: u32 = 0x011c_d984;
const RUN_WEIGHT_SETTING: u32 = 0x011d_097c;
const SORT_ACTOR_DISTANCE_SETTING: u32 = 0x011c_d8f0;
const STICK_SCALE_SETTING: u32 = 0x011e_0b94;
const TURBO_TIME_SCALE_SETTING: u32 = 0x011d_0fa8;
const VATS_AUDIO_SETTING: u32 = 0x011c_a7c0;
const WALK_SPEED_SETTING: u32 = 0x011e_0b78;
const YIELD_INTERVAL: u32 = 0x011c_edb8;
const WAIT_MESSAGE_NOT_HERE: u32 = 0x011d_20ac;
const WAIT_MESSAGE_PLAYER_STATE: u32 = 0x011d_28b0;
const WAIT_MESSAGE_PROCESS_LISTS: u32 = 0x011d_2e50;
const WAIT_MESSAGE_IN_AIR: u32 = 0x011d_3e20;
const FAST_TRAVEL_PROMPT_BUTTON_B: u32 = 0x011d_400c;
const WAIT_MESSAGE_ACTOR_STATE: u32 = 0x011d_4474;
const FAST_TRAVEL_PROMPT_BUTTON_A: u32 = 0x011d_4528;
const WAIT_MESSAGE_MAGIC: u32 = 0x011d_47d4;
const WAIT_MESSAGE_ENEMIES_NEAR: u32 = 0x011d_4948;
const WAIT_MESSAGE_BUSY: u32 = 0x011d_4b10;
const FAST_TRAVEL_PROMPT_TEXT: u32 = 0x011d_4b40;
/// The update's own globals (the exe's statics).
const AI_ACTIVATE_TIMER: u32 = 0x011e_0bc4;
const ALERT_SOUND_TIME: u32 = 0x011e_0ba8;
const VIEW_TOGGLE_ALLOWED: u32 = 0x011a_3b31;
const VIEW_TOGGLE_TIMER: u32 = 0x011e_07c8;
const VANITY_START_DISTANCE: u32 = 0x011e_07bc;
const IDLE_TIME: u32 = 0x011e_07c4;
const CAMERA_ZOOM_STEP: u32 = 0x011e_0b58;
const CAMERA_DISTANCE: u32 = 0x011e_0b5c;
const CAMERA_ZOOM_TARGET: u32 = 0x011e_0b60;
const SAVED_CAMERA_DISTANCE: u32 = 0x011e_0bbc;
const FRAME_CLEARED_WORD: u32 = 0x011e_077c;
const CONTROLLED_TIME: u32 = 0x011e_0798;
const COUNTDOWN_TIMER: u32 = 0x011e_07e8;
const FACE_EXPRESSION: u32 = 0x011e_0bac;
const ATTACK_HOLD_DONE: u32 = 0x011e_0bc1;
const ATTACK_HOLD_TIMER: u32 = 0x011e_07e0;
const AIM_HOLD_WORD: u32 = 0x011e_07ac;
const AIM_HOLD_TIME: u32 = 0x011e_07b0;
const LOOK_SPEED: u32 = 0x011a_3b40;
const MARKER_FRAMES: u32 = 0x011e_0bb4;
const MARKER_OBJECT: u32 = 0x011e_07ec;
const FAST_TRAVEL_PROMPT_SHOWN: u32 = 0x011e_07c0;
const MOVE_SPEED: u32 = 0x011a_3b3c;
const ORBIT_ANGLE: u32 = 0x011e_0bb8;
const ORBIT_HEADING: u32 = 0x011e_08f4;
const ORBIT_ZOOM: u32 = 0x011e_08fc;
const PENDING_ACTIVATION: u32 = 0x011e_0788;
const QUICK_MENU_HELD: u32 = 0x011e_0780;
const SAVED_THIRD_PERSON: u32 = 0x011e_0bc0;
const ATTACK_HELD: u32 = 0x011e_07aa;
const VANITY_ON: u32 = 0x011e_07b8;
const VANITY_ORBITING: u32 = 0x011e_07b9;
const VIEW_TOGGLE_HELD: u32 = 0x011e_07c1;
const AUTO_VANITY_STARTED: u32 = 0x011e_07c3;
const AI_ACTIVATE_STARTED: u32 = 0x011e_0bc8;
const FAST_TRAVEL_PROMPT_TIMER: u32 = 0x011a_3b34;
const TRACKED_CELL: u32 = 0x011e_0bb0;
const VATS_ENDED_FLAG: u32 = 0x011f_21d0;
const VATS_ENDED_THIRD_PERSON: u32 = 0x011f_21d1;

/// The sounds (the engine below: by address).
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// The simple list's constructor and destructor, an `NiPointer`'s assignment.
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;

/// The update's emulated frame: 0x600 bytes, the exe's locals at negative offsets from +0x560
/// (the callees get some by address, so they keep the exe's places).
const UPDATE_FRAME_SIZE: u32 = 0x600;
const UPDATE_FRAME_LOCALS: u32 = 0x560;

/// The address of the local at the (negative) frame offset `offset`.
#[inline]
fn local(frame: u32, offset: i32) -> u32 {
    frame
        .wrapping_add(UPDATE_FRAME_LOCALS)
        .wrapping_add(offset as u32)
}

/// An `f64` the exe stores as a float (the translation's widened step), rounded once.
#[inline]
#[allow(clippy::cast_possible_truncation)]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// A byte flag.
#[inline]
fn byte(e: &Engine, at: u32) -> bool {
    e.mem.u8(at) != 0
}

/// A float setting's value (`00403e20`'s address +4, read).
#[inline]
fn setting(e: &Engine, setting: u32) -> f32 {
    e.mem.f32(setting.wrapping_add(4))
}

/// The player's process (+0x68), read afresh each time the exe does.
#[inline]
fn process_of(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(F_PROCESS))
}

/// The player singleton's process.
#[inline]
fn singleton_process(e: &Engine) -> u32 {
    let player = e.mem.u32(PLAYER_SINGLETON);
    e.mem.u32(player.wrapping_add(F_PROCESS))
}

/// Sets bits in the 16-bit word at `slot`.
#[inline]
fn or_word(e: &mut Engine, slot: u32, bits: u16) {
    let value = e.mem.u16(slot);
    e.mem.set_u16(slot, value | bits);
}

/// Keeps only the bits of `mask` in the 16-bit word at `slot`.
#[inline]
fn and_word(e: &mut Engine, slot: u32, mask: u16) {
    let value = e.mem.u16(slot);
    e.mem.set_u16(slot, value & mask);
}

/// The three words at `at`.
#[inline]
fn read_words(e: &Engine, at: u32) -> [u32; 3] {
    [
        e.mem.u32(at),
        e.mem.u32(at.wrapping_add(4)),
        e.mem.u32(at.wrapping_add(8)),
    ]
}

/// The three floats at `at`.
#[inline]
fn read_floats(e: &Engine, at: u32) -> [f32; 3] {
    [
        e.mem.f32(at),
        e.mem.f32(at.wrapping_add(4)),
        e.mem.f32(at.wrapping_add(8)),
    ]
}

/// Whether both words of a simple list are 0 (`008256d0`, in place).
#[inline]
fn both_zero(e: &Engine, list: u32) -> bool {
    e.mem.u32(list.wrapping_add(4)) == 0 && e.mem.u32(list) == 0
}

/// Copies nine words (a 3x3 matrix).
fn copy_matrix(e: &mut Engine, destination: u32, source: u32) {
    for i in 0..9 {
        let word = e.mem.u32(source.wrapping_add(4 * i));
        e.mem.set_u32(destination.wrapping_add(4 * i), word);
    }
}

/// Whether the mods disabled `flag` with xNVSE's `DisablePlayerControlsAlt`.
#[inline]
fn alt_blocked(e: &Engine, flag: u32) -> bool {
    let alt = e.controls_alt();
    alt != 0 && alt & flag != 0
}

/// A control's state (`00a24660` on the controls `input`): pressed (1) or held (0).
fn movement_key(e: &mut Engine, input: u32, key: i32) -> bool {
    typed_call!(
        FAMILY,
        0x00a2_4660,
        controls::control_state(e, input, key, 1)
    ) != 0
        || typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, input, key, 0)
        ) != 0
}

/// The animation speed `strength` on the player's animation for the view its third-person byte
/// selects (or, with `opposite`, the other one): `00950a60`, then the speed stored as the x87 does
/// (`0088b030`, in place).
fn refresh_animation_speed(e: &mut Engine, this: u32, strength: f32, opposite: bool) {
    let third_person = byte(e, this.wrapping_add(F_THIRD_PERSON));
    let first_person = if opposite {
        !third_person
    } else {
        third_person
    };
    let animation = typed_call!(
        FAMILY,
        0x0095_0a60,
        player_steps::animation(e, this, u8::from(first_person))
    );
    e.mem.set_u32(
        animation.wrapping_add(0x114),
        x87_quiet_bits(strength.to_bits()),
    );
}

/// A message of the setting's text with `icon` for two seconds (`007052f0`).
fn show_text(e: &mut Engine, setting: u32, icon: u32) {
    let text = e.mem.u32(setting.wrapping_add(4));
    e.call(0x0070_52f0, &args![text, 0u32, icon, 0u32, 2.0f32, 0u32]);
}

/// The round a weapon that regenerates its ammunition adds when its time is up (from `0x943dbf`):
/// an item (a 24-byte local, `00481610`) of the weapon's equipped ammunition (`00525980`), given to
/// the player and equipped, then the local's destructor (`00481680`).
fn add_regenerated_round(e: &mut Engine, weapon_form: u32) {
    e.with_stack(24, |e, object| {
        e.call(0x0048_1610, &args![object]);
        let player = e.mem.u32(PLAYER_SINGLETON);
        let first = e.call(0x0052_5980, &args![weapon_form, player]).u32();
        e.call(0x0048_18e0, &args![object, first, 1u32, 0u32]);
        let player = e.mem.u32(PLAYER_SINGLETON);
        e.call(0x0048_21a0, &args![object, player, 1u32]);
        let player = e.mem.u32(PLAYER_SINGLETON);
        let second = e.call(0x0052_5980, &args![weapon_form, player]).u32();
        let player = e.mem.u32(PLAYER_SINGLETON);
        e.call(
            0x0088_c830,
            &args![player, second, 1u32, 0u32, 1u32, 0u32, 0u32],
        );
        e.call(0x0048_1680, &args![object]);
    });
}

/// The level-up step (around `0x943990`): with a level-up due (`008d51f0` on the progression,
/// `00464e10`), the player not in combat (`00953c50`, its second byte into `status_slot`), outside
/// V.A.T.S. (`00525430`, in place), `009444a0` and `00709be0` true, `00944270` 0 and the level-up
/// not held (`005c7870`), the level-up menu is shown (`008d5210`).
fn update_levelup(e: &mut Engine, this: u32, status_slot: u32) {
    let progression = e.call(0x0046_4e10, &args![this]).u32();
    if e.call(0x008d_51f0, &args![progression]).bool()
        && !e.call(0x0095_3c50, &args![this, status_slot]).bool()
        && e.mem.u32(VATS_OBJECT.wrapping_add(8)) == 0
        && e.call(0x0094_44a0, &args![]).bool()
        && e.call(0x0070_9be0, &args![]).bool()
        && e.call(0x0094_4270, &args![]).u8() == 0
        && !e.call(0x005c_7870, &args![this]).bool()
    {
        let progression = e.call(0x0046_4e10, &args![this]).u32();
        e.call(0x008d_5210, &args![progression]);
    }
}

/// Whether the held attack goes on (the tests around `0x941dd4`): the attack control held, the
/// byte `011e07aa` set, the process's ammunition entry (slot 0x14c) there and `008a6970`.
fn held_attack_goes_on(e: &mut Engine, this: u32, main_state: u32) -> bool {
    let process = process_of(e, this);
    typed_call!(
        FAMILY,
        0x00a2_4660,
        controls::control_state(e, main_state, 4, 0)
    ) != 0
        && e.mem.u8(ATTACK_HELD) != 0
        && e.vcall(process, 0x14c, &args![]).u32() != 0
        && e.call(0x008a_6970, &args![this]).bool()
}

/// The free-flight push (around `0x942793`, collision off): the move is `position` less `second`
/// (into the local -0x2f0) scaled by `delta`; its height alone (a point of 0, 0 and the height at
/// -0x2fc) is added to `second` (into -0x308) and the sum given to the player's slot 0x2a8.
fn free_flight_push(e: &mut Engine, this: u32, frame: u32, position: u32, second: u32, delta: f32) {
    let moved_by = local(frame, -0x2f0);
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(position), Ptr::new(moved_by), Ptr::new(second))
    );
    typed_call!(
        pathing::FAMILY,
        0x0043_9180,
        pathing::point::scale_by(e, Ptr::new(moved_by), delta)
    );
    let lift = e.mem.f32(moved_by.wrapping_add(8));
    let pushed = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, local(frame, -0x2fc), 0.0f32, 0.0f32, lift)
    );
    let sum = typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(
            e,
            Ptr::new(second),
            Ptr::new(local(frame, -0x308)),
            Ptr::new(pushed)
        )
    )
    .addr();
    e.vcall(this, 0x2a8, &args![sum]);
}

/// The player's continuous beam (`0x9440a3` to `0x944174`): with a beam (+0x1a0), a clip that no
/// longer holds (no ammunition entry, slot 0x14c, or its count below the weapon's ammunition per
/// shot), the attack released or not held stops it (`009ab9a0`); then the beam, read again, is
/// fired on (slot 0x310 with 0.0).
fn update_player_beam(e: &mut Engine, this: u32, weapon_form: u32, main_state: u32) {
    let beam = e.mem.u32(this.wrapping_add(F_BEAM));
    if beam == 0 {
        return;
    }
    let process = process_of(e, this);
    let list = e.vcall(process, 0x14c, &args![]).u32();
    let keep_beam = list != 0 && {
        let count = e.mem.u32(list.wrapping_add(4)) as i32;
        count >= i32::from(e.mem.u8(weapon_form.wrapping_add(0x102)))
    };
    if !keep_beam
        || typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 4, 2)
        ) != 0
        || typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 4, 0)
        ) == 0
    {
        e.call(0x009a_b9a0, &args![beam, this]);
    }
    let beam = e.mem.u32(this.wrapping_add(F_BEAM));
    e.vcall(beam, 0x310, &args![0.0f32]);
}

// Typed from 0093e860
/// `PlayerCharacter::Update` (Xbox PDB; `thiscall`, one word: the frame's seconds). See the
/// module's documentation. The scope guard and the sound handle the exe keeps are released at
/// every exit.
pub fn update(e: &mut Engine, this: u32, delta: f32) {
    e.with_stack(UPDATE_FRAME_SIZE, |e, frame| {
        update_in_frame(e, this, delta, frame.addr());
    });
}

#[allow(clippy::cognitive_complexity, clippy::if_same_then_else)]
fn update_in_frame(e: &mut Engine, this: u32, delta: f32, frame: u32) {
    let guard = local(frame, -0x50);
    let handle = local(frame, -0x78);
    'update: {
        // ---- 0093e860..0093ef51: VATS/slow-motion bookkeeping, timers ----
        let main = e.mem.u32(MAIN_SINGLETON);
        let main_state = e.mem.u32(CONTROLS); // -0x1c
        let zero: f64 = e.mem.f64(ZERO_DOUBLE);
        let countdown: f32 = e.mem.f32(COUNTDOWN_TIMER);
        e.mem.set_f32(COUNTDOWN_TIMER, countdown - delta);
        if e.mem.u8(VATS_ENDED_FLAG) != 0 {
            let player = e.mem.u32(PLAYER_SINGLETON);
            let flag = e.mem.u8(VATS_ENDED_THIRD_PERSON) != 0;
            typed_call!(
                FAMILY,
                0x0095_0110,
                player_steps::set_first_person(e, player, u8::from(flag))
            );
            e.mem.set_u8(VATS_ENDED_FLAG, 0);
        }
        let in_vats = e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) != 0; // -0x20
        let level_limit: f64 = e.mem.f64(AUDIO_LEVEL_LIMIT);
        if !in_vats {
            e.mem.u32(AUDIO);
            if e.call(SOUND_HANDLE_IS_VALID, &args![VATS_SOUND_HANDLE])
                .bool()
            {
                e.mem.u32(AUDIO);
                e.call(
                    SOUND_HANDLE_FADE_OUT_AND_RELEASE,
                    &args![VATS_SOUND_HANDLE, 0x5dcu32],
                );
            }
            let audio = e.mem.u32(AUDIO);
            let level = e.call(0x00ad_7c80, &args![audio]).f64();
            if level < level_limit {
                let audio = e.mem.u32(AUDIO);
                e.call(0x00ad_7ec0, &args![audio]);
            }
        } else {
            let audio = e.mem.u32(AUDIO);
            let level = e.call(0x00ad_7c80, &args![audio]).f64();
            if level > level_limit && (setting(e, VATS_AUDIO_SETTING) as f64) < level_limit {
                let volume = setting(e, VATS_AUDIO_SETTING);
                let audio = e.mem.u32(AUDIO);
                e.call(0x00ad_7da0, &args![audio, volume]);
                if !e
                    .call(SOUND_HANDLE_IS_VALID, &args![VATS_SOUND_HANDLE])
                    .bool()
                {
                    e.with_stack(12, |e, found| {
                        let audio = e.mem.u32(AUDIO);
                        let result = e
                            .call(
                                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                                &args![audio, found, VATS_SOUND_NAME, 0x31u32],
                            )
                            .u32();
                        e.call(SOUND_HANDLE_ASSIGN, &args![VATS_SOUND_HANDLE, result]);
                        e.call(SOUND_HANDLE_DESTRUCT, &args![found]);
                    });
                }
                e.call(SOUND_HANDLE_PLAY, &args![VATS_SOUND_HANDLE, 0u32]);
            }
        }
        let cooldown = e.mem.f32(this.wrapping_add(F_KILL_CAM_COOLDOWN));
        if cooldown as f64 > zero {
            e.mem
                .set_f32(this.wrapping_add(F_KILL_CAM_COOLDOWN), cooldown - delta);
        }
        let mut slow_mo_running = false; // -0x35
        let slow_mo_time = e.mem.f32(this.wrapping_add(F_SLOW_MO_TIME));
        if slow_mo_time as f64 > zero {
            if typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 5, 1)
            ) != 0
            {
                e.mem.set_f32(this.wrapping_add(F_SLOW_MO_TIME), 0.0);
            }
            let remaining = e.mem.f32(this.wrapping_add(F_SLOW_MO_TIME));
            e.mem
                .set_f32(this.wrapping_add(F_SLOW_MO_TIME), remaining - delta);
            let slow_scale: f32 = e.mem.f32(SLOW_MOTION_TIME_SCALE);
            e.call(0x00aa_4db0, &args![GAME_TIMER, slow_scale, 0u32]);
            if byte(e, this.wrapping_add(F_IGNORES_TIME_MULTIPLIER)) {
                let strength: f32 = e.mem.f32(SLOW_MOTION_ANIMATION_SPEED);
                refresh_animation_speed(e, this, strength, true);
                let strength: f32 = e.mem.f32(SLOW_MOTION_ANIMATION_SPEED);
                refresh_animation_speed(e, this, strength, false);
            }
            let remaining = e.mem.f32(this.wrapping_add(F_SLOW_MO_TIME));
            if remaining as f64 > zero || remaining.is_nan() {
                slow_mo_running = true;
            } else {
                let setting = e.mem.u32(this.wrapping_add(F_KILL_CAMERA_SETTING)) as i32;
                e.call(0x0093_e770, &args![this, setting as u32, 0u32]);
            }
        } else {
            refresh_animation_speed(e, this, 1.0, true);
            refresh_animation_speed(e, this, 1.0, false);
        }
        let counter_timer = x87_load32(
            typed_call!(
                FAMILY,
                0x0094_43a0,
                player_steps::counter_attack_timer(e, this)
            )
            .to_bits(),
        );
        if counter_timer > zero {
            let counter_timer = x87_load32(
                typed_call!(
                    FAMILY,
                    0x0094_43a0,
                    player_steps::counter_attack_timer(e, this)
                )
                .to_bits(),
            );
            e.call(
                0x0094_4380,
                &args![this, narrow(counter_timer - delta as f64)],
            );
        }
        let has_perk = e
            .vcall(
                this.wrapping_add(ACTOR_VALUE_OWNER_BASE),
                8,
                &args![0x33u32],
            )
            .i32();
        if has_perk > 0 && !slow_mo_running {
            if !byte(e, this.wrapping_add(F_TURBO)) {
                e.call(0x0093_e750, &args![]);
                let modifier = e.call(0x0048_3a00, &args![TURBO_MODIFIER_NAME]).u32();
                e.call(0x0052_99a0, &args![modifier, 1.0f32, 0u32]);
                e.mem.set_u8(this.wrapping_add(F_TURBO), 1);
            }
            let scale = setting(e, TURBO_TIME_SCALE_SETTING);
            e.call(0x00aa_4db0, &args![GAME_TIMER, scale, 0u32]);
            let ratio = e.call(0x0071_6440, &args![]).f64();
            // `FLD1; FDIVRP` at the thread's precision, then `FSTP` (twice rounded below the float's range).
            let speed = f32::from_bits(x87_store32(x87_div(1.0, ratio)));
            refresh_animation_speed(e, this, speed, true);
            refresh_animation_speed(e, this, speed, false);
        } else if !slow_mo_running {
            let modifier = e.call(0x0048_3a00, &args![TURBO_MODIFIER_NAME]).u32();
            e.call(0x0052_9c90, &args![modifier]);
            if byte(e, this.wrapping_add(F_TURBO)) {
                e.call(0x0093_e840, &args![GAME_TIMER]);
            }
            e.mem.set_u8(this.wrapping_add(F_TURBO), 0);
        }
        let attach = e.mem.u32(this.wrapping_add(F_QUEUED_WEAPON_ATTACH));
        if attach != 0 {
            let process = e.mem.u32(this.wrapping_add(F_PROCESS));
            if !e.vcall(process, 0x474, &args![1u32]).bool() {
                let attach = e.mem.u32(this.wrapping_add(F_QUEUED_WEAPON_ATTACH));
                e.call(0x0057_1760, &args![this, attach]);
                e.mem.set_u32(this.wrapping_add(F_QUEUED_WEAPON_ATTACH), 0);
            }
        }
        if byte(e, this.wrapping_add(F_BLOCK_ACTIVATE)) && !e.call(0x0094_43c0, &args![main]).bool()
        {
            let timer = e.mem.f32(this.wrapping_add(F_BLOCK_ACTIVATE_TIMER));
            let timer = timer - delta;
            e.mem
                .set_f32(this.wrapping_add(F_BLOCK_ACTIVATE_TIMER), timer);
            if (timer as f64) < zero {
                e.mem
                    .set_f32(this.wrapping_add(F_BLOCK_ACTIVATE_TIMER), 0.0);
                e.mem.set_u8(this.wrapping_add(F_BLOCK_ACTIVATE), 0);
            }
        }
        e.mem.set_u32(FRAME_CLEARED_WORD, 0u32);
        let targeted = e.mem.u32(this.wrapping_add(F_TARGETED_3D));
        let target = e.call(0x0056_f930, &args![targeted]).u32(); // -0x4c
        let distant = e.mem.u8(this.wrapping_add(F_TARGET_DISTANT));
        e.call(0x0077_2d10, &args![target, distant as u32]);
        e.call(
            NI_POINTER_ASSIGN,
            &args![this.wrapping_add(F_TARGETED_3D), 0u32],
        );
        e.call(0x008b_bdb0, &args![this]);
        e.call(
            0x0040_4eb0,
            &args![guard, 0x34u32, 1u32, UPDATE_GUARD_FILE, 0xc41u32],
        );
        let root = e.mem.u32(WORLD_ROOT); // -0x54
        let process = e.mem.u32(this.wrapping_add(F_PROCESS));
        let weapon = e.vcall(process, 0x148, &args![]).u32();
        let weapon_form = if weapon != 0 {
            e.mem.u32(weapon.wrapping_add(0x8))
        } else {
            0
        }; // -0x5c
        let animation_third_person =
            typed_call!(FAMILY, 0x0095_0a60, player_steps::animation(e, this, 0)); // -0x60
        let animation_first_person =
            typed_call!(FAMILY, 0x0095_0a60, player_steps::animation(e, this, 1)); // -0x64
        let mut moved_flag = false; // -0x65
        e.mem.set_u16(local(frame, -0x6c), 0);
        e.call(SOUND_HANDLE_CONSTRUCT, &args![handle]);
        e.mem.set_f32(this.wrapping_add(F_DROP_ANGLE), 0.0);
        e.mem.set_f32(this.wrapping_add(F_LAST_DROP_ANGLE), 0.0);
        let actor_timer = e.mem.f32(this.wrapping_add(F_ACTION_TIMER));
        if actor_timer as f64 > zero {
            let elapsed = x87_load32(e.mem.u32(GAME_TIMER.wrapping_add(0xc)));
            let actor_timer = e.mem.f32(this.wrapping_add(F_ACTION_TIMER));
            e.mem.set_f32(
                this.wrapping_add(F_ACTION_TIMER),
                narrow(actor_timer as f64 - elapsed),
            );
        } else {
            e.mem.set_u32(this.wrapping_add(F_ACTION_VALUE), 0);
        }
        typed_call!(FAMILY, 0x0096_2d00, player_steps::update_picked(e, this));
        let process = e.mem.u32(this.wrapping_add(F_PROCESS));
        e.vcall(process, 0x464, &args![this]);
        if typed_call!(
            FAMILY,
            0x0096_7950,
            player_steps::standing_reference(e, this)
        ) != 0
        {
            let item = typed_call!(
                FAMILY,
                0x0096_7950,
                player_steps::standing_reference(e, this)
            );
            let duration: f32 = e.mem.f32(TWO_FLOAT);
            e.call(0x0096_3eb0, &args![this, 7u32, duration, item]);
        }
        if typed_call!(FAMILY, 0x0096_7a00, player_steps::bumped_reference(e, this)) != 0 {
            let actor_timer = e.mem.f32(this.wrapping_add(F_ACTION_TIMER));
            if actor_timer as f64 <= zero {
                let setting = BUMP_ACTION_VALUE.wrapping_add(4);
                let value = e.mem.u32(setting);
                e.call(0x008b_c240, &args![this, value]);
            }
        }
        let cached = e.call(0x008b_bc10, &args![this]).bool(); // -0x79
        let process = e.mem.u32(this.wrapping_add(F_PROCESS));
        let combat_process_flag = cached && e.vcall(process, 0x454, &args![]).bool();
        if combat_process_flag {
            let tes = e.mem.u32(TES_SINGLETON);
            let mut dark = false; // -0x7a
            let parent = e.mem.u32(this.wrapping_add(0x40));
            if typed_call!(FAMILY, 0x0042_5fd0, frame::cell_is_interior(e, parent)) {
                dark = true;
            } else {
                let sky = e.mem.u32(tes.wrapping_add(0x68)); // -0x80
                let first = e.call(0x0096_6a20, &args![sky]).f32();
                let second = e.call(0x0059_5f50, &args![sky]).f32();
                let third = e.call(0x0059_5fc0, &args![sky]).f32();
                // `third <= first`, else `second >= first` (x87 compares).
                if (third as f64) <= first as f64 || (second as f64) >= first as f64 {
                    dark = true;
                }
            }
            if e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) != 0
                || e.mem.f32(this.wrapping_add(F_SLOW_MO_TIME)) as f64 > zero
            {
                dark = false;
            }
            let process = e.mem.u32(this.wrapping_add(F_PROCESS));
            let combat_object = e.vcall(process, 0x148, &args![]).u32(); // -0x90
            let combat_state = if combat_object != 0 {
                e.mem.u32(combat_object.wrapping_add(0x8))
            } else {
                0
            }; // -0x98
            let mut applied = false;
            if combat_state != 0
                && e.call(0x0094_42c0, &args![combat_state]).bool()
                && !byte(e, this.wrapping_add(F_NIGHT_VISION))
                && dark
            {
                let ready = if e.mem.u32(combat_state.wrapping_add(0x12c)) & 0x2000 != 0 {
                    e.call(0x004b_da70, &args![combat_object, 0x0eu32]).bool()
                } else {
                    true
                };
                if ready {
                    e.mem.set_u8(this.wrapping_add(F_NIGHT_VISION), 1);
                    let modifier = typed_call!(
                        forms::FAMILY,
                        0x0048_39c0,
                        forms::tesform::form_by_id(e, FORM_ID_8CD8C)
                    );
                    e.call(0x0052_99a0, &args![modifier, 1.0f32, 0u32]);
                    applied = true;
                }
            }
            if !applied && !dark {
                let modifier = typed_call!(
                    forms::FAMILY,
                    0x0048_39c0,
                    forms::tesform::form_by_id(e, FORM_ID_8CD8C)
                );
                e.call(0x0052_9c90, &args![modifier]);
                typed_call!(
                    FAMILY,
                    0x0096_3e00,
                    player_steps::remove_player_action(e, this, 9, 0)
                );
                e.mem.set_u8(this.wrapping_add(F_NIGHT_VISION), 0);
            }
            if e.call(0x0096_4100, &args![this, 9u32]).u32() == 0 {
                let strength: f32 = e.mem.f32(EFFECT_PARAMETER);
                e.call(0x0096_3eb0, &args![this, 9u32, strength, 0u32]);
            }
        } else {
            if byte(e, this.wrapping_add(F_NIGHT_VISION)) {
                let modifier = typed_call!(
                    forms::FAMILY,
                    0x0048_39c0,
                    forms::tesform::form_by_id(e, FORM_ID_8CD8C)
                );
                e.call(0x0052_9c90, &args![modifier]);
                e.mem.set_u8(this.wrapping_add(F_NIGHT_VISION), 0);
            }
            typed_call!(
                FAMILY,
                0x0096_3e00,
                player_steps::remove_player_action(e, this, 9, 0)
            );
        }
        if cached
            && !byte(e, this.wrapping_add(F_SPOTTER))
            && e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) != 4
        {
            let delay = e.with_stack(4, |e, slot| {
                e.mem.set_f32(slot.addr(), 0.0);
                let player = e.mem.u32(PLAYER_SINGLETON);
                e.call(0x005e_58f0, &args![0x46u32, player, slot]);
                e.mem.f32(slot.addr())
            });
            if delay as f64 > zero {
                e.mem.set_u8(this.wrapping_add(F_SPOTTER), 1);
                e.call(0x0093_dd80, &args![this]);
            }
        } else if byte(e, this.wrapping_add(F_SPOTTER)) && !cached {
            let handler = e.mem.u32(DATA_HANDLER);
            let object = e.call(0x007b_8f10, &args![handler]).u32();
            e.call(0x0097_4af0, &args![PROCESS_LISTS, object]);
            e.mem.set_u8(this.wrapping_add(F_SPOTTER), 0);
        }
        let owner = this.wrapping_add(ACTOR_VALUE_OWNER_BASE);
        if e.vcall(owner, 8, &args![0x32u32]).i32() > 0 {
            e.mem.set_u8(this.wrapping_add(F_CATEYE), 1);
        } else if byte(e, this.wrapping_add(F_CATEYE))
            && e.vcall(owner, 8, &args![0x32u32]).i32() <= 0
        {
            let handler = e.mem.u32(DATA_HANDLER);
            let object = e.call(0x0089_f4e0, &args![handler]).u32();
            e.call(0x0097_4af0, &args![PROCESS_LISTS, object]);
            e.mem.set_u8(this.wrapping_add(F_CATEYE), 0);
        }
        let player = e.mem.u32(PLAYER_SINGLETON);
        let item_delay = e.with_stack(4, |e, slot| {
            e.mem.set_f32(slot.addr(), 0.0);
            e.call(0x005e_58f0, &args![0x47u32, player, slot]);
            e.mem.f32(slot.addr())
        });
        let check = e.mem.f32(this.wrapping_add(F_CHECK_FOR_ITEMS));
        let check = check - delta;
        e.mem.set_f32(this.wrapping_add(F_CHECK_FOR_ITEMS), check);
        if item_delay as f64 > zero && check as f64 <= zero && cached {
            let interval = setting(e, ITEM_CHECK_INTERVAL_SETTING);
            e.mem
                .set_f32(this.wrapping_add(F_CHECK_FOR_ITEMS), interval);
            e.call(0x0093_df50, &args![this]);
        }
        typed_call!(FAMILY, 0x0096_3bf0, player_steps::age_actions(e, this));
        if e.mem.u32(this.wrapping_add(0x7bc)) == 1 {
            e.call(0x0096_9c30, &args![this]);
        }
        let sky_process = e.mem.u32(this.wrapping_add(F_PROCESS));
        e.vcall(sky_process, 0x500, &args![this, 0u32]);
        if typed_call!(
            FAMILY,
            0x0096_78a0,
            player_steps::standing_on_furniture(e, this)
        ) && e.vcall(this, 0x214, &args![]).u32() == 0
        {
            if e.call(0x0096_4100, &args![this, 8u32]).u32() == 0 {
                let strength: f32 = e.mem.f32(EFFECT_PARAMETER);
                e.call(0x0096_3eb0, &args![this, 8u32, strength, 0u32]);
            }
        } else {
            typed_call!(
                FAMILY,
                0x0096_3e00,
                player_steps::remove_player_action(e, this, 8, 0)
            );
        }
        let controller = e.call(0x0093_06d0, &args![this]).u32();
        if controller != 0
            && typed_call!(FAMILY, 0x0094_4430, player_steps::flag_20000(e, controller))
        {
            if !byte(e, this.wrapping_add(F_ON_ELEVATOR)) {
                e.call(0x0097_3de0, &args![PROCESS_LISTS]);
                e.mem.set_u8(this.wrapping_add(F_ON_ELEVATOR), 1);
            }
        } else {
            e.mem.set_u8(this.wrapping_add(F_ON_ELEVATOR), 0);
        }
        let mover_process = e.mem.u32(this.wrapping_add(F_PROCESS));
        let speed_factor = e.vcall(mover_process, 0x65c, &args![]).f64();
        if speed_factor > zero {
            let mover_process = e.mem.u32(this.wrapping_add(F_PROCESS));
            e.vcall(mover_process, 0x658, &args![]);
        } else {
            let mover_process = e.mem.u32(this.wrapping_add(F_PROCESS));
            e.vcall(mover_process, 0x4a4, &args![0.0f32]);
        }
        if byte(e, this.wrapping_add(F_BEING_CHASED)) {
            let value = e.vcall(this, 0x2b4, &args![]).f64();
            if value <= zero {
                e.call(0x0096_2190, &args![this]);
                let tes_object = e.mem.u32(this.wrapping_add(F_PROCESS));
                let amount = setting(e, CHASE_SETTING);
                e.vcall(tes_object, 0x2c8, &args![amount]);
            } else {
                e.vcall(this, 0x2b8, &args![]);
            }
        }
        // The warning timers count down; once they run out they are set to -1.
        let reset: f32 = e.mem.f32(TIMER_RESET);
        let steal = e.mem.f32(this.wrapping_add(F_STEAL_TIMER));
        if steal as f64 > zero {
            e.mem
                .set_f32(this.wrapping_add(F_STEAL_TIMER), steal - delta);
        } else {
            e.mem.set_f32(this.wrapping_add(F_STEAL_TIMER), reset);
        }
        let pickpocket = e.mem.f32(this.wrapping_add(F_PICKPOCKET_TIMER));
        if pickpocket as f64 > zero {
            e.mem
                .set_f32(this.wrapping_add(F_PICKPOCKET_TIMER), pickpocket - delta);
        } else {
            e.mem.set_f32(this.wrapping_add(F_PICKPOCKET_TIMER), reset);
        }
        let sort_timer = e.mem.f32(this.wrapping_add(F_SORT_TIMER));
        if sort_timer as f64 > zero || sort_timer.is_nan() {
            e.mem
                .set_f32(this.wrapping_add(F_SORT_TIMER), sort_timer - delta);
        } else {
            typed_call!(
                ai::FAMILY,
                0x0096_e570,
                ai::process_lists::sort_close_to_player(e, Ptr::new(PROCESS_LISTS))
            );
            let interval = setting(e, SORT_ACTOR_DISTANCE_SETTING);
            e.mem.set_f32(this.wrapping_add(F_SORT_TIMER), interval);
        }
        if byte(e, this.wrapping_add(F_RETURN_TO_GOOD_POSITION)) {
            e.mem
                .set_u8(this.wrapping_add(F_RETURN_TO_GOOD_POSITION), 0);
            e.call(0x0094_dbe0, &args![this, 1u32]);
        }
        let force_activate = typed_call!(FAMILY, 0x0094_4320, player_steps::word_688(e, this));
        if force_activate != 0 {
            let force_activate = typed_call!(FAMILY, 0x0094_4320, player_steps::word_688(e, this));
            e.call(0x0057_3170, &args![force_activate, this, 0u32, 0u32, 1u32]);
            e.call(0x0051_9020, &args![this, 0u32]);
            break 'update;
        }
        let tes_object = e.mem.u32(this.wrapping_add(F_PROCESS));
        e.vcall(tes_object, 0xd4, &args![this]);
        let process = process_of(e, this);
        let process_flags = e.vcall(process, 0x618, &args![]).u32(); // -0xcc
        let process = process_of(e, this);
        e.vcall(process, 0x61c, &args![]);
        if process_flags & 4 != 0 {
            let process = process_of(e, this);
            if !e.vcall(process, 0x2b0, &args![this]).bool() {
                let process = process_of(e, this);
                e.vcall(process, 0x708, &args![0u32]);
            }
        }
        if process_flags & 8 != 0 {
            let process = process_of(e, this);
            if !e.vcall(process, 0x2b8, &args![this]).bool() {
                let process = process_of(e, this);
                e.vcall(process, 0x708, &args![0u32]);
            }
        }
        let [flags_low, flags_high, ..] = typed_call!(
            ai::FAMILY,
            0x0088_46e0,
            ai::actor_frame::mover_flags(e, Ptr::new(this))
        )
        .to_le_bytes();
        let state_flags = u16::from_le_bytes([flags_low, flags_high]); // -0xd0, the low half
        let one: f64 = e.mem.f64(ONE_DOUBLE);
        if typed_call!(FAMILY, 0x0049_97b0, readers::is_walking(e, this))
            && typed_call!(FAMILY, 0x0049_38e0, readers::is_moving(e, this))
        {
            if (typed_call!(
                interface::FAMILY,
                0x0070_38a0,
                interface::interface_cpp::fn_007038a0(e)
            ) as i32)
                < 3
                && byte(e, this.wrapping_add(F_IN_SNEAK_RANGE))
            {
                let sneaking = e.mem.f32(this.wrapping_add(F_SECONDS_SNEAKING));
                if sneaking as f64 > one {
                    e.vcall(this, 0x47c, &args![0x2au32, 0u32]);
                    e.mem.set_f32(this.wrapping_add(F_SECONDS_SNEAKING), 0.0);
                } else {
                    e.mem
                        .set_f32(this.wrapping_add(F_SECONDS_SNEAKING), sneaking + delta);
                }
            }
        } else if e.mem.u8(this.wrapping_add(0x14d)) != 0
            && typed_call!(FAMILY, 0x0049_38e0, readers::is_moving(e, this))
        {
            let swimming = e.mem.f32(this.wrapping_add(F_SECONDS_SWIMMING));
            if swimming as f64 > one {
                e.mem.set_f32(this.wrapping_add(F_SECONDS_SWIMMING), 0.0);
            } else {
                e.mem
                    .set_f32(this.wrapping_add(F_SECONDS_SWIMMING), swimming + delta);
            }
        } else if state_flags & 0x200 != 0
            && typed_call!(FAMILY, 0x0049_38e0, readers::is_moving(e, this))
        {
            let running = e.mem.f32(this.wrapping_add(F_SECONDS_RUNNING));
            if running as f64 > one {
                e.mem.set_f32(this.wrapping_add(F_SECONDS_RUNNING), 0.0);
            } else {
                e.mem
                    .set_f32(this.wrapping_add(F_SECONDS_RUNNING), running + delta);
            }
        }
        let word_slot = local(frame, -0x6c);
        e.mem.set_u16(word_slot, state_flags & 0xcc00);
        let penetration = e.mem.u32(this.wrapping_add(F_PENETRATION));
        e.call(0x00ca_1410, &args![penetration]);
        if e.call(0x0094_45b0, &args![this, delta, 0u32, word_slot, 0u32])
            .bool()
        {
            moved_flag = true;
        }
        let blocked_a = e.mem.u8(VANITY_ON) != 0 || e.mem.u8(VIEW_TOGGLE_HELD) != 0;
        let view_switch_allowed = if blocked_a {
            let process = process_of(e, this);
            e.vcall(process, 0x610, &args![]).u32() != 0
        } else {
            true
        };
        if view_switch_allowed && {
            let process = process_of(e, this);
            e.call(0x008f_ec10, &args![process, this]).bool()
        } {
            // The player's view is switched by the process; refresh both views.
            if e.mem.u32(this.wrapping_add(F_GRAB_SPRING)) != 0 {
                e.call(0x0095_f6a0, &args![this]);
            }
            e.call(0x0094_81d0, &args![this]);
            for _ in 0..2 {
                let toggled = !byte(e, this.wrapping_add(F_THIRD_PERSON));
                e.mem
                    .set_u8(this.wrapping_add(F_THIRD_PERSON), u8::from(toggled));
                e.call(0x008d_3550, &args![this, delta]);
                let first_person = !byte(e, this.wrapping_add(F_THIRD_PERSON));
                let animation = typed_call!(
                    FAMILY,
                    0x0095_0a60,
                    player_steps::animation(e, this, u8::from(first_person))
                );
                typed_call!(
                    FAMILY,
                    0x0088_85e0,
                    player_steps::update_animation_movement(e, this, animation, delta)
                );
            }
            e.call(0x0094_ae40, &args![this, 0u32, 0u32]);
            break 'update;
        }
        // The attack test (the exe's local -0xdd, only written): its calls stay, its reads go.
        let process = process_of(e, this);
        if e.vcall(process, 0x6dc, &args![]).bool() && e.mem.u32(VATS_OBJECT.wrapping_add(8)) == 0 {
            let process = process_of(e, this);
            if e.vcall(process, 0x148, &args![]).u32() != 0
                && (2..=6).contains(&e.call(0x008a_7570, &args![this]).u32())
            {
                let process = process_of(e, this);
                let target = e.vcall(process, 0x148, &args![]).u32();
                let target_state = e.mem.u32(target.wrapping_add(8));
                let player = e.mem.u32(PLAYER_SINGLETON);
                if target_state != 0 && e.call(0x0052_5980, &args![target_state, player]).u32() != 0
                {
                    let process = process_of(e, this);
                    e.vcall(process, 0x14c, &args![]);
                }
            }
        }
        let process = process_of(e, this);
        if e.vcall(process, 0x40c, &args![]).u32() != 0 || e.vcall(this, 0x234, &args![]).bool() {
            e.call(0x009c_8950, &args![VATS_OBJECT, 0u32, 0u32]);
            e.mem.set_u8(this.wrapping_add(F_AI_ACTIVATE), 0);
            e.mem.set_u32(PENDING_ACTIVATION, 0u32);
            if !byte(e, this.wrapping_add(F_THIRD_PERSON)) {
                e.call(0x0095_0340, &args![this, 1u32]);
            }
        }
        let controlled =
            e.call(0x0093_a740, &args![this]).bool() || e.vcall(this, 0x22c, &args![0u32]).bool();
        if controlled {
            if byte(e, this.wrapping_add(F_ACTUALLY_THIRD_PERSON))
                && !byte(e, this.wrapping_add(F_THIRD_PERSON))
                && typed_call!(
                    FAMILY,
                    0x005a_03f0,
                    readers::controls_disabled(e, this, 0x10)
                )
            {
                e.call(0x0095_1a10, &args![this, 1u32]);
            }
            let mover = e.mem.u32(this.wrapping_add(F_MOVER));
            let word_value = e.mem.u16(word_slot) as u32;
            e.vcall(mover, 0xc, &args![word_value]);
            let counter: f32 = e.mem.f32(CONTROLLED_TIME);
            let counter_limit: f64 = e.mem.f64(CONTROL_COUNTER_LIMIT);
            if counter as f64 > counter_limit {
                let in_state = e.vcall(this, 0x214, &args![]).u32();
                let in_state_again = if in_state != 0 {
                    e.vcall(this, 0x214, &args![]).u32()
                } else {
                    0
                };
                if in_state == 0 || in_state_again == 4 {
                    if e.call(0x0093_a640, &args![this]).u8() != 0
                        && e.vcall(this, 0x214, &args![]).u32() == 4
                    {
                        e.call(0x0093_a6f0, &args![this, 0u32]);
                        let process = process_of(e, this);
                        e.vcall(process, 0x214, &args![]);
                    } else if e.vcall(this, 0x22c, &args![0u32]).bool()
                        || e.vcall(this, 0x214, &args![]).u32() == 0
                    {
                        let process = process_of(e, this);
                        e.vcall(process, 0x214, &args![]);
                        e.call(0x0093_a5f0, &args![this, 0u32]);
                        e.mem.set_f32(CONTROLLED_TIME, 0.0f32);
                    }
                    e.call(0x0088_d640, &args![this]);
                    e.mem.set_f32(CONTROLLED_TIME, 0.0f32);
                    break 'update;
                }
            }
            if e.call(0x0093_a5d0, &args![this]).u8() != 0 {
                let counter: f32 = e.mem.f32(CONTROLLED_TIME);
                e.mem.set_f32(CONTROLLED_TIME, counter + delta);
                let process = process_of(e, this);
                let mut reset = e.vcall(process, 0x228, &args![this]).bool();
                if !reset {
                    reset = e.vcall(this, 0x214, &args![]).u32() == 4;
                }
                if !reset {
                    let process = process_of(e, this);
                    reset = e.vcall(process, 0x4bc, &args![]).u32() == 9;
                }
                if !reset {
                    let process = process_of(e, this);
                    reset = e.vcall(process, 0x27c, &args![]).u32() == 0;
                }
                if reset {
                    e.call(0x0093_a5f0, &args![this, 0u32]);
                    let process = process_of(e, this);
                    e.vcall(process, 0x214, &args![]);
                    e.mem.set_f32(CONTROLLED_TIME, 0.0f32);
                }
            } else if e.call(0x0093_a640, &args![this]).u8() != 0 {
                let counter: f32 = e.mem.f32(CONTROLLED_TIME);
                e.mem.set_f32(CONTROLLED_TIME, counter + delta);
                if e.vcall(this, 0x214, &args![]).u32() == 0 {
                    e.call(0x0093_a6f0, &args![this, 0u32]);
                    let process = process_of(e, this);
                    e.vcall(process, 0x214, &args![]);
                    e.mem.set_f32(CONTROLLED_TIME, 0.0f32);
                }
            }
            if e.mem.u8(this.wrapping_add(F_WANT_THIRD_PERSON))
                == e.mem.u8(this.wrapping_add(F_THIRD_PERSON))
            {
                typed_call!(
                    ai::FAMILY,
                    0x0088_6360,
                    ai::actor_frame::update(e, Ptr::new(this), delta)
                );
            }
            let mover = e.mem.u32(this.wrapping_add(F_MOVER));
            typed_call!(
                FAMILY,
                0x009e_a570,
                player_steps::set_side(e, mover, ZERO_VECTOR)
            );
            let mover = e.mem.u32(this.wrapping_add(F_MOVER));
            e.vcall(mover, 0x14, &args![delta]);
            let chase_scale = setting(e, FAST_TRAVEL_PROMPT_DELAY);
            if chase_scale as f64 > zero {
                let mode = e.mem.u32(this.wrapping_add(0x108));
                if mode == 2 || e.mem.u32(this.wrapping_add(0x108)) == 1 {
                    let value: f32 = e.mem.f32(FAST_TRAVEL_PROMPT_TIMER);
                    if (value as f64) < zero {
                        typed_call!(
                            interface::FAMILY,
                            0x0070_9c40,
                            interface::interface_cpp_p3::interface_set_gun_scope_visible(e, 0)
                        );
                        let setting = setting(e, FAST_TRAVEL_PROMPT_DELAY);
                        e.mem.set_f32(FAST_TRAVEL_PROMPT_TIMER, setting);
                    }
                    let value: f32 = e.mem.f32(FAST_TRAVEL_PROMPT_TIMER);
                    let value = value - delta;
                    e.mem.set_f32(FAST_TRAVEL_PROMPT_TIMER, value);
                    if (value as f64) < zero {
                        e.mem
                            .set_f32(FAST_TRAVEL_PROMPT_TIMER, e.mem.f32(TIMER_RESET));
                        let reactor = e.mem.u32(FAST_TRAVEL_REACTOR);
                        if !e.call(0x0085_12f0, &args![reactor]).bool() {
                            e.call(0x007d_0a70, &args![]);
                        }
                    }
                } else {
                    e.mem
                        .set_f32(FAST_TRAVEL_PROMPT_TIMER, e.mem.f32(TIMER_RESET));
                }
            } else if e.mem.u32(this.wrapping_add(0x108)) == 2
                && e.mem.u8(FAST_TRAVEL_PROMPT_SHOWN) == 0
            {
                e.vcall(this, 0x2a0, &args![]);
                typed_call!(
                    interface::FAMILY,
                    0x0070_9c40,
                    interface::interface_cpp_p3::interface_set_gun_scope_visible(e, 0)
                );
                let reactor = e.mem.u32(FAST_TRAVEL_REACTOR);
                if e.call(0x0085_1230, &args![reactor]).bool() {
                    let text_a = e.mem.u32(FAST_TRAVEL_PROMPT_BUTTON_A.wrapping_add(4));
                    let text_b = e.mem.u32(FAST_TRAVEL_PROMPT_BUTTON_B.wrapping_add(4));
                    let text_c = e.mem.u32(FAST_TRAVEL_PROMPT_TEXT.wrapping_add(4));
                    e.call(
                        0x0070_3e80,
                        &args![
                            text_c,
                            0u32,
                            0u32,
                            0x0096_1d50u32,
                            1u32,
                            0x17u32,
                            0.0f32,
                            0.0f32,
                            text_b,
                            text_a,
                            0u32
                        ],
                    );
                } else {
                    e.call(0x007d_0a70, &args![]);
                }
                e.mem.set_u8(FAST_TRAVEL_PROMPT_SHOWN, 1);
            }
            e.vcall(this, 0x1e0, &args![]);
            let ahead: f32 = e.mem.f32(MOVE_SPEED);
            let behind: f32 = e.mem.f32(LOOK_SPEED);
            if byte(e, this.wrapping_add(F_THIRD_PERSON)) {
                e.call(0x0089_5110, &args![this, ahead, behind]);
            }
            let toggled = !byte(e, this.wrapping_add(F_THIRD_PERSON));
            e.mem
                .set_u8(this.wrapping_add(F_THIRD_PERSON), u8::from(toggled));
            if byte(e, this.wrapping_add(F_THIRD_PERSON)) {
                e.call(0x0089_5110, &args![this, ahead, behind]);
            }
            e.call(0x008d_3550, &args![this, delta]);
            let first_person = !byte(e, this.wrapping_add(F_THIRD_PERSON));
            let animation = typed_call!(
                FAMILY,
                0x0095_0a60,
                player_steps::animation(e, this, u8::from(first_person))
            );
            typed_call!(
                FAMILY,
                0x0088_85e0,
                player_steps::update_animation_movement(e, this, animation, delta)
            );
            let toggled = !byte(e, this.wrapping_add(F_THIRD_PERSON));
            e.mem
                .set_u8(this.wrapping_add(F_THIRD_PERSON), u8::from(toggled));
            e.call(0x008d_3550, &args![this, delta]);
            let first_person = !byte(e, this.wrapping_add(F_THIRD_PERSON));
            let animation = typed_call!(
                FAMILY,
                0x0095_0a60,
                player_steps::animation(e, this, u8::from(first_person))
            );
            typed_call!(
                FAMILY,
                0x0088_85e0,
                player_steps::update_animation_movement(e, this, animation, delta)
            );
            e.call(0x0094_ae40, &args![this, 0u32, 0u32]);
            let parent = e.mem.u32(this.wrapping_add(0x40));
            e.call(0x0054_a070, &args![parent, this, 1u32, 0u32]);
            let node = e.vcall(this, 0x1d0, &args![]).u32();
            let tes_object = typed_call!(
                multibound::FAMILY,
                0x0045_0b80,
                multibound::getters::shadow_scene_node(e, 0)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x00b5_d9f0,
                cell_refs::lighting::update_object_lighting(e, tes_object, node, 1)
            );
            let parent = e.mem.u32(this.wrapping_add(0x40));
            let music = e.call(0x0054_74b0, &args![parent, 0u32]).u32();
            e.mem.set_u32(this.wrapping_add(F_MUSIC_TYPE), music);
            if byte(e, this.wrapping_add(F_AI_ACTIVATE)) {
                if e.mem.u32(PENDING_ACTIVATION) != 0 {
                    if e.mem.u32(AI_ACTIVATE_STARTED) & 1 == 0 {
                        let flags = e.mem.u32(AI_ACTIVATE_STARTED);
                        e.mem.set_u32(AI_ACTIVATE_STARTED, flags | 1);
                        let interval = setting(e, ACTIVATE_INTERVAL_SETTING);
                        e.mem.set_f32(AI_ACTIVATE_TIMER, interval);
                    }
                    let wait_a = typed_call!(
                        FAMILY,
                        0x00a2_4660,
                        controls::control_state(e, main_state, 5, 1)
                    ) != 0
                        || typed_call!(
                            FAMILY,
                            0x00a2_4660,
                            controls::control_state(e, main_state, 5, 0)
                        ) != 0;
                    if wait_a
                        && !typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 1))
                    {
                        let node = e.vcall(this, 0x1e4, &args![]).u32();
                        e.call(0x0092_2650, &args![node, 7u32, 1u32]);
                        let timer: f32 = e.mem.f32(AI_ACTIVATE_TIMER);
                        let mut timer = timer - delta;
                        e.mem.set_f32(AI_ACTIVATE_TIMER, timer);
                        while (timer as f64) < zero {
                            let interval = setting(e, ACTIVATE_INTERVAL_SETTING);
                            timer += interval;
                            e.mem.set_f32(AI_ACTIVATE_TIMER, timer);
                            let pending = e.mem.u32(PENDING_ACTIVATION);
                            if pending != 0 {
                                e.vcall(pending, 0x124, &args![0u32, this, 0u32, 0u32, 0u32]);
                            }
                            timer = e.global(AI_ACTIVATE_TIMER);
                        }
                    } else {
                        e.with_stack(12, |e, handle| {
                            e.call(SOUND_HANDLE_CONSTRUCT, &args![handle]);
                            let player = e.mem.u32(PLAYER_SINGLETON);
                            let found = player.wrapping_add(0x44);
                            typed_call!(
                                extra_data::FAMILY,
                                0x0041_8a40,
                                extra_data::access::activate_loop_sound(e, found, handle.addr())
                            );
                            e.call(SOUND_HANDLE_STOP, &args![handle]);
                            let node = e.vcall(this, 0x1e4, &args![]).u32();
                            e.call(0x0092_2650, &args![node, 7u32, 0u32]);
                            let interval = setting(e, ACTIVATE_INTERVAL_SETTING);
                            e.mem.set_f32(AI_ACTIVATE_TIMER, interval);
                            e.mem.set_u32(PENDING_ACTIVATION, 0u32);
                            e.call(SOUND_HANDLE_DESTRUCT, &args![handle]);
                        });
                    }
                }
                let node = e.vcall(this, 0x1e4, &args![]).u32();
                if typed_call!(
                    crate::animation::FAMILY,
                    0x0049_85f0,
                    animation::special::special_idle_done_playing(e, Ptr::new(node))
                ) {
                    let process = process_of(e, this);
                    if e.vcall(process, 0x3e4, &args![]).i32() == -1 {
                        let process = process_of(e, this);
                        if e.vcall(process, 0x40c, &args![]).u32() == 0 {
                            e.mem.set_u8(this.wrapping_add(F_AI_ACTIVATE), 0);
                            e.mem.set_u32(PENDING_ACTIVATION, 0u32);
                        }
                    }
                }
            }
            if typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 0x1a, 1)
            ) != 0
            {
                let reactor = e.mem.u32(FAST_TRAVEL_REACTOR);
                if e.call(0x0085_09f0, &args![reactor]).bool() {
                    e.mem
                        .set_f32(FAST_TRAVEL_PROMPT_TIMER, e.mem.f32(TIMER_RESET));
                }
            }
            'activation: {
                if e.vcall(this, 0x22c, &args![0u32]).bool()
                    || e.vcall(this, 0x2e8, &args![]).bool()
                {
                    break 'activation;
                }
                e.call(0x008c_3c40, &args![this, 0u32, 0u32]);
                if typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 5, 1)
                ) == 0
                    || e.call(0x0096_7ae0, &args![this]).bool()
                    || typed_call!(
                        interface::FAMILY,
                        0x0070_2360,
                        interface::interface_cpp::interface_is_in_menu_mode(e)
                    )
                    || e.vcall(this, 0x234, &args![]).bool()
                    || (e.mem.u8(this.wrapping_add(F_TEMP_FIRST_PERSON)) != 0
                        || e.mem.u8(this.wrapping_add(F_TEMP_THIRD_PERSON)) != 0)
                {
                    break 'activation;
                }
                let reference = typed_call!(
                    interface::FAMILY,
                    0x0070_3350,
                    interface::interface_cpp::fn_00703350(e)
                ); // -0x1f4
                let mut allow = true; // -0xf5
                let mut blocked = false; // -0xf6
                if reference != 0 && e.call(0x0056_8680, &args![reference]).bool() && cached {
                    blocked = true;
                }
                if typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 1)) {
                    blocked = true;
                }
                if reference != 0 && e.vcall(reference, 0x224, &args![]).bool() {
                    let cast = e
                        .call(
                            0x00ec_43fb,
                            &args![reference, 0u32, 0x0118_41ccu32, 0x011a_28e0u32, 0u32],
                        )
                        .u32();
                    if cast != 0 && e.call(0x008c_e390, &args![cast]).u32() == 0 {
                        blocked = true;
                    }
                }
                if reference != 0 && e.vcall(reference, 0x100, &args![]).bool() {
                    let ref_process = e.mem.u32(reference.wrapping_add(0x68));
                    let kind = e.vcall(ref_process, 0x610, &args![]).u32();
                    if kind == 5 || e.vcall(ref_process, 0x610, &args![]).u32() == 6 {
                        blocked = true;
                    }
                }
                let state = e.vcall(this, 0x214, &args![]).u32();
                let index = state.wrapping_sub(1);
                if index <= 9 && index != 3 && index != 8 {
                    blocked = true;
                }
                let class = e.call(0x008a_7570, &args![this]).u32();
                if class != u32::MAX {
                    blocked = true;
                }
                if e.mem.u8(this.wrapping_add(F_WANT_THIRD_PERSON))
                    != e.mem.u8(this.wrapping_add(F_THIRD_PERSON))
                {
                    blocked = true;
                }
                if e.call(0x0094_4340, &args![this]).bool() {
                    blocked = true;
                }
                let mut activated = false; // -0x10d
                if !blocked {
                    typed_call!(
                        interface::FAMILY,
                        0x0070_62e0,
                        interface::interface_cpp_p2::interface_set_info_for_ref(e, 0, 0, 0)
                    );
                    if reference != 0 {
                        e.with_stack(8, |e, list| {
                            e.call(LIST_CONSTRUCT, &args![list]);
                            e.call(
                                0x005e_58f0,
                                &args![0x1bu32, this, reference, list, reference],
                            );
                            if !both_zero(e, list.addr()) {
                                if !e.call(0x007a_a720, &args![list, reference]).bool() {
                                    let activator = e.call(0x0077_8930, &args![reference]).u32();
                                    if e.call(
                                        0x0057_3170,
                                        &args![reference, this, 0u32, 0u32, activator],
                                    )
                                    .bool()
                                    {
                                        allow = false;
                                    }
                                }
                            } else {
                                let activator = e.call(0x0077_8930, &args![reference]).u32();
                                if e.call(
                                    0x0057_3170,
                                    &args![reference, this, 0u32, 0u32, activator],
                                )
                                .bool()
                                {
                                    allow = false;
                                }
                            }
                            typed_call!(
                                scene::FAMILY,
                                0x0046_ffb0,
                                scene::containers::list_destruct(e, list)
                            );
                        });
                    } else {
                        activated = true;
                    }
                    if allow {
                        let process = process_of(e, this);
                        if e.vcall(process, 0x4c8, &args![]).u32() != 0 {
                            let process = process_of(e, this);
                            let object = e.vcall(process, 0x4c8, &args![]).u32();
                            activated = !e
                                .call(0x0057_3170, &args![object, this, 0u32, 0u32, 1u32])
                                .bool();
                        } else {
                            activated = true;
                        }
                    }
                }
                if activated || blocked {
                    e.with_stack(24, |e, scratch| {
                        let found = this.wrapping_add(0x44);
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_8940,
                            extra_data::access::creature_awake_sound(e, found, handle)
                        );
                        let sound_form = e.call(0x0082_ec10, &args![]).u32(); // -0x124
                        if !e.call(SOUND_HANDLE_IS_VALID, &args![handle]).bool() && sound_form != 0
                        {
                            let name = e.call(0x0051_1840, &args![sound_form]).u32();
                            let audio = e.mem.u32(AUDIO);
                            let result = e
                                .call(
                                    0x00ad_7480,
                                    &args![audio, scratch, name, 0x121u32, sound_form],
                                )
                                .u32();
                            e.call(SOUND_HANDLE_ASSIGN, &args![handle, result]);
                            e.call(SOUND_HANDLE_DESTRUCT, &args![scratch]);
                        }
                        if !e.call(0x00ad_8930, &args![handle]).bool() {
                            e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
                        }
                        let found = this.wrapping_add(0x44);
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_a090,
                            extra_data::access::set_creature_awake_sound(e, found, handle)
                        );
                    });
                }
            }
            break 'update;
        }
        // ---- 009408e4: the player is not under control ----
        let player_process = singleton_process(e);
        if e.vcall(player_process, 0x22c, &args![]).u32() != 0 {
            let player_process = singleton_process(e);
            e.vcall(player_process, 0x234, &args![]);
        }
        let player_process = singleton_process(e);
        if e.vcall(player_process, 0x20c, &args![]).u32() != 0 {
            let player_process = singleton_process(e);
            e.vcall(player_process, 0x214, &args![]);
        }
        typed_call!(FAMILY, 0x0095_3d40, player_steps::greet_timer(e, this));
        typed_call!(FAMILY, 0x0095_3d00, player_steps::greet_timeout(e, this));
        let mut looked_flag = false; // -0x139
        let ammo_timer = e.mem.f32(this.wrapping_add(F_AMMO_SWAP_TIMER));
        e.mem
            .set_f32(this.wrapping_add(F_AMMO_SWAP_TIMER), ammo_timer + delta);
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x12, 1)
        ) != 0
        {
            // Seam (JIP LN NVSE's InitRockItLauncher, `PCAmmoSwitchHook` jumped to from
            // `0x940998` in place of the weapon entry test): no words; an answer of 1 skips the
            // ammo switch (the HUD's weapon is JIP's Rock-It Launcher), 0 goes on without the
            // test. Asked only while JIP is installed.
            let jip_skip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                e.site(0x0094_0998, &[])
            } else {
                None
            };
            let has_weapon = match jip_skip {
                Some(skip) => skip == 0,
                None => {
                    let process = process_of(e, this);
                    e.vcall(process, 0x148, &args![]).u32() != 0
                }
            };
            if has_weapon && e.call(0x008a_16d0, &args![this]).bool() {
                let first = e.call(0x0071_7a40, &args![1u32, 0u32]).i32();
                let second = e.call(0x0071_7a40, &args![4u32, 0u32]).i32();
                let third = e.call(0x0071_7a40, &args![3u32, 0u32]).i32();
                let first_up = first == 2 || first == 0;
                let second_up = second == 2 || second == 0;
                let third_up = third == 2 || third == 0;
                if !first_up || (!second_up && !third_up) {
                    let interval = setting(e, AMMO_SWAP_SETTING);
                    let timer = e.mem.f32(this.wrapping_add(F_AMMO_SWAP_TIMER));
                    let long_enough = (interval as f64) < timer as f64;
                    e.call(0x0094_62c0, &args![this, long_enough, 0u32]);
                    if long_enough {
                        e.mem.set_f32(this.wrapping_add(F_AMMO_SWAP_TIMER), 0.0);
                    }
                }
            }
        }
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 7, 1)
        ) != 0
            || typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 7, 0)
            ) != 0
        {
            if !typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 8)) {
                let held: f32 = e.mem.f32(ATTACK_HOLD_TIMER);
                e.mem.set_f32(ATTACK_HOLD_TIMER, held + delta);
                if e.call(0x0088_43a0, &args![this]).bool()
                    && e.call(0x008a_7570, &args![this]).u32() == u32::MAX
                {
                    let mut handled = false;
                    if e.mem.u8(ATTACK_HOLD_DONE) == 0 {
                        let limit = setting(e, ATTACK_HOLD_TIME);
                        let held: f32 = e.mem.f32(ATTACK_HOLD_TIMER);
                        let mut run = (limit as f64) < held as f64;
                        if !run {
                            run = if weapon_form == 0 {
                                true
                            } else {
                                let player = e.mem.u32(PLAYER_SINGLETON);
                                if e.call(0x0052_5980, &args![weapon_form, player]).u32() != 0 {
                                    false
                                } else {
                                    !e.call(0x0047_4a80, &args![weapon_form.wrapping_add(0xa4)])
                                        .bool()
                                }
                            };
                        }
                        if run && e.call(0x008a_6970, &args![this]).bool() {
                            looked_flag = true;
                            e.call(0x008a_6840, &args![this, 0u32]);
                            e.mem.set_u8(ATTACK_HOLD_DONE, 1);
                            handled = true;
                        }
                    }
                    if !handled
                        && e.mem.u8(ATTACK_HOLD_DONE) == 0
                        && !e.call(0x008a_6970, &args![this]).bool()
                    {
                        if typed_call!(
                            ai::FAMILY,
                            0x0088_46e0,
                            ai::actor_frame::mover_flags(e, Ptr::new(this))
                        ) & 0x800
                            == 0
                        {
                            e.call(0x008a_6840, &args![this, 1u32]);
                        }
                        e.mem.set_u8(ATTACK_HOLD_DONE, 1);
                    }
                }
            }
        } else if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 7, 2)
        ) == 0
        {
            e.mem.set_f32(ATTACK_HOLD_TIMER, 0.0f32);
            e.mem.set_u8(ATTACK_HOLD_DONE, 0);
        }
        e.call(0x0096_73d0, &args![this, delta]);
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x0a, 1)
        ) != 0
        {
            let toggled = !byte(e, this.wrapping_add(F_ALWAYS_RUN));
            e.mem
                .set_u8(this.wrapping_add(F_ALWAYS_RUN), u8::from(toggled));
        }
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x0b, 1)
        ) != 0
        {
            let toggled = !byte(e, this.wrapping_add(F_AUTO_MOVE));
            e.mem
                .set_u8(this.wrapping_add(F_AUTO_MOVE), u8::from(toggled));
        }
        if byte(e, this.wrapping_add(F_AUTO_MOVE))
            && !typed_call!(
                interface::FAMILY,
                0x0070_9bc0,
                interface::interface_cpp_p3::interface_is_pipboy_opening(e)
            )
            && !typed_call!(
                interface::FAMILY,
                0x0070_2360,
                interface::interface_cpp::interface_is_in_menu_mode(e)
            )
        {
            if typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 0, 0)
            ) != 0
                || typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 1, 0)
                ) != 0
                || typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 3, 0)
                ) != 0
                || typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 2, 0)
                ) != 0
            {
                e.mem.set_u8(this.wrapping_add(F_AUTO_MOVE), 0);
            } else {
                typed_call!(
                    FAMILY,
                    0x00a2_4280,
                    controls::set_control_held(e, main_state, 0)
                );
            }
        }
        let mut crouch_handled = false; // -0x160
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 8, 1)
        ) != 0
        {
            let busy = e.vcall(this, 0x234, &args![]).bool()
                || e.vcall(this, 0x22c, &args![0u32]).bool()
                || e.vcall(this, 0x230, &args![]).bool()
                || e.call(0x0043_7bf0, &args![this]).bool()
                || e.call(0x0043_7bd0, &args![this]).bool()
                || typed_call!(
                    FAMILY,
                    0x005a_03f0,
                    readers::controls_disabled(e, this, 0x40)
                )
                || e.vcall(this, 0x214, &args![]).u32() != 0;
            if !busy {
                // The classes (8a7570 + 1) for which the crouch sounds play.
                const PLAYS_CROUCH_SOUND: [bool; 19] = [
                    true, false, false, true, true, true, true, true, true, false, true, false,
                    false, false, false, false, false, false, true,
                ];
                let class = e.call(0x008a_7570, &args![this]).u32().wrapping_add(1);
                if class <= 0x12 && PLAYS_CROUCH_SOUND[class as usize] {
                    let state = e.mem.u16(word_slot);
                    let (name, argument) = if state & 0x400 != 0 {
                        e.mem.set_u16(word_slot, state & 0xfbff);
                        (CROUCH_UP_SOUND_NAME, 0x0bu32)
                    } else {
                        e.mem.set_u16(word_slot, state | 0x400);
                        (CROUCH_DOWN_SOUND_NAME, 0x0au32)
                    };
                    e.with_stack(12, |e, found| {
                        let audio = e.mem.u32(AUDIO);
                        let result = e
                            .call(
                                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                                &args![audio, found, name, 0x0004_0102u32],
                            )
                            .u32();
                        e.call(SOUND_HANDLE_ASSIGN, &args![handle, result]);
                        e.call(SOUND_HANDLE_DESTRUCT, &args![found]);
                    });
                    let position = e.vcall(this, 0x1f4, &args![]).u32();
                    e.call(0x0068_a7d0, &args![handle, position]);
                    e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
                    e.vcall(this, 0x340, &args![argument]);
                    if e.mem.u8(this.wrapping_add(F_TEMP_FIRST_PERSON)) == 0 {
                        e.call(0x008b_b650, &args![this, 0u32, 0u32, 0u32]);
                        e.call(0x0089_4cc0, &args![this, 0u32]);
                    }
                }
            }
            crouch_handled = true;
        }
        // ---- 00940fb5: movement input ----
        let root_node = typed_call!(FAMILY, 0x0055_8310, readers::first_child(e, root));
        let root_matrix = root_node.wrapping_add(0x34);
        let matrix = local(frame, -0x1b0);
        copy_matrix(e, matrix, root_matrix);
        let current = this.wrapping_add(0x30);
        let position_copy = local(frame, -0x1bc);
        let second_copy = local(frame, -0x1c8);
        let words = read_words(e, current);
        for (i, word) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(position_copy.wrapping_add(4 * i), *word);
            e.mem.set_u32(second_copy.wrapping_add(4 * i), *word);
        }
        let right = local(frame, -0x1d4);
        let forward = local(frame, -0x1e0);
        let unit = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(frame, -0x1ec), 1.0f32, 0.0f32, 0.0f32)
        );
        let words = read_words(e, unit);
        for (i, word) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(forward.wrapping_add(4 * i), *word);
        }
        e.call(0x0043_9f50, &args![matrix, 1u32, right]);
        if e.mem.u32(this.wrapping_add(8)) & 0x10 == 0 {
            e.mem.set_f32(right.wrapping_add(8), 0.0);
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(right))
            );
        } else {
            e.call(0x0043_9f50, &args![matrix, 0u32, forward]);
        }
        let mut grab_flag = false; // -0x1ed
        if e.mem.u32(this.wrapping_add(F_GRAB_TYPE)) == 2 {
            grab_flag = e.call(0x0096_13c0, &args![this, delta]).bool();
        }
        typed_call!(FAMILY, 0x0096_2350, player_steps::activate_dropped(e, this));
        let mut axis_a = 0i32; // -0x1f4
        let mut axis_b = 0i32; // -0x1f8
        let mut axis_c = 0i32; // -0x1fc
        let gamepad = typed_call!(FAMILY, 0x004b_71d0, readers::platform_swap(e));
        if gamepad {
            axis_a = typed_call!(
                FAMILY,
                0x00a2_3390,
                controls::axis_value(e, main_state, 0, 7)
            );
            axis_c = typed_call!(
                FAMILY,
                0x00a2_3390,
                controls::axis_value(e, main_state, 0, 9)
            );
            axis_b = typed_call!(
                FAMILY,
                0x00a2_3390,
                controls::axis_value(e, main_state, 0, 8)
            );
            // The dead zones: the exe's `0x1ea9` (immediates `0x941157`, `0x941177`) and `0x21f1`
            // (`0x941197`) unless JIP LN NVSE's `SetDeadZoneLS` and `SetDeadZoneRS` rewrote them.
            let (left_dead_zone, right_dead_zone) =
                (e.pad_dead_zone_left(), e.pad_dead_zone_right());
            if e.call(0x00ec_7d40, &args![axis_a]).i32() < left_dead_zone {
                axis_a = 0;
            }
            if e.call(0x00ec_7d40, &args![axis_b]).i32() < left_dead_zone {
                axis_b = 0;
            }
            if e.call(0x00ec_7d40, &args![axis_c]).i32() < right_dead_zone {
                axis_c = 0;
            }
            axis_a = axis_a.wrapping_mul(100) / 0x7fff;
            axis_b = axis_b.wrapping_mul(100) / 0x7fff;
            axis_c /= 0x7fff;
        }
        // (The block at 009411e9..0094134c runs only without a gamepad, where the
        // three axis values are still 0, so it has no effect and is left out.)
        let process = process_of(e, this);
        let aim_object = e.vcall(process, 0x148, &args![]).u32();
        let _aim_state = if aim_object != 0 {
            e.mem.u32(aim_object.wrapping_add(0x8))
        } else {
            0
        };
        let one: f64 = e.mem.f64(ONE_DOUBLE);
        let move_speed: f32 = e.mem.f32(MOVE_SPEED);
        if move_speed as f64 > one {
            e.mem.set_f32(MOVE_SPEED, 1.0f32);
        }
        if typed_call!(FAMILY, 0x004b_71d0, readers::platform_swap(e)) {
            let divisor: f64 = e.mem.f64(AXIS_DIVISOR);
            let mut stick_x = narrow(axis_a as f64 / divisor); // -0x224
            let mut stick_y = narrow(axis_b as f64 / divisor); // -0x228
            let mut stick_z = narrow(axis_c as f64 / divisor); // -0x22c
            if e.call(0x008a_7570, &args![this]).u32() == 0xb {
                stick_x = 0.0;
                stick_y = 0.0;
                stick_z = 0.0;
            }
            let stick = local(frame, -0x238);
            let abs_x = f64::from(typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, stick_x)
            ));
            let scale = setting(e, STICK_SCALE_SETTING);
            // `FLD` the setting, `FMUL` the float, `FSTP`: [`x87_mul_store32`].
            let weighted = f32::from_bits(x87_mul_store32(scale.to_bits(), stick_y.to_bits()));
            let abs_weighted = f64::from(typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, weighted)
            ));
            let y_dominant = abs_weighted > abs_x;
            if !y_dominant {
                if (stick_x as f64) < zero {
                    or_word(e, word_slot, 0x4);
                } else if stick_x as f64 > zero {
                    or_word(e, word_slot, 0x8);
                }
            }
            if y_dominant {
                if (stick_y as f64) < zero {
                    or_word(e, word_slot, 0x2);
                } else if stick_y as f64 > zero {
                    or_word(e, word_slot, 0x1);
                }
            }
            e.mem.set_f32(stick, stick_x);
            e.mem.set_f32(stick.wrapping_add(4), stick_y);
            e.mem.set_f32(stick.wrapping_add(8), 0.0);
            e.mem.set_f32(MOVE_SPEED, 0.0f32);
            let mut full_speed = false; // -0x24a
            let lengthed = local(frame, -0x258);
            e.mem.set_f32(lengthed, stick_x);
            e.mem.set_f32(lengthed.wrapping_add(4), stick_y);
            e.mem.set_f32(lengthed.wrapping_add(8), 0.0);
            let length = f64::from(typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(lengthed))
            ));
            let clamped = if length > one {
                1.0f32
            } else {
                typed_call!(
                    pathing::FAMILY,
                    0x0045_7990,
                    pathing::point::length(e, Ptr::new(lengthed))
                )
            };
            let speed: f32 = e.mem.f32(MOVE_SPEED);
            if (speed as f64) < one {
                let high: f64 = e.mem.f64(STICK_THRESHOLD_HIGH);
                let low: f64 = e.mem.f64(STICK_THRESHOLD_LOW);
                if clamped as f64 > high {
                    e.mem.set_f32(MOVE_SPEED, 1.0f32);
                    full_speed = true;
                } else if clamped as f64 > low {
                    let a: f32 = e.mem.f32(STICK_REMAP_A);
                    let c: f32 = e.mem.f32(STICK_REMAP_C);
                    let mapped = e
                        .call(0x004b_3ab0, &args![a, 1.0f32, c, 1.0f32, clamped])
                        .f32();
                    e.mem.set_f32(MOVE_SPEED, mapped);
                    full_speed = true;
                } else {
                    let a: f32 = e.mem.f32(STICK_REMAP_D);
                    let b: f32 = e.mem.f32(STICK_REMAP_E);
                    let c: f32 = e.mem.f32(STICK_REMAP_C);
                    let mapped = e.call(0x004b_3ab0, &args![a, b, 0.0f32, c, clamped]).f32();
                    e.mem.set_f32(MOVE_SPEED, mapped);
                }
            }
            let stick_length = f64::from(typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(stick))
            ));
            if stick_length > zero {
                let run_asked = typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 9, 1)
                ) != 0
                    || typed_call!(
                        FAMILY,
                        0x00a2_4660,
                        controls::control_state(e, main_state, 9, 0)
                    ) != 0
                    || full_speed;
                // xNVSE's `MaybePreventRunningForControllers` (a jump at 00941702, the run block's
                // first instruction) is meant to skip to 00941792 (the walk flag) with the mods'
                // running disabled; the shipped 6.4.9 DLL reads the flag word as a byte
                // (`movzx eax, byte`, then `and eax, 800h`), so it never does and the gamepad
                // still runs. The shipped DLL is matched: nothing here (the intended blocking is
                // a candidate fixes row).
                if run_asked {
                    let process = process_of(e, this);
                    let mut run = e.vcall(process, 0x3e4, &args![]).u32() != 7
                        && !e.vcall(this, 0x358, &args![]).bool()
                        && !e.call(0x008b_bc10, &args![this]).bool();
                    if run {
                        let limit = setting(e, RUN_WEIGHT_SETTING);
                        let weight = e.mem.f32(this.wrapping_add(F_GRAB_WEIGHT));
                        run = (limit as f64) >= weight as f64;
                    }
                    if run {
                        or_word(e, word_slot, 0x200);
                    } else {
                        let walk = setting(e, WALK_SPEED_SETTING);
                        e.mem.set_f32(MOVE_SPEED, walk);
                        or_word(e, word_slot, 0x100);
                    }
                } else {
                    or_word(e, word_slot, 0x100);
                }
            }
            let speed: f32 = e.mem.f32(MOVE_SPEED);
            if speed as f64 > one && e.vcall(this, 0x358, &args![]).bool() {
                e.mem.set_f32(MOVE_SPEED, 1.0f32);
            }
            let speed: f32 = e.mem.f32(MOVE_SPEED);
            if speed as f64 > one && e.call(0x008b_bc10, &args![this]).bool() {
                e.mem.set_f32(MOVE_SPEED, 1.0f32);
            }
            let look_scale: f64 = e.mem.f64(LOOK_SCALE);
            let abs_z = f64::from(typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, stick_z)
            ));
            let abs_x2 = f64::from(typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, stick_x)
            ));
            let look_axis = if abs_x2 < abs_z {
                let abs_z2 = f64::from(typed_call!(
                    pathing::FAMILY,
                    0x0040_8840,
                    pathing::point::abs(e, stick_z)
                ));
                let abs_y = f64::from(typed_call!(
                    pathing::FAMILY,
                    0x0040_8840,
                    pathing::point::abs(e, stick_y)
                ));
                if abs_y < abs_z2 {
                    f64::from(typed_call!(
                        pathing::FAMILY,
                        0x0040_8840,
                        pathing::point::abs(e, stick_z)
                    ))
                } else {
                    f64::from(typed_call!(
                        pathing::FAMILY,
                        0x0040_8840,
                        pathing::point::abs(e, stick_x)
                    ))
                }
            } else {
                f64::from(typed_call!(
                    pathing::FAMILY,
                    0x0040_8840,
                    pathing::point::abs(e, stick_x)
                ))
            };
            e.mem.set_f32(LOOK_SPEED, narrow(look_axis * look_scale));
            let speed = e.call(0x008a_0b10, &args![this]).f64();
            let move_speed: f32 = e.mem.f32(MOVE_SPEED);
            let step = narrow(speed * move_speed as f64);
            typed_call!(
                pathing::FAMILY,
                0x0043_9180,
                pathing::point::scale_by(e, Ptr::new(stick), step)
            );
            if e.mem.u32(this.wrapping_add(8)) & 0x10 != 0 {
                let turn = local(frame, -0x298);
                let heading = e.call(0x0093_1d70, &args![this]).f32();
                e.call(0x0052_4ac0, &args![turn, -heading]);
                let turned = e
                    .call(0x004b_3ae0, &args![local(frame, -0x2a4), stick, turn])
                    .u32();
                let words = read_words(e, turned);
                for (i, word) in (0u32..).zip(words.iter()) {
                    e.mem.set_u32(stick.wrapping_add(4 * i), *word);
                }
            }
            let factor: f32 = e.mem.f32(STICK_FACTOR);
            typed_call!(
                pathing::FAMILY,
                0x0043_9180,
                pathing::point::scale_by(e, Ptr::new(stick), factor)
            );
            typed_call!(
                pathing::FAMILY,
                0x0063_c8a0,
                pathing::point::add_to(e, Ptr::new(position_copy), Ptr::new(stick))
            );
            let words = read_words(e, stick);
            for (i, word) in (0u32..).zip(words.iter()) {
                e.mem.set_u32(forward.wrapping_add(4 * i), *word);
            }
        } else {
            e.mem.set_f32(MOVE_SPEED, 1.0f32);
            or_word(e, word_slot, 0x40);
            let keys = local(frame, -0x2ac);
            e.mem.set_f32(keys, axis_a as f32);
            e.mem.set_f32(keys.wrapping_add(4), axis_b as f32);
            let key_length = f64::from(typed_call!(
                pathing::FAMILY,
                0x0058_9850,
                pathing::point::length_2d(e, Ptr::new(keys))
            ));
            let key_limit: f64 = e.mem.f64(KEY_AXIS_LIMIT);
            if key_length > key_limit {
                typed_call!(
                    FAMILY,
                    0x00a2_4280,
                    controls::set_control_held(e, main_state, 9)
                );
                let process = process_of(e, this);
                if e.vcall(process, 0x3e4, &args![]).u32() != 7
                    && !e.vcall(this, 0x358, &args![]).bool()
                    && !e.call(0x008b_bc10, &args![this]).bool()
                {
                    or_word(e, word_slot, 0x200);
                }
            }
            let run_held = |e: &mut Engine| {
                typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 9, 1)
                ) != 0
                    || typed_call!(
                        FAMILY,
                        0x00a2_4660,
                        controls::control_state(e, main_state, 9, 0)
                    ) != 0
            };
            if !typed_call!(FAMILY, 0x004b_71d0, readers::platform_swap(e))
                && byte(e, this.wrapping_add(F_ALWAYS_RUN))
            {
                if !run_held(e) {
                    let process = process_of(e, this);
                    if e.vcall(process, 0x3e4, &args![]).u32() != 7
                        && !e.vcall(this, 0x358, &args![]).bool()
                        && !e.call(0x008b_bc10, &args![this]).bool()
                    {
                        typed_call!(
                            FAMILY,
                            0x00a2_4280,
                            controls::set_control_held(e, main_state, 9)
                        );
                        or_word(e, word_slot, 0x200);
                    }
                }
            } else if run_held(e) {
                let process = process_of(e, this);
                if e.vcall(process, 0x3e4, &args![]).u32() != 7
                    && !e.vcall(this, 0x358, &args![]).bool()
                    && !e.call(0x008b_bc10, &args![this]).bool()
                {
                    or_word(e, word_slot, 0x200);
                }
            }
            let limit = setting(e, RUN_WEIGHT_SETTING);
            let weight = e.mem.f32(this.wrapping_add(F_GRAB_WEIGHT));
            if (limit as f64) < weight as f64 {
                and_word(e, word_slot, 0xfdff);
            }
            // xNVSE's `MaybePreventRunningForNonController` (the call at 00941b60): with the mods'
            // running disabled, the run bit (0x200) of the move flags at EBP-0x6C cleared first.
            let alt = e.controls_alt();
            if alt != 0 && alt & engine_core::extend::controls_alt::RUNNING != 0 {
                and_word(e, word_slot, 0xfdff);
            }
            let speed = e.call(0x008a_0b10, &args![this]).f32();
            let move_speed: f32 = e.mem.f32(MOVE_SPEED);
            let step = speed * move_speed;
            typed_call!(
                pathing::FAMILY,
                0x0043_9180,
                pathing::point::scale_by(e, Ptr::new(forward), step)
            );
            let step = speed * move_speed;
            typed_call!(
                pathing::FAMILY,
                0x0043_9180,
                pathing::point::scale_by(e, Ptr::new(right), step)
            );
            let key_pressed = |e: &mut Engine, key: i32| movement_key(e, main_state, key);
            if key_pressed(e, 0) {
                typed_call!(
                    pathing::FAMILY,
                    0x0063_c8a0,
                    pathing::point::add_to(e, Ptr::new(position_copy), Ptr::new(right))
                );
                if e.mem.u16(word_slot) & 0x200 == 0 {
                    or_word(e, word_slot, 0x100);
                }
                or_word(e, word_slot, 0x1);
            }
            if key_pressed(e, 1) {
                e.call(0x0045_78c0, &args![position_copy, right]);
                if e.mem.u16(word_slot) & 0x200 == 0 {
                    or_word(e, word_slot, 0x100);
                }
                or_word(e, word_slot, 0x2);
            }
            if key_pressed(e, 2) {
                e.call(0x0045_78c0, &args![position_copy, forward]);
                if e.mem.u16(word_slot) & 0x200 == 0 {
                    or_word(e, word_slot, 0x100);
                }
                or_word(e, word_slot, 0x4);
            }
            if key_pressed(e, 3) {
                typed_call!(
                    pathing::FAMILY,
                    0x0063_c8a0,
                    pathing::point::add_to(e, Ptr::new(position_copy), Ptr::new(forward))
                );
                if e.mem.u16(word_slot) & 0x200 == 0 {
                    or_word(e, word_slot, 0x100);
                }
                or_word(e, word_slot, 0x8);
            }
        }
        // ---- 00941d13: apply the input ----
        if e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) == 4 {
            and_word(e, word_slot, 0xffc0);
        }
        let mover = e.mem.u32(this.wrapping_add(F_MOVER));
        let word_value = e.mem.u16(word_slot) as u32;
        e.vcall(mover, 0xc, &args![word_value]);
        if crouch_handled {
            e.call(0x0088_4f80, &args![this]);
        }
        let mover = e.mem.u32(this.wrapping_add(F_MOVER));
        e.vcall(mover, 0x18, &args![delta]);
        typed_call!(
            FAMILY,
            0x0095_03d0,
            player_steps::update_temp_third_person(e, this)
        );
        typed_call!(
            FAMILY,
            0x0095_0530,
            player_steps::update_temp_first_person(e, this)
        );
        let third_person = e.mem.u8(this.wrapping_add(F_THIRD_PERSON));
        e.mem.set_u8(this.wrapping_add(0x648), third_person);
        e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON_SAVED), 1);
        e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON), 1);
        let skip_cancel = held_attack_goes_on(e, this, main_state);
        if !skip_cancel {
            let process = process_of(e, this);
            let weight = e.vcall(process, 0x444, &args![]).f64();
            if weight != zero || weight.is_nan() {
                let in_vats_playback = e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) == 4
                    && e.call(0x009c_71c0, &args![VATS_OBJECT]).u32() != 0
                    && {
                        let record = e.call(0x009c_71c0, &args![VATS_OBJECT]).u32();
                        e.mem.u8(record.wrapping_add(8)) != 0
                    };
                if !in_vats_playback {
                    let process = process_of(e, this);
                    e.vcall(process, 0x434, &args![0u32]);
                }
            }
        }
        let mut busy = false; // -0x2b9
        {
            let process = process_of(e, this);
            if e.vcall(this, 0x230, &args![]).bool()
                || e.vcall(this, 0x234, &args![]).bool()
                || e.mem.u32(this.wrapping_add(0x108)) != 0
                || e.call(0x008a_7570, &args![this]).u32() == 0x0a
                || e.vcall(process, 0x4bc, &args![]).u32() != 0
            {
                busy = true;
            }
        }
        if busy || typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 1)) {
            let mover = e.mem.u32(this.wrapping_add(F_MOVER));
            e.call(0x009e_a360, &args![mover, 0x33fu32, 0u32]);
        }
        if !busy && !typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 8)) {
            let grab_type = e.mem.u32(this.wrapping_add(F_GRAB_TYPE));
            if grab_type == 2 || grab_type == 3 {
                e.mem.set_u32(AIM_HOLD_WORD, 0u32);
                e.mem.set_f32(AIM_HOLD_TIME, 0.0f32);
            } else {
                // xNVSE's `GetControlState_Aiming_IsPressedHook` and `_IsHeldHook` (the calls at
                // 00941f4f and 00941f5f): each read is made, and answers 0 with the mods' aiming
                // disabled.
                let aim = engine_core::extend::controls_alt::AIMING_OR_BLOCKING;
                if (typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 6, 1)
                ) != 0
                    && !alt_blocked(e, aim))
                    || (typed_call!(
                        FAMILY,
                        0x00a2_4660,
                        controls::control_state(e, main_state, 6, 0)
                    ) != 0
                        && !alt_blocked(e, aim))
                {
                    let process = process_of(e, this);
                    if e.vcall(process, 0x3e4, &args![]).u32() != 7
                        && !e.call(0x008b_bc10, &args![this]).bool()
                        && e.mem.u8(this.wrapping_add(F_WANT_THIRD_PERSON))
                            == e.mem.u8(this.wrapping_add(F_ACTUALLY_THIRD_PERSON))
                        && !e.call(0x0096_7ae0, &args![this]).bool()
                        && {
                            let process = process_of(e, this);
                            e.vcall(process, 0x3f8, &args![]).bool()
                        }
                    {
                        // 00941fea: a weapon raises the iron sights unless it
                        // is a melee one (`006450c0`) that is drawn, which
                        // blocks; without a weapon, a drawn actor blocks.
                        let block = if weapon_form != 0 {
                            (0..=2).contains(&(e.mem.u8(weapon_form.wrapping_add(0xf4)) as i8))
                                && e.call(0x008a_16d0, &args![this]).bool()
                        } else {
                            e.call(0x008a_16d0, &args![this]).bool()
                        };
                        if block {
                            e.call(0x0089_4cc0, &args![this, 1u32]);
                        } else {
                            e.call(0x008b_b650, &args![this, 1u32, 0u32, 0u32]);
                        }
                        if e.mem.u8(VANITY_ON) == 0 || e.mem.u8(VANITY_ORBITING) != 0 {
                            moved_flag = true;
                        }
                    }
                } else if typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 6, 2)
                ) != 0
                    || typed_call!(
                        FAMILY,
                        0x00a2_4660,
                        controls::control_state(e, main_state, 6, 0)
                    ) == 0
                    || e.call(0x0096_7ae0, &args![this]).bool()
                {
                    let mut release = e.call(0x008b_bc10, &args![this]).bool();
                    if !release {
                        let process = process_of(e, this);
                        release = e.vcall(process, 0x3e4, &args![]).u32() == 7;
                    }
                    if release {
                        e.call(0x008b_b650, &args![this, 0u32, 0u32, 0u32]);
                        e.call(0x0089_4cc0, &args![this, 0u32]);
                        moved_flag = true;
                    }
                }
                let process = process_of(e, this);
                let word_value = e.mem.u16(word_slot);
                if e.vcall(process, 0x3f8, &args![]).bool() && word_value & 0x800 == 0 {
                    if e.call(0x0094_8310, &args![this]).bool() {
                        moved_flag = true;
                    }
                } else {
                    e.mem.set_u32(AIM_HOLD_WORD, 0u32);
                    e.mem.set_f32(AIM_HOLD_TIME, 0.0f32);
                }
            }
        }
        if !busy
            && !typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 1))
            // xNVSE's `GetControlState_JumpingHook` (the call at 0094215f): 0 with the mods'
            // jumping disabled.
            && typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 0x0c, 1)
            ) != 0
            && !alt_blocked(e, engine_core::extend::controls_alt::JUMPING)
            && !e.vcall(this, 0x358, &args![]).bool()
        {
            let node = e.vcall(this, 0x1e4, &args![]).u32();
            let kind = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, node, 4)
            );
            if !e.call(0x005f_2670, &args![u32::from(kind)]).bool()
                && e.call(0x008a_7570, &args![this]).u32() != 0x0b
            {
                let node = e.vcall(this, 0x1e4, &args![]).u32();
                if e.call(0x008a_7570, &args![this]).u32() == 0x0c
                    && e.call(0x0049_1040, &args![node, 1u32]).u32() != 0
                {
                    let held = e.call(0x0049_1040, &args![node, 1u32]).u32();
                    let owner = e.call(0x0048_f7f0, &args![held]).u32();
                    if e.call(0x005f_4db0, &args![owner]).bool() {
                        e.call(0x008a_73e0, &args![this, u32::MAX, 0u32]);
                    }
                }
                if e.call(0x008a_7570, &args![this]).u32() != 0x0c {
                    // The free hands test (its answer unused; `005a2030` after it is a read).
                    e.call(0x0088_49c0, &args![this]);
                    let held_6 = typed_call!(
                        FAMILY,
                        0x00a2_4660,
                        controls::control_state(e, main_state, 6, 0)
                    ) != 0;
                    let blocking = e.call(0x0089_4d60, &args![this]).bool();
                    if held_6 {
                        if typed_call!(
                            interface::FAMILY,
                            0x0070_3350,
                            interface::interface_cpp::fn_00703350(e)
                        ) == 0
                        {
                            let controller = e.call(0x0093_06d0, &args![this]).u32();
                            if e.call(0x005c_0880, &args![controller]).u32() == 0 {
                                let low = e.mem.u8(word_slot) as u32;
                                e.call(0x0089_4f90, &args![this, low]);
                            }
                        } else if !blocking {
                            let controller = e.call(0x0093_06d0, &args![this]).u32();
                            if e.call(0x0094_4400, &args![controller]).bool() {
                                e.vcall(this, 0x254, &args![]);
                            }
                        }
                    } else {
                        let controller = e.call(0x0093_06d0, &args![this]).u32();
                        if e.call(0x0094_4400, &args![controller]).bool() {
                            e.vcall(this, 0x254, &args![]);
                        }
                    }
                    e.call(0x0095_f6a0, &args![this]);
                    moved_flag = true;
                }
            }
        }
        if !e.vcall(this, 0x448, &args![]).bool() {
            let holder = this.wrapping_add(0x44);
            if typed_call!(
                extra_data::FAMILY,
                0x0041_cd70,
                extra_data::packages::trespass_package(e, holder)
            ) != 0
            {
                let holder = this.wrapping_add(0x44);
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_cda0,
                    extra_data::packages::remove_trespass_package(e, holder)
                );
            }
        }
        // The wait key. xNVSE's `WaitMenuControlPress::GetPCControlFlags_Hook` (the call at
        // 0094239c): the control flags read (`005a03d0`, in place), then 1 with the mods' waiting
        // disabled.
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x0f, 1)
        ) != 0
            && !(e.mem.u8(this.wrapping_add(0x680)) != 0
                || alt_blocked(e, engine_core::extend::controls_alt::WAIT))
        {
            let icon = FAST_TRAVEL_ICON;
            if e.vcall(this, 0x448, &args![]).bool() {
                show_text(e, WAIT_MESSAGE_ACTOR_STATE, icon);
            } else if e.call(0x0095_3c80, &args![this]).bool() {
                show_text(e, WAIT_MESSAGE_PLAYER_STATE, icon);
            } else {
                let distance: f32 = e.mem.f32(INTERACT_DISTANCE);
                let parent = e.mem.u32(this.wrapping_add(0x40));
                let position = e.vcall(this, 0x1f4, &args![]).u32();
                if e.call(0x0088_5520, &args![this, position, parent, distance])
                    .bool()
                {
                    show_text(e, WAIT_MESSAGE_ENEMIES_NEAR, icon);
                } else {
                    let player = e.mem.u32(PLAYER_SINGLETON);
                    let interior = e.call(0x0057_5d10, &args![player]).u8();
                    if e.call(0x0097_64a0, &args![PROCESS_LISTS, interior as u32])
                        .bool()
                    {
                        show_text(e, WAIT_MESSAGE_PROCESS_LISTS, icon);
                    } else {
                        let player = e.mem.u32(PLAYER_SINGLETON);
                        let controller = e.call(0x0093_06d0, &args![player]).u32();
                        let first = e.call(0x005c_0880, &args![controller]).u32();
                        let second = if first == 1 {
                            1
                        } else {
                            let player = e.mem.u32(PLAYER_SINGLETON);
                            let controller = e.call(0x0093_06d0, &args![player]).u32();
                            e.call(0x005c_0880, &args![controller]).u32()
                        };
                        if first == 1 || second == 2 {
                            show_text(e, WAIT_MESSAGE_IN_AIR, icon);
                        } else {
                            let player = e.mem.u32(PLAYER_SINGLETON);
                            let parent = e.mem.u32(player.wrapping_add(0x40));
                            let cannot_wait = e.call(0x0054_44c0, &args![parent]).bool() || {
                                let player = e.mem.u32(PLAYER_SINGLETON);
                                !e.call(0x0094_4360, &args![player]).bool()
                            };
                            if cannot_wait {
                                show_text(e, WAIT_MESSAGE_NOT_HERE, icon);
                            } else if e.call(0x0050_98e0, &args![PROCESS_LISTS]).bool() {
                                show_text(e, WAIT_MESSAGE_BUSY, icon);
                            } else {
                                let waiting = e.mem.u32(this.wrapping_add(F_PROCESS)) != 0 && {
                                    let process_like = e.mem.u32(this.wrapping_add(F_PROCESS));
                                    e.vcall(process_like, 0x764, &args![]).f64() != zero
                                };
                                if waiting {
                                    show_text(e, WAIT_MESSAGE_BUSY, icon);
                                } else {
                                    let player = e.mem.u32(PLAYER_SINGLETON);
                                    let target = Ptr::new(player.wrapping_add(MAGIC_TARGET_BASE));
                                    if typed_call!(
                                        magic::FAMILY,
                                        0x0082_2e00,
                                        magic_target::loses_health(e, target)
                                    ) {
                                        show_text(e, WAIT_MESSAGE_MAGIC, icon);
                                    } else {
                                        typed_call!(
                                            interface::FAMILY,
                                            0x0070_54f0,
                                            interface::interface_cpp::interface_create_sleep_menu(
                                                e, 0
                                            )
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON), 1);
        e.vcall(this, 0x1e0, &args![]);
        let ahead: f32 = e.mem.f32(MOVE_SPEED);
        let behind: f32 = e.mem.f32(LOOK_SPEED);
        e.call(0x0089_5110, &args![this, ahead, behind]);
        let process = process_of(e, this);
        e.vcall(process, 0x41c, &args![this]);
        let saved_third_person = e.mem.u8(this.wrapping_add(0x648));
        e.mem
            .set_u8(this.wrapping_add(F_THIRD_PERSON), saved_third_person);
        e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON_SAVED), 0);
        if e.mem.u8(this.wrapping_add(0x658)) != 0 {
            e.call(0x0094_df80, &args![this]);
        }
        if e.mem.u8(WORLD_FLAG) != 0 || {
            let setting = FREE_FLIGHT_SETTING.wrapping_add(4);
            e.mem.u8(setting) != 0
        } {
            if !(e.mem.u32(this.wrapping_add(8)) & 0x10 != 0) {
                let controller = e.call(0x0093_06d0, &args![this]).u32();
                if controller != 0 {
                    e.call(0x0056_20e0, &args![controller, position_copy]);
                    let value = e.call(0x0045_8b20, &args![]).u32();
                    e.call(0x0080_fb00, &args![controller, value]);
                }
                e.call(0x0069_3ef0, &args![this, 1u32]);
            }
            free_flight_push(e, this, frame, position_copy, second_copy, delta);
        } else {
            e.call(0x0069_3ef0, &args![this, 0u32]);
        }
        let mover = e.mem.u32(this.wrapping_add(F_MOVER));
        typed_call!(
            FAMILY,
            0x009e_a570,
            player_steps::set_side(e, mover, forward)
        );
        let mover = e.mem.u32(this.wrapping_add(F_MOVER));
        e.vcall(mover, 0x14, &args![delta]);
        typed_call!(
            FAMILY,
            0x0094_7b10,
            player_steps::check_border_region(e, this)
        );
        if e.mem.u16(word_slot) & 0xf != 0 {
            moved_flag = true;
        }
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x19, 1)
        ) != 0
        {
            let reactor = e.mem.u32(FAST_TRAVEL_REACTOR);
            e.call(0x0085_09a0, &args![reactor]);
        }
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x1a, 1)
        ) != 0
        {
            let reactor = e.mem.u32(FAST_TRAVEL_REACTOR);
            e.call(0x0085_09f0, &args![reactor]);
        }
        // xNVSE's `GetControlState_VATSHook` (the call at 00942884): 0 with the mods' V.A.T.S.
        // disabled.
        let quick_slot = typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 0x10, 1)
        ) > 0 // -0x309
            && !alt_blocked(e, engine_core::extend::controls_alt::ENTER_VATS);
        let mut run_body = e.mem.u8(QUICK_MENU_HELD) != 0;
        if !run_body && quick_slot {
            run_body = !(typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 8))
                || e.vcall(this, 0x214, &args![]).u32() != 0
                || e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) == 4
                || e.call(0x0096_7ae0, &args![this]).bool()
                || (typed_call!(
                    interface::FAMILY,
                    0x0070_5a00,
                    interface::interface_cpp::interface_is_in_pipboy_menu(e)
                ) != 0)
                || e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) != 0
                || typed_call!(
                    ai::FAMILY,
                    0x0088_46e0,
                    ai::actor_frame::mover_flags(e, Ptr::new(this))
                ) & 0x800
                    != 0);
        }
        if run_body {
            if e.call(0x007f_52c0, &args![]).bool() {
                if quick_slot {
                    let player = e.mem.u32(PLAYER_SINGLETON);
                    let flag = !(e.mem.u8(player.wrapping_add(0x64a)) != 0);
                    e.mem.set_u8(VATS_ENDED_THIRD_PERSON, flag as u8);
                }
                let mut pipboy_ok = false; // -0x30a
                let class = e.call(0x008a_7570, &args![this]).u32();
                if class == u32::MAX || class == 7 {
                    let a = e
                        .call(0x0049_1040, &args![animation_third_person, 4u32])
                        .u32();
                    let b = e
                        .call(0x0049_1040, &args![animation_third_person, 4u32])
                        .u32();
                    let x = if a != 0 {
                        e.call(0x0048_f7f0, &args![a]).u32()
                    } else {
                        0
                    };
                    let id = if x != 0 {
                        e.call(0x005f_2420, &args![x]).i32()
                    } else {
                        0xff
                    };
                    if !(0xc4..0xc7).contains(&id) {
                        pipboy_ok = true;
                    } else if a != 0 {
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0049_74a0,
                            animation::idle_save::skip_next_blend(
                                e,
                                Ptr::new(animation_third_person)
                            )
                        );
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0049_94f0,
                            animation::clear::blend_out(
                                e,
                                Ptr::new(animation_third_person),
                                4,
                                0u8,
                            )
                        );
                        if b != 0 {
                            typed_call!(
                                crate::animation::FAMILY,
                                0x0049_74a0,
                                animation::idle_save::skip_next_blend(
                                    e,
                                    Ptr::new(animation_first_person)
                                )
                            );
                            typed_call!(
                                crate::animation::FAMILY,
                                0x0049_94f0,
                                animation::clear::blend_out(
                                    e,
                                    Ptr::new(animation_first_person),
                                    4,
                                    0u8,
                                )
                            );
                        }
                    }
                }
                let mut opened = false;
                if pipboy_ok && !byte(e, this.wrapping_add(F_TEMP_FIRST_PERSON)) {
                    let first = e.call(0x0071_6440, &args![]).f64();
                    let second = e.call(0x0094_43f0, &args![]).f64();
                    if first == second
                        && !byte(e, this.wrapping_add(F_TEMP_THIRD_PERSON))
                        && e.call(0x008a_16d0, &args![this]).bool()
                        && !e.call(0x0095_0090, &args![this]).bool()
                        && !byte(e, this.wrapping_add(F_THIRD_PERSON))
                        && e.mem.u8(this.wrapping_add(F_WANT_THIRD_PERSON))
                            == e.mem.u8(this.wrapping_add(F_THIRD_PERSON))
                    {
                        opened = true;
                    }
                }
                if opened {
                    let form = e.call(0x005d_2860, &args![]).u32();
                    e.call(0x0052_9c90, &args![form]);
                    typed_call!(
                        FAMILY,
                        0x0086_fd90,
                        image_space::update_image_space(e, main, 1)
                    );
                    typed_call!(
                        interface::FAMILY,
                        0x0070_5640,
                        interface::interface_cpp::interface_create_vats_menu(e)
                    );
                    e.mem.set_u8(QUICK_MENU_HELD, 0);
                } else {
                    e.mem.set_u8(QUICK_MENU_HELD, 1);
                    e.call(0x008a_6840, &args![this, 1u32]);
                    if e.call(0x0095_0090, &args![this]).bool()
                        || byte(e, this.wrapping_add(F_THIRD_PERSON))
                    {
                        e.call(0x0095_00a0, &args![this]);
                        e.call(0x0095_1a10, &args![this, 1u32]);
                        e.mem.set_u8(this.wrapping_add(F_WANT_THIRD_PERSON), 0);
                        e.mem.set_u8(this.wrapping_add(F_THIRD_PERSON), 0);
                    }
                }
            } else {
                e.with_stack(12, |e, found| {
                    let audio = e.mem.u32(AUDIO);
                    let result = e
                        .call(
                            AUDIO_GET_SOUND_HANDLE_BY_NAME,
                            &args![audio, found, QUICK_MENU_SOUND_NAME, 0x121u32],
                        )
                        .u32();
                    e.call(SOUND_HANDLE_PLAY, &args![result, 0u32]);
                    e.call(SOUND_HANDLE_DESTRUCT, &args![found]);
                });
                e.mem.set_u8(QUICK_MENU_HELD, 0);
            }
            moved_flag = true;
        }
        if !e.call(0x0096_7ae0, &args![this]).bool()
            && e.mem.u32(PENDING_ACTIVATION) == 0
            && !byte(e, this.wrapping_add(F_TEMP_FIRST_PERSON))
            && (!byte(e, this.wrapping_add(F_TEMP_THIRD_PERSON)) || e.mem.u8(VANITY_ON) != 0)
            && e.mem.u8(QUICK_MENU_HELD) == 0
        {
            if (typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 0x0d, 1)
            ) != 0
                || typed_call!(
                    FAMILY,
                    0x00a2_4660,
                    controls::control_state(e, main_state, 0x0d, 0)
                ) != 0)
                && !typed_call!(
                    FAMILY,
                    0x005a_03f0,
                    readers::controls_disabled(e, this, 0x10)
                )
            {
                {
                    if !typed_call!(
                        interface::FAMILY,
                        0x0070_2360,
                        interface::interface_cpp::interface_is_in_menu_mode(e)
                    ) && e.mem.u8(VIEW_TOGGLE_ALLOWED) != 0
                    {
                        moved_flag = true;
                        e.mem.set_u8(VIEW_TOGGLE_HELD, 1);
                        if e.mem.u8(VANITY_ON) == 0 {
                            let actually = e.mem.u8(this.wrapping_add(F_ACTUALLY_THIRD_PERSON));
                            e.mem.set_u8(SAVED_THIRD_PERSON, actually);
                            typed_call!(
                                FAMILY,
                                0x0095_0110,
                                player_steps::set_first_person(e, this, 0)
                            );
                            e.mem.set_f32(IDLE_TIME, 0.0f32);
                            e.mem.set_u8(VANITY_ORBITING, 0);
                            e.mem.set_u8(VANITY_ON, 1);
                            e.call(0x0077_1700, &args![0x14u32]);
                            e.mem.set_f32(CAMERA_ZOOM_TARGET, 0.0f32);
                            let value: f32 = e.mem.f32(CAMERA_DISTANCE);
                            e.mem.set_f32(SAVED_CAMERA_DISTANCE, value);
                        }
                        let timer: f32 = e.mem.f32(VIEW_TOGGLE_TIMER);
                        e.mem.set_f32(VIEW_TOGGLE_TIMER, timer + delta);
                    }
                }
            } else if typed_call!(
                FAMILY,
                0x00a2_4660,
                controls::control_state(e, main_state, 0x0d, 2)
            ) != 0
                || (e.mem.u8(VANITY_ON) != 0 && e.mem.u8(VANITY_ORBITING) == 0)
            {
                e.mem.set_f32(IDLE_TIME, 0.0f32);
                e.mem.set_u8(VANITY_ORBITING, 0);
                e.mem.set_u8(VANITY_ON, 0);
                e.call(0x0077_1700, &args![1u32]);
                let limit = setting(e, VIEW_TOGGLE_HOLD_TIME);
                let timer: f32 = e.mem.f32(VIEW_TOGGLE_TIMER);
                if limit as f64 > timer as f64 {
                    let same = if typed_call!(FAMILY, 0x004b_71d0, readers::platform_swap(e)) {
                        true
                    } else {
                        let a: f32 = e.mem.f32(CAMERA_DISTANCE);
                        let b: f32 = e.mem.f32(SAVED_CAMERA_DISTANCE);
                        a == b
                    };
                    if same
                        && !typed_call!(
                            FAMILY,
                            0x005a_03f0,
                            readers::controls_disabled(e, this, 0x10)
                        )
                    {
                        if e.mem.u8(SAVED_THIRD_PERSON) != 0 {
                            let flag = e.mem.u8(this.wrapping_add(F_TEMP_SWITCH_BACK)) == 0;
                            typed_call!(
                                FAMILY,
                                0x0095_0110,
                                player_steps::set_first_person(e, this, u8::from(flag))
                            );
                        }
                        e.mem.set_u8(this.wrapping_add(F_TEMP_THIRD_PERSON), 0);
                        e.mem.set_u8(this.wrapping_add(F_TEMP_SWITCH_BACK), 0);
                    }
                }
                e.mem.set_f32(VIEW_TOGGLE_TIMER, 0.0f32);
                moved_flag = true;
                e.mem.set_u8(VIEW_TOGGLE_HELD, 0);
                e.mem.set_f32(CAMERA_ZOOM_STEP, 0.0f32);
                e.mem.set_f32(CAMERA_ZOOM_TARGET, 0.0f32);
            }
        }
        let mut weapon_ready = false; // -0x345
        let process = process_of(e, this);
        if e.vcall(process, 0x4c8, &args![]).u32() != 0 && e.mem.u16(word_slot) & 0xf != 0 {
            weapon_ready = true;
        }
        if typed_call!(
            FAMILY,
            0x00a2_4660,
            controls::control_state(e, main_state, 5, 1)
        ) != 0
            || weapon_ready
        {
            'second_activation: {
                if e.mem.u8(QUICK_MENU_HELD) != 0
                    || e.call(0x0096_7ae0, &args![this]).bool()
                    || typed_call!(
                        interface::FAMILY,
                        0x0070_2360,
                        interface::interface_cpp::interface_is_in_menu_mode(e)
                    )
                    || e.vcall(this, 0x234, &args![]).bool()
                    || grab_flag
                    || (e.mem.u8(this.wrapping_add(F_TEMP_FIRST_PERSON)) != 0
                        || e.mem.u8(this.wrapping_add(F_TEMP_THIRD_PERSON)) != 0)
                {
                    break 'second_activation;
                }
                let reference = typed_call!(
                    interface::FAMILY,
                    0x0070_3350,
                    interface::interface_cpp::fn_00703350(e)
                ); // -0x34c
                let mut allow = true; // -0x34d
                let mut blocked = false; // -0x34e
                if reference != 0 && e.call(0x0056_8680, &args![reference]).bool() && cached {
                    blocked = true;
                }
                if typed_call!(FAMILY, 0x005a_03f0, readers::controls_disabled(e, this, 1)) {
                    blocked = true;
                }
                if reference != 0 && e.vcall(reference, 0x224, &args![]).bool() {
                    let cast = e
                        .call(
                            0x00ec_43fb,
                            &args![reference, 0u32, 0x0118_41ccu32, 0x011a_28e0u32, 0u32],
                        )
                        .u32();
                    if cast != 0 && e.call(0x008c_e390, &args![cast]).u32() == 0 {
                        blocked = true;
                    }
                }
                if reference != 0 && e.vcall(reference, 0x100, &args![]).bool() {
                    let ref_process = e.mem.u32(reference.wrapping_add(0x68));
                    let distance: f32 = e.mem.f32(INTERACT_DISTANCE);
                    if !e.vcall(reference, 0x22c, &args![0u32]).bool() {
                        let position = e.vcall(reference, 0x1f4, &args![]).u32();
                        let cell = e.mem.u32(reference.wrapping_add(0x40));
                        if e.call(0x0088_5520, &args![reference, position, cell, distance])
                            .bool()
                        {
                            blocked = true;
                        } else {
                            let cell = e.mem.u32(this.wrapping_add(0x40));
                            let player = e.mem.u32(PLAYER_SINGLETON);
                            let position = e.vcall(player, 0x1f4, &args![]).u32();
                            if e.call(0x0088_5520, &args![player, position, cell, distance])
                                .bool()
                            {
                                blocked = true;
                            } else if ref_process != 0
                                && e.vcall(ref_process, 0x610, &args![]).u32() == 5
                            {
                                blocked = true;
                            } else if ref_process != 0
                                && e.vcall(ref_process, 0x610, &args![]).u32() == 6
                            {
                                blocked = true;
                            }
                        }
                    }
                }
                let state = e.vcall(this, 0x214, &args![]).u32();
                let index = state.wrapping_sub(1);
                if index <= 9 && index != 3 && index != 8 {
                    blocked = true;
                }
                if e.call(0x008a_7570, &args![this]).u32() != u32::MAX {
                    blocked = true;
                }
                if e.mem.u8(this.wrapping_add(F_WANT_THIRD_PERSON))
                    != e.mem.u8(this.wrapping_add(F_THIRD_PERSON))
                {
                    blocked = true;
                }
                if e.call(0x0094_4340, &args![this]).bool() {
                    blocked = true;
                }
                let mut activated = false; // -0x365
                if !blocked {
                    if reference == 0 || !e.vcall(reference, 0x100, &args![]).bool() {
                        typed_call!(
                            interface::FAMILY,
                            0x0070_62e0,
                            interface::interface_cpp_p2::interface_set_info_for_ref(e, 0, 0, 0)
                        );
                    }
                    if reference != 0 && !weapon_ready {
                        e.with_stack(8, |e, list| {
                            e.call(LIST_CONSTRUCT, &args![list]);
                            e.call(
                                0x005e_58f0,
                                &args![0x1bu32, this, reference, list, reference],
                            );
                            if !both_zero(e, list.addr()) {
                                if !e.call(0x007a_a720, &args![list, reference]).bool() {
                                    let activator = e.call(0x0077_8930, &args![reference]).u32();
                                    if e.call(
                                        0x0057_3170,
                                        &args![reference, this, 0u32, 0u32, activator],
                                    )
                                    .bool()
                                    {
                                        allow = false;
                                    }
                                }
                            } else {
                                let activator = e.call(0x0077_8930, &args![reference]).u32();
                                // The seam at `0x00943279` (JIP LN NVSE's InteractionDisabled,
                                // the activation half): an answer skips the activation, as if
                                // it had failed.
                                let skipped = e
                                    .hook_users(engine_core::extend::Hook::InteractionDisabled)
                                    != 0
                                    && e.site(0x0094_3279, &[reference]).is_some();
                                if !skipped
                                    && e.call(
                                        0x0057_3170,
                                        &args![reference, this, 0u32, 0u32, activator],
                                    )
                                    .bool()
                                {
                                    allow = false;
                                } else {
                                    let owner = e.call(0x0056_9160, &args![reference]).u32();
                                    if owner != 0 {
                                        let owner = e.call(0x0056_9160, &args![reference]).u32();
                                        let level = (typed_call!(
                                            extra_data::FAMILY,
                                            0x0043_09e0,
                                            extra_data::objects::lock_level(e, owner, reference)
                                        )
                                            as u32);
                                        if level != 5
                                            && !e.call(0x0057_b460, &args![reference]).bool()
                                        {
                                            allow = false;
                                        }
                                    }
                                }
                            }
                            typed_call!(
                                scene::FAMILY,
                                0x0046_ffb0,
                                scene::containers::list_destruct(e, list)
                            );
                        });
                    } else {
                        activated = true;
                    }
                    if allow {
                        let process = process_of(e, this);
                        if e.vcall(process, 0x4c8, &args![]).u32() != 0 {
                            let process = process_of(e, this);
                            let object = e.vcall(process, 0x4c8, &args![]).u32();
                            activated = !e
                                .call(0x0057_3170, &args![object, this, 0u32, 0u32, 1u32])
                                .bool();
                        } else {
                            activated = true;
                        }
                    }
                }
                if activated || blocked {
                    e.with_stack(0x30, |e, scratch| {
                        let sound = scratch.addr();
                        let temporary = scratch.addr().wrapping_add(0x14);
                        e.call(SOUND_HANDLE_CONSTRUCT, &args![sound]);
                        let found = this.wrapping_add(0x44);
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_8940,
                            extra_data::access::creature_awake_sound(e, found, sound)
                        );
                        let sound_form = e.call(0x0082_ec10, &args![]).u32();
                        if !e.call(SOUND_HANDLE_IS_VALID, &args![sound]).bool() && sound_form != 0 {
                            let name = e.call(0x0051_1840, &args![sound_form]).u32();
                            let audio = e.mem.u32(AUDIO);
                            let result = e
                                .call(
                                    0x00ad_7480,
                                    &args![audio, temporary, name, 0x121u32, sound_form],
                                )
                                .u32();
                            e.call(SOUND_HANDLE_ASSIGN, &args![sound, result]);
                            e.call(SOUND_HANDLE_DESTRUCT, &args![temporary]);
                        }
                        if !e.call(0x00ad_8930, &args![sound]).bool() {
                            e.call(SOUND_HANDLE_PLAY, &args![sound, 0u32]);
                        }
                        let found = this.wrapping_add(0x44);
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_a090,
                            extra_data::access::set_creature_awake_sound(e, found, sound)
                        );
                        e.call(SOUND_HANDLE_DESTRUCT, &args![sound]);
                    });
                }
                moved_flag = true;
            }
        }
        // ---- 00943487: camera orbit, effects and animation refresh ----
        if e.mem.u8(VANITY_ORBITING) != 0 {
            if moved_flag
                || typed_call!(
                    FAMILY,
                    0x005a_03f0,
                    readers::controls_disabled(e, this, 0x10)
                )
            {
                e.call(0x0095_00a0, &args![this]);
            } else {
                // Each step on the x87 stack, rounded at the thread's precision (009434c6..):
                // setting x scale x delta, then the zoom minus it (`FSUBR`) or the angle plus it.
                let orbit_scale: f64 = e.mem.f64(ORBIT_SCALE);
                let delta_operand = x87_m32(delta.to_bits());
                let speed_a = setting(e, ORBIT_ZOOM_SPEED);
                let value = e.mem.u32(ORBIT_ZOOM);
                let step = x87_mul(
                    x87_mul(x87_load32(speed_a.to_bits()), orbit_scale),
                    delta_operand,
                );
                e.mem
                    .set_u32(ORBIT_ZOOM, x87_store32(x87_sub(x87_m32(value), step)));
                let speed_b = setting(e, ORBIT_TURN_SPEED);
                let angle = e.mem.u32(ORBIT_ANGLE);
                let step = x87_mul(
                    x87_mul(x87_load32(speed_b.to_bits()), orbit_scale),
                    delta_operand,
                );
                let angle = f32::from_bits(x87_store32(x87_add(step, x87_m32(angle))));
                e.mem.set_f32(ORBIT_ANGLE, angle);
                let wave = e.call(0x004e_44b0, &args![angle]).f64();
                let amplitude = setting(e, ORBIT_AMPLITUDE);
                let heading = x87_mul(x87_mul(x87_load32(amplitude.to_bits()), wave), orbit_scale);
                e.mem.set_u32(ORBIT_HEADING, x87_store32(heading));
                let angle: f32 = e.mem.f32(ORBIT_ANGLE);
                let two_pi: f64 = e.mem.f64(TWO_PI_DOUBLE);
                if angle as f64 > two_pi {
                    let wrapped = x87_sub(x87_load32(angle.to_bits()), two_pi);
                    e.mem.set_u32(ORBIT_ANGLE, x87_store32(wrapped));
                }
            }
        } else if e.mem.u8(VANITY_ON) == 0 {
            if moved_flag {
                e.mem.set_f32(IDLE_TIME, 0.0f32);
            } else {
                let idle: f32 = e.mem.f32(IDLE_TIME);
                e.mem.set_f32(IDLE_TIME, idle + delta);
            }
            if e.mem.u8(AUTO_VANITY_DISABLED.wrapping_add(4)) == 0 {
                let limit = setting(e, AUTO_VANITY_DELAY);
                let idle: f32 = e.mem.f32(IDLE_TIME);
                if (limit as f64) < idle as f64
                    && !typed_call!(
                        FAMILY,
                        0x005a_03f0,
                        readers::controls_disabled(e, this, 0x10)
                    )
                {
                    let value: f32 = e.mem.f32(CAMERA_DISTANCE);
                    e.mem.set_f32(VANITY_START_DISTANCE, value);
                    e.mem.set_f32(ORBIT_ZOOM, 0.0f32);
                    if byte(e, this.wrapping_add(F_THIRD_PERSON)) {
                        let heading = e.call(0x0093_1d70, &args![this]).f32();
                        e.mem.set_f32(ORBIT_HEADING, heading);
                    } else {
                        e.mem.set_f32(ORBIT_HEADING, 0.0f32);
                    }
                    e.call(0x0095_0340, &args![this, 1u32]);
                    e.mem.set_u8(VANITY_ORBITING, 1);
                    e.mem.set_u8(VANITY_ON, 1);
                    e.call(0x0077_1700, &args![0x14u32]);
                    e.mem.set_u8(AUTO_VANITY_STARTED, 1);
                }
            }
        }
        e.call(0x0095_f6c0, &args![this, delta]);
        let marker = e.mem.u32(MARKER_OBJECT);
        if marker != 0 {
            let count = e.mem.u32(MARKER_FRAMES);
            e.mem.set_u32(MARKER_FRAMES, count.wrapping_add(1));
            if count < 0x14 {
                let mut at = read_floats(e, position_copy);
                let z: f64 = e.mem.f64(MARKER_OFFSET_Z);
                let xy: f64 = e.mem.f64(MARKER_OFFSET_XY);
                at[2] = narrow(at[2] as f64 + z);
                at[1] = narrow(at[1] as f64 + xy);
                at[0] = narrow(at[0] as f64 + xy);
                let marker_position = local(frame, -0x3b4);
                for (i, value) in (0u32..).zip(at.iter()) {
                    e.mem.set_f32(marker_position.wrapping_add(4 * i), *value);
                }
                e.call(0x0056_10f0, &args![marker, marker_position]);
                e.call(0x0056_15d0, &args![marker, ZERO_VECTOR]);
            }
        }
        if !e.vcall(this, 0x22c, &args![0u32]).bool() && !e.vcall(this, 0x2e8, &args![]).bool() {
            e.call(0x008c_3c40, &args![this, 0u32, 0u32]);
        }
        let value = x87_quiet(typed_call!(
            FAMILY,
            0x0094_42a0,
            player_steps::float_10c(e, animation_third_person)
        ));
        e.call(0x0089_50f0, &args![animation_first_person, value]);
        let value = e.call(0x0050_8070, &args![animation_third_person]).f32();
        e.call(0x004c_0c90, &args![animation_first_person, value]);
        // Seam (JohnnyGuitar's `HandlePreRenderEvent`, `WriteRelCall(0x943748, ..)` over the
        // dialogue test): no words, no answer read. Asked only while JG's events are in.
        if e.jg_events() {
            e.site(0x0094_3748, &[]);
        }
        if !(typed_call!(
            interface::FAMILY,
            0x0070_50d0,
            interface::interface_cpp::interface_in_dialog(e)
        ) != 0)
        {
            e.call(0x0095_de30, &args![this, delta]);
        }
        for _ in 0..2 {
            let toggled = !byte(e, this.wrapping_add(F_THIRD_PERSON));
            e.mem
                .set_u8(this.wrapping_add(F_THIRD_PERSON), u8::from(toggled));
            e.call(0x008d_3550, &args![this, delta]);
            let first_person = !byte(e, this.wrapping_add(F_THIRD_PERSON));
            let animation = typed_call!(
                FAMILY,
                0x0095_0a60,
                player_steps::animation(e, this, u8::from(first_person))
            );
            typed_call!(
                FAMILY,
                0x0088_85e0,
                player_steps::update_animation_movement(e, this, animation, delta)
            );
        }
        e.call(0x008b_a600, &args![this]);
        if e.mem.u8(VATS_ENDED_FLAG) == 0 {
            e.call(0x0094_ae40, &args![this, 0u32, 0u32]);
        }
        let parent = e.mem.u32(this.wrapping_add(0x40));
        e.call(0x0054_a070, &args![parent, this, 1u32, 0u32]);
        let node = e.vcall(this, 0x1d0, &args![]).u32();
        let tes_object = typed_call!(
            multibound::FAMILY,
            0x0045_0b80,
            multibound::getters::shadow_scene_node(e, 0)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x00b5_d9f0,
            cell_refs::lighting::update_object_lighting(e, tes_object, node, 1)
        );
        let process = process_of(e, this);
        let tracked = e.vcall(process, 0x6b8, &args![]).u32();
        if tracked != 0 {
            let process = process_of(e, this);
            let tracked = e.vcall(process, 0x6b8, &args![]).u32();
            e.call(0x009b_b080, &args![tracked, delta, this]);
        }
        if e.vcall(this, 0x22c, &args![0u32]).bool() {
            let record_is_end = e.mem.u32(VATS_OBJECT.wrapping_add(0x8)) == 4 && {
                let record = e.call(0x009c_71c0, &args![VATS_OBJECT]).u32();
                record != 0 && {
                    let record = e.call(0x009c_71c0, &args![VATS_OBJECT]).u32();
                    e.mem.u32(record) == 0x0f
                }
            };
            if !record_is_end {
                e.call(0x009c_a1f0, &args![VATS_OBJECT]);
            }
        }
        // Seam (JIP MiniMap's `UpdateCellsSeenBitsHook`, written over this call at 0x9438F6 by
        // `InitMiniMap`): no words; an answer means JIP's own update ran in place of the game's.
        // Asked only while JIP is installed.
        let jip_seen_bits = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            && e.site(0x0094_38f6, &[]).is_some();
        if !jip_seen_bits {
            e.call(0x0055_5c20, &args![]);
        }
        // ---- 009438fb: tracked cell, level up, combat updates ----
        let tracked_cell = e.mem.u32(TRACKED_CELL);
        if tracked_cell == 0 || tracked_cell != e.mem.u32(this.wrapping_add(0x40)) {
            let cell = e.mem.u32(this.wrapping_add(0x40));
            e.mem.set_u32(TRACKED_CELL, cell);
            let manager = e.mem.u32(CELL_TRACKER);
            if e.call(0x0044_7950, &args![manager, cell]).bool() {
                let tes = e.mem.u32(TES_SINGLETON);
                e.call(0x0045_81e0, &args![tes, CELL_CHANGE_STRING]);
                let cell = e.mem.u32(TRACKED_CELL);
                let manager = e.mem.u32(CELL_TRACKER);
                e.call(0x0044_6b50, &args![manager, cell]);
                let io = e.mem.u32(IO_MANAGER);
                e.call(0x00c3_dfa0, &args![io, 0u32]);
            }
        }
        let status_slot = local(frame, -0x2c8);
        e.mem.set_u8(status_slot, 0);
        update_levelup(e, this, status_slot);
        let reputation = e.mem.u32(this.wrapping_add(F_REPUTATION_UPDATE));
        if reputation != 0
            && !e.call(0x0095_3c50, &args![this, status_slot]).bool()
            && e.mem.u32(VATS_OBJECT.wrapping_add(8)) == 0
            && !(typed_call!(
                interface::FAMILY,
                0x0070_50d0,
                interface::interface_cpp::interface_in_dialog(e)
            ) != 0)
            && !e.call(0x004a_4040, &args![]).bool()
        {
            let reputation = e.mem.u32(this.wrapping_add(F_REPUTATION_UPDATE));
            e.call(0x0061_55f0, &args![reputation]);
            e.mem.set_u32(this.wrapping_add(F_REPUTATION_UPDATE), 0);
        }
        if e.mem.u32(this.wrapping_add(F_PROCESS)) != 0 {
            let process = process_of(e, this);
            e.vcall(process, 0x104, &args![]);
        }
        typed_call!(
            FAMILY,
            0x0094_44d0,
            player_steps::update_player_combat(e, this, delta)
        );
        let player = e.mem.u32(PLAYER_SINGLETON);
        if e.call(0x0089_4900, &args![player]).bool() {
            let factor: f32 = e.mem.f32(FACE_EXPRESSION);
            if (factor as f64) < one {
                e.mem.set_f32(FACE_EXPRESSION, 1.0f32);
                let face = e.call(0x008a_dcb0, &args![this]).u32();
                if face != 0 {
                    e.vcall(face, 0x114, &args![0x0eu32, 1.0f32]);
                }
            }
        } else {
            let factor: f32 = e.mem.f32(FACE_EXPRESSION);
            if factor as f64 > zero {
                e.mem.set_f32(FACE_EXPRESSION, 0.0f32);
                let face = e.call(0x008a_dcb0, &args![this]).u32();
                if face != 0 {
                    let relax: f32 = e.mem.f32(FACE_RELAX);
                    e.vcall(face, 0xb4, &args![relax, 1u32, 0u32, 0u32, 0u32, 0u32]);
                }
            }
        }
        if looked_flag {
            let combat_limit = setting(e, COMBAT_YIELD_WINDOW);
            let combat_timer = e.mem.f32(this.wrapping_add(F_COMBAT_TIMER));
            let yield_timer = e.mem.f32(this.wrapping_add(F_YIELD_TIMER));
            if combat_limit as f64 > combat_timer as f64
                && yield_timer as f64 <= zero
                && e.call(0x0096_7da0, &args![this]).u32() != 0
            {
                let interval = setting(e, YIELD_INTERVAL);
                e.mem.set_f32(this.wrapping_add(F_YIELD_TIMER), interval);
            }
        }
        let yield_timer = e.mem.f32(this.wrapping_add(F_YIELD_TIMER));
        if yield_timer as f64 > zero {
            let reduced = yield_timer - delta;
            e.mem.set_f32(this.wrapping_add(F_YIELD_TIMER), reduced);
            let floor = typed_call!(
                draw_f::FAMILY,
                0x0040_4010,
                draw_f::helpers::float_max(e, reduced, 0.0f32)
            );
            e.mem.set_f32(this.wrapping_add(F_YIELD_TIMER), floor);
        }
        let process = process_of(e, this);
        let target = e.vcall(process, 0x148, &args![]).u32();
        if target != 0 {
            let process = process_of(e, this);
            let target = e.vcall(process, 0x148, &args![]).u32();
            let target_state = e.mem.u32(target.wrapping_add(0x8)); // -0x3c0
            let process = process_of(e, this);
            let weapon = e.vcall(process, 0x148, &args![]).u32();
            let flag = e.call(0x004b_da70, &args![weapon, 6u32]).u8();
            let rate = e.call(0x0070_9430, &args![target_state, flag as u32]).f64();
            if rate > zero {
                let regen = e.call(0x0094_4300, &args![this]).f64();
                let elapsed = x87_load32(e.mem.u32(GAME_TIMER.wrapping_add(0xc)));
                e.call(0x0094_42e0, &args![this, narrow(regen - elapsed)]);
                let process = process_of(e, this);
                let list = e.vcall(process, 0x14c, &args![]).u32();
                if list != 0 {
                    let regen = e.call(0x0094_4300, &args![this]).f64();
                    if regen <= zero {
                        let process = process_of(e, this);
                        let weapon = e.vcall(process, 0x148, &args![]).u32();
                        let flag = e.call(0x004b_da70, &args![weapon, 6u32]).u8();
                        let rate = e.call(0x0070_9430, &args![target_state, flag as u32]).f32();
                        e.call(0x0094_42e0, &args![this, rate]);
                        let process = process_of(e, this);
                        let list = e.vcall(process, 0x14c, &args![]).u32();
                        let count = e.mem.u32(list.wrapping_add(0x4)) as i32;
                        let process = process_of(e, this);
                        let weapon = e.vcall(process, 0x148, &args![]).u32();
                        let flag = e.call(0x004b_da70, &args![weapon, 2u32]).u8();
                        let limit = e.call(0x004f_e160, &args![target_state, flag as u32]).i32();
                        if count < limit {
                            let next = count + 1;
                            let process = process_of(e, this);
                            let list = e.vcall(process, 0x14c, &args![]).u32();
                            e.call(0x006e_cd40, &args![list, next]);
                        }
                    }
                } else {
                    let regen = e.call(0x0094_4300, &args![this]).f64();
                    if regen <= zero {
                        add_regenerated_round(e, weapon_form);
                    }
                }
            }
        }
        if typed_call!(FAMILY, 0x0049_38e0, readers::is_moving(e, this)) {
            let cell = e.mem.u32(this.wrapping_add(0x40));
            if cell != 0 {
                let mut list = cell.wrapping_add(0xac);
                let now = typed_call!(FAMILY, 0x0045_7fe0, readers::ticks(e));
                if e.mem.u32(ALERT_SOUND_TIME) < now {
                    while list != 0 {
                        // The exe reads the node's reference afresh for the test and for each use
                        // below; another thread can change the cell's list in between (the fast
                        // flight's stop: the test saw a reference, the next read gave 0). One read
                        // per node, used throughout, gives the same walk without that window.
                        let item = list;
                        let reference = e.mem.u32(item);
                        if reference == 0 {
                            break;
                        }
                        if u32::from(e.mem.u8(reference.wrapping_add(4))) == 0x3a {
                            let form = e.mem.u32(reference.wrapping_add(0x20));
                            let cast = e
                                .call(
                                    0x00ec_43fb,
                                    &args![form, 0u32, 0x0118_3108u32, 0x0118_6568u32, 0u32],
                                )
                                .u32();
                            if cast != 0
                                && e.mem.i8(cast.wrapping_add(0x50)) != -1
                                && e.vcall(reference, 0x1d0, &args![]).u32() != 0
                            {
                                let node = e.vcall(reference, 0x1d0, &args![]).u32();
                                let radius = e.call(0x0087_ce50, &args![node]).f32();
                                let radius_squared = radius * radius;
                                let own = e.vcall(this, 0x1f4, &args![]).u32();
                                let other = e.vcall(reference, 0x1f4, &args![]).u32();
                                let offset = local(frame, -0x40c);
                                let difference = typed_call!(
                                    pathing::FAMILY,
                                    0x0043_9ef0,
                                    pathing::point::subtract(
                                        e,
                                        Ptr::new(other),
                                        Ptr::new(offset),
                                        Ptr::new(own)
                                    )
                                )
                                .addr();
                                let distance = f64::from(typed_call!(
                                    pathing::FAMILY,
                                    0x004a_7290,
                                    pathing::point::length_squared(e, Ptr::new(difference))
                                ));
                                if distance < radius_squared as f64 {
                                    let kind = e.mem.i8(cast.wrapping_add(0x50)) as i32;
                                    let sound_form = e.call(0x005e_2a70, &args![kind]).u32();
                                    if sound_form != 0 {
                                        e.with_stack(12, |e, found| {
                                            let id = e.mem.u32(sound_form.wrapping_add(0xc));
                                            let audio = e.mem.u32(AUDIO);
                                            let result = e
                                                .call(
                                                    0x00ad_73b0,
                                                    &args![audio, found, id, 0x101u32],
                                                )
                                                .u32();
                                            e.call(SOUND_HANDLE_PLAY, &args![result, 0u32]);
                                            e.call(SOUND_HANDLE_DESTRUCT, &args![found]);
                                        });
                                        let now =
                                            typed_call!(FAMILY, 0x0045_7fe0, readers::ticks(e));
                                        let wait =
                                            e.call(0x0094_4460, &args![0x5dcu32, 0x7d0u32]).u32();
                                        e.mem.set_u32(ALERT_SOUND_TIME, now.wrapping_add(wait));
                                    }
                                }
                            }
                        }
                        list = e.mem.u32(list.wrapping_add(0x4));
                    }
                }
            }
        }
        typed_call!(FAMILY, 0x0096_4260, aim::update_auto_aim_actor(e, this));
        update_player_beam(e, this, weapon_form, main_state);
        let last_hello = e.mem.f32(this.wrapping_add(F_LAST_HELLO));
        if last_hello as f64 > zero {
            let now = typed_call!(FAMILY, 0x0045_7fe0, readers::ticks(e));
            // `FILD` the ticks, `FSUB` the float, kept as a double; `FLD` the setting, `FMUL` the
            // double 1000: each rounded at the thread's precision before the compare.
            let elapsed = x87_sub(f64::from(now), x87_m32(last_hello.to_bits()));
            let limit = setting(e, HELLO_INTERVAL);
            let scale: f64 = e.mem.f64(HELLO_SCALE);
            if x87_mul(x87_load32(limit.to_bits()), scale) < elapsed {
                let reset: f32 = e.mem.f32(TIMER_RESET);
                e.mem.set_f32(this.wrapping_add(F_LAST_HELLO), reset);
            }
        }
    }
    // Every exit of the function (the early ones have already done the same) ends
    // the sound handle and the scope guard.
    e.call(SOUND_HANDLE_DESTRUCT, &args![handle]);
    e.call(0x0040_4ee0, &args![guard]);
}
