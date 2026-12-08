//! The actors' movement and the getters the per-frame AI asks most (`Actor`, `MobileObject`,
//! `MiddleHighProcess`, `HighProcess`, `ActorMover`, `CombatTargetMap`, `ModifierList`, their Xbox
//! PDB source units): `Actor::Move` (`008a62b0`, which the movement pass's slot 0x348 body calls
//! for every actor that moves); `MobileObject`'s location set, looking angle and heading, the
//! controller's word and its two process vectors; the combat target map's attacker array;
//! `NiPointer`'s assignment; the one-load getters of the processes and the actors; the processes'
//! running procedure index and sit/sleep state with their known slot bodies answered in place; the
//! mover's pathing tests; `Actor::GetHeading`; a creature's actor values; the modifier list's
//! lookup and value; `PlayerCharacter::IsSleepingorResting`, `MiddleHighProcess::GetForceNextUpdate`
//! and `Actor::IsInFaction`.
//!
//! Their callees that other families type are made as typed calls (the forms family's points
//! difference and sum and creature flag, the extra data family's sound handle, the dispatch
//! family's map lookup, stored word and reference counts). The one-load callees are done in
//! place (the process at +0x68, the base form at +0x20, the angles at +0x24, a setting's value at
//! +4, the loaded 3D's node at +0x14, the empty sound handle destructor `00483710`).
//!
//! **Threads and floats.** These run on main and on the AI threads. Their floats are moved,
//! compared, or one float operation on two floats stored as a float (the fall distance less its
//! threshold, the fall damage's leg share), which is the exe's result at either precision; the
//! fall damage is one too (`004dd130` ends `FSTP float` / `FLD float`, so the power it leaves in
//! `ST0` is an exact float); the looking angle's and the heading's double constants are floats
//! widened (`01023128`, `0101ff40/48/58`), so their double steps stored as floats are the exe's at
//! either precision too.

use super::{actor_ammo, actor_frame, actor_mover, actor_packages, mobile_object, FAMILY};
use crate::{dispatch, extra_data, forms, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The actor's (`MobileObject`'s) process (+0x68) and loaded data (+0x64).
const PROCESS: u32 = 0x68;
const LOADED_DATA: u32 = 0x64;
/// The settings `Actor::Move`'s fall damage reads (their values at +4).
const FALL_THRESHOLD: u32 = 0x011c_ff94;
const FALL_MULTIPLIER: u32 = 0x011d_1410;
const FALL_EXPONENT: u32 = 0x011d_0d20;
const HEAVY_LANDING: u32 = 0x011d_f6ec;
const LEG_DAMAGE_SHARE: u32 = 0x011d_108c;
const LEG_DAMAGE_CHANCE: u32 = 0x011d_10c8;
/// The double 0.0 the fall damage is compared with, and the landing sounds' names.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const LAND_HEAVY_SOUND: u32 = 0x0108_4dac;
const LAND_LIGHT_SOUND: u32 = 0x0108_4d98;

/// A setting's value (`00403e20`, `0043d4d0`: the word after the setting's own).
fn setting(setting: u32) -> u32 {
    setting.wrapping_add(4)
}

/// The process of an actor (`008d8520`, its word at +0x68).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// A float as `FLD dword` loads it (a signalling NaN quieted).
fn quiet(value: f32) -> f32 {
    f32::from_bits(x87_quiet_bits(value.to_bits()))
}

// ---- MobileObject ---------------------------------------------------------------------------

// Typed from 00931620
/// Sets the reference's location (`00575830`) and, with a character controller, the
/// controller's position, its state and its world's sync; then the location of the loaded 3D's
/// node (the loaded data's +0x14) when there is one.
pub fn set_location(e: &mut Engine, this: Ptr, location: u32) {
    e.call(0x0057_5830, &args![this, location]);
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    if controller != 0 {
        e.call(0x0056_20e0, &args![controller, location]);
        let status = e.call(0x0045_8b20, &[]).u32();
        e.call(0x0080_fb00, &args![controller, status]);
        e.call(0x005d_10f0, &args![controller]);
        e.call(0x0087_cee0, &args![controller]);
        e.call(0x00c6_e030, &args![controller]);
    }
    let loaded = e.mem.u32(this.addr().wrapping_add(LOADED_DATA));
    if loaded != 0 {
        let node = e.mem.u32(loaded.wrapping_add(0x14));
        if node != 0 {
            e.call(0x0044_0460, &args![node, location]);
        }
    }
}

