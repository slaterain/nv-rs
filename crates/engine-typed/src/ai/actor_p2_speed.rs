//! The `Actor` source unit's part 2 (batch ai-004), its speeds and cached values (`00884990` to
//! `008860d0`, translated in `engine-fallout-ai`'s `actor_p2`): what an actor's movement asks of
//! it and what its process keeps for it.
//!
//! - The jump: the animation's group kinds and the character controller's state 2 (`008849c0`),
//!   the jump test that plays the jump sound (`00884aa0`), the process's object of type 0x12 or
//!   0x15 (`00884ae0`), `Actor::IsAllowedToSwim` (`00884b50`) and the forward to
//!   `Actor::StopMoving` (`00884c60`).
//! - The cached values (`CachedValuesOwner`'s slots as `Actor` fills them at `Actor + 0xa8`, the
//!   process's stores and its fetches): the walk and run speeds (`00884c80` to `00884ff0`) with
//!   `Actor::GetWalkSpeed`, `GetRunSpeed`, `SetWalkSpeed` and `SetRunSpeed` and the clear of both
//!   flags; the radius, width, length and forward length from the bounds and the scale
//!   (`00885020` to `00885360`).
//! - `Actor::GetSneakHeight` (`008854d0`), `Actor::AdjustSpeedForFollowing` (`008855f0`),
//!   `Actor::ModifyMoveModeForFollow` (`008858c0`), the test of a reference's form (`008859e0`,
//!   `00885a30`).
//! - The speed formulas' callers: `Actor::CalculateWalkSpeed` and `CalculateRunSpeed` (`00885a50`,
//!   `00885bf0`) with the combat controller's two multipliers (`00885bd0`, `00885d70`), the two
//!   other weighted speeds (`00885d90`, `00885ed0`), the speed from `008a0c60` (`00886010`) and
//!   `Actor::GetCurrentPackageLocation` (`00886080`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the AI queries, the game
//! update's readers, cell flag and clamp, the float helpers' larger and smaller, the anim group's
//! kind, the package flags, the shapes' false answer). Every slot is called through the slot, and
//! every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Every computed float is the exe's x87 step at the running thread's precision
//! (`engine_core::x87`: the bounds' extents and their scale, the radius' half, the sneak height's
//! factor, the follow speed's ratio, limits and interpolation, the controller's multipliers),
//! stored as the exe stores it; a moved float is loaded or pushed as `FLD`/`FSTP` moves it (a
//! signalling NaN quieted) and compared as the exe's `FCOMPP` and flag tests compare it. A value
//! a slot leaves in `ST0` and the exe returns as it is stays a double (`00884dc0`, `00884eb0`).

use super::{
    actor_core_packages, actor_core_values, actor_frame, actor_p2_items, actor_p3, actor_p6b,
    actor_pathing, actor_steps, actor_update, mobile_object, movement, word_as, FAMILY,
};
use crate::{ai_queries, animation, draw, draw_f, forms, game_update};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// Actor fields: the process (+0x68), the actor value owner (+0xa4), the cached values owner
/// (+0xa8, whose `this` the owner's slots get) and the in-water byte (+0x14c).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
const CACHED_OWNER: u32 = 0xa8;
const IN_WATER: u32 = 0x14c;
/// The process's cached values (+0x2c) and their fields: radius, width, length, forward length,
/// walk and run speed.
const CACHED: u32 = 0x2c;
const RADIUS: u32 = 0x0;
const WIDTH: u32 = 0x4;
const LENGTH: u32 = 0x8;
const FORWARD_LENGTH: u32 = 0xc;
const WALK_SPEED: u32 = 0x38;
const RUN_SPEED: u32 = 0x3c;
/// The cached values' flag bits.
const RADIUS_FLAG: u32 = 0x1;
const WIDTH_FLAG: u32 = 0x2;
const LENGTH_FLAG: u32 = 0x4;
const WALK_SPEED_FLAG: u32 = 0x1000;
const RUN_SPEED_FLAG: u32 = 0x2000;
const FORWARD_LENGTH_FLAG: u32 = 0x8000;
/// The exe's constants: 0.5 as a double (`01011588`), the sneak height's factor (`01084830`, a
/// double), the catch-up factor 1.25 (`01021798`, a double) and the least extent 32.0
/// (`0101e340`, a float).
const HALF: u32 = 0x0101_1588;
const SNEAK_FACTOR: u32 = 0x0108_4830;
const CATCH_UP: u32 = 0x0102_1798;
const LEAST_EXTENT: u32 = 0x0101_e340;
/// The follow speed's settings: the upper and lower limits' factors (with all of the mover flags
/// 0x20f, otherwise) and the interpolation's.
const UPPER_ALL: u32 = 0x011c_d744;
const UPPER_OTHERWISE: u32 = 0x011c_d9b4;
const LOWER_ALL: u32 = 0x011c_d5f0;
const LOWER_OTHERWISE: u32 = 0x011c_df9c;
const INTERPOLATION: u32 = 0x011c_d354;
/// The follow radii (`AiFormulas`, `cdecl(distance)`, `ST0`): the near one, the middle one, the
/// walk one and the match-speed one.
const RADIUS_NEAR: u32 = 0x0064_3f20;
const RADIUS_MID: u32 = 0x0064_3f90;
const RADIUS_WALK: u32 = 0x0064_3f70;
const RADIUS_MATCH: u32 = 0x0064_3fd0;
/// `TESObjectREFR::GetScale` (`ST0`), `GetWorldSpace` and `GetDistanceFromReference` (`ST0`).
const SCALE: u32 = 0x0056_7400;
const WORLD_SPACE: u32 = 0x0057_5d70;
const DISTANCE: u32 = 0x0057_23b0;
/// The slot the speeds weigh; the worn item's delete.
const ARMOR_SLOT: u32 = 2;
const ITEM_RELEASE: u32 = 0x0044_59e0;

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// A float in memory as `FLD dword` loads it (a signalling NaN quieted).
fn fld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// A float's bits as an `FLD`/`FSTP` pair leaves them, as the float pushed or returned.
fn quiet(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

/// Whether the process has cached values ([`movement::word_2c_set`]).
fn has_cached_values(e: &mut Engine, process: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0088_4920,
        movement::word_2c_set(e, Ptr::new(process))
    )
}

