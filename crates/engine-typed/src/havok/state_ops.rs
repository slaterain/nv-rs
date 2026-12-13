//! Havok SDK operations grouped by their original source units.
pub mod bhkextendedmeshshape;
pub mod bhkextradata;
pub mod bhkfixedconstraint;
pub mod bhkliquidaction;
pub mod bhkmoppbvtreeshape;
pub mod bhkmotoraction;
pub mod bhkmousespringaction;
pub mod bhkmultisphereshape;
pub mod bhknicollisionobject;
pub mod bhknitristripsshape;
pub mod bhkpackednitristripsshape;
pub mod bhkpositionconstraintmotor;
pub mod bhkragdollconstraint;
pub mod bhkragdollcontroller;
pub mod bhkserializable;
pub mod bhkshape;
pub mod bhkspcollisionobject;
pub mod bhksphereshape;
pub mod bhkspringaction;
pub mod bhkspringdamperconstraintmotor;
pub mod bhkstiffspringconstraint;
pub mod bhkworld;
pub mod hkapose;
pub mod hkaragdollinstance;
pub mod hkarraystreamwriter;
pub mod hkaskeletonmapper;
pub mod hkbuiltintyperegistry;
pub mod hkdataobjectnative;
pub mod hkdisplaycylinder;
pub mod hkfreelistallocator;
pub mod hkfreelistmemorysystem;
pub mod hkgeometryprocessing;
pub mod hkkdtreebuildingutils;
pub mod hklargeblockallocator;
pub mod hkleakdetectallocator;
pub mod hkliquidaction;
pub mod hklocalframe;
pub mod hkmatrix3;
pub mod hkmemoryrouter;
pub mod hkmemorystreamreader;
pub mod hkmonitorstream;
pub mod hknitristripsshape;
pub mod hkoarchive;
pub mod hkp1dbilateralconstraintbuildjacobian;
pub mod hkpackednitristripsshape;
pub mod hkpackfilewriter;
pub mod hkpallcdbodypaircollector;
pub mod hkpbroadphase;
pub mod hkpbroadphaseviewer;
pub mod hkpcharactermotion;
pub mod hkpcollidable;
pub mod hkpconstraintchaininstanceaction;
pub mod hkpconvexlistagent3;
pub mod hkpentity;
pub mod hkpextendedmeshshape;
pub mod hkpgenericconstraintdata;
pub mod hkplistagent;
pub mod hkpmalleableconstraintdata;
pub mod hkpmidphaseviewer;
pub mod hkpmoppagent;
pub mod hkpmoppcompiler;
pub mod hkpmoppraybundlevirtualmachine;
pub mod hkpmotion;
pub mod hkpmultithreadedsimulation;
pub mod hkppredgskcylinderagent3;
pub mod hkpsimpleshapephantom;
pub mod hkpsimulationisland;
pub mod hkpspringdamperconstraintmotor;
pub mod hkpworldoperationutil;
pub mod hkrotation;
pub mod hkstatisticsprocess;
pub mod hkstringmap;
pub mod hksystemmemoryblockserver;
pub mod hktransform;
pub mod support_101_the_thunks_forward_to_the_query;
pub mod support_21_a_known_body_is_not_added;
pub mod support_21_copies_the_float_and_clears_the_array_even_without_entries;
pub mod support_21_creates_the_block_and_tells_the_parent;
pub mod support_21_folds_the_transformed_points_and_grows_the_box;
pub mod support_21_frees_the_three_blocks_in_order;
pub mod support_21_reads_the_data_size_into_a_temporary_buffer;
pub mod support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five;
pub mod support_90_cast_ray_with_collector_builds_the_body_record;
pub mod support_91_grow_moves_the_elements_and_frees_an_owned_block;
pub mod support_92_inserts_in_the_middle_without_growing;
pub mod support_93_and_copy_the_vectors_out;
pub mod support_94_convert_vertex_ids_asks_the_child_named_by_the_high_byte;
pub mod support_94_hands_each_child_a_body_record;
pub mod support_95_registers_the_phantoms_process_and_keeps_its_id;
pub mod support_96_listener_thunks_pass_this_plus_8_or_null;
pub mod support_96_locators_follow_both_kinds_of_wrapper;
pub mod support_96_queued_operation_or_direct_notification_depends_on_the_worlds_word;
pub mod support_97_reorders_its_words;
pub mod support_97_the_listener_functions_pass_this_plus_8_or_null;
pub mod support_98_builds_the_object_and_constructs_its_member;
pub mod support_98_six_words_are_copied_to_the_two_offsets;
pub mod support_98_the_unit_defaults_and_the_word_copy;
pub mod weaponobject;

pub mod hkpconstraintutils;
pub mod hkpmountedballgun;
pub mod support_113_constructs_the_collection;
pub mod support_113_sets_the_identity_then_calls;
pub mod support_113_sets_up_the_object;
pub mod support_116_wider_acceptors_pass_all_their_words;

use engine_core::Engine;
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

pub mod layouts;
