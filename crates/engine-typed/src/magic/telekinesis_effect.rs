//! `TelekinesisEffect` (the Xbox PDB unit `telekinesiseffect`, translated in
//! `telekinesiseffect.rs`): the constructor, destructors, `Copy`, `CopyData`, `Start`, the
//! spring's creation, `Update`, `Finish`, the save size, save, load and tk_finish-load, and the
//! small getters.
//!
//! **Native.** The `ValueModifierEffect` base's methods and the spring pointer's helpers are
//! calls by address (the constructor `0082ba60` is this family's); the leaf family's one-word
//! getters and point helpers are typed calls. The x87 steps are the engine's helpers.

use super::value_modifier_effect;
use super::FAMILY;
use engine_core::prelude::*;

/// `TelekinesisEffect` (Xbox PDB), 0x60 bytes: a `ValueModifierEffect` and the spring that
/// holds the grabbed reference. `spSpring` +0x4C, `fHoldDistance` +0x50, `fMoveVelocity` +0x54,
/// `pRef` +0x58, `bThrow` +0x5C, `bFirstUpdate` +0x5D.
const SPRING: u32 = 0x4c;
const HOLD_DISTANCE: u32 = 0x50;
const MOVE_VELOCITY: u32 = 0x54;
const REFERENCE: u32 = 0x58;
const THROW: u32 = 0x5c;
const FIRST_UPDATE: u32 = 0x5d;

/// `0082bbe0` (named `ValueModifierEffect::CopyData` in the engine map): the base body the
/// wrapper forwards to; thiscall, `this` plus one stack word (`RET 4`).
const VALUE_MODIFIER_COPY_DATA: u32 = 0x0082_bbe0;
/// `004ae750` (thiscall; a folded body): an object of the effect, or null.
const CHARACTER_PROXY: u32 = 0x004a_e750;
/// `009611e0` (thiscall): the word at +0x18.
const OBJECT_WORD_18: u32 = 0x0096_11e0;
/// `004b5a80` (cdecl, one word).
const OBJECT_REFERENCE: u32 = 0x004b_5a80;
/// The player (`PlayerCharacter *`).
const PLAYER: u32 = 0x011d_ea3c;
/// The save/load singleton (pointer global).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// A global object whose controls `Update` reads (`011dea0c`), its `00877720` (thiscall, no
/// stack word) and the test `00a24660(control, word)` on what that returns.
const CONTROLS_GLOBAL: u32 = 0x011d_ea0c;
const CONTROLS_OBJECT: u32 = 0x0087_7720;
const CONTROL_STATE: u32 = 0x00a2_4660;
/// `ValueModifierEffect`'s constructor (`0082ba60`), `Start` (`0082c000`), `Update`
/// (`0082c660`, seconds), `Finish` (`0082c810`), `GetSaveSize` (`00802d90`), `SaveGame`
/// (`00802db0`), `LoadGame` (`00802dd0`), `FinishInitLoadGame` (`0082cd10`) and its destructor
/// body (`0080d930`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
const VALUE_MODIFIER_EFFECT_UPDATE: u32 = 0x0082_c660;
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
const VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_2d90;
const VALUE_MODIFIER_EFFECT_SAVE_GAME: u32 = 0x0080_2db0;
const VALUE_MODIFIER_EFFECT_LOAD_GAME: u32 = 0x0080_2dd0;
const VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0082_cd10;
const VALUE_MODIFIER_EFFECT_DESTRUCT: u32 = 0x0080_d930;
/// `TelekinesisEffect`'s vtable (`0107c48c`).
const TELEKINESIS_EFFECT_VTABLE: u32 = 0x0107_c48c;
/// The spring pointer's constructor (`00633c90`, the pointer, `RET 4`), assignment
/// (`0066b0d0`, `RET 4`) and destructor (`0045cec0`).
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `operator new` (`00401000`) and free (`00401030`), cdecl.
const OPERATOR_NEW: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// `ActiveEffect`'s virtual slot +0x44 (`CopyData`, Xbox PDB order).
const SLOT_COPY_DATA: u32 = 0x44;
/// `ActiveEffect::Dispel` (engine map), thiscall (word), `RET 4`.
const ACTIVE_EFFECT_DISPEL: u32 = 0x0080_4210;
/// The effect's effect setting (`007df1d0`) and the setting's word `00407820`.
const EFFECT_SETTING: u32 = 0x007d_f1d0;
const SETTING_HIT_SHADER: u32 = 0x0040_7820;
/// `Interface::GetTelekinesisREFR` (engine map), no arguments.
const GET_TELEKINESIS_REFR: u32 = 0x0070_3390;
/// The process lists (`011e0e80`), `ProcessLists::AddTempEffect` (`00973fd0`, effect, `RET 4`)
/// and `ProcessLists::FinishMagicShaderHitEffect` (`00974a50`, reference, shader, `RET 8`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_LISTS_ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const PROCESS_LISTS_FINISH_SHADER_HIT_EFFECT: u32 = 0x0097_4a50;
/// The save/load singleton's byte at +0x80 (`008df040`), its numeric-id save (`00857a10`) and
/// load (`00857aa0`) (address, size), and its block write (`008579b0`) and read (`008579e0`),
/// thiscall, `RET 8`.
const SAVE_LOAD_BYTE_AT_80: u32 = 0x008d_f040;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
const SAVE_LOAD_WRITE: u32 = 0x0085_79b0;
const SAVE_LOAD_READ: u32 = 0x0085_79e0;
/// A form's id (`0084e3a0`, the word at +0xc) and the form with an id (`004839c0`, cdecl).
const LOOK_UP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (CRT), cdecl, and the type descriptors of `TESForm` and `TESObjectREFR`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// Setting addresses (`00403e20` gives the address of the value).
const SETTING_VALUE: u32 = 0x0040_3e20;
const THROW_IMPULSE_SETTING: u32 = 0x011d_17e8;
const MIN_VELOCITY_SETTING: u32 = 0x011d_1cf4;
const VELOCITY_RATE_SETTING: u32 = 0x011d_1a3c;
const MAX_VELOCITY_SETTING: u32 = 0x011d_1cac;
const MIN_HOLD_DISTANCE_SETTING: u32 = 0x011d_1d24;
const MAGNITUDE_REACH_SETTING: u32 = 0x011d_15e0;
const MAX_REACH_SETTING: u32 = 0x011d_18fc;
/// Constants: a `double` (`0101ffa0`), the `float`s at `01022958` (the hold distance when
/// `0047c850` is false) and `01012054`.
const VELOCITY_LIMIT_FACTOR: u32 = 0x0101_ffa0;
const DEFAULT_HOLD_DISTANCE: u32 = 0x0102_2958;
const HIT_EFFECT_SCALE: u32 = 0x0101_2054;

