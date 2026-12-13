//! The extra data family (`NV_TYPED=extra_data`): what the game asks of and puts into a
//! reference's, a cell's or an inventory entry's list of extra data (`ExtraDataList`, Xbox PDB),
//! from the exe's extra data list unit: `AddExtraCopy` and the copies and compares of whole lists
//! ([`copy`]), the getters and setters of single extra data ([`access`]), the small records the
//! unit's loader and save writer build ([`records`]), the loader `ExtraDataList::Load` ([`load`]),
//! the fix-up of a loaded list `InitItem` ([`init_item`]), the list's save writer ([`save`]), and
//! from the unit's part 2 file the second run of setters, getters and removers ([`setters`]), the
//! cell's extra data ([`cell_data`]) and the package extra data with the rest of that range
//! ([`packages`]), and from its part 3 file the extra data linking references ([`links`]) and the
//! reflections, primitives, occlusion planes, portals, rooms, collision, package and guard data
//! ([`rooms`]), and from its part 4 file the next run of getters and setters with the followers,
//! the friend hits, the refraction property and the saved animation and havok data ([`followers`])
//! and the constructors and destructors of the small classes with the save buffer's accessors
//! ([`classes`]), the save size, `SaveGame` and `LoadGame` of the old save format ([`save_game`]),
//! and `SaveGame_ov2`, `LoadGame_ov2`, the buffered load's fix-up, `FinishLoadGame` and the
//! clean-up after a load of the buffered format ([`buffered`]), and from its part 5 file the last
//! run of getters and setters with the saved state's drop and the two getters over a list held in
//! an object ([`more_setters`]) and the small templates the compiler placed there: the navmesh
//! array and its counted pointer, the shared array's set size, the actor cause's handle, the
//! reference map and the bound object array ([`arrays`]), and from the extra data objects unit
//! (`extradataobjects.rs`) its first 116 functions, the constructors, destructors and `Compare`s of
//! the small extra data classes and the lock record ([`objects`]), and its last 86, those of the
//! classes that hold a reference, a list or a name with their `Copy`s and the three `InitItem`s
//! ([`object_refs`]). The list's own operations (its constructors, `AddExtra`, `RemoveExtra`, the
//! type bitmap, the thread's cache) are the cell references family's (`cell_refs::extra_list`), the
//! lookup `GetExtraData` (`00410220`) the dispatch family's. Every caller reaches these functions
//! by address; the unit's translation that stays (`GetCanNotWear` `00418b10`) and the unit's other
//! part files call the native functions by address too. Four functions of the part 2 and 3 ranges
//! are other families': `ScriptLocals`' scalar deleting destructor `0041af70` (native in the script
//! lines family, the one that holds xNVSE's wraps), a package's type `0041ca90` (the AI queries',
//! read in place here), `GetPackageExtraTarget` `0041cb70` and `GetActorPackageData` `004212b0`
//! (the dispatch family's), and one of part 4's: the followers' getter `00422700` (the dispatch
//! family's).
//!
//! **Native.** The exe's order of work. The lookup (`00410220`), the lock (`0040fbf0`, `0040fba0`),
//! `AddExtra`, both `RemoveExtra`s, `ItemsInList` and the cache's clear are typed calls into their
//! families; a function of this family calls another as a typed call. The one-instruction leaves
//! the exe calls are done in place: an extra data's type (`004f1540`) and next (`0044ddc0`,
//! `00403550`), a list node's item and next (`006815c0`, `00726070`), a handle's word (`00559450`,
//! with JIP LN NVSE's null check as the leaf has it), a buffer's form (`007af430`), the type
//! bitmap's test (`0040fe80`), `BSExtraData`'s constructor (`0040ec80`), the sound handle's
//! constructors, compares and empty destructor, the audio buoy marker's empty copy (`004534f0`),
//! the small records' constructors, a form's id (`0084e3a0`), a package's type (`0041ca90`), a time
//! stamp's byte (`0086a460`), the save/load singleton's test that always answers false
//! (`0047c850`), an `NiPointer`'s compare with a pointer (`00822510`), a getter's temporary
//! `NiPointer` made from null (`00633c90`, released by `0045cec0`: 0), and for part 3 a simple
//! list's test for an item (`005f65d0`) and for emptiness (`008256d0`), a form's type (`00401170`),
//! a reference's extra list (`005d43c0`), the store of a payload word (`0041fd00`), a portal's two
//! rooms (`009707f0`, `00420ba0`), the enable state parent's flag leaves and the constructors of
//! the file's own classes, and for part 4 the radius and radiation constructors (`004222f0`,
//! `00422420`) where their setters build one, the data handler's `bClearingData` (`004226e0`, whose
//! answer the follower removal never uses) and a one-word local's store (`008c71b0`), and for the
//! save and load functions the save-load object's and the buffers' accessors, an array's count and
//! element, a reference's parent cell, a list node's item store and a created form's id (each
//! file's header lists them), and for part 5 a form's flags word and its bit test, the byte at +0xc
//! of an extra data, the say-to topic info's topic store, the water zone map's counts, placement
//! `new`, the compare of two counted pointers, a 4-byte `memmove`, the memory manager's address and
//! a list held at +0x28 of its object, and for the objects unit an array's element (`006a7ad0`), a
//! form's process (`008d8520`), the guards' word compare (`009a3830`) and a reference's angles
//! (`00430830`), and for its last 86 `NiPoint3`'s constructor (`00416870`); the empty simple list's
//! constructor (`0096a2d0`), the world location's (`006d5320`) and `REF_DECAL_DATA`'s (`0055a400`),
//! which store nothing or two null words, are done in place by the whole family.
//! Each type, next or word is read once where the exe reads it again with nothing in between that
//! could change it. A virtual call (an extra data's slot 0 delete, its slot 4 `Compare`, the type
//! 0x92 copy's slot 0xc, a primitive's slot 0) stays a call through the slot: each class has its
//! own body. The constructors, destructors and setters of other units, `operator new` and `operator
//! delete` are called by address.
//!
//! **Extenders.** JIP LN NVSE has nine sites here, each kept where the translation has it:
//! `AddExtraCopy`'s arm for its keyed data's type 0x27 (`0x411978`), that type's entries in the two
//! default scans' tables (`0x41D0F6`, `0x41D212`, `0x41D25A`) and in the buffered save's and load's
//! jump tables (`0x427F30`, `0x42C328`), while JIP is installed; the hotkey copy of
//! `CopyListForReference` (`0x412675`), the owner test of `CompareListForContainer` (`0x41271E`)
//! and the reference pointer setter's persistence test (`0x41C833`), with its fixes on. JIP wraps
//! `GetCanNotWear` (`00418b10`), which stays translated, and xNVSE `0041af70` (the script lines
//! family's): both stay out of this family and are called by address, as a wrapped member would
//! send the whole family by address. No other extender replaces or patches these functions; xNVSE,
//! JIP and JohnnyGuitar call the getters, the setters and `AddExtraCopy` by address, which reaches
//! them here.
//!
//! **Which thread.** Every thread that touches a list (main, the loaders, the AI threads), under
//! the extra data lock as the exe takes it: [`Threads::Both`]. The floats are moved, not computed
//! (each through the x87's load and store as the exe does, so a signalling NaN comes out quiet),
//! but for the rotation matrix's products, worked in `f64` and rounded to `float` where the exe
//! stores, and the sine and cosine, the x87's `FSINCOS` as `engine_core::x87` has it.

pub mod access;
pub mod arrays;
pub mod audio_marker;
pub mod buffered;
pub mod cell_data;
pub mod cell_objects;
pub mod classes;
pub mod copy;
pub mod followers;
pub mod init_item;
pub mod links;
pub mod load;
pub mod more_setters;
pub mod object_refs;
pub mod object_templates;
pub mod objects;
pub mod packages;
pub mod records;
pub mod rooms;
pub mod save;
pub mod save_game;
pub mod setters;

use crate::{cell_refs, crt, dispatch};
use dispatch::layout::LightLock;
use engine_core::ptr::Ptr;
use engine_core::typed::{leaf, Family, FamilyId, Threads};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This family's bit: what each `typed_call!` of it names. Id 46: the next after the highest in use
/// when it was made (44 on main, 45 in an open pull request).
pub const FAMILY: FamilyId = FamilyId::new(46);

