//! The AI family: the game's AI code (the `fallout/ai` source units: the actors, their processes,
//! packages, combat and the player character), turned native file by file. Each module is one
//! source unit's functions, registered at their exe addresses over the translations in
//! `engine-fallout-ai`.
//!
//! - [`actor_frame`]: the actors' per-frame bodies the process lists' passes call (`Actor`,
//!   `MobileObject`, `HighProcess`, `MiddleHighProcess`, `PlayerCharacter`, `ActorMover`): the
//!   actor's update with the frame time, the step of an actor that is not the player, the
//!   animation step and its movement without a world update, the swimming flag, the actor values
//!   and the modified value, the knock-down test, and the one-load getters those ask.
//! - [`actor_step`]: the actors' per-frame step after the draw on main (the process lists' ragdoll
//!   and process step, `009781d0`): the actor's pending animation and equipment actions, the
//!   `HighProcess` bodies the step reaches through the process's slots (the expired detection
//!   event, the 3D model update, the light value, the weapon's reparent, the fade) with the
//!   one-load getters and setters they ask, the target notice after a 3D update, the muzzle
//!   flashes (each flash's update, position and firing, the process lists' own),
//!   `Actor::GetFireNode`, the ragdoll controller's flag and an explosion's 3D step.
//! - [`actor_steps`]: what `Actor::Update` asks each frame (the process's cached flags' clear, the
//!   one-store setters, the anim action and its attack and block tests, `Actor::SetBlock`,
//!   `HighProcess::SetActorsAnimation`, the swimming tests, the water's depth, the player's
//!   radiation step and combat bytes, the dialogue test against the player) and the small getters
//!   the per-frame AI asks most beside it.
//! - [`actor_update`]: the high-process actors' per-frame update's callees (the P1 stage): the AI task
//!   manager's test of the running thread, `Actor::UpdateMagic`, the timed update of an actor that
//!   is not the player (the mover's elapsed time and the creature's movement sound),
//!   `HighProcess::RandomlyPlaySpecialIdles` and `CheckforNewPackage`, `Actor::CanUseIdle`,
//!   `IsAtPoint`, `GetHeight` and `IsEating`, `HighProcess::RemoveDetectionActor` (the list's
//!   removal stays a call by address), and the one-load getters and setters those and
//!   `HighProcess::Update` ask.
//! - [`actor_package`]: `ActorPackage` (its Xbox PDB source unit): the package record a process
//!   holds (the current one is embedded in every process): its clear, its start from a package,
//!   its move, its reference count, its save and load (the save/load game's and a buffer's) and
//!   its flags; with the data's delete and the deleted reference handler its code shares.
//! - [`base_process`]: `BaseProcess` (its Xbox PDB source unit): the defaults every process
//!   class keeps in its vtable (the stubs that answer false, 0, -1 or 0.0 and those that do
//!   nothing), the embedded current package's getters and setters, the destructor, `Copy`, the
//!   save and load of the process block and the breath timer.
//! - [`low_process`]: `LowProcess` (its Xbox PDB source unit), parts 1 to 6: the process lock map,
//!   the processed date's parts, the flags and timers, the target and location setters and
//!   `ResetTarget`, the damage modifier, the package tests, starts, schedule and done step, the
//!   greeting, the procedure index steps, the patrol, the clear of the current data, the level
//!   copy, the time update, the door lock and unlock callbacks, the small procedure steps, the
//!   acquire lists' release and clears, the time delta, the flee, pursue, remove-worn and sandbox
//!   procedures, the current destination, the loads' resolves and the package's extra data; the
//!   actor values, the destructors and the save, load and revert of the process block; the
//!   current destination's reference, point and radius, the location callback, the object test
//!   and the combat, alarm, follow, escort follow, acquire list, acquire, ambush and guard
//!   procedures; the followers' update, the package's location as a reference, the patrol's travel
//!   step, the guard's travel, the escort, the activate procedure, the acquire callback and the
//!   missed packages.
//! - [`middle_low_process`]: `MiddleLowProcess` (its Xbox PDB source unit): the temporary and
//!   damage modifiers on top of `LowProcess`'s actor values, the hourly package check, the combat
//!   rounds, `Update` (the package's procedure actions), the destructors, the copy and the save,
//!   load and revert of its part of the process; and `Calendar::GetDay`, which the processes ask.
//! - [`mobile_object`]: `MobileObject` (its Xbox PDB source unit): `MobileObject::Move` (the move
//!   `Actor::Move` and the projectiles make each frame: the controller's step, the warp onto the
//!   navmesh, the ground), the character controller's flag tests and setters, the controller and
//!   process level getters, the dialogue with the player test and the unit's one-store setters.
//! - [`movement`]: the actors' movement and the getters the per-frame AI asks most: `Actor::Move`,
//!   `MobileObject`'s location set, looking angle, heading, controller word and process vectors,
//!   the combat target map's attacker array, `NiPointer`'s assignment, the processes' and
//!   actors' one-load getters, the running procedure index and sit/sleep state, the mover's
//!   pathing tests, `Actor::GetHeading`, a creature's actor values and the modifier lookups.
//! - [`movement_step`]: the actor's movement step (slot 0x348, which AI thread 2's movement pass
//!   calls for every actor: the move along the mover's path through `Actor::Move`, the level of
//!   detail, the death ragdoll, the turret's collision re-sync) with the bip blend step, the
//!   controller's flag setters and the constraint handles' helpers.
//! - [`process_lists`]: `ProcessLists` (its Xbox PDB source unit): the passes AI threads 1 and 2
//!   make over the high-process actors each frame: the level-0 update with the followers (and its
//!   temporary change list, the package check's test, the excess dead and the two
//!   the AI task manager's byte setters), the animation step, the slot-0x350 pass and its task,
//!   `Actor::Update` for the actors to process, the player's followers check, the movement,
//!   ragdoll, magic and detection passes, the temporary change list's followers, the fade-in skip,
//!   a visitor over one level and the actors close to the player's insert, sort and rebuild.
//!   (The main thread's passes are the process family's.)
//!
//! Reached: each stays registered at its exe address, so the translations' calls by address and
//! the vtable slots that hold them reach the typed functions; between them the calls are typed
//! calls, and a virtual call whose slot holds one of them (the process classes' own slots, read
//! from their vtables) is made as that typed call. A slot holding anything else is called through
//! the slot, as the exe calls it.
//!
//! Stage 1: the objects stay in guest memory where the game made them. **Threads and floats.** The
//! process code runs on main and on the AI threads, so the row is [`Threads::Both`] and the tests
//! compare under both control words. Most floats here are moved, not computed (a load that quiets a
//! signalling NaN, a sign flip, a zero, the calendar's hour stored as a float, an integer stored as
//! a float). The few computed ones follow the float rule (`crate::native`): a sum stored as a float
//! is one double sum rounded to a float, which is the exe's result at either precision for the
//! float-valued operands it gets; a product or quotient that is compared or truncated before any
//! store is a float operation on main (24 bits) and a double one on the AI threads (53 bits).

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod actor_frame;
pub mod actor_package;
pub mod actor_step;
pub mod actor_steps;
pub mod actor_update;
pub mod base_process;
pub mod low_process;
pub mod middle_low_process;
pub mod mobile_object;
pub mod movement;
pub mod movement_step;
pub mod process_lists;
pub mod run_008c51f0;
pub mod run_008c6e90;
pub mod run_008c7790;
pub mod run_008caa70;
pub mod run_008ce180;
pub mod run_008cfbc0;
pub mod run_008d05c0;
pub mod run_008d10e0;
pub mod run_008d1b30;
pub mod run_008d40e0;
pub mod run_009ab9c0;
pub mod run_009b30b0;
pub mod run_009b36f0;
pub mod run_009b7a20;
pub mod run_009b88e0;
pub mod run_009ba550;
pub mod run_009baee0;
pub mod run_009bb940;
pub mod run_009c6380;
pub mod run_009c6490;
pub mod run_009ca4a0;
pub mod run_009cbad0;
pub mod run_009cc0c0;
pub mod run_009d0890;
pub mod run_009d2520;

/// This family's bit: what each `typed_call!` of it names (39).
pub const FAMILY: FamilyId = FamilyId::new(39);