/// The address of a setting's value (`00403e20`).
fn setting_address(e: &mut Engine, setting: u32) -> u32 {
    e.call(SETTING_VALUE, &args![setting]).u32()
}

/// The `float` value of a setting, as `FLD float` loads it.
fn setting_value(e: &mut Engine, setting: u32) -> f64 {
    let value = setting_address(e, setting);
    x87_load32(e.mem.u32(value))
}

/// `ActiveEffect::Dispel(0)`.
fn dispel(e: &mut Engine, this: Ptr) {
    e.call(ACTIVE_EFFECT_DISPEL, &args![this, 0u32]);
}

/// A `TelekinesisEffect` member read as a `float` by `FLD float`.
fn load_field(e: &Engine, this: Ptr, field: u32) -> f64 {
    x87_load32(e.mem.u32(this.addr() + field))
}

/// A `TelekinesisEffect` member's word.
fn field(e: &Engine, this: Ptr, at: u32) -> u32 {
    e.mem.u32(this.addr() + at)
}

/// Stores a `TelekinesisEffect` member's word.
fn set_field(e: &mut Engine, this: Ptr, at: u32, value: u32) {
    e.mem.set_u32(this.addr() + at, value);
}

// Typed from 0082a650
/// `TelekinesisEffect::CopyData` (Xbox PDB): forwards `this` and the `ActiveEffect` pointer to
/// the base body `0082bbe0` (`ValueModifierEffect::CopyData`). Returns nothing.
pub fn tk_copy_data(e: &mut Engine, this: Ptr, target: Ptr) {
    e.call(VALUE_MODIFIER_COPY_DATA, &args![this, target]);
}

// Typed from 0082aee0
/// Unnamed in the engine map (thiscall, plain `RET`): the word at +0x18 (`009611e0`) of the
/// object `004ae750` returns for `this`, or null when there is none.
pub fn tk_object_word_18(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.call(CHARACTER_PROXY, &args![this]).u32();
    if object == 0 {
        return 0;
    }
    e.call(OBJECT_WORD_18, &args![object]).u32()
}

// Typed from 0082aeb0
/// Unnamed in the engine map (thiscall, plain `RET`): passes [`tk_object_word_18`]'s result to
/// `004b5a80` and returns what that returns.
pub fn tk_object_word_18_passed(e: &mut Engine, this: Ptr) -> u32 {
    let object = typed_call!(FAMILY, 0x0082_aee0, tk_object_word_18(e, this));
    e.call(OBJECT_REFERENCE, &args![object]).u32()
}

// Typed from 0082a460
/// The `TelekinesisEffect` constructor (unnamed in the engine map; `thiscall`, `RET 0xc`): the
/// `ValueModifierEffect` constructor with the caster, the spell and the effect item, the
/// class's vtable (`0107c48c`), the spring pointer (+0x4c) constructed and set to null, hold
/// distance and move velocity 0.0, no reference, `bThrow` and `bFirstUpdate` false. Returns
/// `this`.
pub fn tk_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0082_ba60,
        value_modifier_effect::value_modifier_effect_construct(e, this, caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), TELEKINESIS_EFFECT_VTABLE);
    e.call(POINTER_CONSTRUCT, &args![this.addr() + SPRING, 0u32]);
    e.call(POINTER_ASSIGN, &args![this.addr() + SPRING, 0u32]);
    set_field(e, this, HOLD_DISTANCE, 0.0f32.to_bits());
    set_field(e, this, MOVE_VELOCITY, 0.0f32.to_bits());
    set_field(e, this, REFERENCE, 0);
    e.mem.set_u8(this.addr() + THROW, 0);
    e.mem.set_u8(this.addr() + FIRST_UPDATE, 0);
    this
}