/// `NV_TYPED=extra_data`. A native conversion proved by its differential tests: on unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `extra_data:off`).
pub static EXTRA_DATA: Family = Family {
    name: "extra_data",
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
        entry!(0x0041_03d0, copy::add_extra_copy(u32, u32)),
        entry!(0x0041_1ec0, copy::copy_list(u32, u32)),
        entry!(0x0041_1f20, copy::is_copyable_extra(u32, u32) -> bool),
        entry!(0x0041_1fd0, copy::remove_all_copyable_extra(u32, bool)),
        entry!(0x0041_20b0, copy::remove_non_persistent_cell_data(u32)),
        entry!(0x0041_21b0, copy::thread_flag_4(u32) -> bool),
        entry!(0x0041_21e0, copy::copy_list_for_container(u32, u32, bool)),
        entry!(0x0041_2380, copy::duplicate_for_container(u32, u32)),
        entry!(0x0041_2490, copy::copy_list_for_reference(u32, u32, bool)),
        entry!(0x0041_26c0, copy::compare_list_for_container(u32, u32, bool, bool) -> bool),
        entry!(0x0041_27e0, copy::compare_list(u32, u32) -> bool),
        entry!(0x0041_2970, save::save_list(u32)),
        entry!(0x0041_3f40, records::plane_center(u32) -> u32),
        entry!(0x0041_3f60, records::plane_rotation(u32, u32) -> u32),
        entry!(0x0041_3f90, records::primitive_color(u32, u32) -> u32),
        entry!(0x0041_3fc0, records::primitive_radii(u32, u32) -> u32),
        entry!(0x0041_3ff0, records::float_copy(u32, u32) -> u32),
        entry!(0x0041_4010, records::empty_node_new(u32) -> u32),
        entry!(0x0041_4030, records::swap_decal(u32)),
        entry!(0x0041_40f0, records::swap_plane(u32)),
        entry!(0x0041_41e0, records::swap_word_short(u32)),
        entry!(0x0041_4220, records::swap_four_words(u32)),
        entry!(0x0041_4290, records::swap_primitive(u32)),
        entry!(0x0041_4370, records::swap_plane_refs(u32)),
        entry!(0x0041_43c0, records::portal_ref_new(u32) -> u32),
        entry!(0x0041_43f0, records::primitive_new(u32) -> u32),
        entry!(0x0041_4430, records::color_new(u32, f32, f32, f32, f32) -> u32),
        entry!(0x0041_4470, records::plane_new(u32) -> u32),
        entry!(0x0041_44a0, load::load_chunk(u32, u32, u32)),
        entry!(0x0041_68a0, records::rotation_matrix(u32, f32, f32, f32, f32)),
        entry!(0x0041_69a0, records::sincos(f32, u32, u32)),
        entry!(0x0041_69d0, records::word_1d8(u32) -> u32),
        entry!(0x0041_69f0, records::plane_set_center(u32, u32)),
        entry!(0x0041_6a30, records::plane_set_size(u32, u32)),
        entry!(0x0041_6a70, records::plane_set_rotation(u32, u32)),
        entry!(0x0041_6ab0, records::portal_record_new(u32) -> u32),
        entry!(0x0041_6ad0, records::portal_extra_new(u32, u32, u32) -> u32),
        entry!(0x0041_6b40, records::radio_data_new(u32) -> u32),
        entry!(0x0041_6b80, records::room_links_new(u32) -> u32),
        entry!(0x0041_6be0, init_item::init_item(u32, u32)),
        entry!(0x0041_81c0, records::plane_set_linked(u32, u32, u32)),
        entry!(0x0041_81e0, access::save_form(u32) -> u32),
        entry!(0x0041_8200, access::anim_save(u32) -> u32),
        entry!(0x0041_8220, access::animation(u32) -> u32),
        entry!(0x0041_8250, access::light(u32) -> u32),
        entry!(0x0041_8280, access::spell_effect_light(u32) -> u32),
        entry!(0x0041_82b0, access::lock_data(u32) -> u32),
        entry!(0x0041_82e0, access::radio_data(u32) -> u32),
        entry!(0x0041_8310, access::set_radio_data(u32, u32)),
        entry!(0x0041_83e0, access::radio_extra_new(u32) -> u32),
        entry!(0x0041_8460, access::teleport(u32) -> u32),
        entry!(0x0041_8490, access::map_marker(u32) -> u32),
        entry!(0x0041_84c0, access::audio_marker(u32) -> u32),
        entry!(0x0041_84f0, access::audio_buoy_marker(u32) -> u32),
        entry!(0x0041_8520, access::container_changes(u32) -> u32),
        entry!(0x0041_8550, access::set_original_reference(u32, u32)),
        entry!(0x0041_8600, access::remove_original_reference(u32)),
        entry!(0x0041_8630, access::original_reference(u32) -> u32),
        entry!(0x0041_8660, access::ownership(u32) -> u32),
        entry!(0x0041_8690, access::global(u32) -> u32),
        entry!(0x0041_86c0, access::rank(u32) -> i32),
        entry!(0x0041_86f0, access::health(u32) -> f32),
        entry!(0x0041_8720, access::leveled_item(u32) -> u32),
        entry!(0x0041_8750, access::has_leveled_item(u32) -> bool),
        entry!(0x0041_8770, access::count(u32) -> u16),
        entry!(0x0041_87a0, access::charge(u32) -> f32),
        entry!(0x0041_87d0, access::poison(u32) -> u32),
        entry!(0x0041_8800, access::script(u32) -> u32),
        entry!(0x0041_8830, access::script_locals(u32) -> u32),
        entry!(0x0041_8860, access::scale(u32) -> f32),
        entry!(0x0041_8890, access::sound(u32, u32) -> u32),
        entry!(0x0041_88d0, access::sound_handle_new(u32) -> u32),
        entry!(0x0041_8900, access::sound_handle_copy(u32, u32) -> u32),
        entry!(0x0041_8940, access::creature_awake_sound(u32, u32) -> u32),
        entry!(0x0041_8980, access::creature_movement_sound(u32, u32) -> u32),
        entry!(0x0041_89c0, access::weapon_idle_sound(u32, u32) -> u32),
        entry!(0x0041_8a00, access::weapon_attack_sound(u32, u32) -> u32),
        entry!(0x0041_8a40, access::activate_loop_sound(u32, u32) -> u32),
        entry!(0x0041_8a80, access::is_ghost(u32) -> bool),
        entry!(0x0041_8ab0, access::worn(u32, bool) -> bool),
        entry!(0x0041_8b40, access::seed(u32) -> u8),
        entry!(0x0041_8b70, access::package_start_location(u32) -> u32),
        entry!(0x0041_8ba0, access::has_weapon_mods(u32) -> bool),
        entry!(0x0041_8be0, access::weapon_mods_any(u32) -> bool),
        entry!(0x0041_8c00, access::weapon_mod_slot_active(u32, u8) -> bool),
        entry!(0x0041_8c40, access::set_anim_ptr(u32, u32) -> u32),
        entry!(0x0041_8d50, access::starting_position(u32, u32) -> u32),
        entry!(0x0041_9050, access::set_lock_ptr(u32, u32) -> u32),
        entry!(0x0041_9120, access::set_teleport(u32, u32) -> u32),
        entry!(0x0041_9220, access::teleport_data_delete(u32, u32) -> u32),
        entry!(0x0041_9250, access::set_map_marker(u32, u32) -> u32),
        entry!(0x0041_9350, access::map_marker_data_delete(u32, u32) -> u32),
        entry!(0x0041_9380, access::set_audio_marker(u32, u32) -> u32),
        entry!(0x0041_9480, access::audio_marker_data_delete(u32, u32) -> u32),
        entry!(0x0041_94b0, access::set_audio_buoy_marker(u32, u32) -> u32),
        entry!(0x0041_95b0, access::action(u32) -> u32),
        entry!(0x0041_9650, access::set_container_changes(u32, u32)),
        entry!(0x0041_9700, access::set_ownership(u32, u32)),
        entry!(0x0041_97d0, access::set_global(u32, u32)),
        entry!(0x0041_98a0, access::set_rank(u32, i32)),
        entry!(0x0041_9970, access::set_health(u32, f32)),
        entry!(0x0041_9a20, access::set_uses(u32, u8)),
        entry!(0x0041_9ad0, access::set_count(u32, u16)),
        entry!(0x0041_9bb0, access::set_time_left(u32, f32)),
        entry!(0x0041_9c60, access::set_charge(u32, f32)),
        entry!(0x0041_9d10, access::set_poison(u32, u32)),
        entry!(0x0041_9dc0, access::set_item_dropper(u32, u32)),
        entry!(0x0041_9ed0, access::set_script(u32, u32)),
        entry!(0x0041_9f80, access::set_script_locals(u32, u32)),
        entry!(0x0041_9fb0, access::set_scale(u32, f32)),
        entry!(0x0041_a090, access::set_creature_awake_sound(u32, u32)),
        entry!(0x0041_a1f0, access::same_sound_id(u32, u32) -> bool),
        entry!(0x0041_a220, access::other_sound_id(u32, u32) -> bool),
        entry!(0x0041_a250, access::sound_handle_init(u32) -> u32),
        entry!(0x0041_a280, access::set_creature_movement_sound(u32, u32)),
        entry!(0x0041_a3e0, access::set_weapon_idle_sound(u32, u32)),
        entry!(0x0041_a540, access::set_weapon_attack_sound(u32, u32)),
        entry!(0x0041_a6a0, setters::set_activate_loop_sound(u32, u32)),
        entry!(0x0041_a800, setters::set_sound(u32, u32)),
        entry!(0x0041_a960, setters::set_ghost(u32, bool)),
        entry!(0x0041_aa20, setters::set_worn(u32, bool, bool)),
        entry!(0x0041_ab70, setters::set_can_not_wear(u32, bool)),
        entry!(0x0041_ac30, setters::set_seed(u32, u8)),
        entry!(0x0041_ad00, setters::set_package_start_location(u32, u32, u32, u32, f32)),
        entry!(0x0041_adf0, setters::remove_anim_ptr(u32)),
        entry!(0x0041_ae10, setters::remove_anim_save(u32)),
        entry!(0x0041_ae30, setters::remove_light(u32)),
        entry!(0x0041_ae50, setters::remove_spell_effect_light(u32)),
        entry!(0x0041_ae70, setters::remove_lock_ptr(u32)),
        entry!(0x0041_ae90, setters::remove_teleport_ptr(u32)),
        entry!(0x0041_aeb0, setters::remove_container_changes(u32)),
        entry!(0x0041_aed0, setters::remove_ownership(u32)),
        entry!(0x0041_aef0, setters::remove_health(u32)),
        entry!(0x0041_af10, setters::remove_count(u32)),
        entry!(0x0041_af30, setters::remove_poison(u32)),
        entry!(0x0041_af50, setters::remove_script(u32)),
        entry!(0x0041_afa0, setters::clear_script_locals(u32)),
        entry!(0x0041_afd0, setters::remove_scale(u32)),
        entry!(0x0041_aff0, setters::remove_ghost(u32)),
        entry!(0x0041_b010, setters::remove_worn(u32, bool)),
        entry!(0x0041_b040, setters::remove_can_not_wear(u32)),
        entry!(0x0041_b060, setters::remove_package_start_location(u32)),
        entry!(0x0041_b080, setters::starting_rotation(u32, u32, u32) -> u32),
        entry!(0x0041_b0d0, setters::starting_location(u32, u32, u32) -> u32),
        entry!(0x0041_b120, setters::set_starting_rotation(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0041_b180, setters::set_starting_location(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0041_b1e0, setters::set_starting_world_or_cell(u32, u32)),
        entry!(0x0041_b2a0, setters::set_starting_world_or_cell_for_ref(u32, u32)),
        entry!(0x0041_b320, setters::starting_world_or_cell(u32) -> u32),
        entry!(0x0041_b350, setters::remove_starting_world_or_cell(u32)),
        entry!(0x0041_b370, setters::action_flags(u32) -> u32),
        entry!(0x0041_b3a0, setters::has_action_flag(u32, u32) -> bool),
        entry!(0x0041_b3d0, setters::set_action_flags(u32, u32)),
        entry!(0x0041_b440, setters::add_action_flags(u32, u32)),
        entry!(0x0041_b470, setters::remove_action_flags(u32, u32)),
        entry!(0x0041_b4b0, setters::set_action_ref(u32, u32)),
        entry!(0x0041_b520, setters::action_ref(u32) -> u32),
        entry!(0x0041_b550, setters::health_perc(u32) -> f32),
        entry!(0x0041_b580, setters::set_health_perc(u32, f32)),
        entry!(0x0041_b650, setters::health_perc_new(u32) -> u32),
        entry!(0x0041_b680, setters::health_perc_delete(u32, u32) -> u32),
        entry!(0x0041_b6b0, setters::object_health(u32) -> f32),
        entry!(0x0041_b6e0, setters::set_object_health(u32, f32)),
        entry!(0x0041_b790, setters::object_health_new(u32, f32) -> u32),
        entry!(0x0041_b7c0, setters::remove_object_health(u32)),
        entry!(0x0041_b7e0, cell_data::set_cell_3d(u32, u32)),
        entry!(0x0041_b8d0, cell_data::set_havok_world(u32, u32)),
        entry!(0x0041_b9a0, cell_data::havok_world(u32) -> u32),
        entry!(0x0041_ba60, cell_data::set_cell_mopp(u32, u32)),
        entry!(0x0041_bb10, cell_data::cell_mopp(u32) -> u32),
        entry!(0x0041_bbd0, cell_data::set_region_list(u32, u32)),
        entry!(0x0041_bce0, cell_data::region_list(u32) -> u32),
        entry!(0x0041_bd10, cell_data::set_music_type(u32, u32)),
        entry!(0x0041_bde0, cell_data::music_type(u32) -> u32),
        entry!(0x0041_be10, cell_data::set_terminal_state(u32, u8)),
        entry!(0x0041_bef0, cell_data::terminal_state_new(u32) -> u32),
        entry!(0x0041_bf20, cell_data::terminal_state_empty(u32) -> bool),
        entry!(0x0041_bf50, cell_data::terminal_state(u32) -> u8),
        entry!(0x0041_bf80, cell_data::set_lock_override(u32, u8)),
        entry!(0x0041_c060, cell_data::lock_override(u32) -> u8),
        entry!(0x0041_c090, cell_data::set_acoustic_space(u32, u32)),
        entry!(0x0041_c160, cell_data::acoustic_space(u32) -> u32),
        entry!(0x0041_c190, cell_data::set_climate(u32, u32)),
        entry!(0x0041_c260, cell_data::climate(u32) -> u32),
        entry!(0x0041_c290, cell_data::set_image_space(u32, u32)),
        entry!(0x0041_c360, cell_data::image_space(u32) -> u32),
        entry!(0x0041_c390, cell_data::set_impact_swap(u32, u32)),
        entry!(0x0041_c460, cell_data::impact_swap(u32) -> u32),
        entry!(0x0041_c490, cell_data::set_canopy_shadow_mask(u32, u32, u32, u32)),
        entry!(0x0041_c580, cell_data::canopy_shadow_mask(u32, u32, u32) -> u32),
        entry!(0x0041_c5e0, cell_data::editor_id_new(u32, u32) -> u32),
        entry!(0x0041_c660, cell_data::editor_id_delete(u32, u32) -> u32),
        entry!(0x0041_c690, cell_data::editor_id_drop(u32)),
        entry!(0x0041_c6f0, cell_data::set_editor_id(u32, u32)),
        entry!(0x0041_c7c0, cell_data::editor_id_text(u32) -> u32),
        entry!(0x0041_c7f0, cell_data::set_reference_pointer(u32, u32)),
        entry!(0x0041_c8d0, cell_data::reference_pointer(u32) -> u32),
        entry!(0x0041_c900, cell_data::remove_reference_pointer(u32)),
        entry!(0x0041_c930, packages::set_package(u32, u32, i32, u32, u8, u8, u8)),
        entry!(0x0041_cab0, packages::set_package_target(u32, u32)),
        entry!(0x0041_cae0, packages::set_package_index(u32, i32)),
        entry!(0x0041_cb10, packages::package(u32) -> u32),
        entry!(0x0041_cb40, packages::package_index(u32) -> i32),
        entry!(0x0041_cba0, packages::package_action_complete(u32) -> u8),
        entry!(0x0041_cbd0, packages::set_package_action_complete(u32, u8)),
        entry!(0x0041_cc00, packages::package_activated(u32) -> u8),
        entry!(0x0041_cc30, packages::package_done_once(u32) -> u8),
        entry!(0x0041_cc60, packages::remove_package(u32)),
        entry!(0x0041_cc90, packages::set_trespass_package(u32, u32)),
        entry!(0x0041_cd70, packages::trespass_package(u32) -> u32),
        entry!(0x0041_cda0, packages::remove_trespass_package(u32)),
        entry!(0x0041_ce10, packages::forget_trespass_package(u32, u32)),
        entry!(0x0041_ce50, packages::add_to_player_crime_list(u32, u32)),
        entry!(0x0041_cf00, packages::player_crime_list(u32) -> u32),
        entry!(0x0041_cf30, packages::remove_player_crime_list(u32, u32)),
        entry!(0x0041_d000, packages::remove_leveled_item(u32)),
        entry!(0x0041_d030, packages::only_owner_defaults(u32) -> bool),
        entry!(0x0041_d120, packages::is_default_for_container(u32, u8) -> bool),
        entry!(0x0041_d280, packages::set_leveled_item_index(u32, i32)),
        entry!(0x0041_d330, packages::set_leveled_item_default(u32, u8)),
        entry!(0x0041_d360, packages::leveled_item_index(u32) -> i32),
        entry!(0x0041_d390, packages::set_persistent_cell(u32, u32)),
        entry!(0x0041_d460, packages::persistent_cell(u32) -> u32),
        entry!(0x0041_d490, packages::set_rag_doll_data(u32, u32)),
        entry!(0x0041_d5b0, packages::set_rag_doll_data_from_copy(u32, u32)),
        entry!(0x0041_d6d0, packages::rag_doll_data(u32) -> u32),
        entry!(0x0041_d700, packages::add_run_once_package(u32, u32, u8)),
        entry!(0x0041_d7b0, packages::prune_run_once_packages(u32, i8)),
        entry!(0x0041_d8a0, packages::package_time_stamp(u32) -> u32),
        entry!(0x0041_d8c0, packages::is_in_run_once_packages(u32, u32) -> bool),
        entry!(0x0041_d930, packages::remove_run_once_packages(u32)),
        entry!(0x0041_d950, packages::set_land_normal(u32, u32)),
        entry!(0x0041_da10, packages::enable_state_parent(u32) -> u32),
        entry!(0x0041_da40, packages::set_enable_state_parent(u32, u32)),
        entry!(0x0041_db00, links::parent_flag_0(u32) -> bool),
        entry!(0x0041_db30, links::parent_flags_bit_0(u32) -> bool),
        entry!(0x0041_db50, links::set_parent_flag_0(u32, u8)),
        entry!(0x0041_db80, links::set_parent_flags_bit_0(u32, bool)),
        entry!(0x0041_dbd0, links::should_pop_in_when_enabled_by_parent(u32) -> bool),
        entry!(0x0041_dc00, links::parent_flags_bit_1(u32) -> bool),
        entry!(0x0041_dc20, links::parent_flag_2(u32) -> bool),
        entry!(0x0041_dc50, links::parent_flags_bit_2(u32) -> bool),
        entry!(0x0041_dc70, links::set_parent_flags(u32, u8)),
        entry!(0x0041_dca0, links::enable_children(u32) -> u32),
        entry!(0x0041_dcd0, links::add_enable_child(u32, u32)),
        entry!(0x0041_dda0, links::remove_enable_child(u32, u32)),
        entry!(0x0041_de00, links::item_dropper(u32) -> u32),
        entry!(0x0041_de40, links::add_dropped_item(u32, u32)),
        entry!(0x0041_df00, links::first_dropped_of_type_28(u32) -> u32),
        entry!(0x0041_df90, links::dropped_item_list(u32) -> u32),
        entry!(0x0041_dfd0, links::remove_dropped_item_list(u32)),
        entry!(0x0041_e000, links::add_to_dropped_items(u32, u32)),
        entry!(0x0041_e0d0, links::remove_dropped_item(u32, u32)),
        entry!(0x0041_e130, links::water_type(u32) -> u32),
        entry!(0x0041_e160, links::set_water_type(u32, u32)),
        entry!(0x0041_e220, links::teleport_marker(u32) -> u32),
        entry!(0x0041_e250, links::set_teleport_marker(u32, u32)),
        entry!(0x0041_e310, links::ash_pile_ref(u32) -> u32),
        entry!(0x0041_e340, links::set_ash_pile_ref(u32, u32)),
        entry!(0x0041_e410, links::linked_ref(u32) -> u32),
        entry!(0x0041_e440, links::set_linked_ref(u32, u32)),
        entry!(0x0041_e500, links::linked_ref_children(u32) -> u32),
        entry!(0x0041_e530, links::add_linked_ref_child(u32, u32)),
        entry!(0x0041_e600, links::remove_linked_ref_child(u32, u32)),
        entry!(0x0041_e660, links::open_close_activate_ref(u32) -> u32),
        entry!(0x0041_e690, links::set_open_close_activate_ref(u32, u32)),
        entry!(0x0041_e750, links::open_close_activate_ref_new(u32) -> u32),
        entry!(0x0041_e780, links::activate_parents(u32) -> u32),
        entry!(0x0041_e7b0, links::activate_parent_entry(u32, u32) -> u32),
        entry!(0x0041_e7f0, links::add_activate_parent(u32, u32)),
        entry!(0x0041_e960, links::remove_activate_parent(u32, u32)),
        entry!(0x0041_e9e0, links::activate_delay(u32, u32) -> f32),
        entry!(0x0041_ea30, links::set_activate_delay(u32, u32, f32)),
        entry!(0x0041_eb60, links::activate_flag(u32) -> bool),
        entry!(0x0041_eba0, links::set_activate_flag(u32, bool)),
        entry!(0x0041_ec80, links::activate_text(u32, u32) -> u32),
        entry!(0x0041_ece0, links::set_activate_text(u32, u32)),
        entry!(0x0041_eda0, links::activate_children(u32) -> u32),
        entry!(0x0041_edd0, links::add_activate_child(u32, u32)),
        entry!(0x0041_ef20, links::remove_activate_child(u32, u32)),
        entry!(0x0041_eff0, links::set_activate_children_timer(u32, f32)),
        entry!(0x0041_f020, links::activate_children_timer(u32) -> f32),
        entry!(0x0041_f050, links::decal_refs(u32) -> u32),
        entry!(0x0041_f080, rooms::add_decal(u32, u32, u32, u32)),
        entry!(0x0041_f140, rooms::reflected_refs(u32) -> u32),
        entry!(0x0041_f170, rooms::reflector_refs(u32) -> u32),
        entry!(0x0041_f1a0, rooms::set_reflector_flag_1(u32, u32, bool)),
        entry!(0x0041_f330, rooms::set_reflector_flag_2(u32, u32, bool)),
        entry!(0x0041_f4c0, rooms::set_reflected_flag_1(u32, u32, bool)),
        entry!(0x0041_f650, rooms::set_reflected_flag_2(u32, u32, bool)),
        entry!(0x0041_f7e0, rooms::water_light_refs(u32) -> u32),
        entry!(0x0041_f810, rooms::lit_water_refs(u32) -> u32),
        entry!(0x0041_f840, rooms::set_water_light_ref(u32, u32, bool)),
        entry!(0x0041_f940, rooms::set_lit_water_ref(u32, u32, bool)),
        entry!(0x0041_fa60, rooms::add_primitive(u32, u32)),
        entry!(0x0041_faf0, rooms::primitive_extra_new(u32, u32) -> u32),
        entry!(0x0041_fb20, rooms::primitive_extra_delete(u32, u32) -> u32),
        entry!(0x0041_fb50, rooms::primitive_extra_drop(u32)),
        entry!(0x0041_fbe0, rooms::primitive(u32) -> u32),
        entry!(0x0041_fc10, rooms::set_patrol_ref_data(u32, u32)),
        entry!(0x0041_fcd0, rooms::patrol_extra_new(u32) -> u32),
        entry!(0x0041_fd20, rooms::patrol_compare(u32, u32) -> bool),
        entry!(0x0041_fd80, rooms::patrol_extra_delete(u32, u32) -> u32),
        entry!(0x0041_fdb0, rooms::patrol_extra_drop(u32)),
        entry!(0x0041_fe10, rooms::patrol_drop_data(u32)),
        entry!(0x0041_fe60, rooms::patrol_data_delete(u32, u32) -> u32),
        entry!(0x0041_fe90, rooms::patrol_ref_data(u32) -> u32),
        entry!(0x0041_fec0, rooms::set_occlusion_plane_ref_data(u32, u32)),
        entry!(0x0041_ff80, rooms::occlusion_extra_new(u32) -> u32),
        entry!(0x0041_ffb0, rooms::occlusion_compare(u32, u32) -> bool),
        entry!(0x0042_0030, rooms::occlusion_extra_delete(u32, u32) -> u32),
        entry!(0x0042_0060, rooms::occlusion_extra_drop(u32)),
        entry!(0x0042_00c0, rooms::free_data(u32)),
        entry!(0x0042_0100, rooms::occlusion_plane_data(u32) -> u32),
        entry!(0x0042_0130, rooms::occlusion_plane_word(u32, i32) -> u32),
        entry!(0x0042_0160, rooms::set_occlusion_plane_word(u32, u32, i32)),
        entry!(0x0042_0210, rooms::set_portal_ref_data(u32, u32)),
        entry!(0x0042_02d0, rooms::portal_extra_new(u32) -> u32),
        entry!(0x0042_0300, rooms::portal_compare(u32, u32) -> bool),
        entry!(0x0042_0380, rooms::portal_extra_delete(u32, u32) -> u32),
        entry!(0x0042_03b0, rooms::portal_extra_drop(u32)),
        entry!(0x0042_0410, rooms::portal_ref_data(u32) -> u32),
        entry!(0x0042_0440, rooms::set_room_ref_data(u32, u32)),
        entry!(0x0042_0500, rooms::room_extra_new(u32) -> u32),
        entry!(0x0042_0530, rooms::room_compare(u32, u32) -> bool),
        entry!(0x0042_0600, rooms::room_extra_delete(u32, u32) -> u32),
        entry!(0x0042_0630, rooms::room_extra_drop(u32)),
        entry!(0x0042_0690, rooms::room_drop_data(u32)),
        entry!(0x0042_06e0, rooms::room_data_delete(u32, u32) -> u32),
        entry!(0x0042_0710, rooms::room_data_drop(u32)),
        entry!(0x0042_0770, rooms::room_list(u32) -> u32),
        entry!(0x0042_07b0, rooms::room_data_masked(u32) -> u32),
        entry!(0x0042_07e0, rooms::room_ref_data(u32) -> u32),
        entry!(0x0042_0810, rooms::room_is_master(u32) -> bool),
        entry!(0x0042_0870, rooms::set_room_is_master(u32, bool)),
        entry!(0x0042_08b0, rooms::master_room(u32) -> u32),
        entry!(0x0042_0950, rooms::find_master_room(u32, u32) -> u32),
        entry!(0x0042_0a60, rooms::set_portal_word(u32, i32, u32)),
        entry!(0x0042_0ba0, rooms::portal_set_second_room(u32, u32)),
        entry!(0x0042_0bc0, rooms::portal_word(u32, i32) -> u32),
        entry!(0x0042_0c10, rooms::add_room(u32, u32)),
        entry!(0x0042_0ce0, rooms::add_portal(u32, u32)),
        entry!(0x0042_0da0, rooms::remove_portal(u32, u32)),
        entry!(0x0042_0dd0, rooms::portal(u32) -> u32),
        entry!(0x0042_0e00, rooms::set_portal(u32, u32)),
        entry!(0x0042_0ed0, rooms::room(u32) -> u32),
        entry!(0x0042_0f00, rooms::set_room(u32, u32)),
        entry!(0x0042_0fd0, rooms::set_collision_data(u32, u32)),
        entry!(0x0042_1090, rooms::collision_extra_new(u32) -> u32),
        entry!(0x0042_10c0, rooms::collision_compare(u32, u32) -> bool),
        entry!(0x0042_1130, rooms::collision_extra_delete(u32, u32) -> u32),
        entry!(0x0042_1160, rooms::collision_extra_drop(u32)),
        entry!(0x0042_11a0, rooms::collision_data(u32) -> u32),
        entry!(0x0042_11d0, rooms::set_actor_package_data(u32, u32)),
        entry!(0x0042_1280, rooms::package_extra_new(u32, u32) -> u32),
        entry!(0x0042_12e0, rooms::remove_actor_package_data(u32)),
        entry!(0x0042_1310, rooms::add_guard(u32, u32)),
        entry!(0x0042_13c0, rooms::guard_two_words(u32, u32, u32)),
        entry!(0x0042_1400, followers::merchant_container(u32) -> u32),
        entry!(0x0042_1430, followers::set_merchant_container(u32, u32)),
        entry!(0x0042_14f0, followers::lev_crea_modifier(u32, u32, u32)),
        entry!(0x0042_1540, followers::set_lev_crea_modifier(u32, u32)),
        entry!(0x0042_1600, followers::set_no_rumors(u32, u8)),
        entry!(0x0042_16b0, followers::remove_no_rumors(u32)),
        entry!(0x0042_16d0, followers::has_leveled_creature(u32) -> bool),
        entry!(0x0042_16f0, followers::lev_crea_original_base(u32) -> u32),
        entry!(0x0042_1720, followers::leveled_creature_word(u32) -> u32),
        entry!(0x0042_1750, followers::set_leveled_creature(u32, u32, u32)),
        entry!(0x0042_1820, followers::detach_time(u32) -> u32),
        entry!(0x0042_1850, followers::set_detach_time(u32, u32)),
        entry!(0x0042_1910, followers::seen_data(u32) -> u32),
        entry!(0x0042_1940, followers::set_seen_data(u32, u32)),
        entry!(0x0042_1a40, followers::north_rotation(u32) -> f32),
        entry!(0x0042_1a70, followers::set_north_rotation(u32, f32)),
        entry!(0x0042_1b40, followers::x_target(u32) -> u32),
        entry!(0x0042_1b70, followers::set_x_target(u32, u32)),
        entry!(0x0042_1c30, followers::encounter_zone(u32) -> u32),
        entry!(0x0042_1c60, followers::set_encounter_zone(u32, u32)),
        entry!(0x0042_1d20, followers::emittance_source(u32) -> u32),
        entry!(0x0042_1d50, followers::set_emittance_source(u32, u32)),
        entry!(0x0042_1e10, followers::multibound_ref(u32) -> u32),
        entry!(0x0042_1e40, followers::set_multibound_ref(u32, u32)),
        entry!(0x0042_1f00, followers::multibound_data(u32) -> u32),
        entry!(0x0042_1f30, followers::set_multibound_data(u32, u32)),
        entry!(0x0042_2020, followers::multi_bound(u32) -> u32),
        entry!(0x0042_2050, followers::set_multi_bound(u32, u32)),
        entry!(0x0042_2120, followers::occlusion_plane(u32) -> u32),
        entry!(0x0042_2150, followers::set_occlusion_plane(u32, u32)),
        entry!(0x0042_2220, followers::set_radius(u32, f32)),
        entry!(0x0042_22f0, followers::radius_extra_new(u32, f32) -> u32),
        entry!(0x0042_2320, followers::radius(u32) -> f32),
        entry!(0x0042_2350, followers::set_radiation(u32, f32)),
        entry!(0x0042_2420, followers::radiation_extra_new(u32, f32) -> u32),
        entry!(0x0042_2450, followers::radiation(u32) -> f32),
        entry!(0x0042_2480, followers::add_follower(u32, u32)),
        entry!(0x0042_2550, followers::has_follower(u32, u32) -> bool),
        entry!(0x0042_2590, followers::add_friend_hit(u32) -> u32),
        entry!(0x0042_2640, followers::friend_hit_count(u32) -> u32),
        entry!(0x0042_2670, followers::remove_friend_hits(u32)),
        entry!(0x0042_2690, followers::remove_follower(u32, u32)),
        entry!(0x0042_26e0, followers::clearing_data(u32) -> u8),
        entry!(0x0042_2720, followers::remove_follower_extra(u32)),
        entry!(0x0042_2750, followers::set_refraction_property(u32, u8, f32)),
        entry!(0x0042_2820, followers::refraction_property_extra(u32) -> u32),
        entry!(0x0042_2850, followers::set_last_finished_sequence(u32, u32)),
        entry!(0x0042_28f0, followers::last_finished_sequence(u32) -> u32),
        entry!(0x0042_2920, followers::remove_last_finished_sequence(u32)),
        entry!(0x0042_2940, followers::set_saved_animation(u32, u32)),
        entry!(0x0042_2a10, followers::saved_animation(u32) -> u32),
        entry!(0x0042_2a40, followers::restore_saved_animation(u32, u32) -> bool),
        entry!(0x0042_2aa0, followers::remove_saved_animation(u32)),
        entry!(0x0042_2ac0, followers::set_saved_havok_data(u32, u32)),
        entry!(0x0042_2b90, followers::saved_havok_data(u32) -> u32),
        entry!(0x0042_2bc0, followers::restore_saved_havok_data(u32, u32) -> bool),
        entry!(0x0042_2c20, followers::remove_saved_havok_data(u32)),
        entry!(0x0042_2c40, save_game::save_size(u32, u32, u32) -> u16),
        entry!(0x0042_35e0, save_game::save_game(u32, u32, u32)),
        entry!(0x0042_4940, classes::byte_at_c(u32) -> u8),
        entry!(0x0042_4960, save_game::load_game(u32, u32, u32, u32)),
        entry!(0x0042_6a30, buffered::save_game_buffered(u32, u32)),
        entry!(0x0042_8070, classes::first_string_to(u32, u32) -> u32),
        entry!(0x0042_80b0, classes::second_string_to(u32, u32) -> u32),
        entry!(0x0042_80f0, classes::has_any(u32, u32) -> bool),
        entry!(0x0042_8110, classes::save_kind_to(u32, u32) -> u32),
        entry!(0x0042_8130, classes::set_save_kind(u32, u32)),
        entry!(0x0042_8150, buffered::load_game_buffered(u32, u32)),
        entry!(0x0042_c470, classes::flags_record_new(u32) -> u32),
        entry!(0x0042_c4b0, classes::lock_extra_new(u32) -> u32),
        entry!(0x0042_c550, classes::lock_extra_delete(u32, u32) -> u32),
        entry!(0x0042_c580, classes::teleport_extra_new(u32) -> u32),
        entry!(0x0042_c5b0, classes::teleport_extra_delete(u32, u32) -> u32),
        entry!(0x0042_c5e0, classes::ownership_extra_new(u32) -> u32),
        entry!(0x0042_c610, classes::global_extra_new(u32) -> u32),
        entry!(0x0042_c640, classes::rank_extra_new(u32) -> u32),
        entry!(0x0042_c670, classes::count_extra_new(u32) -> u32),
        entry!(0x0042_c6a0, classes::health_extra_new(u32) -> u32),
        entry!(0x0042_c6d0, classes::uses_extra_new(u32) -> u32),
        entry!(0x0042_c700, classes::time_left_extra_new(u32) -> u32),
        entry!(0x0042_c730, classes::charge_extra_new(u32) -> u32),
        entry!(0x0042_c760, classes::script_extra_new(u32) -> u32),
        entry!(0x0042_c7a0, classes::script_extra_delete(u32, u32) -> u32),
        entry!(0x0042_c7d0, classes::scale_extra_new(u32) -> u32),
        entry!(0x0042_c800, classes::hot_key_extra_new(u32) -> u32),
        entry!(0x0042_c830, classes::reference_pointer_extra_new(u32) -> u32),
        entry!(0x0042_c860, classes::trespass_package_extra_new(u32) -> u32),
        entry!(0x0042_c890, classes::trespass_package_extra_delete(u32, u32) -> u32),
        entry!(0x0042_c8c0, classes::leveled_item_extra_new(u32) -> u32),
        entry!(0x0042_c900, classes::poison_extra_new(u32) -> u32),
        entry!(0x0042_c930, classes::head_track_target_extra_new(u32) -> u32),
        entry!(0x0042_c960, classes::head_track_target_extra_delete(u32, u32) -> u32),
        entry!(0x0042_c990, classes::no_rumors_extra_new(u32) -> u32),
        entry!(0x0042_c9c0, classes::object_health_extra_new(u32) -> u32),
        entry!(0x0042_c9f0, classes::model_swap_extra_new(u32) -> u32),
        entry!(0x0042_ca30, classes::radius_extra_default(u32) -> u32),
        entry!(0x0042_ca60, classes::radiation_extra_default(u32) -> u32),
        entry!(0x0042_ca90, classes::actor_cause_extra_new(u32) -> u32),
        entry!(0x0042_cb00, classes::actor_cause_extra_delete(u32, u32) -> u32),
        entry!(0x0042_cb30, classes::actor_cause_extra_drop(u32)),
        entry!(0x0042_cba0, classes::ammo_extra_new(u32) -> u32),
        entry!(0x0042_cbe0, classes::package_data_extra_new(u32) -> u32),
        entry!(0x0042_cc10, classes::record_new(u32) -> u32),
        entry!(0x0042_cc40, classes::weapon_mod_slots_extra_new(u32) -> u32),
        entry!(0x0042_cc70, classes::weapon_mod_slots_extra_delete(u32, u32) -> u32),
        entry!(0x0042_cca0, classes::weapon_mod_slots_extra_drop(u32)),
        entry!(0x0042_ccc0, classes::securitron_face_extra_new(u32) -> u32),
        entry!(0x0042_cd40, classes::securitron_face_extra_delete(u32, u32) -> u32),
        entry!(0x0042_cd70, classes::securitron_face_extra_drop(u32)),
        entry!(0x0042_cde0, classes::list_at_is_empty(u32) -> bool),
        entry!(0x0042_ce00, classes::given_word() -> u32),
        entry!(0x0042_ce10, classes::flag_2_of_244(u32) -> bool),
        entry!(0x0042_ce30, classes::buffer_flags_to(u32, u32) -> u32),
        entry!(0x0042_ce50, classes::set_flag_8_of_28(u32, u8)),
        entry!(0x0042_ce90, classes::flag_8_of_28(u32) -> bool),
        entry!(0x0042_ceb0, buffered::fix_up_loaded(u32, u32, u32)),
        entry!(0x0042_d9e0, buffered::finish_load_game(u32, u32)),
        entry!(0x0042_dae0, buffered::clean_up_loaded(u32, u32)),
        entry!(0x0042_dd70, classes::copy_byte_d_to_c(u32)),
        entry!(0x0042_dd90, more_setters::drop_saved_state(u32, u32)),
        entry!(0x0042_dde0, more_setters::set_hot_key(u32, u8)),
        entry!(0x0042_de90, more_setters::hot_key(u32) -> u8),
        entry!(0x0042_dec0, more_setters::remove_hot_key(u32)),
        entry!(0x0042_dee0, more_setters::set_info_general_topic(u32, u32)),
        entry!(0x0042_df90, more_setters::info_general_topic(u32, u32) -> u32),
        entry!(0x0042_dff0, more_setters::topic_is_empty(u32) -> bool),
        entry!(0x0042_e010, more_setters::topic_forward(u32, u32)),
        entry!(0x0042_e040, more_setters::remove_info_general_topic(u32)),
        entry!(0x0042_e060, more_setters::set_talking_actor(u32, u32, u32)),
        entry!(0x0042_e110, more_setters::talking_actor(u32) -> u32),
        entry!(0x0042_e130, more_setters::remove_talking_actor(u32)),
        entry!(0x0042_e150, more_setters::set_model_swap(u32, u32, u32)),
        entry!(0x0042_e210, more_setters::model_swap_new(u32, u32, u32) -> u32),
        entry!(0x0042_e250, more_setters::model_swap(u32) -> u32),
        entry!(0x0042_e280, more_setters::remove_model_swap(u32)),
        entry!(0x0042_e2a0, more_setters::navmesh_portal(u32) -> u32),
        entry!(0x0042_e2c0, more_setters::set_navmesh_portal(u32, u32)),
        entry!(0x0042_e380, more_setters::set_weapon_mod_slot(u32, u8)),
        entry!(0x0042_e450, more_setters::weapon_mod_flags_new(u32, u8) -> u32),
        entry!(0x0042_e480, more_setters::or_byte_c(u32, u8)),
        entry!(0x0042_e4a0, more_setters::set_weapon_mod_flags(u32, u8)),
        entry!(0x0042_e560, more_setters::weapon_mod_flags(u32) -> u8),
        entry!(0x0042_e5a0, more_setters::set_is_modding(u32, u8)),
        entry!(0x0042_e650, more_setters::is_modding_new(u32, u8) -> u32),
        entry!(0x0042_e680, more_setters::set_byte_c(u32, u8)),
        entry!(0x0042_e6a0, more_setters::is_modding_delete(u32, u32) -> u32),
        entry!(0x0042_e6d0, more_setters::is_modding_drop(u32)),
        entry!(0x0042_e6f0, more_setters::remove_is_modding(u32)),
        entry!(0x0042_e730, more_setters::remove_navmesh_portal(u32)),
        entry!(0x0042_e760, more_setters::add_faction_changes(u32)),
        entry!(0x0042_e800, more_setters::faction_changes(u32) -> u32),
        entry!(0x0042_e820, more_setters::add_dismemberment(u32) -> u32),
        entry!(0x0042_e8c0, more_setters::dismemberment(u32) -> u32),
        entry!(0x0042_e8e0, more_setters::remove_dismemberment(u32)),
        entry!(0x0042_e910, more_setters::actor_cause(u32) -> u32),
        entry!(0x0042_e930, more_setters::set_actor_cause(u32, u32)),
        entry!(0x0042_ea00, more_setters::actor_cause_assign_at(u32, u32)),
        entry!(0x0042_ea20, more_setters::combat_style(u32) -> u32),
        entry!(0x0042_ea50, more_setters::set_combat_style(u32, u32)),
        entry!(0x0042_eb10, more_setters::combat_style_new(u32, u32) -> u32),
        entry!(0x0042_eb40, more_setters::ammo(u32) -> u32),
        entry!(0x0042_eb60, more_setters::set_ammo(u32, u32, u32)),
        entry!(0x0042_ec30, more_setters::ammo_new(u32, u32, u32) -> u32),
        entry!(0x0042_ec70, more_setters::set_say_to_info(u32, u32)),
        entry!(0x0042_ed30, more_setters::say_to_topic(u32) -> u32),
        entry!(0x0042_ed70, more_setters::say_to_info(u32) -> u32),
        entry!(0x0042_edb0, more_setters::remove_say_to(u32)),
        entry!(0x0042_ede0, more_setters::say_to_extra(u32) -> u32),
        entry!(0x0042_ee00, more_setters::set_say_to_topic(u32, u32)),
        entry!(0x0042_eec0, more_setters::set_say_to_response(u32, u32)),
        entry!(0x0042_eef0, more_setters::say_to_response(u32) -> u32),
        entry!(0x0042_ef20, more_setters::add_said_once(u32, u32)),
        entry!(0x0042_efe0, more_setters::said_once(u32) -> u32),
        entry!(0x0042_f000, more_setters::remove_said_once(u32)),
        entry!(0x0042_f030, more_setters::update_water_zone(u32, u32, u8) -> u32),
        entry!(0x0042_f130, more_setters::water_zone_has(u32, u32) -> bool),
        entry!(0x0042_f180, more_setters::water_zone_lookup(u32) -> u32),
        entry!(0x0042_f1d0, more_setters::water_zone_map(u32) -> u32),
        entry!(0x0042_f200, more_setters::set_ignored_by_sandbox(u32, u8)),
        entry!(0x0042_f2d0, more_setters::ignored_by_sandbox(u32) -> bool),
        entry!(0x0042_f300, more_setters::set_patrol_ref_in_use(u32, u32)),
        entry!(0x0042_f3d0, more_setters::patrol_ref_can_be_used_by(u32, u32) -> bool),
        entry!(0x0042_f420, more_setters::follower_swim_breadcrumbs(u32) -> u32),
        entry!(0x0042_f4c0, arrays::element_assign(u32, u32)),
        entry!(0x0042_f4e0, arrays::refr_map_new(u32, u32) -> u32),
        entry!(0x0042_f510, arrays::navmesh_array_delete(u32, u32) -> u32),
        entry!(0x0042_f540, arrays::refr_map_delete(u32, u32) -> u32),
        entry!(0x0042_f570, arrays::bound_object_array_new(u32) -> u32),
        entry!(0x0042_f5a0, arrays::min_word(u32, u32) -> u32),
        entry!(0x0042_f5d0, arrays::reallocate(u32, u32) -> u32),
        entry!(0x0042_f5f0, arrays::set_size(u32, u32, u8)),
        entry!(0x0042_f730, arrays::actor_cause_handle_new(u32, u32) -> u32),
        entry!(0x0042_f760, arrays::actor_cause_handle_drop(u32)),
        entry!(0x0042_f780, arrays::actor_cause_assign(u32, u32) -> u32),
        entry!(0x0042_f7d0, arrays::navmesh_array_with(u32, u32) -> u32),
        entry!(0x0042_f800, arrays::navmesh_array_new(u32) -> u32),
        entry!(0x0042_f830, arrays::navmesh_array_drop(u32)),
        entry!(0x0042_f850, arrays::navmesh_array_add(u32, u32) -> u32),
        entry!(0x0042_f8a0, arrays::navmesh_array_remove_at(u32, u32, u8)),
        entry!(0x0042_f9c0, arrays::navmesh_array_clear(u32, u8)),
        entry!(0x0042_fa20, arrays::navmesh_ptr_copy_new(u32, u32) -> u32),
        entry!(0x0042_fa40, arrays::navmesh_ptr_drop(u32)),
        entry!(0x0042_fa60, arrays::navmesh_ptrs_new(u32, u32, u32)),
        entry!(0x0042_fb00, arrays::navmesh_ptr_null(u32) -> u32),
        entry!(0x0042_fb20, arrays::navmesh_ptrs_drop(u32, u32, u32)),
        entry!(0x0042_fb60, arrays::move_words(u32, u32, u32, u32)),
        entry!(0x0042_fc00, arrays::reallocate_buffer(u32, u32, u32)),
        entry!(0x0042_fcb0, arrays::navmesh_array_init(u32, u32, u32)),
        entry!(0x0042_fd40, arrays::navmesh_ptr_copy(u32, u32) -> u32),
        entry!(0x0042_fd70, arrays::navmesh_ptr_set(u32, u32) -> u32),
        entry!(0x0042_fda0, arrays::navmesh_ptr_release(u32)),
        entry!(0x0042_fdc0, arrays::navmesh_ptr_assign(u32, u32) -> u32),
        entry!(0x0042_fe10, arrays::refr_map_base_init(u32, u32) -> u32),
        entry!(0x0042_fe80, arrays::refr_map_drop(u32)),
        entry!(0x0042_fee0, arrays::refr_map_base_drop(u32)),
        entry!(0x0042_ff10, arrays::navmesh_ptr_equal_of(u32, u32) -> u32),
        entry!(0x0042_ff30, arrays::navmesh_ptr_equal(u32, u32) -> u32),
        entry!(0x0042_ff50, arrays::bound_object_array_delete(u32, u32) -> u32),
        entry!(0x0042_ff80, arrays::bound_object_array_drop(u32)),
        entry!(0x0042_ffa0, arrays::navmesh_ptr_delete(u32, u32) -> u32),
        entry!(0x0042_ffd0, arrays::refr_map_base_delete(u32, u32) -> u32),
        entry!(0x0043_00c0, more_setters::anim_new(u32, u32) -> u32),
        entry!(0x0043_00f0, objects::anim_delete(u32, u32) -> u32),
        entry!(0x0043_0120, objects::anim_drop(u32)),
        entry!(0x0043_01b0, objects::sequence_word(u32, i32) -> u16),
        entry!(0x0043_0200, objects::limbs_new(u32) -> u32),
        entry!(0x0043_02a0, objects::limbs_delete(u32, u32) -> u32),
        entry!(0x0043_02d0, objects::limbs_drop(u32)),
        entry!(0x0043_0390, objects::limb_delete(u32, u32) -> u32),
        entry!(0x0043_03c0, objects::limb_drop(u32)),
        entry!(0x0043_03e0, objects::limbs_dismembered(u32, u8) -> bool),
        entry!(0x0043_0410, objects::limbs_dismember(u32, u32, u8, u8)),
        entry!(0x0043_05f0, objects::limbs_set_removed(u32, u32, u8)),
        entry!(0x0043_0660, objects::limbs_identical(u32, u32) -> bool),
        entry!(0x0043_0780, objects::starting_position_new(u32, u32) -> u32),
        entry!(0x0043_0830, objects::angles_of(u32) -> u32),
        entry!(0x0043_0850, objects::starting_position_compare(u32, u32) -> bool),
        entry!(0x0043_08c0, objects::type_49_new(u32) -> u32),
        entry!(0x0043_08f0, objects::light_new(u32, u32) -> u32),
        entry!(0x0043_0920, objects::light_delete(u32, u32) -> u32),
        entry!(0x0043_0950, objects::light_drop(u32)),
        entry!(0x0043_09e0, objects::lock_level(u32, u32) -> i32),
        entry!(0x0043_0a10, objects::lock_base_level(u32, u32) -> i32),
        entry!(0x0043_0a90, objects::lock_set_locked(u32, bool)),
        entry!(0x0043_0ae0, objects::lock_is_broken(u32) -> bool),
        entry!(0x0043_0b40, objects::lock_bracket(i32) -> i32),
        entry!(0x0043_0bc0, objects::lock_bracket_value(u32) -> i32),
        entry!(0x0043_0c70, objects::lock_new(u32, u32) -> u32),
        entry!(0x0043_0ca0, objects::lock_drop(u32)),
        entry!(0x0043_0ce0, objects::lock_compare(u32, u32) -> bool),
        entry!(0x0043_0dd0, objects::follower_new(u32) -> u32),
        entry!(0x0043_0e70, objects::follower_delete(u32, u32) -> u32),
        entry!(0x0043_0ea0, objects::follower_drop(u32)),
        entry!(0x0043_0f30, objects::guarded_new(u32) -> u32),
        entry!(0x0043_0fa0, objects::guarded_delete(u32, u32) -> u32),
        entry!(0x0043_0fd0, objects::guarded_drop(u32)),
        entry!(0x0043_1030, objects::guarded_compare(u32, u32) -> bool),
        entry!(0x0043_10d0, objects::guarded_add_guard(u32, u32)),
        entry!(0x0043_1120, objects::guarded_notify(u32, u32, u32)),
        entry!(0x0043_11f0, objects::type_2e_new(u32) -> u32),
        entry!(0x0043_1230, objects::teleport_new(u32, u32) -> u32),
        entry!(0x0043_1260, objects::teleport_drop(u32)),
        entry!(0x0043_12f0, objects::teleport_compare(u32, u32) -> bool),
        entry!(0x0043_1360, objects::map_marker_new(u32, u32) -> u32),
        entry!(0x0043_1390, objects::map_marker_delete(u32, u32) -> u32),
        entry!(0x0043_13c0, objects::map_marker_drop(u32)),
        entry!(0x0043_1450, objects::map_marker_compare(u32, u32) -> bool),
        entry!(0x0043_14c0, objects::audio_marker_new(u32, u32) -> u32),
        entry!(0x0043_14f0, objects::audio_marker_delete(u32, u32) -> u32),
        entry!(0x0043_1520, objects::audio_marker_drop(u32)),
        entry!(0x0043_15b0, objects::audio_marker_compare(u32, u32) -> bool),
        entry!(0x0043_1620, objects::audio_buoy_new(u32, u32) -> u32),
        entry!(0x0043_1650, objects::audio_buoy_delete(u32, u32) -> u32),
        entry!(0x0043_1680, objects::audio_buoy_drop(u32)),
        entry!(0x0043_1710, objects::audio_buoy_compare(u32, u32) -> bool),
        entry!(0x0043_1780, objects::action_new(u32) -> u32),
        entry!(0x0043_17c0, objects::action_compare(u32, u32) -> bool),
        entry!(0x0043_1830, objects::container_changes_new(u32, u32) -> u32),
        entry!(0x0043_1860, objects::container_changes_delete(u32, u32) -> u32),
        entry!(0x0043_1890, objects::container_changes_drop(u32)),
        entry!(0x0043_1920, objects::inventory_changes_delete(u32, u32) -> u32),
        entry!(0x0043_1950, objects::original_reference_new(u32, u32) -> u32),
        entry!(0x0043_1980, objects::original_reference_delete(u32, u32) -> u32),
        entry!(0x0043_19b0, objects::original_reference_drop(u32)),
        entry!(0x0043_19d0, objects::original_reference_compare(u32, u32) -> bool),
        entry!(0x0043_1a40, objects::ownership_new(u32, u32) -> u32),
        entry!(0x0043_1a70, objects::ownership_compare(u32, u32) -> bool),
        entry!(0x0043_1ae0, objects::global_new(u32, u32) -> u32),
        entry!(0x0043_1b10, objects::global_compare(u32, u32) -> bool),
        entry!(0x0043_1b80, objects::rank_new(u32, u32) -> u32),
        entry!(0x0043_1bb0, objects::rank_compare(u32, u32) -> bool),
        entry!(0x0043_1c20, objects::count_new(u32, u32) -> u32),
        entry!(0x0043_1c50, objects::count_compare(u32, u32) -> bool),
        entry!(0x0043_1cc0, objects::leveled_item_compare(u32, u32) -> bool),
        entry!(0x0043_1d10, objects::health_new(u32, u32) -> u32),
        entry!(0x0043_1d40, objects::health_compare(u32, u32) -> bool),
        entry!(0x0043_1db0, objects::health_perc_compare(u32, u32) -> bool),
        entry!(0x0043_1e20, objects::uses_new(u32, u8) -> u32),
        entry!(0x0043_1e50, objects::uses_compare(u32, u32) -> bool),
        entry!(0x0043_1ec0, objects::time_left_new(u32, u32) -> u32),
        entry!(0x0043_1ef0, objects::time_left_compare(u32, u32) -> bool),
        entry!(0x0043_1f60, objects::charge_new(u32, u32) -> u32),
        entry!(0x0043_1f90, objects::charge_compare(u32, u32) -> bool),
        entry!(0x0043_2000, objects::script_new(u32, u32) -> u32),
        entry!(0x0043_2040, objects::script_drop(u32)),
        entry!(0x0043_20d0, objects::script_compare(u32, u32) -> bool),
        entry!(0x0043_2140, objects::weapon_mod_flags_compare(u32, u32) -> bool),
        entry!(0x0043_21b0, objects::modding_item_compare(u32, u32) -> bool),
        entry!(0x0043_2220, objects::scale_new(u32, u32) -> u32),
        entry!(0x0043_2250, objects::scale_compare(u32, u32) -> bool),
        entry!(0x0043_22c0, objects::ghost_new(u32) -> u32),
        entry!(0x0043_22f0, objects::worn_new(u32) -> u32),
        entry!(0x0043_2320, objects::worn_left_new(u32) -> u32),
        entry!(0x0043_2350, objects::cannot_wear_new(u32) -> u32),
        entry!(0x0043_2380, objects::hot_key_new(u32, u8) -> u32),
        entry!(0x0043_23b0, objects::topic_drop(u32)),
        entry!(0x0043_2440, objects::topic_delete(u32, u32) -> u32),
        entry!(0x0043_2470, objects::topic_new(u32, u32) -> u32),
        entry!(0x0043_24a0, objects::topic_new_empty(u32) -> u32),
        entry!(0x0043_2540, objects::hot_key_compare(u32, u32) -> bool),
        entry!(0x0043_25b0, objects::seed_new(u32, u8) -> u32),
        entry!(0x0043_25e0, objects::seed_compare(u32, u32) -> bool),
        entry!(0x0043_2650, objects::start_location_new(u32) -> u32),
        entry!(0x0043_26c0, objects::start_location_at(u32, u32, u32, u32, u32) -> u32),
        entry!(0x0043_2770, objects::start_location_compare(u32, u32) -> bool),
        entry!(0x0043_27e0, objects::reference_pointer_new(u32, u32) -> u32),
        entry!(0x0043_2810, objects::package_new(u32) -> u32),
        entry!(0x0043_2870, objects::package_new_with(u32, u32, u32, u32, u8, u8, u8) -> u32),
        entry!(0x0043_28d0, objects::trespass_new(u32, u32) -> u32),
        entry!(0x0043_2900, objects::trespass_drop(u32)),
        entry!(0x0043_29d0, objects::crime_list_new(u32) -> u32),
        entry!(0x0043_2a70, objects::crime_list_delete(u32, u32) -> u32),
        entry!(0x0043_2aa0, objects::crime_list_new_with(u32, u32) -> u32),
        entry!(0x0043_2b50, objects::crime_list_drop(u32)),
        entry!(0x0043_2be0, objects::leveled_item_new(u32, u32) -> u32),
        entry!(0x0043_2c20, objects::persistent_cell_new(u32, u32) -> u32),
        entry!(0x0043_2c60, objects::persistent_cell_delete(u32, u32) -> u32),
        entry!(0x0043_2c90, objects::persistent_cell_drop(u32)),
        entry!(0x0043_2cb0, object_refs::rag_doll_new(u32) -> u32),
        entry!(0x0043_2ce0, object_refs::rag_doll_delete(u32, u32) -> u32),
        entry!(0x0043_2d10, object_refs::rag_doll_drop(u32)),
        entry!(0x0043_2da0, object_refs::rag_doll_data_delete(u32, u32) -> u32),
        entry!(0x0043_2dd0, object_refs::rag_doll_compare(u32, u32) -> bool),
        entry!(0x0043_2e60, object_refs::encounter_zone_new(u32) -> u32),
        entry!(0x0043_2e90, object_refs::encounter_zone_compare(u32, u32) -> bool),
        entry!(0x0043_2f00, object_refs::used_markers_new(u32) -> u32),
        entry!(0x0043_2f30, object_refs::base_only_drop(u32)),
        entry!(0x0043_2f50, object_refs::reserved_markers_new(u32) -> u32),
        entry!(0x0043_2f80, object_refs::marker_used(u32, u32) -> bool),
        entry!(0x0043_2fc0, object_refs::set_marker_used(u32, u32, u8)),
        entry!(0x0043_3010, object_refs::run_once_new(u32) -> u32),
        entry!(0x0043_30b0, object_refs::run_once_delete(u32, u32) -> u32),
        entry!(0x0043_30e0, object_refs::run_once_drop(u32)),
        entry!(0x0043_31c0, object_refs::run_once_set(u32, u32, u8)),
        entry!(0x0043_3260, object_refs::distant_data_new(u32) -> u32),
        entry!(0x0043_3300, object_refs::enable_parent_new(u32) -> u32),
        entry!(0x0043_3340, object_refs::enable_parent_compare(u32, u32) -> bool),
        entry!(0x0043_33a0, object_refs::enable_children_new(u32) -> u32),
        entry!(0x0043_3410, object_refs::enable_children_delete(u32, u32) -> u32),
        entry!(0x0043_3440, object_refs::enable_children_drop(u32)),
        entry!(0x0043_34b0, object_refs::random_teleport_new(u32) -> u32),
        entry!(0x0043_34e0, object_refs::random_teleport_compare(u32, u32) -> bool),
        entry!(0x0043_3530, object_refs::linked_children_new(u32) -> u32),
        entry!(0x0043_35a0, object_refs::linked_children_delete(u32, u32) -> u32),
        entry!(0x0043_35d0, object_refs::linked_children_drop(u32)),
        entry!(0x0043_3640, object_refs::linked_ref_new(u32) -> u32),
        entry!(0x0043_3670, object_refs::linked_ref_compare(u32, u32) -> bool),
        entry!(0x0043_36c0, object_refs::ash_pile_new(u32) -> u32),
        entry!(0x0043_36f0, object_refs::activate_data_find(u32, u32) -> u32),
        entry!(0x0043_3750, object_refs::delete_entries(u32)),
        entry!(0x0043_3790, object_refs::activate_children_new(u32) -> u32),
        entry!(0x0043_3800, object_refs::activate_children_delete(u32, u32) -> u32),
        entry!(0x0043_3830, object_refs::activate_children_drop(u32)),
        entry!(0x0043_38b0, object_refs::activate_ref_new(u32) -> u32),
        entry!(0x0043_3940, object_refs::activate_ref_delete(u32, u32) -> u32),
        entry!(0x0043_3970, object_refs::activate_ref_drop(u32)),
        entry!(0x0043_3a00, object_refs::activate_ref_find(u32, u32) -> u32),
        entry!(0x0043_3a20, object_refs::activate_ref_compare(u32, u32) -> bool),
        entry!(0x0043_3b70, object_refs::activate_ref_copy(u32, u32)),
        entry!(0x0043_3ca0, object_refs::decal_new(u32) -> u32),
        entry!(0x0043_3d10, object_refs::decal_delete(u32, u32) -> u32),
        entry!(0x0043_3d40, object_refs::decal_drop(u32)),
        entry!(0x0043_3db0, object_refs::decal_init_item(u32, u32)),
        entry!(0x0043_3ed0, object_refs::reflector_init_item(u32, u32)),
        entry!(0x0043_4050, object_refs::lit_water_init_item(u32, u32)),
        entry!(0x0043_41e0, object_refs::decal_compare(u32, u32) -> bool),
        entry!(0x0043_42b0, object_refs::decal_copy(u32, u32)),
        entry!(0x0043_43c0, object_refs::decal_clear(u32)),
        entry!(0x0043_4410, object_refs::decal_find(u32, u32) -> u32),
        entry!(0x0043_4480, object_refs::decal_set(u32, u32, u32, u32)),
        entry!(0x0043_4560, object_refs::reflected_drop(u32)),
        entry!(0x0043_4620, object_refs::reflected_compare(u32, u32) -> bool),
        entry!(0x0043_46f0, object_refs::reflected_copy(u32, u32)),
        entry!(0x0043_4800, object_refs::reflected_remove(u32, u32)),
        entry!(0x0043_48a0, object_refs::reflected_set(u32, u32, u32)),
        entry!(0x0043_4950, object_refs::water_light_drop(u32)),
        entry!(0x0043_49c0, object_refs::water_light_compare(u32, u32) -> bool),
        entry!(0x0043_4a70, object_refs::water_light_copy(u32, u32)),
        entry!(0x0043_4af0, object_refs::reflector_drop(u32)),
        entry!(0x0043_4bb0, object_refs::reflector_compare(u32, u32) -> bool),
        entry!(0x0043_4c80, object_refs::reflector_copy(u32, u32)),
        entry!(0x0043_4d90, object_refs::clear_reference_data(u32)),
        entry!(0x0043_4dc0, object_refs::lit_water_drop(u32)),
        entry!(0x0043_4e30, object_refs::lit_water_compare(u32, u32) -> bool),
        entry!(0x0043_4ee0, object_refs::lit_water_copy(u32, u32)),
        entry!(0x0043_4f60, object_refs::water_add(u32, u32)),
        entry!(0x0043_4fa0, object_refs::water_clear(u32)),
        entry!(0x0043_4fc0, object_refs::merchant_new(u32) -> u32),
        entry!(0x0043_4ff0, object_refs::merchant_compare(u32, u32) -> bool),
        entry!(0x0043_5040, object_refs::lev_crea_new(u32) -> u32),
        entry!(0x0043_5070, object_refs::lev_crea_compare(u32, u32) -> bool),
        entry!(0x0043_50c0, object_refs::lev_crea_multiplier(u32) -> f32),
        entry!(0x0043_5100, object_refs::lev_crea_sign(u32) -> i32),
        entry!(0x0043_5150, object_refs::poison_new(u32, u32) -> u32),
        entry!(0x0043_5180, object_refs::poison_compare(u32, u32) -> bool),
        entry!(0x0043_51d0, object_refs::last_sequence_new(u32, u32) -> u32),
        entry!(0x0043_5270, object_refs::last_sequence_delete(u32, u32) -> u32),
        entry!(0x0043_52a0, object_refs::last_sequence_drop(u32)),
        entry!(0x0043_5310, object_refs::last_sequence_compare(u32, u32) -> bool),
        entry!(0x0043_5370, object_refs::x_target_new(u32) -> u32),
        entry!(0x0043_53a0, object_refs::x_target_delete(u32, u32) -> u32),
        entry!(0x0043_53d0, object_refs::x_target_drop(u32)),
        entry!(0x0043_5ac0, object_refs::saved_animation_drop(u32)),
        entry!(0x0043_5bb0, object_refs::saved_havok_drop(u32)),
        entry!(0x0055_5bc0, more_setters::seen_data_at_28(u32) -> u32),
        entry!(0x0056_9140, more_setters::lock_data_at_44(u32) -> u32),
        entry!(0x0058_9600, audio_marker::load(u32, u32) -> bool),
        entry!(0x0058_9770, audio_marker::copy(u32, u32)),
        entry!(0x0058_97c0, audio_marker::compare(u32, u32) -> bool),
        entry!(0x0058_9890, audio_marker::buoy_load(u32, u32) -> bool),
        entry!(0x0040_ed00, cell_objects::extra_cell3d_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0040_ee40, cell_objects::extra_havok_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0040_f1e0, cell_objects::extra_cell_impact_swap_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0040_f4d0, cell_objects::extra_cell_canopy_shadow_mask_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0040_f5c0, cell_objects::extra_seen_data_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0040_eda0, cell_objects::fn_0040eda0(u32, u32) -> u32),
        entry!(0x0040_ee70, cell_objects::fn_0040ee70(u32)),
        entry!(0x0040_ef00, cell_objects::fn_0040ef00(u32, u32) -> u32),
        entry!(0x0040_ef30, cell_objects::fn_0040ef30(u32, u32) -> u32),
        entry!(0x0040_efd0, cell_objects::fn_0040efd0(u32, u32) -> u32),
        entry!(0x0040_f070, cell_objects::fn_0040f070(u32, u32) -> u32),
        entry!(0x0040_f110, cell_objects::fn_0040f110(u32, u32) -> u32),
        entry!(0x0040_f370, cell_objects::fn_0040f370(u32) -> u32),
        entry!(0x0040_f410, cell_objects::fn_0040f410(u32) -> u32),
        entry!(0x0040_f590, cell_objects::fn_0040f590(u32) -> u32),
        entry!(0x0040_f5f0, cell_objects::fn_0040f5f0(u32)),
        entry!(0x0040_ed30, cell_objects::fn_0040ed30(u32)),
        entry!(0x0040_ef60, cell_objects::extra_cell_music_type_compare(u32, u32) -> bool),
        entry!(0x0040_f000, cell_objects::extra_cell_acoustic_space_compare(u32, u32) -> bool),
        entry!(0x0040_f0a0, cell_objects::extra_cell_climate_compare(u32, u32) -> bool),
        entry!(0x0040_f140, cell_objects::extra_cell_image_space_compare(u32, u32) -> bool),
        entry!(0x0040_f1b0, cell_objects::fn_0040f1b0(u32) -> u32),
        entry!(0x0040_f210, cell_objects::fn_0040f210(u32)),
        entry!(0x0040_f2a0, cell_objects::fn_0040f2a0(u32, u32) -> u32),
        entry!(0x0040_f2d0, cell_objects::extra_cell_impact_swap_compare(u32, u32) -> bool),
        entry!(0x0040_f3a0, cell_objects::extra_cell_water_type_compare(u32, u32) -> bool),
        entry!(0x0040_f440, cell_objects::fn_0040f440(u32, u32, u32) -> u32),
        entry!(0x0040_f500, cell_objects::fn_0040f500(u32)),
        entry!(0x0043_82a0, object_templates::extra_special_render_flags_compare(u32, u32) -> bool),
        entry!(0x0043_8330, object_templates::extra_special_render_flags_copy(u32, u32)),
        entry!(0x0043_8390, object_templates::fn_00438390(u32, u32) -> u32),
        entry!(0x0043_83b0, object_templates::fn_004383b0(u32, u32) -> u32),
        entry!(0x0043_83e0, object_templates::fn_004383e0(u32, u32) -> u32),
        entry!(0x0043_8410, object_templates::ni_t_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_8440, object_templates::bs_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_8470, object_templates::bs_string_t_set(u32, u32) -> bool),
        entry!(0x0043_8570, object_templates::fn_00438570(u32) -> u32),
        entry!(0x0043_85a0, object_templates::fn_004385a0(u32)),
        entry!(0x0043_85c0, object_templates::fn_004385c0(u32) -> u32),
        entry!(0x0043_85f0, object_templates::fn_004385f0(u32)),
        entry!(0x0043_8610, object_templates::fn_00438610(u32, u32) -> u32),
        entry!(0x0043_8660, object_templates::fn_00438660(u32) -> u32),
        entry!(0x0043_8690, object_templates::fn_00438690(u32)),
        entry!(0x0043_86b0, object_templates::fn_004386b0(u32, u32) -> u32),
        entry!(0x0043_8720, object_templates::fn_00438720(u32)),
        entry!(0x0043_8780, object_templates::fn_00438780(u32)),
        entry!(0x0043_87b0, object_templates::bs_simple_array_compare_buffer(u32, u32) -> bool),
        entry!(0x0043_8820, object_templates::fn_00438820(u32, u32) -> u32),
        entry!(0x0043_88a0, object_templates::fn_004388a0(u32)),
        entry!(0x0043_8900, object_templates::fn_00438900(u32)),
        entry!(0x0043_8940, object_templates::fn_00438940(u32, u32)),
        entry!(0x0043_8970, object_templates::bs_simple_array_dismembered_limb_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_89a0, object_templates::bs_simple_array_combat_time_stamp_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_89d0, object_templates::bs_simple_array_uint_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_8a00, object_templates::ni_t_map_base_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_8a30, object_templates::bs_map_base_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0043_8a60, object_templates::fn_00438a60(u32, u32, u32)),
    ]
}

// ---- What the family's files share ----------------------------------------------------------

/// The extra data lock (`BaseExtraList::ExtraCritSection`, Xbox PDB).
const EXTRA_LOCK: u32 = 0x011c_3920;
/// A list's head (+4) and type bitmap (+8, 21 bytes).
const LIST_HEAD: u32 = 4;
const LIST_FLAGS: u32 = 8;
const FLAGS_LEN: u32 = 0x15;
/// An extra data's type (+4), next (+8) and payload (+0xc).
const EXTRA_TYPE: u32 = 4;
const EXTRA_NEXT: u32 = 8;
const EXTRA_PAYLOAD: u32 = 0xc;
/// `BSExtraData`'s vtable, which its constructor sets.
const VTABLE_BS_EXTRA_DATA: u32 = 0x0101_4210;
/// `operator new` (`cdecl(size)`) and `operator delete` (`cdecl(block)`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// An empty `BSSimpleList` made at `at`: its constructor (`0096a2d0`) in place, two null words.
#[inline]
fn simple_list_init(e: &mut Engine, at: u32) {
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at.wrapping_add(4), 0);
}