/// The cached values' float at `field` stored (`FLD`/`FSTP`) and its `flag` set (`008848c0`).
fn cache(e: &mut Engine, process: Ptr, field: u32, flag: u32, value: f32) {
    let cached = e.mem.u32(process.addr().wrapping_add(CACHED));
    if cached != 0 {
        e.mem
            .set_u32(cached.wrapping_add(field), x87_quiet_bits(value.to_bits()));
        let cached = e.mem.u32(process.addr().wrapping_add(CACHED));
        typed_call!(
            FAMILY,
            0x0088_48c0,
            actor_core_packages::set_cached_flags(e, Ptr::new(cached), flag)
        );
    }
}

// Typed from 008849c0
/// True when the actor's animation (slot 0x1e4) has an entry (`00491040`) whose group
/// (`0048f7f0`) passes `005f4d60` or is of kind 0xe3, 0xe5 or 0xf1 to 0xf4 (the exe's switch on
/// the kind less 0xe3); otherwise whether the character controller ([`mobile_object::
/// char_controller`]) is in state 2 (`005c0880`; `AL`).
pub fn anim_kind_or_controller_state_2(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let anim = e.vcall(actor, 0x1e4, &[]).u32();
    if anim != 0 && e.call(0x0049_1040, &args![anim, 1u32]).u32() != 0 {
        let entry = e.call(0x0049_1040, &args![anim, 1u32]).u32();
        let group = e.call(0x0048_f7f0, &args![entry]).u32();
        if e.call(0x005f_4d60, &args![group]).bool() {
            return true;
        }
        let entry = e.call(0x0049_1040, &args![anim, 1u32]).u32();
        let group = e.call(0x0048_f7f0, &args![entry]).u32();
        let kind = typed_call!(
            animation::FAMILY,
            0x005f_2420,
            animation::anim_group::kind(e, Ptr::new(group))
        );
        if matches!(kind.wrapping_sub(0xe3), 0 | 2 | 14..=17) {
            return true;
        }
    }
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    controller != 0 && e.call(0x005c_0880, &args![controller]).u32() == 2
}

// Typed from 00884aa0
/// `00930640` on the actor; when it answers other than 0 the jump sound plays
/// (`ImpactMixer::PlayJump(actor, 0)`). Answers what `00930640` did.
pub fn play_jump_on_test(e: &mut Engine, this: Ptr) -> u32 {
    let answer = typed_call!(
        FAMILY,
        0x0093_0640,
        mobile_object::scale_controller(e, this)
    );
    if answer != 0 {
        e.call(0x0083_8780, &args![this, 0u32]);
    }
    answer
}

// Typed from 00884ae0
/// Whether the object the process's slot 0x22c gives is of type 0x12 or 0x15
/// ([`ai_queries::queries::package_type`], asked again for the second); false without a process
/// or an object (`AL`).
pub fn process_object_type_12_or_15(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    let object = if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        e.vcall(process, 0x22c, &[]).u32()
    } else {
        0
    };
    object != 0
        && (typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, object)
        ) == 0x12
            || typed_call!(
                ai_queries::FAMILY,
                0x0041_ca90,
                ai_queries::queries::package_type(e, object)
            ) == 0x15)
}

// Typed from 00884b50
/// `Actor::IsAllowedToSwim` (Xbox PDB; `AL`): true with the in-water byte (+0x14c). With the
/// process's object of type 0x12 or 0x15 ([`process_object_type_12_or_15`]), a combat controller
/// (slot 0x428) forbids it when `0087f3b0` and `CombatController::IsFleeing` (`00981990`) both
/// say no, or when `0047c850` ([`draw::shapes::answers_false`]) does; then the base form's flag
/// 0x10 ([`actor_steps::base_flag_10`]) decides. Otherwise a creature (slot 0x218) may swim when
/// the process's object (slot 0x22c) has the package flag 0x40000, and any other actor when the
/// base form's flag 0x10 is set.
pub fn is_allowed_to_swim(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.mem.u8(actor.wrapping_add(IN_WATER)) != 0 {
        return true;
    }
    if typed_call!(FAMILY, 0x0088_4ae0, process_object_type_12_or_15(e, this)) {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        if controller != 0 {
            if !typed_call!(
                FAMILY,
                0x0087_f3b0,
                actor_core_values::base_flags_allow(e, Ptr::new(actor))
            ) && !e.call(0x0098_1990, &args![controller]).bool()
            {
                return false;
            }
            if !typed_call!(
                draw::FAMILY,
                0x0047_c850,
                draw::shapes::answers_false(e, controller)
            ) {
                return false;
            }
        }
        return typed_call!(FAMILY, 0x0087_f350, actor_steps::base_flag_10(e, this));
    }
    if e.vcall(actor, 0x218, &[]).bool() {
        let object = if process_of(e, actor) != 0 {
            let process = process_of(e, actor);
            e.vcall(process, 0x22c, &[]).u32()
        } else {
            0
        };
        object != 0
            && typed_call!(
                forms::FAMILY,
                0x0067_a560,
                forms::package_flags::pack_flag_40000(e, object)
            )
    } else {
        typed_call!(FAMILY, 0x0087_f350, actor_steps::base_flag_10(e, this))
    }
}

