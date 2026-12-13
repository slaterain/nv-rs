//! Havok field access, status results and virtual cleanup.
use engine_core::prelude::*;

// Typed from 00e32ec0
pub fn hka_spline_compressed_animation_get_num_original_frames(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x28)
}

// Typed from 00e2f8b0
pub fn hka_wavelet_compressed_animation_get_num_original_frames(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x28)
}

// Typed from 00d46d50
pub fn hk_class_get_parent(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 4)
}

// Typed from 00d46d60
pub fn hk_class_get_parent_ov2(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 4)
}

// Typed from 00d47120
pub fn hk_class_get_described_version(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x2c)
}

// Typed from 00d86910
pub fn hk_class_member_get_struct_class(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 4)
}

// Typed from 00d86920
pub fn hk_class_member_get_class(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 4)
}

// Typed from 00d86930
pub fn hkclassmember_read_field_8(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00d87370
pub fn hk_class_member_accessor_get_class_member(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 4)
}

// Typed from 00d5fba0
pub fn hk_free_list_allocator_get_memory_soft_limit(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xa94)
}

// Typed from 00da0840
pub fn hk_simple_localframe_get_parent_frame(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x5c)
}

// Typed from 00dc0ec0
pub fn hknativepackfileutils_read_field_20(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    e.mem.u32(this.addr() + 0x14)
}

// Typed from 00d60800
pub fn hk_oarchive_get_stream_writer(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00e02ee0
pub fn hk_offset_only_stream_writer_tell(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00e48260
pub fn hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00dd5660
pub fn hkp_mopp_cached_shape_mediator_get_num_primitives(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x18)
}

// Typed from 00e09630
pub fn hkpmoppdefaultassembler_read_field_64(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x40)
}

// Typed from 00dd5290
pub fn hkp_mopp_shape_mediator_get_num_primitives(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xc)
}

// Typed from 00d1f210
pub fn hkp_single_shape_container_get_child_shape(
    e: &mut Engine,
    this: Ptr,
    _key: u32,
    _buffer: Ptr,
) -> u32 {
    e.mem.u32(this.addr() + 4)
}

// Typed from 00e2df50
pub fn hk_memory_resource_handle_get_object(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00e2df70
pub fn hk_memory_resource_container_get_num_containers(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x20)
}

// Typed from 00cd2a00
pub fn hkpworldobject_read_field_136(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x88)
}

// Typed from 00db7a70
pub fn hk_static_class_name_registry_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00d5e2d0
pub fn object_read_field_52(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x34)
}