// Typed from 0082a540
/// The `TelekinesisEffect` destructor body (unnamed in the engine map): the spring pointer
/// (+0x4c, `0045cec0`), then the `ValueModifierEffect` destructor body (`0080d930`).
pub fn tk_destroy(e: &mut Engine, this: Ptr) {
    e.call(POINTER_DESTRUCT, &args![this.addr() + SPRING]);
    e.call(VALUE_MODIFIER_EFFECT_DESTRUCT, &args![this]);
}

// Typed from 0082a510
/// `TelekinesisEffect`'s scalar deleting destructor (engine map; `thiscall`, `RET 4`): the
/// destructor body (`0082a540`), then frees `this` (`00401030`) when bit 0 of `flags` is set.
/// Returns `this`.
pub fn tk_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_a540, tk_destroy(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0082a5a0
/// `TelekinesisEffect::Copy` (engine map; thiscall, plain `RET`): a new effect (0x60 bytes,
/// `0082a460` with this effect's caster (+0x28), spell (+8) and effect item (+0xc); 0 when the
/// allocation failed) that this effect's `CopyData` (virtual slot +0x44) fills. Returns it.
pub fn tk_copy(e: &mut Engine, this: Ptr) -> u32 {
    let memory = e.call(OPERATOR_NEW, &args![0x60u32]).u32();
    let tk_copy = if memory == 0 {
        0
    } else {
        let caster = e.mem.u32(this.addr() + 0x28);
        let spell = e.mem.u32(this.addr() + 8);
        let effect = e.mem.u32(this.addr() + 0xc);
        typed_call!(
            FAMILY,
            0x0082_a460,
            tk_construct(e, Ptr::new(memory), caster, spell, effect)
        )
        .addr()
    };
    e.vcall(this.addr(), SLOT_COPY_DATA, &args![tk_copy]);
    tk_copy
}

// Typed from 0082a670
/// `TelekinesisEffect::Start` (engine map; thiscall, plain `RET`): `ValueModifierEffect::Start`,
/// the reference from `Interface::GetTelekinesisREFR`, the spring (`CreateSpring`), then
/// `bFirstUpdate` cleared.
pub fn tk_start(e: &mut Engine, this: Ptr) {
    e.call(VALUE_MODIFIER_EFFECT_START, &args![this]);
    let reference = e.call(GET_TELEKINESIS_REFR, &args![]).u32();
    set_field(e, this, REFERENCE, reference);
    typed_call!(FAMILY, 0x0082_a6a0, tk_create_spring(e, this));
    e.mem.set_u8(this.addr() + FIRST_UPDATE, 0);
}

/// `CreateSpring`'s check of the reference's object: its model's `0043b4d0` (through
/// `0043b4f0` with a stack word) is 4 or else 5.
fn spring_object_kind_ok(e: &mut Engine, object: u32, frame: u32) -> bool {
    let first = e
        .call(0x0043_b4f0, &args![object, frame + 0x80 - 0x58])
        .u32();
    if e.call(0x0043_b4d0, &args![first]).u32() == 4 {
        return true;
    }
    let second = e
        .call(0x0043_b4f0, &args![object, frame + 0x80 - 0x5c])
        .u32();
    e.call(0x0043_b4d0, &args![second]).u32() == 5
}

// Typed from 0082a6a0
/// `TelekinesisEffect::CreateSpring` (engine map; thiscall, plain `RET`): dispels the effect
/// (`Dispel(0)`) without a reference or a caster, when the reference's form (`007af430`) is of
/// type 0x1b, or when the reference's node (virtual slot +0x1d0) has no collision object whose
/// kind (`0043b4f0`/`0043b4d0`) is 4 or 5. Otherwise: the telekinesis listeners are removed
/// from the object (`00807ac0`), a 0x1c-byte spring action is made (`00807790`), the node's
/// fade-node LOD type is set to 6 (`00653270`, `00b4dec0`), the player's grab is ended
/// (`00961280`), the hold distance becomes the float at `01022958` unless `0047c850` is true,
/// and the player makes the mouse spring (`0095f930` with the reference, 3 and the distance).
/// The eye vector is taken; unless `0047c850` says so, the hold distance becomes the dot
/// product of the eye direction and the offset from the eye to the grabbed object's position,
/// stored into the player (`0082aab0`) and the direction (`00439180`). Last, when the effect
/// setting has a hit shader (`00407820`), a 0x6c-byte hit effect is made (`0081f580`), added to
/// the process lists when its virtual slot +0xc4 answers true, deleted otherwise.
pub fn tk_create_spring(e: &mut Engine, this: Ptr) {
    if field(e, this, REFERENCE) == 0
        || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0
    {
        dispel(e, this);
        return;
    }
    let reference = field(e, this, REFERENCE);
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if e.call(0x0040_1170, &args![form]).u32() == 0x1b {
        dispel(e, this);
        return;
    }
    let reference = field(e, this, REFERENCE);
    let node = e.vcall(reference, 0x1d0, &args![]).u32();
    let collision = if node != 0 {
        e.call(0x004b_5260, &args![node]).u32()
    } else {
        0
    };
    let object = if collision != 0 {
        e.call(0x006f_a820, &args![collision]).u32()
    } else {
        0
    };
    if object != 0 {
        e.call(0x0080_7ac0, &args![object]);
    }
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let local = |offset: u32| frame + 0x80 - offset;
        if object == 0 || !spring_object_kind_ok(e, object, frame) {
            dispel(e, this);
            return;
        }
        e.call(CHARACTER_PROXY, &args![object]);
        let memory = e.call(OPERATOR_NEW, &args![0x1cu32]).u32();
        if memory != 0 {
            let kind = e.call(0x0043_b4f0, &args![object, local(0x68)]).u32();
            let kind = e.mem.u32(kind);
            let reference = field(e, this, REFERENCE);
            e.call(0x0080_7790, &args![memory, reference, object, kind]);
        }
        let fade = e.call(0x0065_3270, &args![0x011f_9140u32, node]).u32();
        if fade != 0 {
            e.call(0x00b4_dec0, &args![fade, 6u32]);
        }
        let player = e.global::<u32>(PLAYER);
        if typed_call!(FAMILY, 0x0082_aa90, tk_player_slot_634(e, Ptr::new(player))) != 0 {
            let player = e.global::<u32>(PLAYER);
            e.call(0x0096_1280, &args![player]);
        }
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        if !e.call(0x0047_c850, &args![game]).bool() {
            let distance = x87_quiet_bits(e.mem.u32(DEFAULT_HOLD_DISTANCE));
            set_field(e, this, HOLD_DISTANCE, distance);
        }
        let distance = x87_quiet_bits(field(e, this, HOLD_DISTANCE));
        let reference = field(e, this, REFERENCE);
        let player = e.global::<u32>(PLAYER);
        e.call(0x0095_f930, &args![player, reference, 3u32, distance]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x28)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x34)));
        let player = e.global::<u32>(PLAYER);
        e.call(0x008a_ff80, &args![player, local(0x28), local(0x34), 1u32]);
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        if !e.call(0x0047_c850, &args![game]).bool() {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x50)));
            let player = e.global::<u32>(PLAYER);
            let grab = typed_call!(FAMILY, 0x0082_aa90, tk_player_slot_634(e, Ptr::new(player)));
            typed_call!(
                FAMILY,
                0x0082_aa50,
                tk_offset_to_object(e, Ptr::new(grab), local(0x50))
            );
            e.call(0x0043_9ef0, &args![local(0x50), local(0x44), local(0x28)]);
            let dot = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, local(0x34), local(0x44))
            )
            .into_ret()
            .f64();
            set_field(e, this, HOLD_DISTANCE, x87_store32(dot));
            let distance = x87_quiet_bits(field(e, this, HOLD_DISTANCE));
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                FAMILY,
                0x0082_aab0,
                tk_store_player_float(e, Ptr::new(player), f32::from_bits(distance))
            );
            let distance = x87_quiet_bits(field(e, this, HOLD_DISTANCE));
            e.call(0x0043_9180, &args![local(0x34), distance]);
        }
        let setting = e.call(EFFECT_SETTING, &args![this]).u32();
        if e.call(SETTING_HIT_SHADER, &args![setting]).u32() == 0 {
            return;
        }
        let memory = e.call(0x00aa_13e0, &args![0x6cu32]).u32();
        let hit_effect = if memory != 0 {
            let scale = x87_quiet_bits(e.mem.u32(HIT_EFFECT_SCALE));
            let setting = e.call(EFFECT_SETTING, &args![this]).u32();
            let shader = e.call(SETTING_HIT_SHADER, &args![setting]).u32();
            let reference = field(e, this, REFERENCE);
            e.call(0x0081_f580, &args![memory, reference, shader, scale])
                .u32()
        } else {
            0
        };
        if e.vcall(hit_effect, 0xc4, &args![]).bool() {
            e.call(
                PROCESS_LISTS_ADD_TEMP_EFFECT,
                &args![PROCESS_LISTS, hit_effect],
            );
        } else if hit_effect != 0 {
            e.vcall(hit_effect, 0x0, &args![1u32]);
        }
    });
}

