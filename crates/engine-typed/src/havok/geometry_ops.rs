//! Havok SDK operations grouped by their original source units.
pub mod bhkliquidaction;
pub mod bhkplaneshape;
pub mod bhkshape;
pub mod hkaprocessflyingcolors;
pub mod hkbasetypes;
pub mod hkbinarytagfilereader;
pub mod hkbinarytagfilewriter;
pub mod hkdataobjectutil;
pub mod hklocalframe;
pub mod hkmap;
pub mod hkmonitorstreamanalyzer;
pub mod hkpballgun;
pub mod hkpboxshape;
pub mod hkpcompressedmeshshape;
pub mod hkpconstraintdatacloningutil;
pub mod hkpconvexlistagent;
pub mod hkpconvexverticesshape;
pub mod hkpcpuworldraycastjob;
pub mod hkpcylindershape;
pub mod hkpdisableentitycollisionfilter;
pub mod hkpfirstpersongun;
pub mod hkpgsk;
pub mod hkphavoksnapshot;
pub mod hkplinearparametriccurve;
pub mod hkpmeshweldingutility;
pub mod hkpmoppkdopgeometriesvirtualmachine;
pub mod hkpmountedballgun;
pub mod hkpmultirayconvexagent;
pub mod hkpmultirayshape;
pub mod hkpmultisphereagent;
pub mod hkpmultisphereshape;
pub mod hkpmultithreadedsimulation;
pub mod hkpphantomdisplayviewer;
pub mod hkpphysicsdata;
pub mod hkpprismaticconstraintdata;
pub mod hkppulleyconstraintdata;
pub mod hkpsavecontactpointsendianutil;
pub mod hkpshapedisplayviewer;
pub mod hkpsphereshape;
pub mod hkpstoragesampledheightfieldshape;
pub mod hkptriangleshape;
pub mod hkpvehicledefaultanalogdriverinput;
pub mod hkpvehiclelinearcastwheelcollide;
pub mod hkpworldoperationutil;
pub mod hkqstransform;
pub mod hkserializeutil;
pub mod hksolverallocator;
pub mod hkstacktracer;
pub mod hkstring;
pub mod hkstringmap;
pub mod support_113_copies_the_vector_into_every_named_slot;
pub mod support_113_position_inside_a_run_gives_the_parity_or_the_run_end;
pub mod support_116_two_corners_are_rejected_and_the_first_positive_weight_is_returned;
pub mod support_116_two_sided_triangle_pairs_every_edge;
pub mod support_90_flag_turns_a_zero_float_into_one;
pub mod support_92_is_true_for_an_empty_array_and_quiet_motions;
pub mod support_94_walk;
pub mod support_95_finds_the_largest_component_and_adds_3_when_it_is_positive;
pub mod support_96_linear_info_normalises_the_difference_of_the_points;
pub mod support_97_close_vertices_are_welded_into_the_first_of_their_group;
pub mod support_98_a_second_list_query_meets_the_first_lists_groups;
pub mod support_98_the_first_entry_is_written_with_its_vertices_in_the_tables;
pub mod support_98_the_mode_picks_the_first_float_and_mode_one_the_third_word;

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
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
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

pub mod layouts;
