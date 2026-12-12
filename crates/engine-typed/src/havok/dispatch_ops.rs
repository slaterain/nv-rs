//! Havok SDK operations grouped by their original source units.
pub mod bhkdashpotaction;
pub mod bhkentitylistener;
pub mod bhkextendedmeshshape;
pub mod bhkextradata;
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
pub mod bhknicollisionobject;
pub mod bhknitristripsshape;
pub mod bhkorienthingedbodyaction;
pub mod bhkpackednitristripsshape;
pub mod bhkprismaticconstraint;
pub mod bhkragdollconstraint;
pub mod bhkragdollcontroller;
pub mod bhkragdolllimitsconstraint;
pub mod bhkragdollpenetrationutil;
pub mod bhkragdolltemplate;
pub mod bhkrefobject;
pub mod bhkrigidbody;
pub mod bhkrigidbodyt;
pub mod bhkserializable;
pub mod bhkshape;
pub mod bhkshapecollection;
pub mod bhkshapephantom;
pub mod bhksphererepshape;
pub mod bhkspringaction;
pub mod bhkstream;
pub mod bhkutilfunctions;
pub mod bhkworld;
pub mod hkadeltacompressedanimation;
pub mod hkafootstepanalysisinfo;
pub mod hkameshbinding;
pub mod hkaragdollinstance;
pub mod hkarraystreamwriter;
pub mod hkaskeletonmapper;
pub mod hkaskeletonmapperutils;
pub mod hkasplinecompressedanimation;
pub mod hkatrackanalysis;
pub mod hkatwojointsiksolver;
pub mod hkawaveletcompressedanimation;
pub mod hkbinarypackfilewriter;
pub mod hkbinarytagfilereader;
pub mod hkbinarytagfilewriter;
pub mod hkbsdsocket;
pub mod hkbufferedstreamreader;
pub mod hkbufferedstreamwriter;
pub mod hkbuiltintyperegistry;
pub mod hkclassmember;
pub mod hkclassupdate;
pub mod hkcolor;
pub mod hkcpujobthreadpool;
pub mod hkcrc32streamwriter;
pub mod hkdataobjectdict;
pub mod hkdataobjectnative;
pub mod hkdataobjectutil;
pub mod hkdebugdisplay;
pub mod hkdefaulterror;
pub mod hkdisplaycone;
pub mod hkdisplaygeometry;
pub mod hkdisplaysemicircle;
pub mod hkdisplayserializeistream;
pub mod hkfreelist;
pub mod hkfreelistallocator;
pub mod hkfreelistmemorysystem;
pub mod hkgeometryprocessing;
pub mod hkgeometryutility;
pub mod hkgpconvexhull;
pub mod hkgpmesh;
pub mod hkgsk;
pub mod hkinspectprocess;
pub mod hkjobqueue;
pub mod hkkdtree;
pub mod hkkdtreebuilder;
pub mod hkkdtreebuildingutils;
pub mod hklargeblockallocator;
pub mod hkleakdetectallocator;
pub mod hkliquidaction;
pub mod hklocalframe;
pub mod hkmap;
pub mod hkmatrix3;
pub mod hkmemorymeshshape;
pub mod hkmemorysystem;
pub mod hkmemutil;
pub mod hkmonitorstream;
pub mod hkmonitorstreamanalyzer;
pub mod hknativepackfileutils;
pub mod hknitristripsshape;
pub mod hkoarchive;
pub mod hkobjectresource;
pub mod hkorienthingedbodyaction;
pub mod hkostream;
pub mod hkp1dbilateralconstraintbuildjacobian;
pub mod hkpaabbphantom;
pub mod hkpaabbtreeworldmanager;
pub mod hkpackednitristripsshape;
pub mod hkpackfiledata;
pub mod hkpackfilewriter;
pub mod hkpagent1nmachineprocess;
pub mod hkpagentregisterutil;
pub mod hkpangulardashpotaction;
pub mod hkpballgun;
pub mod hkpballsocketchaindata;
pub mod hkpbinaryaction;
pub mod hkpboxboxmanifold;
pub mod hkpboxshape;
pub mod hkpbroadphase;
pub mod hkpbroadphaseviewer;
pub mod hkpcollidable;
pub mod hkpcollisiondispatcher;
pub mod hkpconstraintatom;
pub mod hkpconstraintatomutil;
pub mod hkpconstraintcallbackutil;
pub mod hkpconstraintchaininstance;
pub mod hkpconstraintcollisionfilter;
pub mod hkpconstraintinstance;
pub mod hkpconstraintsolversetup;
pub mod hkpconstraintutils;
pub mod hkpconstraintviewer;
pub mod hkpcontinuoussimulation;
pub mod hkpconvexlistagent3;
pub mod hkpconvexpenetrationutil;
pub mod hkpconvexpiecestreamdataclass;
pub mod hkpconvexverticesconnectivityclass;
pub mod hkpconvexverticesshape;
pub mod hkpcpuagentsectorjob;
pub mod hkpcylindershape;
pub mod hkpentity;
pub mod hkpextendedmeshshape;
pub mod hkpgenericconstraintdata;
pub mod hkpgsk;
pub mod hkpgskfagent;
pub mod hkpkeyframedrigidmotion;
pub mod hkplinearparametriccurve;
pub mod hkplinearparametriccurveclass;
pub mod hkplinkedcollidable;
pub mod hkplistagent;
pub mod hkpmalleableconstraintdata;
pub mod hkpmeshweldingutility;
pub mod hkpmidphaseviewer;
pub mod hkpmoppaabbcastvirtualmachine;
pub mod hkpmoppagent;
pub mod hkpmoppbvtreeshape;
pub mod hkpmoppcachedshapemediator;
pub mod hkpmoppcodegenerator;
pub mod hkpmoppcompiler;
pub mod hkpmoppdefaultassembler;
pub mod hkpmoppdefaultsplitter;
pub mod hkpmopplongrayvirtualmachine;
pub mod hkpmotion;
pub mod hkpmousepickingviewer;
pub mod hkpmultithreadedsimulation;
pub mod hkppaircollisionfilter;
pub mod hkpphantom;
pub mod hkpphysicssystem;
pub mod hkpphysicssystemwithcontacts;
pub mod hkppointtopathconstraintdata;
pub mod hkppoweredchaindata;
pub mod hkppredgskagent3;
pub mod hkpprismaticconstraintdata;
pub mod hkpshapeinfoclass;
pub mod hkpshapephantom;
pub mod hkpsimpleconstraintutil;
pub mod hkpsimplecontactconstraintdata;
pub mod hkpsimpleshapephantom;
pub mod hkpsimpleworldraycaster;
pub mod hkpsimulation;
pub mod hkpsimulationisland;
pub mod hkpsimulationislandviewer;
pub mod hkpsolver;
pub mod hkpsolvercheck;
pub mod hkpsphereboxagent;
pub mod hkpstiffspringchaindata;
pub mod hkpstorageextendedmeshshape;
pub mod hkpstoragemeshshape;
pub mod hkpstoragesampledheightfieldshape;
pub mod hkptransformagent;
pub mod hkptransformshape;
pub mod hkptriangleshape;
pub mod hkptypedbroadphasedispatcher;
pub mod hkpweldingviewer;
pub mod hkpworldagentutil;
pub mod hkpworldconstraintutil;
pub mod hkpworldlinearcaster;
pub mod hkpworldmemoryutil;
pub mod hkpworldmemoryviewer;
pub mod hkpworldobject;
pub mod hkpworldoperationutil;
pub mod hkpworldviewerbase;
pub mod hkreferencedobject;
pub mod hkrelocationinfo;
pub mod hkserializeutil;
pub mod hkserverprocesshandler;
pub mod hksolverallocator;
pub mod hkstacktracer;
pub mod hkstatisticscollector;
pub mod hkstatisticscollectorutil;
pub mod hkstatisticsprocess;
pub mod hkstdiostreamreader;
pub mod hkstdiostreamwriter;
pub mod hkstopwatch;
pub mod hkstring;
pub mod hkstringbuf;
pub mod hkstringmap;
pub mod hkstringptr;
pub mod hkstructurelayout;
pub mod hkswepttransformutil;
pub mod hkthreadmemory;
pub mod hkvector4;
pub mod hkversionpatchmanager;
pub mod hkversionutil;
pub mod hkvisualdebugger;
pub mod hkwin32criticalsection;
pub mod hkwin32semaphore;
pub mod hkxattributegroup;
pub mod hkxattributeholder;
pub mod hkxenvironment;
pub mod hkxindexbufferclass;
pub mod hkxmaterial;
pub mod hkxmaterialshaderclass;
pub mod hkxmaterialshaderset;
pub mod hkxmesh;
pub mod hkxmeshsectionclass;
pub mod hkxnode;
pub mod hkxnodeclass;
pub mod hkxnodeselectionsetclass;
pub mod hkxscene;
pub mod hkxskinbindingclass;
pub mod hkxsparselyanimatedboolclass;
pub mod hkxsparselyanimatedenumclass;
pub mod hkxsparselyanimatedstringclass;
pub mod hkxtextureinplaceclass;
pub mod hkxvertexbuffer;
pub mod signedquaternion;
pub mod support_101_the_record_copy_moves_seventeen_words_and_returns_this;
pub mod support_101_world_removed_removes_the_post_simulation_listener;
pub mod support_102_mode_zero_writes_the_vtable_only;
pub mod support_102_rewrites_the_vtables_and_frees_on_request;
pub mod support_102_stores_the_vtables_and_frees_on_bit_zero;
pub mod support_113_appends_zero_bytes;
pub mod support_113_calls_the_member_function_and_returns_this;
pub mod support_113_calls_the_table_entry;
pub mod support_113_counts_every_node_below;
pub mod support_113_quantised_box_takes_the_largest_triple_values;
pub mod support_113_releases_the_array;
pub mod support_113_releases_the_objects_and_the_array;
pub mod support_113_remove_answers_its_out_pointer;
pub mod support_113_sift_down_moves_the_larger_child_up;
pub mod support_113_source_sets_the_byte_after_the_base_constructor;
pub mod support_113_stages_depend_on_the_mode;
pub mod support_113_swaps_two_and_four_byte_values;
pub mod support_113_the_layer_filter_answers_its_out_pointer;
pub mod support_113_writes_the_vtable_and_runs_the_string_function;
pub mod support_116_array_destructor_releases_and_frees_an_owned_block;
pub mod support_116_assigns_pointers_and_arrays_with_reference_counts;
pub mod support_116_bit_test_answers_its_out_pointer;
pub mod support_116_destructor_frees_an_owned_block_only;
pub mod support_116_insert_shifts_the_tail_by_32_byte_elements;
pub mod support_116_stores_the_vtable_and_returns_this;
pub mod support_116_tail_call_uses_the_node_at_0x14;
pub mod support_116_text_constructor_passes_the_text_on;
pub mod support_116_vtable_only_function_returns_this;
pub mod support_21_a_record_copy_follows_the_chains;
pub mod support_90_constructor_writes_the_final_table_words;
pub mod support_90_constructor_writes_the_final_tables_and_numbers;
pub mod support_90_hk_err_stream_construct;
pub mod support_90_hk_ostream_destruct;
pub mod support_90_single_cast_places_the_position;
pub mod support_90_transform_is_built_from_the_product_and_the_translation;
pub mod support_91_a_row_and_a_column_are_replaced;
pub mod support_91_checks_are_toggled_by_bit_fifteen;
pub mod support_91_constructs_and_registers_with_the_owner;
pub mod support_91_doubling_uses_the_size_or_one;
pub mod support_91_helper_constructor_and_destructors;
pub mod support_91_initialiser_fills_the_pointer_table_and_the_tables;
pub mod support_91_writes_the_table_words;
pub mod support_92_fills_the_function_words;
pub mod support_92_is_the_depth_of_the_hierarchy;
pub mod support_92_notifies_for_each_used_slot_and_clears_it;
pub mod support_92_prepares_the_object;
pub mod support_92_sets_count_vtables_and_link;
pub mod support_93_counts_the_indices_of_the_layouts;
pub mod support_93_destructs_the_elements_then_frees_the_block;
pub mod support_93_fills_the_record;
pub mod support_93_fills_the_record_group_128;
pub mod support_93_fills_the_record_group_130;
pub mod support_93_runs_the_string_function_on_both_members;
pub mod support_93_with_no_keys_returns_this_without_checking;
pub mod support_93_writes_the_vtable_word;
pub mod support_94_copies_the_pointers_and_adds_a_reference_to_each;
pub mod support_94_destroys_the_elements_and_frees_the_three_arrays;
pub mod support_94_finds_a_character_below_the_end;
pub mod support_94_reserves_twice_the_capacity_or_the_new_size;
pub mod support_94_stores_the_vtables_and_registers_with_each_world;
pub mod support_94_stores_the_vtables_and_the_flag_byte;
pub mod support_95_removes_the_entities_of_the_world_from_the_map;
pub mod support_95_removes_the_listeners_and_notifies_slot_8;
pub mod support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity;
pub mod support_95_runs_the_base_constructor_and_stores_the_vtables;
pub mod support_95_sets_up_the_mouse_picking_viewer;
pub mod support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity;
pub mod support_96_constructor_sets_the_vtables_and_registers_with_every_world;
pub mod support_96_jump_thunk_passes_both_words_to_the_decomposition;
pub mod support_96_runs_the_base_constructor_and_stores_the_vtables;
pub mod support_96_stores_the_vtables_and_registers_with_each_world;
pub mod support_97_an_inner_node_takes_the_union_of_its_children_and_tags_them;
pub mod support_97_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word;
pub mod support_97_the_parent_takes_larger_first_words_and_smaller_second_words;
pub mod support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction;
pub mod support_97_the_tracer_cleans_up_the_library_and_restores_the_base_vtable;
pub mod support_98_a_segment_entry_that_passes_writes_its_output_record;
pub mod support_98_a_zero_flag_changes_nothing;
pub mod support_98_the_constructors_and_the_destructor_keep_the_reader_referenced;
pub mod support_98_the_destructor_chain_ends_with_the_mesh_vtables;
pub mod support_98_the_function_table_is_filled;
pub mod support_98_the_word_is_cleared_and_the_base_vtable_stored;
pub mod support_99_a_block_with_all_its_elements_free_is_taken_whole;
pub mod support_99_hk_debug_display_process_dtor;
pub mod support_99_the_archive_destructor_releases_its_reader;
pub mod track_arrays;
pub mod weaponobject;

use engine_core::Engine;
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
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn load_vec_wrapping(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("four lanes")))
    })
}
fn store_vec_wrapping(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("four lanes")),
            *part,
        );
    }
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}

pub mod layouts;

pub mod hkpspheresphereagent;
