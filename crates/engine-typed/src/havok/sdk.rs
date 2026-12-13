//! Helpers shared by the Havok SDK natives: the monitor (timer) stream's records, the profiling
//! labels and the SSE lane maths the agent functions use.
//!
//! The time stamp of a record is the low word of the CPU's counter, which the engine has no model
//! of; like the translations it is the host clock. Tests leave the stream without room, so no
//! record with a time stamp is written (see the note in `typed_havok.rs`).

// The lane helpers are used as the units that need them are converted.
#![allow(dead_code)]

use engine_core::Engine;

/// `TlsGetValue` import slot and the TLS index of Havok's monitor (timer) stream.
pub(super) const TLS_GET_VALUE: u32 = 0x00fd_f044;
pub(super) const MONITOR_SLOT: u32 = 0x0126_835c;
/// The end label every profiling sequence closes with.
pub(super) const PROFILE_END: u32 = 0x010c_41f8;

/// Low word of the time-stamp counter (`RDTSC`); the engine has no model of it and the host
/// clock stands in.
#[allow(clippy::cast_possible_truncation)] // the exe keeps only the low word of the counter
pub(super) fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// The thread's monitor stream (`TlsGetValue` of the index at `0126835c`).
pub(super) fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &engine_core::args![index]).u32()
}

/// Appends a 12-byte timer record `(label, time stamp)` while the stream's cursor (+4) is below
/// its limit (+0xC).
pub(super) fn monitor_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}

