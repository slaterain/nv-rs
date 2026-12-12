//! `Actor` (the Xbox PDB's source unit of that name, in `fallout/ai`), part 4's run from `008ac810` to
//! `008adcf0`: the life-state and ghost helpers and what an actor's life-state change refreshes,
//! with the getters and setters beside them.
//!
//! - The word +0x80 of the actor's slot-0x428 object (`008ac810`, `008ac850`, `008ac890`), the
//!   height as the second base at +0xa8 works it out (`008ac8b0`) and the worn weapon's value it
//!   asks (`008ac9d0`), each kept in the process's cached values (`008ac990`, `008acb70`), and the
//!   cached flag 8's clear (`008acba0`).
//! - `Actor::CalculateCombatStrength` (`008acbe0`), the refresh after a life-state change
//!   (`008acc80`), the life states 3 and 5 set or left (`008ace10`, `008ace50`), the ghost flag's
//!   test (`008ace90`) and `Actor::SetGhost` (`008acf10`) with the process's flag word setters
//!   (`008acf70`, `008acfa0`).
//! - The collision sound of the actor hitting something (`008acff0`), the move of the actor and
//!   its followers to a place (`008ad1c0`, with JIP LN NVSE's TeleportWithPC seam at `0x8AD471`)
//!   and to a reference (`008ad910`), with the pathing request's byte +0x9b (`008ad8f0`).
//! - The new search package (`008ad970`) and its point (`008adc20`), the process's slots 0x160 and
//!   0x168 (`008adc50`), `Actor::GetFaceAnimationData` (`008adcb0`) and
//!   `Actor::GetPickUpSoundName` (`008adcf0`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the dispatch family's reference
//! 3D, followers, point scale and life state, the extra data's ghost flag and angles, the game
//! update's settings, havok world and player animation, the animation's scene graph update, the
//! scene's cull flag, the cell's loaded test, the pathing request and solution, the package forms,
//! the C runtime's allocation, `_ftol2` and dynamic cast, `0040ebd0`). Every slot is called through
//! the slot, and every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Every computed float is the exe's x87 step at the running thread's precision
//! (`engine_core::x87`: the height's difference and products, the weapon health's quotient, the
//! combat strength's quotients, difference and product, the heading's sum with pi, the distance
//! walked's sums), stored as the exe stores it; a moved float is loaded and pushed as `FLD`/`FSTP`
//! move it (a signalling NaN quieted) and compared as the exe's `FCOMP` and flag tests compare it.

use super::{
    actor_alert, actor_core_packages, actor_frame, actor_p2_speed, actor_p6b, actor_p7,
    actor_pathing, actor_reactions, actor_steps, actor_update, mobile_object, movement, word_as,
    FAMILY,
};
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, distant_terrain, draw_f, extra_data, forms,
    game_update, pathing, scene,
};
use engine_core::extend::Hook;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The `TES` singleton (its cell test, `004511e0`).
const TES: u32 = 0x011d_ea10;
/// The actor's process (+0x68), its actor value owner (+0xa4), its ragdoll controller (+0xac) and
/// its critical stage (+0x10c).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const RAGDOLL: u32 = 0xac;
const CRITICAL_STAGE: u32 = 0x10c;
/// The exe's double constants: 0.0 (`01012060`), 1.0 (`01012070`), 0.75 (`0101de30`), 100.0
/// (`01017a40`), 30.0 (`0101db88`) and pi as a float (`0101ff40`); its float constants: 0.99
/// (`0106682c`), 100.0 (`01016410`), 0.5 (`01016248`) and `FLT_MAX` (`01016970`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const HEIGHT_FACTOR: u32 = 0x0101_de30;
const ITEM_HEALTH_DIVISOR: u32 = 0x0101_7a40;
const THIRTY: u32 = 0x0101_db88;
const PI_AS_FLOAT: u32 = 0x0101_ff40;
const STRENGTH_CAP: u32 = 0x0106_682c;
const COLLISION_LOUDNESS: u32 = 0x0101_6410;
const COLLISION_HALF: u32 = 0x0101_6248;
const FLOAT_MAX: u32 = 0x0101_6970;
/// The zero point (`011f426c`).
const ZERO_POINT: u32 = 0x011f_426c;
/// The settings: the spacing of the moved actors (`011cd65c`) and the search package's radius
/// (`011cda7c`).
const SETTING_FOLLOWER_SPACING: u32 = 0x011c_d65c;
const SETTING_SEARCH_DISTANCE: u32 = 0x011c_da7c;
/// The string `"Waiting"` (`01071db4`).
const WAITING: u32 = 0x0107_1db4;
/// The extra data list of a reference (`005d43c0`).
const GET_EXTRA_LIST: u32 = 0x005d_43c0;
/// `Actor::SetLifeState` (`008a1800`).
const SET_LIFE_STATE: u32 = 0x008a_1800;
/// The type descriptors `008adcf0` casts with: `TESBoundObject` and `BGSPickupPutdownSounds`.
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_PICKUP_PUTDOWN_SOUNDS: u32 = 0x0118_32d4;
/// The sound names `008adcf0` answers: big guns, small guns, melee and the generic ones, each up
/// and down.
const SOUND_GUNS_BIG_UP: u32 = 0x0108_4e40;
const SOUND_GUNS_BIG_DOWN: u32 = 0x0108_4e2c;
const SOUND_GUNS_SMALL_UP: u32 = 0x0108_4e18;
const SOUND_GUNS_SMALL_DOWN: u32 = 0x0108_4e04;
const SOUND_MELEE_UP: u32 = 0x0108_4df4;
const SOUND_MELEE_DOWN: u32 = 0x0108_4de4;
const SOUND_GENERIC_UP: u32 = 0x0108_4dd4;
const SOUND_GENERIC_DOWN: u32 = 0x0108_4dc0;
/// The ghost flag of the process's flag word.
const GHOST_FLAG: u32 = 0x1000_0000;

