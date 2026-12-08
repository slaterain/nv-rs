//! `Actor` (the Xbox PDB's `fallout/ai/actor` unit), part 3: the package getters and setters, the
//! interrupt package, and the movement and following predicates (batch ai-002, `00881450` up to
//! `00881d10` and `008840d0` up to `008848e0`).
//!
//! - The packages: the reference's current package (`00881450`) and missed packages at the
//!   calendar's hour (`00881470`), the editor package and the one set as current (`008814b0`,
//!   `00881510`: the process's slot 0x22c, the extra data's package in place of an interrupt one),
//!   the current target's set (`00881620`) and the package target (`00881650`), the end of an
//!   interrupt package (`00881680`) with a package's count at +0x98 (`00881830`), and two of a
//!   package's flags (`008840d0`, `008840f0`).
//! - The movement: the move to a navmesh point near the actor, away from the player (`00881860`,
//!   with JIP LN's seam at `00881a9c` kept), `Actor::CanMove` and `CanSpeak` (`008843a0`,
//!   `00884480`), the running test (`00884730`), the test `00884750` and the escort and follow
//!   tests (`00884110`, `008842c0`).
//! - The rest: the last-seen time's test and store (`00881c90`, `00881d10`), the base's barter gold
//!   and class (`00884320`, `00884350`), and the body part test that sets the process's cached flag
//!   0x4000 (`008847c0`, `00884880`, `008848c0`) and the clear of that flag (`008848e0`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the forms' package and AI form
//! getters, the extra data's base form, package and clearing flag, the AI queries' package type,
//! parent cell and location, the pathing family's point and request functions, the dispatch
//! family's point scale, the game update's interior test, the draw family's false answer). Every
//! slot is called through the slot, and every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Most floats are moved: a float the exe loads with `FLD` and stores again is quieted
//! (`x87_quiet_bits`), a result in `ST0` stored as a float is `x87_store32`, and the compares are the
//! exe's on the values it holds. `00881860` computes: the two radii's sum stored as a float, its
//! square times 1.5 twice before the compare, and its products with 1.5 and 3.0 stored as floats,
//! each one x87 operation at the running thread's precision (`x87_add`, `x87_mul`).

use super::{
    actor_core_values, actor_frame, actor_p3, actor_p6b, actor_step, actor_steps, actor_update,
    movement, FAMILY,
};
use crate::{ai_queries, dispatch, draw, extra_data, forms, game_update, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The calendar singleton.
const CALENDAR: u32 = 0x011d_e7b8;
/// The data handler (`004226e0` is asked of it).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The form the package's location reference is compared with in `00881860`.
const LOCATION_FORM: u32 = 0x011c_a248;
/// The exe's constants: -1.0 as a float, 0.0, 1.5 and 3.0 as doubles.
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_AND_HALF_DOUBLE: u32 = 0x0101_6ff0;
const THREE_DOUBLE: u32 = 0x0102_1928;
/// The actor's process (+0x68) and its last-seen time (+0x120); the player's package it waits on
/// (+0x208).
const PROCESS: u32 = 0x68;
const LAST_SEEN: u32 = 0x120;
const PLAYER_WAIT_PACKAGE: u32 = 0x208;

/// Callees by address: `Calendar::GetHour` and its time stamp, the reference's extra data list,
/// the world space, `PathingLocation`'s constructor and destructor, the point search near a
/// location, the horizontal length, the close-point request's radius, the location's type, the
/// pathing singleton's move and finish, the two block tests, `PlayerCharacter::IsPipboyActive`,
/// the last-seen interval, the encounter zone and its flag, and
/// `CombatFormulas::GetBodyPartCondition`.
const CALENDAR_HOUR: u32 = 0x0086_7da0;
const CALENDAR_STAMP: u32 = 0x0086_7e30;
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const WORLD_SPACE: u32 = 0x0057_5d70;
const PATHING_LOCATION_NEW: u32 = 0x006d_ce10;
const PATHING_LOCATION_DELETE: u32 = 0x004f_f7e0;
const FIND_POINT_NEAR: u32 = 0x006d_4570;
const LENGTH_2D: u32 = 0x0045_7910;
const REQUEST_SET_RADIUS: u32 = 0x0050_7610;
const LOCATION_TYPE: u32 = 0x0067_8ca0;
const PATHING_ORDER_MOVE: u32 = 0x0087_b650;
const PATHING_ORDER_FINISH: u32 = 0x0087_b190;
const BLOCK_TEST_A: u32 = 0x0043_7bf0;
const BLOCK_TEST_B: u32 = 0x0043_7bd0;
const PIPBOY_ACTIVE: u32 = 0x0096_7ae0;
const LAST_SEEN_INTERVAL: u32 = 0x0052_6100;
const ENCOUNTER_ZONE: u32 = 0x0056_7d20;
const ENCOUNTER_ZONE_FLAG: u32 = 0x0052_6320;
const BODY_PART_CONDITION: u32 = 0x0064_6800;
/// JIP LN NVSE's "AI Z fix" seam in `00881860`: the move direction's height set to 0.
const Z_FLATTEN_SEAM: u32 = 0x0088_1a9c;

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// A package's type (`0041ca90`).
fn package_type(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

/// `TESPackage::IsInterruptPackage` (`00678610`).
fn is_interrupt(e: &mut Engine, package: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0067_8610,
        forms::package::is_interrupt_package(e, package)
    )
}

/// The package of the actor's extra data list (`005d43c0`, then `0041cb10`).
fn extra_package(e: &mut Engine, actor: u32) -> u32 {
    let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, list)
    )
}