// Typed from 00931d70
/// `MobileObject::GetLooking` (Xbox PDB): the first float of the reference's angles (`00430830`,
/// +0x24, in place), in `ST0`.
pub fn looking(e: &mut Engine, this: Ptr) -> f64 {
    f64::from(e.mem.f32(this.addr().wrapping_add(0x24)))
}

// Typed from 00931d90
/// `MobileObject::SetLooking` (Xbox PDB): `angle` kept between the lower bound (`0108a7f0`,
/// answered by `0108a7ec`) and the upper bound (`0108a7f8`, or for an actor in states 1 to 5
/// the setting `011cd8cc` times `01023128`), set by `00575770`.
pub fn set_looking(e: &mut Engine, this: Ptr, angle: f32) {
    let object = this.addr();
    let mut upper = quiet(e.mem.f32(0x0108_a7f8));
    if is_actor(e, object) {
        #[allow(clippy::cast_possible_wrap)]
        let state = state_of(e, object) as i32;
        if (1..=5).contains(&state) {
            let limit = quiet(e.mem.f32(setting(0x011c_d8cc)));
            // `FMUL qword` stored as a float (the translation's double step).
            #[allow(clippy::cast_possible_truncation)]
            {
                upper = (f64::from(limit) * e.mem.f64(0x0102_3128)) as f32;
            }
        }
    }
    let result = if f64::from(angle) < e.mem.f64(0x0108_a7f0) {
        quiet(e.mem.f32(0x0108_a7ec))
    } else if upper < angle {
        upper
    } else {
        quiet(angle)
    };
    e.call(0x0057_5770, &args![this, result]);
}

// Typed from 00931ed0
/// The first word of the character controller's value (`0070c440` into a stack temporary), or
/// of a temporary made with 0 (`008c71b0`, the dispatch family's) without a controller, stored
/// through `output`; returns `output`.
pub fn controller_word(e: &mut Engine, this: Ptr, output: u32) -> u32 {
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    e.with_stack(16, |e, temporary| {
        let source = if controller == 0 {
            typed_call!(
                dispatch::FAMILY,
                0x008c_71b0,
                dispatch::refs::store_word(e, temporary, 0)
            )
            .addr()
        } else {
            e.call(0x0070_c440, &args![controller, temporary]).u32()
        };
        let value = e.mem.u32(source);
        e.mem.set_u32(output, value);
    });
    output
}

// Typed from 00931b60
/// `MobileObject::SetHeading` (Xbox PDB): nothing for a knocked actor (slot 0x230) or an actor in
/// states 4, 5, 9 or 10 whose process's slot 0x4c8 answers; otherwise the heading normalized
/// (`004b1480`), made relative to the reference's +0x2c and brought into [-pi, pi) for a
/// character whose turret behaviour byte is set (`0087eeb0`, +0x1b0, in place; `005757a0`), else
/// set as it is (`005757d0`).
pub fn set_heading(e: &mut Engine, this: Ptr, angle: f32) {
    let object = this.addr();
    if process_of(e, object) != 0 {
        if knocked(e, object) {
            return;
        }
        let state = state_of(e, object);
        if matches!(state, 4 | 5 | 9 | 10) {
            let process = process_of(e, object);
            if attacking(e, process) != 0 && is_actor(e, object) {
                return;
            }
        }
    }
    #[allow(clippy::cast_possible_truncation)]
    let mut heading = e.call(0x004b_1480, &args![quiet(angle)]).f64() as f32;
    if is_actor(e, object) && e.mem.u8(object.wrapping_add(TURRET_BEHAVIOR)) != 0 {
        // The translation's double steps, each stored as a float.
        #[allow(clippy::cast_possible_truncation)]
        {
            heading = (f64::from(heading) - f64::from(e.mem.f32(object.wrapping_add(0x2c)))) as f32;
            while f64::from(heading) < e.mem.f64(0x0101_ff58) {
                heading = (f64::from(heading) + e.mem.f64(0x0101_ff48)) as f32;
            }
            while f64::from(heading) >= e.mem.f64(0x0101_ff40) {
                heading = (f64::from(heading) - e.mem.f64(0x0101_ff48)) as f32;
            }
        }
        e.call(0x0057_57a0, &args![this, quiet(heading)]);
    } else {
        e.call(0x0057_57d0, &args![this, quiet(heading)]);
    }
}