/// The actor's process (its word +0x68, read in place where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The actor's process through `008d8520`.
fn process(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// A float's bits pushed through `FLD`/`FSTP` (a signalling NaN quieted).
fn pushed(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

/// A list node's item (`006815c0` gives the node, its word +0 the item).
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

/// A list node's next (`00726070`, its word +4).
fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The cell `cell` is loaded (`004511e0` on the `TES` singleton).
fn cell_loaded(e: &mut Engine, cell: u32) -> bool {
    let tes = e.mem.u32(TES);
    typed_call!(
        cell_refs::FAMILY,
        0x0045_11e0,
        cell_refs::attach::is_cell_loaded(e, tes, cell, 0)
    )
}

/// A game setting's float as `FLD dword` of what `00403e20` finds loads it, as its bits.
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    x87_quiet_bits(e.mem.u32(value))
}

/// The parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

/// The animation's scene graph update (`00493bd0`).
fn update_scene_graph(e: &mut Engine, anim: u32) {
    typed_call!(
        animation::FAMILY,
        0x0049_3bd0,
        animation::queued::update_scene_graph_no_controller(e, Ptr::new(anim))
    );
}

// ---- The word +0x80 of the slot-0x428 object, the cached floats ---------------------------------

// Typed from 008ac810
/// The word +0x80 (`004fb070`) of the object the actor's slot 0x428 answers; 0 without one.
pub fn slot_428_word(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.vcall(this.addr(), 0x428, &args![]).u32();
    if object == 0 {
        0
    } else {
        e.call(0x004f_b070, &args![object]).u32()
    }
}

// Typed from 008ac850
/// Stores `value` as the word +0x80 ([`set_word_80`]) of the object the actor's slot 0x428
/// answers, when there is one (`thiscall`, `RET 4`).
pub fn set_slot_428_word(e: &mut Engine, this: Ptr, value: u32) {
    let object = e.vcall(this.addr(), 0x428, &args![]).u32();
    if object != 0 {
        typed_call!(FAMILY, 0x008a_c890, set_word_80(e, Ptr::new(object), value));
    }
}

// Typed from 008ac890
/// Stores `value` in the word +0x80 (`thiscall`, `RET 4`).
pub fn set_word_80(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x80), value);
}

// Typed from 008ac8b0
/// The actor's height, a method of its second base at +0xa8 (`this`; the actor is `this - 0xa8`):
/// without a value from the actor's slot 0x390, the z of the slot-0x1dc point less the z of the
/// slot-0x1d8 point, times 0.75; with one, the player's `0070c3b0` times the actor's scale
/// (`00567400`). Each is the x87 step at the running thread's precision, stored as a float. The
/// height is also stored in the process's cached values ([`set_cached_float_2c`]) when the process
/// has them ([`movement::word_2c_set`]).
pub fn second_base_height(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr().wrapping_sub(0xa8);
    let kept = if e.vcall(actor, 0x390, &args![]).u32() == 0 {
        let difference = e.with_stack(0x20, |e, buffer| {
            let upper = e.vcall(actor, 0x1dc, &args![buffer.addr()]).u32();
            let lower = e
                .vcall(actor, 0x1d8, &args![buffer.addr().wrapping_add(0x10)])
                .u32();
            x87_sub(
                x87_load32(e.mem.u32(upper.wrapping_add(8))),
                x87_m32(e.mem.u32(lower.wrapping_add(8))),
            )
        });
        x87_store32(x87_mul(difference, double_at(e, HEIGHT_FACTOR)))
    } else {
        let player = e.mem.u32(PLAYER);
        let player_value = e.call(0x0070_c3b0, &args![player]).f64();
        let scale = e.call(0x0056_7400, &args![actor]).f64();
        x87_store32(x87_mul(scale, player_value))
    };
    let process = process_of(e, actor);
    if process != 0
        && typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        )
    {
        let value = pushed(kept);
        typed_call!(
            FAMILY,
            0x008a_c990,
            set_cached_float_2c(e, Ptr::new(process), value)
        );
    }
    pushed(kept)
}

// Typed from 008ac990
/// Stores `value` (`FLD`/`FSTP`) in the float +0x2c of the process's cached values (its object at
/// +0x2c) and marks them changed (`008848c0` with 0x200), when the process has them (`thiscall`,
/// `RET 4`).
pub fn set_cached_float_2c(e: &mut Engine, this: Ptr, value: f32) {
    let object = e.mem.u32(this.addr().wrapping_add(0x2c));
    if object != 0 {
        e.mem
            .set_u32(object.wrapping_add(0x2c), x87_quiet_bits(value.to_bits()));
        typed_call!(
            FAMILY,
            0x0088_48c0,
            actor_core_packages::set_cached_flags(e, Ptr::new(object), 0x200u32)
        );
    }
}

// Typed from 008ac9d0
/// The value `00645380` gives the actor's weapon, a method of its second base at +0xa8 (`this`; the
/// actor is `this - 0xa8`): the weapon is the process's current item (its slot 0x148) when the
/// actor has a process whose level (`0045cd60`) is at most 1 (signed), else the inventory's worn
/// item of slot 5 (`004bf220`, `004c8c10`), released again (`004459e0`). The item's health
/// (`004bcdb0` over 100.0, the x87 quotient stored as a float; 1.0 without an item) and its form
/// (`0044ddc0`) go with the actor's base at `this - 4` (0 for a null actor). The value is also
/// stored in the process's cached values ([`set_cached_float_10`]) when the process has them.
pub fn worn_weapon_value(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr().wrapping_sub(0xa8);
    let mut form = 0u32;
    let mut health = 1.0f32.to_bits();
    let mut item = 0u32;
    let held = process(e, actor) != 0 && {
        let level_of = process(e, actor);
        (typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, level_of)) as i32) <= 1
    };
    if held {
        let process = process(e, actor);
        item = e.vcall(process, 0x148, &args![]).u32();
        if item != 0 {
            form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let item_health = e.call(0x004b_cdb0, &args![item, 1u32]).f64();
            health = x87_store32(x87_div(item_health, double_at(e, ITEM_HEALTH_DIVISOR)));
        }
    } else {
        let changes = e.call(0x004b_f220, &args![actor]).u32();
        let worn = e.call(0x004c_8c10, &args![changes, 5u32, 0u32]).u32();
        if worn != 0 {
            form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn));
            let item_health = e.call(0x004b_cdb0, &args![worn, 1u32]).f64();
            health = x87_store32(x87_div(item_health, double_at(e, ITEM_HEALTH_DIVISOR)));
            e.call(0x0044_59e0, &args![worn, 1u32]);
        }
    }
    let base = if actor == 0 {
        0
    } else {
        this.addr().wrapping_sub(4)
    };
    let value = e
        .call(
            0x0064_5380,
            &args![
                base,
                form,
                pushed(health),
                0u32,
                item,
                0u32,
                0u32,
                0xffff_ffffu32,
                0.0f32,
                0.0f32,
                0u32,
                0u32,
                0u32
            ],
        )
        .f64();
    let kept = x87_store32(value);
    let process = process_of(e, actor);
    if process != 0
        && typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        )
    {
        let value = pushed(kept);
        typed_call!(
            FAMILY,
            0x008a_cb70,
            set_cached_float_10(e, Ptr::new(process), value)
        );
    }
    pushed(kept)
}