/// The process's current package (its slot 0x22c).
fn process_package(e: &mut Engine, process: u32) -> u32 {
    e.vcall(process, 0x22c, &[]).u32()
}

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// Copies three words (a `NiPoint3`).
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// `NiPoint3::operator-` (`00439ef0`): `this - other` into `out`, which it returns.
fn point_subtract(e: &mut Engine, this: u32, out: u32, other: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(this), Ptr::new(out), Ptr::new(other))
    )
    .addr()
}

/// `TESPackage::GetLocationReference` (`00676140`).
fn location_reference(e: &mut Engine, package: u32, actor: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0067_6140,
        forms::package_place::location_reference(e, package, actor)
    )
}

/// `TESPackage::GetLocationCell` (`00675c20`).
fn location_cell(e: &mut Engine, package: u32, actor: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0067_5c20,
        forms::package_place::location_cell(e, package, actor)
    )
}

/// `TESPackage::GetLocationCoord` (`00675de0`): the location's point in `out`, which it returns.
fn location_coord(e: &mut Engine, package: u32, out: u32, actor: u32) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0067_5de0,
        forms::package_place::location_coord(e, package, out, actor)
    )
}

/// The package's location (`0055b980`, its word +0x2c).
fn package_location(e: &mut Engine, package: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, package)
    )
}

/// A reference's parent cell (`008d6f30`, its word +0x40).
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

/// Whether a cell is interior (`00425fd0`).
fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

/// `Actor::GetRadius` (`008be1b0`), the value it leaves in `ST0`.
fn radius(e: &mut Engine, actor: u32) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x008b_e1b0,
        actor_p6b::radius(e, Ptr::new(actor))
    ))
}

// ---- The packages ------------------------------------------------------------------------------

// Typed from 00881450
/// `Actor::GetPackage` (Xbox PDB): the reference's current package (`0047f520`).
pub fn package(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        forms::FAMILY,
        0x0047_f520,
        forms::ai_form::current_package(e, this.addr())
    )
}