/// A vector of the process's slot 0x5f0 object (asked twice) through `combine` (the forms
/// family's `0050ea10` or `0050ea50`, into the global `into`), copied to `output`; without that
/// object the reference's own (`base`).
fn vector_from_process(e: &mut Engine, this: Ptr, output: u32, sum: bool, base: u32) -> u32 {
    let into = if sum { 0x011e_05e0 } else { 0x011e_05d0 };
    let process = process_of(e, this.addr());
    if process != 0 && vector_object(e, process) != 0 {
        let process = process_of(e, this.addr());
        let object = vector_object(e, process);
        if sum {
            typed_call!(
                forms::FAMILY,
                0x0050_ea50,
                forms::object::points_sum(e, object, into)
            );
        } else {
            typed_call!(
                forms::FAMILY,
                0x0050_ea10,
                forms::object::points_difference(e, object, into)
            );
        }
        for i in 0..3 {
            let word = e.mem.u32(into + 4 * i);
            e.mem.set_u32(output.wrapping_add(4 * i), word);
        }
        return output;
    }
    e.call(base, &args![this, output]);
    output
}

// Typed from 00933630
/// The process object's first vector (the difference of its points, `0050ea10`), or the
/// reference's (`0056fb10`); stored through `output`, which is returned.
pub fn first_process_vector(e: &mut Engine, this: Ptr, output: u32) -> u32 {
    vector_from_process(e, this, output, false, 0x0056_fb10)
}

// Typed from 00933700
/// The process object's second vector (the sum of its points, `0050ea50`), or the reference's
/// (`0056fba0`); stored through `output`, which is returned.
pub fn second_process_vector(e: &mut Engine, this: Ptr, output: u32) -> u32 {
    vector_from_process(e, this, output, true, 0x0056_fba0)
}

// ---- PlayerCharacter, Actor -----------------------------------------------------------------

// Typed from 008a62b0
/// `Actor::Move` (Xbox PDB): `MobileObject::Move` (`0092f260`) with the frame's step, the
/// movement and the flags; nothing (0) for an actor in dialogue with the player unless the flags'
/// low six bits are set, or one without loaded data (+0x64). With a controller on the ground
/// (`0087cee0`) whose fall (`00c70550`) is beyond the threshold, the fall damage
/// (`pow(fall - threshold, exponent) * multiplier`, 0 for a creature with flag 0x20): the
/// actor's slot 0x338 unless a world space refuses it, the landing sound, the legs' damage by
/// chance (slot 0x3ac with 0x1d and 0x1e) and `Actor::TriggerPain(1, 1)` (`008a7d50`). Returns
/// what `MobileObject::Move` returned.
pub fn actor_move(e: &mut Engine, this: Ptr, delta: f32, movement: u32, flags: u32) -> u32 {
    let actor = this.addr();
    if typed_call!(
        FAMILY,
        0x0093_3840,
        mobile_object::in_dialogue_with_player(e, this)
    ) && flags & 0x3f == 0
    {
        return 0;
    }
    if process_of(e, actor) != 0 {
        // The controller is asked and not used.
        typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    }
    if e.mem.u32(actor.wrapping_add(LOADED_DATA)) == 0 {
        return 0;
    }
    // `FLD float` / `FSTP float` of the step (`008a6330`): a signalling NaN quieted.
    let moved = typed_call!(
        FAMILY,
        0x0092_f260,
        mobile_object::move_by(e, this, quiet(delta), movement, flags)
    );
    if moved == 0 || !e.call(0x0087_cee0, &args![moved]).bool() {
        return moved;
    }
    let fall = e.call(0x00c7_0550, &args![moved]).f32();
    let threshold = e.mem.f32(setting(FALL_THRESHOLD));
    // `fall > threshold`: false when either is not a number.
    if fall.partial_cmp(&threshold) != Some(std::cmp::Ordering::Greater) {
        return moved;
    }
    let excess = fall - threshold;
    let multiplier = e.mem.u32(setting(FALL_MULTIPLIER));
    let exponent = e.mem.f32(setting(FALL_EXPONENT));
    let power = e.call(0x004d_d130, &args![excess, exponent]).f64();
    // `004dd150` ends `FSTP float` / `FLD float`: the power is an exact float, and a float times a
    // float stored as a float (`FMUL dword`) is the same at either precision.
    #[allow(clippy::cast_possible_truncation)]
    let mut damage = (power as f32) * f32::from_bits(multiplier);
    let base = e.mem.u32(actor.wrapping_add(0x20));
    if base != 0
        && typed_call!(
            forms::FAMILY,
            0x005f_0c40,
            forms::actor_base::creature_flag_20(e, base)
        )
    {
        damage = 0.0;
    }
    if f64::from(damage).partial_cmp(&e.mem.f64(ZERO_DOUBLE)) != Some(std::cmp::Ordering::Greater) {
        return moved;
    }
    let mut hurt = true;
    if !e.vcall(actor, 0x360, &[]).bool()
        && e.vcall(actor, 0x218, &[]).bool()
        && e.call(0x0057_5d70, &args![this]).u32() != 0
    {
        let world = e.call(0x0057_5d70, &args![this]).u32();
        hurt = e.call(0x0058_6320, &args![world]).bool();
    }
    if hurt
        && (e.vcall(actor, 0x360, &[]).bool()
            || typed_call!(FAMILY, 0x0056_6950, force_next_update(e, this)) == 0)
    {
        e.vcall(actor, 0x338, &args![damage, 0.0f32, 0u32]);
    }
    if e.vcall(actor, 0x360, &[]).bool() {
        landing(e, actor, moved, damage);
    }
    typed_call!(
        FAMILY,
        0x008a_7d50,
        actor_ammo::trigger_pain(e, this, 1u8, 1u8)
    );
    moved
}