// Typed from 0082aa50
/// Unnamed in the engine map (thiscall, `RET 4`): when `004ae750` gives an object for `this`,
/// `00458620(position, object + 0x30)` (cdecl).
pub fn tk_offset_to_object(e: &mut Engine, this: Ptr, position: u32) {
    let object = e.call(CHARACTER_PROXY, &args![this]).u32();
    if object != 0 {
        e.call(0x0045_8620, &args![position, object + 0x30]);
    }
}

// Typed from 0082aa90
/// Unnamed in the engine map (thiscall, folded code): the word at +0x634 (`00559450` on
/// `this + 0x634`; on the player, what `Update` grabs).
pub fn tk_player_slot_634(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x634)
    )
}

// Typed from 0082aab0
/// Unnamed in the engine map (thiscall, `RET 4`): stores the float at +0x644 (`FLD`/`FSTP`).
pub fn tk_store_player_float(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x644, x87_quiet_bits(value.to_bits()));
}

// Typed from 0082af20
/// Unnamed in the engine map (thiscall, folded code): the word at +0x63c.
pub fn tk_word_63c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x63c)
}

// Typed from 0082af40
/// Unnamed in the engine map (thiscall, a float in `ST0`): the float at +0x644 (`FLD`).
pub fn tk_float_644(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr() + 0x644)))
}