// Typed from 00881470
/// `Actor::GetMissedPacks` (Xbox PDB, `thiscall`, `RET 8`): the reference's missed packages
/// (`0047f590`) with `value`, `since` and the calendar's hour, both floats moved through the x87
/// stack (the hour stored as a float first).
pub fn missed_packs(e: &mut Engine, this: Ptr, value: u32, since: f32) {
    let hour = x87_store32(e.call(CALENDAR_HOUR, &args![CALENDAR]).f64());
    let hour = f32::from_bits(x87_quiet_bits(hour));
    let since = f32::from_bits(x87_quiet_bits(since.to_bits()));
    typed_call!(
        forms::FAMILY,
        0x0047_f590,
        forms::ai_form::missed_packages(e, this.addr(), value, since, hour)
    );
}

// Typed from 008814b0
/// `Actor::GetCurrentEditorPackage` (Xbox PDB): 0 without a process; otherwise the process's
/// package (slot 0x22c) unless it is missing or an interrupt package, then the package of the
/// reference's extra data.
pub fn current_editor_package(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    let package = process_package(e, process_of(e, actor));
    if package != 0 && !is_interrupt(e, package) {
        return package;
    }
    extra_package(e, actor)
}

// Typed from 00881510
/// `Actor::GetPackageSetAsPcurrent` (Xbox PDB): the process's package (slot 0x22c; 0 without a
/// process), the package of the reference's extra data in place of an interrupt package.
pub fn package_set_as_current(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    let mut package = 0;
    if process_of(e, actor) != 0 {
        package = process_package(e, process_of(e, actor));
    }
    if package != 0 && is_interrupt(e, package) {
        package = extra_package(e, actor);
    }
    package
}

// Typed from 00881620
/// `Actor::SetCurrentTarget` (Xbox PDB, `RET 4`): with a process, its slot 0x12c with `target`.
pub fn set_current_target(e: &mut Engine, this: Ptr, target: u32) {
    let actor = this.addr();
    if process_of(e, actor) != 0 {
        e.vcall(process_of(e, actor), 0x12c, &args![target]);
    }
}

// Typed from 00881650
/// `Actor::GetCurrentPackageTarget` (Xbox PDB): 0 without a process, else the word +8 of the
/// process's block at +4 (`0044ddc0`).
pub fn current_package_target(e: &mut Engine, this: Ptr) -> u32 {
    let process = process_of(e, this.addr());
    if process == 0 {
        return 0;
    }
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, process.wrapping_add(4))
    )
}

// Typed from 00881680
/// `Actor::EndInterruptPackage` (Xbox PDB, `RET 4`): with a process, the actor's slot 0x288 unless
/// `keep_idle`; the player stops waiting on the process's package (slot 0x22c, the player's
/// +0x208); the process's running package (slot 0x20c) ends (slot 0x214) unless it is of type 0x1a,
/// or of type 0x1c with `keep_idle`. An interrupt package then ends: a type-0x17 one's count at
/// +0x98 loses 1 ([`add_to_count`]), `Actor::ClearInCombat(1)`, the actor's slot 0x4c with 0, the
/// process's slots 0x234 and 0x714 with the actor, and its slot 0x24 with the actor and 0 when the
/// process is left with no package and the data handler is not clearing its data. When either
/// ended, `Actor::EndMovement`. The process is read afresh for each slot, as the exe reads it.
pub fn end_interrupt_package(e: &mut Engine, this: Ptr, keep_idle: bool) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    if !keep_idle {
        e.vcall(actor, 0x288, &[]);
    }
    let package = process_package(e, process_of(e, actor));
    let player = e.mem.u32(PLAYER);
    if package == e.mem.u32(player.wrapping_add(PLAYER_WAIT_PACKAGE)) {
        let player = e.mem.u32(PLAYER);
        e.mem.set_u32(player.wrapping_add(PLAYER_WAIT_PACKAGE), 0);
    }
    let mut ended = false;
    let running = e.vcall(process_of(e, actor), 0x20c, &[]).u32();
    if running != 0
        && (!keep_idle || package_type(e, running) != 0x1c)
        && package_type(e, running) != 0x1a
    {
        e.vcall(process_of(e, actor), 0x214, &[]);
        ended = true;
    }
    if package != 0 && is_interrupt(e, package) {
        if package_type(e, package) == 0x17 {
            typed_call!(FAMILY, 0x0088_1830, add_to_count(e, Ptr::new(package), -1));
        }
        typed_call!(
            FAMILY,
            0x008a_08e0,
            actor_p3::actor_clear_in_combat(e, Ptr::new(actor), 1u8)
        );
        e.vcall(actor, 0x4c, &args![0u32]);
        e.vcall(process_of(e, actor), 0x234, &[]);
        e.vcall(process_of(e, actor), 0x714, &args![actor]);
        if process_package(e, process_of(e, actor)) == 0 {
            let handler = e.mem.u32(DATA_HANDLER);
            let clearing = typed_call!(
                extra_data::FAMILY,
                0x0042_26e0,
                extra_data::followers::clearing_data(e, handler)
            );
            if clearing == 0 {
                e.vcall(process_of(e, actor), 0x24, &args![actor, 0u32]);
            }
        }
        ended = true;
    }
    if ended {
        typed_call!(
            FAMILY,
            0x0087_faa0,
            actor_core_values::end_movement(e, Ptr::new(actor))
        );
    }
}