/// `Actor::Move`'s landing (the actor's slot 0x360 answered): the sound handle (`0041a250`), the
/// heavy or light landing sound by name (`00ad7550` through the audio's `00453a70`, copied with
/// `00418900`) played (`00ad8830`), the controller's flag 0x80 (`008a6630`), and
/// for each leg value (0x1d, 0x1e) by chance (`00487f50` % 100 below the setting) the actor's
/// slot 0x3ac with the damage's share, negated.
fn landing(e: &mut Engine, actor: u32, moved: u32, damage: f32) {
    let sound = e.mem.alloc(0x30);
    let named = sound + 0x10;
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, sound)
    );
    let name = if damage > e.mem.f32(setting(HEAVY_LANDING)) {
        LAND_HEAVY_SOUND
    } else {
        LAND_LIGHT_SOUND
    };
    let audio = e.call(0x0045_3a70, &[]).u32();
    let found = e
        .call(0x00ad_7550, &args![audio, named, name, 0x101u32])
        .u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, sound, found)
    );
    e.call(0x00ad_8830, &args![sound, 0u32]);
    typed_call!(
        FAMILY,
        0x008a_6630,
        actor_packages::controller_flag_80(e, Ptr::new(moved))
    );
    let share = damage * e.mem.f32(setting(LEG_DAMAGE_SHARE));
    for value in [0x1du32, 0x1e] {
        let roll = e.call(0x0048_7f50, &[]).u32() % 100;
        if roll < e.mem.u32(setting(LEG_DAMAGE_CHANCE)) {
            e.vcall(actor, 0x3ac, &args![value, -share, 0u32]);
        }
    }
    e.mem.free(sound);
}

// ---- CombatTargetMap, NiPointer -------------------------------------------------------------

// Typed from 009a4250
/// `CombatTargetMap::GetTargetAttackerArray` (engine map): the map's value for `key`
/// (`00853130`, the dispatch family's map lookup, into a stack word set to 0), 0 when there is
/// none.
pub fn target_attacker_array(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let hit = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, this, key, Ptr::new(found.addr()))
        );
        if hit != 0 {
            e.mem.u32(found.addr())
        } else {
            0
        }
    })
}

// Typed from 006e5cc0
/// `NiPointer<T>::operator=` (Xbox PDB; one body for every `NiPointer`): when the two pointers
/// differ, the old object released (`00401970`), the pointer copied (read again after the
/// release, which may change it: `006e5ce8`) and the new object's count raised (`0040f6e0`);
/// returns `this`.
pub fn ni_pointer_assign(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let old = e.mem.u32(this.addr());
    if old != e.mem.u32(source.addr()) {
        if old != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0040_1970,
                dispatch::refs::release(e, Ptr::new(old))
            );
        }
        let new = e.mem.u32(source.addr());
        e.mem.set_u32(this.addr(), new);
        if new != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0040_f6e0,
                dispatch::refs::add_reference(e, Ptr::new(new))
            );
        }
    }
    this.addr()
}

// ---- The one-load getters -------------------------------------------------------------------

// Typed from 005f36f0
/// `ActorMover::GetPreferredMoveMode` (Xbox PDB; the linker folded other classes' word getters
/// at +0x34 into it): the word at +0x34.
pub fn word_at_34(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x34))
}