// Typed from 008acb70
/// Stores `value` (`FLD`/`FSTP`) in the float +0x10 of the process's cached values (its object at
/// +0x2c) and marks them changed (`008848c0` with 8), when the process has them (`thiscall`,
/// `RET 4`).
pub fn set_cached_float_10(e: &mut Engine, this: Ptr, value: f32) {
    let object = e.mem.u32(this.addr().wrapping_add(0x2c));
    if object != 0 {
        e.mem
            .set_u32(object.wrapping_add(0x10), x87_quiet_bits(value.to_bits()));
        typed_call!(
            FAMILY,
            0x0088_48c0,
            actor_core_packages::set_cached_flags(e, Ptr::new(object), 8u32)
        );
    }
}

// Typed from 008acba0
/// Clears the cached flag 8 of the actor's process ([`actor_steps::clear_process_cached_flags`])
/// when it has a process with cached values.
pub fn clear_cached_flag_8(e: &mut Engine, this: Ptr) {
    let process = process_of(e, this.addr());
    if process != 0
        && typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process))
        )
    {
        let process = Ptr::new(process_of(e, this.addr()));
        typed_call!(
            FAMILY,
            0x0088_4940,
            actor_steps::clear_process_cached_flags(e, process, 8)
        );
    }
}

// ---- The combat strength, the life states and the ghost flag ------------------------------------

// Typed from 008acbe0
/// `Actor::CalculateCombatStrength` (Xbox PDB; `thiscall`, `RET 4`): `damage` (the actor's
/// `008be600` when it is below 0.0, not a NaN) times the factor: the actor value 0x10 (the owner's
/// slot 8, as a float) over 1.0 less the smaller (`0040ebd0`) of the slot-0x440 value over 30.0 and
/// 0.99. Each step is the x87 one at the running thread's precision, stored as a float.
pub fn combat_strength(e: &mut Engine, this: Ptr, damage: f32) -> f32 {
    let actor = this.addr();
    let mut damage = damage.to_bits();
    // `FCOMP` with 0.0, `TEST AH, 5`, `JP`: only a value below 0.0 asks for the weapon's damage.
    if x87_load32(damage) < double_at(e, ZERO_DOUBLE) {
        damage = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x008b_e600,
            actor_p6b::weapon_dps(e, Ptr::new(actor))
        )));
    }
    let level = e
        .vcall(actor.wrapping_add(VALUE_OWNER), 8, &args![0x10u32])
        .i32();
    let value = x87_store32(f64::from(level));
    let slot_value = e.vcall(actor, 0x440, &args![]).f64();
    let ratio = x87_store32(x87_div(slot_value, double_at(e, THIRTY)));
    let cap = pushed(e.mem.u32(STRENGTH_CAP));
    let smaller = typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, pushed(ratio), cap)
    );
    let smaller = x87_store32(f64::from(smaller));
    let factor = x87_store32(x87_div(x87_m32(value), x87_sub(1.0, x87_load32(smaller))));
    let strength = x87_store32(x87_mul(x87_load32(damage), x87_m32(factor)));
    pushed(strength)
}

// Typed from 008acc80
/// Refreshes the actor after a life-state change, when it has a 3D (`0043fcd0`): the 3D's
/// `00c9bdf0` with 1.0, the face animation data's ([`face_animation_data`]) slot 0xd8 with 0, 0,
/// `008b0b00` with 1, the character controller ([`mobile_object::char_controller`]) put in the havok
/// world of the actor's cell (`00c70c90`, `004543c0`) when the actor is in one, the ragdoll
/// controller's `00c7a8d0`, the scene graph update of the actor's animation (its slot 0x1e4) and,
/// for the player, of the player's animation (`00950a60` with `004eaf60`). Then by the critical
/// stage: 1 passes the actor's 3D node (slot 0x1d0) to `00c80700`; 2 calls the actor's slot 0x1c4,
/// does that and clears the 3D's culled flag (`00450f90`); 4 calls the slot 0x1c4 and clears it.
pub fn refresh_after_life_state(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let object = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, Ptr::new(actor))
    )
    .addr();
    if object == 0 {
        return;
    }
    e.call(0x00c9_bdf0, &args![object, 1.0f32]);
    let face = typed_call!(FAMILY, 0x008a_dcb0, face_animation_data(e, Ptr::new(actor)));
    if face != 0 {
        e.vcall(face, 0xd8, &args![0u32, 0u32]);
    }
    typed_call!(
        FAMILY,
        0x008b_0b00,
        actor_reactions::reload_targets(e, Ptr::new(actor), 1u8)
    );
    let controller = typed_call!(
        FAMILY,
        0x0093_06d0,
        mobile_object::char_controller(e, Ptr::new(actor))
    );
    if controller != 0 && parent_cell(e, actor) != 0 {
        let cell = parent_cell(e, actor);
        let world = typed_call!(
            game_update::FAMILY,
            0x0045_43c0,
            game_update::cell_frame::cell_havok_world(e, cell)
        );
        e.call(0x00c7_0c90, &args![controller, world]);
    }
    let ragdoll = e.mem.u32(actor.wrapping_add(RAGDOLL));
    if ragdoll != 0 {
        e.call(0x00c7_a8d0, &args![ragdoll]);
    }
    let anim = e.vcall(actor, 0x1e4, &args![]).u32();
    if anim != 0 {
        update_scene_graph(e, anim);
        if actor == e.mem.u32(PLAYER) {
            let player = e.mem.u32(PLAYER);
            let third = typed_call!(
                game_update::FAMILY,
                0x004e_af60,
                game_update::readers::third_person(e, player)
            );
            let player = e.mem.u32(PLAYER);
            let player_anim = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, player, third)
            );
            update_scene_graph(e, player_anim);
        }
    }
    match e.mem.u32(actor.wrapping_add(CRITICAL_STAGE)) {
        1 => {
            let node = e.vcall(actor, 0x1d0, &args![]).u32();
            e.call(0x00c8_0700, &args![node]);
        }
        2 => {
            e.vcall(actor, 0x1c4, &args![]);
            let node = e.vcall(actor, 0x1d0, &args![]).u32();
            e.call(0x00c8_0700, &args![node]);
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(object), 0)
            );
        }
        4 => {
            e.vcall(actor, 0x1c4, &args![]);
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(object), 0)
            );
        }
        _ => {}
    }
}