// Typed from 00884c60
/// `Actor::StopMoving` (`008b3ab0`) on the actor.
pub fn stop_moving(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x008b_3ab0, actor_pathing::stop_moving(e, this));
}

// Typed from 00884c80
/// `CachedValuesOwner::CalculateCachedWalkSpeed` (Xbox PDB) as `Actor` fills it (`this` the
/// owner at `Actor + 0xa8`): the actor's slot 0x458, stored as a float; kept in the process's
/// cached values ([`cache_walk_speed`]) when it has them.
pub fn calculate_cached_walk_speed(e: &mut Engine, this: Ptr) -> f32 {
    calculate_cached_speed(e, this, 0x458, false)
}

// Typed from 00884ce0
/// The process's cached walk speed (+0x38, `FLD`/`FSTP`) stored and its flag 0x1000 set
/// (`008848c0`), when it has cached values (`RET 4`).
pub fn cache_walk_speed(e: &mut Engine, this: Ptr, speed: f32) {
    cache(e, this, WALK_SPEED, WALK_SPEED_FLAG, speed);
}

// Typed from 00884d20
/// `CachedValuesOwner::CalculateCachedRunSpeed` (Xbox PDB) as `Actor` fills it: as
/// [`calculate_cached_walk_speed`] with the slot 0x45c and [`cache_run_speed`].
pub fn calculate_cached_run_speed(e: &mut Engine, this: Ptr) -> f32 {
    calculate_cached_speed(e, this, 0x45c, true)
}

/// The common body of `00884c80` and `00884d20`: the actor's slot `slot` stored as a float, and
/// kept as the walk or the `run` speed when the process has cached values.
fn calculate_cached_speed(e: &mut Engine, owner: Ptr, slot: u32, run: bool) -> f32 {
    let actor = owner.addr().wrapping_sub(CACHED_OWNER);
    let speed = x87_store32(e.vcall(actor, slot, &[]).f64());
    let process = process_of(e, actor);
    if process != 0 && has_cached_values(e, process) {
        let process = Ptr::new(process_of(e, actor));
        if !run {
            typed_call!(
                FAMILY,
                0x0088_4ce0,
                cache_walk_speed(e, process, quiet(speed))
            );
        } else {
            typed_call!(
                FAMILY,
                0x0088_4d80,
                cache_run_speed(e, process, quiet(speed))
            );
        }
    }
    quiet(speed)
}

// Typed from 00884d80
/// The process's cached run speed (+0x3c) stored and its flag 0x2000 set, as
/// [`cache_walk_speed`].
pub fn cache_run_speed(e: &mut Engine, this: Ptr, speed: f32) {
    cache(e, this, RUN_SPEED, RUN_SPEED_FLAG, speed);
}

// Typed from 00884dc0
/// `Actor::GetWalkSpeed` (Xbox PDB): with a process that has cached values, its walk speed
/// ([`process_walk_speed`], with the owner at `Actor + 0xa8`); otherwise the actor's slot 0x458,
/// whose `ST0` comes back as it is.
pub fn walk_speed(e: &mut Engine, this: Ptr) -> f64 {
    let actor = this.addr();
    if process_of(e, actor) != 0 && has_cached_values(e, process_of(e, actor)) {
        let owner = Ptr::new(if actor == 0 {
            0
        } else {
            actor.wrapping_add(CACHED_OWNER)
        });
        let process = Ptr::new(process_of(e, actor));
        return f64::from(typed_call!(
            FAMILY,
            0x0088_4e30,
            process_walk_speed(e, process, owner)
        ));
    }
    e.vcall(actor, 0x458, &[]).f64()
}

// Typed from 00884e30
/// The process's walk speed (`RET 4`): 0 without cached values; the cached one (+0x38) while its
/// flag 0x1000 is set ([`movement::flags_clear`] says no); otherwise the owner's slot 0x38
/// (`CalculateCachedWalkSpeed`), stored as a float.
pub fn process_walk_speed(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    process_speed(e, this, owner, WALK_SPEED_FLAG, WALK_SPEED, 0x38)
}

/// The common body of `00884e30` and `00884f20`.
fn process_speed(
    e: &mut Engine,
    process: Ptr,
    owner: Ptr,
    flag: u32,
    field: u32,
    slot: u32,
) -> f32 {
    let at = process.addr().wrapping_add(CACHED);
    if e.mem.u32(at) == 0 {
        return 0.0;
    }
    let cached = Ptr::new(e.mem.u32(at));
    let speed = if typed_call!(FAMILY, 0x0088_4e90, movement::flags_clear(e, cached, flag)) {
        x87_store32(e.vcall(owner.addr(), slot, &[]).f64())
    } else {
        x87_quiet_bits(e.mem.u32(e.mem.u32(at).wrapping_add(field)))
    };
    quiet(speed)
}