// Typed from 00881830
/// `delta` added to the word at +0x98 of a package (`RET 4`; wraps).
pub fn add_to_count(e: &mut Engine, this: Ptr, delta: i32) {
    let at = this.addr().wrapping_add(0x98);
    let value = e.mem.u32(at);
    e.mem.set_u32(at, value.wrapping_add_signed(delta));
}

// Typed from 008840d0
/// Bit 0 of a package's flag word (+0x1c; `SETNZ`).
pub fn package_flag_1(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x1c)) & 1 != 0
}

// Typed from 008840f0
/// Bit 0x200 of a package's flag word (+0x1c; `SETNZ`).
pub fn package_flag_200(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x1c)) & 0x200 != 0
}

// ---- The movement ------------------------------------------------------------------------------

// Typed from 00881860
/// Moves the actor toward a navmesh point near it (`RET 4`, `AL`): true when it did. Unless
/// `force`, nothing for an actor that cannot move ([`can_move`]), only swims (`0087f570`) or whose
/// slot 0x4b4 says so. The process's package (slot 0x22c) may refuse: when its slot 0x13c accepts
/// the actor, a type-6 package whose location reference's form is the global one, or a package
/// whose location is of type 3 with no radius for the actor (`00676280`). Otherwise the actor's
/// position goes onto the navmesh (`006d6f80`) and, when a point near that location is found
/// (`006d4570`), toward it by the actor's radius when the horizontal distance is less (the
/// direction's height set to 0 unless JIP LN's seam keeps it). When the actor is closer to the
/// player than 1.5 times the sum of their radii, a close-point request for the player is made.
/// The move goes to the pathing singleton when `008c7aa0` says so, else to the actor's slot 0x2a8.
/// The locals sit in a frame laid out as the exe's (its offsets from `EBP - 0x160`).
pub fn move_to_navmesh_point(e: &mut Engine, this: Ptr, force: bool) -> bool {
    let actor = this.addr();
    let blocked = !typed_call!(FAMILY, 0x0088_43a0, can_move(e, this))
        || typed_call!(FAMILY, 0x0087_f570, actor_steps::swims_only(e, this))
        || e.vcall(actor, 0x4b4, &[]).bool();
    if blocked && !force {
        return false;
    }
    let mut proceed = true;
    let package = if process_of(e, actor) != 0 {
        process_package(e, process_of(e, actor))
    } else {
        0
    };
    if package != 0 {
        let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
        if e.vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
            .bool()
        {
            let mut refused = false;
            if package_type(e, package) == 6 && location_reference(e, package, actor) != 0 {
                let reference = location_reference(e, package, actor);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                if form == e.mem.u32(LOCATION_FORM) {
                    proceed = false;
                    refused = true;
                }
            }
            if !refused && package_location(e, package) != 0 {
                let location = package_location(e, package);
                if e.call(LOCATION_TYPE, &args![location]).i32() == 3
                    && typed_call!(
                        forms::FAMILY,
                        0x0067_6280,
                        forms::package_place::location_radius_for(e, package, actor)
                    ) == 0
                {
                    proceed = false;
                }
            }
        }
    }
    if !proceed {
        return false;
    }
    e.with_stack(0x160, |e, frame| {
        let at = |ebp_offset: u32| frame.addr() + 0x160 - ebp_offset;
        let pathing_location = at(0x74);
        let path_point = at(0x4c);
        let path_point_position = at(0x40);
        let target = at(0x34);
        let to_player = at(0x28);
        let direction = at(0x84);
        let scaled = at(0x148);
        let sum = at(0x154);
        let request = at(0x13c);

        let position = e.vcall(actor, 0x1f4, &[]).u32();
        copy_point(e, position, target);
        let position = e.vcall(actor, 0x1f4, &[]).u32();
        let cell = parent_cell(e, actor);
        let world_space = e.call(WORLD_SPACE, &args![actor]).u32();
        let found = typed_call!(
            pathing::FAMILY,
            0x006d_6f80,
            pathing::pathfind_solvers_c::find_closest_point_on_navmesh(
                e,
                world_space,
                cell,
                Ptr::new(position),
                Ptr::new(target)
            )
        );
        if found {
            e.call(
                PATHING_LOCATION_NEW,
                &args![pathing_location, target, actor],
            );
            typed_call!(
                pathing::FAMILY,
                0x006a_0480,
                pathing::pov::vertex_new(e, Ptr::new(path_point))
            );
            let own = x87_store32(radius(e, actor));
            let has_point = e
                .call(FIND_POINT_NEAR, &args![pathing_location, own, path_point])
                .bool();
            if has_point {
                point_subtract(e, target, direction, path_point_position);
                if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
                    || e.site(Z_FLATTEN_SEAM, &[direction]).is_none()
                {
                    e.mem.set_u32(direction + 8, 0);
                }
                let length = x87_store32(e.call(LENGTH_2D, &args![direction]).f64());
                if x87_load32(length) < radius(e, actor) {
                    let own = f32::from_bits(x87_store32(radius(e, actor)));
                    let scaled_point = typed_call!(
                        dispatch::FAMILY,
                        0x0045_bb20,
                        dispatch::math::times(e, Ptr::new(direction), Ptr::new(scaled), own)
                    );
                    let moved = typed_call!(
                        pathing::FAMILY,
                        0x0043_9e90,
                        pathing::point::add(
                            e,
                            Ptr::new(path_point_position),
                            Ptr::new(sum),
                            scaled_point
                        )
                    );
                    copy_point(e, moved.addr(), target);
                }
            }
            e.call(PATHING_LOCATION_DELETE, &args![pathing_location]);
        }
        let player = e.mem.u32(PLAYER);
        let player_position = e.vcall(player, 0x1f4, &[]).u32();
        point_subtract(e, target, to_player, player_position);
        let player_radius = radius(e, player);
        let own_radius = radius(e, actor);
        let reach = x87_store32(x87_add(own_radius, player_radius));
        let distance = typed_call!(
            pathing::FAMILY,
            0x004a_7290,
            pathing::point::length_squared(e, Ptr::new(to_player))
        );
        let one_and_half = double_at(e, ONE_AND_HALF_DOUBLE);
        let reach_value = x87_load32(reach);
        let limit = x87_mul(
            x87_mul(x87_mul(reach_value, x87_m32(reach)), one_and_half),
            one_and_half,
        );
        if limit > f64::from(distance) {
            typed_call!(
                pathing::FAMILY,
                0x006e_3f30,
                pathing::requests::close_point_new(e, Ptr::new(request))
            );
            typed_call!(
                pathing::FAMILY,
                0x006e_29f0,
                pathing::requests::fill_from_actor(e, Ptr::new(request), player)
            );
            let inner = x87_quiet_bits(x87_store32(x87_mul(reach_value, one_and_half)));
            e.call(REQUEST_SET_RADIUS, &args![request, inner]);
            let three = double_at(e, THREE_DOUBLE);
            let outer = x87_quiet_bits(x87_store32(x87_mul(reach_value, three)));
            typed_call!(
                pathing::FAMILY,
                0x006e_5ee0,
                pathing::requests::opt_set_max(e, Ptr::new(request), f32::from_bits(outer))
            );
            typed_call!(
                pathing::FAMILY,
                0x006d_33c0,
                pathing::pathfind_solvers_c::random_point_near_origin(
                    e,
                    Ptr::new(request),
                    Ptr::new(target)
                )
            );
            typed_call!(
                pathing::FAMILY,
                0x006d_ad70,
                pathing::pathfind_solvers_a::request_base_destruct(e, Ptr::new(request))
            );
        }
        if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
            let singleton = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
            e.call(PATHING_ORDER_MOVE, &args![singleton, actor, target]);
            let singleton = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
            e.call(PATHING_ORDER_FINISH, &args![singleton, actor]);
        } else {
            e.vcall(actor, 0x2a8, &args![target]);
        }
    });
    true
}