// Typed from 009373f0
/// The byte at `this` (`AL`).
pub fn byte_at_0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr())
}

// Typed from 00974d90
/// The byte at +0x28 (`AL`).
pub fn byte_at_28(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x28))
}

// Typed from 008da230
/// `HighProcess::GetAnimAction` (Xbox PDB): the signed word at +0x2ec (`MOVSX`).
pub fn anim_action(e: &mut Engine, this: Ptr) -> i32 {
    i32::from(e.mem.i16(this.addr().wrapping_add(0x2ec)))
}

// Typed from 008d81e0
/// `MiddleHighProcess::GetCurrentWeapon` (Xbox PDB): the word at +0x114.
pub fn current_weapon(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x114))
}

// Typed from 004727d0
/// `HighProcess::GetPostAnimationActions` (Xbox PDB): the word at +0x424.
pub fn post_animation_actions(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x424))
}

// Typed from 00915d40
/// `MiddleHighProcess::GetWeaponDrawn` (Xbox PDB): the byte at +0x135 (`AL`).
pub fn weapon_drawn(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x135))
}

// Typed from 00884920
/// Whether the word at +0x2c is set (`SETNZ`).
pub fn word_2c_set(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x2c)) != 0
}

// Typed from 00884e90
/// Whether none of `mask`'s bits is set in the cached values' flags (+0x44).
pub fn flags_clear(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x44)) & mask == 0
}

// Typed from 008b0140
/// The bits of `mask` set (`set` not 0) or cleared in the actor's visibility flags (+0x11c).
pub fn set_vis_flags(e: &mut Engine, this: Ptr, set: u8, mask: u32) {
    let at = this.addr().wrapping_add(0x11c);
    let flags = e.mem.u32(at);
    e.mem.set_u32(
        at,
        if set != 0 {
            flags | mask
        } else {
            flags & !mask
        },
    );
}

// Typed from 008d91e0
/// `HighProcess::GetCurrentlyReanimating` (Xbox PDB): the byte at +0x3b9 (`AL`).
pub fn currently_reanimating(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x3b9))
}

// Typed from 0087eeb0
/// The actor's turret behaviour byte (+0x1b0, `AL`).
pub fn turret_behavior(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(TURRET_BEHAVIOR))
}

/// The actor's turret behaviour byte (`0087eeb0`, done in place).
const TURRET_BEHAVIOR: u32 = 0x1b0;

// ---- The process slots answered in place ----------------------------------------------------

/// The process bodies these slots hold on `HighProcess` (`01087864`) and `MiddleHighProcess`
/// (`0108904c`): the run-once package's word (`008d83e0`, +0xe4), its procedure index (`008d8420`,
/// `0084e3a0` of +0xe4), the current package's procedure index (`008d03e0`, `0084e3a0` of +4), the
/// post-animation actions (`004727d0`, +0x424) and `MiddleHighProcess`'s zero (`00acbb70`).
const RUN_ONCE_PACKAGE: u32 = 0x008d_83e0;
const RUN_ONCE_PROCEDURE_INDEX: u32 = 0x008d_8420;
const CURRENT_PROCEDURE_INDEX: u32 = 0x008d_03e0;
const POST_ANIMATION_ACTIONS: u32 = 0x0047_27d0;
const ANSWERS_ZERO: u32 = 0x00ac_bb70;

/// A process's slot: the word at `at` when the slot holds `body`, through the slot otherwise.
fn slot_word(e: &mut Engine, process: u32, slot: u32, body: u32, at: u32) -> u32 {
    if slot_target(e, process, slot) == body {
        e.mem.u32(process.wrapping_add(at))
    } else {
        e.vcall(process, slot, &[]).u32()
    }
}

// Typed from 008d8420
/// The run-once package's procedure index (`0084e3a0` of the package embedded at +0xe4: its word
/// at +0x0c, so the process's +0xf0).
pub fn run_once_procedure_index(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0xf0))
}

// Typed from 0091ec20
/// `MiddleHighProcess::GetProcedureIndexRunning` (Xbox PDB; slot 0x280 of `HighProcess` and
/// `MiddleHighProcess`): with a run-once package (slot 0x20c), its procedure index (slot 0x21c);
/// otherwise the current package's (slot 0x23c). Each slot answered in place when it holds its
/// known body.
pub fn procedure_index_running(e: &mut Engine, this: Ptr) -> u32 {
    let process = this.addr();
    if slot_word(e, process, 0x20c, RUN_ONCE_PACKAGE, 0xe4) != 0 {
        slot_word(e, process, 0x21c, RUN_ONCE_PROCEDURE_INDEX, 0xf0)
    } else {
        slot_word(e, process, 0x23c, CURRENT_PROCEDURE_INDEX, 0x10)
    }
}

