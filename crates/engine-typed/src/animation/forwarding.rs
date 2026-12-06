//! Animation methods that forward their arguments to a base implementation.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

// Typed from 00a40a10
pub fn bs_blend_tread_transf_interpolator_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7ec0, &args![this, stream]);
}

// Typed from 00a42fc0
pub fn bs_blend_tread_transf_interpolator_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_7980, &args![this, stream]);
}

// Typed from 00a42fd0
pub fn bs_blend_tread_transf_interpolator_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a3_6fd0, &args![this, other]).bool()
}

// Typed from 00a43330
pub fn bs_blend_tread_transf_interpolator_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00a9_5ca0,
        bs_grab_ik_note_link_object(e, this, stream)
    );
}

// Typed from 00a44ce0
pub fn bs_frustum_fov_controller_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00a5_7c00,
        ni_bool_interp_controller_save_binary(e, this, stream)
    );
}

// Typed from 00a44cf0
pub fn bs_frustum_fov_controller_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    engine_core::typed_call!(
        super::FAMILY,
        0x00a5_7c10,
        ni_bool_interp_controller_is_equal(e, this, other)
    )
}

// Typed from 00a95ca0
pub fn bs_grab_ik_note_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a7_24d0, &args![this, stream]);
}

// Typed from 00a35840
pub fn bs_multi_target_tread_transf_controller_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a2_f910, &args![this, stream]);
}

// Typed from 00a35870
pub fn bs_multi_target_tread_transf_controller_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00c2_7120, &args![this, stream]);
}

// Typed from 00a35880
pub fn bs_multi_target_tread_transf_controller_is_equal(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> bool {
    e.call(0x00c2_83f0, &args![this, other]).bool()
}

// Typed from 00a43a70
pub fn bs_rot_accum_transf_interpolator_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_f7b0, &args![this, stream]);
}

// Typed from 00a43a80
pub fn bs_rot_accum_transf_interpolator_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> bool {
    e.call(0x00a3_f870, &args![this, stream]).bool()
}

// Typed from 00a43a90
pub fn bs_rot_accum_transf_interpolator_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_f8a0, &args![this, stream]);
}

// Typed from 00a43aa0
pub fn bs_rot_accum_transf_interpolator_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a3_f8d0, &args![this, other]).bool()
}

// Typed from 00a43340
pub fn bs_tread_transf_interpolator_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00c8_5800, &args![this, other]).bool()
}

// Typed from 00a40aa0
pub fn fn_00a40aa0(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    e.call(0x00a3_7510, &args![this, first, second]);
}

// Typed from 00a57c00
pub fn ni_bool_interp_controller_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_9010, &args![this, stream]);
}

// Typed from 00a57c10
pub fn ni_bool_interp_controller_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a3_9030, &args![this, other]).bool()
}

// Typed from 00a514d0
pub fn ni_bool_timeline_interpolator_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00a4_3330,
        bs_blend_tread_transf_interpolator_link_object(e, this, stream)
    );
}

// Typed from 00a52ce0
pub fn ni_bool_timeline_interpolator_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_3600, &args![this, stream]);
}

// Typed from 00a52cf0
pub fn ni_bool_timeline_interpolator_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> bool {
    e.call(0x00a3_c5b0, &args![this, stream]).bool()
}

// Typed from 00a52d00
pub fn ni_bool_timeline_interpolator_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_3680, &args![this, stream]);
}

// Typed from 00a52d10
pub fn ni_bool_timeline_interpolator_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a5_3220, &args![this, other]).bool()
}

// Typed from 00a4eb00
pub fn ni_color_extra_data_controller_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> bool {
    e.call(0x00a5_7100, &args![this, stream]).bool()
}

// Typed from 00a4faf0
pub fn ni_color_extra_data_controller_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a5_71e0, &args![this, other]).bool()
}

// Typed from 00a57c70
pub fn ni_float_interp_controller_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a3_8f80, &args![this, stream]);
}

// Typed from 00a4eaf0
pub fn ni_floats_extra_data_point3_controller_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_7630, &args![this, stream]);
}

// Typed from 00a88a40
pub fn ni_interpolator_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_d610, &args![this, stream]);
}

// Typed from 00aa0ac0
pub fn ni_key_based_interpolator_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00a8_8a40,
        ni_interpolator_load_binary(e, this, stream)
    );
}

// Typed from 00aa1000
pub fn ni_key_based_interpolator_copy_members(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    e.call(0x00a5_d450, &args![this, first, second]);
}

// Typed from 00a4cf40
pub fn ni_light_dimmer_controller_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00a5_7c70,
        ni_float_interp_controller_load_binary(e, this, stream)
    );
}

// Typed from 00a48550
pub fn ni_roll_controller_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_7970, &args![this, stream]);
}

// Typed from 00a48560
pub fn ni_roll_controller_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_7a70, &args![this, stream]);
}

// Typed from 00a48570
pub fn ni_roll_controller_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(0x00a5_7ad0, &args![this, stream]).bool()
}

// Typed from 00a48580
pub fn ni_roll_controller_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_7b00, &args![this, stream]);
}

// Typed from 00a48590
pub fn ni_roll_controller_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a5_7b20, &args![this, other]).bool()
}

// Typed from 00a47350
pub fn ni_sequence_stream_helper_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_c080, &args![this, stream]);
}

// Typed from 00a47360
pub fn ni_sequence_stream_helper_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_c0e0, &args![this, stream]);
}

// Typed from 00a5d7b0
pub fn ni_sequence_stream_helper_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_c5b0, &args![this, stream]);
}

// Typed from 00a62130
pub fn ni_sequence_stream_helper_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
) -> bool {
    e.call(0x00a5_c180, &args![this, stream]).bool()
}

// Typed from 00a62140
pub fn ni_sequence_stream_helper_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a5_c820, &args![this, other]).bool()
}

// Typed from 00a35850
pub fn ni_single_interp_controller_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00c9_a6b0, &args![this, stream]);
}

// Typed from 00a9af00
pub fn ni_text_key_extra_data_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a7_b3b0, &args![this, stream]);
}