// Typed from 008843a0
/// `Actor::CanMove` (Xbox PDB, `AL`): false when the actor's slot 0x234 or 0x22c with 0 says so,
/// its anim action is 12 or 13, its slot 0x230 says so, either block test (`00437bf0`,
/// `00437bd0`) holds, its slot 0x214 answers a word, or it is the player with the Pip-Boy up.
pub fn can_move(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.vcall(actor, 0x234, &[]).bool() || e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return false;
    }
    let action = typed_call!(FAMILY, 0x008a_7570, actor_steps::anim_action(e, this));
    if (12..=13).contains(&action) {
        return false;
    }
    if e.vcall(actor, 0x230, &[]).bool() {
        return false;
    }
    if e.call(BLOCK_TEST_A, &args![actor]).bool() || e.call(BLOCK_TEST_B, &args![actor]).bool() {
        return false;
    }
    if e.vcall(actor, 0x214, &[]).u32() != 0 {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    if actor == player {
        let player = e.mem.u32(PLAYER);
        if e.call(PIPBOY_ACTIVE, &args![player]).bool() {
            return false;
        }
    }
    true
}

// Typed from 00884480
/// `Actor::CanSpeak` (Xbox PDB, `AL`): false when the actor's slot 0x234, 0x22c with 0 or 0x230
/// says so, or the block test `00437bd0` holds.
pub fn can_speak(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if e.vcall(actor, 0x234, &[]).bool() || e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return false;
    }
    if e.vcall(actor, 0x230, &[]).bool() {
        return false;
    }
    !e.call(BLOCK_TEST_B, &args![actor]).bool()
}