// Typed from 008d8b20
/// `MiddleHighProcess::GetSitSleepState` (Xbox PDB): the state byte at +0x13d, one more for
/// states 4 and 9 when the post-animation actions (slot 0x618, in place for `004727d0` and
/// `00acbb70`) have flag 8.
pub fn sit_sleep_state(e: &mut Engine, this: Ptr) -> u32 {
    let process = this.addr();
    let actions = match slot_target(e, process, 0x618) {
        POST_ANIMATION_ACTIONS => e.mem.u32(process.wrapping_add(0x424)),
        ANSWERS_ZERO => 0,
        _ => e.vcall(process, 0x618, &[]).u32(),
    };
    let state = u32::from(e.mem.u8(process.wrapping_add(0x13d)));
    if actions & 8 != 0 && (state == 4 || state == 9) {
        state + 1
    } else {
        state
    }
}

// ---- ActorMover -----------------------------------------------------------------------------

/// `ActorMover`'s state (+0x6c), its path (the word at +0x20, `00559450` in place), and its
/// bytes: the path failed (+0x70), the forced move mode (+0x71), waiting for a path (+0x74).
const MOVER_STATE: u32 = 0x6c;
const MOVER_PATH: u32 = 0x20;
const PATHING_FAILED: u32 = 0x70;
const FORCE_MOVE_MODE: u32 = 0x71;
const WAITING_FOR_PATH: u32 = 0x74;

/// Whether the mover's path is there and `009dc530` accepts it.
fn path_accepted(e: &mut Engine, mover: u32) -> bool {
    let path = e.mem.u32(mover.wrapping_add(MOVER_PATH));
    path != 0 && typed_call!(FAMILY, 0x009d_c530, actor_mover::path_is_usable(e, path))
}

// Typed from 009dcd40
/// `ActorMover::IsPathingComplete` (Xbox PDB): false while waiting for a path; true in states 6
/// and 7; false with an accepted path; otherwise whether the state is not 4.
pub fn is_pathing_complete(e: &mut Engine, this: Ptr) -> bool {
    let mover = this.addr();
    if e.mem.u8(mover.wrapping_add(WAITING_FOR_PATH)) != 0 {
        return false;
    }
    let state = e.mem.u32(mover.wrapping_add(MOVER_STATE));
    if state == 6 || state == 7 {
        return true;
    }
    if path_accepted(e, mover) {
        return false;
    }
    e.mem.u32(mover.wrapping_add(MOVER_STATE)) != 4
}

// Typed from 009dcdb0
/// `ActorMover::IsPathing` (Xbox PDB): false in the forced move mode; true in state 4 or while
/// waiting for a path; with an accepted path, whether it has not failed; otherwise false.
pub fn is_pathing(e: &mut Engine, this: Ptr) -> bool {
    let mover = this.addr();
    if e.mem.u8(mover.wrapping_add(FORCE_MOVE_MODE)) != 0 {
        return false;
    }
    if e.mem.u32(mover.wrapping_add(MOVER_STATE)) == 4
        || e.mem.u8(mover.wrapping_add(WAITING_FOR_PATH)) != 0
    {
        return true;
    }
    path_accepted(e, mover) && e.mem.u8(mover.wrapping_add(PATHING_FAILED)) == 0
}

// ---- Actor's heading, Creature's actor values -----------------------------------------------

/// `Actor`'s slot 0x100 (`IsActor`): in place when it holds `008d0360` (`MOV AL, 1`), through the
/// slot otherwise.
fn is_actor(e: &mut Engine, actor: u32) -> bool {
    match slot_target(e, actor, 0x100) {
        0x008d_0360 => true,
        0x0047_c850 => false,
        _ => e.vcall(actor, 0x100, &[]).bool(),
    }
}

/// The actor's slot 0x230 (knocked): [`actor_frame::knocked`] as a typed call when it holds it,
/// false in place for `0047c850` (a reference that is not an actor).
fn knocked(e: &mut Engine, actor: u32) -> bool {
    match slot_target(e, actor, 0x230) {
        0x0088_4560 => typed_call!(
            FAMILY,
            0x0088_4560,
            actor_frame::knocked(e, Ptr::new(actor))
        ),
        0x0047_c850 => false,
        _ => e.vcall(actor, 0x230, &[]).bool(),
    }
}

