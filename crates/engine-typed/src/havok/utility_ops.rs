//! Havok SDK operations grouped by their original source units.
pub mod hkafootstepanalysisinfo;
pub mod hkarraystreamwriter;
pub mod hkdataobjectdict;
pub mod hkgpconvexhull;
pub mod hkgpmesh;
pub mod hkinspectprocess;
pub mod hkmonitorstreamanalyzer;
pub mod hkpaabbtreeworldmanager;
pub mod hkpbvtreestreamagent;
pub mod hkpcollectioncollectionagent3;
pub mod hkpcollidecapsuleutil;
pub mod hkpcompressedsampledheightfieldshape;
pub mod hkpconstrainedsystemfilterclass;
pub mod hkpconvexradiusbuilder;
pub mod hkpconvexradiusviewer;
pub mod hkpcpuworldraycastjob;
pub mod hkpdisableentitycollisionfilterclass;
pub mod hkpdisplaybindingdataclass;
pub mod hkpheightfieldagent;
pub mod hkphingeconstraintdata;
pub mod hkpinertiatensorcomputer;
pub mod hkplimitedhingeconstraintdata;
pub mod hkpsavecontactpointsendianutil;
pub mod hkpsavecontactpointsutil;
pub mod hkpserializeddisplaymarkerlistclass;
pub mod hkpshapedisplayviewer;
pub mod hkpspherecapsuleagent;
pub mod hkpspheretriangleagent;
pub mod hkpspringaction;
pub mod hkxvertexbuffer;
pub mod support_102_deleting_destructor;
pub mod support_102_hands_the_object_to_and_answers_its_result;
pub mod support_114_vector_set_stores_the_four_components_and_quiets_nans;
pub mod support_116_clip_against_plane;
pub mod support_91_writes_vtables_and_calls_on_bit_zero;
pub mod support_92_builds_the_record_and_calls;
pub mod support_92_builds_the_records_and_calls;
pub mod support_92_calls_on_a_non_null_object;
pub mod support_92_passes_the_record_to;
pub mod support_93_finds_the_entry_and_calls;
pub mod support_93_hands_the_object_to_and_answers_its_result;
pub mod support_95_and_answer_the_registered_process_ids;
pub mod support_95_and_run_the_callbacks_on_this_minus_0x20;
pub mod support_95_and_run_the_callbacks_on_this_minus_0x20_group_24;
pub mod support_95_runs_for_each_world_on_this_minus_8;
pub mod support_95_runs_for_each_world_on_this_minus_8_group_22;
pub mod support_96_and_pass_the_adjusted_listener;
pub mod support_96_thunk_adds_the_world_to_the_viewer_at_minus_0x20;
pub mod support_97_the_first_cast_records_the_query_and_hands_the_box;
pub mod support_98_hands_its_last_two_words_to;
pub mod support_98_triangle_from_first_vertex;
pub mod support_99_hk_server_debug_display_handler_update_geometry;

use engine_core::Engine;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

pub mod layouts;
