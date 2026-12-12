//! Havok SDK operations grouped by their original source units.
pub mod bhkdashpotaction;
pub mod bhkentitylistener;
pub mod bhkextradata;
pub mod bhkfixedconstraint;
pub mod bhkforcecontroller;
pub mod bhklimitedhingeconstraint;
pub mod bhkliquidaction;
pub mod bhklistshape;
pub mod bhkmalleableconstraint;
pub mod bhkmoppbvtreeshape;
pub mod bhkmotoraction;
pub mod bhkmousespringaction;
pub mod bhkmultisphereshape;
pub mod bhkmultithreadedsystem;
pub mod bhknitristripsshape;
pub mod bhkphantom;
pub mod bhkpointtopathconstraint;
pub mod bhkpositionconstraintmotor;
pub mod bhkragdollconstraint;
pub mod bhkragdolllimitsconstraint;
pub mod bhkragdollpenetrationutil;
pub mod bhkragdolltemplate;
pub mod bhkrigidbody;
pub mod bhkrigidbodyt;
pub mod bhkserializable;
pub mod bhkshape;
pub mod bhkshapecollection;
pub mod bhkshapephantom;
pub mod bhksimpleshapephantom;
pub mod bhkspcollisionobject;
pub mod bhksphererepshape;
pub mod bhksphereshape;
pub mod bhkspringaction;
pub mod bhkspringdamperconstraintmotor;
pub mod bhkstream;
pub mod bhkworld;
pub mod contact_frame;
pub mod hkapose;
pub mod hkaragdollrigidbodycontroller;
pub mod hkbasesystem;
pub mod hkclassmember;
pub mod hkcpujobthreadpool;
pub mod hkdebugdisplay;
pub mod hkdebugdisplayprocess;
pub mod hkdefaulterror;
pub mod hkdisplayaabb;
pub mod hkdisplaybox;
pub mod hkdisplaycapsule;
pub mod hkdisplayserializeostream;
pub mod hkdisplaysphere;
pub mod hkfreelist;
pub mod hkfreelistallocator;
pub mod hkfreelistmemorysystem;
pub mod hkgeometryprocessing;
pub mod hkgpmesh;
pub mod hkinspectprocess;
pub mod hkistream;
pub mod hkjobqueue;
pub mod hkleakdetectallocator;
pub mod hklocalframeclass;
pub mod hkmatrix3;
pub mod hkmemoryallocator;
pub mod hkmemorymeshshape;
pub mod hkmemoryrouter;
pub mod hkmemorystreamreader;
pub mod hkmemutil;
pub mod hkmonitorstreamanalyzer;
pub mod hkoarchive;
pub mod hkobjectresource;
pub mod hkostream;
pub mod hkp1dbilateralconstraintbuildjacobian;
pub mod hkpactivecontactpointviewer;
pub mod hkpallcdpointcollector;
pub mod hkpballgun;
pub mod hkpballsocketchaindata;
pub mod hkpballsocketdrawer;
pub mod hkpbinaryaction;
pub mod hkpboxboxagent;
pub mod hkpboxshape;
pub mod hkpbroadphase;
pub mod hkpcollectioncollectionagent3;
pub mod hkpconstraintviewer;
pub mod hkpcontinuousgsk;
pub mod hkpconvexlistagent3;
pub mod hkpconvexlistshape;
pub mod hkpconvexpiecemeshshape;
pub mod hkpconvexradiusbuilder;
pub mod hkpconvextransformshape;
pub mod hkpcylindershape;
pub mod hkpmoppagent;
pub mod hkpmoppbvtreeshape;
pub mod hkpmoppcodegenerator;
pub mod hkpmotion;
pub mod hkpmotoraction;
pub mod hkpmousepickingviewer;
pub mod hkpmultirayshapeclass;
pub mod hkpmultisphereagent;
pub mod hkpmultisphereshape;
pub mod hkpmultispheretriangleagent;
pub mod hkpmultithreadedsimulation;
pub mod hkppaircollisionfilter;
pub mod hkpphantomagent;
pub mod hkpphantomcallbackshape;
pub mod hkpphantomdisplayviewer;
pub mod hkpphysicssystemwithcontacts;
pub mod hkppredgskcylinderagent3;
pub mod hkppulleyconstraintdata;
pub mod hkprocessfactory;
pub mod hkpshape;
pub mod hkpshapecontainer;
pub mod hkpshapedisplaybuilder;
pub mod hkpsimulation;
pub mod hkpsphereboxagent;
pub mod hkpspherecapsuleagent;
pub mod hkpspheretriangleagent;
pub mod hkpstiffspringchaindata;
pub mod hkpstiffspringconstraintdata;
pub mod hkpstorageextendedmeshshape;
pub mod hkpworldmemoryutil;
pub mod hkpworldmemoryviewer;
pub mod hkpworldoperationutil;
pub mod hkreferencedobject;
pub mod hkrotation;
pub mod hkserverdebugdisplayhandler;
pub mod hkserverprocesshandler;
pub mod hksingleton;
pub mod hksocket;
pub mod hksolverallocator;
pub mod hkstaticclassnameregistry;
pub mod hkstatisticscollectorutil;
pub mod hkstatisticsprocess;
pub mod hkstdiostreamreader;
pub mod hkstring;
pub mod hkstringbuf;
pub mod hkstringptr;
pub mod hksystemclock;
pub mod hktransform;
pub mod hkwin32thread;
pub mod hkxanimatedmatrixclass;
pub mod hkxvertexvectordatachannelclass;
pub mod signedquaternion;
pub mod support_101_a_new_pointer_gains_a_reference_and_the_old_one_loses_one;
pub mod support_101_runs_the_callee_unless_the_object_is_null;
pub mod support_102_fill_copies_the_columns_to_their_slots;
pub mod support_102_hk_memory_resource_handle_external_link_cleanup_loaded_object;
pub mod support_102_stores_the_vtable_and_runs_the_finish_only_when_finishing;
pub mod support_113_appends_and_grows_when_full;
pub mod support_113_appends_cleared_elements;
pub mod support_113_stores_the_word_in_the_new_bytes;
pub mod support_115_stores_the_vtables_and_frees_with_the_size;
pub mod support_116_found_attribute_copies_its_vector;
pub mod support_116_plain_constructor_builds_the_empty_string;
pub mod support_116_router_thunk_returns_the_router;
pub mod support_21_a_key_in_the_chain_gives_its_16_bit_value_only;
pub mod support_21_a_missing_array_changes_nothing;
pub mod support_21_a_zero_counter_only_flushes_for_a_clear_flag_and_a_non_empty_list;
pub mod support_21_builds_the_object_after_a_successful_allocation;
pub mod support_21_clears_the_slot_without_a_call_when_nothing_is_held;
pub mod support_21_copies_the_two_words_of_the_inner_object;
pub mod support_21_destructor_stores_the_vtable_releases_the_buffer_and_frees_on_request;
pub mod support_21_runs_the_base_constructor_then_stores_the_vtable;
pub mod support_21_stores_the_vtable_counts_down_and_runs_the_collision_object_body;
pub mod support_21_the_resize_thunk_multiplies_the_count_by_four;
pub mod support_21_the_second_routine_stores_the_vtable_and_continues;
pub mod support_90_a_count_of_zero_moves_nothing;
pub mod support_90_container_thunk_resets_the_tables_and_frees_the_shape_block;
pub mod support_90_hk_ostream_construct;
pub mod support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word;
pub mod support_90_own_records_are_copied_where_flagged;
pub mod support_90_small_magnitudes_call_the_library_and_large_ones_clamp;
pub mod support_91_first_marker_sets_the_owner_by_mode;
pub mod support_91_query_builds_the_records_and_runs_both_casts;
pub mod support_91_the_first_non_zero_answer_is_returned;
pub mod support_91_two_mirrored_entries_are_replaced_with_reference_counting;
pub mod support_92_adds_an_agent_when_the_pair_table_says_so;
pub mod support_92_copies_the_source_and_fills_the_array_with_ones;
pub mod support_92_fills_the_block;
pub mod support_92_fills_the_block_and_copies_the_shape_data;
pub mod support_92_fills_the_block_and_copies_the_shape_data_group_105;
pub mod support_92_fills_the_block_and_copies_the_shape_data_group_109;
pub mod support_92_fills_the_block_group_107;
pub mod support_92_fills_the_block_group_111;
pub mod support_92_fills_the_block_group_113;
pub mod support_92_frees_the_block_only_when_bit_zero_is_set;
pub mod support_92_hands_the_object_to_the_callee;
pub mod support_92_sets_the_buffer_and_swaps_the_separators;
pub mod support_92_sizes_the_array_to_the_cell_triangles;
pub mod support_92_skips_the_copy_without_a_buffer;
pub mod support_92_thin_box_motion_constructor_sets_vtable_and_type;
pub mod support_93_asks_both_shapes_with_the_outermost_parents;
pub mod support_93_copies_the_pointer_and_adds_a_reference;
pub mod support_93_registers_the_nineteen_pairs;
pub mod support_93_releases_the_object_and_destructs_both_strings;
pub mod support_93_runs_the_base_and_sets_the_vtable_for_a_non_null_object;
pub mod support_94_inserts_a_zero_third_word;
pub mod support_94_makes_the_block_and_stores_the_answer;
pub mod support_94_replaces_a_range_within_the_capacity;
pub mod support_94_replaces_the_first_or_every_match;
pub mod support_95_answers_the_registered_process_id;
pub mod support_95_answers_the_registered_process_id_group_146;
pub mod support_95_keeps_an_entity_of_a_derived_class_and_takes_a_reference;
pub mod support_96_elements_below_two_are_released_and_replaced_by_the_last;
pub mod support_96_listener_thunks_pass_this_plus_8_or_null;
pub mod support_96_the_accessor_is_set_up_with_the_first_word_and_the_class;
pub mod support_96_the_island_flags_are_masked_and_the_split_gets_an_empty_array;
pub mod support_96_the_member_is_passed_to_the_size_function;
pub mod support_96_world_added_thunk_passes_this_plus_8_or_null;
pub mod support_97_stores_the_vtables_and_frees_0x20_bytes;
pub mod support_97_the_agents_are_visited_with_the_callback;
pub mod support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb;
pub mod support_97_the_first_table_is_filled_and_registered_as_job_type_two;
pub mod support_97_the_listener_functions_pass_this_plus_8_or_null;
pub mod support_98_every_object_with_a_word_is_told_its_value;
pub mod support_98_runs_the_callee_on_a_non_null_object;
pub mod support_98_stores_the_vtable_and_constructs_the_member;
pub mod support_98_the_track_is_cleared_and_given_its_first_sector;
pub mod support_99_allocates_and_initialises_the_block;
pub mod support_99_hk_debug_display_process_ctor;
pub mod weaponobject;

use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

pub mod layouts;

const SCOPE_WORD: u32 = 0x2b4;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
fn increment_count(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}
fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}