/// The actor's slot 0x214 (its state): the word at +0x1ac in place when it holds `008d8800`.
fn state_of(e: &mut Engine, actor: u32) -> u32 {
    if slot_target(e, actor, 0x214) == 0x008d_8800 {
        e.mem.u32(actor.wrapping_add(0x1ac))
    } else {
        e.vcall(actor, 0x214, &[]).u32()
    }
}

/// The process's slot 0x4c8: the word at +0x140 in place when it holds `008d8b80`.
fn attacking(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x4c8) == 0x008d_8b80 {
        e.mem.u32(process.wrapping_add(0x140))
    } else {
        e.vcall(process, 0x4c8, &[]).u32()
    }
}

/// The process's slot 0x5f0 (the object of its vectors): the word at +0x224 in place when it holds
/// `009ee020`.
fn vector_object(e: &mut Engine, process: u32) -> u32 {
    if slot_target(e, process, 0x5f0) == 0x009e_e020 {
        e.mem.u32(process.wrapping_add(0x224))
    } else {
        e.vcall(process, 0x5f0, &[]).u32()
    }
}

// Typed from 008bd7b0
/// `Actor::GetHeading` (Xbox PDB): the third angle (+0x2c; `00430830`'s +0x24 in place); unless
/// `skip_adjust`, for an actor whose base form is immobile (`005f0c80`, the forms family's),
/// that plus the second angle, normalized (`004b1480`).
pub fn heading(e: &mut Engine, this: Ptr, skip_adjust: u8) -> f32 {
    let actor = this.addr();
    // `FLD`/`FSTP dword` of the third angle into the local every path returns (008bd7c1): a
    // signalling NaN quieted.
    let heading = f32::from_bits(x87_quiet_bits(e.mem.u32(actor.wrapping_add(0x2c))));
    if skip_adjust != 0 || !is_actor(e, actor) {
        return heading;
    }
    let base = e.mem.u32(actor.wrapping_add(0x20));
    if !typed_call!(
        forms::FAMILY,
        0x005f_0c80,
        forms::actor_base::is_immobile(e, base)
    ) {
        return heading;
    }
    // `FADD dword` of the second angle, stored as a float: the exe's result at either precision,
    // and the x87's choice of a NaN (a signalling NaN in memory loses to the quiet heading).
    let second = x87_m32(e.mem.u32(actor.wrapping_add(0x28)));
    let sum = f32::from_bits(x87_store32(x87_add(f64::from(heading), second)));
    e.call(0x004b_1480, &args![sum]).f32()
}

/// The owner's (the `ActorValueOwner` at +0xa4) actor value test of `008d4a80`.
const AV_FLAGS: u32 = 0x0040_6d70;

// Typed from 008d4a80
/// The actor value a creature reads for `index`: 0x2d for a value with flag 0x400
/// (`00406d70`), `index` itself otherwise.
pub fn creature_value_index(e: &mut Engine, _this: Ptr, index: u32) -> u32 {
    if e.call(AV_FLAGS, &args![index, 0x400u32]).bool() {
        0x2d
    } else {
        index
    }
}

// Typed from 008d4840
/// A creature's actor value (`thiscall(owner, index)`, the owner at the actor's +0xa4): the
/// value index mapped (`008d4a80`), then `00880580`.
pub fn creature_actor_value(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let owner_actor = Ptr::new(this.addr().wrapping_sub(0xa4));
    let mapped = typed_call!(
        FAMILY,
        0x008d_4a80,
        creature_value_index(e, owner_actor, index)
    );
    typed_call!(
        FAMILY,
        0x0088_0580,
        actor_frame::actor_value(e, this, mapped)
    )
}

// Typed from 008d4870
/// A creature's actor value as a float: the value index mapped (`008d4a80`), then `008805f0`'s
/// answer in `ST0`.
pub fn creature_actor_value_float(e: &mut Engine, this: Ptr, index: u32) -> f64 {
    let owner_actor = Ptr::new(this.addr().wrapping_sub(0xa4));
    let mapped = typed_call!(
        FAMILY,
        0x008d_4a80,
        creature_value_index(e, owner_actor, index)
    );
    typed_call!(
        FAMILY,
        0x0088_05f0,
        actor_frame::actor_value_float(e, this, mapped)
    )
}