/// The life state of the actor (`004f8960`).
fn life_state(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, Ptr::new(actor))
    )
}

// Typed from 008ace10
/// With `set`, `Actor::SetLifeState(3)`; without it, `SetLifeState(0)` when the life state
/// (`004f8960`) is 3 (`thiscall`, `RET 4`).
pub fn set_life_state_3(e: &mut Engine, this: Ptr, set: bool) {
    let actor = this.addr();
    if set {
        e.call(SET_LIFE_STATE, &args![actor, 3u32]);
    } else if life_state(e, actor) == 3 {
        e.call(SET_LIFE_STATE, &args![actor, 0u32]);
    }
}

// Typed from 008ace50
/// With `set`, `Actor::SetLifeState(5)` and `00884c60`; without it, `SetLifeState(0)` when the life
/// state (`004f8960`) is 5 (`thiscall`, `RET 4`).
pub fn set_life_state_5(e: &mut Engine, this: Ptr, set: bool) {
    let actor = this.addr();
    if set {
        e.call(SET_LIFE_STATE, &args![actor, 5u32]);
        typed_call!(
            FAMILY,
            0x0088_4c60,
            actor_p2_speed::stop_moving(e, Ptr::new(actor))
        );
    } else if life_state(e, actor) == 5 {
        e.call(SET_LIFE_STATE, &args![actor, 0u32]);
    }
}

// Typed from 008ace90
/// Whether the actor is a ghost (`AL`): the ghost flag 0x10000000 of its process's flag word
/// ([`actor_update::process_flag`]) when it has a process, else its extra data's (`00418a80`).
pub fn is_ghost(e: &mut Engine, this: Ptr) -> u8 {
    let actor = this.addr();
    let process = process_of(e, actor);
    if process != 0 {
        u8::from(typed_call!(
            FAMILY,
            0x008a_ced0,
            actor_update::process_flag(e, Ptr::new(process), GHOST_FLAG)
        ))
    } else {
        let list = e.call(GET_EXTRA_LIST, &args![actor]).u32();
        u8::from(typed_call!(
            extra_data::FAMILY,
            0x0041_8a80,
            extra_data::access::is_ghost(e, list)
        ))
    }
}

// Typed from 008acf10
/// `Actor::SetGhost` (Xbox PDB; `thiscall`, `RET 4`): the extra data's ghost state
/// (`0041a960`), the ghost flag of the process's flag word ([`set_process_flag`]) when the actor
/// has a process, then the actor's slot 0x48 with 0x80000000.
pub fn set_ghost(e: &mut Engine, this: Ptr, ghost: u8) {
    let actor = this.addr();
    let list = e.call(GET_EXTRA_LIST, &args![actor]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_a960,
        extra_data::setters::set_ghost(e, list, ghost != 0)
    );
    let process = process_of(e, actor);
    if process != 0 {
        typed_call!(
            FAMILY,
            0x008a_cf70,
            set_process_flag(e, Ptr::new(process), GHOST_FLAG, ghost)
        );
    }
    e.vcall(actor, 0x48, &args![0x8000_0000u32]);
}

// Typed from 008acf70
/// The bits of `mask` set (`set` not 0) or cleared ([`set_flag_bits_44`]) in the flag word of the
/// process's cached values (its object at +0x2c), when it has them (`thiscall`, `RET 8`).
pub fn set_process_flag(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    let object = e.mem.u32(this.addr().wrapping_add(0x2c));
    if object != 0 {
        typed_call!(
            FAMILY,
            0x008a_cfa0,
            set_flag_bits_44(e, Ptr::new(object), mask, set)
        );
    }
}

// Typed from 008acfa0
/// The bits of `mask` set (`set` not 0) or cleared in the word +0x44 (`thiscall`, `RET 8`).
pub fn set_flag_bits_44(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    let at = this.addr().wrapping_add(0x44);
    let flags = e.mem.u32(at);
    e.mem.set_u32(
        at,
        if set != 0 {
            flags | mask
        } else {
            !mask & flags
        },
    );
}

// ---- The collision sound and the moves ----------------------------------------------------------