// Typed from 00884eb0
/// `Actor::GetRunSpeed` (Xbox PDB): as [`walk_speed`] with [`process_run_speed`] and the slot
/// 0x45c.
pub fn run_speed(e: &mut Engine, this: Ptr) -> f64 {
    let actor = this.addr();
    if process_of(e, actor) != 0 && has_cached_values(e, process_of(e, actor)) {
        let owner = Ptr::new(if actor == 0 {
            0
        } else {
            actor.wrapping_add(CACHED_OWNER)
        });
        let process = Ptr::new(process_of(e, actor));
        return f64::from(typed_call!(
            FAMILY,
            0x0088_4f20,
            process_run_speed(e, process, owner)
        ));
    }
    e.vcall(actor, 0x45c, &[]).f64()
}

// Typed from 00884f20
/// The process's run speed: as [`process_walk_speed`] with the flag 0x2000, the field +0x3c and
/// the owner's slot 0x3c (`CalculateCachedRunSpeed`).
pub fn process_run_speed(e: &mut Engine, this: Ptr, owner: Ptr) -> f32 {
    process_speed(e, this, owner, RUN_SPEED_FLAG, RUN_SPEED, 0x3c)
}

// Typed from 00884f80
/// With a process, its cached values lose the run speed's flag 0x2000 and then the walk speed's
/// 0x1000 ([`actor_steps::clear_process_cached_flags`], the process read again for each).
pub fn clear_cached_speeds(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) != 0 {
        for mask in [RUN_SPEED_FLAG, WALK_SPEED_FLAG] {
            let process = Ptr::new(process_of(e, actor));
            typed_call!(
                FAMILY,
                0x0088_4940,
                actor_steps::clear_process_cached_flags(e, process, mask)
            );
        }
    }
}

// Typed from 00884fc0
/// `Actor::SetWalkSpeed` (Xbox PDB; `RET 4`): with a process, the speed (pushed `FLD`/`FSTP`)
/// kept in its cached values ([`cache_walk_speed`]).
pub fn set_walk_speed(e: &mut Engine, this: Ptr, speed: f32) {
    let actor = this.addr();
    if process_of(e, actor) != 0 {
        let process = Ptr::new(process_of(e, actor));
        typed_call!(
            FAMILY,
            0x0088_4ce0,
            cache_walk_speed(e, process, x87_quiet(speed))
        );
    }
}

// Typed from 00884ff0
/// `Actor::SetRunSpeed` (Xbox PDB): as [`set_walk_speed`], through [`cache_run_speed`].
pub fn set_run_speed(e: &mut Engine, this: Ptr, speed: f32) {
    let actor = this.addr();
    if process_of(e, actor) != 0 {
        let process = Ptr::new(process_of(e, actor));
        typed_call!(
            FAMILY,
            0x0088_4d80,
            cache_run_speed(e, process, x87_quiet(speed))
        );
    }
}

/// The bounds' upper corner (slot 0x1dc) into `scratch` and the lower one (slot 0x1d8) 12 bytes
/// on, as the two slots write them.
fn bounds_into(e: &mut Engine, actor: u32, scratch: u32) {
    e.vcall(actor, 0x1dc, &args![scratch]);
    e.vcall(actor, 0x1d8, &args![scratch.wrapping_add(12)]);
}

/// One extent of the bounds: the upper corner's float at `offset` less the lower corner's
/// (`FLD`, `FSUB`, `FSTP`).
fn extent(e: &Engine, scratch: u32, offset: u32) -> u32 {
    x87_store32(x87_sub(
        fld(e, scratch.wrapping_add(offset)),
        x87_m32(e.mem.u32(scratch.wrapping_add(12 + offset))),
    ))
}

/// `value` times the actor's scale (`TESObjectREFR::GetScale`, `ST0`, then `FMUL dword`), stored.
fn scaled(e: &mut Engine, actor: u32, value: u32) -> u32 {
    let scale = e.call(SCALE, &args![actor]).f64();
    x87_store32(x87_mul(scale, x87_m32(value)))
}

/// What the cached values' four bounds getters end with: `value` kept through `store` when the
/// process has cached values, and returned (`FLD`).
fn keep_extent(e: &mut Engine, actor: u32, value: u32, store: u32) -> f32 {
    if process_of(e, actor) != 0 && has_cached_values(e, process_of(e, actor)) {
        let process = Ptr::new(process_of(e, actor));
        let pushed = quiet(value);
        match store {
            0x0088_5110 => typed_call!(FAMILY, 0x0088_5110, cache_radius(e, process, pushed)),
            0x0088_51e0 => typed_call!(FAMILY, 0x0088_51e0, cache_width(e, process, pushed)),
            0x0088_52b0 => typed_call!(FAMILY, 0x0088_52b0, cache_length(e, process, pushed)),
            _ => typed_call!(
                FAMILY,
                0x0088_5360,
                cache_forward_length(e, process, pushed)
            ),
        }
    }
    quiet(value)
}