/// The extra data lock taken (`0040fbf0`) under `name`.
#[inline]
fn take_lock(e: &mut Engine, name: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::<LightLock>::new(EXTRA_LOCK), name)
    );
}

/// The extra data lock given back (`0040fba0`).
#[inline]
fn give_lock(e: &mut Engine) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, Ptr::<LightLock>::new(EXTRA_LOCK))
    );
}

/// An extra data's type, in place (`004f1540`'s `MOV AL,[ECX+4]`).
#[inline]
fn kind_of(e: &Engine, extra: u32) -> u8 {
    e.mem.u8(extra.wrapping_add(EXTRA_TYPE))
}

/// An extra data's next, in place (`0044ddc0`'s `MOV EAX,[ECX+8]`).
#[inline]
fn next_of(e: &Engine, extra: u32) -> u32 {
    e.mem.u32(extra.wrapping_add(EXTRA_NEXT))
}

/// An extra data's next set, in place (`00403550`'s `MOV [ECX+8],arg`).
#[inline]
fn set_next_of(e: &mut Engine, extra: u32, next: u32) {
    e.mem.set_u32(extra.wrapping_add(EXTRA_NEXT), next);
}

/// A list's head.
#[inline]
fn head_of(e: &Engine, list: u32) -> u32 {
    e.mem.u32(list.wrapping_add(LIST_HEAD))
}