// Typed from 008acff0
/// The collision sound of the actor hitting something (`thiscall`, `RET 0x18`). With no `index`
/// and a `hit` with a 3D (its slot 0x1d0), `index` and `kind` come from the 3D's collision object
/// (`004b5260`, `006fa820`, `004ae6a0`, `006205a0`) when it has one. The sound's record (`006240d0`,
/// a local) holds the position's words, 100.0, 0.5, the byte 0x24, `kind`'s byte, the actor plus
/// `index`, 0 and `index`. With the form of the process's current item (its slot 0x148,
/// `0044ddc0`; its `00446390`, -1 without one): a `hit` whose slot 0x100 answers gets `00837520`
/// with `hit` and ends there; otherwise the actor itself does unless `kind` is 6, and
/// `ImpactMixer::PlayCollisionSound` (`00837550`) plays the record.
#[allow(clippy::too_many_arguments)]
pub fn play_collision_sound(
    e: &mut Engine,
    this: Ptr,
    position_x: u32,
    position_y: u32,
    position_z: u32,
    hit: Ptr,
    index: u32,
    kind: u32,
) {
    let actor = this.addr();
    let hit = hit.addr();
    let mut index = index;
    let mut kind = kind;
    if index == 0 && hit != 0 && e.vcall(hit, 0x1d0, &args![]).u32() != 0 {
        let node = e.vcall(hit, 0x1d0, &args![]).u32();
        let object = e.call(0x004b_5260, &args![node]).u32();
        if object != 0 {
            index = typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, Ptr::new(object))
            );
            let shape = e.call(0x004a_e6a0, &args![index]).u32();
            kind = e.call(0x0062_05a0, &args![shape]).u32();
        }
    }
    e.with_stack(0x28, |e, record| {
        let at = record.addr();
        e.call(0x0062_40d0, &args![at]);
        let half = x87_quiet_bits(e.mem.u32(COLLISION_HALF));
        e.mem.set_u32(at.wrapping_add(0x10), half);
        e.mem.set_u32(at.wrapping_add(0x1c), 0);
        e.mem.set_u32(at.wrapping_add(0x20), index);
        e.mem.set_u8(at.wrapping_add(0x14), 0x24);
        e.mem.set_u8(at.wrapping_add(0x15), kind.to_le_bytes()[0]);
        e.mem.set_u32(at, position_x);
        e.mem.set_u32(at.wrapping_add(4), position_y);
        e.mem.set_u32(at.wrapping_add(8), position_z);
        let loudness = x87_quiet_bits(e.mem.u32(COLLISION_LOUDNESS));
        e.mem.set_u32(at.wrapping_add(0xc), loudness);
        e.mem
            .set_u32(at.wrapping_add(0x18), actor.wrapping_add(index));
        let held = if process(e, actor) != 0 {
            let process = process(e, actor);
            e.vcall(process, 0x148, &args![]).u32()
        } else {
            0
        };
        let form = if held == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
        };
        if hit != 0 && e.vcall(hit, 0x100, &args![]).bool() {
            let value = if form == 0 {
                0xffff_ffff
            } else {
                e.call(0x0044_6390, &args![form]).u32()
            };
            e.call(
                0x0083_7520,
                &args![
                    actor,
                    0.0f32,
                    0.0f32,
                    hit,
                    value,
                    0xffff_ffffu32,
                    0xffff_ffffu32,
                    0u32,
                    0u32
                ],
            );
            return;
        }
        if kind != 6 {
            let value = if form == 0 {
                0xffff_ffff
            } else {
                e.call(0x0044_6390, &args![form]).u32()
            };
            e.call(
                0x0083_7520,
                &args![
                    actor,
                    0.0f32,
                    0.0f32,
                    actor,
                    value,
                    0xffff_ffffu32,
                    0xffff_ffffu32,
                    1u32,
                    0u32
                ],
            );
        }
        e.call(0x0083_7550, &args![at]);
    });
}

/// Copies three words.
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The furniture step of [`move_group`]: the actor gets off the furniture its process uses (the
/// marker's `00568020`, the animation's `004974a0`, the process's slot 0x4c0), turned to the
/// marker's heading (`005099c0`, negated) plus pi, the marker reset (`00c54550`, `00568ab0`,
/// `0098ddd0`, the process's slot 0x540) and `00931fb0`.
fn leave_furniture(e: &mut Engine, actor: u32, process: u32) {
    let marker_id = e.vcall(process, 0x4c4, &args![]).u32();
    let furniture = e.vcall(process, 0x4c8, &args![]).u32();
    e.call(0x0056_8020, &args![furniture, marker_id, 0u32]);
    let anim = typed_call!(
        FAMILY,
        0x008b_70d0,
        actor_frame::actor_animation(e, Ptr::new(actor))
    );
    e.call(0x0049_74a0, &args![anim]);
    let furniture = e.vcall(process, 0x4c8, &args![]).u32();
    e.vcall(process, 0x4c0, &args![actor, 0u32, furniture, 0x7fu32]);
    let marker = e.vcall(process, 0x4d4, &args![]).u32();
    let marker_index = e.call(0x0050_94b0, &args![marker]).u32();
    let furniture = e.vcall(process, 0x4c8, &args![]).u32();
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, furniture));
    let heading = e.call(0x0050_99c0, &args![form, marker_index]).f64();
    typed_call!(
        FAMILY,
        0x0093_1d30,
        mobile_object::turn_by(
            e,
            Ptr::new(actor),
            word_as(f32::from_bits(x87_store32(-heading)))
        )
    );
    let turned = e.vcall(actor, 0x2bc, &args![0u32]).f64();
    let turned = x87_store32(x87_add(turned, double_at(e, PI_AS_FLOAT)));
    e.vcall(actor, 0x2c4, &args![pushed(turned)]);
    let marker = e.vcall(process, 0x4d4, &args![]).u32();
    e.call(0x00c5_4550, &args![marker, 0.0f32]);
    let marker = e.vcall(process, 0x4d4, &args![]).u32();
    e.call(0x0056_8ab0, &args![marker, 0u32]);
    let marker = e.vcall(process, 0x4d4, &args![]).u32();
    e.call(0x0098_ddd0, &args![marker, ZERO_POINT]);
    let marker = e.vcall(process, 0x4d4, &args![]).u32();
    e.vcall(process, 0x540, &args![0u32, 0x7fu32, marker]);
    typed_call!(
        FAMILY,
        0x0093_1fb0,
        mobile_object::set_chase_bip(e, Ptr::new(actor), 0u8)
    );
}