// Typed from 00885020
/// `CachedValuesOwner::CalculateCachedRadius` (Xbox PDB) as `Actor` fills it (`this` the owner):
/// the larger of the bounds' x and y extents (`00404010`), times the scale, at least 32.0
/// (`00404010` again), times 0.5; kept through [`cache_radius`].
pub fn calculate_cached_radius(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr().wrapping_sub(CACHED_OWNER);
    let (width, depth) = e.with_stack(24, |e, scratch| {
        let scratch = scratch.addr();
        bounds_into(e, actor, scratch);
        (extent(e, scratch, 0), extent(e, scratch, 4))
    });
    let larger = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, quiet(width), quiet(depth))
    );
    let larger = scaled(e, actor, x87_store32(f64::from(larger)));
    let least = quiet(e.mem.u32(LEAST_EXTENT));
    let larger = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, quiet(larger), least)
    );
    let larger = x87_store32(f64::from(larger));
    let radius = x87_store32(x87_mul(x87_load32(larger), double_at(e, HALF)));
    keep_extent(e, actor, radius, 0x0088_5110)
}

// Typed from 00885110
/// The process's cached radius (+0) stored and its flag 1 set, as [`cache_walk_speed`].
pub fn cache_radius(e: &mut Engine, this: Ptr, radius: f32) {
    cache(e, this, RADIUS, RADIUS_FLAG, radius);
}

// Typed from 00885140
/// `CachedValuesOwner::CalculateCachedWidth` (Xbox PDB) as `Actor` fills it: the bounds' x extent
/// times the scale; kept through [`cache_width`].
pub fn calculate_cached_width(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr().wrapping_sub(CACHED_OWNER);
    let width = e.with_stack(24, |e, scratch| {
        let scratch = scratch.addr();
        bounds_into(e, actor, scratch);
        extent(e, scratch, 0)
    });
    let width = scaled(e, actor, width);
    keep_extent(e, actor, width, 0x0088_51e0)
}

// Typed from 008851e0
/// The process's cached width (+4) stored and its flag 2 set, as [`cache_walk_speed`].
pub fn cache_width(e: &mut Engine, this: Ptr, width: f32) {
    cache(e, this, WIDTH, WIDTH_FLAG, width);
}

// Typed from 00885210
/// `CachedValuesOwner::CalculateCachedLength` (Xbox PDB) as `Actor` fills it: the bounds' y
/// extent times the scale; kept through [`cache_length`].
pub fn calculate_cached_length(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr().wrapping_sub(CACHED_OWNER);
    let length = e.with_stack(24, |e, scratch| {
        let scratch = scratch.addr();
        bounds_into(e, actor, scratch);
        extent(e, scratch, 4)
    });
    let length = scaled(e, actor, length);
    keep_extent(e, actor, length, 0x0088_52b0)
}

// Typed from 008852b0
/// The process's cached length (+8) stored and its flag 4 set, as [`cache_walk_speed`].
pub fn cache_length(e: &mut Engine, this: Ptr, length: f32) {
    cache(e, this, LENGTH, LENGTH_FLAG, length);
}

// Typed from 008852e0
/// `CachedValuesOwner::CalculateCachedForwardLength` (Xbox PDB) as `Actor` fills it: the upper
/// corner's y (slot 0x1dc only, `FLD`/`FSTP`) times the scale; kept through
/// [`cache_forward_length`].
pub fn calculate_cached_forward_length(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr().wrapping_sub(CACHED_OWNER);
    let forward = e.with_stack(12, |e, scratch| {
        let scratch = scratch.addr();
        e.vcall(actor, 0x1dc, &args![scratch]);
        x87_quiet_bits(e.mem.u32(scratch.wrapping_add(4)))
    });
    let length = scaled(e, actor, forward);
    keep_extent(e, actor, length, 0x0088_5360)
}

// Typed from 00885360
/// The process's cached forward length (+0xc) stored and its flag 0x8000 set, as
/// [`cache_walk_speed`].
pub fn cache_forward_length(e: &mut Engine, this: Ptr, length: f32) {
    cache(e, this, FORWARD_LENGTH, FORWARD_LENGTH_FLAG, length);
}

// Typed from 008854d0
/// `Actor::GetSneakHeight` (Xbox PDB; `RET 4`): the eye level (`Actor::GetEyeLevel`, `008be940`)
/// with `use_eye_level`, else the height ([`actor_update::height`]), times the exe's double at
/// `01084830`, stored as a float.
pub fn sneak_height(e: &mut Engine, this: Ptr, use_eye_level: bool) -> f32 {
    let base = if use_eye_level {
        f64::from(typed_call!(
            FAMILY,
            0x008b_e940,
            actor_p6b::eye_level(e, this)
        ))
    } else {
        f64::from(typed_call!(
            FAMILY,
            0x0088_53a0,
            actor_update::height(e, this)
        ))
    };
    quiet(x87_store32(x87_mul(base, double_at(e, SNEAK_FACTOR))))
}