// ---- ModifierList ---------------------------------------------------------------------------

/// The fast modifiers' slot of each actor value (a word a value; 0x4d and above: none).
const FAST_SLOT_OF: u32 = 0x011e_0618;

// Typed from 00937760
/// The modifier of actor value `kind`: with fast modifiers (+0x0c) and a slot below 0x4d, the
/// slot's word; otherwise the first item of the list (embedded at `this`: item, next) whose
/// value byte (`009373f0`) is `kind`, the walk ending at an empty item. 0 when none. `kind` is
/// the low byte of its word (`MOVSX`; the callers push it with `MOVZX`).
pub fn modifier_of(e: &mut Engine, this: Ptr, kind: u8) -> u32 {
    #[allow(clippy::cast_possible_wrap)]
    let kind = kind as i8;
    let list = this.addr();
    let fast = e.mem.u32(list.wrapping_add(0xc));
    if fast != 0 {
        #[allow(clippy::cast_sign_loss)]
        let at = (i32::from(kind) as u32)
            .wrapping_mul(4)
            .wrapping_add(FAST_SLOT_OF);
        let slot = e.mem.i32(at);
        if slot < 0x4d {
            let slots = e.mem.u32(fast);
            #[allow(clippy::cast_sign_loss)]
            return e.mem.u32(slots.wrapping_add((slot as u32).wrapping_mul(4)));
        }
    }
    // `006815c0` (the node itself) and `00726070` (its next, +4) in place.
    let mut node = list;
    while node != 0 {
        let item = e.mem.u32(node);
        if item == 0 {
            break;
        }
        if e.mem.u8(item) as i8 == kind {
            return item;
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    0
}

// Typed from 009376e0
/// `ModifierList::GetModifierItem`-like (no Xbox PDB name): whether the modifier of `kind`
/// (`00937760`) is there, stored at `found`, and its value (the float at +4, `006b9130` in
/// place) stored as a float, 0.0 without one, in `ST0`.
pub fn modifier_value(e: &mut Engine, this: Ptr, kind: u8, found: Ptr) -> f64 {
    let modifier = typed_call!(FAMILY, 0x0093_7760, modifier_of(e, this, kind));
    e.mem.set_u8(found.addr(), u8::from(modifier != 0));
    if modifier == 0 {
        return 0.0;
    }
    f64::from(quiet(e.mem.f32(modifier.wrapping_add(4))))
}

// Typed from 0094df60
/// `PlayerCharacter::IsSleepingorResting` (Xbox PDB): whether the sleep time (+0x654) is above 0
/// (signed, `JLE`).
pub fn is_sleeping_or_resting(e: &mut Engine, this: Ptr) -> bool {
    e.mem.i32(this.addr().wrapping_add(0x654)) > 0
}

// Typed from 00566950
/// `MiddleHighProcess::GetForceNextUpdate` (Xbox PDB; the actors' callers pass the actor): the byte
/// at +0x18d (`AL`).
pub fn force_next_update(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x18d))
}

// Typed from 008b8e90
/// `Actor::IsInFaction` (Xbox PDB): with no faction changes in the reference's extra data (+0x44,
/// `005d43c0` in place; `0042e800`, the extra data family's), whether the base form's faction list
/// (the base form at +0x20, `004181e0` in place; its list at +0x30) holds `faction` (`0047ebf0`);
/// with changes, whether the base form holds it and the changes do not expel the actor
/// (`00437080`), else whether the changes hold it (`00437010`).
pub fn is_in_faction(e: &mut Engine, this: Ptr, faction: u32) -> bool {
    let list = this.addr().wrapping_add(0x44);
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0042_e800,
        extra_data::more_setters::faction_changes(e, list)
    );
    let base = e.mem.u32(this.addr().wrapping_add(0x20));
    let in_base = e
        .call(0x0047_ebf0, &args![base.wrapping_add(0x30), faction])
        .bool();
    if changes == 0 {
        return in_base;
    }
    if in_base && !e.call(0x0043_7080, &args![changes, faction]).bool() {
        return true;
    }
    e.call(0x0043_7010, &args![changes, faction]).bool()
}

/// Whether the player sleeps or rests ([`is_sleeping_or_resting`] as a typed call).
pub(super) fn sleeping(e: &mut Engine, player: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0094_df60,
        is_sleeping_or_resting(e, Ptr::new(player))
    )
}