/// `0089f4e0` on the player.
fn player_held_word(e: &mut Engine) -> u32 {
    let player = e.global::<u32>(PLAYER);
    e.call(0x0089_f4e0, &args![player]).u32()
}

/// `008d6f30` on the player's `0089f4e0` word.
fn player_process(e: &mut Engine) -> u32 {
    let word = player_held_word(e);
    e.call(0x008d_6f30, &args![word]).u32()
}

/// Whether control `control` is down (`00877720` on the object at `011dea0c`, then
/// `00a24660(control, 0)` on what it returns).
fn control_down(e: &mut Engine, control: u32) -> bool {
    let controls = e.global::<u32>(CONTROLS_GLOBAL);
    let state = e.call(CONTROLS_OBJECT, &args![controls]).u32();
    e.call(CONTROL_STATE, &args![state, control, 0u32]).u32() != 0
}

// Typed from 0082aad0
/// `TelekinesisEffect::Update` (engine map; thiscall, `RET 4`): `ValueModifierEffect::Update
/// (seconds)`; dispels the effect when the player's grab has nothing to hold, or unless the
/// player's `0089f4e0` word is the effect's reference, the player's `0082af20` is 3 and the
/// caster's and the player's `004543c0` words agree. Then the move velocity follows the
/// controls: with 6 and 4 both down it throws when above `setting 011d1a3c * 0.1 + setting
/// 011d1cf4` and is dispelled; with 4 it grows and is clamped; with 6 it shrinks between the
/// negated settings; with neither it is 0. The hold distance becomes the player's plus velocity
/// times seconds, clamped to `setting 011d1d24` and `setting 011d18fc * (magnitude * setting
/// 011d15e0)`, and is stored into the player; unless this is the first tk_update,
/// `00960520(seconds)` runs. `bFirstUpdate` is then cleared.
pub fn tk_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let seconds_bits = x87_quiet_bits(seconds.to_bits());
    e.call(VALUE_MODIFIER_EFFECT_UPDATE, &args![this, seconds_bits]);
    let player = e.global::<u32>(PLAYER);
    let grab = typed_call!(FAMILY, 0x0082_aa90, tk_player_slot_634(e, Ptr::new(player)));
    if typed_call!(
        FAMILY,
        0x0082_aeb0,
        tk_object_word_18_passed(e, Ptr::new(grab))
    ) == 0
    {
        dispel(e, this);
        return;
    }
    let caster_word = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) != 0
        && player_process(e) != 0
    {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        let actor = e.vcall(caster, 0x2c, &args![]).u32();
        let process = e.call(0x008d_6f30, &args![actor]).u32();
        e.call(0x0045_43c0, &args![process]).u32()
    } else {
        0
    };
    let player_word = if player_held_word(e) != 0 && player_process(e) != 0 {
        let process = player_process(e);
        e.call(0x0045_43c0, &args![process]).u32()
    } else {
        0
    };
    let player = e.global::<u32>(PLAYER);
    if grab == 0
        || field(e, this, REFERENCE) != player_held_word(e)
        || typed_call!(FAMILY, 0x0082_af20, tk_word_63c(e, Ptr::new(player))) != 3
        || caster_word != player_word
    {
        dispel(e, this);
        return;
    }
    let seconds_m = x87_m32(seconds.to_bits());
    if control_down(e, 6) && control_down(e, 4) {
        let base = setting_address(e, MIN_VELOCITY_SETTING);
        let rate = setting_value(e, VELOCITY_RATE_SETTING);
        let tenth: f64 = e.global(VELOCITY_LIMIT_FACTOR);
        let limit = x87_add(x87_mul(rate, tenth), x87_m32(e.mem.u32(base)));
        // `FCOMPP; TEST AH,0x41; JNZ`: throw when the velocity is above.
        if load_field(e, this, MOVE_VELOCITY) > limit {
            e.mem.set_u8(this.addr() + THROW, 1);
        }
        dispel(e, this);
    } else if control_down(e, 4) {
        if setting_value(e, MIN_VELOCITY_SETTING) > load_field(e, this, MOVE_VELOCITY) {
            let minimum = setting_address(e, MIN_VELOCITY_SETTING);
            let minimum = x87_quiet_bits(e.mem.u32(minimum));
            set_field(e, this, MOVE_VELOCITY, minimum);
        }
        let rate = setting_value(e, VELOCITY_RATE_SETTING);
        let velocity = x87_add(
            x87_mul(rate, seconds_m),
            x87_m32(field(e, this, MOVE_VELOCITY)),
        );
        set_field(e, this, MOVE_VELOCITY, x87_store32(velocity));
        // `TEST AH,5; JP`: clamped when the maximum is below.
        if setting_value(e, MAX_VELOCITY_SETTING) < load_field(e, this, MOVE_VELOCITY) {
            let maximum = setting_address(e, MAX_VELOCITY_SETTING);
            let maximum = x87_quiet_bits(e.mem.u32(maximum));
            set_field(e, this, MOVE_VELOCITY, maximum);
        }
    } else if control_down(e, 6) {
        let minimum = -setting_value(e, MIN_VELOCITY_SETTING);
        if load_field(e, this, MOVE_VELOCITY) > minimum {
            let value = -setting_value(e, MIN_VELOCITY_SETTING);
            set_field(e, this, MOVE_VELOCITY, x87_store32(value));
        }
        let rate = setting_value(e, VELOCITY_RATE_SETTING);
        let step = x87_mul(rate, seconds_m);
        let velocity = x87_sub(x87_m32(field(e, this, MOVE_VELOCITY)), step);
        set_field(e, this, MOVE_VELOCITY, x87_store32(velocity));
        let maximum = -setting_value(e, MAX_VELOCITY_SETTING);
        if load_field(e, this, MOVE_VELOCITY) < maximum {
            let value = -setting_value(e, MAX_VELOCITY_SETTING);
            set_field(e, this, MOVE_VELOCITY, x87_store32(value));
        }
    } else {
        set_field(e, this, MOVE_VELOCITY, 0.0f32.to_bits());
    }
    let player = e.global::<u32>(PLAYER);
    let held = typed_call!(FAMILY, 0x0082_af40, tk_float_644(e, Ptr::new(player)));
    set_field(e, this, HOLD_DISTANCE, x87_store32(f64::from(held)));
    let distance = x87_add(
        x87_mul(load_field(e, this, MOVE_VELOCITY), seconds_m),
        x87_m32(field(e, this, HOLD_DISTANCE)),
    );
    set_field(e, this, HOLD_DISTANCE, x87_store32(distance));
    if setting_value(e, MIN_HOLD_DISTANCE_SETTING) > load_field(e, this, HOLD_DISTANCE) {
        let minimum = setting_address(e, MIN_HOLD_DISTANCE_SETTING);
        let minimum = x87_quiet_bits(e.mem.u32(minimum));
        set_field(e, this, HOLD_DISTANCE, minimum);
    }
    let reach = |e: &mut Engine| {
        let mult = setting_address(e, MAGNITUDE_REACH_SETTING);
        let magnitude = e.call(0x0049_5460, &args![this]).f64();
        let scaled = x87_mul(magnitude, x87_m32(e.mem.u32(mult)));
        let range = setting_value(e, MAX_REACH_SETTING);
        x87_mul(range, scaled)
    };
    let maximum = reach(e);
    if load_field(e, this, HOLD_DISTANCE) > maximum {
        let maximum = reach(e);
        set_field(e, this, HOLD_DISTANCE, x87_store32(maximum));
    }
    let distance = x87_quiet_bits(field(e, this, HOLD_DISTANCE));
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        FAMILY,
        0x0082_aab0,
        tk_store_player_float(e, Ptr::new(player), f32::from_bits(distance))
    );
    if e.mem.u8(this.addr() + FIRST_UPDATE) == 0 {
        let player = e.global::<u32>(PLAYER);
        e.call(0x0096_0520, &args![player, seconds_bits]);
    }
    e.mem.set_u8(this.addr() + FIRST_UPDATE, 0);
}

