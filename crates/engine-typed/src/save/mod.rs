//! The save family: the work a save does in its one frame, made native. A quicksave is one frame of
//! about 100 ms in the port (2026-11-20, the hitch log: 102-105 ms every time); most of it is the
//! body's walk of the changed forms, each form id it writes turned into a save index through the
//! form id map, and the forms' own save code (measure/smooth-200/SAVE-DESIGN.md).
//!
//! - [`refs`]: the form id map (`BGSSaveLoadFormIDMap`): an id's index, got or added (`00846c90`)
//!   and resolved back (`00846d20`); the word maps' `SetAt` (`00844700`) with the item functions
//!   their vtable holds; the three-byte index (`BGSNumericIDIndex`: `0084eaf0`, `00853500`,
//!   `00853570`) and the save buffer's two `SaveFormID`s (`00865db0`, `00865df0`), which every form
//!   reference a save writes goes through. The map's lookup (`00853130`) is the dispatch family's.
//! - [`references_map`]: the references of a save that wait for their cell to load
//!   (`BGSSaveLoadReferencesMap`), with its maps' constructors and destructors.
//!
//! What stays by address: the save buffer's append (`00865570`), the allocator (`00401000`) in
//! [`refs`] ([`references_map`] reaches it through the C runtime family's native `operator new`),
//! and any map whose vtable holds other functions than the word map's (called through the vtable,
//! as the exe calls them).
//!
//! Stage 1: the objects stay in guest memory where the game made them; each function stays
//! registered at its exe address. **Threads.** The save runs on the main thread, but `SetAt` is the
//! one body of every word map's insert (the combat maps the AI threads fill too), so the row says
//! [`Threads::Both`]. There are no floats here: every function is integer and pointer work, exact.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

use global_data::print_entry;

pub mod calendar;
pub mod change_flags;
pub mod changes_map;
pub mod defines;
pub mod game;
pub mod global_data;
pub mod header;
pub mod history;
pub mod initial_data;
pub mod load_form_buffer;
pub mod load_game_buffer;
pub mod load_game_sub_buffer;
pub mod manager;
pub mod manager_ops;
pub mod memory;
pub mod misc_small;
pub mod references_map;
pub mod refs;
pub mod run_00845230;
pub mod run_00867510;
pub mod save_file;
pub mod save_form_buffer;
pub mod savegame_buffer;
pub mod structs;
pub mod unloaded_form_buffer;

/// This family's bit: what each `typed_call!` of it names (assigned by the lead, 2026-11-21).
pub const FAMILY: FamilyId = FamilyId::new(16);