/// Appends a 16-byte start record: `first` at +0, the time stamp at +4 and `second` at +0xC.
pub(super) fn monitor_start_record(e: &mut Engine, first: u32, second: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

/// Four lanes of a vector register.
pub(super) type Lanes = [f32; 4];

/// The four lanes of the vector at `addr`.
pub(super) fn load4(e: &Engine, addr: u32) -> Lanes {
    [0, 4, 8, 12].map(|offset| e.mem.f32(addr + offset))
}

/// Stores the four lanes at `addr`.
pub(super) fn store4(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (offset, value) in (0u32..).zip(lanes) {
        e.mem.set_f32(addr + 4 * offset, value);
    }
}

/// `MINPS dest, src` per lane: `dest` when `dest < src`, otherwise `src`.
pub(super) fn min_lane(dest: f32, src: f32) -> f32 {
    if dest < src {
        dest
    } else {
        src
    }
}

/// `MAXPS dest, src` per lane: `dest` when `dest > src`, otherwise `src`.
pub(super) fn max_lane(dest: f32, src: f32) -> f32 {
    if dest > src {
        dest
    } else {
        src
    }
}

/// `ADDPS` per lane.
pub(super) fn add4(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

/// `SUBPS` per lane.
pub(super) fn sub4(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

/// `MULPS` per lane.
pub(super) fn mul4(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

/// `MAXPS dest, src` in all four lanes.
pub(super) fn max4(dest: Lanes, src: Lanes) -> Lanes {
    std::array::from_fn(|lane| max_lane(dest[lane], src[lane]))
}

/// `MINPS dest, src` in all four lanes.
pub(super) fn min4(dest: Lanes, src: Lanes) -> Lanes {
    std::array::from_fn(|lane| min_lane(dest[lane], src[lane]))
}

pub mod bhkdashpotaction;
pub mod bhkfixedconstraint;
pub mod bhkgeometryutil;
pub mod bhkmalleableconstraint;
pub mod bhknicollisionobject;
pub mod bhknitristripsshape;
pub mod bhkprismaticconstraint;
pub mod bhkragdollcontroller;
pub mod bhkrefobject;
pub mod bhkrigidbodyt;
pub mod bhkshape;
pub mod bhkstream;
pub mod bhkutilfunctions;
pub mod bhkworld;
pub mod class_name_dispatch;
pub mod hkadeltacompressedanimation;
pub mod hkafootplacementiksolver;
pub mod hkaragdollinstance;
pub mod hkasplinecompressedanimationctor;
pub mod hkatrackanalysis;
pub mod hkawaveletcompressedanimation;
pub mod hkbinarypackfilewriter;
pub mod hkbinarytagfilereader;
pub mod hkbsdsocket;
pub mod hkbufferedstreamreader;
pub mod hkbufferedstreamwriter;
pub mod hkbuiltintyperegistry;
pub mod hkdataobjectdict;
pub mod hkdataobjectutil;
pub mod hkdisplayaabb;
pub mod hkdisplaybox;
pub mod hkdisplaycapsule;
pub mod hkfreelist;
pub mod hkfreelistmemorysystem;
pub mod hkgeometryutility;
pub mod hkgpmesh;
pub mod hkinspectprocess;
pub mod hkkdtree;
pub mod hkkdtreebuilder;
pub mod hkkdtreebuildingutils;
pub mod hklargeblockallocator;
pub mod hklocalframe;
pub mod hkmap;
pub mod hkmatrix3;
pub mod hkmemoryexceptiontestingutil;
pub mod hkmemorymeshshape;
pub mod hkmemoryrouter;
pub mod hkmemorystreamreader;
pub mod hkmemorysystem;
pub mod hkmonitorstreamanalyzer;
pub mod hkoffsetonlystreamwriter;
pub mod hkpaabbphantom;
pub mod hkpaabbtreeworldmanager;
pub mod hkpackfiledata;
pub mod hkpagentmachineutil;
pub mod hkpallrayhitcollector;
pub mod hkpangulardashpotaction;
pub mod hkpballandsocketconstraintdata;
pub mod hkpboxboxmanifold;
pub mod hkpbroadphaseviewer;
pub mod hkpconstraintatom;
pub mod hkpconstraintchaininstance;
pub mod hkpconstraintchaininstanceaction;
pub mod hkpconstraintconstructionkit;
pub mod hkpconstraintdata;
pub mod hkpconstraintdatacloningutil;
pub mod hkpconstraintdrawer;
pub mod hkpconstraintinstance;
pub mod hkpconstraintsolversetup;
pub mod hkpconstraintutils;
pub mod hkpcontinuoussimulation;
pub mod hkpconvexlistagent;
pub mod hkpconvexlistagent3;
pub mod hkpconvexshape;
pub mod hkpconvexverticesshape;
pub mod hkpcylindershape;
pub mod hkpdisplaybindingdataclass;
pub mod hkpentity;
pub mod hkpentityentitybroadphaselistener;
pub mod hkpextendedmeshshape;
pub mod hkpfixedrigidmotion;
pub mod hkpgskbaseagent;
pub mod hkpgskfagent;
pub mod hkphingelimitsdata;
pub mod hkpinactivecontactpointviewer;
pub mod hkpkeyframedrigidmotion;
pub mod hkplaneequationutil;
pub mod hkplistagent;
pub mod hkplistagent3;
pub mod hkpmalleableconstraintdata;
pub mod hkpmeshshape;
pub mod hkpmidphaseviewer;
pub mod hkpmoppagent;
pub mod hkpmoppbvtreeshape;
pub mod hkpmoppbvtreestreamagent;
pub mod hkpmoppcachedshapemediator;
pub mod hkpmoppdefaultassembler;
pub mod hkpmoppdefaultsplitter;
pub mod hkpmopplongrayvirtualmachine;
pub mod hkpmoppraybundlevirtualmachine;
pub mod hkpmoppshapemediator;
pub mod hkpmotion;
pub mod hkpmotoraction;
pub mod hkpmotorbuildjacobian;
pub mod hkpmultisphereagent;
pub mod hkpmultispheretriangleagent;
pub mod hkpmultithreadedsimulation;
pub mod hkppaircollisionfilter;
pub mod hkpphantom;
pub mod hkpphantomcallbackshape;
pub mod hkpphysicssystem;
pub mod hkpplaneshape;
pub mod hkppointtopathconstraintdata;
pub mod hkppointtoplaneconstraintdata;
pub mod hkppositionconstraintmotor;
pub mod hkppoweredchaindata;
pub mod hkpprismaticconstraintdata;
pub mod hkpsampledheightfieldshape;
pub mod hkpshapecollection;
pub mod hkpshapephantom;
pub mod hkpsimpleclosestcontactcollector;
pub mod hkpsimplecontactconstraintdata;
pub mod hkpsimplemeshshape;
pub mod hkpsimpleshapephantom;
pub mod hkpsimulation;
pub mod hkpsimulationisland;
pub mod hkpsimulationislandviewer;
pub mod hkpsolverexport;
pub mod hkpsphereboxagent;
pub mod hkpstiffspringconstraintdata;
pub mod hkpstorageextendedmeshshape;
pub mod hkpweldingviewer;
pub mod hkpworldagentutil;
pub mod hkpworldconstraintutil;
pub mod hkpworldlinearcaster;
pub mod hkpworldmemoryviewer;
pub mod hkpworldobject;
pub mod hkpworldoperationutil;
pub mod hkpworldraycaster;
pub mod hkpworldviewerbase;
pub mod hkradixsort;
pub mod hkreferencedobject;
pub mod hkrefvariant;
pub mod hkrootlevelcontainer;
pub mod hkserverprocesshandler;
pub mod hksocket;
pub mod hkstaticclassnameregistry;
pub mod hkstatisticscollector;
pub mod hkstdiostreamreader;
pub mod hkstopwatch;
pub mod hkstreamreader;
pub mod hkstring;
pub mod hkswepttransformutil;
pub mod hksystemclock;
pub mod hktagfilereader;
pub mod hktransform;
pub mod hkvector4;
pub mod hkversionutil;
pub mod hkvisualdebugger;
pub mod hkwin32semaphore;
pub mod hkxattribute;
pub mod hkxattributeholder;
pub mod hkxenvironment;
pub mod hkxmaterialeffectclass;
pub mod hkxmeshclass;
pub mod hkxscene;
pub mod hkxtexturefileclass;
pub mod signedquaternion;
pub mod support_101_a_signalling_constant_is_stored_quiet;
pub mod support_101_constructs_a_temporary_and_returns_its_vtable_word;
pub mod support_101_the_default_constructor_zeroes_the_parameters;
pub mod support_101_the_default_constructor_zeroes_the_parameters_group_244;
pub mod support_101_the_first_block_marks_each_axis_with_a_unit_entry;
pub mod support_101_the_flags_are_merged_into_the_object_behind_the_body;
pub mod support_101_the_getter_reads_the_float_behind_the_inner_object;
pub mod support_101_the_pulley_constructor_stores_the_defaults;
pub mod support_101_the_scalar_deleting_destructor_frees_only_with_bit_zero;
pub mod support_101_the_setup_record_gets_the_default_float;
pub mod support_101_world_added_adds_the_post_simulation_listener;
pub mod support_102_probe_other_than_one_returns_two_without_solving;
pub mod support_102_returns_the_float;
pub mod support_102_stores_the_vtable_and_constructs_the_member_at_8;
pub mod support_102_the_completion_adds_one_and_releases_the_semaphore;
pub mod support_102_the_completion_adds_one_and_releases_the_semaphore_group_257;
pub mod support_113_calls_the_table_entry;
pub mod support_113_clears_32_bytes;
pub mod support_113_collection_statistics_tail_call_replaces_the_second_word;
pub mod support_113_constructor_sets_the_vtables_and_clears_the_table;
pub mod support_113_constructor_stores_the_vtables_and_the_empty_array;
pub mod support_113_fills_the_next_free_entry;
pub mod support_113_object_gets_a_reference;
pub mod support_113_slot_0x24_is_called_on_every_object_with_the_argument;
pub mod support_114_reverses_four_bytes;
pub mod support_115_first_case_insensitive_match_gives_its_value;
pub mod support_115_the_setup_makes_the_scale_and_the_bounds_and_runs_the_query;
pub mod support_116_bytes_move_into_the_low_byte_of_each_word;
pub mod support_116_insert_is_a_splice_without_removal;
pub mod support_116_insert_shifts_the_tail_and_copies_the_new_elements;
pub mod support_116_record_is_appended_to_both_arrays;
pub mod support_116_the_filter_answers_its_out_pointer;
pub mod support_116_the_holder_is_asked_with_the_fixed_group_name;
pub mod support_116_two_word_acceptor_asks_last_first_and_stops_at_a_refusal;
pub mod support_21_an_unset_slot_takes_the_value;
pub mod support_21_float_store_quiets_a_signalling_nan;
pub mod support_21_stores_the_constants_the_flags_and_the_vtable;
pub mod support_21_stores_the_count_and_the_vtable;
pub mod support_21_stores_the_count_and_the_vtable_group_44;
pub mod support_21_stores_the_count_the_vtable_and_the_flag_byte;
pub mod support_21_stores_the_default_value_the_count_and_the_vtable;
pub mod support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word;
pub mod support_21_the_registration_routine_stores_the_callback_address;
pub mod support_21_the_wind_setter_scales_the_strength_by_the_limit;
pub mod support_90_block_copy_places_four_vectors_and_a_float;
pub mod support_90_constructor_builds_the_section_and_sets_the_words;
pub mod support_90_constructor_writes_every_default_and_nothing_else;
pub mod support_90_constructor_writes_the_defaults;
pub mod support_90_copies_the_third_vector_of_each_record;
pub mod support_90_copying_the_words_recounts_the_clear_bits;
pub mod support_90_initialiser_writes_the_defaults;
pub mod support_90_initialiser_writes_words_array_and_vector;
pub mod support_90_initialises_four_empty_arrays_and_runs_the_setup;
pub mod support_90_masks_the_first_vector_and_copies_the_second;
pub mod support_90_min_returns_a_only_when_b_is_greater;
pub mod support_90_passes_both_floats_on_and_returns_the_result;
pub mod support_90_sets_every_word_to_one_and_flags_the_object;
pub mod support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector;
pub mod support_91_copies_the_listed_fields_and_nothing_else;
pub mod support_91_multiple_inheritance_method_adjusts_its_pointers;
pub mod support_91_no_object_gives_zero;
pub mod support_91_passes_the_semaphore_and_count_on;
pub mod support_92_answers_the_slot_count_when_the_value_is_not_there;
pub mod support_92_calls_slot_0x30_with_both_words;
pub mod support_92_copies_the_float_through_the_x87_stack;
pub mod support_92_frees_the_slot_that_holds_the_value;
pub mod support_92_is_zero_inside_and_the_squared_distance_outside;
pub mod support_92_registers_the_group;
pub mod support_92_registers_the_three_groups;
pub mod support_92_resets_two_words_of_each_item;
pub mod support_92_runs_the_string_steps_in_order;
pub mod support_92_subtracts_the_products_and_the_torques;
pub mod support_93_a_non_zero_flag_builds_the_large_agent;
pub mod support_93_and_copy_the_vectors_out;
pub mod support_93_constructs_a_temporary_and_returns_the_constant;
pub mod support_93_copies_the_object_and_its_records;
pub mod support_93_finds_the_ends_of_both_chains;
pub mod support_93_registers_the_group_twice;
pub mod support_93_registers_the_two_records;
pub mod support_93_rotates_the_first_vector_about_the_second;
pub mod support_94_adds_the_adjusted_listener;
pub mod support_94_answers_minus_one_when_the_search_finds_nothing;
pub mod support_94_answers_the_id_chosen_by_the_flag_byte;
pub mod support_94_answers_the_registered_process_id;
pub mod support_94_calls_the_slot_for_each_world;
pub mod support_94_clears_then_appends_the_join;
pub mod support_94_frees_the_table_when_it_owns_it;
pub mod support_94_inserts_overwrites_and_probes;
pub mod support_94_steps_the_generator_four_times;
pub mod support_94_the_count_is_computed_once_and_cached;
pub mod support_95_adds_the_adjusted_listeners;
pub mod support_95_answers_the_registered_process_id;
pub mod support_95_answers_the_registered_process_id_group_156;
pub mod support_95_calls_the_slot_for_each_world;
pub mod support_95_forwards_the_handler_and_the_world_through_slot_0x10;
pub mod support_95_registers_the_phantoms_process_and_keeps_its_id;
pub mod support_96_answers_the_registered_process_id;
pub mod support_96_answers_the_registered_process_id_group_163;
pub mod support_96_answers_the_registered_process_id_group_164;
pub mod support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records;
pub mod support_96_calls_slot_1c_of_the_held_object;
pub mod support_96_constructor_fills_the_record_and_quiets_the_float_constants;
pub mod support_96_copies_the_record_but_not_the_word_at_0xc;
pub mod support_96_each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type;
pub mod support_96_initialises_the_object;
pub mod support_96_locators_follow_both_kinds_of_wrapper;
pub mod support_96_nothing_beyond_the_record_is_written;
pub mod support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise;
pub mod support_96_zero_fields_get_fresh_numbers_from_a_counter_shared_by_the_whole_call;
pub mod support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped;
pub mod support_97_an_element_is_appended_with_the_running_counter;
pub mod support_97_calls_slot_zero_with_zero;
pub mod support_97_every_block_gets_one_point_zero_and_the_markers;
pub mod support_97_swaps_three_words;
pub mod support_97_the_constructor_makes_three_empty_arrays;
pub mod support_97_the_constructor_sets_both_vtables_and_clears_the_fields;
pub mod support_97_the_counted_block_frees_each_pointer_and_then_itself;
pub mod support_97_the_pairs_are_sorted_by_key_and_stay_stable;
pub mod support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged;
pub mod support_98_box_corners_become_sortable_integers;
pub mod support_98_hands_the_floats_through_the_x87_stack;
pub mod support_98_initialises_the_static_once;
pub mod support_98_mode_six_frees_the_welding_array;
pub mod support_98_stores_the_vtable_and_constructs_its_member;
pub mod support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults;
pub mod support_98_the_constructors_and_the_destructor_keep_the_reader_referenced;
pub mod support_98_the_object_is_cleared_and_its_map_reserves_nothing;
pub mod support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag;
pub mod support_98_the_unit_defaults_and_the_word_copy;
pub mod support_99_every_byte_is_added_in_order;
pub mod support_99_the_archive_over_a_reader_references_it;
pub mod support_99_the_global_word_is_answered;
pub mod support_99_the_global_word_is_answered_group_234;
pub mod support_99_the_text_address_and_length_are_stored;
pub mod weaponobject;