// Typed from 0082af60
/// `TelekinesisEffect::Finish` (engine map; thiscall, plain `RET`): lets go of the reference
/// (`0082afa0`), ends the hit shader on it (`ProcessLists::FinishMagicShaderHitEffect` with the
/// reference and the effect setting's shader, `00407820`), then `ValueModifierEffect::Finish`.
pub fn tk_finish(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0082_afa0, tk_let_go(e, this));
    let setting = e.call(EFFECT_SETTING, &args![this]).u32();
    let shader = e.call(SETTING_HIT_SHADER, &args![setting]).u32();
    let reference = field(e, this, REFERENCE);
    e.call(
        PROCESS_LISTS_FINISH_SHADER_HIT_EFFECT,
        &args![PROCESS_LISTS, reference, shader],
    );
    e.call(VALUE_MODIFIER_EFFECT_FINISH, &args![this]);
}

// Typed from 0082afa0
/// Unnamed in the engine map (thiscall, plain `RET`): when the player holds something
/// (`0082aa90`), the held object (`0082aee0`) is let go: the player's `00961280` runs, then,
/// with an object and its reference (`004b5a80`): when throwing (`bThrow`), the impulse is the
/// player's rotation (`00430830`, a matrix from its three angles through `00a59660`, column 1
/// taken by `00439f50`) scaled (`0045bb20`) by `setting 011d17e8 + fMoveVelocity`, converted
/// (`004a3e00`), multiplied (`00627920`) by a vector made (`005dbf20`) from the reference's
/// `004b5400`, and applied to the reference's body (`hkpRigidBody::applyLinearImpulse`);
/// otherwise `005615d0(011f426c)` runs on the reference. The vectors and the matrix are on the
/// game's stack.
pub fn tk_let_go(e: &mut Engine, this: Ptr) {
    let player = e.global::<u32>(PLAYER);
    if typed_call!(FAMILY, 0x0082_aa90, tk_player_slot_634(e, Ptr::new(player))) == 0 {
        return;
    }
    let player = e.global::<u32>(PLAYER);
    let grab = typed_call!(FAMILY, 0x0082_aa90, tk_player_slot_634(e, Ptr::new(player)));
    let object = typed_call!(FAMILY, 0x0082_aee0, tk_object_word_18(e, Ptr::new(grab)));
    let player = e.global::<u32>(PLAYER);
    e.call(0x0096_1280, &args![player]);
    if object == 0 {
        return;
    }
    let reference = e.call(OBJECT_REFERENCE, &args![object]).u32();
    if e.mem.u8(this.addr() + THROW) == 0 {
        e.call(0x0056_15d0, &args![reference, 0x011f_426cu32]);
        return;
    }
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let local = |offset: u32| frame + 0x80 - offset;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x1c)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x40)));
        let player = e.global::<u32>(PLAYER);
        let angles = e.call(0x0043_0830, &args![player]).u32();
        for i in 0..3 {
            let word = e.mem.u32(angles + 4 * i);
            e.mem.set_u32(local(0x4c) + 4 * i, word);
        }
        let x = x87_quiet_bits(e.mem.u32(local(0x4c)));
        let y = x87_quiet_bits(e.mem.u32(local(0x48)));
        let z = x87_quiet_bits(e.mem.u32(local(0x44)));
        e.call(0x00a5_9660, &args![local(0x40), z, x, y]);
        e.call(0x0043_9f50, &args![local(0x40), 1u32, local(0x1c)]);
        let base = setting_value(e, THROW_IMPULSE_SETTING);
        let speed = x87_store32(x87_add(base, x87_m32(field(e, this, MOVE_VELOCITY))));
        e.mem.set_u32(local(0x50), speed);
        let speed = x87_quiet_bits(speed);
        e.call(0x0045_bb20, &args![local(0x1c), local(0x5c), speed]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x70)));
        e.call(0x004a_3e00, &args![local(0x70), local(0x5c)]);
        let mass = x87_store32(e.call(0x004b_5400, &args![reference]).f64());
        e.call(0x005d_bf20, &args![local(0x80), mass]);
        e.call(0x0062_7920, &args![local(0x70), local(0x80)]);
        let body = e.call(CHARACTER_PROXY, &args![reference]).u32();
        e.call(0x0081_82d0, &args![body, local(0x70)]);
    });
}