/// The word at `offset` of an extra data or a record.
#[inline]
fn word_at(e: &Engine, extra: u32, offset: u32) -> u32 {
    e.mem.u32(extra.wrapping_add(offset))
}

/// The word a handle points at, in place (`00559450`): a null handle as the leaf answers it (0 with
/// JIP LN NVSE's null check in, else the game's read of address 0).
#[inline]
fn read_word(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        leaf::word_at_0_of_null(e)
    } else {
        e.mem.u32(at)
    }
}

/// A list node's next, in place (`00726070`'s `MOV EAX,[ECX+4]`).
#[inline]
fn next_node(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// `BaseExtraList::HasExtra` (`0040fe80`) in place: the type's bit in the bitmap, false past it.
#[inline]
fn has_kind(e: &Engine, list: u32, kind: u8) -> bool {
    let byte = u32::from(kind >> 3);
    byte < FLAGS_LEN && e.mem.u8(list.wrapping_add(LIST_FLAGS + byte)) & (1 << (kind & 7)) != 0
}

/// `BSExtraData`'s constructor (`0040ec80`) in place: the base vtable, the type, a null next.
#[inline]
fn extra_init(e: &mut Engine, this: u32, kind: u8) {
    e.mem.set_u32(this, VTABLE_BS_EXTRA_DATA);
    e.mem.set_u8(this.wrapping_add(EXTRA_TYPE), kind);
    e.mem.set_u32(this.wrapping_add(EXTRA_NEXT), 0);
}

/// The scalar deleting destructors' end: `operator delete` when bit 0 of `flags` is set. Answers
/// `this`.
#[inline]
fn free_when(e: &mut Engine, this: u32, flags: u32) -> u32 {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The first extra data of `kind` in the list: the dispatch family's first_of_kind (`00410220`).
#[inline]
fn first_of_kind(e: &mut Engine, list: u32, kind: u8) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0041_0220,
        dispatch::extra::get_extra_data(e, Ptr::new(list), kind)
    )
    .addr()
}

