//! The game update family (`NV_TYPED=game_update`): the per-frame work of the game update on main
//! (stage U of the frame: from `Main::OnIdle` to the swap) that runs the scripts and walks the
//! loaded cells, typed hottest first.
//!
//! - [`scripts`]: the frame's script pass (`0086f670` and the condition caches' clear `005a38e0`;
//!   the pass itself, `00455490`, stays by address), a quest's run (`0060d4d0`), a cell's walk
//!   over its references (`TESObjectCELL::RunScripts`, `0054c740`), a reference's run
//!   (`TESObjectREFR::RunScript`, `00565870`: its inventory's scripts, then its own), the
//!   inventory's run (`InventoryChanges::RunScripts`, `004d2480`), the activate children's update
//!   (`TESObjectREFR::UpdateChildActivates`, `0056a380`) and the process lists' run of the actors'
//!   scripts (`ProcessLists::RunActorScripts`, `00978550`).
//! - [`cells`]: the passes over the loaded cells: `TES::RunAnimations` (`00455640`) and the
//!   references' sounds (`00455690`) over the interior cell or the grid (`004baba0`, `004bac20`;
//!   the cell's halves `00553820` and `TESObjectCELL::UpdateRefSounds` `005538e0` with its three
//!   form readers), the grid's managed-node steps (`004ba9a0`, `004baab0`, the cell's node update
//!   `00552840` and the exterior world's call `00554780`), the land quadrants' two marking passes
//!   (`0045c780`, `0045c840` and their cell walks), the cell's loaded test (`00450ff0`) and its
//!   reference lock (`00541ac0`, `00541ae0`).
//! - [`frame`]: `Main::OnIdle`'s steps: the player's update (`Main::OnIdle_UpdatePlayer`,
//!   `0086f940`) with the cell readers it asks every frame (`00425fd0`, `005445d0`, `00544c30`,
//!   `00544c60`, `00550200`, `TES`'s cell tests `00451530`) and its setters (`0086fba0`,
//!   `0086fbb0`, `0086fbc0`), the current grid cell's follow (`0086fbe0`), the process lists' and
//!   current cell's step (`0086fc60`), the menus' updates (`0086fd70`), the update record
//!   (`NiUpdateData`'s constructor `0043d410`) and the scene graph's parallel node update task
//!   (`0087cf50`).
//! - [`image_space`]: `Main::OnIdle_UpdateImageSpace` (`0086fd90`) and what it runs every frame:
//!   the running image-space modifier instances' expiry and apply (`005297b0`, `0052a920`,
//!   `005297e0`, `0052a060`, `0052a330`, `0052a670`), the modifier forms' expiry and the push of
//!   their interpolated values (`005316c0`, `00531720`, `00531d20` and their helpers `005330e0`,
//!   `005321d0`), the image-space manager (`004e3270`) and its per-frame steps (`00b8b500`,
//!   `00b8b9a0`, `00b8aea0`, `00b8ccb0`, `00b8d020`, `00b8b440`) with the setters, adders and
//!   effect steps the values go through; the clock (`00529990`, `0086ff50`) and the apply switch
//!   (`0086ff40`).
//! - [`player`]: `PlayerCharacter::Update` (`0093e860`), the player's per-frame update, which
//!   `Main::OnIdle_UpdatePlayer` (`0086f940`) calls through the player's slot 0x2f8 (in place when
//!   the slot holds it), and [`aim`]: `PlayerCharacter::UpdateAutoAimActor` (`00964260`), the
//!   auto aim and crosshair pick it runs every frame.
//! - [`controls`]: the controls' state the update asks for every key (`00a24660` and the device
//!   queries `00a24560`, `00a24180`, `00a23a50`, `00a23e10`, `00a24080`), the presses
//!   (`00a24280`, `00a23d40`) and the gamepad's axes (`00a23390`).
//! - [`player_steps`]: the player's per-frame steps the update asks every frame: its animations
//!   (`00950a60`, `00950930`) and their movement (`Actor::UpdateAnimationMovement`, `008885e0`),
//!   its 3D (`00950b60`), the temporary views and the view switch (`00950530`, `009503d0`,
//!   `00950110`), the action list (`00963e00`, `00963bf0`), the picked and dropped references
//!   (`00962d00`, `00962350`, `00954910`), the character controller's bodies (`00967950`,
//!   `00967a00`, `009678a0`), the border region (`00947b10`, `00947c90`), the combat state
//!   (`009444d0`), the greeting timer (`00953ce0`, `00953d00`, `00953d40`), the actor value sum
//!   (`0093ac20`), a health test (`00954cc0`), the player mover's side vector, turn timer and move
//!   mode (`009ea570`, `009ea2f0`, `009ea3e0`) and the player's small readers (`009442a0`,
//!   `00944320`, `009443a0`, `00944430`).
//! - [`readers`]: the small readers and setters the update asks every frame (settings' values,
//!   singletons, the player's view and control bytes, the moving tests, an animation's speed, the
//!   platform swap, a weapon's and a form's flags).
//! - [`script_blocks`]: the scripts' block tests, which the script runner (`005e1550`) asks every
//!   frame for every `Begin` block of every script that runs (`GameMode` `005c42a0`, `MenuMode`
//!   `005c4240`, `OnActivate` `005ca3f0` and the other 31 handlers of the block types' table),
//!   the event flags' body and the event list's test (`005ca1c0`, `005a8ef0`, `005a8d20`), a
//!   reference's action flags (`00572d30`, `00572db0`), the menu mode's condition (`0059c380`)
//!   and the command record lookup the runner asks for every command line (`005b1120`). The
//!   runner answers the table's word in place when it holds one of these handlers.
//! - [`cell_frame`]: the cell's per-frame update of its 3D (`00551890`), which the grid's managed-node
//!   step runs for every loaded cell every frame, with the fade in, terrain, emittance and queueing
//!   steps it takes (`005495a0`, `00557aa0`, `00557d10`, `00586170`, `00586390`, `00929260`,
//!   `004543c0`, `005524f0`, `0087aad0`, `0087abb0`, `005725f0`, `00569580`, `004bc2e0`, `004bc2c0`,
//!   the sky's instance `0046dd00`), and the references' animation step (`00567050`), which the
//!   cell's half of `TES::RunAnimations` runs for every reference, with the controller manager's
//!   finished sequences (`005672c0`, `0047b220`, `0047aa40`, `0047aa60`, `00495d20`, `00578a30`).
//! - [`changes`]: the change flags every reference's change mark reaches (`BGSSaveLoadGame::AddChange`
//!   `0084a690`, its test `0084a620` with `00570f00`, `00570f40`, `00462480`, `004077c0`, the changes
//!   map's `008457b0` and `00841100`).
//!
//! **Native.** The exe's order of work and every call that does work stay the exe's. The folded
//! getters the exe calls for a field are read in place: `TES::GetInteriorCell` (`005f36f0`, the
//! word at +0x34), `Script::GetProcessScripts` (`005ac740`, the byte at `0118c685`), a quest's data
//! (`005a8080`, +0x3c), a reference's extra data list (`005d43c0`, +0x44), a form's type
//! (`00401170`, the byte at +4), a cell's reference list (`009604f0`, +0xac), the current process
//! type (`00931850`: -1 without a process, else the process's level) and an integer setting's value
//! (`0043d4d0`, the word at +4 of the setting); and the one-instruction readers it calls: a simple
//! list's item, next and end test (`006815c0`, `00726070`, `008256d0`), a form's flags (`00440d80`,
//! `00440da0`), a reference's base form and process (`007af430`, `008d8520`), a process's level
//! (`0045cd60`), an inventory entry's form (`0044ddc0`), a grid's side (`0084e3a0`) and the
//! exterior world's word (`00559450`). A word the exe reads twice with nothing written between is
//! read once. The family's own getters (the manager `004e3270`, the clock `00529990`, the apply
//! switch `0086ff40`, the point test `00550200`) and the one-instruction readers of other families
//! (a reference's cell `008d6f30` and position `00436aa0`, `TES`'s instance list `0043b5d0`, the
//! frame timer's seconds `0084d030`) are read in place too, and `TES`'s world space getter
//! (`004fd3e0`), whose answer `0086fbe0` drops, is not asked. The other families' functions are
//! typed calls; a virtual call is the typed call of the body its slot holds when that is a known
//! typed body (a reference's actor test at 0x100, its 3D at 0x1d0), and through the slot otherwise.
//! Where the exe calls a body directly, so does this: the cell's script walk asks
//! `TESObjectREFR::Get3D` (`0043fcd0`) itself, never the reference's slot 0x1d0 (which the player's
//! class overrides).
//!
//! What stays by address: the script pass itself (`00455490`, by every caller and not registered:
//! a script or frame function may override it) and `Script::Run` (`005ac1e0`), both in
//! `overridable.tsv`; the menu mode
//! test, the inventory changes' getter (which may make them), the scratch reference's setters, the
//! memory context's entry and exit, the list removals, the sounds, the maps' iteration and every
//! function of the engine below.
//!
//! **JIP LN NVSE and the other extenders.** None of them wraps one of these functions. One seam
//! lies inside one: xNVSE's `OnRemoveIMOD` at the removal of an instance that ran out (`0086fe75`,
//! in `0086fd90`), whose `e.site` the typed body keeps at the same point, and xNVSE's
//! `OnCellRefsLoaded` at the cell update's first call (`005518a5`, in `00551890`), kept the same way.
//! `TES::UpdateCurrentGridCell` (`00452580`, JIP's mini map seam at `00452737`) stays by address.
//! xNVSE and JIP call `Script::Run` (`005ac1e0`) by address. JIP's animated-lights hook (H12) wraps
//! the two call sites of `TES::RunAnimations` (`008c7c4e`, `008c7e18`) and calls `00455640` by
//! address, which reaches the registration: no typed caller may fold `00455640` in.
//! `PlayerCharacter::Update` holds three seams, kept at the same points (JIP's ammunition switch
//! test `0x940998`, its `InteractionDisabled` activation `0x943279`, its mini map's seen bits
//! `0x9438f6`), and the auto aim one (JIP's `SetPCTarget`, `0x964675`): see [`player`] and
//! [`aim`]. xNVSE's `DisablePlayerControlsAlt` is read where the translations read it (the
//! control flags' test `005a03f0` and the update's control tests).
//!
//! **Which threads.** The script pass and the passes over the cells run on main; the grid's
//! managed-node steps run under the world manager's step (`00453550`), and a reference's script run
//! is also reached from the AI threads' process updates, and the node update task runs on the
//! parallel task threads: [`Threads::Both`]. The player's update, its auto aim, the controls'
//! state and the image-space update run on main. The floats (the activate children's timer, the sound chance) are `f64` rounded to `f32`
//! where the exe stores one, as the translations do, and a float the exe hands on through the x87
//! (the managed nodes' time, a sound's position) is quieted as the x87 does; logic and integers are
//! exact. The image-space floats: see [`image_space`]; the player's update's and the auto aim's
//! (which copies are quieted, which steps go through the x87 helpers): see [`player`] and [`aim`].

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, typed_call, AbiFn, Engine};

