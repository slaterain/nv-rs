//! Havok SDK operations grouped by their original source units.
pub mod bhkfixedconstraint;
pub mod bhkforcecontroller;
pub mod bhkgenericconstraint;
pub mod bhkhingeconstraint;
pub mod bhkhingelimitsconstraint;
pub mod bhkliquidaction;
pub mod bhkmultisphereshape;
pub mod bhkmultithreadedsystem;
pub mod bhknicollisionobject;
pub mod bhkragdollconstraint;
pub mod bhkragdollcontroller;
pub mod bhkragdollpenetrationutil;
pub mod bhkragdolltemplate;
pub mod bhkrigidbody;
pub mod bhkrigidbodyt;
pub mod bhkutilfunctions;
pub mod bhkworld;
pub mod hkaabbutil;
pub mod hkadeltacompressedanimation;
pub mod hkakeyframehierarchyutility;
pub mod hkaragdollinstance;
pub mod hkaragdollrigidbodycontroller;
pub mod hkaskeletonmapper;
pub mod hkaskeletonmapperutils;
pub mod hkatrackanalysis;
pub mod hkawaveletcompressedanimation;
pub mod hkbinarypackfilewriter;
pub mod hkbinarytagfilereader;
pub mod hkbinarytagfilewriter;
pub mod hkbsdsocket;
pub mod hkbufferedstreamwriter;
pub mod hkclassmember;
pub mod hkcpujobthreadpool;
pub mod hkdataobjectdict;
pub mod hkdataobjectnative;
pub mod hkdataobjectutil;
pub mod hkdebugdisplay;
pub mod hkdisplayplane;
pub mod hkdisplaysphere;
pub mod hkfreelist;
pub mod hkfreelistallocator;
pub mod hkgeometryprocessing;
pub mod hkgeometryutils;
pub mod hkgpconvexhull;
pub mod hkgpmesh;
pub mod hkinspectprocess;
pub mod hkjobqueue;
pub mod hkkdtree;
pub mod hkkdtreebuilder;
pub mod hkkdtreebuildingutils;
pub mod hklargeblockallocator;
pub mod hkleakdetectallocator;
pub mod hkmap;
pub mod hkmatrix3;
pub mod hkmemorysystem;
pub mod hkmemutil;
pub mod hkmonitorstreamanalyzer;
pub mod hknativepackfileutils;
pub mod hknitristripsshape;
pub mod hkobjectserialize;
pub mod hkpaabbtreeworldmanager;
pub mod hkpackfilewriter;
pub mod hkpagent1nmachine;
pub mod hkpboxboxagent;
pub mod hkpbuildjacobianfromatoms;
pub mod hkpbvtreestreamagent;
pub mod hkpcharactermovementutil;
pub mod hkpcollidecapsuleutil;
pub mod hkpcollisiondispatcher;
pub mod hkpconstraintatom;
pub mod hkpconstraintatomutil;
pub mod hkpconstraintdatacloningutil;
pub mod hkpconstraintdrawer;
pub mod hkpconstraintutils;
pub mod hkpconstraintviewer;
pub mod hkpcontactpointviewer;
pub mod hkpcontinuousgsk;
pub mod hkpcontinuoussimulation;
pub mod hkpconvexlistagent;
pub mod hkpcylindershape;
pub mod hkpentity;
pub mod hkpextendedmeshshape;
pub mod hkpgenericconstraintdata;
pub mod hkpgsk;
pub mod hkpgskbaseagent;
pub mod hkpgskcache;
pub mod hkpheightfieldagent;
pub mod hkplinearparametriccurve;
pub mod hkplistagent;
pub mod hkplistshape;
pub mod hkpmeshweldingutility;
pub mod hkpmoppcompiler;
pub mod hkpmoppdefaultassembler;
pub mod hkpmoppdefaultsplitter;
pub mod hkpmoppobbvirtualmachine;
pub mod hkpmultirayconvexagent;
pub mod hkppaircollisionfilter;
pub mod hkpphysicssystem;
pub mod hkppointtoplaneconstraintdata;
pub mod hkpprimitivedrawer;
pub mod hkpprojectilegun;
pub mod hkpshape;
pub mod hkpsimplecontactconstraintinfo;
pub mod hkpsimpleworldraycaster;
pub mod hkpsimulation;
pub mod hkpsolver;
pub mod hkpspheremotion;
pub mod hkpsphereshape;
pub mod hkptriangleshape;
pub mod hkpworldoperationutil;
pub mod hkquaternion;
pub mod hkserializeutil;
pub mod hkserverprocesshandler;
pub mod hksolverallocator;
pub mod hkstacktracer;
pub mod hkstatisticscollectorutil;
pub mod hkstring;
pub mod hkstringmap;
pub mod hkstringptr;
pub mod hkswepttransformutil;
pub mod hkunionfind;
pub mod hkversionutil;
pub mod hkvisualdebugger;
pub mod hkxattributegroup;
pub mod hkxattributeholder;
pub mod hkxvertexbuffer;
pub mod signedquaternion;
pub mod support_101_a_degenerate_triangle_clears_the_word_and_answers_true;
pub mod support_102_more_than_four_points_end_the_round_with_status_three;
pub mod support_113_closing_a_hole_builds_a_ring_of_faces;
pub mod support_113_copies_the_fields_and_leaves_the_gaps;
pub mod support_113_does_nothing_without_a_flag_or_entries;
pub mod support_113_next_key_with_a_zero_high_part_adds_one_below_the_limit;
pub mod support_116_builds_the_matrix_and_the_normal;
pub mod support_116_failed_pivots_return_one;
pub mod support_116_the_block_for_a_report_run_is_built_from_the_record;
pub mod support_90_a_count_of_zero_changes_nothing;
pub mod support_90_multiplies_two_quaternions;
pub mod support_90_quaternion_identity_and_half_turn;
pub mod support_92_adds_the_scaled_square_lengths;
pub mod support_92_fills_the_table_for_both_signs_of_the_angle;
pub mod support_92_grows_and_frees_a_deep_stack;
pub mod support_92_sorts_the_pairs_by_both_words;
pub mod support_92_sorts_the_pairs_by_unsigned_first_word;
pub mod support_93_adds_a_sub_part_with_16_bit_indices_and_byte_materials;
pub mod support_93_releases_and_replaces_the_non_zero_entries;
pub mod support_96_entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on;
pub mod support_97_kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job;
pub mod support_97_the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes;
pub mod support_97_weld_rewrites_the_vertices_and_drops_degenerate_triangles;
pub mod support_98_the_float_and_double_readers_store_what_the_number_reader_answers;
pub mod support_99_the_function_of_an_entry_is_called_with_the_argument;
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
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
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

pub mod layouts;

pub mod handle_pairs;
pub mod letter_case;
pub mod mopp_container;