/// `BaseExtraList::AddExtra` (`0040ff60`, the cell references family's).
#[inline]
fn list_add(e: &mut Engine, list: u32, extra: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0040_ff60,
        cell_refs::extra_list::add_extra(e, list, extra)
    );
}

/// `BaseExtraList::RemoveExtra` (`00410020`, the cell references family's).
#[inline]
fn list_remove(e: &mut Engine, list: u32, extra: u32, destroy: bool) {
    typed_call!(
        cell_refs::FAMILY,
        0x0041_0020,
        cell_refs::extra_list::remove_extra(e, list, extra, destroy)
    );
}

/// `ClearLastExtraAll` (`0040f860`, the cell references family's).
#[inline]
fn forget_cached_all(e: &mut Engine, list: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0040_f860,
        cell_refs::extra_list::clear_last_extra_all(e, list)
    );
}

/// An extra data deleted through its slot 0 (the scalar deleting destructor with 1); none for null.
#[inline]
fn delete_extra_data(e: &mut Engine, extra: u32) {
    if extra != 0 {
        e.vcall(extra, 0, &args![1u32]);
    }
}

/// `n` bytes at `at` cleared (`memset` through the C runtime family's wrapper, `00403d30`).
#[inline]
fn zero_bytes(e: &mut Engine, at: u32, n: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(at), 0, n)
    );
}

/// `new` and construct: `size` bytes from `operator new`, `build` run on the block; null when the
/// allocation failed.
#[inline]
fn new_object(e: &mut Engine, size: u32, build: impl FnOnce(&mut Engine, u32) -> u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block == 0 {
        0
    } else {
        build(e, block)
    }
}

/// The words `[from, to)` (byte offsets) of `source` copied to the same offsets of `target`.
#[inline]
fn copy_words(e: &mut Engine, source: u32, target: u32, from: u32, to: u32) {
    for offset in (from..to).step_by(4) {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(target.wrapping_add(offset), word);
    }
}
