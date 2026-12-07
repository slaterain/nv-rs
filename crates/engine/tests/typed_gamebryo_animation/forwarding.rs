//! Compare the arguments and results of the animation tail calls.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::{forwarding, ANIMATION};

/// The forwarding functions' inputs: the object's word.
const FORWARD: [Input; 1] = [Input::Of(&[0x100, 2, 0xffff_ffff])];

/// A forwarding function's call: an object at the first argument, the target registered to
/// answer the object's word, and `arity` words in all.
fn forward(e: &mut Engine, case: &Case, target: u32, arity: u32) -> Vec<u32> {
    let object = e.mem.alloc(4);
    e.mem.set_u32(object, case.word(0));
    e.register(target, |e, args| e.mem.u32(args[0]).into_ret());
    let mut args = vec![object];
    args.extend((1..arity).map(|i| 0x1234_5670 + i));
    args
}

#[test]
#[rustfmt::skip]
fn forwards_arguments_and_result() {
    Diff::new(entry!(0x00a4_0a10, forwarding::bs_blend_tread_transf_interpolator_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_7ec0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_2fc0, forwarding::bs_blend_tread_transf_interpolator_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_7980, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_2fd0, forwarding::bs_blend_tread_transf_interpolator_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_6fd0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_3330, forwarding::bs_blend_tread_transf_interpolator_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a7_24d0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_4ce0, forwarding::bs_frustum_fov_controller_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_9010, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_4cf0, forwarding::bs_frustum_fov_controller_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_9030, 2)).run().assert_same();
    Diff::new(entry!(0x00a9_5ca0, forwarding::bs_grab_ik_note_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a7_24d0, 2)).run().assert_same();
    Diff::new(entry!(0x00a3_5840, forwarding::bs_multi_target_tread_transf_controller_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a2_f910, 2)).run().assert_same();
    Diff::new(entry!(0x00a3_5870, forwarding::bs_multi_target_tread_transf_controller_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00c2_7120, 2)).run().assert_same();
    Diff::new(entry!(0x00a3_5880, forwarding::bs_multi_target_tread_transf_controller_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00c2_83f0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_3a70, forwarding::bs_rot_accum_transf_interpolator_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_f7b0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_3a80, forwarding::bs_rot_accum_transf_interpolator_register_streamables(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_f870, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_3a90, forwarding::bs_rot_accum_transf_interpolator_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_f8a0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_3aa0, forwarding::bs_rot_accum_transf_interpolator_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_f8d0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_3340, forwarding::bs_tread_transf_interpolator_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00c8_5800, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_0aa0, forwarding::fn_00a40aa0(Ptr, Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_7510, 3)).run().assert_same();
    Diff::new(entry!(0x00a5_7c00, forwarding::ni_bool_interp_controller_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_9010, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_7c10, forwarding::ni_bool_interp_controller_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_9030, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_14d0, forwarding::ni_bool_timeline_interpolator_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a7_24d0, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_2ce0, forwarding::ni_bool_timeline_interpolator_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_3600, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_2cf0, forwarding::ni_bool_timeline_interpolator_register_streamables(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_c5b0, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_2d00, forwarding::ni_bool_timeline_interpolator_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_3680, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_2d10, forwarding::ni_bool_timeline_interpolator_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_3220, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_eb00, forwarding::ni_color_extra_data_controller_register_streamables(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7100, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_faf0, forwarding::ni_color_extra_data_controller_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_71e0, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_7c70, forwarding::ni_float_interp_controller_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_8f80, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_eaf0, forwarding::ni_floats_extra_data_point3_controller_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7630, 2)).run().assert_same();
    Diff::new(entry!(0x00a8_8a40, forwarding::ni_interpolator_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_d610, 2)).run().assert_same();
    Diff::new(entry!(0x00aa_0ac0, forwarding::ni_key_based_interpolator_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_d610, 2)).run().assert_same();
    Diff::new(entry!(0x00aa_1000, forwarding::ni_key_based_interpolator_copy_members(Ptr, Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_d450, 3)).run().assert_same();
    Diff::new(entry!(0x00a4_cf40, forwarding::ni_light_dimmer_controller_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a3_8f80, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_8550, forwarding::ni_roll_controller_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7970, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_8560, forwarding::ni_roll_controller_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7a70, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_8570, forwarding::ni_roll_controller_register_streamables(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7ad0, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_8580, forwarding::ni_roll_controller_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7b00, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_8590, forwarding::ni_roll_controller_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_7b20, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_7350, forwarding::ni_sequence_stream_helper_load_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_c080, 2)).run().assert_same();
    Diff::new(entry!(0x00a4_7360, forwarding::ni_sequence_stream_helper_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_c0e0, 2)).run().assert_same();
    Diff::new(entry!(0x00a5_d7b0, forwarding::ni_sequence_stream_helper_save_binary(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_c5b0, 2)).run().assert_same();
    Diff::new(entry!(0x00a6_2130, forwarding::ni_sequence_stream_helper_register_streamables(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_c180, 2)).run().assert_same();
    Diff::new(entry!(0x00a6_2140, forwarding::ni_sequence_stream_helper_is_equal(Ptr, Ptr) -> bool)).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a5_c820, 2)).run().assert_same();
    Diff::new(entry!(0x00a3_5850, forwarding::ni_single_interp_controller_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00c9_a6b0, 2)).run().assert_same();
    Diff::new(entry!(0x00a9_af00, forwarding::ni_text_key_extra_data_link_object(Ptr, Ptr))).family(&ANIMATION).inputs(&FORWARD).setup(|e, case| forward(e, case, 0x00a7_b3b0, 2)).run().assert_same();
}