// Typed from 00884730
/// `Actor::IsRunning` (Xbox PDB, `AL`): bit 0x200 of the mover's flags ([`actor_frame::mover_flags`]).
pub fn is_running(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, this)) & 0x200 != 0
}

// Typed from 00884750
/// False when `0047c850` (the false answer) holds, the anim action is 7, or the actor is the player
/// with a process whose slot 0x404 says so; true otherwise (`AL`).
pub fn not_blocking(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, actor)
    ) {
        return false;
    }
    if typed_call!(FAMILY, 0x008a_7570, actor_steps::anim_action(e, this)) == 7 {
        return false;
    }
    if actor == e.mem.u32(PLAYER)
        && process_of(e, actor) != 0
        && e.vcall(process_of(e, actor), 0x404, &[]).bool()
    {
        return false;
    }
    true
}

// Typed from 00884110
/// `Actor::IsEscorterBehind` (Xbox PDB, `AL`): with a process whose package (slot 0x27c) is an
/// escort (type 2) and whose target (slot 0x128) is the player, whether the player's offset from
/// the package's location is shorter than the actor's own; false when the player's parent cell and
/// the package's location cell are both interior and differ. The locals sit in the frame the
/// translation lays out.
pub fn is_escorter_behind(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return false;
    }
    let package = e.vcall(process_of(e, actor), 0x27c, &[]).u32();
    let target = e.vcall(process_of(e, actor), 0x128, &[]).u32();
    if package == 0 || package_type(e, package) != 2 || target != e.mem.u32(PLAYER) {
        return false;
    }
    e.with_stack(0x60, |e, frame| {
        let own_offset = frame.addr();
        let target_offset = frame.addr() + 0x0c;
        let coord_a = frame.addr() + 0x18;
        let temp_a = frame.addr() + 0x24;
        let coord_b = frame.addr() + 0x30;
        let temp_b = frame.addr() + 0x3c;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, own_offset));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target_offset));
        if target == 0 {
            return false;
        }
        let coord = location_coord(e, package, coord_a, actor);
        let position = e.vcall(actor, 0x1f4, &[]).u32();
        let offset = point_subtract(e, position, temp_a, coord);
        copy_point(e, offset, own_offset);
        let coord = location_coord(e, package, coord_b, actor);
        let position = e.vcall(target, 0x1f4, &[]).u32();
        let offset = point_subtract(e, position, temp_b, coord);
        copy_point(e, offset, target_offset);
        let player = e.mem.u32(PLAYER);
        if parent_cell(e, player) != 0 {
            let cell = parent_cell(e, player);
            if is_interior(e, cell) && location_cell(e, package, actor) != 0 {
                let location = location_cell(e, package, actor);
                if is_interior(e, location) {
                    let location = location_cell(e, package, actor);
                    let player = e.mem.u32(PLAYER);
                    if location != parent_cell(e, player) {
                        return false;
                    }
                }
            }
        }
        let own_length = typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, Ptr::new(own_offset))
        );
        let target_length = typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, Ptr::new(target_offset))
        );
        f64::from(target_length) < f64::from(own_length)
    })
}