/// `NV_TYPED=save`. Native code, so on by its differential tests and planted mutants (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static SAVE: Family = Family {
    name: "save",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![
        entry!(0x0046_9860, refs::is_created_id(Ptr, u32) -> bool),
        entry!(0x0084_4700, refs::set_at(Ptr, u32, u32)),
        entry!(0x0084_4a70, refs::new_item(Ptr) -> Ptr),
        entry!(0x006f_99e0, refs::allocate_item(Ptr) -> Ptr),
        entry!(0x0086_3840, refs::set_value(Ptr, Ptr, u32, u32)),
        entry!(0x0084_6c90, refs::get_or_add_index(Ptr, u32) -> u32),
        entry!(0x0084_6d20, refs::resolve_index(Ptr, u32) -> u32),
        entry!(0x0084_eaf0, refs::index_new(Ptr) -> Ptr),
        entry!(0x0085_3500, refs::get_numeric_id(Ptr) -> u32),
        entry!(0x0085_3570, refs::set_numeric_id(Ptr, u32)),
        entry!(0x0086_5db0, refs::save_numeric_form_id(Ptr, u32, u32)),
        entry!(0x0086_5df0, refs::save_form_id(Ptr, Ptr, u32)),
        entry!(0x0085_3240, references_map::delete_item(Ptr, Ptr)),
        entry!(0x0085_3270, references_map::new_bucket_table_a8(Ptr, u32) -> Ptr),
        entry!(0x0085_3370, references_map::new_bucket_table_c8(Ptr, u32) -> Ptr),
        entry!(0x0085_30c0, references_map::new_bucket_table_88(Ptr, u32) -> Ptr),
        entry!(0x0085_2fa0, references_map::new_map_28(Ptr, u32) -> Ptr),
        entry!(0x0085_2fd0, references_map::new_map_48(Ptr, u32) -> Ptr),
        entry!(0x0085_3000, references_map::new_map_68(Ptr, u32) -> Ptr),
        entry!(0x0085_2810, references_map::new_cell_numeric_id_array_map(Ptr) -> Ptr),
        entry!(0x0085_2a70, references_map::new_references_map(Ptr) -> Ptr),
        entry!(0x0085_3210, references_map::destroy_bucket_table_88(Ptr)),
        entry!(0x0085_3340, references_map::destroy_bucket_table_a8(Ptr)),
        entry!(0x0085_3440, references_map::destroy_bucket_table_c8(Ptr)),
        entry!(0x0085_31b0, references_map::destroy_map_28(Ptr)),
        entry!(0x0085_32e0, references_map::destroy_map_48(Ptr)),
        entry!(0x0085_33e0, references_map::destroy_map_68(Ptr)),
        entry!(0x0085_2870, references_map::destroy_cell_numeric_id_array_map(Ptr)),
        entry!(0x0085_2b60, references_map::clear_references_map(Ptr)),
        entry!(0x0085_2ae0, references_map::destroy_references_map(Ptr)),
        entry!(0x0085_2d20, references_map::load_references_for_cell(Ptr, Ptr, u32)),
        entry!(0x0085_2a10, references_map::remove_reference_from_cell_array_map(Ptr, u32, u32)),
        entry!(0x0085_2c00, references_map::add_reference_to_world_cell_array_map(Ptr, u32, u32, Ptr)),
        entry!(0x0085_2cd0, references_map::remove_reference_from_world_cell_array_map(Ptr, u32, u32, Ptr)),
        entry!(0x0085_2e40, references_map::load_changed_reference(Ptr, u32, u32)),
        entry!(0x0085_2840, references_map::delete_cell_numeric_id_array_map(Ptr, u32) -> Ptr),
        entry!(0x0085_3030, references_map::delete_map_28(Ptr, u32) -> Ptr),
        entry!(0x0085_3060, references_map::delete_map_48(Ptr, u32) -> Ptr),
        entry!(0x0085_3090, references_map::delete_map_68(Ptr, u32) -> Ptr),
        entry!(0x0085_3470, references_map::delete_bucket_table_88(Ptr, u32) -> Ptr),
        entry!(0x0085_34a0, references_map::delete_bucket_table_a8(Ptr, u32) -> Ptr),
        entry!(0x0085_34d0, references_map::delete_bucket_table_c8(Ptr, u32) -> Ptr),
        entry!(0x0084_6f30, game::bgssaveloadgame_bgssaveloadgame(Ptr) -> Ptr),
        entry!(0x0084_71f0, game::fn_008471f0(Ptr)),
        entry!(0x0084_73c0, game::fn_008473c0(Ptr, u32) -> Ptr),
        entry!(0x0084_73f0, game::fn_008473f0(Ptr, u32) -> Ptr),
        entry!(0x0084_7420, game::fn_00847420(Ptr, u32) -> Ptr),
        entry!(0x0084_7450, game::fn_00847450(Ptr, u32) -> Ptr),
        entry!(0x0084_7480, game::bgssaveloadgame_create()),
        entry!(0x0084_7500, game::fn_00847500()),
        entry!(0x0084_7540, game::fn_00847540(Ptr, u32) -> Ptr),
        entry!(0x0084_7570, game::bgssaveloadgame_get_current_minor_version(Ptr) -> u8),
        entry!(0x0084_7590, game::bgssaveloadgame_save_plugin_list(Ptr, Ptr)),
        entry!(0x0084_7660, game::bgssaveloadgame_load_plugin_list(Ptr, Ptr) -> bool),
        entry!(0x0084_7850, game::bgssaveloadgame_save_game(Ptr, Ptr)),
        entry!(0x0084_7cd0, game::fn_00847cd0(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0084_7d50, game::fn_00847d50(Ptr) -> Ptr),
        entry!(0x0084_7d70, game::fn_00847d70(Ptr) -> u32),
        entry!(0x0084_7d90, game::fn_00847d90(Ptr) -> u32),
        entry!(0x0084_7df0, game::bgssaveloadgame_load_game(Ptr, Ptr, bool) -> bool),
        entry!(0x0084_8ca0, game::fn_00848ca0(Ptr, bool)),
        entry!(0x0084_8cf0, game::fn_00848cf0(Ptr) -> bool),
        entry!(0x0084_8d10, game::fn_00848d10()),
        entry!(0x0084_8d30, game::fn_00848d30()),
        entry!(0x0084_8d50, game::bgsloadgamebuffer_delete_buffer(Ptr)),
        entry!(0x0084_8d90, game::fn_00848d90(Ptr, bool)),
        entry!(0x0084_8dd0, game::fn_00848dd0(Ptr) -> bool),
        entry!(0x0084_8df0, game::fn_00848df0(Ptr, u8)),
        entry!(0x0084_8e10, game::fn_00848e10(Ptr)),
        entry!(0x0084_8e40, game::fn_00848e40(u8)),
        entry!(0x0084_8e70, game::fn_00848e70(Ptr, Ptr, Ptr)),
        entry!(0x0084_9220, game::fn_00849220(Ptr) -> u32),
        entry!(0x0084_9240, game::fn_00849240(Ptr, bool)),
        entry!(0x0084_9280, game::fn_00849280(Ptr) -> Ptr),
        entry!(0x0084_9540, game::fn_00849540(Ptr, bool)),
        entry!(0x0084_9590, game::fn_00849590(Ptr) -> bool),
        entry!(0x0084_95b0, game::fn_008495b0(Ptr)),
        entry!(0x0084_95d0, game::bgssaveloadgame_load_form(Ptr, Ptr)),
        entry!(0x0084_9730, game::bgssaveloadgame_unload_form(Ptr, Ptr, bool)),
        entry!(0x0084_9a50, game::fn_00849a50(Ptr, u32)),
        entry!(0x0084_9a70, game::fn_00849a70(Ptr, u32, u32)),
        entry!(0x0084_9a90, game::fn_00849a90(Ptr, Ptr) -> bool),
        entry!(0x0084_9b10, game::bgssaveloadgame_load_cell(Ptr, Ptr)),
        entry!(0x0084_9c00, game::fn_00849c00(Ptr, bool)),
        entry!(0x0084_9c80, game::fn_00849c80(Ptr) -> u32),
        entry!(0x0084_9ca0, game::fn_00849ca0(Ptr, u32) -> u32),
        entry!(0x0084_9cc0, game::fn_00849cc0(Ptr, u32) -> bool),
        entry!(0x0084_9ce0, game::fn_00849ce0(Ptr, u32) -> bool),
        entry!(0x0084_9d00, game::bgssaveloadgame_check_initial_data(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x0084_a360, game::fn_0084a360(Ptr, bool)),
        entry!(0x0084_a3a0, game::bgssaveloadgame_handle_unrevertible_changes(Ptr, Ptr, u32, bool) -> bool),
        entry!(0x0084_a520, game::bgssaveloadgame_queue_init_package_locations(Ptr, Ptr)),
        entry!(0x0084_a580, game::bgssaveloadgame_cancel_init_package_locations(Ptr, Ptr)),
        entry!(0x0084_a5b0, game::fn_0084a5b0(Ptr)),
        entry!(0x0084_a810, game::bgssaveloadgame_queue_sub_buffer(Ptr, u32, u32, u32)),
        entry!(0x0084_ab00, game::bgssaveloadgame_save_game_warning_function(Ptr, u32, u32)),
        entry!(0x0084_a6d0, game::bgssaveloadgame_get_change(Ptr, Ptr, u32) -> bool),
        entry!(0x0084_a700, game::fn_0084a700(Ptr, Ptr, u32) -> bool),
        entry!(0x0084_a740, game::fn_0084a740(Ptr, Ptr) -> bool),
        entry!(0x0084_a780, game::fn_0084a780(Ptr, Ptr, u32)),
        entry!(0x0084_a7c0, game::bgssaveloadgame_remove_changes(Ptr, Ptr)),
        entry!(0x0084_a840, game::fn_0084a840(Ptr)),
        entry!(0x0084_a880, game::bgssaveloadgame_clear_form(Ptr, Ptr)),
        entry!(0x0084_a9c0, game::bgssaveloadgame_clear_form_id(Ptr, u32)),
        entry!(0x0084_a9f0, game::bgssaveloadgame_delete_form(Ptr, Ptr)),
        entry!(0x0084_aa90, game::fn_0084aa90(Ptr, u32) -> u32),
        entry!(0x0084_aad0, game::fn_0084aad0(Ptr, u32) -> bool),
        entry!(0x0084_b450, game::fn_0084b450(Ptr) -> u8),
        entry!(0x0084_b470, game::fn_0084b470(Ptr, u32)),
        entry!(0x0084_b490, game::fn_0084b490(Ptr, u32, u32)),
        entry!(0x0084_b4b0, game::fn_0084b4b0(Ptr, u32) -> Ptr),
        entry!(0x0084_b4e0, game::fn_0084b4e0(Ptr, u32) -> Ptr),
        entry!(0x0084_b510, game::fn_0084b510(Ptr, u32) -> Ptr),
        entry!(0x0084_b540, game::fn_0084b540(Ptr, u32) -> Ptr),
        entry!(0x0084_b570, game::fn_0084b570(Ptr) -> Ptr),
        entry!(0x0084_b5a0, game::fn_0084b5a0(Ptr)),
        entry!(0x0084_b650, game::fn_0084b650(Ptr, u32) -> Ptr),
        entry!(0x0084_b6c0, game::fn_0084b6c0(Ptr)),
        entry!(0x0084_b750, game::fn_0084b750(Ptr, u32) -> Ptr),
        entry!(0x0084_b8b0, game::fn_0084b8b0(Ptr, u32, u32, u32) -> bool),
        entry!(0x0084_b990, game::fn_0084b990(Ptr, u32, u32, u32, u32)),
        entry!(0x0084_b9c0, game::fn_0084b9c0(Ptr)),
        entry!(0x0084_ba20, game::fn_0084ba20(Ptr)),
        entry!(0x0084_ba50, game::fn_0084ba50(Ptr) -> u32),
        entry!(0x0084_ba70, game::fn_0084ba70(Ptr, u32)),
        entry!(0x0084_baa0, game::fn_0084baa0(Ptr, u32) -> Ptr),
        entry!(0x0084_bad0, game::fn_0084bad0(Ptr, u32) -> Ptr),
        entry!(0x0084_bb00, game::fn_0084bb00(Ptr, u32) -> Ptr),
        entry!(0x0084_bb30, game::fn_0084bb30(Ptr) -> u32),
        entry!(0x0084_bc20, game::fn_0084bc20(u32, u32)),
        entry!(0x0084_6c50, refs::clear_form_id_map(Ptr)),
        entry!(0x0084_6d80, refs::translate_form_id(Ptr, u32) -> u32),
        entry!(0x0084_6e00, refs::form_id_map_save(Ptr, Ptr)),
        entry!(0x0084_6e70, refs::form_id_map_load(Ptr, Ptr)),
        entry!(0x0084_5e50, defines::load_game_size_from_file(u32, Ptr, u32) -> u32),
        entry!(0x0084_6190, defines::get_location_cell_or_world(u32, Ptr, Ptr) -> bool),
        entry!(0x0084_5d00, defines::save_game_data_to_file_function(u32, u32, u32) -> u32),
        entry!(0x0084_5d20, defines::load_game_data_from_file_function(u32, u32, u32) -> u32),
        entry!(0x0084_5d40, defines::get_size_type_for_size(u32) -> u32),
        entry!(0x0084_5d70, defines::get_size_type_size(u32) -> u32),
        entry!(0x0084_5d80, defines::save_game_size_to_file(u32, u32, u32)),
        entry!(0x0084_5de0, defines::save_game_size_to_buffer(u32, u32, u32)),
        entry!(0x0084_5ee0, defines::load_game_size_from_buffer(u32, Ptr, u32) -> u32),
        entry!(0x0084_5f70, defines::fn_00845f70(u32) -> u32),
        entry!(0x0084_5fc0, defines::save_variable_sized_value_to_buffer(u32, u32)),
        entry!(0x0084_6080, defines::load_variable_sized_value_from_buffer(u32, Ptr) -> u32),
        entry!(0x0084_5580, changes_map::changes_map_delete(Ptr, u32) -> Ptr),
        entry!(0x0084_55b0, changes_map::fn_008455b0(Ptr)),
        entry!(0x0084_5610, changes_map::fn_00845610(Ptr)),
        entry!(0x0084_5690, changes_map::fn_00845690(Ptr, u32) -> Ptr),
        entry!(0x0084_56c0, changes_map::fn_008456c0(Ptr)),
        entry!(0x0084_56e0, changes_map::fn_008456e0(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0084_5720, changes_map::fn_00845720(Ptr, u32, u32) -> u8),
        entry!(0x0084_5760, changes_map::fn_00845760(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0084_5880, changes_map::fn_00845880(Ptr) -> Ptr),
        entry!(0x0084_58b0, changes_map::fn_008458b0(Ptr, u32, u32)),
        entry!(0x0084_5960, changes_map::fn_00845960(Ptr, u32, u32, u32)),
        entry!(0x0084_5a20, changes_map::remove_changes(Ptr, u32) -> bool),
        entry!(0x0084_5a80, changes_map::fn_00845a80(Ptr, u32, u32) -> bool),
        entry!(0x0084_5b30, changes_map::fn_00845b30(Ptr, u32) -> Ptr),
        entry!(0x0084_5b60, changes_map::pointer_map_delete(Ptr, u32) -> Ptr),
        entry!(0x0084_5b90, changes_map::fn_00845b90(Ptr, u32) -> Ptr),
        entry!(0x0084_5c00, changes_map::fn_00845c00(Ptr)),
        entry!(0x0084_5c60, changes_map::fn_00845c60(Ptr)),
        entry!(0x0084_5c90, changes_map::map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x0084_61e0, save_file::file_construct(Ptr, u32, u8, u32) -> Ptr),
        entry!(0x0084_62c0, save_file::fn_008462c0(Ptr)),
        entry!(0x0084_6300, save_file::file_read(Ptr, u32, u32) -> u32),
        entry!(0x0084_6330, save_file::file_write(Ptr, u32, u32) -> u32),
        entry!(0x0084_63c0, save_file::fn_008463c0(Ptr) -> u8),
        entry!(0x0084_6400, save_file::get_file_position(Ptr) -> u32),
        entry!(0x0084_6440, save_file::seek_set(Ptr, u32)),
        entry!(0x0084_6490, save_file::seek_current(Ptr, u32)),
        entry!(0x0084_64f0, save_file::fn_008464f0(Ptr, u32)),
        entry!(0x0084_6520, save_file::fn_00846520(u32, u8, u32) -> Ptr),
        entry!(0x0084_65b0, save_file::fn_008465b0(Ptr, u32, u32) -> Ptr),
        entry!(0x0084_6690, save_file::fn_00846690(Ptr)),
        entry!(0x0084_6710, save_file::entry_save_game(Ptr) -> bool),
        entry!(0x0084_6820, save_file::get_screenshot(Ptr) -> u32),
        entry!(0x0084_6900, save_file::load_data(Ptr)),
        entry!(0x0084_6a20, save_file::fn_00846a20(Ptr)),
        entry!(0x0084_6ad0, save_file::fn_00846ad0(Ptr) -> u8),
        entry!(0x0084_6af0, save_file::is_autosave(Ptr) -> u8),
        entry!(0x0084_6b10, save_file::fn_00846b10(Ptr) -> u8),
        entry!(0x0084_6b30, save_file::is_corrupt(Ptr) -> u8),
        entry!(0x0086_5bd0, savegame_buffer::construct(Ptr) -> Ptr),
        entry!(0x0086_5c10, savegame_buffer::destruct(Ptr)),
        entry!(0x0086_5ee0, savegame_buffer::bgs_save_game_buffer_save_data(Ptr, u32, u32, u32)),
        entry!(0x0086_5c40, savegame_buffer::save(Ptr, Ptr)),
        entry!(0x0086_5c80, savegame_buffer::save_ov2(Ptr, Ptr, u32)),
        entry!(0x0086_5ce0, savegame_buffer::write_at(Ptr, Ptr, u32, u32, u8)),
        entry!(0x0086_5e50, savegame_buffer::save_bytes(Ptr, Ptr, u32, u32)),
        entry!(0x0086_5e70, savegame_buffer::save_string(Ptr, Ptr, u32)),
        entry!(0x0086_5f20, savegame_buffer::start_variable_value(Ptr) -> u32),
        entry!(0x0086_5f60, savegame_buffer::save_variable_sized_value(Ptr, u32)),
        entry!(0x0086_5ff0, savegame_buffer::finish_variable_value(Ptr, u32, u32)),
        entry!(0x0086_6140, savegame_buffer::insert_space(Ptr, u32, u32)),
        entry!(0x0084_be40, global_data::bgs_save_load_global_data_load_global_data(u32, u32) -> bool),
        entry!(0x0084_bcd0, global_data::bgs_save_load_global_data_save_global_data(u32, u32) -> bool),
        entry!(0x0084_c270, global_data::fn_0084c270(u8)),
        entry!(0x0084_c490, global_data::bgs_save_load_global_data_save_location_data(u32)),
        entry!(0x0084_c580, global_data::fn_0084c580(Ptr) -> u32),
        (0x0084_cbd0, print_entry as AbiFn),
        entry!(0x0084_d270, global_data::ni_t_map_global_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_d480, global_data::ni_t_map_base_global_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_cc90, global_data::bgs_save_load_global_data_save_globals(u32)),
        entry!(0x0084_cf30, global_data::fn_0084cf30(u32)),
        entry!(0x0084_d050, global_data::fn_0084d050(Ptr) -> bool),
        entry!(0x0084_d310, global_data::fn_0084d310(Ptr, u32, u8)),
        entry!(0x0084_bfb0, global_data::fn_0084bfb0(u32, u32)),
        entry!(0x0084_c030, global_data::fn_0084c030(u32, u32) -> bool),
        entry!(0x0084_c110, global_data::fn_0084c110(u32, u32)),
        entry!(0x0084_c190, global_data::fn_0084c190(u32, u32) -> bool),
        entry!(0x0084_c2a0, global_data::fn_0084c2a0(u32, u32, u8)),
        entry!(0x0084_c330, global_data::fn_0084c330(u32, u32, u8) -> bool),
        entry!(0x0084_c5a0, global_data::fn_0084c5a0(u32)),
        entry!(0x0084_cbf0, global_data::fn_0084cbf0(Ptr, u8)),
        entry!(0x0084_cc40, global_data::fn_0084cc40(Ptr, u8)),
        entry!(0x0084_cd40, global_data::bgs_save_load_global_data_load_globals(u32)),
        entry!(0x0084_ced0, global_data::fn_0084ced0()),
        entry!(0x0084_d070, global_data::bgs_save_load_global_data_load_effects(u32)),
        entry!(0x0084_d160, global_data::bgs_save_load_global_data_revert_effects()),
        entry!(0x0084_d240, global_data::fn_0084d240(Ptr, u32) -> Ptr),
        entry!(0x0084_d2a0, global_data::fn_0084d2a0(Ptr, u32) -> Ptr),
        entry!(0x0084_d3f0, global_data::fn_0084d3f0(Ptr)),
        entry!(0x0084_d450, global_data::fn_0084d450(Ptr)),
    ];
    all.extend(calendar::funcs());
    all.extend(header::funcs());
    all.extend(history::funcs());
    all.extend(initial_data::funcs());
    all.extend(manager::funcs());
    all.extend(manager_ops::funcs());
    all.extend(memory::funcs());
    all.extend(misc_small::funcs());
    all.extend(run_00845230::funcs());
    all.extend(run_00867510::funcs());
    all.extend(unloaded_form_buffer::funcs());
    all.extend(structs::funcs());
    all.extend(change_flags::funcs());
    all.extend(load_form_buffer::funcs());
    all.extend(load_game_buffer::funcs());
    all.extend(load_game_sub_buffer::funcs());
    all.extend(save_form_buffer::funcs());
    all
}