// Typed from 008855f0
/// `Actor::AdjustSpeedForFollowing` (Xbox PDB; `RET 0xC`): the float at `speed` adjusted to the
/// current package's target (`00881650`), an actor other than this one in the same area (the same
/// cell when either cell is interior, [`game_update::frame::cell_is_interior`]; else the same
/// world space). The follow radii (near, middle, match speed) come from `follow_distance`, the
/// target's speed (`008a0b10`) is scaled by the ratio of the two scales. Nearer than the middle
/// radius the speed becomes `max(0, distance - near) / (middle - near)` times the lesser of itself
/// and the target's; from the match-speed radius on, with all of the mover flags 0x20f, the
/// target's times 1.25; otherwise `1 + (distance - middle) / (match - middle) * setting` times
/// the target's. Then it is kept between the old speed times the two limits' settings
/// (`005330e0`).
pub fn adjust_speed_for_following(
    e: &mut Engine,
    this: Ptr,
    speed: Ptr,
    follow_distance: f32,
    distance: f32,
) {
    let actor = this.addr();
    let speed = speed.addr();
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, actor)
    );
    let target = typed_call!(
        FAMILY,
        0x0088_1650,
        actor_core_packages::current_package_target(e, Ptr::new(actor))
    );
    if target == 0 || !e.vcall(target, 0x100, &[]).bool() || target == actor {
        return;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    );
    let target_cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, target)
    );
    e.call(WORLD_SPACE, &args![actor]);
    let target_world = e.call(WORLD_SPACE, &args![target]).u32();
    let interior = (target_cell != 0
        && typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, target_cell)
        ))
        || (cell != 0
            && typed_call!(
                game_update::FAMILY,
                0x0042_5fd0,
                game_update::frame::cell_is_interior(e, cell)
            ));
    let same_area = if interior {
        target_cell == cell
    } else {
        target_world == e.call(WORLD_SPACE, &args![actor]).u32()
    };
    if !same_area {
        return;
    }
    let pushed = x87_quiet(follow_distance);
    let near = x87_store32(e.call(RADIUS_NEAR, &args![pushed]).f64());
    let middle = x87_store32(e.call(RADIUS_MID, &args![pushed]).f64());
    let matching = x87_store32(e.call(RADIUS_MATCH, &args![pushed]).f64());
    let target_speed = if e.vcall(target, 0x100, &[]).bool() {
        x87_store32(f64::from(typed_call!(
            FAMILY,
            0x008a_0b10,
            actor_p3::actor_get_current_speed(e, Ptr::new(target))
        )))
    } else {
        0
    };
    let target_speed = x87_quiet_bits(target_speed);
    let target_scale = e.call(SCALE, &args![target]).f64();
    let own_scale = e.call(SCALE, &args![actor]).f64();
    let follow_speed = x87_store32(x87_mul(
        x87_div(target_scale, own_scale),
        x87_m32(target_speed),
    ));
    let flags = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, this));
    let all_flags = flags & 0x20f == 0x20f;
    let upper = setting(
        e,
        if all_flags {
            UPPER_ALL
        } else {
            UPPER_OTHERWISE
        },
    );
    let upper = x87_store32(x87_mul(fld(e, speed), x87_m32(upper)));
    let lower = setting(
        e,
        if all_flags {
            LOWER_ALL
        } else {
            LOWER_OTHERWISE
        },
    );
    let lower = x87_store32(x87_mul(fld(e, speed), x87_m32(lower)));
    let distance = distance.to_bits();
    // `FCOMPP` of the middle radius with the distance, `TEST AH, 0x41`, `JNE`: only a greater
    // middle radius (no NaN) is nearer.
    let adjusted = if x87_load32(middle) > x87_load32(distance) {
        let nearer = x87_store32(x87_sub(x87_load32(distance), x87_m32(near)));
        let nearer = typed_call!(
            draw_f::FAMILY,
            0x0040_4010,
            draw_f::helpers::float_max(e, 0.0, quiet(nearer))
        );
        let nearer = x87_store32(f64::from(nearer));
        let span = x87_store32(x87_sub(x87_load32(middle), x87_m32(near)));
        let current = quiet(e.mem.u32(speed));
        let lesser = typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, current, quiet(follow_speed))
        );
        x87_mul(
            x87_div(x87_load32(nearer), x87_m32(span)),
            f64::from(lesser),
        )
    // `FCOMPP` of the match-speed radius with the distance, `TEST AH, 0x41`, `JP`: at most the
    // distance (no NaN) catches up.
    } else if x87_load32(matching) <= x87_load32(distance) && all_flags {
        x87_mul(x87_load32(follow_speed), double_at(e, CATCH_UP))
    } else {
        let past = x87_store32(x87_sub(x87_load32(distance), x87_m32(middle)));
        let range = x87_store32(x87_sub(x87_load32(matching), x87_m32(middle)));
        let at = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, INTERPOLATION)
        );
        let ratio = x87_mul(
            x87_div(x87_load32(past), x87_m32(range)),
            x87_m32(e.mem.u32(at)),
        );
        x87_mul(x87_add(ratio, 1.0), x87_m32(follow_speed))
    };
    e.mem.set_u32(speed, x87_store32(adjusted));
    typed_call!(
        game_update::FAMILY,
        0x0053_30e0,
        game_update::image_space::clamp(e, speed, x87_quiet_bits(lower), x87_quiet_bits(upper))
    );
}

/// A float setting's value as `00403e20` gives its address and `FLD`/`FSTP` moves it.
fn setting(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    x87_quiet_bits(e.mem.u32(at))
}

