//! The forms family (`NV_TYPED=forms`): the game's forms native, `TESForm` and the record classes
//! built on it (`engine-fallout-forms`), file by file.
//!
//! - [`tesform`]: every function of `TESForm`'s own unit (the Xbox PDB's `tesform` source
//!   unit) but `GetFormByEditorID` (`00483a00`, which JohnnyGuitar NVSE replaces) and the empty
//!   base destructor `00483710` (the dispatch family's; the typed callers leave its call out): the
//!   constructor and destructors, the flag setters, the form registries and their maps, the source
//!   file list (`GetFile`, `GetOwnerMaster`, `SetFile`), the save-change calls, the form's save and
//!   load of its flags, the components' `DATA` chunk, the copy and compare of its components, the
//!   form copier, and the record writer (`StartForm`, `CloseForm`, the `AddChunk` family,
//!   `__AddChunkData`, `CompressSaveBuffer`).
//! - [`actor_base_data`]: every function of `TESActorBaseData`'s unit (the component at +0x30 of
//!   `TESNPC` and `TESCreature`) but the save/load stub `0047c850` (the draw family's): its
//!   constructor and destructor, the flag getters and setters, the statistics' getters and
//!   setters, the faction list, the template forms, the record and save game chunks, the karma.
//! - [`actor_base`]: every function of `TESActorBase`'s unit (the base of `TESNPC` and
//!   `TESCreature`): the form-type flag tests, the actor value getter and setter, the attributes'
//!   getters and setters, the health, the change routing for created forms, an item's
//!   desirability, the worn items' check, the actor base's save and load, `Reset3DMobIterator`.
//! - [`attributes`]: every function of `TESAttributes`' unit and of the unit after it: the seven
//!   attribute bytes' record data, initialisation, copy, compare, getter and setter, their save
//!   game functions, and `TESBipedModelForm`'s constructor and destructor with `TESModelRDT`'s
//!   constructor.
//! - [`ai_form`]: every function of `TESAIForm`'s unit (the component at +0x90 of `TESNPC` and
//!   `TESCreature`) and its save buffer functions in the unit after it: the constructor and
//!   destructor, the AI data's getters and setters, the record data, the copy and compare, the
//!   package list's calls (`InitItem`, `GetCurrentPackage`, `GetMissedPackages`), the services an
//!   actor sells and buys, the save game functions.
//! - [`animation`]: `TESAnimation`'s functions (the component at +0xc4 of the actor base forms, in
//!   the unit after `TESAIForm`'s): the constructor and destructor, the KF file names' list, its
//!   chunk, its copy and compare.
//! - [`debug_string`]: the debug-heap `std::string` members the linker placed in `TESObject`'s unit
//!   and the run after it: its constructors, destructor, `c_str`, the assigns, `erase`, `_Tidy`, the
//!   `strlen` wrapper, `_Eos`, `char_traits::assign`, `_Grow`, `_Myptr`, `max_size`, `_Copy` and
//!   `_Inside`.
//! - [`std_exceptions`]: `std::logic_error`'s, `std::length_error`'s and `std::bad_alloc`'s
//!   constructors, copy constructors, `what()`, destructor bodies and scalar deleting destructors.
//! - [`word_vector`]: the debug `std::vector<unsigned long>` before the string (constructor,
//!   destructor, `clear`, `begin`, `erase`, `_Buy`, `max_size`) and its word allocator's
//!   `allocate`, `max_size` and one-word copy.
//! - [`queued_maps`]: the lock-free maps' scalar deleting destructors in the run after the string,
//!   the queued task pointer's release and the map iterator's flag test.
//! - [`run_005e`]: the anonymous `fallout_shared` units from `005e0830` to `005e9590`: the array
//!   and script-variable helpers, the body-part and idle-marker classes, the note reader and
//!   writer, the `BSSimpleArray` resize helpers and the IK entry movers; from `005f0040` to
//!   `005f0ac0`: the voice type and creature sounds classes; and from `005f4d60` to `005f5020`:
//!   the `TESChallenge` class.
//! - [`object`]: every function of `TESObject`'s unit but `TESObject::IsMarker` (`0050f9e0`, which
//!   JIP LN NVSE rewrites): `TESObject`'s and the bound objects' constructors and destructors, the
//!   `OBND` box (its points, size, save and load), `Clone3D`, the model registration and the scaled
//!   model name.
//! - [`package_list`]: the package list's functions (`PackageList`'s unit and the units beside it):
//!   the destructor, clear, append, copy and compare, `InitItem`, the schedule window,
//!   `FindCurrentPackage` and the missed packages' walk and sort, and the missable flag's test.
//! - [`schedule`]: a package's schedule (`PSDT`): its order, getters and setters, constructor,
//!   assignment and compare, its chunk, the three-word swap of its unit, and the package's day test
//!   against the calendar's day of the week.
//! - [`package_data`]: the package data classes' constructors, destructors and save game loads
//!   (`TESPackageData` and its dialogue, eat, escort, follow, patrol and use item data), their
//!   chunk swaps, and the package event action's constructor, clear and copy.
//! - [`conditions`]: a condition list's constructor, destructor and clear, a condition's compare of
//!   two values and its function data's swap.
//! - [`package`]: `TESPackage`'s first functions (its unit, `006707c0` to `00674e70`, and the
//!   type 9 data's constructor): the constructor and the package data's reset, `CreatePackage`,
//!   `SetPackType`, the flag tests and the specific flags' setters, the location, second location
//!   and target setters, the dialogue data's getters and setters, the acquire radius, the initial
//!   target count, the use weapon data, the second and search locations, the idle collection's,
//!   schedule's and conditions' setters, `Copy` and `Compare`, the linked reference test and the
//!   specific flag 0x40's getter, `InitItem`, `GetIsCreated` and `SetIsCreated`, the script and
//!   never-to-run flags and `SetNeverRun`; and the unit's other short ones: the flag 0x10000's
//!   setter, the type data getters, the escort follow distance, the interrupt and reserve-target
//!   tests, `GetObjectTypeFromForm` and `FormMatchesPackageObjectType`.
//! - [`package_place`]: `TESPackage`'s place functions: the own, second and search locations' world
//!   space, cell, position, radius and reference for an actor, `ComputeInitialTarget`, the two "is
//!   the subject at the location" tests, `IsActorAtRefTarget`, `IsTargetAtLocation`,
//!   `IsTargetAtSecondLocation`, the follow target's search and its callback, the two radius
//!   functions, `IsTargetAnActor`, the missed packages' per-actor test and
//!   `CalculateProcedureType`.
//! - [`package_record`]: `TESPackage`'s record: its save (`PKDT` and its parts' chunks) and its
//!   reader.
//! - [`package_save`]: `TESPackage`'s save game functions: the save size, the old save and load,
//!   the step after a load, the form flags' hooks, the buffered save, load and init-load.
//! - [`package_target`]: `PackageTarget`'s unit: its getters and setters, constructor, assignment,
//!   copy and compare, its chunk, `InitItem`, and its old and buffered save, load and init-load.
//! - [`package_flags`]: a package's flag accessors (the unit after `TESPackage`'s): the getters and
//!   setters of the bits of its flags and behaviour flags, their copy from another package, and the
//!   package type's entry in the table at `0119bcb0`.
//! - [`caravan`]: the caravan forms (`run_0059a370`, `run_0059bd50`): `TESCaravanCard`'s
//!   constructor, destructor, deleting destructor and member passes, and `TESCaravanDeck`'s copy,
//!   compare and list handling.
//! - [`globals`]: `TESGlobal`'s unit (`run_005a6150`): the constructor, destructors, record reader
//!   and writer, copy and compare, editor id setter, the condition functions that read the
//!   player's lists, and the plain member reads.
//! - [`load_screen`]: the load screen type and recipe classes (`run_005a7110`, `run_005a7400`):
//!   their constructors, destructors, deleting destructors, record readers and writers, copy and
//!   compare, and the load screen data's word swap.
//! - [`media`]: the media classes (`run_00595310`, `run_005963d0`, `run_00599550`):
//!   `MediaLocationController`, `MediaSet` and `TESAmmoEffect` with their record functions, copy,
//!   compare and per-frame runs.
//!
//! Reached: each function stays registered at its exe address, so the translations' calls by
//! address and the vtable slots that hold them (`TESForm`'s vtable `0101c794` and the form classes
//! that keep its slots) reach the typed functions; between them the calls are typed calls. The
//! translations that called one of them as a plain Rust function (in `tesform.rs`,
//! `tesactorbasedata.rs`, `tesactorbase.rs`, `tesattributes.rs`, `run_004801e0.rs`, `tesaiform.rs`,
//! `run_0047f940.rs`, `tesobject.rs`, `packagelist.rs`, `run_0067ad20.rs`, `run_0067c330.rs`,
//! `run_0067ec40.rs`, `run_0067fcb0.rs`, `run_0044a880.rs`, `run_0044a170.rs`, `package.rs`,
//! `run_0067a1b0.rs`, `run_006730a0.rs` and `run_00673420.rs` themselves) call it by address now,
//! so the game reaches the typed function from there too.
//!
//! Native: the one-line bodies the exe calls (the form type, its flag tests, the byte swaps, the
//! files' and save buffers' fields, the components' accessors) are done in place, the leaves', the
//! C runtime's, dispatch's and the save family's functions are typed calls, and so are this unit's
//! own (see [`tesform`]'s module comment for the list).
//!
//! What stays as the exe has it: every call that does real work outside the typed families is a
//! call by address (the form map's removal and the form array's operations, the save/load game's
//! change tables, the files' list operations, the allocator, the logger that YUP and xNVSE may
//! replace, the one-byte components' setter that JIP LN may replace, the name key JohnnyGuitar NVSE
//! may replace); every virtual call is made through its slot, since the form classes override them.
//! The seams inside the unit run where they do, with the words the translation gives them: the
//! script extender's in the destructor (`00483669`), JohnnyGuitar NVSE's after `SetTemporary`'s
//! removal (`0048449a`) and at `GetFormDetailedString`'s name (`00486903`), JIP LN's G45 mask in the
//! flags' load (`00484e03`, under its fix bit) and its clone of a model with lights of its own in
//! `Clone3D` (`0050ef46`, while JIP LN is installed), and JIP LN's H16 combat controller size
//! in `CreatePackage` (`00670c30`, while JIP LN is installed). A seam is a check inside the
//! function, not a registration over it, so it costs the family nothing; no extender or fix row
//! registers over any of this family's addresses (`GetFormByEditorID`, which JohnnyGuitar NVSE
//! replaces, and `TESObject::IsMarker`, which JIP LN rewrites, stay out), so the family's calls
//! stay direct in play.
//! Plugins' load order and form ids are untouched: the ids, the files' order in a form's list and
//! the compile index are computed exactly as the translation computes them.
//!
//! Stage 1: the objects stay in guest memory where the game made them. The loading threads read and
//! write forms too, so the row is [`Threads::Both`], and the float maths is the exe's x87 maths under
//! the running thread's control word, as the translation does it: the calculated level's
//! multiply and divide, an item's desirability's add and the missed packages' hour step (`x87_mul`,
//! `x87_div`, `x87_add`), each result stored as the `f32` the exe stores; the karma loaded from an
//! integer exactly and read
//! back through the C runtime's typed `_ftol2`. A float becomes an integer through
//! `x87::fistp_chop` where the exe's `FISTP` runs under the truncating control word it sets (the
//! loaded quality, the armour's base rating, the statistics' fields). The components' weight and
//! quality are only moved (a getter's `ST0` stored as the `f32` the exe stores, a quality byte
//! widened exactly), and so are the AI form's copied settings and package query floats (through
//! the exe's `FLD`/`FSTP`, which quiets a signalling NaN); each module comment says how its own
//! floats are done.