/// The pathing step of [`move_group`] for an actor that is not the leader, in a loaded cell: the
/// point `travelled` along the direction from the position (`0045bb20`, `00439e90`), a pathing
/// request from the leader to it (`006e2420`, `006e29f0`, `006e2b50`, `006dce10`, `006d1bc0`,
/// `004ff7e0`, [`set_byte_9b`]) solved (`006d0900`) and walked `travelled` along (`006e7e70`); the
/// point found is the new position. The frame's places are [`move_group`]'s.
fn path_to_spot(e: &mut Engine, base: u32, leader: u32, travelled: u32) {
    let pos = base;
    let direction = base.wrapping_add(0x10);
    let out = base.wrapping_add(0x40);
    let target = base.wrapping_add(0x50);
    let solution = base.wrapping_add(0x60);
    let request = base.wrapping_add(0xb0);
    let location = base.wrapping_add(0x170);
    let found_a = base.wrapping_add(0x1b0);
    let found_b = base.wrapping_add(0x1c0);
    let scaled = typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, Ptr::new(direction), Ptr::new(out), pushed(travelled))
    )
    .addr();
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(e, Ptr::new(pos), Ptr::new(target), Ptr::new(scaled))
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_7650,
        pathing::search::cache_new(e, Ptr::new(solution))
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_2420,
        pathing::requests::request_construct(e, Ptr::new(request))
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_29f0,
        pathing::requests::fill_from_actor(e, Ptr::new(request), leader)
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_2b50,
        pathing::requests::set_cant_open_doors(e, Ptr::new(request), 1u8)
    );
    let made = e.call(0x006d_ce10, &args![location, target, leader]).u32();
    typed_call!(
        pathing::FAMILY,
        0x006d_1bc0,
        pathing::pathfind_accessors::set_embedded_location(e, Ptr::new(request), Ptr::new(made))
    );
    e.call(0x004f_f7e0, &args![location]);
    typed_call!(FAMILY, 0x008a_d8f0, set_byte_9b(e, Ptr::new(request), 1));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, found_b));
    if typed_call!(
        pathing::FAMILY,
        0x006d_0900,
        pathing::pathfind_solvers_a::solve_request(e, Ptr::new(request), Ptr::new(solution))
    ) && typed_call!(
        pathing::FAMILY,
        0x006e_7e70,
        pathing::solution::walk(
            e,
            Ptr::new(solution),
            0.0f32,
            pushed(travelled),
            true,
            Ptr::new(found_a),
            Ptr::new(found_b)
        )
    ) {
        copy_point(e, found_b, pos);
    }
    typed_call!(
        pathing::FAMILY,
        0x006e_2620,
        pathing::requests::request_dtor(e, Ptr::new(request))
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_7720,
        pathing::solution::destructor(e, Ptr::new(solution))
    );
}