/// `NV_TYPED=ai`. A plain native conversion proved by its differential tests, so on unless
/// `NV_TYPED` says otherwise.
pub static AI: Family = Family {
    name: "ai",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1280, base_process::empty_name(Ptr) -> u32),
        entry!(0x0086_7d60, middle_low_process::calendar_day(Ptr) -> u32),
        entry!(0x008c_51f0, run_008c51f0::dispel_summon_effects(Ptr) -> bool),
        entry!(0x008c_5330, run_008c51f0::clear_4c(Ptr)),
        entry!(0x008c_5350, run_008c51f0::radiation_stage_change(u32, u32, f32, f32)),
        entry!(0x008c_5610, run_008c51f0::stage_change_1(u32, u32, f32, f32)),
        entry!(0x008c_5890, run_008c51f0::stage_change_2(u32, u32, f32, f32)),
        entry!(0x008c_5b10, run_008c51f0::stage_change_3(u32, u32, f32, f32)),
        entry!(0x008c_5d90, run_008c51f0::build_and_forward(Ptr, u32)),
        entry!(0x008c_5df0, run_008c51f0::forward_to_object(Ptr, u32)),
        entry!(0x008c_5e20, run_008c51f0::start_values(Ptr) -> Ptr),
        entry!(0x008c_5e70, actor_package::destroy_data(Ptr)),
        entry!(0x008c_5ec0, actor_package::handle_deleted_reference(Ptr, u32)),
        entry!(0x008c_5ef0, actor_package::clear(Ptr)),
        entry!(0x008c_6030, actor_package::dec_ref_count(Ptr) -> u32),
        entry!(0x008c_6060, actor_package::null_instance_data(Ptr)),
        entry!(0x008c_6080, actor_package::init_from_package(Ptr, Ptr, u32)),
        entry!(0x008c_6100, actor_package::inc_ref_count(Ptr) -> u32),
        entry!(0x008c_6130, actor_package::move_to(Ptr, Ptr)),
        entry!(0x008c_61a0, actor_package::save_size(Ptr, u32) -> u32),
        entry!(0x008c_6250, actor_package::save(Ptr, u32)),
        entry!(0x008c_6320, actor_package::load_game(Ptr, u32, u32)),
        entry!(0x008c_64d0, actor_package::init_load_game(Ptr, u32, u32)),
        entry!(0x008c_65a0, actor_package::revert_unused(Ptr, u32)),
        entry!(0x008c_65d0, actor_package::save_game(Ptr, Ptr)),
        entry!(0x008c_6730, actor_package::load_game_buffer(Ptr, Ptr)),
        entry!(0x008c_6920, actor_package::set_flag(Ptr, u32, u8)),
        entry!(0x008c_6970, actor_package::init_load_game_buffer(Ptr, Ptr)),
        entry!(0x008c_6b00, actor_package::flag(Ptr, u32) -> u32),
        entry!(0x008c_6b20, actor_package::finish_load_game(Ptr, Ptr)),
        entry!(0x008c_6c80, actor_package::revert(Ptr, u32)),
        entry!(0x008c_6e90, run_008c6e90::construct(Ptr) -> Ptr),
        entry!(0x008c_6eb0, run_008c6e90::reset(Ptr)),
        entry!(0x008c_6f00, run_008c6e90::set_entry(Ptr, i32, f32)),
        entry!(0x008c_fbc0, run_008cfbc0::ray(Ptr, u32, u32, u32, u32, u32, u32, Ptr, bool) -> Ptr),
        entry!(0x008c_ffa0, run_008cfbc0::object_byte(Ptr) -> u8),
        entry!(0x008c_fff0, run_008cfbc0::fill_flag(Ptr, Ptr) -> Ptr),
        entry!(0x008d_0020, run_008cfbc0::push(Ptr, u32, u32, u32, u32, u32, u32, Ptr)),
        entry!(0x008d_01e0, run_008cfbc0::speed(Ptr) -> f32),
        entry!(0x008d_0200, run_008cfbc0::post_force(Ptr) -> u8),
        entry!(0x008d_0220, run_008cfbc0::set_post_force(Ptr, u8)),
        entry!(0x008d_0240, run_008cfbc0::clear_collidee(Ptr)),
        entry!(0x008d_0270, run_008cfbc0::construct_base(Ptr) -> Ptr),
        entry!(0x008d_02a0, run_008cfbc0::zero_vector(Ptr, Ptr, u32) -> Ptr),
        entry!(0x008d_02d0, base_process::last_time_detected(Ptr, u32, u32) -> f32),
        entry!(0x008d_02f0, base_process::false_6(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x008d_0300, base_process::false_2(Ptr, u32, u32) -> bool),
        entry!(0x008d_0310, base_process::shared_point_copy(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x008d_0340, base_process::zero_7(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x008d_0350, base_process::nothing_7(Ptr, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x008d_0370, base_process::false_1(Ptr, u32) -> bool),
        entry!(
            0x008d_0380,
            base_process::nothing_11(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x008d_0390, base_process::float_zero_2(Ptr, u32, u32) -> f32),
        entry!(0x008d_03a0, base_process::clear_current_package(Ptr)),
        entry!(0x008d_03c0, base_process::set_current_procedure_index(Ptr, u32)),
        entry!(0x008d_03e0, base_process::current_procedure_index(Ptr) -> u32),
        entry!(0x008d_0400, base_process::add_to_current_procedure_index(Ptr, u32)),
        entry!(0x008d_0420, base_process::nothing_8(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x008d_0430, base_process::running_package_word(Ptr) -> u32),
        entry!(0x008d_0450, base_process::procedure_index_running(Ptr) -> u32),
        entry!(0x008d_0470, base_process::set_procedure_index_running(Ptr, u32)),
        entry!(0x008d_04a0, base_process::add_to_procedure_index_running(Ptr, u32, u32)),
        entry!(0x008d_04d0, base_process::set_char_controller(Ptr, u32)),
        entry!(0x008d_04f0, base_process::nothing_6(Ptr, u32, u32, u32, u32, u32, u32)),
        entry!(0x008d_0500, base_process::nothing_5(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x008d_0510, base_process::false_4(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x008d_0520, base_process::false_3(Ptr, u32, u32, u32) -> bool),
        entry!(
            0x008d_0530,
            base_process::false_13(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> bool
        ),
        entry!(
            0x008d_0540,
            base_process::calculate_move_mode(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x008d_0560, base_process::zero_1(Ptr, u32) -> u32),
        entry!(0x008d_0570, base_process::minus_one_3(Ptr, u32, u32, u32) -> i32),
        entry!(0x008d_0580, base_process::float_zero_3(Ptr, u32, u32, u32) -> f32),
        entry!(0x008d_0590, base_process::sound_handle(Ptr, Ptr, u32) -> Ptr),
        entry!(0x008d_0610, base_process::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_0640, base_process::destructor(Ptr)),
        entry!(0x008d_0660, base_process::copy(Ptr, Ptr)),
        entry!(0x008d_0870, base_process::handle_deleted_reference(Ptr, u32)),
        entry!(0x008d_08b0, base_process::set_current_package(Ptr, u32, u32)),
        entry!(0x008d_08f0, base_process::weapon_last_pos(Ptr) -> u32),
        entry!(0x008d_0900, base_process::save_size(Ptr, u32, u32) -> u16),
        entry!(0x008d_0a10, base_process::save_game(Ptr, u32, u32)),
        entry!(0x008d_0bc0, base_process::load_game(Ptr, u32, u32, u32)),
        entry!(0x008d_0e60, base_process::init_load_game(Ptr, u32, u32, u32)),
        entry!(0x008d_0e80, base_process::finish_init_load_game(Ptr, u32, u32, u32)),
        entry!(0x008d_0f10, base_process::revert(Ptr, u32, u32)),
        entry!(0x008d_0f30, base_process::save_game_buffer(Ptr, u32)),
        entry!(0x008d_0f90, base_process::load_game_buffer(Ptr, u32)),
        entry!(0x008d_1000, base_process::init_load_game_buffer(Ptr, u32)),
        entry!(0x008d_1030, base_process::cached_values_out_of_date(Ptr)),
        entry!(0x008d_1050, base_process::finish_load_game(Ptr, u32)),
        entry!(0x008d_1070, base_process::revert_buffer(Ptr, u32)),
        entry!(0x008d_10c0, base_process::breath_timer(Ptr) -> f32),
        entry!(0x008d_10e0, run_008d10e0::construct_listener(Ptr, u32, u32) -> Ptr),
        entry!(0x008d_1130, run_008d10e0::delete_listener(Ptr, u32) -> Ptr),
        entry!(0x008d_1160, run_008d10e0::destroy_listener(Ptr)),
        entry!(0x008d_1180, run_008d10e0::reset_contacts(Ptr, u32, u32)),
        entry!(0x008d_12e0, run_008d10e0::contact_hit(u32, u32, u32, u32)),
        entry!(0x008d_14e0, run_008d10e0::arrow_contact(Ptr, u32)),
        entry!(0x008d_1550, run_008d10e0::move_this_thunk(Ptr, u32) -> u32),
        entry!(0x008d_15b0, run_008d10e0::add_to_process_list(u32)),
        entry!(0x008d_15d0, run_008d10e0::construct_distance_controller(Ptr) -> Ptr),
        entry!(0x008d_05c0, run_008d05c0::destroy_by_value(Ptr, u32, u32, u32, u32)),
        entry!(0x008d_05e0, run_008d05c0::empty_3(Ptr, u32, u32, u32)),
        entry!(0x008d_05f0, run_008d05c0::zero_float(Ptr, u32) -> f32),
        entry!(0x008d_1b30, run_008d1b30::timed_rotation(f32, Ptr) -> f32),
        entry!(0x008d_1cf0, run_008d1b30::value() -> f32),
        entry!(0x008d_1d00, run_008d1b30::time_left() -> f32),
        entry!(0x008d_1d10, run_008d1b30::set_values(f32, f32)),
        entry!(0x008d_40e0, run_008d40e0::is_child(Ptr, u8) -> bool),
        entry!(0x008d_41f0, run_008d40e0::flag_4_at_70(Ptr) -> bool),
        entry!(0x008d_4210, run_008d40e0::fill_missing_nodes(Ptr)),
        entry!(0x008d_4360, run_008d40e0::construct(Ptr) -> Ptr),
        entry!(0x008d_4380, run_008d40e0::forward(Ptr)),
        entry!(0x0090_7430, middle_low_process::damage_mod_actor_value(Ptr, u32, u32, i32)),
        entry!(0x0090_74f0, low_process::damage_modifier(Ptr, u8) -> f64),
        entry!(0x0090_7460, low_process::damage_mod_actor_value(Ptr, u32, u32, f32)),
        entry!(0x0090_7620, low_process::mod_essential_down_timer(Ptr)),
        entry!(0x0090_7510, low_process::copy_level(Ptr, Ptr)),
        entry!(0x0090_76a0, low_process::processed_day(Ptr) -> u32),
        entry!(0x0090_76c0, low_process::processed_month(Ptr) -> u32),
        entry!(0x0090_76e0, low_process::processed_year(Ptr) -> u32),
        entry!(0x0090_7700, low_process::set_current_package_from_schedule(Ptr, Ptr) -> bool),
        entry!(
            0x0090_7840,
            low_process::check_and_start_combat_controller_for_package(Ptr, Ptr, Ptr, u8) -> bool
        ),
        entry!(
            0x0090_78d0,
            low_process::should_use_combat_controller_for_package(Ptr, Ptr, u8) -> bool
        ),
        entry!(
            0x0090_7960,
            low_process::should_stop_combat_controller_to_finish_package(Ptr, u32, u32) -> bool
        ),
        entry!(
            0x0090_79f0,
            low_process::update_package_target_for_combat(Ptr, u32, u32) -> bool
        ),
        entry!(0x0090_8bf0, low_process::set_target_for_package(Ptr, Ptr) -> bool),
        entry!(0x0090_8c50, low_process::set_location_for_package(Ptr, Ptr, u8) -> u32),
        entry!(0x0090_8e90, low_process::process_use_item_at(Ptr, Ptr) -> bool),
        entry!(0x0090_8f40, low_process::process_avoid_area(Ptr, u32)),
        entry!(0x0090_9d00, low_process::process_flee_non_combat(Ptr, Ptr)),
        entry!(0x0090_a070, low_process::reset_target(Ptr)),
        entry!(0x0090_a130, low_process::current_package_location(Ptr, u32, u32) -> u32),
        entry!(0x0090_ac20, low_process::set_flag_40(Ptr, u8)),
        entry!(0x0090_c360, low_process::update_buffer(Ptr, Ptr, f32)),
        entry!(0x0090_cfa0, low_process::is_wandering(Ptr) -> bool),
        entry!(0x0090_d480, low_process::lock_door(Ptr, Ptr) -> bool),
        entry!(0x0090_d570, low_process::unlock_door(Ptr, Ptr) -> bool),
        entry!(
            0x0090_dc10,
            low_process::enter_combat(
                Ptr, u32, u32, u32, u32, u32, u8, u32, u8, u32, u8, u32, u8, u32
            ) -> bool
        ),
        entry!(0x0090_e600, low_process::objects_to_acquire_construct(Ptr) -> Ptr),
        entry!(0x0091_0b30, low_process::clear_current_data_for_process(Ptr, u32)),
        entry!(0x0091_19b0, low_process::add_to_procedure_index_running(Ptr, Ptr, u32)),
        entry!(0x0091_1ae0, low_process::float_zero(Ptr, u32, u32) -> f32),
        entry!(0x0091_1e80, low_process::set_target(Ptr, Ptr)),
        entry!(0x0091_1ed0, low_process::process_summon_creature_defend(Ptr, u32)),
        entry!(0x0091_2150, low_process::process_movement_blocked(Ptr, u32)),
        entry!(0x0091_21e0, low_process::process_patrol(Ptr, Ptr)),
        entry!(0x0091_22e0, low_process::process_patrol_init(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0091_2340, low_process::process_patrol_start_travel_to_next_ref(Ptr, Ptr, Ptr)),
        entry!(
            0x0091_2960,
            low_process::process_patrol_start_at_ref_behavior(Ptr, u32, Ptr)
        ),
        entry!(0x0091_2990, low_process::process_patrol_at_ref(Ptr, Ptr, Ptr, f32) -> f32),
        entry!(0x0091_3460, low_process::is_package_done(Ptr, u32) -> bool),
        entry!(0x0091_34c0, low_process::mod_tracked_damage(Ptr, u32, f32)),
        entry!(0x0091_3510, low_process::start_new_package(Ptr, Ptr, Ptr)),
        entry!(0x0091_35a0, low_process::change_package(Ptr, Ptr, Ptr)),
        entry!(0x0091_3630, low_process::package_done(Ptr, Ptr, Ptr)),
        entry!(0x0091_36b0, low_process::process_greet(Ptr, Ptr, Ptr, u32, u32, u32, u8)),
        entry!(0x0091_37b0, low_process::lock_map_construct(Ptr, u32) -> Ptr),
        entry!(
            0x0091_37e0,
            low_process::lock_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0091_3810, low_process::lock_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0091_3880, low_process::lock_map_destructor(Ptr)),
        entry!(0x0091_38e0, low_process::lock_map_base_destructor(Ptr)),
        entry!(0x0091_3910, low_process::lock_map_delete_item(Ptr, u32)),
        entry!(0x0091_3950, low_process::lock_data_construct(Ptr, u32) -> Ptr),
        entry!(
            0x0091_3980,
            low_process::lock_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0090_70a0, low_process::release_acquire_data(Ptr)),
        entry!(0x0090_cc10, low_process::clear_object_from_acquire_list(Ptr, u32)),
        entry!(0x0090_cdc0, low_process::clear_form_from_acquire_list(Ptr, u32)),
        entry!(0x0090_7260, low_process::get_time_delta(Ptr, u32) -> f32),
        entry!(0x0090_9c90, low_process::process_flee(Ptr, u32)),
        entry!(0x0090_dc60, low_process::process_pursue(Ptr, u32, u32, u32, u32)),
        entry!(0x0090_9320, low_process::process_remove_worn(Ptr, u32, u8)),
        entry!(0x0091_1f00, low_process::process_sandbox(Ptr, Ptr)),
        entry!(0x0090_f3f0, low_process::current_destination_world_space(Ptr, Ptr) -> u32),
        entry!(0x0090_f0e0, low_process::current_destination_cell(Ptr, Ptr) -> u32),
        entry!(0x0091_0250, low_process::init_load_game(Ptr, u32, u32, u32)),
        entry!(0x0091_0820, low_process::init_load_game_buffer(Ptr, u32)),
        entry!(0x0091_30f0, low_process::save_package_to_extra_data(Ptr, Ptr)),
        entry!(0x0091_3250, low_process::load_package_from_extra_data(Ptr, Ptr)),
        entry!(0x0090_72d0, low_process::get_actor_value(Ptr, u32, u32, Ptr) -> i32),
        entry!(0x0090_7380, low_process::get_actor_float_value(Ptr, u32, u32, Ptr) -> f64),
        entry!(0x0090_6fe0, low_process::destructor(Ptr)),
        entry!(0x0090_6fb0, low_process::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0090_f8b0, low_process::get_save_size(Ptr, u32, u32) -> u16),
        entry!(0x0090_fa70, low_process::save_game(Ptr, u32, u32)),
        entry!(0x0090_fd80, low_process::load_game(Ptr, u32, u32, u32)),
        entry!(0x0091_0310, low_process::revert(Ptr, u32, u32)),
        entry!(0x0091_0450, low_process::save_game_buffer(Ptr, Ptr)),
        entry!(0x0091_0630, low_process::load_game_buffer(Ptr, u32)),
        entry!(0x0091_0a60, low_process::revert_buffer(Ptr, u32)),
        entry!(0x0090_e970, low_process::current_destination_reference(Ptr, u32, u8) -> u32),
        entry!(
            0x0090_ec70,
            low_process::current_destination_coordinate(Ptr, Ptr, Ptr, u8) -> Ptr
        ),
        entry!(0x0090_f670, low_process::current_destination_radius(Ptr, u32) -> f32),
        entry!(0x0090_e660, low_process::location_callback(u32, u32) -> bool),
        entry!(0x0090_ac40, low_process::check_if_has_object(Ptr, u32, u32) -> bool),
        entry!(0x0090_d000, low_process::process_combat(Ptr, u32)),
        entry!(0x0090_d240, low_process::process_alarm(Ptr, u32)),
        entry!(0x0090_9de0, low_process::process_follow(Ptr, Ptr, u32, u32, u32)),
        entry!(0x0090_8cd0, low_process::create_follow_for_escort(Ptr, u32, u32, u32)),
        entry!(0x0090_7d90, low_process::evaluate_order_acquire_list(Ptr, u32)),
        entry!(0x0090_8f70, low_process::process_acquire(Ptr, Ptr)),
        entry!(0x0091_0c80, low_process::process_ambush_wait(Ptr, Ptr)),
        entry!(0x0091_2b00, low_process::process_guard(Ptr, Ptr)),
        entry!(0x0091_1b00, low_process::update_followers(Ptr, u32, f32)),
        entry!(0x0090_89c0, low_process::get_location_for_package(Ptr, Ptr, Ptr, u8) -> u32),
        entry!(0x0091_25b0, low_process::patrol_travel_step(Ptr, Ptr, Ptr, f32) -> f32),
        entry!(0x0091_2db0, low_process::process_guard_start_travel_to_location(Ptr, u32, u32)),
        entry!(0x0090_9430, low_process::process_escort(Ptr, u32)),
        entry!(0x0090_d620, low_process::process_activate(Ptr, Ptr, u8) -> bool),
        entry!(0x0090_dd80, low_process::acquire_callback(u32, u32) -> bool),
        entry!(0x0090_c3e0, low_process::update_missed_packages(Ptr, Ptr, u8)),
        entry!(0x0096_bbc0, process_lists::visit_level(Ptr, u32)),
        entry!(0x0096_c7c0, process_lists::update_actors(Ptr)),
        entry!(0x0096_cca0, process_lists::animation_step(Ptr)),
        entry!(0x0096_bcd0, process_lists::update_high(Ptr, f32, u32)),
        entry!(0x0096_cda0, process_lists::update_slot_350(Ptr)),
        entry!(0x0096_cf60, process_lists::slot_350_task(u32, u32)),
        entry!(0x0096_cb50, process_lists::ragdoll_pass(Ptr)),
        entry!(0x0096_cc80, process_lists::set_ragdoll_byte(Ptr, u8)),
        entry!(0x0096_cfa0, process_lists::skip_fade_in(Ptr)),
        entry!(0x0096_d520, process_lists::check_player_followers()),
        entry!(0x0096_db30, process_lists::movement_pass(Ptr, f32, u8, u32)),
        entry!(0x0096_c330, process_lists::detection_pass(Ptr)),
        entry!(0x0096_e870, process_lists::add_to_temp_change_list(Ptr, u32)),
        entry!(0x008b_0520, process_lists::package_check_due(Ptr) -> bool),
        entry!(0x008c_8bd0, process_lists::clear_level_0_byte()),
        entry!(0x008c_8fd0, process_lists::set_package_step(Ptr, u8)),
        entry!(0x0097_84c0, process_lists::update_magic(Ptr)),
        entry!(0x0096_e9b0, process_lists::temp_list_followers(Ptr)),
        entry!(0x0097_7130, process_lists::remove_excess_dead(Ptr, f32)),
        entry!(0x0096_e3c0, process_lists::insert_close_to_player(Ptr, u32)),
        entry!(0x0096_e570, process_lists::sort_close_to_player(Ptr)),
        entry!(0x0097_7660, process_lists::rebuild_close_to_player(Ptr)),
        entry!(0x0092_c9d0, middle_low_process::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0092_ca00, middle_low_process::destructor(Ptr)),
        entry!(0x0092_ca70, middle_low_process::copy(Ptr, Ptr)),
        entry!(0x0092_cab0, middle_low_process::process_combat(Ptr, u32)),
        entry!(0x0092_cc90, middle_low_process::process_combat_one_hour(Ptr, u32, u32) -> bool),
        entry!(0x0092_cd90, middle_low_process::get_actor_value(Ptr, u32, u32, u32) -> i32),
        entry!(0x0092_ce00, middle_low_process::get_actor_float_value(Ptr, u32, u32, u32) -> f64),
        entry!(0x0092_ce70, middle_low_process::temp_mod_actor_value(Ptr, u32, u32, i32)),
        entry!(0x0092_cec0, middle_low_process::temp_mod_actor_value_float(Ptr, u32, u32, f32)),
        entry!(0x0092_cf10, middle_low_process::get_temporary_modifier(Ptr, u8) -> f64),
        entry!(0x0092_cf30, middle_low_process::damage_mod_actor_value_ov2(Ptr, u32, u32, f32)),
        entry!(0x0092_cfd0, middle_low_process::checkfor_new_package(Ptr, u32, u8) -> u8),
        entry!(0x0092_d050, middle_low_process::update(Ptr, u32)),
        entry!(0x0092_e400, middle_low_process::update_step(Ptr, u32, f32)),
        entry!(0x0092_e420, middle_low_process::get_save_size(Ptr, u32, u32) -> u16),
        entry!(0x0092_e560, middle_low_process::save_game(Ptr, u32, u32)),
        entry!(0x0092_e730, middle_low_process::load_game(Ptr, u32, u32, u32)),
        entry!(0x0092_e9f0, middle_low_process::revert(Ptr, u32, u32)),
        entry!(0x0092_ea30, middle_low_process::save_game_buffer(Ptr, Ptr)),
        entry!(0x0092_eaa0, middle_low_process::load_game_buffer(Ptr, u32)),
        entry!(0x0092_eb00, middle_low_process::revert_buffer(Ptr, u32)),
        entry!(0x008d_83e0, actor_frame::run_once_package(Ptr) -> u32),
        entry!(0x008d_8480, actor_frame::process_char_controller(Ptr) -> u32),
        entry!(0x008d_8540, actor_frame::knock_state(Ptr) -> i32),
        entry!(0x008d_8800, actor_frame::attached_arrow_list(Ptr) -> u32),
        entry!(0x0060_2150, actor_frame::process_animation(Ptr) -> u32),
        entry!(0x0096_11e0, actor_frame::word_at_18(Ptr) -> u32),
        entry!(0x0080_41a0, actor_frame::generic_location(Ptr) -> u32),
        entry!(0x0088_7a00, actor_frame::second_collision_key() -> u32),
        entry!(0x0087_d770, actor_frame::byte_at_145(Ptr) -> u8),
        entry!(0x0087_d6a0, actor_frame::life_state_is_1(Ptr) -> bool),
        entry!(0x0087_d750, actor_frame::base_is_immobile(Ptr) -> bool),
        entry!(0x008b_70d0, actor_frame::actor_animation(Ptr) -> u32),
        entry!(0x0088_4560, actor_frame::knocked(Ptr) -> bool),
        entry!(0x0091_eec0, actor_frame::package_that_is_running(Ptr) -> u32),
        entry!(0x0088_46e0, actor_frame::mover_flags(Ptr) -> u32),
        entry!(0x009d_db70, actor_frame::move_mode(Ptr) -> u32),
        entry!(0x0088_4990, actor_frame::refresh_swimming(Ptr)),
        entry!(0x0088_85a0, actor_frame::update_movement_no_world_update(Ptr)),
        entry!(0x0088_0580, actor_frame::actor_value(Ptr, u32) -> u32),
        entry!(0x0088_05f0, actor_frame::actor_value_float(Ptr, u32) -> f64),
        entry!(0x0090_02b0, actor_frame::high_process_actor_value(Ptr, u32, u32, u32) -> i32),
        entry!(0x0088_03a0, actor_frame::actor_value_modified(Ptr, u32) -> f32),
        entry!(0x0088_4690, actor_frame::base_allows_knock_down(Ptr) -> bool),
        entry!(0x0088_46c0, actor_frame::word_122_set(Ptr) -> bool),
        entry!(0x0088_45a0, actor_frame::can_knock_down(Ptr) -> bool),
        entry!(0x0088_7b90, actor_frame::non_player_step(Ptr, f32, u32)),
        entry!(0x0088_6360, actor_frame::update(Ptr, f32)),
        entry!(0x0088_8070, actor_frame::animation_step(Ptr, f32)),
        entry!(0x008d_8920, actor_frame::lip_synch_anim(Ptr) -> u32),
        entry!(0x008d_8940, actor_frame::lip_synch_start_time(Ptr) -> u32),
        entry!(0x0087_d7d0, actor_frame::set_lip_synch_start_time(Ptr, u32)),
        entry!(0x008d_8310, actor_frame::is_running_run_once(Ptr) -> bool),
        entry!(0x0093_1620, movement::set_location(Ptr, u32)),
        entry!(0x0093_1d70, movement::looking(Ptr) -> f64),
        entry!(0x0093_1d90, movement::set_looking(Ptr, f32)),
        entry!(0x0093_1ed0, movement::controller_word(Ptr, u32) -> u32),
        entry!(0x0093_1b60, movement::set_heading(Ptr, f32)),
        entry!(0x0093_3630, movement::first_process_vector(Ptr, u32) -> u32),
        entry!(0x0093_3700, movement::second_process_vector(Ptr, u32) -> u32),
        entry!(0x008a_62b0, movement::actor_move(Ptr, f32, u32, u32) -> u32),
        entry!(0x009a_4250, movement::target_attacker_array(Ptr, u32) -> u32),
        entry!(0x006e_5cc0, movement::ni_pointer_assign(Ptr, Ptr) -> u32),
        entry!(0x005f_36f0, movement::word_at_34(Ptr) -> u32),
        entry!(0x0093_73f0, movement::byte_at_0(Ptr) -> u8),
        entry!(0x0097_4d90, movement::byte_at_28(Ptr) -> u8),
        entry!(0x008d_a230, movement::anim_action(Ptr) -> i32),
        entry!(0x008d_81e0, movement::current_weapon(Ptr) -> u32),
        entry!(0x0047_27d0, movement::post_animation_actions(Ptr) -> u32),
        entry!(0x0091_5d40, movement::weapon_drawn(Ptr) -> u8),
        entry!(0x0088_4920, movement::word_2c_set(Ptr) -> bool),
        entry!(0x0088_4e90, movement::flags_clear(Ptr, u32) -> bool),
        entry!(0x008b_0140, movement::set_vis_flags(Ptr, u8, u32)),
        entry!(0x008d_91e0, movement::currently_reanimating(Ptr) -> u8),
        entry!(0x0087_eeb0, movement::turret_behavior(Ptr) -> u8),
        entry!(0x008d_8420, movement::run_once_procedure_index(Ptr) -> u32),
        entry!(0x0091_ec20, movement::procedure_index_running(Ptr) -> u32),
        entry!(0x008d_8b20, movement::sit_sleep_state(Ptr) -> u32),
        entry!(0x009d_cd40, movement::is_pathing_complete(Ptr) -> bool),
        entry!(0x009d_cdb0, movement::is_pathing(Ptr) -> bool),
        entry!(0x008b_d7b0, movement::heading(Ptr, u8) -> f32),
        entry!(0x008d_4a80, movement::creature_value_index(Ptr, u32) -> u32),
        entry!(0x008d_4840, movement::creature_actor_value(Ptr, u32) -> u32),
        entry!(0x008d_4870, movement::creature_actor_value_float(Ptr, u32) -> f64),
        entry!(0x0093_7760, movement::modifier_of(Ptr, u8) -> u32),
        entry!(0x0093_76e0, movement::modifier_value(Ptr, u8, Ptr) -> f64),
        entry!(0x0094_df60, movement::is_sleeping_or_resting(Ptr) -> bool),
        entry!(0x0056_6950, movement::force_next_update(Ptr) -> u8),
        entry!(0x008b_8e90, movement::is_in_faction(Ptr, u32) -> bool),
        entry!(0x0092_f260, mobile_object::move_by(Ptr, f32, u32, u32) -> u32),
        entry!(0x0093_04a0, mobile_object::period_index() -> u32),
        entry!(0x0093_04b0, mobile_object::flag_20(Ptr) -> bool),
        entry!(0x0093_04d0, mobile_object::init_step_record(Ptr) -> u32),
        entry!(0x0093_0540, mobile_object::set_flag_100(Ptr, u8)),
        entry!(0x0093_0570, mobile_object::flag_40000(Ptr) -> bool),
        entry!(0x0093_05a0, mobile_object::flag_2000000(Ptr) -> bool),
        entry!(0x0093_05d0, mobile_object::flag_4000000(Ptr) -> bool),
        entry!(0x0093_0600, mobile_object::set_float_558(Ptr, f32)),
        entry!(0x0093_0620, mobile_object::copy_float_530(Ptr)),
        entry!(0x0093_06b0, mobile_object::state_is_5(Ptr) -> bool),
        entry!(0x0093_06d0, mobile_object::char_controller(Ptr) -> u32),
        entry!(0x0093_0c50, mobile_object::word_18_set(Ptr) -> bool),
        entry!(0x0093_14d0, mobile_object::set_float_ac(Ptr, f32)),
        entry!(0x0093_14f0, mobile_object::set_byte_97(Ptr, u8)),
        entry!(0x0093_1510, mobile_object::set_byte_96(Ptr, u8)),
        entry!(0x0093_1530, mobile_object::set_flag_400000(Ptr, u8)),
        entry!(0x0093_1560, mobile_object::set_float_55c(Ptr, f32)),
        entry!(0x0093_1580, mobile_object::word_at_434(Ptr) -> u32),
        entry!(0x0093_15a0, mobile_object::set_byte_241(Ptr, u8)),
        entry!(0x0093_1850, mobile_object::current_process_type(Ptr) -> i32),
        entry!(0x0093_3840, mobile_object::in_dialogue_with_player(Ptr) -> bool),
        entry!(0x0088_6cb0, movement_step::step(Ptr, f32, u32)),
        entry!(0x0088_6b30, movement_step::bip_step(Ptr, u32) -> bool),
        entry!(0x0088_6c80, movement_step::set_flag_1000(Ptr, u8)),
        entry!(0x0088_79d0, movement_step::set_flag_40000(Ptr, u8)),
        entry!(0x0088_7a10, movement_step::handle_target(Ptr) -> u32),
        entry!(0x0088_7a80, movement_step::set_motor(Ptr, u8)),
        entry!(0x0088_7ac0, movement_step::set_target_float(Ptr, f32)),
        entry!(0x0088_7af0, movement_step::set_proxy_value(Ptr, u32)),
        entry!(0x0088_7b20, movement_step::set_value_40(Ptr, u32)),
        entry!(0x0088_7b40, movement_step::set_proxy_byte(Ptr, u8)),
        entry!(0x0088_7b70, movement_step::set_byte_5c(Ptr, u8)),
        entry!(0x008b_a600, actor_step::pending_actions(Ptr)),
        entry!(0x008b_a3e0, actor_step::back_pack_test(Ptr) -> u8),
        entry!(0x008b_a410, actor_step::power_armor_test(Ptr) -> u8),
        entry!(0x008d_96b0, actor_step::clear_post_animation_actions(Ptr)),
        entry!(0x008d_8cf0, actor_step::automatic_fire(Ptr) -> u8),
        entry!(0x008d_8d10, actor_step::set_automatic_fire(Ptr, u8)),
        entry!(0x008d_83c0, actor_step::automatic_shot_delay(Ptr) -> f32),
        entry!(0x008d_82d0, actor_step::back_pack_worn(Ptr) -> u8),
        entry!(0x008d_8290, actor_step::power_armor_worn(Ptr) -> u8),
        entry!(0x008d_87e0, actor_step::update_flags(Ptr) -> u8),
        entry!(0x008d_87a0, actor_step::clear_update_flags(Ptr)),
        entry!(0x008d_94f0, actor_step::light_level_timer(Ptr) -> f32),
        entry!(0x008d_9510, actor_step::set_light_level_timer(Ptr, f32)),
        entry!(0x008d_94d0, actor_step::set_light_level(Ptr, f32)),
        entry!(0x0050_2430, actor_step::fire_node(Ptr) -> u32),
        entry!(0x008d_82f0, actor_step::set_fire_node(Ptr, u32)),
        entry!(0x0092_3000, actor_step::member_at_d4(u32) -> u32),
        entry!(0x0097_8400, actor_step::byte_at_18(Ptr) -> u8),
        entry!(0x008f_f080, actor_step::fading_out(Ptr) -> bool),
        entry!(0x008f_69e0, actor_step::update_3d_model(Ptr, Ptr)),
        entry!(0x0093_6ef0, actor_step::within_notice_limit(u32) -> bool),
        entry!(0x0093_6fb0, actor_step::notice_flag(u32) -> bool),
        entry!(0x0093_6f50, actor_step::notice_target(u32, u8)),
        entry!(0x0090_3f90, actor_step::check_expired_detection_event(Ptr)),
        entry!(0x0092_2b80, actor_step::calculate_light_value(Ptr, u32, u8)),
        entry!(0x0092_3020, actor_step::update_reparent_weapon(Ptr, u32)),
        entry!(0x009b_b080, actor_step::flash_update(Ptr, f32, Ptr)),
        entry!(0x009b_b240, actor_step::flash_position_3d(Ptr, Ptr)),
        entry!(0x009b_b690, actor_step::flash_fire(Ptr)),
        entry!(0x0097_8890, actor_step::update_flashes(Ptr, f32)),
        entry!(0x008b_e0a0, actor_step::actor_fire_node(Ptr) -> u32),
        entry!(0x008f_ec10, actor_step::fade_update(Ptr, u32) -> bool),
        entry!(0x009a_d5f0, actor_step::without_cell(Ptr) -> bool),
        entry!(0x009b_17a0, actor_step::explosion_step(Ptr, u32)),
        entry!(0x008c_7790, run_008c7790::delete_this(u32, u32) -> u32),
        entry!(0x008c_77c0, run_008c7790::destroy(u32)),
        entry!(0x008c_7830, run_008c7790::delete_second(u32, u32) -> u32),
        entry!(0x008c_7860, run_008c7790::destroy_second(u32)),
        entry!(0x008c_78c0, run_008c7790::reset(u32)),
        entry!(0x008c_7990, run_008c7790::stop(u32)),
        entry!(0x008c_79e0, run_008c7790::signal_stage(u32, i32, i32)),
        entry!(0x008c_7a70, run_008c7790::wait_stage(u32, i32, i32)),
        entry!(0x008c_7bc0, actor_update::second_flag() -> u8),
        entry!(0x0071_3d90, actor_update::enabled_flag() -> u8),
        entry!(0x0045_37b0, actor_update::current_object() -> u32),
        entry!(0x0071_3d80, actor_update::thread_table() -> u32),
        entry!(0x008c_7a30, actor_update::thread_stage(Ptr, i32) -> u32),
        entry!(0x008c_7aa0, actor_update::thread_is_special() -> bool),
        entry!(0x008c_7bd0, run_008c7790::sequence_1()),
        entry!(0x008c_7d80, run_008c7790::set_stage_word(u32, i32, i32)),
        entry!(0x008c_7da0, run_008c7790::sequence_2()),
        entry!(0x008c_7f50, run_008c7790::sequence_3()),
        entry!(0x008c_80b0, run_008c7790::semaphore_wait()),
        entry!(0x008c_80c0, run_008c7790::semaphore_release()),
        entry!(0x008c_80d0, run_008c7790::wait_semaphore()),
        entry!(0x008c_80e0, run_008c7790::set_second_flag(u8)),
        entry!(0x008c_8110, run_008c7790::destroy_members(u32)),
        entry!(0x008c_aa70, run_008caa70::copy_three_words(Ptr, Ptr) -> Ptr),
        entry!(0x008c_aab0, run_008caa70::construct_base(Ptr) -> Ptr),
        entry!(0x008c_aae0, run_008caa70::clear_word_c(Ptr) -> Ptr),
        entry!(0x008c_ab00, run_008caa70::delete_critical_section(Ptr)),
        entry!(0x008c_ab20, run_008caa70::construct(Ptr) -> Ptr),
        entry!(0x008c_ac30, run_008caa70::delete_this(Ptr, u32) -> Ptr),
        entry!(0x008c_ac60, run_008caa70::destroy(Ptr)),
        entry!(0x008c_aea0, run_008caa70::place_controller(Ptr, Ptr, f32)),
        entry!(0x008c_b380, run_008caa70::frame_time_step(Ptr, u32)),
        entry!(0x008c_b3c0, run_008caa70::update(Ptr, f32)),
        entry!(0x008c_ba30, run_008caa70::hit_target(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x008c_c6d0, run_008caa70::set_word_8c(Ptr, u32)),
        entry!(0x008c_c6f0, run_008caa70::construct_collision_record(Ptr) -> Ptr),
        entry!(0x008c_c730, run_008caa70::nothing(Ptr, u32, u32, u32, u32)),
        entry!(0x008c_c740, run_008caa70::hit_ground_record(Ptr, Ptr, Ptr)),
        entry!(0x008c_cce0, run_008caa70::bounce(Ptr, Ptr, Ptr)),
        entry!(0x008c_cfb0, run_008caa70::fall(Ptr, Ptr)),
        entry!(0x008c_d210, run_008caa70::apply_collision(Ptr) -> bool),
        entry!(0x008c_d390, run_008caa70::hit_actor(Ptr, Ptr) -> bool),
        entry!(0x008c_d520, run_008caa70::hit_reference(Ptr, Ptr) -> bool),
        entry!(0x008c_d6a0, run_008caa70::forward_two_words(Ptr, u32, u32)),
        entry!(0x008c_d6d0, run_008caa70::hit_ground(Ptr, Ptr) -> bool),
        entry!(0x008c_d780, run_008caa70::hit_bounce(Ptr, Ptr) -> bool),
        entry!(0x008c_daf0, run_008caa70::hit_fall(Ptr, Ptr) -> bool),
        entry!(0x008c_dbf0, run_008caa70::process_level_move(Ptr) -> bool),
        entry!(0x008c_dd90, run_008caa70::word_at_a8(Ptr) -> u32),
        entry!(0x008c_ddb0, run_008caa70::cached_layer() -> u32),
        entry!(0x008c_e180, run_008ce180::remove_arrows(u32, i32, u32, bool, bool)),
        entry!(0x008c_e370, run_008ce180::added_to_inventory(Ptr) -> u8),
        entry!(0x008c_e390, run_008ce180::word_at_8c(Ptr) -> u32),
        entry!(0x008c_e3b0, run_008ce180::get_save_size(Ptr, u32) -> u16),
        entry!(0x008c_e610, run_008ce180::save_game(Ptr, u32)),
        entry!(0x008c_eb50, run_008ce180::load_game(Ptr, u32, u32)),
        entry!(0x008c_f2c0, run_008ce180::init_load_game(Ptr, u32, u32)),
        entry!(0x008c_f440, run_008ce180::finish_init_load_game(Ptr, u32, u32)),
        entry!(0x008c_f740, run_008ce180::revert(Ptr, u32)),
        entry!(0x008c_f7a0, run_008ce180::move_to_high(Ptr) -> bool),
        entry!(0x008c_f8f0, run_008ce180::move_to_middle_high(Ptr) -> bool),
        entry!(0x008c_fa40, run_008ce180::load_3d(Ptr, u32) -> u32),
        entry!(0x008a_ced0, actor_update::process_flag(Ptr, u32) -> bool),
        entry!(0x0089_3500, actor_update::fatigue(Ptr) -> f64),
        entry!(0x008a_5170, actor_update::flag_bit_0(Ptr) -> bool),
        entry!(0x008b_3bd0, actor_update::is_pathing(Ptr) -> bool),
        entry!(0x008a_1710, actor_update::current_weapon(Ptr) -> u32),
        entry!(0x008d_9610, actor_update::fade_state(Ptr) -> u32),
        entry!(0x008d_7e00, actor_update::set_low_process_flag(Ptr, u8, u8)),
        entry!(0x008d_7ee0, actor_update::set_is_aggressor(Ptr, u8)),
        entry!(0x0095_0bb0, actor_update::player_3d(Ptr, u8) -> u32),
        entry!(0x008c_4560, actor_update::process_byte_3d8(Ptr) -> u8),
        entry!(0x0092_bf20, actor_update::clear_shooting_action(Ptr, u32)),
        entry!(0x0088_5490, actor_update::cached_height(Ptr) -> f32),
        entry!(0x0088_54b0, actor_update::set_cached_height(Ptr, f32)),
        entry!(0x004d_6170, actor_update::form_array_at(Ptr, u32) -> u32),
        entry!(0x008f_66e0, actor_update::remove_detection_actor(Ptr, u32, i32)),
        entry!(0x0088_53a0, actor_update::height(Ptr) -> f32),
        entry!(0x008b_2f90, actor_update::is_at_point(Ptr, Ptr, f32, bool, bool) -> bool),
        entry!(0x008b_2010, actor_update::can_use_idle(Ptr, u32) -> bool),
        entry!(0x008a_7870, actor_update::is_eating(Ptr) -> bool),
        entry!(0x008d_afd0, actor_update::randomly_play_special_idles(Ptr, Ptr)),
        entry!(0x008d_a670, actor_update::check_for_new_package(Ptr, Ptr, u8) -> bool),
        entry!(0x0088_b510, actor_update::restore_health(Ptr, f32)),
        entry!(0x0088_b5a0, actor_update::restore_fatigue(Ptr, f32)),
        entry!(0x0088_b660, actor_update::restore_action_points(Ptr, f32)),
        entry!(0x008c_3c40, actor_update::update_magic(Ptr, bool, bool)),
        entry!(0x008b_3230, actor_update::timed_update(Ptr, f32)),
        entry!(0x0088_4970, actor_steps::clear_cached_flags(Ptr, u32)),
        entry!(0x0088_4940, actor_steps::clear_process_cached_flags(Ptr, u32)),
        entry!(0x0088_b020, actor_steps::set_global_flag(u8)),
        entry!(0x0088_b050, actor_steps::set_byte_15d(Ptr, u8)),
        entry!(0x0088_b070, actor_steps::set_byte_69(Ptr, Ptr)),
        entry!(0x0088_b110, actor_steps::set_float_560(Ptr, f32)),
        entry!(0x0088_b130, actor_steps::block_570(Ptr) -> u32),
        entry!(0x0088_b0f0, actor_steps::float_548(Ptr) -> f32),
        entry!(0x008b_bdb0, actor_steps::reset_floats_178(Ptr)),
        entry!(0x008b_ffa0, actor_steps::word_228(Ptr) -> u32),
        entry!(0x008d_85e0, actor_steps::word_15c(Ptr) -> u32),
        entry!(0x005c_e8f0, actor_steps::byte_125(Ptr) -> u8),
        entry!(0x0095_3c50, actor_steps::player_in_combat(Ptr, u32) -> u8),
        entry!(0x008a_7570, actor_steps::anim_action(Ptr) -> i32),
        entry!(0x0089_4900, actor_steps::is_attacking(Ptr) -> bool),
        entry!(0x0089_4d60, actor_steps::is_blocking(Ptr) -> bool),
        entry!(0x0089_4cc0, actor_steps::set_block(Ptr, u8) -> bool),
        entry!(0x008b_3a80, actor_steps::mover_slot_8(Ptr, u32) -> u32),
        entry!(0x008d_a950, actor_steps::set_actors_animation(Ptr, Ptr, i32, u8)),
        entry!(0x0087_f370, actor_steps::base_flag_40(Ptr) -> bool),
        entry!(0x0087_f350, actor_steps::base_flag_10(Ptr) -> bool),
        entry!(0x0087_f570, actor_steps::swims_only(Ptr) -> bool),
        entry!(0x0087_f5c0, actor_steps::swims_or_value_35(Ptr) -> bool),
        entry!(0x0087_f620, actor_steps::walks(Ptr) -> bool),
        entry!(0x0088_5560, actor_steps::water_depth(Ptr, f32, Ptr) -> f32),
        entry!(0x0088_5520, actor_steps::is_under_water(Ptr, Ptr, Ptr, f32) -> bool),
        entry!(0x008a_7a40, actor_steps::package_is_1d(Ptr) -> bool),
        entry!(0x0096_8730, actor_steps::radiation_step(Ptr)),
        entry!(0x0095_49a0, actor_steps::would_talk_to_player(Ptr, Ptr) -> bool),
        entry!(0x0093_acb0, actor_steps::value_with_bonuses(Ptr, u32) -> f32),
        entry!(0x008b_6800, actor_steps::count_at_20(Ptr) -> u32),
        entry!(0x008b_e4f0, actor_steps::value_above_zero(Ptr) -> bool),
        entry!(0x0088_0660, actor_steps::modifier_value(Ptr, u8, u32) -> f32),
        entry!(0x008c_4090, actor_steps::target_process_slot_3b8(Ptr) -> u32),
        entry!(0x008c_4420, actor_steps::caster_process_slot_3c8(Ptr) -> u32),
        entry!(0x009b_b940, run_009bb940::release_object(Ptr)),
        entry!(0x009b_30b0, run_009b30b0::compare_slot_3(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x009b_3100, run_009b30b0::slot_3(Ptr) -> f32),
        entry!(0x009b_3120, run_009b30b0::constant_two(Ptr) -> u32),
        entry!(0x009b_3130, run_009b30b0::flame_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009b_3490, run_009b30b0::havok_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009b_3160, run_009b30b0::flame_construct(Ptr, u8) -> Ptr),
        entry!(
            0x009b_31f0,
            run_009b30b0::flame_construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
        ),
        entry!(0x009b_32b0, run_009b30b0::flame_set_flags(Ptr)),
        entry!(0x009b_3320, run_009b30b0::flame_update_rotation(Ptr)),
        entry!(0x009b_3400, run_009b30b0::flame_clear_impacts(Ptr)),
        entry!(0x009b_aee0, run_009baee0::object_entry(Ptr) -> u32),
        entry!(0x009b_af30, run_009baee0::flag_test(Ptr) -> u32),
        entry!(0x009b_af50, run_009baee0::refresh_model(Ptr, u32)),
        entry!(0x009b_7a20, run_009b7a20::deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x009b_7af0,
            run_009b7a20::construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
        ),
        entry!(0x009b_7bc0, run_009b7a20::destruct(Ptr)),
        entry!(0x009b_7c90, run_009b7a20::flag_test(Ptr) -> u32),
        entry!(0x009b_7cc0, run_009b7a20::set_nine_flags(Ptr)),
        entry!(0x009b_7e40, run_009b7a20::update_node(Ptr)),
        entry!(0x009b_7a50, run_009b7a20::construct(Ptr, u8) -> Ptr),
        entry!(0x009b_7cb0, run_009b7a20::global_key() -> u32),
        entry!(0x009b_a550, run_009ba550::hk_hinge_constraint_cinfo_construct(Ptr<run_009ba550::HkConstraintCinfo>) -> Ptr<run_009ba550::HkConstraintCinfo>),
        entry!(0x009b_a570, run_009ba550::hk_constraint_cinfo_construct(Ptr<run_009ba550::HkConstraintCinfo>) -> Ptr<run_009ba550::HkConstraintCinfo>),
        entry!(0x009b_a5c0, run_009ba550::hk_constraint_cinfo_scalar_deleting_destructor(Ptr<run_009ba550::HkConstraintCinfo>, u32) -> Ptr<run_009ba550::HkConstraintCinfo>),
        entry!(0x009b_a5f0, run_009ba550::hk_constraint_cinfo_destruct(Ptr<run_009ba550::HkConstraintCinfo>)),
        entry!(0x009b_a610, run_009ba550::hk_hinge_constraint_cinfo_destruct(Ptr<run_009ba550::HkConstraintCinfo>)),
        entry!(0x009b_a630, run_009ba550::hk_hinge_constraint_cinfo_scalar_deleting_destructor(Ptr<run_009ba550::HkConstraintCinfo>, u32) -> Ptr<run_009ba550::HkConstraintCinfo>),
        entry!(0x009b_a660, run_009ba550::impact_handling(Ptr<run_009ba550::MissileProjectile>)),
        entry!(0x009b_aaa0, run_009ba550::missile_projectile_save_game(Ptr<run_009ba550::MissileProjectile>, Ptr)),
        entry!(0x009b_aad0, run_009ba550::missile_projectile_load_game(Ptr<run_009ba550::MissileProjectile>, Ptr)),
        entry!(0x009b_ab00, run_009ba550::missile_projectile_init_load_game(Ptr<run_009ba550::MissileProjectile>, u32)),
        entry!(0x009b_ab20, run_009ba550::missile_projectile_finish_load_game(Ptr<run_009ba550::MissileProjectile>, u32)),
        entry!(0x009b_ab70, run_009ba550::missile_projectile_revert(Ptr<run_009ba550::MissileProjectile>, u32)),
        entry!(0x009b_aba0, run_009ba550::missile_predicate(Ptr<run_009ba550::MissileProjectile>) -> bool),
        entry!(0x009b_abe0, run_009ba550::impact_dispatch(Ptr<run_009ba550::MissileProjectile>)),
        entry!(0x009b_acb0, run_009ba550::muzzle_flash_construct(Ptr<run_009ba550::MuzzleFlash>, u32, u32) -> Ptr<run_009ba550::MuzzleFlash>),
        entry!(0x009a_bef0, run_009ab9c0::forward_projectile_first(Ptr, Ptr)),
        entry!(0x009a_bf10, run_009ab9c0::forward_projectile_second(Ptr, Ptr)),
        entry!(0x009a_b9c0, run_009ab9c0::beam_impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x009a_ba90, run_009ab9c0::scale_geometry(Ptr, u32, f32)),
        entry!(0x009a_bd00, run_009ab9c0::fit_tree(Ptr, u32, f32, f32)),
        entry!(0x009a_be40, run_009ab9c0::mark_changed(Ptr, u32)),
        entry!(0x009c_6490, run_009c6490::contact_listener(Ptr, u32, u32)),
        entry!(0x009c_69e0, run_009c6490::reference_of_collidable(u32) -> u32),
        entry!(0x009c_6a20, run_009c6490::forward_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x009c_6a30, run_009c6490::construct(Ptr) -> Ptr),
        entry!(0x009c_6b30, run_009c6490::destruct(Ptr)),
        entry!(0x009b_8c90, run_009b88e0::bounce(Ptr) -> bool),
        entry!(0x009b_90b0, run_009b88e0::cut_limb(Ptr)),
        entry!(0x009b_a3d0, run_009b88e0::hinge_set_frames(Ptr, u32, u32, u32, u32)),
        entry!(0x009b_a410, run_009b88e0::hinge_constraint_construct(Ptr, u32) -> Ptr),
        entry!(0x009b_a4a0, run_009b88e0::constraint_construct(Ptr) -> Ptr),
        entry!(0x009b_88e0, run_009b88e0::flag_800(Ptr) -> u32),
        entry!(0x009b_a350, run_009b88e0::set_first_pointer(Ptr, u32)),
        entry!(0x009b_a390, run_009b88e0::set_second_pointer(Ptr, u32)),
        entry!(0x009b_a320, run_009b88e0::set_two_pointers(Ptr, u32, u32)),
        entry!(0x009b_8a20, run_009b88e0::advance_state(Ptr)),
        entry!(0x009b_8900, run_009b88e0::add_impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x009b_8b10, run_009b88e0::process_impacts(Ptr) -> bool),
        entry!(0x009b_4cf0, run_009b36f0::load_game_forward(Ptr, Ptr)),
        entry!(0x009b_3f80, run_009b36f0::base_destruct(Ptr)),
        entry!(0x009b_3fa0, run_009b36f0::grenade_construct(Ptr, u8) -> Ptr),
        entry!(0x009b_4d40, run_009b36f0::predicate(Ptr) -> bool),
        entry!(0x009b_36f0, run_009b36f0::ray_test(Ptr) -> bool),
        entry!(0x009b_3cb0, run_009b36f0::ignored_object(Ptr) -> u32),
        entry!(0x009b_3cd0, run_009b36f0::impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x009b_3da0, run_009b36f0::particle_size(u32) -> f32),
        entry!(0x009b_3eb0, run_009b36f0::save_game(Ptr, u32)),
        entry!(0x009b_3f00, run_009b36f0::load_game(Ptr, u32)),
        entry!(0x009b_3f50, run_009b36f0::init_load(Ptr, u32)),
        entry!(
            0x009b_4020,
            run_009b36f0::grenade_construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
        ),
        entry!(0x009b_40d0, run_009b36f0::grenade_set_flags(Ptr)),
        entry!(0x009b_41b0, run_009b36f0::grenade_update(Ptr, f32)),
        entry!(0x009b_4440, run_009b36f0::attached_reference(Ptr) -> u32),
        entry!(0x009b_4460, run_009b36f0::grenade_impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x009b_4670, run_009b36f0::multiply_vector(Ptr, u32)),
        entry!(0x009b_46c0, run_009b36f0::set_light(Ptr)),
        entry!(0x009b_4700, run_009b36f0::collision_step(Ptr, u32, u8) -> u8),
        entry!(0x009b_4740, run_009b36f0::bounce(Ptr) -> bool),
        entry!(0x009b_4950, run_009b36f0::contact_callback(Ptr, u32)),
        entry!(
            0x009b_4bf0,
            run_009b36f0::contact_report(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x009b_4c70, run_009b36f0::set_motion_when_asked(Ptr)),
        entry!(0x009b_4d10, run_009b36f0::init_load_byte(Ptr, u32)),
        entry!(0x009c_6380, run_009c6380::find_first_blast_node(Ptr, u32, u32) -> bool),
        entry!(0x009c_a4a0, run_009ca4a0::construct(Ptr) -> Ptr),
        entry!(0x009c_a4c0, run_009ca4a0::destruct(Ptr)),
        entry!(0x009c_a500, run_009ca4a0::initialize(Ptr)),
        entry!(0x009c_bb50, run_009cbad0::destruct(Ptr)),
        entry!(0x009c_bb10, run_009cbad0::get_type(Ptr) -> u32),
        entry!(0x009c_bad0, run_009cbad0::construct(Ptr) -> Ptr),
        entry!(0x009c_bb20, run_009cbad0::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009c_c220, run_009cc0c0::destruct(Ptr)),
        entry!(0x009c_c0c0, run_009cc0c0::construct(Ptr) -> Ptr),
        entry!(0x009c_c1f0, run_009cc0c0::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_0980, run_009d0890::destruct(Ptr)),
        entry!(0x009d_0890, run_009d0890::construct(Ptr) -> Ptr),
        entry!(0x009d_0950, run_009d0890::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_2550, run_009d2520::destruct(Ptr)),
        entry!(0x009d_2520, run_009d2520::scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