use bgs_entry_point::handle_entry_point_words;
use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

use run_005e::{CreatureSound, CreatureSounds};

pub mod actionpoints;
pub mod actor_base;
pub mod actor_base_data;
pub mod actorcause;
pub mod actorvalue;
pub mod ai_form;
pub mod aiformulas;
pub mod animation;
pub mod attributes;
pub mod bgs_camera_shot;
pub mod bgs_clip_rounds_form;
pub mod bgs_constructible_object;
pub mod bgs_debris;
pub mod bgs_default_object_manager;
pub mod bgs_encounter_zone;
pub mod bgs_entry_point;
pub mod bgs_equip_type;
pub mod bgs_explosion;
pub mod bgs_head_part;
pub mod bgs_idle_collection;
pub mod bgs_idle_marker;
pub mod bgsacousticspace;
pub mod bgsaddonnode;
pub mod bgsammoform;
pub mod bgsbipedmodellist;
pub mod bgsbodypart;
pub mod bgsbodypartdata;
pub mod bgscamerapath;
pub mod bgscamerapathmanager;
pub mod caravan;
pub mod conditions;
pub mod container_item_extra;
pub mod debug_string;
pub mod decal_data;
pub mod fallout_shared;
pub mod globals;
pub mod load_screen;
pub mod media;
pub mod object;
pub mod package;
pub mod package_data;
pub mod package_flags;
pub mod package_list;
pub mod package_place;
pub mod package_record;
pub mod package_save;
pub mod package_target;
pub mod queued_maps;
pub mod run_005e;
pub mod schedule;
pub mod std_exceptions;
pub mod tesform;
pub mod unplaced_members;
pub mod word_vector;

/// This family's bit: what each `typed_call!` of it names. Id 45: past the families in main
/// (0-35) and the interface lane's 44 in progress.
pub const FAMILY: FamilyId = FamilyId::new(45);