// Typed from 008842c0
/// `Actor::IsFollowing` (Xbox PDB, `AL`): the process's package (slot 0x27c) is a follow package
/// (type 1) that was not created at run time (`00674d40`).
pub fn is_following(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return false;
    }
    let package = e.vcall(process_of(e, actor), 0x27c, &[]).u32();
    package != 0
        && package_type(e, package) == 1
        && !typed_call!(
            forms::FAMILY,
            0x0067_4d40,
            forms::package::is_created(e, package)
        )
}

// ---- The rest ----------------------------------------------------------------------------------

// Typed from 00881c90
/// Whether the actor may be seen again at the time stamp `time` (`RET 4`, `AL`): true when it was
/// never seen (+0x120 is 0); otherwise only when `time` is later and the time since exceeds the
/// interval (`00526100`), unless the reference's encounter zone has its flag (all unsigned).
pub fn may_be_seen_again(e: &mut Engine, this: Ptr, time: u32) -> bool {
    let actor = this.addr();
    let last_seen = e.mem.u32(actor.wrapping_add(LAST_SEEN));
    if last_seen == 0 {
        return true;
    }
    if time > last_seen {
        let elapsed = time.wrapping_sub(last_seen);
        if elapsed > e.call(LAST_SEEN_INTERVAL, &[]).u32() {
            let zone = e.call(ENCOUNTER_ZONE, &args![actor]).u32();
            return zone == 0 || !e.call(ENCOUNTER_ZONE_FLAG, &args![zone]).bool();
        }
    }
    false
}

// Typed from 00881d10
/// The calendar's time stamp (`00867e30`) stored as the actor's last-seen time (+0x120).
pub fn note_last_seen(e: &mut Engine, this: Ptr) {
    let stamp = e.call(CALENDAR_STAMP, &args![CALENDAR]).u32();
    e.mem.set_u32(this.addr().wrapping_add(LAST_SEEN), stamp);
}