// Typed from 00cf6980
pub fn registry_virtual_cleanup_word(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d1f150
pub fn registry_virtual_cleanup_word_ov2(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d48330
pub fn registry_virtual_cleanup_word_ov3(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d49510
pub fn registry_virtual_cleanup_word_ov4(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d49580
pub fn registry_virtual_cleanup_word_ov5(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4b190
pub fn object_virtual_cleanup_word(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4b1f0
pub fn object_virtual_cleanup_word_ov2(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4b250
pub fn object_virtual_cleanup_word_ov3(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4b320
pub fn object_virtual_cleanup_word_ov4(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4be50
pub fn registry_virtual_cleanup_word_ov6(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4beb0
pub fn registry_virtual_cleanup_word_ov7(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d4bf30
pub fn registry_virtual_cleanup_word_ov8(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d6adf0
pub fn registry_virtual_cleanup_word_ov9(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00d6aeb0
pub fn registry_virtual_cleanup_word_ov10(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00da0720
pub fn object_virtual_cleanup_word_ov5(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00da0740
pub fn object_virtual_cleanup_word_ov6(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00db7c00
pub fn registry_virtual_cleanup_word_ov11(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dced30
pub fn registry_virtual_cleanup_word_ov12(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00df6460
pub fn registry_virtual_cleanup_word_ov13(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfb890
pub fn registry_virtual_cleanup_word_ov14(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfb9a0
pub fn object_virtual_cleanup_word_ov7(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfba70
pub fn object_virtual_cleanup_word_ov8(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00dfbb30
pub fn object_virtual_cleanup_word_ov9(e: &mut Engine, object: Ptr) -> u32 {
    super::type_info_105::cleanup_slot(e, object.addr())
}

// Typed from 00db7890
pub fn hk_crc32_stream_writer_is_ok(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e05a00
pub fn hk_memory_stream_reader_seek_tell_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e02f10
pub fn hk_offset_only_stream_writer_is_ok(e: &mut Engine, _unused_0: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e02f20
pub fn hk_offset_only_stream_writer_seek_tell_supported(
    e: &mut Engine,
    _unused_0: Ptr,
    out: Ptr,
) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00d50500
pub fn is_valid(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e3b490
pub fn hkpstiffspringchaindata_set_status(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00d2bee0
pub fn hk_stdio_stream_writer_mark_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00d2bef0
pub fn hk_stdio_stream_writer_seek_tell_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00cb15b0
pub fn hk_stream_reader_mark_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00cb15c0
pub fn hk_stream_reader_seek_tell_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00c661c0
pub fn bhk_world_return_second_argument(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    value: u32,
) -> u32 {
    value
}

// Typed from 00d48320
pub fn object_pass_through(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00d61470
pub fn object_pass_through_ov2(_e: &mut Engine, this: Ptr) -> Ptr {
    this
}

// Typed from 00db7c70
pub fn object_pass_through_ov3(_e: &mut Engine, _this: Ptr, _unused_0: u32, value: u32) -> u32 {
    value
}

// Typed from 00e41080
pub fn hka_default_animated_reference_frame_get_duration(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x30))
}

// Typed from 00dee6b0
pub fn hk_geometry_processing_const_function_evaluate(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 4))
}

// Typed from 00d541e0
pub fn hkp_ball_and_socket_constraint_data_get_max_linear_impulse(
    e: &mut Engine,
    this: Ptr,
) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x44))
}

// Typed from 00cbe1a0
pub fn hkp_hinge_constraint_data_get_max_linear_impulse(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0xa8))
}

// Typed from 00cb8a80
pub fn hkp_limited_hinge_constraint_data_get_max_linear_impulse(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0xd8))
}

// Typed from 00e39e80
pub fn hkptyremarksinfo_read_scalar_28(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x1c))
}

// Typed from 00e370a0
pub fn hkp_vehicle_instance_calc_rpm(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0xb8))
}

// Typed from 00df8920
pub fn object_read_scalar_16(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x10))
}

// Typed from 00d687b0
pub fn object_offset_pointer(_e: &mut Engine, _this: Ptr, base: u32) -> u32 {
    base.wrapping_add(0x34)
}

// Typed from 00d68880
pub fn object_offset_pointer_ov2(_e: &mut Engine, _this: Ptr, base: u32) -> u32 {
    base.wrapping_add(0x28)
}

// Typed from 00dd13b0
pub fn object_offset_pointer_ov3(_e: &mut Engine, base: u32) -> u32 {
    base.wrapping_add(0x10)
}

// Typed from 00dd13c0
pub fn object_offset_pointer_ov4(_e: &mut Engine, base: u32) -> u32 {
    base.wrapping_add(0x10)
}

// Typed from 00dd13d0
pub fn object_offset_pointer_ov5(_e: &mut Engine, base: u32) -> u32 {
    base.wrapping_add(0x20)
}

// Typed from 00de1150
pub fn object_offset_pointer_ov6(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x60)
}

// Typed from 00de1160
pub fn object_offset_pointer_ov7(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(0x70)
}

// Typed from 00da08a0
pub fn hkp_keyframed_rigid_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00da08c0
pub fn hkp_max_size_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00da0af0
pub fn hkp_single_shape_container_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfb270
pub fn hkp_mopp_bv_tree_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfb3f0
pub fn hk_memory_resource_handle_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfb450
pub fn hk_memory_resource_container_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00dfb550
pub fn hka_wavelet_compressed_animation_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    super::type_info_105::cleanup_slot(e, object.addr());
}

// Typed from 00d46e20
pub fn hkclass_read_count_12(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + 0xc)
}

// Typed from 00d46ef0
pub fn hkclass_read_count_20(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + 0x14)
}

// Typed from 00d46f70
pub fn hk_class_get_num_declared_members(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + 0x1c)
}

// Typed from 00d470d0
pub fn hk_class_get_object_size(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + 8)
}

// Typed from 00df6680
pub fn hk_simple_localframe_get_num_child_frames(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + 0x54)
}

// Typed from 00e4a030
pub fn hk_memory_mesh_shape_get_num_sections(e: &mut Engine, this: Ptr) -> i32 {
    e.mem.i32(this.addr() + 0xc)
}

// Typed from 00cbbfe0
pub fn hk_memory_system_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x010c_8efc);
}

// Typed from 00cbf1a0
pub fn object_reset_word(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x010c_3b30);
}

// Typed from 00cf86d0
pub fn object_reset_word_ov2(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_e388);
}

// Typed from 00cfc590
pub fn object_reset_word_ov3(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_e388);
}

// Typed from 00d24660
pub fn object_reset_word_ov4(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_e388);
}

// Typed from 00d9fb30
pub fn object_reset_word_ov5(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_e388);
}