/// `NV_TYPED=forms`. A plain native conversion proved by its differential tests, so on unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `forms:off`).
pub static FORMS: Family = Family {
    name: "forms",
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
        entry!(0x0048_3370, tesform::construct(u32) -> u32),
        entry!(0x0048_35e0, tesform::handler_loading_file(u32) -> u32),
        entry!(0x0048_3600, tesform::scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0048_3630, tesform::destructor(u32)),
        entry!(0x0048_3720, tesform::each_component_slot_0(u32)),
        entry!(0x0048_3870, tesform::each_component_slot_1(u32)),
        entry!(0x0048_39c0, tesform::form_by_id(u32) -> u32),
        entry!(0x0048_3a50, tesform::create_registries()),
        entry!(0x0048_3b80, tesform::destroy_registries()),
        entry!(0x0048_3c70, tesform::remove_from_data_structures(u32)),
        entry!(0x0048_3d20, tesform::save(u32, u32) -> bool),
        entry!(0x0048_3d70, tesform::compress_save_buffer()),
        entry!(0x0048_3fc0, tesform::write_to_file(u32, u32) -> u8),
        entry!(0x0048_4020, tesform::type_ranks_before(u32, u32) -> bool),
        entry!(0x0048_4150, tesform::goes_before_group(u32, u32) -> bool),
        entry!(0x0048_4490, tesform::set_temporary(u32)),
        entry!(0x0048_44f0, tesform::set_flag_1(u32, bool)),
        entry!(0x0048_4530, tesform::set_delete(u32, u8)),
        entry!(0x0048_4580, tesform::set_empty(u32, bool)),
        entry!(0x0048_4610, tesform::set_flag_2000(u32, bool)),
        entry!(0x0048_4650, tesform::set_flag_800000(u32, bool)),
        entry!(0x0048_46a0, tesform::set_destructible(u32, bool)),
        entry!(0x0048_46e0, tesform::set_flag_4000000(u32, bool)),
        entry!(0x0048_4730, tesform::set_listed_flag(u32, bool)),
        entry!(0x0048_4860, tesform::set_flag_400(u32, bool)),
        entry!(0x0048_48b0, tesform::set_flag_40(u32, bool)),
        entry!(0x0048_4900, tesform::set_flag_10000(u32, bool)),
        entry!(0x0048_4950, tesform::set_flag_20000(u32, bool)),
        entry!(0x0048_4990, tesform::set_flag_100000(u32, bool)),
        entry!(0x0048_49d0, tesform::set_flag_200(u32, bool)),
        entry!(0x0048_4a10, tesform::set_flag_40_again(u32, bool)),
        entry!(0x0048_4a70, tesform::set_fire_off(u32, bool)),
        entry!(0x0048_4ab0, tesform::set_flag_8(u32, bool)),
        entry!(0x0048_4af0, tesform::set_disabled(u32, bool)),
        entry!(0x0048_4b40, tesform::id_in_low_range(u32) -> bool),
        entry!(0x0048_4b60, tesform::add_change(u32, u32)),
        entry!(0x0048_4b90, tesform::force_change(u32, u32)),
        entry!(0x0048_4bc0, tesform::change_sibling(u32, u32)),
        entry!(0x0048_4bf0, tesform::flags_save_size(u32, u32) -> u16),
        entry!(0x0048_4c20, tesform::save_flags(u32, u32)),
        entry!(0x0048_4c50, tesform::load_game(u32, u32, u32)),
        entry!(0x0048_4ce0, tesform::save_game_data_old(u32, u32, u32)),
        entry!(0x0048_4d00, tesform::load_game_data_old(u32, u32, u32)),
        entry!(0x0048_4d20, tesform::save_numeric_id(u32, u32, u32)),
        entry!(0x0048_4d40, tesform::load_numeric_id(u32, u32, u32)),
        entry!(0x0048_4d60, tesform::write_flags(u32, u32)),
        entry!(0x0048_4da0, tesform::read_flags(u32, u32)),
        entry!(0x0048_4e40, tesform::has_low_id(u32) -> bool),
        entry!(0x0048_4e60, tesform::get_file(u32, i32) -> u32),
        entry!(0x0048_4ee0, tesform::get_owner_master(u32) -> u32),
        entry!(0x0048_4f50, tesform::set_file(u32, u32)),
        entry!(0x0048_5110, tesform::load_form(u32, u32)),
        entry!(0x0048_5130, tesform::copy(u32, u32)),
        entry!(0x0048_5170, tesform::compare(u32, u32) -> bool),
        entry!(0x0048_51b0, tesform::copy_all_components(u32, u32)),
        entry!(0x0048_5270, tesform::compare_all_components(u32, u32) -> u8),
        entry!(0x0048_5340, tesform::copy_from(u32, u32)),
        entry!(0x0048_53e0, tesform::differs_from(u32, u32) -> bool),
        entry!(0x0048_54e0, tesform::is_own_top_group(u32, u32, u32, u32) -> bool),
        entry!(0x0048_5530, tesform::fill_top_group(u32, u32, u32)),
        entry!(0x0048_55a0, tesform::start_form(u32)),
        entry!(0x0048_5680, tesform::close_form(u32)),
        entry!(0x0048_56d0, tesform::add_chunk(u32)),
        entry!(0x0048_56f0, tesform::add_chunk_array(u32, u32, u32)),
        entry!(0x0048_5710, tesform::add_chunk_array_words(u32, u32, u32)),
        entry!(0x0048_5730, tesform::add_chunk_array_halves(u32, u32, u32)),
        entry!(0x0048_5750, tesform::add_chunk_array32(u32, u32, u32)),
        entry!(0x0048_5820, tesform::add_chunk_array16(u32, u32, u32)),
        entry!(0x0048_58f0, tesform::add_chunk_byte(u32, u32)),
        entry!(0x0048_5910, tesform::add_chunk_word(u32, u32)),
        entry!(0x0048_5950, tesform::add_chunk_half(u32, u32)),
        entry!(0x0048_5990, tesform::add_chunk_data(u32, u32, u32)),
        entry!(0x0048_5a70, tesform::grow_chunk(u32, u32, u16) -> bool),
        entry!(0x0048_5b30, tesform::free_form_buffer(u32)),
        entry!(0x0048_5b60, tesform::packed_id(u32) -> u32),
        entry!(0x0048_5bc0, tesform::low_id(u32) -> u32),
        entry!(0x0048_5be0, tesform::same_low_id(u32, u32) -> bool),
        entry!(0x0048_5c10, tesform::set_form_id(u32, u32, bool)),
        entry!(0x0048_5d50, tesform::add_compile_index(u32, u32)),
        entry!(0x0048_5e00, tesform::save_data(u32)),
        entry!(0x0048_5e20, tesform::save_data_chunk(u32, u32, u32)),
        entry!(0x0048_61f0, tesform::load_data(u32, u32, u32, u16)),
        entry!(0x0048_65f0, tesform::smaller_half(u16, u16) -> u16),
        entry!(0x0048_6620, tesform::components_data_size(u32) -> u32),
        entry!(0x0048_67a0, tesform::copy_form(u32, u32, u32) -> u32),
        entry!(0x0048_6890, tesform::form_type_from_string(u32) -> u32),
        entry!(0x0048_68f0, tesform::detailed_string(u32, u32)),
        entry!(0x0048_6930, tesform::form_map_construct(u32, u32) -> u32),
        entry!(0x0048_6960, tesform::form_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0048_6990, tesform::map_base_construct(u32, u32) -> u32),
        entry!(0x0048_6a00, tesform::form_map_destructor(u32)),
        entry!(0x0048_6c00, tesform::map_base_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0048_6c30, tesform::string_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0048_6c60, tesform::string_map_destructor(u32)),
        entry!(0x0048_6e50, tesform::char_key_map_base_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0048_6e80, tesform::char_key_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0048_6eb0, tesform::string_template_map_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0047_c700, actor_base_data::construct(u32) -> u32),
        entry!(0x0047_c770, actor_base_data::no_vats_melee(u32) -> bool),
        entry!(0x0047_c790, actor_base_data::allow_pc_dialogue(u32) -> bool),
        entry!(0x0047_c7b0, actor_base_data::allow_pick_pocket(u32) -> bool),
        entry!(0x0047_c7d0, actor_base_data::is_ghost(u32) -> bool),
        entry!(0x0047_c7f0, actor_base_data::invulnerable(u32) -> bool),
        entry!(0x0047_c810, actor_base_data::cant_open_doors(u32) -> bool),
        entry!(0x0047_c830, actor_base_data::auto_calc_service_flags(u32) -> bool),
        entry!(0x0047_c860, actor_base_data::karma(u32) -> f32),
        entry!(0x0047_c880, actor_base_data::destructor(u32)),
        entry!(0x0047_c8e0, actor_base_data::initialize_data_component(u32)),
        entry!(0x0047_c9b0, actor_base_data::clear_data_component(u32)),
        entry!(0x0047_c9d0, actor_base_data::clear_faction_list(u32)),
        entry!(0x0047_ca20, actor_base_data::copy_faction_list(u32, u32)),
        entry!(0x0047_cac0, actor_base_data::save(u32)),
        entry!(0x0047_cb90, actor_base_data::swap_data(u32)),
        entry!(0x0047_cca0, actor_base_data::template_use_flag_15(u32) -> bool),
        entry!(0x0047_ccc0, actor_base_data::set_template_use_flag_15(u32, u8)),
        entry!(0x0047_cce0, actor_base_data::set_template_use_flag(u32, i32, u8)),
        entry!(0x0047_cd40, actor_base_data::template_use_flag(u32, i32) -> bool),
        entry!(0x0047_cd90, actor_base_data::set_template_use_flags(u32, u16)),
        entry!(0x0047_cdb0, actor_base_data::has_actor_template_again(u32) -> bool),
        entry!(0x0047_cdd0, actor_base_data::has_actor_template(u32) -> bool),
        entry!(0x0047_ce10, actor_base_data::apply_template(u32, u32)),
        entry!(0x0047_d0b0, actor_base_data::path_manager_instance() -> u32),
        entry!(0x0047_d130, actor_base_data::create_template_actor_base(u32, u32) -> u32),
        entry!(0x0047_d1a0, actor_base_data::template_chain_mask(u32, u32) -> u32),
        entry!(0x0047_d220, actor_base_data::copy_component(u32, u32)),
        entry!(0x0047_d370, actor_base_data::level(u32) -> u16),
        entry!(0x0047_d390, actor_base_data::calc_level_min(u32) -> u16),
        entry!(0x0047_d3b0, actor_base_data::calc_level_max(u32) -> u16),
        entry!(0x0047_d3d0, actor_base_data::base_disposition(u32) -> u16),
        entry!(0x0047_d3f0, actor_base_data::bartergold(u32) -> u16),
        entry!(0x0047_d410, actor_base_data::compare_component(u32, u32) -> bool),
        entry!(0x0047_d680, actor_base_data::faction_rank(u32, u32, u8) -> i32),
        entry!(0x0047_d720, actor_base_data::faction_flag_8(u32) -> bool),
        entry!(0x0047_d740, actor_base_data::in_evil_factions_only(u32) -> bool),
        entry!(0x0047_d7c0, actor_base_data::faction_flag_2(u32) -> bool),
        entry!(0x0047_d7e0, actor_base_data::faction_flag_4(u32) -> bool),
        entry!(0x0047_d800, actor_base_data::set_faction_rank(u32, u32, i8)),
        entry!(0x0047_d8b0, actor_base_data::init_item(u32, u32)),
        entry!(0x0047_dd30, actor_base_data::set_base_flags(u32, u32)),
        entry!(0x0047_dd50, actor_base_data::set_flag_bit(u32, u32, u8, u8)),
        entry!(0x0047_de40, actor_base_data::set_calc_level_min(u32, u16)),
        entry!(0x0047_de70, actor_base_data::set_calc_level_max(u32, u16)),
        entry!(0x0047_dea0, actor_base_data::set_base_disposition(u32, u16)),
        entry!(0x0047_ded0, actor_base_data::calculated_level(u32) -> u16),
        entry!(0x0047_dfe0, actor_base_data::set_level(u32, u16)),
        entry!(0x0047_e010, actor_base_data::set_fatigue(u32, u16)),
        entry!(0x0047_e040, actor_base_data::alignment_for_karma(f32) -> i32),
        entry!(0x0047_e0e0, actor_base_data::karmic_title(u32) -> u32),
        entry!(0x0047_e1c0, actor_base_data::set_karma(u32, f32)),
        entry!(0x0047_e240, actor_base_data::set_bartergold(u32, u16)),
        entry!(0x0047_e270, actor_base_data::set_speed_mult(u32, u16)),
        entry!(0x0047_e2a0, actor_base_data::mark_changed(u32, u32)),
        entry!(0x0047_e2f0, actor_base_data::mark_unchanged(u32, u32)),
        entry!(0x0047_e340, actor_base_data::set_change_flags(u32, u32)),
        entry!(0x0047_e360, actor_base_data::clear_change_flags(u32, u32)),
        entry!(0x0047_e380, actor_base_data::save_size(u32, u32) -> u16),
        entry!(0x0047_e4a0, actor_base_data::save_game(u32, u32)),
        entry!(0x0047_e6f0, actor_base_data::load_game(u32, u32, u32)),
        entry!(0x004a_8ae0, actor_base_data::fatigue(u32) -> u16),
        entry!(0x0047_ffc0, attributes::initialize_data_component(u32)),
        entry!(0x0048_0000, attributes::copy_component(u32, u32)),
        entry!(0x0048_0070, attributes::compare_component(u32, u32) -> bool),
        entry!(0x0048_0100, attributes::save_data(u32, u32) -> u32),
        entry!(0x0048_0130, attributes::load_data(u32, u32) -> u32),
        entry!(0x0048_0160, attributes::attribute(u32, u32) -> u32),
        entry!(0x0048_0180, attributes::set_attribute_value(u32, u32, u8, u8)),
        entry!(0x0048_01e0, attributes::save_size(u32, u32) -> u16),
        entry!(0x0048_0210, attributes::save_game(u32, u32)),
        entry!(0x0048_0240, attributes::load_game(u32, u32, u32)),
        entry!(0x0048_0270, attributes::save_to_buffer(u32, u32)),
        entry!(0x0048_02b0, attributes::load_from_buffer(u32, u32)),
        entry!(0x0048_02f0, attributes::construct_biped_model_form(u32) -> u32),
        entry!(0x0048_03e0, attributes::construct_model_rdt_at(u32) -> u32),
        entry!(0x0048_0400, attributes::destruct_biped_model_form(u32)),
        entry!(0x0056_5210, actor_base::set_starts_dead(u32, u8)),
        entry!(0x005f_0b00, actor_base::get_health(u32) -> u32),
        entry!(0x005f_0b30, actor_base::set_health(u32, u32)),
        entry!(0x005f_0b50, actor_base::creature_flag_10_or_1(u32) -> bool),
        entry!(0x005f_0ba0, actor_base::creature_flags_allow(u32) -> bool),
        entry!(0x005f_0bf0, actor_base::creature_flag_40_or_1(u32) -> bool),
        entry!(0x005f_0c40, actor_base::creature_flag_20(u32) -> bool),
        entry!(0x005f_0c80, actor_base::is_immobile(u32) -> bool),
        entry!(0x005f_0cc0, actor_base::get_sex(u32) -> i32),
        entry!(0x005f_0d00, actor_base::npc_flag_10(u32) -> bool),
        entry!(0x005f_0d30, actor_base::set_npc_flag_10(u32, u8)),
        entry!(0x005f_0d60, actor_base::get_desirability(u32, u32) -> f32),
        entry!(0x005f_0f50, actor_base::starts_dead(u32) -> bool),
        entry!(0x005f_0f80, actor_base::player_or_default_value(u32) -> u32),
        entry!(0x005f_0fb0, actor_base::get_actor_value(u32, u32) -> u32),
        entry!(0x005f_11f0, actor_base::attribute_5(u32) -> u32),
        entry!(0x005f_1210, actor_base::attribute_6(u32) -> u32),
        entry!(0x005f_1230, actor_base::attribute_7(u32) -> u32),
        entry!(0x005f_1250, actor_base::attribute_8(u32) -> u32),
        entry!(0x005f_1270, actor_base::attribute_9(u32) -> u32),
        entry!(0x005f_1290, actor_base::attribute_a(u32) -> u32),
        entry!(0x005f_12b0, actor_base::attribute_b(u32) -> u32),
        entry!(0x005f_12d0, actor_base::set_actor_value(u32, u32, u32)),
        entry!(0x005f_14b0, actor_base::set_attribute_5(u32, u8)),
        entry!(0x005f_14d0, actor_base::set_attribute_6(u32, u8)),
        entry!(0x005f_14f0, actor_base::set_attribute_7(u32, u8)),
        entry!(0x005f_1510, actor_base::set_attribute_8(u32, u8)),
        entry!(0x005f_1530, actor_base::set_attribute_9(u32, u8)),
        entry!(0x005f_1550, actor_base::set_attribute_a(u32, u8)),
        entry!(0x005f_1570, actor_base::set_attribute_b(u32, u8)),
        entry!(0x005f_1590, actor_base::should_run_init_default_worn(u32, u32) -> bool),
        entry!(0x005f_1630, actor_base::add_change(u32, u32)),
        entry!(0x005f_1690, actor_base::remove_change(u32, u32)),
        entry!(0x005f_16f0, actor_base::save_size(u32, u32) -> u16),
        entry!(0x005f_18c0, actor_base::save_game(u32, u32)),
        entry!(0x005f_1b30, actor_base::load_game(u32, u32, u32)),
        entry!(0x005f_1f30, actor_base::save_to_buffer(u32, u32)),
        entry!(0x005f_1fd0, actor_base::load_from_buffer(u32, u32)),
        entry!(0x005f_20a0, actor_base::reset_3d(u32, u8)),
        entry!(0x005f_2150, actor_base::construct_reset_3d_iterator(u32) -> u32),
        entry!(0x005f_2170, actor_base::reset_3d_operate(u32, u32)),
        entry!(0x0047_ede0, ai_form::clear_data_component(u32)),
        entry!(0x0047_ee00, ai_form::set_aggression(u32, u8, u8)),
        entry!(0x0047_eed0, ai_form::set_confidence(u32, u8, u8)),
        entry!(0x0047_ef00, ai_form::set_energy(u32, u8, u8)),
        entry!(0x0047_ef50, ai_form::set_responsibility(u32, u8, u8)),
        entry!(0x0047_f060, ai_form::is_skill(i32) -> bool),
        entry!(0x0047_ee30, ai_form::assistance(u32) -> u8),
        entry!(0x0047_ef30, ai_form::responsibility(u32) -> u8),
        entry!(0x0047_f790, ai_form::mark_changed(u32, u32)),
        entry!(0x0047_ee50, ai_form::set_assistance(u32, u8)),
        entry!(0x0047_ee70, ai_form::set_aggro_radius_flag(u32, u8)),
        entry!(0x0047_ee90, ai_form::set_aggro_radius(u32, u32)),
        entry!(0x0047_ef80, ai_form::set_mood(u32, u8)),
        entry!(0x0047_efb0, ai_form::set_service_flags(u32, u32, u8)),
        entry!(0x0047_f000, ai_form::training_skill(u32) -> u32),
        entry!(0x0047_f020, ai_form::set_training_skill(u32, u32)),
        entry!(0x0047_f090, ai_form::set_training_level(u32, u8)),
        entry!(0x0047_ed10, ai_form::initialize_data_component(u32)),
        entry!(0x0047_ec40, ai_form::construct(u32) -> u32),
        entry!(0x0047_ecb0, ai_form::destruct(u32)),
        entry!(0x0047_f0b0, ai_form::load_data(u32, u32)),
        entry!(0x0047_f1e0, ai_form::copy_ai_data(u32, u32)),
        entry!(0x0047_f2d0, ai_form::copy_packages(u32, u32)),
        entry!(0x0047_f190, ai_form::copy_component(u32, u32)),
        entry!(0x0047_f500, ai_form::add_package(u32, u32)),
        entry!(0x0047_f4c0, ai_form::init_item(u32, u32)),
        entry!(0x0047_f520, ai_form::current_package(u32) -> u32),
        entry!(0x0047_f590, ai_form::missed_packages(u32, u32, f32, f32)),
        entry!(0x0047_eeb0, ai_form::copied_setting(u8) -> f32),
        entry!(0x0047_efe0, ai_form::has_service(u32, u32) -> bool),
        entry!(0x0047_f300, ai_form::compare_component(u32, u32) -> bool),
        entry!(0x0047_f600, ai_form::sells_buys_item(u32, u32) -> bool),
        entry!(0x0047_f7e0, ai_form::save_size(u32, u32) -> u16),
        entry!(0x0047_f840, ai_form::save_game(u32, u32)),
        entry!(0x0047_f8c0, ai_form::load_game(u32, u32, u32)),
        entry!(0x0047_f940, ai_form::save_to_buffer(u32, u32)),
        entry!(0x0047_f980, ai_form::load_from_buffer(u32, u32)),
        entry!(0x0047_f9c0, animation::construct(u32) -> u32),
        entry!(0x0047_f9f0, animation::destruct(u32)),
        entry!(0x0047_fa50, animation::clear_data_component(u32)),
        entry!(0x0047_faa0, animation::load_names(u32, u32, u32)),
        entry!(0x0047_fb50, animation::copy_component(u32, u32)),
        entry!(0x0047_fbd0, animation::compare_component(u32, u32) -> bool),
        entry!(0x0047_fcb0, animation::has_name(u32, u32) -> bool),
        entry!(0x0047_fd20, animation::add_name(u32, u32)),
        entry!(0x0044_a4c0, debug_string::construct_from_text(u32, u32) -> u32),
        entry!(0x0044_a500, debug_string::copy_construct(u32, u32) -> u32),
        entry!(0x0044_a540, debug_string::destruct(u32) -> u32),
        entry!(0x0044_a560, debug_string::c_str(u32) -> u32),
        entry!(0x0044_a580, debug_string::assign_range(u32, u32, u32, u32) -> u32),
        entry!(0x0044_a640, debug_string::assign_text(u32, u32) -> u32),
        entry!(0x0044_a670, debug_string::text_length(u32) -> u32),
        entry!(0x0044_a690, debug_string::erase(u32, u32, u32) -> u32),
        entry!(0x0044_a730, debug_string::tidy(u32, bool, u32) -> u32),
        entry!(0x0044_a7b0, debug_string::construct_proxy(u32, u32) -> u32),
        entry!(0x0044_a7d0, debug_string::construct_proxy_from(u32, u32) -> u32),
        entry!(0x0044_a7f0, debug_string::assign_chars(u32, u32, u32) -> u32),
        entry!(0x0044_a880, debug_string::end_string_at(u32, u32) -> u32),
        entry!(0x0044_a8c0, debug_string::assign_char(u32, u32) -> u32),
        entry!(0x0044_a8d0, debug_string::grow_storage(u32, u32, bool) -> bool),
        entry!(0x0044_a970, debug_string::string_characters(u32) -> u32),
        entry!(0x0044_a9d0, debug_string::string_max_size(u32) -> u32),
        entry!(0x0044_aa10, debug_string::copy_to_new_storage(u32, u32, u32) -> u32),
        entry!(0x0044_ab90, debug_string::string_holds(u32, u32) -> bool),
        entry!(0x0044_a2e0, std_exceptions::length_error_construct(u32, u32) -> u32),
        entry!(0x0044_a310, std_exceptions::logic_error_construct(u32, u32) -> u32),
        entry!(0x0044_a380, std_exceptions::logic_error_what(u32) -> u32),
        entry!(0x0044_a3a0, std_exceptions::logic_error_deleting_destructor(u32, u32) -> u32),
        entry!(0x0044_a3d0, std_exceptions::logic_error_destruct(u32)),
        entry!(0x0044_a400, std_exceptions::length_error_destruct(u32)),
        entry!(0x0044_a420, std_exceptions::length_error_deleting_destructor(u32, u32) -> u32),
        entry!(0x0044_a450, std_exceptions::logic_error_copy(u32, u32) -> u32),
        entry!(0x0044_a9a0, std_exceptions::length_error_copy(u32, u32) -> u32),
        entry!(0x0044_dd10, std_exceptions::bad_alloc_copy(u32, u32) -> u32),
        entry!(0x0044_9fd0, word_vector::word_vector_construct(u32) -> u32),
        entry!(0x0044_a040, word_vector::word_vector_destruct(u32)),
        entry!(0x0044_a0a0, word_vector::word_vector_clear(u32) -> u32),
        entry!(0x0044_a170, word_vector::word_vector_begin(u32, u32) -> u32),
        entry!(0x0044_a1a0, word_vector::word_vector_erase(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0044_a240, word_vector::word_vector_buy(u32, u32) -> bool),
        entry!(0x0044_a2c0, word_vector::word_vector_max_size(u32) -> u32),
        entry!(0x0044_abd0, word_vector::word_allocator_allocate(u32, u32) -> u32),
        entry!(0x0044_abf0, word_vector::word_allocator_max_size(u32) -> u32),
        entry!(0x0044_ac20, word_vector::copy_one_word(u32, u32)),
        entry!(0x0044_d8c0, queued_maps::queued_reference_map_delete(u32, u32) -> u32),
        entry!(0x0044_d980, queued_maps::anim_idle_map_delete(u32, u32) -> u32),
        entry!(0x0044_da40, queued_maps::replacement_kf_list_map_delete(u32, u32) -> u32),
        entry!(0x0044_db00, queued_maps::helmet_map_delete(u32, u32) -> u32),
        entry!(0x0044_dbc0, queued_maps::model_map_delete(u32, u32) -> u32),
        entry!(0x0044_dbf0, queued_maps::kf_model_map_delete(u32, u32) -> u32),
        entry!(0x0044_dc20, queued_maps::texture_map_delete(u32, u32) -> u32),
        entry!(0x0044_dce0, queued_maps::loaded_file_map_delete(u32, u32) -> u32),
        entry!(0x0044_dd60, queued_maps::release_task(u32)),
        entry!(0x0044_de20, queued_maps::iterator_flag_set(u32) -> bool),
        entry!(0x0050_e820, object::bound_object_construct(u32) -> u32),
        entry!(0x0050_e8b0, object::copy_box_point(u32, u32) -> u32),
        entry!(0x0050_e8f0, object::default_bound() -> u32),
        entry!(0x0050_e960, object::set_point(u32, u32, u32, u32) -> u32),
        entry!(0x0050_e990, object::bound_object_deleting_destructor(u32, u32) -> u32),
        entry!(0x0050_e9c0, object::bound_data_construct(u32) -> u32),
        entry!(0x0050_e9f0, object::bound_object_destruct(u32)),
        entry!(0x0050_ea10, object::points_difference(u32, u32)),
        entry!(0x0050_ea50, object::points_sum(u32, u32)),
        entry!(0x0050_ea90, object::bound_extra_data_name() -> u32),
        entry!(0x0050_eaa0, object::copy_bound(u32, u32) -> u32),
        entry!(0x0050_ead0, object::bound_min_as_floats(u32, u32) -> u32),
        entry!(0x0050_eb30, object::point_x(u32) -> f32),
        entry!(0x0050_eb50, object::point_y(u32) -> f32),
        entry!(0x0050_eb70, object::point_z(u32) -> f32),
        entry!(0x0050_eb90, object::bound_max_as_floats(u32, u32) -> u32),
        entry!(0x0050_ebf0, object::bound_size(u32) -> f32),
        entry!(0x0050_ec30, object::point_difference(u32, u32, u32) -> u32),
        entry!(0x0050_ec80, object::point_length(u32) -> f64),
        entry!(0x0050_ece0, object::save_bound(u32)),
        entry!(0x0050_ed30, object::swap_bound(u32)),
        entry!(0x0050_edd0, object::load_bound(u32, u32)),
        entry!(0x0050_ee20, object::clone_3d_unflagged(u32, u32) -> u32),
        entry!(0x0050_ee50, object::bound_object_clone_3d(u32, u32, u8) -> u32),
        entry!(0x0050_f5a0, object::clear_parent_list(u32)),
        entry!(0x0050_f5c0, object::clone_controller_word() -> u32),
        entry!(0x0050_f5d0, object::model_path_slot(u32) -> u32),
        entry!(0x0050_f600, object::register_model(u32, u32) -> bool),
        entry!(0x0050_f670, object::cast_and_call(u32, u32, u32, u8, u32, u32) -> bool),
        entry!(0x0050_f6e0, object::file_finder() -> u32),
        entry!(0x0050_f6f0, object::bound_anim_object_construct(u32) -> u32),
        entry!(0x0050_f710, object::bound_anim_object_deleting_destructor(u32, u32) -> u32),
        entry!(0x0050_f740, object::bound_anim_object_destruct(u32)),
        entry!(0x0050_f760, object::register_model_again(u32, u32) -> bool),
        entry!(0x0050_f780, object::forward_to_empty(u32, u32, u8)),
        entry!(0x0050_f7a0, object::bound_tree_object_construct(u32) -> u32),
        entry!(0x0050_f7c0, object::bound_tree_object_deleting_destructor(u32, u32) -> u32),
        entry!(0x0050_f7f0, object::bound_tree_object_destruct(u32)),
        entry!(0x0050_f810, object::type_25_result(u32, u32, u32) -> u32),
        entry!(0x0050_f8c0, object::object_construct(u32) -> u32),
        entry!(0x0050_f900, object::object_deleting_destructor(u32, u32) -> u32),
        entry!(0x0050_f930, object::object_destruct(u32)),
        entry!(0x0050_f9a0, object::set_previous(u32, u32)),
        entry!(0x0050_f9c0, object::set_word_20(u32, u32)),
        entry!(0x0050_fb90, object::is_named_type_20(u32) -> bool),
        entry!(0x0050_fbe0, object::zero(u32, u32, u32) -> u32),
        entry!(0x0050_fbf0, object::register_form_model(u32, u32)),
        entry!(0x0050_fd90, object::model_path(u32, u32) -> u32),
        entry!(0x0050_fdf0, object::scaled_model_file_name(u32, u32, u32)),
        entry!(0x0067_e3a0, package_list::destruct(u32)),
        entry!(0x0067_e400, package_list::free(u32)),
        entry!(0x0067_e420, package_list::add_tail(u32, u32)),
        entry!(0x0067_e440, package_list::copy(u32, u32)),
        entry!(0x0067_e4a0, package_list::lists_differ(u32, u32) -> bool),
        entry!(0x0067_e560, package_list::init_item(u32, u32)),
        entry!(0x0067_e700, package_list::in_schedule_window(i32, i32, f32) -> bool),
        entry!(0x0067_e780, package_list::find_current_package(u32, u32) -> u32),
        entry!(0x0067_ec40, package_list::missed_packages(u32, u32, u32, u32, f32)),
        entry!(0x0067_efd0, package_list::is_missable(u32) -> bool),
        entry!(0x0067_8a80, schedule::compare(u32, u32) -> i32),
        entry!(0x0067_8cc0, schedule::day_of_week(u32) -> i8),
        entry!(0x0067_8ce0, schedule::date(u32) -> u8),
        entry!(0x0067_fcb0, schedule::construct(u32) -> u32),
        entry!(0x0067_fcf0, schedule::assign(u32, u32) -> u32),
        entry!(0x0067_fd40, schedule::set_from(u32, u32)),
        entry!(0x0067_fdb0, schedule::set_day_of_week(u32, u8)),
        entry!(0x0067_fdd0, schedule::set_date(u32, u8)),
        entry!(0x0067_fdf0, schedule::set_hour(u32, u8)),
        entry!(0x0067_fe10, schedule::differs(u32, u32) -> bool),
        entry!(0x0067_fec0, schedule::save(u32)),
        entry!(0x0067_ff10, schedule::swap_three_words(u32)),
        entry!(0x0067_ad20, package_data::construct(u32) -> u32),
        entry!(0x0067_ad40, package_data::scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0067_ad70, package_data::destruct(u32)),
        entry!(0x0067_b050, package_data::dialogue_load_game(u32, u32)),
        entry!(0x0067_b100, package_data::dialogue_swap_endian(u32)),
        entry!(0x0067_b170, package_data::dialogue_construct(u32) -> u32),
        entry!(0x0067_b950, package_data::eat_construct(u32) -> u32),
        entry!(0x0067_bbf0, package_data::escort_construct(u32) -> u32),
        entry!(0x0067_bfd0, package_data::follow_construct(u32) -> u32),
        entry!(0x0067_c330, package_data::patrol_load_game(u32, u32)),
        entry!(0x0067_c3f0, package_data::patrol_construct(u32) -> u32),
        entry!(0x0067_c420, package_data::patrol_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0067_c450, package_data::patrol_construct_from(u32, u32) -> u32),
        entry!(0x0067_c490, package_data::patrol_destruct(u32)),
        entry!(0x0067_c770, package_data::use_item_construct(u32) -> u32),
        entry!(0x0067_ca10, package_data::use_weapon_swap_endian(u32)),
        entry!(0x0067_da20, package_data::clear_word_4(u32, u32)),
        entry!(0x0067_da40, package_data::event_action_construct(u32) -> u32),
        entry!(0x0067_da80, package_data::event_action_clear(u32)),
        entry!(0x0067_dad0, package_data::event_action_copy(u32, u32)),
        entry!(0x0067_eff0, package_data::location_swap_endian(u32)),
        entry!(0x0068_0890, conditions::construct(u32) -> u32),
        entry!(0x0068_08b0, conditions::destruct(u32)),
        entry!(0x0068_0fe0, conditions::clear(u32)),
        entry!(0x0068_1050, conditions::compare_values(u32, f32, f32) -> bool),
        entry!(0x0068_2320, conditions::parameter_takes_target(u32, u32) -> bool),
        entry!(0x0068_1110, conditions::swap_function_data(u32)),
        entry!(0x0067_07c0, package::construct(u32) -> u32),
        entry!(0x0067_09d0, package::reset(u32)),
        entry!(0x0067_0b90, package::create_package(i32) -> u32),
        entry!(0x0067_0ed0, package::pack_flag_40(u32) -> bool),
        entry!(0x0067_0ef0, package::pack_flag_10(u32) -> bool),
        entry!(0x0067_0f10, package::pack_flag_80(u32) -> bool),
        entry!(0x0067_0f40, package::pack_flag_20(u32) -> bool),
        entry!(0x0067_0f60, package::pack_flag_100(u32) -> bool),
        entry!(0x0067_0f90, package::once_per_day(u32) -> bool),
        entry!(0x0067_0fc0, package::set_pack_type(u32, i32)),
        entry!(0x0067_1a20, package::set_pack_flag_800000(u32, u8)),
        entry!(0x0067_1a70, package::set_specific_flag_40(u32, u8)),
        entry!(0x0067_1ad0, package::set_specific_flag_1_clear(u32, u8)),
        entry!(0x0067_1b30, package::set_specific_flag_2_clear(u32, u8)),
        entry!(0x0067_1b90, package::set_specific_flag_4_clear(u32, u8)),
        entry!(0x0067_1bf0, package::set_specific_flag_8_clear(u32, u8)),
        entry!(0x0067_1c50, package::set_specific_flag_10_clear(u32, u8)),
        entry!(0x0067_1cb0, package::set_specific_flag_20_clear(u32, u8)),
        entry!(0x0067_1d30, package::set_location(u32, u32)),
        entry!(0x0067_1e10, package::set_second_location(u32, u32)),
        entry!(0x0067_2710, package::dialogue_say_to(u32) -> u8),
        entry!(0x0067_2760, package::dialogue_topic(u32) -> u32),
        entry!(0x0067_27b0, package::dialogue_do_not_control_target(u32) -> u8),
        entry!(0x0067_2800, package::dialogue_no_headtrack(u32) -> u8),
        entry!(0x0067_2850, package::dialogue_fov(u32) -> f32),
        entry!(0x0067_28a0, package::acquire_radius(u32, u32, u32) -> bool),
        entry!(0x0067_2930, package::initial_target_count(u32) -> i32),
        entry!(0x0067_29d0, package::set_dialogue_topic(u32, u32)),
        entry!(0x0067_2aa0, package::set_dialogue_do_not_control_target(u32, u8)),
        entry!(0x0067_2b70, package::set_dialogue_no_headtrack(u32, u8)),
        entry!(0x0067_2c40, package::set_dialogue_fov(u32, f32)),
        entry!(0x0067_2d10, package::use_weapon_data(u32) -> u32),
        entry!(0x0067_2dd0, package::second_location(u32) -> u32),
        entry!(0x0067_2f20, package::search_location(u32) -> u32),
        entry!(0x0067_2fc0, package::set_target(u32, u32)),
        entry!(0x0067_30a0, package::set_idle_collection(u32, u32)),
        entry!(0x0067_3180, package::set_schedule(u32, u32)),
        entry!(0x0067_3200, package::set_conditions(u32, u32)),
        entry!(0x0067_3290, package::copy(u32, u32)),
        entry!(0x0067_3420, package::compare(u32, u32) -> bool),
        entry!(0x0067_37a0, package::linked_reference_allows(u32, u32) -> bool),
        entry!(0x0067_3890, package::specific_flag_40(u32) -> bool),
        entry!(0x0067_38b0, package_record::save(u32)),
        entry!(0x0067_3a40, package_record::load(u32, u32) -> bool),
        entry!(0x0067_4d20, package::specific_flag_2(u32) -> bool),
        entry!(0x0067_4d40, package::is_created(u32) -> bool),
        entry!(0x0067_4d70, package::set_is_created(u32, u8)),
        entry!(0x0067_4930, package::init_item(u32)),
        entry!(0x0067_4dd0, package::is_script_package(u32) -> bool),
        entry!(0x0067_4e00, package::set_script_package(u32, u8)),
        entry!(0x0067_4e40, package::is_never_to_run(u32) -> bool),
        entry!(0x0067_4e70, package::set_never_run(u32, u32, u8)),
        entry!(0x0067_acf0, package::type_9_data_construct(u32) -> u32),
        entry!(0x0067_4f30, package::set_pack_flag_10000(u32, u8)),
        entry!(0x0067_58f0, package::use_weapon_data_held(u32) -> u32),
        entry!(0x0067_5920, package::patrol_data(u32) -> u32),
        entry!(0x0067_5950, package::follow_data(u32) -> u32),
        entry!(0x0067_5980, package::type_e_data(u32) -> u32),
        entry!(0x0067_59b0, package::escort_data(u32) -> u32),
        entry!(0x0067_84c0, package::escort_follow_distance(u32) -> u32),
        entry!(0x0067_8610, package::is_interrupt_package(u32) -> bool),
        entry!(0x0067_8d00, package::should_reserve_target(u32) -> bool),
        entry!(0x0067_9ba0, package::object_type_from_form(u32) -> i32),
        entry!(0x0067_9e00, package::form_matches_object_type(u32, i32) -> bool),
        entry!(0x0067_4fd0, package_place::second_location_world(u32, u32) -> u32),
        entry!(0x0067_51a0, package_place::second_location_cell(u32, u32) -> u32),
        entry!(0x0067_5360, package_place::second_location_coord(u32, u32, u32) -> u32),
        entry!(0x0067_5670, package_place::second_location_radius(u32) -> u32),
        entry!(0x0067_56a0, package_place::second_location_reference(u32, u32) -> u32),
        entry!(0x0067_57e0, package_place::search_location_cell(u32, u32) -> u32),
        entry!(0x0067_5830, package_place::search_location_coord(u32, u32, u32) -> u32),
        entry!(0x0067_58a0, package_place::search_location_radius(u32, u32) -> i32),
        entry!(0x0067_59e0, package_place::compute_initial_target(u32, u32) -> u32),
        entry!(0x0067_5a50, package_place::location_world(u32, u32) -> u32),
        entry!(0x0067_5c20, package_place::location_cell(u32, u32) -> u32),
        entry!(0x0067_5de0, package_place::location_coord(u32, u32, u32) -> u32),
        entry!(0x0067_6140, package_place::location_reference(u32, u32) -> u32),
        entry!(0x0067_6280, package_place::location_radius_for(u32, u32) -> i32),
        entry!(0x0067_6390, package_place::subject_at_second_location(u32, u32, u32, u8, f32, u8) -> bool),
        entry!(0x0067_68d0, package_place::subject_at_location(u32, u32, u8, f32, u8) -> bool),
        entry!(0x0067_6e40, package_place::actor_at_ref_target(u32, u32, i32) -> bool),
        entry!(0x0067_73a0, package_place::target_at_location(u32, u32, i32) -> bool),
        entry!(0x0067_7570, package_place::target_at_second_location(u32, u32, f32) -> bool),
        entry!(0x0067_80e0, package_place::follow_target(u32, u32, u8) -> u32),
        entry!(0x0067_84f0, package_place::follow_candidate(u32, u32) -> bool),
        entry!(0x0067_8670, package_place::radius_actor_to_location(u32, u32, u8) -> f32),
        entry!(0x0067_87e0, package_place::radius_actor_to_ref_target(u32, u32, u8) -> f32),
        entry!(0x0067_8ec0, package_place::target_is_actor(u32, u32) -> bool),
        entry!(0x0067_7760, package_place::actor_process_allows(u32, u32) -> u8),
        entry!(0x0067_77b0, package_place::calculate_procedure_type(u32, u32)),
        entry!(0x0067_8d40, schedule::day_fits(u32, u8) -> bool),
        entry!(0x0067_8fd0, package_save::save_size(u32) -> u16),
        entry!(0x0067_9120, package_save::save_old(u32)),
        entry!(0x0067_9340, package_save::load_old(u32)),
        entry!(0x0067_96c0, package_save::after_load(u32)),
        entry!(0x0067_9700, package_save::load_form_flags(u32, u32, u32)),
        entry!(0x0067_9760, package_save::clear_form_flags(u32, u32)),
        entry!(0x0067_97c0, package_save::save_game(u32, u32)),
        entry!(0x0067_98c0, package_save::load_game(u32, u32)),
        entry!(0x0067_9a90, package_save::init_load_game(u32, u32)),
        entry!(0x0067_9b10, package_save::clear_loaded_flags(u32, u32)),
        entry!(0x0051_9b00, package_target::targ_type(u32) -> u8),
        entry!(0x0067_ff70, package_target::construct(u32) -> u32),
        entry!(0x0067_ffa0, package_target::assign(u32, u32) -> u32),
        entry!(0x0068_0020, package_target::targ_reference(u32) -> u32),
        entry!(0x0068_0050, package_target::targ_object(u32) -> u32),
        entry!(0x0068_0080, package_target::targ_object_type(u32) -> u32),
        entry!(0x0068_00b0, package_target::set_targ_type(u32, u32)),
        entry!(0x0068_0110, package_target::set_targ_reference(u32, u32)),
        entry!(0x0068_0140, package_target::set_targ_object(u32, u32)),
        entry!(0x0068_0170, package_target::set_targ_object_type(u32, u32)),
        entry!(0x0068_01a0, package_target::copy(u32, u32)),
        entry!(0x0068_0220, package_target::compare(u32, u32) -> u8),
        entry!(0x0068_02f0, package_target::save(u32, u32)),
        entry!(0x0068_03b0, package_target::init_item(u32, u32)),
        entry!(0x0068_0520, package_target::save_size(u32) -> u16),
        entry!(0x0068_0590, package_target::save_old(u32)),
        entry!(0x0068_0640, package_target::load_old(u32)),
        entry!(0x0068_06e0, package_target::after_load(u32)),
        entry!(0x0068_0720, package_target::save_game(u32, u32)),
        entry!(0x0068_07b0, package_target::load_game(u32, u32)),
        entry!(0x0068_0830, package_target::init_load_game(u32, u32)),
        entry!(0x0067_a1b0, package_flags::copy_flags_from(u32, u32)),
        entry!(0x0067_a380, package_flags::pack_flag_1000(u32) -> bool),
        entry!(0x0067_a3a0, package_flags::set_pack_flag_1000(u32, u8)),
        entry!(0x0067_a3f0, package_flags::pack_flag_400000(u32) -> bool),
        entry!(0x0067_a410, package_flags::set_pack_flag_400000(u32, u8)),
        entry!(0x0067_a460, package_flags::pack_flag_800000(u32) -> bool),
        entry!(0x0067_a480, package_flags::pack_flag_2000(u32) -> bool),
        entry!(0x0067_a4a0, package_flags::set_pack_flag_2000(u32, u8)),
        entry!(0x0067_a4f0, package_flags::pack_flag_20000(u32) -> bool),
        entry!(0x0067_a510, package_flags::set_pack_flag_20000(u32, u8)),
        entry!(0x0067_a560, package_flags::pack_flag_40000(u32) -> bool),
        entry!(0x0067_a580, package_flags::set_pack_flag_40000(u32, u8)),
        entry!(0x0067_a5d0, package_flags::pack_flag_80000(u32) -> bool),
        entry!(0x0067_a5f0, package_flags::set_pack_flag_80000(u32, u8)),
        entry!(0x0067_a640, package_flags::set_pack_flag_200000(u32, u8)),
        entry!(0x0067_a690, package_flags::pack_flag_100000(u32) -> bool),
        entry!(0x0067_a6b0, package_flags::set_pack_flag_100000(u32, u8)),
        entry!(0x0067_a700, package_flags::pack_flag_4000000(u32) -> bool),
        entry!(0x0067_a720, package_flags::set_pack_flag_4000000(u32, u8)),
        entry!(0x0067_a770, package_flags::pack_flag_8000000_clear(u32) -> bool),
        entry!(0x0067_a790, package_flags::set_pack_flag_8000000_clear(u32, u8)),
        entry!(0x0067_a7e0, package_flags::pack_flag_10000000_clear(u32) -> bool),
        entry!(0x0067_a800, package_flags::set_pack_flag_10000000_clear(u32, u8)),
        entry!(0x0067_a850, package_flags::behavior_flag_1(u32) -> bool),
        entry!(0x0067_a870, package_flags::set_behavior_flag_1(u32, u8)),
        entry!(0x0067_a8d0, package_flags::behavior_flag_2(u32) -> bool),
        entry!(0x0067_a8f0, package_flags::set_behavior_flag_2(u32, u8)),
        entry!(0x0067_a950, package_flags::behavior_flag_4(u32) -> bool),
        entry!(0x0067_a970, package_flags::set_behavior_flag_4(u32, u8)),
        entry!(0x0067_a9d0, package_flags::behavior_flag_8(u32) -> bool),
        entry!(0x0067_a9f0, package_flags::set_behavior_flag_8(u32, u8)),
        entry!(0x0067_aa50, package_flags::behavior_flag_10(u32) -> bool),
        entry!(0x0067_aa70, package_flags::set_behavior_flag_10(u32, u8)),
        entry!(0x0067_aad0, package_flags::behavior_flag_20(u32) -> bool),
        entry!(0x0067_aaf0, package_flags::set_behavior_flag_20(u32, u8)),
        entry!(0x0067_ab50, package_flags::behavior_flag_40(u32) -> bool),
        entry!(0x0067_ab70, package_flags::set_behavior_flag_40(u32, u8)),
        entry!(0x0067_abd0, package_flags::behavior_flag_80(u32) -> bool),
        entry!(0x0067_abf0, package_flags::set_behavior_flag_80(u32, u8)),
        entry!(0x0067_ac50, package_flags::behavior_flag_100(u32) -> bool),
        entry!(0x0067_ac70, package_flags::set_behavior_flag_100(u32, u8)),
        entry!(0x0067_acd0, package_flags::type_table_entry(u32) -> u32),
        entry!(0x0045_6540, unplaced_members::construct_record(u32) -> u32),
        entry!(0x0045_65f0, unplaced_members::float_a0(u32) -> f32),
        entry!(0x0045_6610, unplaced_members::flag_bit_0(u32) -> bool),
        entry!(0x0045_6650, unplaced_members::member_fatigue(u32) -> u16),
        entry!(0x0046_0fb0, unplaced_members::member_178(u32) -> u32),
        entry!(0x0046_1070, unplaced_members::member_128(u32) -> u32),
        entry!(0x0046_10d0, unplaced_members::member_28(u32) -> u32),
        entry!(0x0046_10f0, unplaced_members::member_70(u32) -> u32),
        entry!(0x0046_1110, unplaced_members::member_78(u32) -> u32),
        entry!(0x0046_1130, unplaced_members::member_68(u32) -> u32),
        entry!(0x0046_1150, unplaced_members::member_98(u32) -> u32),
        entry!(0x0046_1190, unplaced_members::member_e8(u32) -> u32),
        entry!(0x0046_12b0, unplaced_members::form_type_name(u8) -> u32),
        entry!(0x0046_1300, unplaced_members::set_load_error_seen()),
        entry!(0x0046_1310, unplaced_members::set_byte_24(u32, u8)),
        entry!(0x0048_87a0, unplaced_members::copy_leveled_list(u32, u32)),
        entry!(0x0048_89d0, unplaced_members::compare_leveled_list(u32, u32) -> bool),
        entry!(0x0048_8c50, unplaced_members::save_leveled_list(u32, u32)),
        entry!(0x005ec040, run_005e::condition_item_or(Ptr) -> bool),
        entry!(0x005ec060, run_005e::condition_item_operator(Ptr) -> u32),
        entry!(0x005ec090, run_005e::quest_objective_construct(Ptr) -> Ptr),
        entry!(0x0040_e690, container_item_extra::construct(u32) -> u32),
        entry!(0x0040_e6c0, container_item_extra::save(u32)),
        entry!(0x0040_e780, container_item_extra::load(u32, u32) -> bool),
        entry!(0x0040_e7f0, container_item_extra::init_item(u32, u32)),
        entry!(0x0040_e9f0, container_item_extra::global_of_owner(u32) -> u32),
        entry!(0x0047_5100, bgs_clip_rounds_form::initialize_data_component(u32)),
        entry!(0x0047_5120, bgs_clip_rounds_form::copy_component(u32, u32)),
        entry!(0x0047_5170, bgs_clip_rounds_form::compare_component(u32, u32) -> bool),
        entry!(0x0047_7950, bgs_explosion::get_data(engine_core::Ptr, u32) -> u32),
        entry!(0x0047_9350, bgs_equip_type::save(u32)),
        entry!(0x0047_9380, bgs_equip_type::copy_component(u32, u32)),
        entry!(0x0047_93d0, bgs_equip_type::compare_component(u32, u32) -> bool),
        entry!(0x0047_9430, bgs_equip_type::get_equip_type(u32) -> u32),
        entry!(0x0047_9510, bgs_equip_type::default_menu_icon(i32) -> u32),
        entry!(0x0047_9540, bgs_equip_type::get_equip_type_icon_filename(i32) -> u32),
        entry!(0x0047_9570, bgs_equip_type::generate_default_menu_icons()),
        entry!(0x0047_97e0, bgs_idle_collection::initialize_data_component(u32)),
        entry!(0x0047_9810, bgs_idle_collection::clear_data_component(u32)),
        entry!(0x0047_9850, bgs_idle_collection::copy_component(u32, u32)),
        entry!(0x0047_9930, bgs_idle_collection::compare_component(u32, u32) -> bool),
        entry!(0x0047_99f0, bgs_idle_collection::save(u32)),
        entry!(0x0047_9b00, bgs_idle_collection::init_item(u32, u32)),
        entry!(0x0047_9c40, bgs_idle_collection::load(u32, u32)),
        entry!(0x0047_9e20, bgs_idle_collection::is_own_chunk(u32) -> bool),
        entry!(0x0047_9e80, bgs_idle_collection::flags_bit_0(u32) -> u32),
        entry!(0x0047_9ea0, bgs_idle_collection::remove_at(u32, u32)),
        entry!(0x0047_9fb0, bgs_idle_collection::any_idle_usable(u32, u32, u32) -> bool),
        entry!(0x0047_a030, bgs_idle_collection::get_idles_for_actor(u32, u32, u32, u32) -> u32),
        entry!(0x0048_1310, container_item_extra::save_entry(u32)),
        entry!(0x004f_95a0, bgs_constructible_object::init_item(engine_core::Ptr)),
        entry!(0x004f_96f0, bgs_constructible_object::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x004f_9a90, bgs_constructible_object::save(engine_core::Ptr)),
        entry!(0x004f_9f10, bgs_debris::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x004f_abf0, bgs_explosion::construct(engine_core::Ptr) -> engine_core::Ptr),
        entry!(0x004f_acf0, bgs_explosion::scalar_deleting_destructor(engine_core::Ptr, u32) -> engine_core::Ptr),
        entry!(0x004f_ad20, bgs_explosion::destructor_body(engine_core::Ptr)),
        entry!(0x004f_adc0, bgs_explosion::data_block(engine_core::Ptr) -> engine_core::Ptr),
        entry!(0x004f_ade0, bgs_explosion::initialize_data(engine_core::Ptr)),
        entry!(0x004f_ae10, bgs_explosion::init_item(engine_core::Ptr)),
        entry!(0x004f_b070, bgs_explosion::word_at_80(engine_core::Ptr) -> u32),
        entry!(0x004f_b090, bgs_explosion::set_word_84(engine_core::Ptr, u32)),
        entry!(0x004f_b0b0, bgs_explosion::set_word_90(engine_core::Ptr, u32)),
        entry!(0x004f_b0d0, bgs_explosion::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x004f_b3b0, bgs_explosion::save(engine_core::Ptr)),
        entry!(0x004f_b5a0, bgs_explosion::copy(engine_core::Ptr, u32)),
        entry!(0x004f_b610, bgs_explosion::compare(engine_core::Ptr, u32) -> bool),
        entry!(0x004f_b6a0, bgs_explosion::queue_files(engine_core::Ptr, u32, u32)),
        entry!(0x004f_b7a0, bgs_explosion::impact_entry(engine_core::Ptr, u32) -> u32),
        entry!(0x004f_b7d0, bgs_explosion::impact_entry_of_explosion(engine_core::Ptr, u32) -> u32),
        entry!(0x004f_b810, bgs_explosion::get_sound_level_value(engine_core::Ptr) -> u32),
        entry!(0x004f_b880, bgs_explosion::clone3d(engine_core::Ptr, u32, u8) -> u32),
        entry!(0x0052_5c40, bgs_encounter_zone::construct(engine_core::Ptr) -> engine_core::Ptr),
        entry!(0x0052_5cb0, bgs_encounter_zone::scalar_deleting_destructor(engine_core::Ptr, u32) -> engine_core::Ptr),
        entry!(0x0052_5ce0, bgs_encounter_zone::destructor_body(engine_core::Ptr)),
        entry!(0x0052_5d00, bgs_encounter_zone::initialize_data(engine_core::Ptr)),
        entry!(0x0052_5d40, bgs_encounter_zone::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x0052_5e70, bgs_encounter_zone::save(engine_core::Ptr)),
        entry!(0x0052_5f00, bgs_encounter_zone::init_item(engine_core::Ptr)),
        entry!(0x0052_5fa0, bgs_encounter_zone::copy(engine_core::Ptr, u32)),
        entry!(0x0052_6000, bgs_encounter_zone::compare(engine_core::Ptr, u32) -> bool),
        entry!(0x0052_6070, bgs_encounter_zone::set_detach_time(engine_core::Ptr, u32)),
        entry!(0x0052_60a0, bgs_encounter_zone::set_attach_time(engine_core::Ptr, u32)),
        entry!(0x0052_6100, bgs_encounter_zone::reset_time_setting() -> u32),
        entry!(0x0052_6120, bgs_encounter_zone::reset_due(engine_core::Ptr, u32) -> bool),
        entry!(0x0052_6160, bgs_encounter_zone::set_zone_level(engine_core::Ptr, u16)),
        entry!(0x0052_6190, bgs_encounter_zone::zone_level(engine_core::Ptr) -> u16),
        entry!(0x0052_6250, bgs_encounter_zone::flag_bit_1(engine_core::Ptr) -> bool),
        entry!(0x0052_6270, bgs_encounter_zone::set_level_once(engine_core::Ptr)),
        entry!(0x0052_62a0, bgs_encounter_zone::is_ready(engine_core::Ptr) -> bool),
        entry!(0x0052_6320, bgs_encounter_zone::flag_bit_0(engine_core::Ptr) -> bool),
        entry!(0x0052_6340, bgs_encounter_zone::create_no_zone()),
        entry!(0x0058_be90, bgs_camera_shot::destructor(engine_core::Ptr)),
        entry!(0x0058_bf50, bgs_camera_shot::data_defaults(engine_core::Ptr)),
        entry!(0x0058_bfc0, bgs_camera_shot::copy(engine_core::Ptr, u32)),
        entry!(0x0058_c020, bgs_camera_shot::compare(engine_core::Ptr, u32) -> bool),
        entry!(0x0058_c090, bgs_camera_shot::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x0058_c2e0, bgs_camera_shot::swap_old_data(engine_core::Ptr)),
        entry!(0x0058_c3c0, bgs_camera_shot::swap_data(engine_core::Ptr)),
        entry!(0x0058_c4d0, bgs_camera_shot::save(engine_core::Ptr)),
        entry!(0x0058_c550, bgs_camera_shot::init_item(engine_core::Ptr)),
        entry!(0x0058_c5d0, bgs_camera_shot::init_camera(engine_core::Ptr, u32, u32)),
        entry!(0x0058_cac0, bgs_camera_shot::flag_20(engine_core::Ptr) -> bool),
        entry!(0x0058_cae0, bgs_camera_shot::flag_test_20(engine_core::Ptr) -> u32),
        entry!(0x0058_ce50, bgs_camera_shot::free_camera(engine_core::Ptr)),
        entry!(0x0058_cf60, bgs_camera_shot::update(engine_core::Ptr, u32)),
        entry!(0x0058_d4f0, bgs_camera_shot::flag_4_clear(engine_core::Ptr) -> bool),
        entry!(0x0058_d510, bgs_camera_shot::shot_point(engine_core::Ptr, engine_core::Ptr) -> engine_core::Ptr),
        entry!(0x0058_d630, bgs_camera_shot::is_initialized(engine_core::Ptr) -> bool),
        entry!(0x0058_d680, bgs_default_object_manager::instance() -> u32),
        entry!(0x0058_d710, bgs_default_object_manager::dispose()),
        entry!(0x0058_d760, bgs_default_object_manager::constructor(engine_core::Ptr) -> Ptr),
        entry!(0x0058_d7f0, bgs_default_object_manager::scalar_deleting_destructor(engine_core::Ptr, u32) -> Ptr),
        entry!(0x0058_d820, bgs_default_object_manager::destructor_body(engine_core::Ptr)),
        entry!(0x0058_d840, bgs_default_object_manager::clear(engine_core::Ptr)),
        entry!(0x0058_d870, bgs_default_object_manager::save(engine_core::Ptr)),
        entry!(0x0058_d920, bgs_default_object_manager::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x0058_da10, bgs_default_object_manager::init_item(engine_core::Ptr)),
        entry!(0x0058_db10, bgs_default_object_manager::get_default_object(u32) -> u32),
        entry!(0x0059_3320, decal_data::save(u32, u32)),
        entry!(0x0059_5310, media::controller_construct(Ptr) -> Ptr),
        entry!(0x0059_5530, media::controller_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_5600, media::controller_update(Ptr, u8) -> u8),
        entry!(0x0059_5cb0, media::clear_entry(Ptr)),
        entry!(0x0059_5cf0, media::low_four_bits(Ptr) -> u32),
        entry!(0x0059_5d10, media::media_list(Ptr) -> u32),
        entry!(0x0059_5d30, media::media_matches(Ptr) -> bool),
        entry!(0x0059_5e80, media::bit_six(Ptr) -> bool),
        entry!(0x0059_5ea0, media::level_0(Ptr) -> f32),
        entry!(0x0059_5f10, media::byte_at_50(Ptr, i32) -> u8),
        entry!(0x0059_5f50, media::level_1(Ptr) -> f32),
        entry!(0x0059_5fc0, media::level_2(Ptr) -> f32),
        entry!(0x0059_6030, media::level_3(Ptr) -> f32),
        entry!(0x0059_60a0, media::controller_destruct(Ptr)),
        entry!(0x0059_63d0, media::controller_load(Ptr, Ptr) -> bool),
        entry!(0x0059_6790, media::controller_save(Ptr)),
        entry!(0x0059_6ac0, media::controller_copy(Ptr, u32)),
        entry!(0x0059_6d70, media::controller_differs(Ptr, u32) -> bool),
        entry!(0x0059_74f0, media::controller_reset(Ptr)),
        entry!(0x0059_75b0, media::controller_clear_lists(Ptr)),
        entry!(0x0059_7610, media::media_set_construct(Ptr) -> Ptr),
        entry!(0x0059_77d0, media::track_construct(Ptr) -> Ptr),
        entry!(0x0059_7850, media::track_reset(Ptr)),
        entry!(0x0059_7880, media::media_set_holder_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_78b0, media::media_set_destruct(Ptr)),
        entry!(0x0059_7990, media::run_media_set(Ptr, u32, u8, u32) -> u8),
        entry!(0x0059_7a60, media::music_type_run(Ptr, u32, u8, u32) -> bool),
        entry!(0x0059_8000, media::location_state(Ptr) -> u32),
        entry!(0x0059_8020, media::location_byte_37(Ptr) -> u8),
        entry!(0x0059_8040, media::level_float(Ptr) -> f32),
        entry!(0x0059_8060, media::kind_2_run(Ptr, u32, u8, u32) -> bool),
        entry!(0x0059_8550, media::run_kind_0(Ptr, u8, u32, u32) -> u8),
        entry!(0x0059_8890, media::kind_3_run(Ptr, u32) -> bool),
        entry!(0x0059_9550, media::media_set_copy(Ptr, u32)),
        entry!(0x0059_9700, media::track_assign(Ptr, u32, u32, f32, f32)),
        entry!(0x0059_9780, media::track_copy(Ptr, u32) -> Ptr),
        entry!(0x0059_97c0, media::media_set_differs(Ptr, u32) -> bool),
        entry!(0x0059_9a50, media::track_differs(Ptr, u32, u32, f32, f32) -> bool),
        entry!(0x0059_9b30, media::media_set_reset_all(Ptr)),
        entry!(0x0059_9bd0, media::media_set_reset_tracks(Ptr)),
        entry!(0x0059_9c40, media::ammo_effect_construct(Ptr) -> Ptr),
        entry!(0x0059_9cd0, media::ammo_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_9d00, media::ammo_effect_destruct(Ptr)),
        entry!(0x0059_9d70, media::ammo_effect_load(Ptr, Ptr) -> bool),
        entry!(0x0059_9ef0, media::ammo_effect_save(Ptr)),
        entry!(0x0059_9f60, media::ammo_effect_copy(Ptr, u32)),
        entry!(0x0059_9fc0, media::ammo_effect_compare(Ptr, u32) -> bool),
        entry!(0x0059_a030, media::ammo_effects_apply(u32, u32, f32) -> f32),
        entry!(0x0059_a370, caravan::card_construct(Ptr) -> Ptr),
        entry!(0x0059_a4c0, caravan::card_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_a4f0, caravan::card_destruct(Ptr)),
        entry!(0x0059_a620, caravan::card_release_members(Ptr)),
        entry!(0x0059_a670, caravan::card_init_members(Ptr)),
        entry!(0x0059_bd50, caravan::deck_copy(Ptr, u32)),
        entry!(0x0059_be50, caravan::deck_differs(Ptr, u32) -> bool),
        entry!(0x0059_bf40, caravan::card_base_deleting_destructor_thunk(Ptr, u32) -> u32),
        entry!(0x0059_bf50, caravan::card_base_two_word_thunk(Ptr, u32, u32) -> u32),
        entry!(0x0059_bf60, caravan::card_base_value_thunk(Ptr, u32) -> u32),
        entry!(0x0059_bf70, caravan::card_base_scalar_deleting_destructor_thunk(Ptr, u32) -> u32),
        entry!(0x0059_bf80, caravan::card_base_sum_thunk(Ptr, u32) -> u32),
        entry!(0x0059_bf90, caravan::card_base_flag_thunk(Ptr, u32) -> u32),
        entry!(0x005a_6150, globals::flag_2(Ptr) -> u32),
        entry!(0x005a_6170, globals::count_steps(Ptr, Ptr, u32, Ptr) -> bool),
        entry!(0x005a_6260, globals::player_list(Ptr) -> u32),
        entry!(0x005a_6280, globals::find_form(Ptr, Ptr, u32, Ptr) -> bool),
        entry!(0x005a_6320, globals::construct(Ptr) -> Ptr),
        entry!(0x005a_63a0, globals::set_editor_id(Ptr, Ptr) -> bool),
        entry!(0x005a_63c0, globals::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005a_63f0, globals::destruct(Ptr)),
        entry!(0x005a_6460, globals::save(Ptr)),
        entry!(0x005a_64b0, globals::load(Ptr, Ptr) -> bool),
        entry!(0x005a_65e0, globals::copy(Ptr, u32)),
        entry!(0x005a_6640, globals::compare(Ptr, u32) -> bool),
        entry!(0x005a_7110, load_screen::list_empty(Ptr) -> u32),
        entry!(0x005a_7130, load_screen::object_word(Ptr) -> u32),
        entry!(0x005a_7160, load_screen::load_screen_construct(Ptr) -> Ptr),
        entry!(0x005a_71d0, load_screen::data_construct(Ptr) -> Ptr),
        entry!(0x005a_7220, load_screen::block_defaults(Ptr) -> Ptr),
        entry!(0x005a_72a0, load_screen::load_screen_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005a_72d0, load_screen::load_screen_destruct(Ptr)),
        entry!(0x005a_7400, load_screen::swap_load_screen_data(Ptr)),
        entry!(0x005a_7630, load_screen::load_screen_save(Ptr)),
        entry!(0x005a_7690, load_screen::load_screen_copy(Ptr, u32)),
        entry!(0x005a_76f0, load_screen::load_screen_compare(Ptr, u32) -> bool),
        entry!(0x005a_7770, load_screen::one_term_sum(Ptr, u32) -> u16),
        entry!(0x005a_77b0, load_screen::category_construct(Ptr) -> Ptr),
        entry!(0x005a_7840, load_screen::clear_flag_bits(Ptr, u8)),
        entry!(0x005a_7870, load_screen::category_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005a_78a0, load_screen::category_destruct(Ptr)),
        entry!(0x005a_7910, load_screen::category_load(Ptr, Ptr) -> bool),
        entry!(0x005a_7a90, load_screen::category_save(Ptr)),
        entry!(0x005a_7b00, load_screen::category_copy(Ptr, u32)),
        entry!(0x005a_7b60, load_screen::category_compare(Ptr, u32) -> bool),
        entry!(0x005a_7be0, load_screen::recipe_entry_construct(Ptr) -> Ptr),
        entry!(0x005a_7c00, load_screen::words_differ(Ptr, u32) -> bool),
        entry!(0x005a_7c50, load_screen::recipe_construct(Ptr) -> Ptr),
        entry!(0x005a_7d10, load_screen::recipe_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005a_7d40, load_screen::recipe_destruct(Ptr)),
        entry!(0x005e_0830, run_005e::set_name_then_slot(Ptr, u32, u8) -> u32),
        entry!(0x005e_0860, run_005e::find_item_by_name(Ptr, u32, Ptr) -> bool),
        entry!(0x005e_0a30, run_005e::construct_array(Ptr, u16, u16) -> Ptr),
        entry!(0x005e_0ad0, run_005e::store_value_plus_size(Ptr, u32, u32) -> u32),
        entry!(0x005e_0b10, run_005e::member_difference(Ptr) -> u32),
        entry!(0x005e_0b40, run_005e::subtract(u32, u32) -> u32),
        entry!(0x005e_0b50, run_005e::add(u32, u32) -> u32),
        entry!(0x005e_0b60, run_005e::hand_block_to_router(Ptr) -> Ptr),
        entry!(0x005e_0b80, run_005e::forward_to_store(Ptr, Ptr) -> Ptr),
        entry!(0x005e_28b0, run_005e::construct_script_variable(Ptr) -> Ptr),
        entry!(0x005e_28e0, run_005e::zero_script_variable(Ptr) -> Ptr),
        entry!(0x005e_2910, run_005e::copy_script_variable(Ptr, u32) -> Ptr),
        entry!(0x005e_29a0, run_005e::script_variable_differs(Ptr, u32) -> bool),
        entry!(0x005e_39a0, run_005e::use_file_lists() -> u8),
        entry!(0x005e_39b0, run_005e::map_sound_flags(u32) -> u32),
        entry!(0x005e_3a00, run_005e::body_part_defaults(Ptr)),
        entry!(0x005e_3af0, run_005e::body_part_construct(Ptr) -> Ptr),
        entry!(0x005e_3be0, run_005e::model_psa_construct(Ptr) -> Ptr),
        entry!(0x005e_3c00, run_005e::forward_members(Ptr) -> Ptr),
        entry!(0x005e_3c30, run_005e::body_part_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_3d20, run_005e::members_slot_0(Ptr)),
        entry!(0x005e_3d50, run_005e::members_slot_1(Ptr)),
        entry!(0x005e_3d80, run_005e::resolve_loaded_ids(Ptr, Ptr)),
        entry!(0x005e_3fa0, run_005e::explosion_id(Ptr) -> u32),
        entry!(0x005e_3fc0, run_005e::impact_set_id(Ptr) -> u32),
        entry!(0x005e_4970, run_005e::show_body_part(u32, u32)),
        entry!(0x005e_4ab0, run_005e::slot_b4_moved(Ptr) -> u32),
        entry!(0x005e_58e0, run_005e::deleting_destructor_thunk(Ptr, u32) -> u32),
        (0x005e_58f0, handle_entry_point_words as AbiFn),
        entry!(0x005e_5b30, bgs_entry_point::function_argument_count(u32) -> u8),
        entry!(0x005e_5b40, bgs_entry_point::run_function(u32, u32, u32, u32, u32, u32)),
        entry!(0x005e_72c0, run_005e::head_part_construct(Ptr) -> Ptr),
        entry!(0x005e_73a0, run_005e::head_part_destruct(Ptr)),
        entry!(0x005e_7440, run_005e::clear_part_flag(Ptr)),
        entry!(0x005e_7460, run_005e::empty_its_list(Ptr)),
        entry!(0x005e_7480, bgs_head_part::save(engine_core::Ptr)),
        entry!(0x005e_7530, bgs_head_part::load(engine_core::Ptr, engine_core::Ptr) -> bool),
        entry!(0x005e_7790, bgs_head_part::add_extra_part(engine_core::Ptr, u32)),
        entry!(0x005e_77b0, bgs_head_part::init_item(engine_core::Ptr)),
        entry!(0x005e_78f0, run_005e::head_part_copy(Ptr, u32)),
        entry!(0x005e_79a0, run_005e::head_part_compare(Ptr, u32) -> bool),
        entry!(0x005e_7a60, run_005e::part_flag_set(Ptr) -> bool),
        entry!(0x005e_7a80, run_005e::idle_marker_thunk(Ptr, u32) -> u32),
        entry!(0x005e_7a90, run_005e::idle_marker_construct(Ptr) -> Ptr),
        entry!(0x005e_7b10, run_005e::idle_marker_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_7b40, run_005e::idle_marker_destruct(Ptr)),
        entry!(0x005e_7bb0, run_005e::idle_marker_init_item(Ptr)),
        entry!(0x005e_7bf0, run_005e::idle_marker_load(Ptr, Ptr) -> bool),
        entry!(0x005e_7ed0, bgs_idle_marker::save(u32)),
        entry!(0x005e_7f00, run_005e::idle_marker_copy(Ptr, u32)),
        entry!(0x005e_7f40, run_005e::idle_marker_compare(Ptr, u32) -> bool),
        entry!(0x005e_7f90, run_005e::note_make_fade_node(Ptr, u32) -> u32),
        entry!(0x005e_8060, run_005e::note_construct(Ptr) -> Ptr),
        entry!(0x005e_8170, run_005e::note_destruct(Ptr)),
        entry!(0x005e_8240, run_005e::note_clear(Ptr)),
        entry!(0x005e_8270, run_005e::note_release_data(Ptr)),
        entry!(0x005e_8300, run_005e::note_write(Ptr)),
        entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool),
        entry!(0x005e_9480, run_005e::note_mark_read(Ptr, u32)),
        entry!(0x005e_94d0, run_005e::note_clear_read(Ptr, u32)),
        entry!(0x005e_9520, run_005e::note_thunk(Ptr, u32) -> u32),
        entry!(0x005e_9590, run_005e::perk_entry_destruct(Ptr)),
        entry!(0x005e_f650, run_005e::construct_short_elements(Ptr, u32, u32)),
        entry!(0x005e_f6a0, run_005e::resize_short_array(Ptr, u32, u32)),
        entry!(0x005e_f750, run_005e::construct_foot_entries(Ptr, u32, u32)),
        entry!(0x005e_f7f0, run_005e::foot_entry_construct(Ptr) -> Ptr),
        entry!(0x005e_f860, run_005e::resize_foot_array(Ptr, u32, u32)),
        entry!(0x005e_f910, run_005e::start_leg_array(Ptr, u32, u32)),
        entry!(0x005e_f9a0, run_005e::construct_look_entries(Ptr, u32, u32)),
        entry!(0x005e_fa40, run_005e::look_entry_construct(Ptr) -> Ptr),
        entry!(0x005e_fa80, run_005e::resize_look_array(Ptr, u32, u32)),
        entry!(0x005e_fbc0, run_005e::construct_grab_entries(Ptr, u32, u32)),
        entry!(0x005e_fc60, run_005e::grab_entry_construct(Ptr) -> Ptr),
        entry!(0x005e_fc90, run_005e::resize_grab_array(Ptr, u32, u32)),
        entry!(0x005e_fdd0, run_005e::move_short_elements(Ptr, u32, u32, u32)),
        entry!(0x005e_fe70, run_005e::move_foot_entries(Ptr, u32, u32, u32)),
        entry!(0x005e_ff10, run_005e::move_grab_entries(Ptr, u32, u32, u32)),
        entry!(0x005e_ffb0, run_005e::grab_thunk(Ptr, u32) -> u32),
        entry!(0x005f_0040, run_005e::voice_type_set_editor_id(Ptr, Ptr) -> bool),
        entry!(0x005f_0060, run_005e::voice_type_editor_id(Ptr) -> u32),
        entry!(0x005f_00a0, run_005e::voice_type_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_00d0, run_005e::voice_type_destruct(Ptr)),
        entry!(0x005f_0140, run_005e::voice_type_write(Ptr)),
        entry!(0x005f_01a0, run_005e::voice_type_load(Ptr, Ptr) -> bool),
        entry!(0x005f_02a0, run_005e::voice_type_copy(Ptr, u32)),
        entry!(0x005f_02f0, run_005e::voice_type_compare(Ptr, u32) -> bool),
        entry!(0x005f_0360, run_005e::clear_0x58(Ptr) -> Ptr),
        entry!(0x005f_0380, run_005e::creature_sounds_forward(Ptr<CreatureSounds>)),
        entry!(0x005f_03a0, run_005e::creature_sounds_write(Ptr<CreatureSounds>)),
        entry!(0x005f_0640, run_005e::creature_sounds_copy(Ptr<CreatureSounds>, u32)),
        entry!(0x005f_06f0, run_005e::creature_sounds_compare(Ptr<CreatureSounds>, u32) -> bool),
        entry!(0x005f_07f0, run_005e::creature_sound_copy(Ptr<CreatureSound>, Ptr<CreatureSound>)),
        entry!(0x005f_0820, run_005e::creature_sounds_clear_all(Ptr<CreatureSounds>)),
        entry!(0x005f_0860, run_005e::creature_sounds_clear_type(Ptr<CreatureSounds>, i32)),
        entry!(0x005f_0900, run_005e::creature_sounds_add(Ptr<CreatureSounds>, Ptr<CreatureSound>, i32)),
        entry!(0x005f_0a30, run_005e::creature_sounds_pick(Ptr<CreatureSounds>, i32) -> u32),
        entry!(0x005f_0ac0, run_005e::creature_sounds_list(Ptr<CreatureSounds>, i32) -> u32),
        entry!(0x005f_4d60, run_005e::challenge_group_1(Ptr) -> bool),
        entry!(0x005f_4db0, run_005e::challenge_group_2(Ptr) -> bool),
        entry!(0x005f_4e00, run_005e::challenge_construct(Ptr) -> Ptr),
        entry!(0x005f_4ee0, run_005e::challenge_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_4f10, run_005e::challenge_destruct(Ptr)),
        entry!(0x005f_4fd0, run_005e::challenge_defaults(Ptr)),
        entry!(0x005f_5020, run_005e::set_challenge_flag(Ptr, u8)),
    ];
    all.extend(actionpoints::funcs());
    all.extend(actorcause::funcs());
    all.extend(actorvalue::funcs());
    all.extend(aiformulas::funcs());
    all.extend(bgsacousticspace::funcs());
    all.extend(bgsaddonnode::funcs());
    all.extend(bgsammoform::funcs());
    all.extend(bgsbipedmodellist::funcs());
    all.extend(bgsbodypart::funcs());
    all.extend(bgsbodypartdata::funcs());
    all.extend(bgscamerapath::funcs());
    all.extend(bgscamerapathmanager::funcs());
    all.extend(fallout_shared::funcs());
    all
}

#[cfg(test)]
mod tests {
    /// No member of the family is an address an extender or a fix row wraps: a wrap there would
    /// turn the family's direct calls off for the whole run. The seams inside its functions are
    /// rows of the seam tables, which do not.
    #[test]
    fn no_member_is_wrapped() {
        let members: Vec<u32> = super::funcs().iter().map(|(addr, _)| *addr).collect();
        for row in engine_core::extend::all_wraps() {
            assert!(
                !members.contains(&row.addr),
                "{:08x} is wrapped: keep it out of the family",
                row.addr
            );
        }
        for seam in [
            0x0048_3669,
            0x0048_449a,
            0x0048_4e03,
            0x0048_6903,
            0x0050_ef46,
            0x0067_0c30,
        ] {
            assert!(engine_core::extend::all_sites().any(|row| row.addr == seam));
            assert!(!members.contains(&seam));
        }
    }
}