pub mod aim;
pub mod cell_frame;
pub mod cells;
pub mod changes;
pub mod controls;
pub mod frame;
pub mod grid_array;
pub mod grid_cell_array;
pub mod image_space;
pub mod player;
pub mod player_steps;
pub mod readers;
pub mod script_blocks;
pub mod scripts;
pub mod tes_helpers;
pub mod tes_settings;

/// This family's bit: what each `typed_call!` of it names. Id 48: the next free after the families
/// in main (up to 47) and the open pull requests (none adds one).
pub const FAMILY: FamilyId = FamilyId::new(48);

/// `NV_TYPED=game_update`. A native conversion proved by its differential tests: on unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `game_update:off`).
pub static GAME_UPDATE: Family = Family {
    name: "game_update",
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
        entry!(0x0086_f670, scripts::frame_scripts(u32)),
        entry!(0x005a_38e0, scripts::clear_condition_caches()),
        entry!(0x0060_d4d0, scripts::quest_run_script(u32)),
        entry!(0x0054_c740, scripts::cell_run_scripts(u32, u8, u32) -> u8),
        entry!(0x0056_5870, scripts::reference_run_script(u32) -> bool),
        entry!(0x004d_2480, scripts::inventory_run_scripts(u32, u32) -> bool),
        entry!(0x0056_a380, scripts::update_child_activates(u32) -> bool),
        entry!(0x0097_8550, scripts::run_actor_scripts(u32)),
        entry!(0x0045_5640, cells::run_animations(u32)),
        entry!(0x0045_5680, cells::clear_animation_count()),
        entry!(0x0045_5690, cells::update_ref_sounds_pass(u32)),
        entry!(0x004b_aba0, cells::grid_animations(u32)),
        entry!(0x004b_ac20, cells::grid_ref_sounds(u32)),
        entry!(0x0055_3820, cells::cell_animations(u32)),
        entry!(0x0055_38e0, cells::cell_update_ref_sounds(u32)),
        entry!(0x0055_3b60, cells::sound_chance(u32) -> i8),
        entry!(0x0055_3b90, cells::sound_range(u32) -> u8),
        entry!(0x0055_3bb0, cells::sound_record_flag(u32) -> bool),
        entry!(0x004b_a9a0, cells::grid_managed_nodes(u32, f32)),
        entry!(0x004b_aab0, cells::grid_node_updates(u32)),
        entry!(0x0055_2840, cells::cell_node_update(u32)),
        entry!(0x0055_4780, cells::exterior_world_step()),
        entry!(0x0045_c780, cells::mark_quadrants_first(u32)),
        entry!(0x0045_c840, cells::mark_quadrants_second(u32)),
        entry!(0x0045_c8d0, cells::mark_cell_first(u32, u32, u32, u8)),
        entry!(0x0045_c9a0, cells::quadrant_node(u32, u32) -> u32),
        entry!(0x0045_c9e0, cells::mark_cell_second(u32, u32, u32, u8)),
        entry!(0x0045_0ff0, cells::cell_is_loaded(u32) -> bool),
        entry!(0x0054_1ac0, cells::cell_lock_enter(u32)),
        entry!(0x0054_1ae0, cells::cell_lock_leave(u32)),
        entry!(0x004b_9e20, grid_array::grid_array_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004b_9e50, grid_array::grid_array_destructor_body(u32)),
        entry!(0x004b_9e70, grid_array::grid_array_init(u32)),
        entry!(0x004b_9e90, grid_array::grid_array_detach_all_call(u32)),
        entry!(0x004b_9eb0, grid_array::grid_array_detach_all(u32)),
        entry!(0x004b_9f10, grid_array::grid_array_set_center(u32, i32, i32) -> bool),
        entry!(0x004b_9f70, grid_array::grid_array_shift(u32, i32, i32)),
        entry!(0x004b_a3d0, grid_cell_array::grid_cell_array_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004b_a400, grid_cell_array::grid_cell_array_destructor_body(u32)),
        entry!(0x004b_a4e0, grid_cell_array::fn_004ba4e0(u32, u32, u32, u32)),
        entry!(0x004b_a550, grid_cell_array::grid_cell_array_set(u32, u32, u32, u32)),
        entry!(0x004b_a5a0, grid_cell_array::grid_cell_array_get_attached(u32, u32, u32) -> bool),
        entry!(0x004b_a5e0, grid_cell_array::grid_cell_array_init(u32)),
        entry!(0x004b_a600, grid_cell_array::grid_cell_array_kill_all(u32)),
        entry!(0x004b_a630, grid_cell_array::grid_cell_array_set_center(u32, i32, i32) -> bool),
        entry!(0x004b_a700, grid_cell_array::grid_cell_array_clear_item(u32, u32, u32)),
        entry!(0x004b_a740, grid_cell_array::grid_cell_array_move_item(u32, u32, u32, u32, u32)),
        entry!(0x004b_a770, grid_cell_array::grid_cell_array_swap_item(u32, u32, u32, u32, u32)),
        entry!(0x004b_a7d0, grid_cell_array::fn_004ba7d0(u32)),
        entry!(0x004b_a8d0, grid_cell_array::fn_004ba8d0(u32)),
        entry!(0x004b_a960, grid_cell_array::grid_cell_array_attach_to_world(u32, u32, u32, u32)),
        entry!(0x004b_aca0, grid_cell_array::fn_004baca0(u32, u8)),
        entry!(0x004b_ad40, grid_cell_array::fn_004bad40(u32)),
        entry!(0x004b_ae00, grid_cell_array::fn_004bae00(u32) -> u8),
        entry!(0x004b_ae20, grid_cell_array::fn_004bae20(u32, u8)),
        entry!(0x004b_aec0, grid_cell_array::grid_cell_array_clear_canopy_shadow_mask_texture(u32)),
        entry!(0x0086_f940, frame::update_player(u32)),
        entry!(0x0086_fba0, frame::set_attaching(u8)),
        entry!(0x0086_fbb0, frame::set_acoustic_space(u32)),
        entry!(0x0086_fbc0, frame::set_player_attaching(u32, u8)),
        entry!(0x0086_fbe0, frame::update_current_grid_cell(u32)),
        entry!(0x0086_fc60, frame::update_process_lists(u32)),
        entry!(0x0086_fd70, frame::menu_updates(u32)),
        entry!(0x0087_cf50, frame::node_update_task(u32, u32)),
        entry!(0x0043_d410, frame::update_data_new(u32, f32, u8, u8) -> u32),
        entry!(0x0042_5fd0, frame::cell_is_interior(u32) -> bool),
        entry!(0x0054_45d0, frame::cell_exterior_data(u32) -> u32),
        entry!(0x0054_4c30, frame::cell_grid_x(u32) -> i32),
        entry!(0x0054_4c60, frame::cell_grid_y(u32) -> i32),
        entry!(0x0055_0200, frame::cell_holds_point(u32, u32) -> bool),
        entry!(0x0045_1530, frame::tes_running_cell_tests(u32) -> bool),
        entry!(0x0086_fd90, image_space::update_image_space(u32, u8)),
        entry!(0x0086_ff40, image_space::instances_apply() -> u8),
        entry!(0x0086_ff50, image_space::add_shader_time(f32)),
        entry!(0x004e_3270, image_space::image_space_manager() -> u32),
        entry!(0x0052_9990, image_space::clock() -> f64),
        entry!(0x0052_97b0, image_space::form_instance_expired(u32) -> bool),
        entry!(0x0052_a920, image_space::temp_instance_expired(u32) -> bool),
        entry!(0x0052_97e0, image_space::form_instance_apply(u32)),
        entry!(0x0052_a060, image_space::dof_apply(u32)),
        entry!(0x0052_a330, image_space::rb_apply(u32)),
        entry!(0x0052_a670, image_space::drb_apply(u32)),
        entry!(0x0053_16c0, image_space::modifier_is_expired(u32, f32) -> bool),
        entry!(0x0053_1720, image_space::modifier_set_values(u32, f32, f32, u32)),
        entry!(0x0053_1d20, image_space::modifier_add_values(u32, f32, f32)),
        entry!(0x0053_30e0, image_space::clamp(u32, u32, u32)),
        entry!(0x0053_21d0, image_space::scale_color(u32, f32) -> u32),
        entry!(0x00b8_b500, image_space::manager_start_frame(u32)),
        entry!(0x00b8_b9a0, image_space::manager_reset_values(u32)),
        entry!(0x00b8_aea0, image_space::manager_reset_blend(u32)),
        entry!(0x00b8_af10, image_space::manager_keep_larger_25c(u32, f32)),
        entry!(0x00b8_af40, image_space::manager_add_260(u32, f32)),
        entry!(0x00b8_af60, image_space::manager_keep_larger_2f0(u32, f32)),
        entry!(0x00b8_af90, image_space::manager_add_2f4(u32, f32)),
        entry!(0x00b8_afb0, image_space::manager_keep_larger_264(u32, f32)),
        entry!(0x00b8_afe0, image_space::manager_add_268(u32, f32)),
        entry!(0x00b8_b000, image_space::manager_radial_blur(u32, f32, f32, f32, f32, f32, u32)),
        entry!(
            0x00b8_b060,
            image_space::manager_depth_radial_blur(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b8_b0d0, image_space::manager_dof(u32, f32, u32, f32, f32, f32)),
        entry!(0x00b8_b130, image_space::manager_add_dof(u32, f32, u32, f32, f32, f32)),
        entry!(0x00b8_b210, image_space::effect_set_mode(u32, u32)),
        entry!(0x00b8_b270, image_space::byte_array_set(u32, u32, u32)),
        entry!(0x00b8_bc20, image_space::effect_passes_on(u32)),
        entry!(0x00b8_b440, image_space::manager_set_globals(u32, u32)),
        entry!(0x00b8_b540, image_space::manager_weigh_color(u32, Ptr)),
        entry!(0x00b8_b610, image_space::manager_weigh_color_b(u32, Ptr)),
        entry!(0x00b8_b5c0, image_space::manager_add_color(u32, Ptr)),
        entry!(0x00b8_b690, image_space::manager_add_color_b(u32, Ptr)),
        entry!(
            0x00b8_b6e0,
            image_space::manager_add_radial_blur(u32, f32, f32, f32, f32, f32, Ptr)
        ),
        entry!(0x00b8_cb30, image_space::manager_set_table(u32, u32, u32, Ptr, f32)),
        entry!(0x00b8_cc20, image_space::manager_add_table(u32, u32, u32, Ptr, f32)),
        entry!(0x00b8_ccb0, image_space::manager_settle(u32)),
        entry!(0x00b8_d020, image_space::manager_hand_out(u32)),
        entry!(0x0093_e860, player::update(u32, f32)),
        entry!(0x0096_4260, aim::update_auto_aim_actor(u32)),
        entry!(0x00a2_4660, controls::control_state(u32, i32, u32) -> i32),
        entry!(0x00a2_4560, controls::device_state(u32, i32, u8, u32) -> i32),
        entry!(0x00a2_4180, controls::keyboard_state(u32, i32, u32) -> bool),
        entry!(0x00a2_3a50, controls::mouse_state(u32, i32, u32) -> bool),
        entry!(0x00a2_3e10, controls::gamepad_state(u32, i32, u32) -> bool),
        entry!(0x00a2_4080, controls::button_mask(u32, u32) -> u32),
        entry!(0x00a2_4280, controls::set_control_held(u32, i32)),
        entry!(0x00a2_3d40, controls::gamepad_press(u32, i32)),
        entry!(0x00a2_3390, controls::axis_value(u32, i32, u32) -> i32),
        entry!(0x0040_3e20, readers::setting_float(u32) -> u32),
        entry!(0x0040_8d60, readers::setting_byte(u32) -> u32),
        entry!(0x0040_3df0, readers::setting_string(u32) -> u32),
        entry!(0x0045_3a70, readers::audio() -> u32),
        entry!(0x0087_7720, readers::controls(u32) -> u32),
        entry!(0x0045_7fe0, readers::ticks() -> u32),
        entry!(0x0045_c670, readers::world_root() -> u32),
        entry!(0x0055_8310, readers::first_child(u32) -> u32),
        entry!(0x004e_af60, readers::third_person(u32) -> u8),
        entry!(0x005a_03f0, readers::controls_disabled(u32, u32) -> bool),
        entry!(0x005a_03d0, readers::control_flags(u32) -> u8),
        entry!(0x005a_1e50, readers::byte_658(u32) -> u8),
        entry!(0x0057_21e0, readers::temporary_view(u32) -> bool),
        entry!(0x004d_1360, readers::weight_mode_one(u32) -> bool),
        entry!(0x0049_38e0, readers::is_moving(u32) -> bool),
        entry!(0x0049_97b0, readers::is_walking(u32) -> bool),
        entry!(0x0088_b030, readers::set_animation_speed(u32, f32)),
        entry!(0x004b_71d0, readers::platform_swap() -> bool),
        entry!(0x004b_7210, readers::platform_swap_word() -> u32),
        entry!(0x004b_9930, readers::setting_off(u32) -> bool),
        entry!(0x0045_6c70, readers::world_flag() -> u8),
        entry!(0x0052_5430, readers::word_8_set(u32) -> bool),
        entry!(0x0052_4b60, readers::ammo_per_shot(u32) -> u8),
        entry!(0x0064_50c0, readers::is_melee(u32) -> bool),
        entry!(0x0050_d4a0, readers::flag_10(u32) -> bool),
        entry!(0x004a_d030, readers::biped_flag_2000(u32) -> bool),
        entry!(0x0095_0a60, player_steps::animation(u32, u8) -> u32),
        entry!(0x0095_0b60, player_steps::player_3d(u32) -> u32),
        entry!(0x0094_42a0, player_steps::float_10c(u32) -> f32),
        entry!(0x0094_4320, player_steps::word_688(u32) -> u32),
        entry!(0x0094_43a0, player_steps::counter_attack_timer(u32) -> f32),
        entry!(0x0094_4430, player_steps::flag_20000(u32) -> bool),
        entry!(0x0096_3e00, player_steps::remove_player_action(u32, u32, u32)),
        entry!(0x0096_3bf0, player_steps::age_actions(u32)),
        entry!(0x0096_7950, player_steps::standing_reference(u32) -> u32),
        entry!(0x0096_7a00, player_steps::bumped_reference(u32) -> u32),
        entry!(0x0096_78a0, player_steps::standing_on_furniture(u32) -> bool),
        entry!(0x0096_2d00, player_steps::update_picked(u32)),
        entry!(0x0096_2350, player_steps::activate_dropped(u32)),
        entry!(0x0095_4910, player_steps::set_flag_400000(u32, u8)),
        entry!(0x0094_7b10, player_steps::check_border_region(u32)),
        entry!(0x0094_7c90, player_steps::set_last_good_position(u32)),
        entry!(0x0094_44d0, player_steps::update_player_combat(u32, f32)),
        entry!(0x0095_3ce0, player_steps::reset_greet(u32)),
        entry!(0x0095_3d00, player_steps::greet_timeout(u32)),
        entry!(0x0095_3d40, player_steps::greet_timer(u32)),
        entry!(0x0095_0530, player_steps::update_temp_first_person(u32)),
        entry!(0x0095_03d0, player_steps::update_temp_third_person(u32)),
        entry!(0x0095_0110, player_steps::set_first_person(u32, u8) -> bool),
        entry!(0x0095_4cc0, player_steps::below_value_2e(u32) -> bool),
        entry!(0x0093_ac20, player_steps::actor_value_sum(u32, u32) -> i32),
        entry!(0x0095_0930, player_steps::update_animations(u32)),
        entry!(0x009e_a570, player_steps::set_side(u32, u32)),
        entry!(0x009e_a2f0, player_steps::update_turn_timer(u32, f32)),
        entry!(0x009e_a3e0, player_steps::force_move_mode(u32, u32)),
        entry!(0x0088_85e0, player_steps::update_animation_movement(u32, u32, f32)),
        entry!(0x005c_42a0, script_blocks::game_mode(script_blocks::Command) -> bool),
        entry!(0x005c_4240, script_blocks::menu_mode(script_blocks::Command) -> bool),
        entry!(0x005c_a3f0, script_blocks::on_activate(script_blocks::Command) -> bool),
        entry!(0x005c_a200, script_blocks::on_add(script_blocks::Command) -> bool),
        entry!(0x005c_a2d0, script_blocks::on_equip(script_blocks::Command) -> bool),
        entry!(0x005c_a330, script_blocks::on_unequip(script_blocks::Command) -> bool),
        entry!(0x005c_a390, script_blocks::on_drop(script_blocks::Command) -> bool),
        entry!(0x005c_a950, script_blocks::say_to_done(script_blocks::Command) -> bool),
        entry!(0x005c_a670, script_blocks::on_hit(script_blocks::Command) -> bool),
        entry!(0x005c_a6e0, script_blocks::on_hit_with(script_blocks::Command) -> bool),
        entry!(0x005c_a800, script_blocks::on_death(script_blocks::Command) -> bool),
        entry!(0x005c_a8d0, script_blocks::on_murder(script_blocks::Command) -> bool),
        entry!(0x005c_a930, script_blocks::on_combat_end(script_blocks::Command) -> bool),
        entry!(0x005c_a9b0, script_blocks::on_package_start(script_blocks::Command) -> bool),
        entry!(0x005c_aa20, script_blocks::on_package_done(script_blocks::Command) -> bool),
        entry!(0x005c_42e0, script_blocks::script_effect_start(script_blocks::Command) -> bool),
        entry!(0x005c_4320, script_blocks::script_effect_finish(script_blocks::Command) -> bool),
        entry!(0x005c_4360, script_blocks::script_effect_update(script_blocks::Command) -> bool),
        entry!(0x005c_aa90, script_blocks::on_package_change(script_blocks::Command) -> bool),
        entry!(0x005c_ab00, script_blocks::on_load(script_blocks::Command) -> bool),
        entry!(0x005c_ab60, script_blocks::on_magic_effect_hit(script_blocks::Command) -> bool),
        entry!(0x005c_a260, script_blocks::on_sell(script_blocks::Command) -> bool),
        entry!(0x005c_abd0, script_blocks::on_trigger(script_blocks::Command) -> bool),
        entry!(0x005c_a860, script_blocks::on_start_combat(script_blocks::Command) -> bool),
        entry!(0x005c_ac40, script_blocks::on_trigger_enter(script_blocks::Command) -> bool),
        entry!(0x005c_acb0, script_blocks::on_trigger_leave(script_blocks::Command) -> bool),
        entry!(0x005c_ab30, script_blocks::on_reset(script_blocks::Command) -> bool),
        entry!(0x005c_a540, script_blocks::on_open(script_blocks::Command) -> bool),
        entry!(0x005c_a570, script_blocks::on_close(script_blocks::Command) -> bool),
        entry!(0x005c_a5a0, script_blocks::on_grab(script_blocks::Command) -> bool),
        entry!(0x005c_a5d0, script_blocks::on_release(script_blocks::Command) -> bool),
        entry!(
            0x005c_a600,
            script_blocks::on_destruction_stage_change(script_blocks::Command) -> bool
        ),
        entry!(0x005c_a510, script_blocks::on_fire(script_blocks::Command) -> bool),
        entry!(0x005c_a470, script_blocks::on_npc_activate(script_blocks::Command) -> bool),
        entry!(0x005c_a1c0, script_blocks::event_flag(u32, u32, u32, u32, u32)),
        entry!(0x005a_8ef0, script_blocks::has_event(u32, u32, u32) -> bool),
        entry!(0x005a_8d20, script_blocks::add_event(u32, u32)),
        entry!(0x0057_2d30, script_blocks::has_action(u32, u32) -> bool),
        entry!(0x0057_2db0, script_blocks::clear_action(u32, u32)),
        entry!(0x0059_c380, script_blocks::menu_mode_condition(u32, u32, u32, u32) -> bool),
        entry!(0x005b_1120, script_blocks::function_definition(i32) -> u32),
        entry!(0x0055_1890, cell_frame::cell_update_3d(u32, f32, u8)),
        entry!(0x0054_95a0, cell_frame::cell_distant_loaded(u32) -> bool),
        entry!(0x0055_7aa0, cell_frame::cell_start_fade_in(u32)),
        entry!(0x0055_7d10, cell_frame::cell_state_set(u32) -> bool),
        entry!(0x0058_6170, cell_frame::world_terrain_manager(u32) -> u32),
        entry!(0x0058_6390, cell_frame::world_parent_for(u32, i32) -> u32),
        entry!(0x0092_9260, cell_frame::terrain_set_flag(u32, u8)),
        entry!(0x0045_43c0, cell_frame::cell_havok_world(u32) -> u32),
        entry!(0x0055_24f0, cell_frame::queue_pending(u32)),
        entry!(0x0087_aad0, cell_frame::queue_update(u32, u32)),
        entry!(0x0087_abb0, cell_frame::queue_second(u32, u32)),
        entry!(0x0057_25f0, cell_frame::reference_light(u32) -> u32),
        entry!(0x0056_9580, cell_frame::reference_emittance_source(u32) -> u32),
        entry!(0x004b_c2e0, cell_frame::light_set_color(u32, u32)),
        entry!(0x004b_c2c0, cell_frame::light_bump_revision(u32)),
        entry!(0x0046_dd00, cell_frame::sky_instance() -> u32),
        entry!(0x0056_7050, cell_frame::reference_animation_step(u32)),
        entry!(0x0056_72c0, cell_frame::reference_end_sequence(u32, u32)),
        entry!(0x0047_b220, cell_frame::manager_finish_sequence(u32, u32, f32)),
        entry!(0x0047_aa40, cell_frame::manager_set_active(u32, u8)),
        entry!(0x0047_aa60, cell_frame::flags_set(u32, u8, u16)),
        entry!(0x0049_5d20, cell_frame::manager_sequence_at(u32, u32) -> u32),
        entry!(
            0x0057_8a30,
            cell_frame::reference_set_last_finished_sequence(u32, u32)
        ),
        entry!(0x0084_a690, changes::add_change(u32, u32, u32, bool)),
        entry!(0x0084_a620, changes::change_recorded(u32, u32, bool) -> bool),
        entry!(0x0084_57b0, changes::add_change_flags(u32, u32, u32)),
        entry!(0x0084_1100, changes::or_bits(u32, u32)),
        entry!(0x0057_0f00, changes::game_recording(u32) -> bool),
        entry!(0x0057_0f40, changes::flag_244_clear(u32) -> bool),
        entry!(0x0046_2480, changes::thread_not_loading(u32) -> bool),
        entry!(0x0040_77c0, changes::form_temporary(u32) -> bool),
        entry!(0x0045_cb90, tes_settings::held_word_set(Ptr) -> bool),
        entry!(0x0045_cbc0, tes_settings::water_height(Ptr, Ptr, Ptr) -> f32),
        entry!(0x0045_cd80, tes_settings::world_space_water_height(Ptr) -> f32),
        entry!(0x0045_cda0, tes_settings::visit_loaded_cells(Ptr)),
        entry!(0x0045_ce40, tes_settings::counter_up(Ptr)),
        entry!(0x0045_ce60, tes_settings::counter_down(Ptr)),
        entry!(0x0045_ce80, tes_settings::set_word_4_through(Ptr, u32) -> Ptr),
        entry!(0x0045_cea0, tes_settings::set_word_4(Ptr, u32) -> Ptr),
        entry!(0x0045_cee0, tes_settings::free_node(Ptr, Ptr)),
        entry!(0x0045_cf30, tes_settings::ini_setting_byte(Ptr, Ptr, u8) -> Ptr),
        entry!(0x0045_cfb0, tes_settings::setting_byte(Ptr, Ptr, u8) -> Ptr),
        entry!(0x0045_cfe0, tes_settings::ini_setting_word(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0045_d060, tes_settings::renderer_setting_float(Ptr, Ptr, f32) -> Ptr),
        entry!(0x0045_d0e0, tes_settings::renderer_setting_delete(Ptr, u32) -> Ptr),
        entry!(0x0045_d110, tes_settings::renderer_setting_destruct(Ptr)),
        entry!(0x0045_d180, tes_settings::renderer_collection() -> Ptr),
        entry!(0x0045_d190, tes_settings::make_renderer_collection()),
        entry!(0x0045_d220, tes_settings::renderer_collection_construct(Ptr) -> Ptr),
        entry!(0x0045_d240, tes_settings::renderer_collection_destruct(Ptr)),
        entry!(0x0045_3850, tes_helpers::scaled_frame_seconds() -> f32),
        entry!(0x0045_3860, tes_helpers::lock_step(Ptr, u8)),
        entry!(0x0045_38a0, tes_helpers::enter_lock(Ptr, u32)),
        entry!(0x0045_38c0, tes_helpers::leave_lock(Ptr)),
        entry!(0x0045_38e0, tes_helpers::enter_critical_section(Ptr, u32)),
        entry!(0x0045_3900, tes_helpers::node_updates(Ptr)),
        entry!(0x0045_3940, tes_helpers::grid_reset(Ptr)),
        entry!(0x0045_3980, tes_helpers::loaded_cells_count(Ptr) -> u32),
        entry!(0x0045_39a0, tes_helpers::reset(Ptr, u8, u8)),
        entry!(0x0045_64f0, tes_helpers::strnicmp(Ptr, Ptr, u32) -> i32),
        entry!(0x0045_6510, tes_helpers::dump_word() -> u32),
        entry!(0x0045_6a20, tes_helpers::file_finder_exist(u32, u32, u32, u32) -> u32),
        entry!(0x0045_6a60, tes_helpers::cell_or_grid_query(Ptr) -> u32),
        entry!(0x0045_6aa0, tes_helpers::toggle_cell_setting(Ptr) -> u32),
        entry!(0x0045_6b10, tes_helpers::save_world(Ptr, u32)),
        entry!(0x0045_6be0, tes_helpers::toggle_world(Ptr)),
        entry!(0x0045_6c80, tes_helpers::set_world_flag(u8)),
        entry!(0x0045_6c90, tes_helpers::set_ragdoll_byte(u8)),
        entry!(0x0045_6cb0, tes_helpers::set_byte_60(Ptr, u8)),
        entry!(0x0045_6d00, tes_helpers::show_kind(Ptr, i32, u8, u8)),
        entry!(0x0045_7000, tes_helpers::set_kind_flag(u32, u8)),
        entry!(0x0045_7050, tes_helpers::grid_cell(Ptr, u32, u32) -> u32),
    ]
}

/// The setting `uGridsToLoad` (`011c63cc`): its value is the word at +4 (`0043d4d0`, in place).
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
/// `TES`'s grid (+8) and loaded interior cell (+0x34, `TES::GetInteriorCell` `005f36f0`).
const TES_GRID: u32 = 0x08;
const TES_INTERIOR_CELL: u32 = 0x34;
/// A cell's load state (+0x26, 6 when loaded), its reference list (+0xac, `009604f0`) and its
/// loaded data (+0xc4).
const CELL_STATE: u32 = 0x26;
const CELL_LOADED: u8 = 6;
const CELL_REFERENCES: u32 = 0xac;
const CELL_LOADED_DATA: u32 = 0xc4;
/// A form's type byte (+4, `00401170`) and a reference's extra data list (+0x44, `005d43c0`).
const FORM_TYPE: u32 = 4;
const REFERENCE_EXTRA_LIST: u32 = 0x44;

/// `uGridsToLoad`'s value, read in place each time the exe asks.
#[inline]
fn grids_to_load(e: &Engine) -> u32 {
    e.mem.u32(GRIDS_TO_LOAD + 4)
}

/// A form's type byte, as the exe's `00401170` answers it.
#[inline]
fn form_type(e: &Engine, form: u32) -> u32 {
    u32::from(e.mem.u8(form.wrapping_add(FORM_TYPE)))
}

/// The item a simple list's node holds (`006815c0` answers the node, the item is its first word).
#[inline]
fn node_item(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The node after `node` (`00726070`, the word at +4).
#[inline]
fn node_next(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// The list's end test (`008256d0`: both words of the node zero).
#[inline]
fn node_is_end(e: &Engine, node: u32) -> bool {
    e.mem.u32(node.wrapping_add(4)) == 0 && e.mem.u32(node) == 0
}

/// A grid's side (`0084e3a0`, the word at +0xc).
#[inline]
fn grid_side(e: &Engine, grid: u32) -> u32 {
    e.mem.u32(grid.wrapping_add(0xc))
}
/// The address of the grid's slot at (x, y) (`GridCellArray::Get`, the multibound family's).
#[inline]
fn grid_slot(e: &mut Engine, grid: u32, x: u32, y: u32) -> u32 {
    typed_call!(
        crate::multibound::FAMILY,
        0x004b_a490,
        crate::multibound::getters::grid_cell(e, Ptr::new(grid), x, y)
    )
}

/// A reference's 3D slot (0x1d0) and `TESObjectREFR`'s body in it (`0043fcd0`, the dispatch
/// family's).
const SLOT_3D: u32 = 0x1d0;
const REFERENCE_3D_BODY: u32 = 0x0043_fcd0;

/// A reference's 3D: `TESObjectREFR`'s body as its typed call when the slot holds it, any other
/// through the slot.
#[inline]
fn ref_3d(e: &mut Engine, reference: u32) -> u32 {
    if crate::slot_target(e, reference, SLOT_3D) == REFERENCE_3D_BODY {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, Ptr::new(reference))
        )
        .addr()
    } else {
        e.vcall(reference, SLOT_3D, &engine_core::args![]).u32()
    }
}