// Typed from 00884320
/// `Actor::GetBarterGoldBase` (Xbox PDB): the barter gold of the base form's actor data (+0x30,
/// `0047d3f0`), zero-extended.
pub fn barter_gold_base(e: &mut Engine, this: Ptr) -> u16 {
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, this.addr())
    );
    typed_call!(
        forms::FAMILY,
        0x0047_d3f0,
        forms::actor_base_data::bartergold(e, base.wrapping_add(0x30))
    )
}

// Typed from 00884350
/// `Actor::GetClass` (Xbox PDB): with the actor's slot 0x218 true and a base form (`007af430`), the
/// form's class (`00502430`, its word +0x130); 0 otherwise.
pub fn class(e: &mut Engine, this: Ptr) -> u32 {
    if e.vcall(this.addr(), 0x218, &[]).bool() {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if form != 0 {
            return typed_call!(
                FAMILY,
                0x0050_2430,
                actor_step::fire_node(e, Ptr::new(form))
            );
        }
    }
    0
}

// Typed from 008847c0
/// On the actor's second actor value owner (`this`, the actor's +0xa8; the owner at `this - 4`,
/// null for a null actor): true when the body part conditions 0x1d and 0x1e
/// (`CombatFormulas::GetBodyPartCondition`, `ST0`) both equal the exe's 0.0, or the owner's slot 8 answers a
/// word for actor value 0x48 (`AL`). The result goes into the process's cached values with their
/// flag 0x4000 ([`set_cached_byte`]) when the actor has a process (`this - 0x40`).
pub fn parts_down(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    let owner = |at: u32| if at == 0xa8 { 0 } else { at.wrapping_sub(4) };
    let zero = double_at(e, ZERO_DOUBLE);
    let mut result = false;
    let first = e
        .call(BODY_PART_CONDITION, &args![owner(at), 0x1du32, 0u32])
        .f64();
    let both_zero = first == zero && {
        let second = e
            .call(BODY_PART_CONDITION, &args![owner(at), 0x1eu32, 0u32])
            .f64();
        second == zero
    };
    if both_zero || e.vcall(at.wrapping_sub(4), 8, &args![0x48u32]).u32() != 0 {
        result = true;
    }
    let process = e.mem.u32(at.wrapping_sub(0x40));
    if process != 0 {
        typed_call!(
            FAMILY,
            0x0088_4880,
            set_cached_byte(e, Ptr::new(process), u8::from(result))
        );
    }
    result
}

// Typed from 00884880
/// With cached values (+0x2c), `value` in their byte +0x40 and their flag 0x4000 set
/// ([`set_cached_flags`]; `RET 4`).
pub fn set_cached_byte(e: &mut Engine, this: Ptr, value: u8) {
    let block = e.mem.u32(this.addr().wrapping_add(0x2c));
    if block != 0 {
        e.mem.set_u8(block.wrapping_add(0x40), value);
        let block = e.mem.u32(this.addr().wrapping_add(0x2c));
        typed_call!(
            FAMILY,
            0x0088_48c0,
            set_cached_flags(e, Ptr::new(block), 0x4000)
        );
    }
}

// Typed from 008848c0
/// The bits of `mask` set in the cached values' flag word (+0x44; `RET 4`).
pub fn set_cached_flags(e: &mut Engine, this: Ptr, mask: u32) {
    let at = this.addr().wrapping_add(0x44);
    let flags = e.mem.u32(at);
    e.mem.set_u32(at, flags | mask);
}

// Typed from 008848e0
/// With a process that has cached values ([`movement::word_2c_set`]), their flag 0x4000 cleared
/// ([`actor_steps::clear_process_cached_flags`]).
pub fn clear_process_flag_4000(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) != 0
        && typed_call!(
            FAMILY,
            0x0088_4920,
            movement::word_2c_set(e, Ptr::new(process_of(e, actor)))
        )
    {
        typed_call!(
            FAMILY,
            0x0088_4940,
            actor_steps::clear_process_cached_flags(e, Ptr::new(process_of(e, actor)), 0x4000)
        );
    }
}