// Typed from 0082b110
/// Unnamed in the engine map (cdecl, three words): a new `TelekinesisEffect` (0x60 bytes,
/// `0082a460` with the caster, the spell and the effect item), or 0 when the allocation failed.
pub fn tk_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let memory = e.call(OPERATOR_NEW, &args![0x60u32]).u32();
    if memory == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_a460,
        tk_construct(e, Ptr::new(memory), caster, spell, effect)
    )
    .addr()
}

// Typed from 0082b190
/// `TelekinesisEffect::GetSaveSize` (engine map; thiscall, `RET 4`): `ValueModifierEffect::
/// GetSaveSize` plus 4 (the reference's id), plus 8 more (hold distance and velocity) when the
/// save/load singleton's byte at +0x80 (`008df040`) is at least 0x40; 16 bits.
pub fn tk_get_save_size(e: &mut Engine, this: Ptr, word: u32) -> u16 {
    let base = e
        .call(VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE, &args![this, word])
        .u16();
    let mut size = base.wrapping_add(4);
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    if e.call(SAVE_LOAD_BYTE_AT_80, &args![game]).u8() >= 0x40 {
        size = size.wrapping_add(4).wrapping_add(4);
    }
    size
}

// Typed from 0082b200
/// `TelekinesisEffect::SaveGame` (engine map; thiscall, `RET 4`): `ValueModifierEffect::
/// SaveGame`, the reference's form id (0 without one) through `TESSaveLoadGame::SaveNumericID`
/// (from a stack word), then, for its byte at +0x80 (`008df040`) from 0x40 on, the hold distance
/// and the velocity (4 bytes each, `008579b0`).
pub fn tk_save_game(e: &mut Engine, this: Ptr, word: u32) {
    e.call(VALUE_MODIFIER_EFFECT_SAVE_GAME, &args![this, word]);
    e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), 0);
        let reference = field(e, this, REFERENCE);
        if reference != 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            e.mem.set_u32(id.addr(), form_id);
        }
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(SAVE_NUMERIC_ID, &args![game, id, 4u32]);
    });
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    if e.call(SAVE_LOAD_BYTE_AT_80, &args![game]).u8() >= 0x40 {
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(
            SAVE_LOAD_WRITE,
            &args![game, this.addr() + HOLD_DISTANCE, 4u32],
        );
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(
            SAVE_LOAD_WRITE,
            &args![game, this.addr() + MOVE_VELOCITY, 4u32],
        );
    }
}