// Typed from 008858c0
/// `Actor::ModifyMoveModeForFollow` (Xbox PDB; `RET 0xC`, the third word unread): `mode` for a
/// follow package. Without an actor target (`00881650`, slot 0x100) it is kept. Nearer than the
/// walk radius with none of the target's mover flags 0xf: bit 0x100 for 0x200. Otherwise, when
/// `00884750` allows and the target's flags have 0x400 of 0x500, it is farther than the
/// match-speed radius, it is the player while `mode` has 0x800, or its flags have 0x200: bit 0x200
/// for 0x100.
pub fn modify_move_mode_for_follow(
    e: &mut Engine,
    this: Ptr,
    mode: u32,
    follow_distance: f32,
    _unread: u32,
) -> u32 {
    let actor = this.addr();
    let target = typed_call!(
        FAMILY,
        0x0088_1650,
        actor_core_packages::current_package_target(e, Ptr::new(actor))
    );
    if target == 0 || !e.vcall(target, 0x100, &[]).bool() {
        return mode;
    }
    let distance = x87_store32(e.call(DISTANCE, &args![actor, target, 0u32, 0u32]).f64());
    let pushed = x87_quiet(follow_distance);
    let walk = x87_store32(e.call(RADIUS_WALK, &args![pushed]).f64());
    let matching = x87_store32(e.call(RADIUS_MATCH, &args![pushed]).f64());
    let flags = typed_call!(
        FAMILY,
        0x0088_46e0,
        actor_frame::mover_flags(e, Ptr::new(target))
    );
    // `FCOMPP` of the walk radius with the distance, `TEST AH, 0x41`, `JNE`.
    if x87_load32(walk) > x87_load32(distance) && flags & 0xf == 0 {
        return (mode & !0x200) | 0x100;
    }
    // `FCOMPP` of the match-speed radius with the distance, `TEST AH, 5`, `JNP`.
    if typed_call!(
        FAMILY,
        0x0088_4750,
        actor_core_packages::not_blocking(e, Ptr::new(actor))
    ) && (flags & 0x500 == 0x400
        || x87_load32(matching) < x87_load32(distance)
        || (target == e.mem.u32(PLAYER) && mode & 0x800 != 0)
        || flags & 0x200 != 0)
    {
        return (mode & !0x100) | 0x200;
    }
    mode
}

// Typed from 008859e0
/// True unless the form behind `reference` (its word +0x20, [`leaf::word_at_20`]) is of type
/// 0x15, 0x27 or 0x30 (`00401170`) and lacks the form flag 0x20000000 ([`form_flag_20000000`];
/// `RET 4`, `AL`). `this` is not read.
pub fn may_use_reference(e: &mut Engine, _this: Ptr, reference: Ptr) -> bool {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let kind = e.call(0x0040_1170, &args![form]).u32();
    if kind == 0x15 || kind == 0x27 || kind == 0x30 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        return typed_call!(FAMILY, 0x0088_5a30, form_flag_20000000(e, Ptr::new(form)));
    }
    true
}

// Typed from 00885a30
/// Whether the form's flags (+8) have bit 0x20000000 (`SETNE`).
pub fn form_flag_20000000(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(8)) & 0x2000_0000 != 0
}

/// What the speed formulas weigh: the process's slot 0x454 negated (1 without a process) and the
/// values (`0044ddc0`) of the process's item (slot 0x148) and of the armor worn in slot 2
/// (`00891b90`, deleted after, `004459e0`), with the actor value owner (`Actor + 0xa4`).
struct Weights {
    flag_clear: u32,
    item_value: u32,
    armor_value: u32,
    owner: u32,
}

fn weights(e: &mut Engine, actor: u32) -> Weights {
    let mut flag_clear = 1;
    let mut item = 0;
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        flag_clear = u32::from(e.vcall(process, 0x454, &[]).u8() == 0);
        let process = process_of(e, actor);
        item = e.vcall(process, 0x148, &[]).u32();
    }
    let armor = typed_call!(
        FAMILY,
        0x0089_1b90,
        actor_p2_items::armor_being_worn(e, Ptr::new(actor), word_as(ARMOR_SLOT))
    );
    let item_value = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    let armor_value = if armor != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, armor))
    } else {
        0
    };
    if armor != 0 {
        e.call(ITEM_RELEASE, &args![armor, 1u32]);
    }
    let owner = if actor == 0 {
        0
    } else {
        actor.wrapping_add(VALUE_OWNER)
    };
    Weights {
        flag_clear,
        item_value,
        armor_value,
        owner,
    }
}

/// The actor's slot `slot`'s byte (`MOVZX` of `AL`).
fn slot_byte(e: &mut Engine, actor: u32, slot: u32) -> u32 {
    u32::from(e.vcall(actor, slot, &[]).u8())
}

/// Whether the actor walks ([`game_update::readers::is_walking`]), as the byte pushed.
fn walking(e: &mut Engine, actor: u32) -> u32 {
    u32::from(typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, actor)
    ))
}

/// `speed` times the combat controller's (slot 0x428) multiplier, the `run` one or the walk one,
/// when it has one (`FMUL dword`, stored).
fn controller_scaled(e: &mut Engine, actor: u32, speed: u32, run: bool) -> u32 {
    let controller = e.vcall(actor, 0x428, &[]).u32();
    if controller == 0 {
        return speed;
    }
    let controller = Ptr::new(controller);
    let multiplier = if run {
        typed_call!(FAMILY, 0x0088_5d70, float_dc(e, controller))
    } else {
        typed_call!(FAMILY, 0x0088_5bd0, float_d8(e, controller))
    };
    x87_store32(x87_mul(f64::from(multiplier), x87_m32(speed)))
}

