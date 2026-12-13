//! Havok SDK operations grouped by their original source units.
pub mod bhknicollisionobject;
pub mod bhkposearray;
pub mod bhkutilfunctions;
pub mod constraint_step;
pub mod hkakeyframehierarchyutility;
pub mod hkaragdollinstance;
pub mod hkaskeletonutils;
pub mod hkasplinecompressedanimation;
pub mod hkasplinecompressedanimationctor;
pub mod hkawaveletcompressedanimation;
pub mod hkdisplayconvex;
pub mod hkdisplaycylinder;
pub mod hkdisplayplane;
pub mod hkdisplayserializeostream;
pub mod hkgeometryprocessing;
pub mod hkgeometryutility;
pub mod hkmatrix3;
pub mod hkpboxboxagent3;
pub mod hkpboxmotion;
pub mod hkpcylindershape;
pub mod hkpmoppagent;
pub mod hkpmoppraybundlevirtualmachine;
pub mod hkpmotorbuildjacobian;
pub mod hkpplaneshape;
pub mod hkppointtopathconstraintdata;
pub mod hkppoweredchaindata;
pub mod hkpsimpleconstraintutil;
pub mod hkpsimpleshapephantom;
pub mod hkpsimpleworldraycaster;
pub mod hkpsimulation;
pub mod hkpsimulationislandviewer;
pub mod hkpsolver;
pub mod hkpsolvergettoivelocities;
pub mod hkpspheremotion;
pub mod hkpstiffspringdrawer;
pub mod hkpstorageextendedmeshshape;
pub mod hkpstoragesampledheightfieldshape;
pub mod hkptriangleshape;
pub mod hkqstransform;
pub mod hkquaternion;
pub mod hkswepttransform;
pub mod support_101_a_vector_is_stored_at_the_indexed_slot;
pub mod support_101_the_callback_draws_every_island_between_two_records;
pub mod support_101_the_setter_copies_the_vectors_and_the_parameters;
pub mod support_101_the_setter_copies_the_vectors_and_the_parameters_group_49;
pub mod support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte;
pub mod support_102_the_support_point_of_the_difference_uses_both_shapes;
pub mod support_113_builds_the_grown_bounds;
pub mod support_113_first_faces_are_built_from_the_table;
pub mod support_113_identity_rotation_only_translates_the_position;
pub mod support_113_vector_is_copied_to_offset_0xe0;
pub mod support_116_constructor_merges_the_boxes_of_the_listed_objects;
pub mod support_116_frames_follow_the_flag_and_the_signed_offset;
pub mod support_116_gives_inverse_edge_lengths_and_the_normal_length;
pub mod support_116_heights_are_quantised_to_16_bits_by_truncation;
pub mod support_116_item_tail_call_picks_the_first_item_or_the_extra_one;
pub mod support_90_calc_size_for_spu_fills_the_entries;
pub mod support_90_scales_the_named_vectors_of_both_record_arrays;
pub mod support_92_keeps_the_constructed_object_when_the_holder_word_is_set;
pub mod support_92_transposes_and_takes_reciprocals_of_the_differences;
pub mod support_93_stores_the_frame_through_both_matrices;
pub mod support_96_axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks;
pub mod support_97_the_record_copy_moves_two_vectors_a_word_and_two_halves;
pub mod support_97_the_triple_product_of_three_vectors;
pub mod support_98_a_lane_is_all_ones_only_when_the_product_is_negative;
pub mod support_98_each_output_takes_the_new_value_only_in_the_masked_lanes;
pub mod support_98_the_signed_square_keeps_the_sign_of_the_weighted_sum;
pub mod support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored;
pub mod support_98_two_blocks_carry_the_coupling_into_the_second;
pub mod support_99_a_difference_exactly_at_the_limit_counts_as_different;
pub mod support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots;

use engine_core::Engine;
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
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
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