// Typed from 0082b290
/// `TelekinesisEffect::LoadGame` (engine map; thiscall, `RET 4`): `ValueModifierEffect::
/// LoadGame`, the reference's id into `pRef` (`TESSaveLoadGame::LoadNumericID` into a stack
/// word, resolved later by `FinishInitLoadGame`), then, for its byte at +0x80 from 0x40 on
/// (`008df040`), the hold distance and the velocity (`008579e0`).
pub fn tk_load_game(e: &mut Engine, this: Ptr, word: u32) {
    e.call(VALUE_MODIFIER_EFFECT_LOAD_GAME, &args![this, word]);
    e.with_stack(4, |e, id| {
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(LOAD_NUMERIC_ID, &args![game, id, 4u32]);
        let value = e.mem.u32(id.addr());
        set_field(e, this, REFERENCE, value);
    });
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    if e.call(SAVE_LOAD_BYTE_AT_80, &args![game]).u8() >= 0x40 {
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(
            SAVE_LOAD_READ,
            &args![game, this.addr() + HOLD_DISTANCE, 4u32],
        );
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(
            SAVE_LOAD_READ,
            &args![game, this.addr() + MOVE_VELOCITY, 4u32],
        );
    }
}

// Typed from 0082b300
/// `TelekinesisEffect::FinishInitLoadGame` (engine map; thiscall, `RET 4`): `ValueModifierEffect::
/// FinishInitLoadGame`; the loaded id in `pRef` becomes its form (`004839c0`) as a
/// `TESObjectREFR` (`__RTDynamicCast`); with a reference the spring is made again
/// (`CreateSpring`); then `bFirstUpdate` is set.
pub fn tk_finish_init_load_game(e: &mut Engine, this: Ptr, word: u32) {
    e.call(
        VALUE_MODIFIER_EFFECT_FINISH_INIT_LOAD_GAME,
        &args![this, word],
    );
    let id = field(e, this, REFERENCE);
    if id != 0 {
        let form = e.call(LOOK_UP_FORM, &args![id]).u32();
        let reference = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_REFR, 0u32],
            )
            .u32();
        set_field(e, this, REFERENCE, reference);
    }
    if field(e, this, REFERENCE) != 0 {
        typed_call!(FAMILY, 0x0082_a6a0, tk_create_spring(e, this));
    }
    e.mem.set_u8(this.addr() + FIRST_UPDATE, 1);
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_a650, tk_copy_data(Ptr, Ptr)),
        entry!(0x0082_aeb0, tk_object_word_18_passed(Ptr) -> u32),
        entry!(0x0082_aee0, tk_object_word_18(Ptr) -> u32),
        entry!(0x0082_a460, tk_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_a510, tk_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_a540, tk_destroy(Ptr)),
        entry!(0x0082_a5a0, tk_copy(Ptr) -> u32),
        entry!(0x0082_a670, tk_start(Ptr)),
        entry!(0x0082_a6a0, tk_create_spring(Ptr)),
        entry!(0x0082_aa50, tk_offset_to_object(Ptr, u32)),
        entry!(0x0082_aa90, tk_player_slot_634(Ptr) -> u32),
        entry!(0x0082_aab0, tk_store_player_float(Ptr, f32)),
        entry!(0x0082_aad0, tk_update(Ptr, f32)),
        entry!(0x0082_af20, tk_word_63c(Ptr) -> u32),
        entry!(0x0082_af40, tk_float_644(Ptr) -> f32),
        entry!(0x0082_af60, tk_finish(Ptr)),
        entry!(0x0082_afa0, tk_let_go(Ptr)),
        entry!(0x0082_b110, tk_make(u32, u32, u32) -> u32),
        entry!(0x0082_b190, tk_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_b200, tk_save_game(Ptr, u32)),
        entry!(0x0082_b290, tk_load_game(Ptr, u32)),
        entry!(0x0082_b300, tk_finish_init_load_game(Ptr, u32)),
    ]
}