// Typed from 00885a50
/// `Actor::CalculateWalkSpeed` (Xbox PDB; the actor's slot 0x458): the walk speed formula
/// (`00647d10`, `cdecl`: the actor value owner, the item's and the armor's values, whether the
/// actor walks, the process's slot 0x454 negated, the slots 0x218 and 0x358's bytes), stored as a
/// float and times the combat controller's [`float_d8`] when it has one.
pub fn calculate_walk_speed(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    let walks = walking(e, actor);
    let w = weights(e, actor);
    let flag_358 = slot_byte(e, actor, 0x358);
    let creature = slot_byte(e, actor, 0x218);
    let speed = e
        .call(
            0x0064_7d10,
            &args![
                w.owner,
                w.item_value,
                w.armor_value,
                walks,
                w.flag_clear,
                creature,
                flag_358
            ],
        )
        .f64();
    quiet(controller_scaled(e, actor, x87_store32(speed), false))
}

// Typed from 00885bd0
/// The float at +0xd8 (`FLD`): the combat controller's walk speed multiplier.
pub fn float_d8(e: &mut Engine, this: Ptr) -> f32 {
    quiet(e.mem.u32(this.addr().wrapping_add(0xd8)))
}

// Typed from 00885bf0
/// `Actor::CalculateRunSpeed` (Xbox PDB; the actor's slot 0x45c): the run speed formula
/// (`00647f00`: the owner, the two values, the slot 0x454 negated, the slot 0x218's byte, whether
/// the actor walks, the slot 0x358's byte), times the combat controller's [`float_dc`] when it has
/// one, then through `BGSEntryPoint::HandleEntryPoint(0x2a, actor, &speed)` (`005e58f0`).
pub fn calculate_run_speed(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    let w = weights(e, actor);
    let flag_358 = slot_byte(e, actor, 0x358);
    let walks = walking(e, actor);
    let creature = slot_byte(e, actor, 0x218);
    let speed = e
        .call(
            0x0064_7f00,
            &args![
                w.owner,
                w.item_value,
                w.armor_value,
                w.flag_clear,
                creature,
                walks,
                flag_358
            ],
        )
        .f64();
    let speed = controller_scaled(e, actor, x87_store32(speed), true);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, speed);
        e.call(0x005e_58f0, &args![0x2au32, actor, slot]);
        quiet(e.mem.u32(slot))
    })
}

// Typed from 00885d70
/// The float at +0xdc (`FLD`): the combat controller's run speed multiplier.
pub fn float_dc(e: &mut Engine, this: Ptr) -> f32 {
    quiet(e.mem.u32(this.addr().wrapping_add(0xdc)))
}

/// The common body of `00885d90` and `00885ed0`: `formula` (`cdecl`: the owner, the two values,
/// the slot 0x454 negated, the slot 0x218's and 0x358's bytes), stored as a float.
fn weighted_speed(e: &mut Engine, actor: u32, formula: u32) -> f32 {
    let w = weights(e, actor);
    let flag_358 = slot_byte(e, actor, 0x358);
    let creature = slot_byte(e, actor, 0x218);
    let speed = e
        .call(
            formula,
            &args![
                w.owner,
                w.item_value,
                w.armor_value,
                w.flag_clear,
                creature,
                flag_358
            ],
        )
        .f64();
    quiet(x87_store32(speed))
}

// Typed from 00885d90
/// A speed from the formula `00647f50` ([`calculate_walk_speed`]'s weights without whether the
/// actor walks and without the controller).
pub fn speed_647f50(e: &mut Engine, this: Ptr) -> f32 {
    weighted_speed(e, this.addr(), 0x0064_7f50)
}

// Typed from 00885ed0
/// [`speed_647f50`]'s twin with the formula `00647f90`.
pub fn speed_647f90(e: &mut Engine, this: Ptr) -> f32 {
    weighted_speed(e, this.addr(), 0x0064_7f90)
}

// Typed from 00886010
/// 0 when the actor's slot 0x358 says so; otherwise `00647fd0` of the actor value owner and the
/// actor's `008a0c60` (stored as a float, pushed `FLD`/`FSTP`), stored as a float.
pub fn speed_647fd0(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    if e.vcall(actor, 0x358, &[]).bool() {
        return 0.0;
    }
    let value = x87_store32(f64::from(typed_call!(
        FAMILY,
        0x008a_0c60,
        actor_p3::fn_008a0c60(e, Ptr::new(actor))
    )));
    let owner = if actor == 0 {
        0
    } else {
        actor.wrapping_add(VALUE_OWNER)
    };
    let speed = e.call(0x0064_7fd0, &args![owner, quiet(value)]).f64();
    quiet(x87_store32(speed))
}

// Typed from 00886080
/// `Actor::GetCurrentPackageLocation` (Xbox PDB): the location (`0055b980`, its word +0x2c) of
/// the package the process's slot 0x27c gives; 0 without a process or a package.
pub fn current_package_location(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    let process = process_of(e, actor);
    let package = e.vcall(process, 0x27c, &[]).u32();
    if package == 0 {
        return 0;
    }
    typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, package)
    )
}