// Typed from 008ad1c0
/// Moves the actor and the actors that follow it (each actor's followers, `00422700` of its extra
/// data, transitively, those with a process and not yet listed) to `position` in `cell` of
/// `world_space`, one after the other back along `angle` (`thiscall`, `RET 0x18`). The distance
/// walked grows by each actor's radius (`008be1b0`) and, with `spaced`, the setting `011cd65c`.
/// Skipped: an actor whose slot 0x22c answers, that is disabled (`00440da0`) or `008a6210`, all
/// while the player's byte +0x204 is set, a visible one (its 3D and `008b0190` with 7) that is not
/// the leader or the player unless `forced` or the player sleeps or rests, one without a process,
/// and one JIP LN NVSE's TeleportWithPC seam (`0x8AD471`) tells to wait, or, without an answer
/// there, a waiting one (`00566950` and its `"Waiting"` value 1.0, `008c1740`). Each actor gets off
/// its furniture, an actor that is not the leader finds a reachable spot in a loaded cell, is
/// placed (`0087b650` and `0087b190` on the task queue when the thread is special, else its slot
/// 0x2a8), located (`00575830`), given its movement range (`005757d0`, `00575770`) and moved to the
/// new space (`00573800`); a follower is stopped (`008b3ad0`, its slot 0x434, `00881680`, the
/// process's slot 0x28).
#[allow(clippy::too_many_arguments)]
pub fn move_group(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    angle: f32,
    cell: u32,
    world_space: u32,
    spaced: bool,
    forced: bool,
) {
    let leader = this.addr();
    let angle = angle.to_bits();
    e.with_stack(0x220, |e, frame| {
        let base = frame.addr();
        let pos = base;
        let direction = base.wrapping_add(0x10);
        let list = base.wrapping_add(0x20);
        let leader_word = base.wrapping_add(0x30);
        let reference_word = base.wrapping_add(0x34);
        copy_point(e, position.addr(), pos);
        let sine = e.call(0x004e_4470, &args![pushed(angle)]).f64();
        let first = x87_store32(-sine);
        let cosine = e.call(0x004e_44b0, &args![pushed(angle)]).f64();
        let second = x87_store32(-cosine);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, direction, second, first, 0u32)
        );
        let mut travelled = 0u32;
        e.call(0x0096_a2d0, &args![list]);
        e.mem.set_u32(leader_word, leader);
        e.call(0x005a_e3d0, &args![list, leader_word]);
        let mut node = list;
        while node != 0 {
            let item = list_item(e, node);
            let extra_list = e.call(GET_EXTRA_LIST, &args![item]).u32();
            let followers = typed_call!(
                dispatch::FAMILY,
                0x0042_2700,
                dispatch::extra::followers(e, Ptr::new(extra_list))
            )
            .addr();
            if followers != 0 {
                let mut inner = e.mem.u32(followers.wrapping_add(0xc));
                while inner != 0 {
                    let follower = list_item(e, inner);
                    e.mem.set_u32(reference_word, follower);
                    if follower != 0
                        && process(e, follower) != 0
                        && !e.call(0x005f_65d0, &args![list, reference_word]).bool()
                    {
                        e.call(0x0090_5820, &args![node, reference_word]);
                    }
                    inner = list_next(e, inner);
                }
            }
            node = list_next(e, node);
        }
        let sleeping = forced || {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                FAMILY,
                0x0094_df60,
                movement::is_sleeping_or_resting(e, Ptr::new(player))
            )
        };
        let spacing = if spaced {
            setting_bits(e, SETTING_FOLLOWER_SPACING)
        } else {
            0
        };
        let mut node = list;
        while node != 0 {
            let actor = list_item(e, node);
            if e.vcall(actor, 0x22c, &args![0u32]).bool()
                || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
                || typed_call!(
                    FAMILY,
                    0x008a_6210,
                    actor_alert::is_waiting(e, Ptr::new(actor))
                )
                || e.mem.u8(e.mem.u32(PLAYER).wrapping_add(0x204)) != 0
            {
                node = list_next(e, node);
                continue;
            }
            if !sleeping
                && actor != leader
                && actor != e.mem.u32(PLAYER)
                && e.vcall(actor, 0x1d0, &args![]).u32() != 0
                && typed_call!(
                    FAMILY,
                    0x008b_0190,
                    actor_reactions::is_visible(e, Ptr::new(actor), 7u32)
                )
            {
                node = list_next(e, node);
                continue;
            }
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, base.wrapping_add(0x38))
            );
            let actor_process = process(e, actor);
            if actor_process == 0 {
                node = list_next(e, node);
                continue;
            }
            let told = if e.hook_users(Hook::TeleportWithPC) != 0 {
                e.site(0x008a_d471, &[actor])
            } else {
                None
            };
            let stays = match told {
                Some(answer) => answer != 0,
                None => {
                    typed_call!(
                        FAMILY,
                        0x0056_6950,
                        movement::force_next_update(e, Ptr::new(actor))
                    ) != 0
                        && typed_call!(
                            FAMILY,
                            0x008c_1740,
                            actor_p7::script_variable(e, Ptr::new(actor), WAITING)
                        ) == double_at(e, ONE_DOUBLE)
                }
            };
            if stays {
                node = list_next(e, node);
                continue;
            }
            if e.vcall(actor_process, 0x4bc, &args![]).u32() != 0 {
                leave_furniture(e, actor, actor_process);
            }
            let radius = x87_store32(f64::from(typed_call!(
                FAMILY,
                0x008b_e1b0,
                actor_p6b::radius(e, Ptr::new(actor))
            )));
            if actor != leader {
                travelled = x87_store32(x87_add(
                    x87_add(x87_load32(spacing), x87_m32(radius)),
                    x87_m32(travelled),
                ));
                if cell != 0 && cell_loaded(e, cell) {
                    path_to_spot(e, base, leader, travelled);
                }
            }
            if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
                let queue = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
                e.call(0x0087_b650, &args![queue, actor, pos]);
                let queue = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
                e.call(0x0087_b190, &args![queue, actor]);
            } else {
                e.vcall(actor, 0x2a8, &args![pos]);
            }
            e.call(0x0057_5830, &args![actor, pos]);
            travelled = x87_store32(x87_add(x87_load32(travelled), x87_m32(radius)));
            if cell != 0 && cell_loaded(e, cell) {
                e.call(0x0057_57d0, &args![actor, pushed(angle)]);
                e.call(0x0057_5770, &args![actor, 0.0f32]);
            } else {
                let largest = pushed(e.mem.u32(FLOAT_MAX));
                e.call(0x0057_5770, &args![actor, largest]);
            }
            e.call(0x0057_3800, &args![actor, cell, world_space]);
            if actor != leader {
                let follower_process = process(e, actor);
                typed_call!(
                    FAMILY,
                    0x008b_3ad0,
                    actor_pathing::force_stop_moving(e, Ptr::new(actor))
                );
                e.vcall(actor, 0x434, &args![0u32]);
                typed_call!(
                    FAMILY,
                    0x0088_1680,
                    actor_core_packages::end_interrupt_package(e, Ptr::new(actor), false)
                );
                if follower_process != 0 {
                    e.vcall(follower_process, 0x28, &args![]);
                }
            }
            node = list_next(e, node);
        }
        e.call(0x0046_ffb0, &args![list]);
    });
}

// Typed from 008ad8f0
/// Stores the byte `value` at +0x9b (`thiscall`, `RET 4`).
pub fn set_byte_9b(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x9b), value);
}

// Typed from 008ad910
/// [`move_group`] of the actor to `reference`'s place (`thiscall`, `RET 0xc`): its world space
/// (`00575d70`), its parent cell (`008d6f30`), its rotation about z (the float +8 of its angles,
/// `00430830`) and the position its slot 0x1f4 answers.
pub fn move_group_to(e: &mut Engine, this: Ptr, reference: Ptr, spaced: bool, forced: bool) {
    let reference = reference.addr();
    let world_space = e.call(0x0057_5d70, &args![reference]).u32();
    let cell = parent_cell(e, reference);
    let angles = typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, reference)
    );
    let angle = pushed(e.mem.u32(angles.wrapping_add(8)));
    let position = e.vcall(reference, 0x1f4, &args![]).u32();
    typed_call!(
        FAMILY,
        0x008a_d1c0,
        move_group(
            e,
            this,
            Ptr::new(position),
            angle,
            cell,
            world_space,
            spaced,
            forced
        )
    );
}

// ---- The search package, the process's slots, the face data and the pick-up sound --------------

// Typed from 008ad970
/// Gives the actor a new search package (`thiscall`, `RET 0x14`): a `SearchPackage` (`009f66b0` on
/// 0x1a4 bytes, with the place, `reference` and `flag`) of type 0x1e (`00670fc0`), `00826b40` and
/// `00826b90` with 0; a `PackageLocation` (`0067f030` on 0xc bytes) of the actor (`0067f3c0`)
/// handed to the package (`00671d30`) and deleted (`00670b30` with 1); the flag 0x2000
/// (`0067a4a0`); a `PackageTarget` (`0067ff70` on 0x10 bytes, `00672fc0`); `00984f60` with 0x21;
/// the target's type 0, its reference and its count (`00403550`), the setting `011cda7c` truncated
/// (`_ftol2`). The process's slots 0xec, 0x28 and 0xdc, the actor's slot 0x2f4 with the package; a
/// place that is not the zero point (`00439090`) is the package's ([`set_point_94`]), and with
/// `flag` the process's slot 0x288 gets the actor.
pub fn start_search_package(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    place_x: u32,
    place_y: u32,
    place_z: u32,
    flag: bool,
) {
    let actor = this.addr();
    let memory = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x1a4)).addr();
    let package = if memory == 0 {
        0
    } else {
        e.call(
            0x009f_66b0,
            &args![
                memory,
                place_x,
                place_y,
                place_z,
                reference,
                u32::from(flag)
            ],
        )
        .u32()
    };
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, package, 0x1e)
    );
    e.call(0x0082_6b40, &args![package, 0u32]);
    e.call(0x0082_6b90, &args![package, 0u32]);
    let memory = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xc)).addr();
    let location = if memory == 0 {
        0
    } else {
        e.call(0x0067_f030, &args![memory]).u32()
    };
    e.call(0x0067_f3c0, &args![location, actor]);
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    typed_call!(
        forms::FAMILY,
        0x0067_a4a0,
        forms::package_flags::set_pack_flag_2000(e, package, 1)
    );
    let memory = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x10)).addr();
    let target = if memory == 0 {
        0
    } else {
        typed_call!(
            forms::FAMILY,
            0x0067_ff70,
            forms::package_target::construct(e, memory)
        )
    };
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, package, target)
    );
    e.call(0x0098_4f60, &args![package, 0x21u32]);
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, package_target, 0)
    );
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, package_target, reference)
    );
    let distance = x87_load32(setting_bits(e, SETTING_SEARCH_DISTANCE));
    let count = crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, distance)
    ));
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    e.call(0x0040_3550, &args![package_target, count]);
    let actor_process = process(e, actor);
    e.vcall(actor_process, 0xec, &args![]);
    let actor_process = process(e, actor);
    e.vcall(actor_process, 0x28, &args![]);
    let actor_process = process(e, actor);
    e.vcall(actor_process, 0xdc, &args![]);
    e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
    let different = e.with_stack(12, |e, place| {
        let at = place.addr();
        e.mem.set_u32(at, place_x);
        e.mem.set_u32(at.wrapping_add(4), place_y);
        e.mem.set_u32(at.wrapping_add(8), place_z);
        e.call(0x0043_9090, &args![at, ZERO_POINT]).bool()
    });
    if different {
        typed_call!(
            FAMILY,
            0x008a_dc20,
            set_point_94(e, Ptr::new(package), place_x, place_y, place_z)
        );
    }
    if flag {
        let actor_process = process(e, actor);
        e.vcall(actor_process, 0x288, &args![actor, 1u32]);
    }
}

// Typed from 008adc20
/// Stores the three words of a point at +0x94 (`thiscall`, `RET 0xc`).
pub fn set_point_94(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    let at = this.addr().wrapping_add(0x94);
    e.mem.set_u32(at, x);
    e.mem.set_u32(at.wrapping_add(4), y);
    e.mem.set_u32(at.wrapping_add(8), z);
}

// Typed from 008adc50
/// When the actor has a process (`008d8520`): its slot 0x160 with 0, 0, 0, then its slot 0x168
/// with 0.
pub fn process_slots_160_168(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process(e, actor) != 0 {
        let actor_process = process(e, actor);
        e.vcall(actor_process, 0x160, &args![0u32, 0u32, 0u32]);
        let actor_process = process(e, actor);
        e.vcall(actor_process, 0x168, &args![0u32]);
    }
}

// Typed from 008adcb0
/// `Actor::GetFaceAnimationData` (Xbox PDB): the process's slot 0x144 with the actor, 0 without a
/// process.
pub fn face_animation_data(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        0
    } else {
        let actor_process = process_of(e, actor);
        e.vcall(actor_process, 0x144, &args![actor]).u32()
    }
}

// Typed from 008adcf0
/// `Actor::GetPickUpSoundName` (Xbox PDB; `thiscall`, `RET 0xc`, `this` unread): the name of the
/// sound for picking `item` up (`up` not 0) or putting it down; 0 without an item. An item with a
/// `BGSPickupPutdownSounds` part (`__RTDynamicCast`) and no `flag` names its pickup sound (its word
/// +4) or putdown sound (+8) when it has one (the sound's slot 0x130). Otherwise by the form type
/// (`00401170`): a weapon (0x28) by its equip type (`00479430`: 0 the big guns', 2 the small guns',
/// 3 the melee sounds); 0x2f with `flag` the name of its `009acce0` sound, or 0 without one;
/// everything else the generic sounds (the up sound only for `up` 1).
pub fn pick_up_sound_name(e: &mut Engine, _this: Ptr, item: Ptr, up: u8, flag: u8) -> u32 {
    let item = item.addr();
    if item == 0 {
        return 0;
    }
    let cast = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, item, 0, TYPE_BOUND_OBJECT, TYPE_PICKUP_PUTDOWN_SOUNDS, 0)
    );
    if flag == 0
        && up != 0
        && cast != 0
        && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast)) != 0
    {
        let sound = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cast));
        return e.vcall(sound, 0x130, &args![]).u32();
    }
    if flag == 0
        && up == 0
        && cast != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, cast)) != 0
    {
        let sound = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, cast));
        return e.vcall(sound, 0x130, &args![]).u32();
    }
    match e.call(0x0040_1170, &args![item]).u32() {
        0x28 => match e.call(0x0047_9430, &args![item]).u32() {
            0 => {
                return if up != 0 {
                    SOUND_GUNS_BIG_UP
                } else {
                    SOUND_GUNS_BIG_DOWN
                }
            }
            2 => {
                return if up != 0 {
                    SOUND_GUNS_SMALL_UP
                } else {
                    SOUND_GUNS_SMALL_DOWN
                }
            }
            3 => {
                return if up != 0 {
                    SOUND_MELEE_UP
                } else {
                    SOUND_MELEE_DOWN
                }
            }
            _ => {}
        },
        0x2f if flag != 0 => {
            if e.call(0x009a_cce0, &args![item]).u32() == 0 {
                return 0;
            }
            let sound = e.call(0x009a_cce0, &args![item]).u32();
            return e.vcall(sound, 0x130, &args![]).u32();
        }
        _ => {}
    }
    if up == 1 {
        SOUND_GENERIC_UP
    } else {
        SOUND_GENERIC_DOWN
    }
}
