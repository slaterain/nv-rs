//! Type registry constants, callbacks and in-place construction.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn constructed_vtable(e: &mut Engine, size: u32, ctor: u32) -> u32 {
    e.with_stack(size, |e, buf| {
        e.call(ctor, &args![buf, 0u32]);
        e.mem.u32(buf.addr())
    })
}

// Typed from 00cc3a20
/// `bhkDashpotAction::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_85c8.
pub fn bhk_dashpot_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85c8
}

// Typed from 00ccb990
/// `bhkExtendedMeshShapeData::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8684.
pub fn bhk_extended_mesh_shape_data_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8684
}

// Typed from 00ccbb30
/// `bhkExtendedMeshShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_867c.
pub fn bhk_extended_mesh_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_867c
}

// Typed from 00cc1e30
/// `bhkExtraData::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8598.
pub fn bhk_extra_data_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8598
}

// Typed from 00cc7d70
/// `bhkFixedConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8628.
pub fn bhk_fixed_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8628
}

// Typed from 00cc7d90
/// `bhkGenericConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8f78.
pub fn bhk_generic_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8f78
}

// Typed from 00cb9250
/// `bhkForceController::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_83f4.
pub fn bhk_force_controller_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_83f4
}

// Typed from 00cc84f0
/// `bhkHingeLimitsConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8634.
pub fn bhk_hinge_limits_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8634
}

// Typed from 00ca98f0
/// `hkpConstraintData::getNotifiedBodyIndex` (Xbox PDB, a shared body; slot `0x18` of the `010c82ec` vtable):
/// `OR AL,0xFF` answers 0xFF in `AL` (the rest of `EAX` is not set by the exe).
pub fn bhkmalleableconstraint_return_constant(_e: &mut Engine) -> u8 {
    0xff
}

// Typed from 00ca9910
/// `bhkMalleableConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8310.
pub fn bhk_malleable_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8310
}

// Typed from 00cc9db0
/// `bhkMoppBvTreeShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8658.
pub fn bhk_mopp_bv_tree_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8658
}

// Typed from 00cc9dc0
/// `bhkMoppBvTreeShape::QCinfoSize` (Xbox PDB), vtable slot `0xA8`: answers 0x10.
pub fn bhk_mopp_bv_tree_shape_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x10
}

// Typed from 00cc32e0
/// `bhkMotorAction::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_85bc.
pub fn bhk_motor_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85bc
}

// Typed from 00c6b940
/// `bhkNiCollisionObject::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_7b70.
pub fn bhk_ni_collision_object_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_7b70
}

// Typed from 00ca6600
/// `bhkNiTriStripsShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_82e8.
pub fn bhk_ni_tri_strips_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_82e8
}

// Typed from 00cb8460
/// `bhkOrientHingedBodyAction::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_83ec.
pub fn bhk_orient_hinged_body_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_83ec
}

// Typed from 00ca5300
/// `bhkPackedNiTriStripsShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_82dc.
pub fn bhk_packed_ni_tri_strips_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_82dc
}

// Typed from 00ccb130
/// `bhkPlaneShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8670.
pub fn bhk_plane_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8670
}

// Typed from 00ccb150
/// `bhkHeightFieldShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8f90.
pub fn bhk_height_field_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8f90
}

// Typed from 00cf41b0
/// `bhkPositionConstraintMotor::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8730.
pub fn bhk_position_constraint_motor_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8730
}

// Typed from 00cb9b50
/// `bhkBallAndSocketConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_864c.
pub fn bhk_ball_and_socket_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_864c
}

// Typed from 00cb9c00
/// `bhkRagdollConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8610.
pub fn bhk_ragdoll_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8610
}

// Typed from 00cba1c0
/// `bhkRagdollTemplateData::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8400.
pub fn bhk_ragdoll_template_data_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8400
}

// Typed from 00cbaf80
/// `bhkRagdollTemplate::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8408.
pub fn bhk_ragdoll_template_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8408
}

// Typed from 00cc74c0
/// `bhkPrismaticConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_861c.
pub fn bhk_prismatic_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_861c
}

// Typed from 00cc5ed0
/// `bhkRagdollLimitsConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8604.
pub fn bhk_ragdoll_limits_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8604
}

// Typed from 00c87c80
/// `bhkRefObject::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8160.
pub fn bhk_ref_object_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8160
}

// Typed from 00c8a790
/// `bhkBinaryAction::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_8198.
pub fn bhk_binary_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8198
}

// Typed from 00cc2b30
/// `bhkSpringAction::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_85b0.
pub fn bhk_spring_action_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85b0
}

// Typed from 00c7fa60
/// `bhkStiffSpringConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_85f8.
pub fn bhk_stiff_spring_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_85f8
}

// Typed from 00c69220
/// `bhkWorld::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI`.
pub fn bhk_world_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0126_7824
}

// Typed from 00c69230
/// `bhkWorld::QCinfoSize` (Xbox PDB): the size of the construction-info
/// object, 0xF0 bytes.
pub fn bhk_world_q_cinfo_size(_e: &mut Engine, _this: Ptr) -> u32 {
    0xf0
}

// Typed from 00ca34b0
/// `hkPackedNiTriStripsData::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_82bc.
pub fn hk_packed_ni_tri_strips_data_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_82bc
}

// Typed from 00ca3550
/// `hkPackedNiTriStripsShape::getType` (`hkpShape` slot `0x34`, Xbox PDB): the constant `0x17`.
/// The linker folded this body with another class's slot (`010c75f8`).
pub fn hk_packed_ni_tri_strips_shape_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x17
}

// Typed from 00c88370
/// `WeaponObject::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_817c.
pub fn weapon_object_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_817c
}

// Typed from 00c88400
/// `bhkLimitedHingeConstraint::GetRTTI` (Xbox PDB): takes no arguments and returns the constant 0x0126_831c.
pub fn bhk_limited_hinge_constraint_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_831c
}

// Typed from 00d46c90
/// A stream method (`RET 4`) that returns `1` whatever it is given (the slot is unconfirmed).
pub fn hkarraystreamwriter_return_constant(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    1
}

// Typed from 00e32ed0
/// `hkaSplineCompressedAnimation::getNumDataChunks` (Xbox PDB name; thiscall, `RET 8`): always
/// 3. The two stack words are not read.
pub fn hka_spline_compressed_animation_get_num_data_chunks(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    3
}

// Typed from 00d27560
/// `hkBufferedStreamWriter::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_89e4.
pub fn hk_buffered_stream_writer_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_89e4
}

// Typed from 00dbb120
/// `hkDataWorldNative::newClass` (Xbox PDB), thiscall, `RET 4`: returns 0; neither `this` nor
/// the argument is read.
pub fn hk_data_world_native_new_class(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00dbb130
/// `hkDataWorldNative::newArray` (Xbox PDB), thiscall, `RET 8`: returns 0; neither `this` nor
/// the two arguments are read.
pub fn hk_data_world_native_new_array(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0
}

// Typed from 00dbba40
/// Unnamed in the engine map (a vtable slot of the data-array and data-object classes,
/// thiscall, `RET 4`): returns the 64-bit value 0 in EAX:EDX; neither `this` nor the argument
/// is read.
pub fn hkdataobjectnative_return_constant(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u64 {
    0
}

// Typed from 00cd0730
/// `hkFreeListMemorySystem::getMemorySnapshot` (Xbox PDB), `thiscall`, `RET 4`: answers 1;
/// its argument is never read.
pub fn hk_free_list_memory_system_get_memory_snapshot(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    1
}

// Typed from 00cd4b50
/// `hkMatrix3::getIdentity` (Xbox PDB): takes no arguments and returns the constant 0x0126_8370.
pub fn hk_matrix3_get_identity(_e: &mut Engine) -> u32 {
    0x0126_8370
}

// Typed from 00e014c0
/// `hkMemoryMeshShape::getClassType` (Xbox PDB): takes no arguments and returns the constant
/// `0x0126_e330`, the address of the class record.
pub fn hk_memory_mesh_shape_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_e330
}

// Typed from 00cbc440
/// Unnamed in the engine map: a virtual method of two stack words it never reads (`this` is not
/// read either) that returns 1.
pub fn hkmemorysystem_return_constant(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    1
}

// Typed from 00dc0eb0
/// `(anonymous namespace) hkNativeResource::getName` (Xbox PDB): takes no arguments and returns the constant 0x010d_6ab4.
/// The constant is the address of a NUL-terminated string in the exe.
pub fn hk_native_resource_get_name(_e: &mut Engine) -> u32 {
    0x010d_6ab4
}

// Typed from 00e04e50
/// `hkObjectResource::getName` (Xbox PDB): returns 0 (a null name).
pub fn hk_object_resource_get_name(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00d10ac0
/// `hkp3AxisSweep::getType` (Xbox PDB): the broad phase type, 0.
pub fn get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00cc04c0
/// `hkOstream::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_8560.
pub fn hk_ostream_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_8560
}

// Typed from 00cc0770
/// `hkArrayStreamWriter::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_8ad8.
pub fn hk_array_stream_writer_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_8ad8
}

// Typed from 00cf2460
/// `hkpAabbPhantom::getType` (Xbox PDB): the phantom type, 0.
pub fn hkp_aabb_phantom_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d54280
/// `hkpBallAndSocketConstraintData::getType` (named in the engine map): 0.
pub fn hkp_ball_and_socket_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d53c90
/// `hkpBallSocketChainData::getType` (engine map): the constraint type, `0x65`.
pub fn hkp_ball_socket_chain_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x65
}

// Typed from 00c9db70
/// `hkpBoxShape::getNumCollisionSpheresImpl` (Xbox PDB): 8, the corners.
pub fn hkp_box_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    8
}

// Typed from 00d4dec0
/// `hkpBreakableConstraintData::getType` (engine map): the constraint type, 0xC.
pub fn hkp_breakable_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xc
}

// Typed from 00c9e1e0
/// `hkpConvexShape::weldContactPointImpl` (Xbox PDB): ignores its seven arguments and
/// returns `2`.
#[allow(clippy::too_many_arguments)] // The virtual entry fixes the stack layout.
pub fn weld_contact_point_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    2
}

// Typed from 00d571b0
/// `hkpCylinderShape::getNumCollisionSpheresImpl` (Ghidra name): 0x12.
pub fn hkp_cylinder_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    0x12
}

// Typed from 00d9fb70
/// `hkpDefaultToiResourceMgr::resourcesDepleted` (Ghidra name): returns 1.
pub fn hkp_default_toi_resource_mgr_resources_depleted(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d9fb80
/// `hkpDefaultToiResourceMgr::cannotSolve` (Ghidra name): `ECX` = manager, one stack word,
/// neither read; returns 0.
pub fn hkp_default_toi_resource_mgr_cannot_solve(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    0
}

// Typed from 00d9fc60
/// `hkpDefaultToiResourceMgr::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_955c.
pub fn hkp_default_toi_resource_mgr_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_955c
}

// Typed from 00d50510
/// `hkpGenericConstraintData::getType` (Xbox PDB), vtable slot: answers 10.
pub fn get_type_ov2(_e: &mut Engine, _this: Ptr) -> u32 {
    10
}

// Typed from 00cbe230
/// `hkpHingeConstraintData::getType` (Xbox PDB): 1.
pub fn hkp_hinge_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d52fb0
/// `hkpHingeLimitsData::getType` (Xbox PDB): the constraint type, `0x12`.
pub fn hkp_hinge_limits_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x12
}

// Typed from 00cb8b30
/// `hkpLimitedHingeConstraintData::getType` (Xbox PDB): 2.
pub fn hkp_limited_hinge_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    2
}

// Typed from 00cdf6b0
/// `hkpMalleableConstraintData::getType` (Xbox PDB): the constant 0xD.
pub fn hkp_malleable_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xd
}

// Typed from 00e09620
/// Unnamed (`hkpMoppDefaultAssembler` vtable slot +0xc at `010ea5dc`): returns the constant
/// 0x0d.
pub fn hkpmoppdefaultassembler_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0d
}

// Typed from 00cbb8a0
/// `hkpUnaryAction::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_8a14.
pub fn hkp_unary_action_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_8a14
}

// Typed from 00d107a0
/// `hkpNullAgent::getNullAgent` (Xbox PDB): takes no arguments and returns the constant 0x0126_87fc.
pub fn hkp_null_agent_get_null_agent(_e: &mut Engine) -> u32 {
    0x0126_87fc
}

// Typed from 00dceb80
/// `hkpPhysicsSystemWithContacts::clone`: answers null (the class
/// cannot be cloned).
pub fn hkp_physics_system_with_contacts_clone(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00dee740
/// `hkpPointToPathConstraintData::getType` (Xbox PDB): 3.
pub fn point_to_path_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    3
}

// Typed from 00d847b0
/// `hkpPointToPlaneConstraintData::getType` (named in the engine map): the constraint type, 14.
pub fn point_to_plane_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xe
}

// Typed from 00e3b670
/// `hkpPoweredChainData::getType` (named in the engine map): the constraint type, 0x66.
pub fn powered_chain_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x66
}

// Typed from 00d4f8c0
/// `hkpPrismaticConstraintData::getType`: the constraint type, 6.
pub fn prismatic_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    6
}

// Typed from 00deefc0
/// `hkpPulleyConstraintData::getType`: the constraint type, 15.
pub fn pulley_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xf
}

// Typed from 00e3b5b0
/// `hkpRotationalConstraintData::getType` (named in the engine map): the constraint type, `0x10`.
pub fn hkp_rotational_constraint_data_get_type(_e: &mut Engine) -> u32 {
    0x10
}

// Typed from 00d1f1d0
/// `hkpShapeContainer::getCollisionFilterInfo` (Xbox PDB), `RET 4`: the default answer, 0
/// for every key.
pub fn hkp_shape_container_get_collision_filter_info(
    _e: &mut Engine,
    _this: Ptr,
    _key: u32,
) -> u32 {
    0
}

// Typed from 00cfdad0
/// `hkpSimpleConstraintContactMgr::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_8798.
pub fn hkp_simple_constraint_contact_mgr_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_8798
}

// Typed from 00d927f0
/// `hkpSimpleContactConstraintData::getSolverResults` (Xbox PDB): answers zero. Register value
/// first: ECX (`this`) is never read; the stack word is never read either.
pub fn hkp_simple_contact_constraint_data_get_solver_results(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    0
}

// Typed from 00d92810
/// `hkpSimpleContactConstraintData::getType` (Xbox PDB): answers the constraint type `0xb`.
/// Register value first: ECX (`this`) is never read.
pub fn hkp_simple_contact_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xb
}

// Typed from 00d1f220
/// `hkpSimpleShapePhantom::getType` (Xbox PDB): the phantom type `1`. Register value first:
/// ECX (`this`) is never read.
pub fn hkp_simple_shape_phantom_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d078d0
/// `hkpSimulationIsland::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_87cc.
pub fn hkp_simulation_island_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_87cc
}

// Typed from 00cd8050
/// `hkpSphereShape::getNumCollisionSpheresImpl` (Xbox PDB): 1.
pub fn hkp_sphere_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cf4ef0
/// `hkpBinaryAction::getClassType` (Xbox PDB): takes no arguments and returns the constant 0x0126_9168.
pub fn hkp_binary_action_get_class_type(_e: &mut Engine) -> u32 {
    0x0126_9168
}

// Typed from 00e3af30
/// `hkpStiffSpringChainData::getType` (engine map): the constraint type, `0x64`.
pub fn hkp_stiff_spring_chain_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x64
}

// Typed from 00d4f0e0
/// `hkpStiffSpringConstraintData::getType` (named in the engine map): the constraint type, 8.
pub fn hkp_stiff_spring_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    8
}

// Typed from 00d4e5b0
/// `hkpWheelConstraintData::getType` (Xbox PDB name, engine map): `9` (`ECX` is not read).
pub fn hkp_wheel_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    9
}

// Typed from 00cd2930
/// `hkpWorldObject::setShape` (Xbox PDB), thiscall with one stack word, neither read: answers
/// 1.
pub fn hkp_world_object_set_shape(_e: &mut Engine, _this: Ptr, _unused_0: u32) -> u32 {
    1
}

// Typed from 00c903d0
/// No name in the engine map: takes no arguments and returns the constant 0x0102_e388.
pub fn hkreferencedobject_return_constant(_e: &mut Engine) -> u32 {
    0x0102_e388
}

// Typed from 00dba5b0
/// `hkSerializeDeprecated::saveXmlPackfile` (Xbox PDB), `RET 0x14` (five words, none read):
/// returns 1.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn hk_serialize_deprecated_save_xml_packfile(
    _e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    1
}

// Typed from 00dba5c0
/// `hkSerializeDeprecated::isLoadable` (Xbox PDB), `RET 4` (one word, not read): returns 0.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn hk_serialize_deprecated_is_loadable(_e: &mut Engine, _this: u32, _unused_0: u32) -> u32 {
    0
}

// Typed from 00d2b8b0
/// No map name (slot 9, `+0x24`, of the `hkSocket` vtable `010ce658`, so `ECX` is the socket
/// but is not read). `RET 0xc`: three stack words that are not read. Returns 1.
pub fn hksocket_return_constant(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    1
}

// Typed from 00d5e880
/// `hkSolverAllocator::blockAlloc` (Xbox PDB), virtual, `RET 4` (one word, not read): answers 0
/// (the solver allocator hands out no blocks).
pub fn hk_solver_allocator_block_alloc(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00da2b20
/// `hkStackTracer::getStackTrace` (Xbox PDB), virtual, `RET 8` (two words, not read; `ECX` is the
/// tracer, not read): answers 0 (no frames).
pub fn hk_stack_tracer_get_stack_trace(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0
}

// Typed from 00cb1570
/// `hkStreamReader::setMark` (Xbox PDB), thiscall, one stack word: neither `this` nor the
/// word is read; answers 1.
pub fn hk_stream_reader_set_mark(_e: &mut Engine, _this: Ptr, _unused_0: u32) -> u32 {
    1
}

// Typed from 00cb1580
/// `hkStreamReader::rewindToMark` (Xbox PDB), thiscall, no stack words: answers 1.
pub fn hk_stream_reader_rewind_to_mark(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cb1590
/// `hkStreamReader::seek` (Xbox PDB), thiscall, two stack words (offset and origin, neither
/// read): answers 1.
pub fn hk_stream_reader_seek(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) -> u32 {
    1
}

// Typed from 00cb15d0
/// `hkStreamWriter::seek` (Xbox PDB), virtual, `RET 8` (two words, not read; `ECX` is the writer,
/// not read): answers 1 (the seek failed).
pub fn hk_stream_writer_seek(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1
}

// Typed from 00dc0fb0
/// `hkVersionUtil::getCurrentVersion` (Xbox PDB): takes no arguments and returns the constant 0x010c_f830.
/// The constant is the address of a NUL-terminated string in the exe.
pub fn hk_version_util_get_current_version(_e: &mut Engine) -> u32 {
    0x010c_f830
}

// Typed from 00c90e30
/// A virtual method (its only reference is the vtable slot at `010c6394`; the class-name string
/// `hkpContactMgrFactory` follows that table, the class is unconfirmed) that reads nothing and returns 0; the `RET 0x24` takes nine words.
#[allow(clippy::too_many_arguments)] // The virtual entry fixes the stack layout.
pub fn object_return_constant(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
    _unused_9: u32,
) -> u32 {
    0
}

// Typed from 00c9e1a0
/// A virtual method (vtable slot of `010c70cc`, no map name) that ignores its two arguments
/// and returns `0x30`.
pub fn object_return_constant_ov2(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0x30
}

// Typed from 00cd2890
/// No name in the engine map: takes no arguments and returns the constant 0x010c_b2c0.
/// The constant is the address of a NUL-terminated string in the exe.
pub fn object_return_constant_ov3(_e: &mut Engine) -> u32 {
    0x010c_b2c0
}

// Typed from 00cd87f0
/// No map name. A virtual method (it is only referenced from a vtable)
/// taking two stack words it never reads (`RET 8`); returns 0x20.
pub fn object_return_constant_ov4(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0x20
}

// Typed from 00cf69b0
/// No name in the engine map: takes no arguments and returns the constant 0x0102_e378.
pub fn object_return_constant_ov5(_e: &mut Engine) -> u32 {
    0x0102_e378
}

// Typed from 00d043d0
/// Unnamed in the engine map (cdecl, four words `(queue, shared block, job, word)`, none of them
/// read): the default job-type hook A the `hkJobQueue` constructor stores in every entry of the
/// job-type table (`queue + 0xf8 + 16 * type`, the word `00d04550` jumps to). Answers 0.
pub fn object_return_constant_ov6(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0
}

// Typed from 00d043e0
/// Unnamed in the engine map (cdecl, four words `(queue, shared block, job, word)`, none of them
/// read): the default job-type hook B the `hkJobQueue` constructor stores in every entry of the
/// job-type table (`queue + 0xfc + 16 * type`, the word `00d04570` jumps to). Answers 1.
pub fn object_return_constant_ov7(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    1
}

// Typed from 00d10790
pub fn object_return_constant_ov8(_e: &mut Engine) -> u32 {
    0x0126_87fc
}

// Typed from 00d22d60
/// No map name. A virtual method (it is only referenced from a vtable)
/// taking two stack words it never reads (`RET 8`); returns 0x40.
pub fn object_return_constant_ov9(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0x40
}

// Typed from 00d26390
/// Slot `0x08` of the vtable at `010ce370` (`hkpTriSampledHeightFieldCollection`, Xbox PDB name of
/// the vtable's class; `hkpShapeContainer::getFirstKey` by the slot, not confirmed): answers 0
/// (`XOR EAX,EAX`).
pub fn object_return_constant_ov10(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d26440
/// Slot `0x10` of the vtable at `010ce370` (`getCollisionFilterInfo` by the slot, not confirmed;
/// thiscall, `RET 4`, the stack word is never read): answers 0.
pub fn object_return_constant_ov11(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d47f90
/// No name in the engine map: takes no arguments and returns the constant 0x0126_8b54.
pub fn object_return_constant_ov12(_e: &mut Engine) -> u32 {
    0x0126_8b54
}

// Typed from 00d48360
/// No name in the engine map: takes no arguments and returns the constant 0x010c_f9a4.
pub fn object_return_constant_ov13(_e: &mut Engine) -> u32 {
    0x010c_f9a4
}

// Typed from 00d495f0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_fb34.
pub fn object_return_constant_ov14(_e: &mut Engine) -> u32 {
    0x010c_fb34
}

// Typed from 00d584f0
/// No map name. A virtual method (it is only referenced from vtables)
/// taking two stack words it never reads (`RET 8`); returns 0x60.
pub fn object_return_constant_ov15(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0x60
}

// Typed from 00d5e0d0
/// No map name (thiscall, no stack words; a vtable slot): answers 0.
pub fn object_return_constant_ov16(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d5e0e0
/// No map name (thiscall, `RET 4`, the stack word is never read; a vtable slot): answers 0.
pub fn object_return_constant_ov17(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d9f6e0
/// No name in the engine map: takes no arguments and returns the constant 0x010c_c4f4.
pub fn object_return_constant_ov18(_e: &mut Engine) -> u32 {
    0x010c_c4f4
}

// Typed from 00da0910
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6bec.
pub fn object_return_constant_ov19(_e: &mut Engine) -> u32 {
    0x010c_6bec
}

// Typed from 00da0950
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6c64.
pub fn object_return_constant_ov20(_e: &mut Engine) -> u32 {
    0x010c_6c64
}

// Typed from 00da0b20
/// No name in the engine map: takes no arguments and returns the constant 0x010c_6fd0.
pub fn object_return_constant_ov21(_e: &mut Engine) -> u32 {
    0x010c_6fd0
}

// Typed from 00dc9e60
/// Unnamed in the engine map: answers 10.
pub fn object_return_constant_ov22(_e: &mut Engine) -> u32 {
    10
}

// Typed from 00dfb590
/// No name in the engine map: takes no arguments and returns the constant 0x010d_dc5c.
pub fn object_return_constant_ov23(_e: &mut Engine) -> u32 {
    0x010d_dc5c
}

// Typed from 00dfb8d0
/// No name in the engine map: takes no arguments and returns the constant 0x010d_e0ec.
pub fn object_return_constant_ov24(_e: &mut Engine) -> u32 {
    0x010d_e0ec
}

// Typed from 00dfbb70
/// No name in the engine map: takes no arguments and returns the constant 0x010d_e90c.
pub fn object_return_constant_ov25(_e: &mut Engine) -> u32 {
    0x010d_e90c
}

// Typed from 00e3c9d0
/// Virtual, `RET 8`: returns `0xf0`; neither stack word is read.
pub fn object_return_constant_ov26(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0xf0
}

// Typed from 00e3ca00
/// Virtual, `RET 4`: returns 0; the stack word is not read.
pub fn object_return_constant_ov27(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00e60670
/// Answers 0 (no arguments).
pub fn object_return_constant_ov28(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00e49030
/// Virtual, no stack words: returns 0.
pub fn object_return_constant_ov29(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00c6c760
/// A virtual method that does nothing (the linker folded it into the slot of many vtables):
/// `this` and three stack words, none read.
pub fn object_empty_callback(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00e2f270
/// `hkaAnimation::clearAllCacheKeys` (Xbox PDB), thiscall, `RET 4`: does nothing (the base
/// animation has no cache; the one stack word is not read).
pub fn hka_animation_clear_all_cache_keys(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d22db0
/// `hkDisplayCapsule::getWireframeGeometry` (Xbox PDB; `this` = the display capsule, then
/// two words, `RET 8`): does nothing, a capsule has no wireframe.
pub fn hk_display_capsule_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00de1d10
/// `hkDisplayConvex::buildGeometry` (Xbox PDB): the exe's body is a bare `RET`; the geometry
/// block is supplied to the constructor, so there is nothing to build.
pub fn hk_display_convex_build_geometry(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d58500
/// `hkDisplayCylinder::getWireframeGeometry` (Xbox PDB): the exe's body is a bare `RET 8`, so
/// it takes its two stack words and does nothing.
pub fn hk_display_cylinder_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00e0af40
/// `hkDisplaySphere::getWireframeGeometry` (Xbox PDB), thiscall, `RET 8`: does nothing (a bare
/// `RET 8`).
pub fn hk_display_sphere_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d5fab0
/// `hkFreeListAllocator::reservePagesFromSystemMemory` (Xbox PDB), `thiscall`, `RET 4`:
/// does nothing.
pub fn hk_free_list_allocator_reserve_pages_from_system_memory(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00df3160
/// `hkKdTreeBuilderSparseWriter::flush` (Xbox PDB), `thiscall`: does nothing.
pub fn hk_kd_tree_builder_sparse_writer_flush(_e: &mut Engine, _this: Ptr) {}

// Typed from 00e4a020
/// `hkMemoryMeshShape::unlockSection` (Xbox PDB), `thiscall` with one stack word: does nothing.
pub fn hk_memory_mesh_shape_unlock_section(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00cbbff0
/// `hkMemorySystem::garbageCollect` (Xbox PDB), a virtual method: does nothing.
pub fn hk_memory_system_garbage_collect(_e: &mut Engine, _this: Ptr) {}

// Typed from 00e04e60
/// `hkObjectResource::getImportsExports` (Xbox PDB): does nothing; it takes `this` and two
/// stack words it never reads.
pub fn hk_object_resource_get_imports_exports(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d10ff0
/// `hkp3AxisSweep::checkDeterminism` (Xbox PDB): does nothing in this build.
pub fn check_determinism_ov2(_e: &mut Engine, _this: Ptr) {}

// Typed from 00dcee70
/// `hkLoadVelocityAccumulators` (Xbox PDB): does nothing (a bare `RET`). Its callers push one
/// word, which is not used.
pub fn hk_load_velocity_accumulators(_e: &mut Engine, _unused_1: u32) {}

// Typed from 00cd3b00
/// `hkpCharacterState::enterState` (Xbox PDB): the base class does nothing. `this` and four
/// stack words (`RET 0x10`), none read.
pub fn hkp_character_state_enter_state(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00cd3b10
/// `hkpCharacterState::leaveState` (Xbox PDB): the base class does nothing. `this` and four
/// stack words (`RET 0x10`), none read.
pub fn hkp_character_state_leave_state(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d21d00
#[allow(clippy::too_many_arguments)] // The virtual entry fixes the stack layout.
pub fn hkpconstraintatom_empty_callback(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d0bc50
/// `hkpContinuousSimulation::assertThereIsNoCollisionInformationForEntities`
/// (Xbox PDB): empty in this build. The body reads none of its three
/// arguments.
pub fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d0bcf0
/// `hkpContinuousSimulation::assertThereIsNoCollisionInformationForAgent`
/// (Xbox PDB): empty in this build. The body does not read its argument.
pub fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00e063c0
/// `hkpConstraintChainInstanceAction::applyAction` (Xbox PDB): takes `this` and one word and
/// returns without doing anything.
pub fn hkp_constraint_chain_instance_action_apply_action(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00cf2f90
/// `hkpConstraintInstance::entityAddedCallback` (map name): does nothing (`RET 4`; the one
/// word is the entity).
pub fn entity_added_callback(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00cf2fa0
/// `hkpConstraintInstance::entityDeletedCallback` (map name): does nothing (`RET 4`; the one
/// word is the entity).
pub fn entity_deleted_callback(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d88300
/// `hkpConstraintSolverSetup::shutdownSolver`: does nothing.
pub fn shutdown_solver(_e: &mut Engine) {}

// Typed from 00d1e130
/// `hkpFixedRigidMotion::setStepPosition` (Xbox PDB): a fixed body does not move, so this
/// does nothing. `this` and two arguments are ignored.
pub fn hkp_fixed_rigid_motion_set_step_position(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d1e140
/// `hkpFixedRigidMotion::setLinearVelocity` (Xbox PDB): does nothing. `this` and one argument
/// are ignored.
pub fn hkp_fixed_rigid_motion_set_linear_velocity(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d1e150
/// `hkpFixedRigidMotion::setAngularVelocity` (Xbox PDB): does nothing. `this` and one argument
/// are ignored.
pub fn hkp_fixed_rigid_motion_set_angular_velocity(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00dabe80
/// `hkpGskBaseAgent::processCollision` (Xbox PDB): takes `this` and four stack words (`RET
/// 0x10`) and does nothing.
pub fn hkp_gsk_base_agent_process_collision(
    _e: &mut Engine,
    _unused_this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d1dec0
/// `hkpKeyframedRigidMotion::setMass` (Xbox PDB): a keyframed motion ignores it. The word is
/// not read.
pub fn hkp_keyframed_rigid_motion_set_mass(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1ded0
/// `hkpKeyframedRigidMotion::setMassInv` (Xbox PDB): ignored; the word is not read.
pub fn hkp_keyframed_rigid_motion_set_mass_inv(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1dee0
/// `hkpKeyframedRigidMotion::setInertiaLocal` (Xbox PDB): ignored; the word is not read.
pub fn hkp_keyframed_rigid_motion_set_inertia_local(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1def0
/// `hkpKeyframedRigidMotion::setInertiaInvLocal` (Xbox PDB): ignored; the word is not read.
pub fn hkp_keyframed_rigid_motion_set_inertia_inv_local(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df00
/// `hkpKeyframedRigidMotion::applyLinearImpulse` (Xbox PDB): ignored; the word is not read.
pub fn hkp_keyframed_rigid_motion_apply_linear_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df10
/// `hkpKeyframedRigidMotion::applyPointImpulse` (Xbox PDB): ignored; the two words are not
/// read.
pub fn hkp_keyframed_rigid_motion_apply_point_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df20
/// `hkpKeyframedRigidMotion::applyAngularImpulse` (Xbox PDB): ignored; the word is not read.
pub fn hkp_keyframed_rigid_motion_apply_angular_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df30
/// `hkpKeyframedRigidMotion::applyForce` (Xbox PDB): ignored; the two words are not read.
pub fn hkp_keyframed_rigid_motion_apply_force(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df40
/// `hkpKeyframedRigidMotion::applyForce_ov2` (Xbox PDB): ignored; the three words are not
/// read.
pub fn hkp_keyframed_rigid_motion_apply_force_ov2(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d1df50
/// `hkpKeyframedRigidMotion::applyTorque` (Xbox PDB): ignored; the two words are not read.
pub fn hkp_keyframed_rigid_motion_apply_torque(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df60
/// `hkpKeyframedRigidMotion::setStepPosition` (Xbox PDB): ignored; the two words are not read.
pub fn hkp_keyframed_rigid_motion_set_step_position(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00e06480
/// `hkpMoppCodeGenerator::validateJumpCommands` (Xbox PDB): does nothing in this build.
pub fn hkp_mopp_code_generator_validate_jump_commands(_e: &mut Engine, _this: Ptr) {}

// Typed from 00dd51e0
/// `hkpMoppShapeMediator::setSplittingPlaneDirections` (Xbox PDB; `RET 8`): does nothing.
pub fn hkp_mopp_shape_mediator_set_splitting_plane_directions(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00e3c600
/// `hkpMultiRayShape::castRayWithCollectorImpl` (Xbox PDB), thiscall with three stack words,
/// `RET 0xC`: does nothing.
pub fn hkp_multi_ray_shape_cast_ray_with_collector_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d02200
/// `hkpMultiThreadedSimulation::assertThereIsNoCollisionInformationForAgent` (engine map):
/// `ECX` and one stack word, neither used.
pub fn assert_there_is_no_collision_information_for_agent(
    _e: &mut Engine,
    _this: Ptr,
    _agent: u32,
) {
}

// Typed from 00d02210
/// `hkpMultiThreadedSimulation::assertThereIsNoCollisionInformationForEntities` (engine map):
/// `ECX` and three stack words (`RET 0xc`), none used.
pub fn assert_there_is_no_collision_information_for_entities(
    _e: &mut Engine,
    _this: Ptr,
    _first: u32,
    _second: u32,
    _third: u32,
) {
}

// Typed from 00d42700
/// `hkpPhantomAgent::processCollision` (engine map): four stack words after `this` (a virtual
/// method); the body is empty.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn hkp_phantom_agent_process_collision(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00d42750
/// `hkpPhantomAgent::getClosestPoints` (engine map): four stack words after `this` (a virtual
/// method); the body is empty.
/// Virtual method: the first word is `this` (`ECX` in the exe), which the body never reads.
pub fn hkp_phantom_agent_get_closest_points(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00d42760
pub fn hkpphantomagent_empty_callback(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d42770
/// `hkpPhantomAgent::linearCast` (map name, taken from a vtable). A virtual
/// method with five stack words (`RET 0x14`) whose body is empty.
pub fn hkp_phantom_agent_linear_cast(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00c9e390
/// `hkpPhantomCallbackShape::castRayWithCollectorImpl` (Xbox PDB): `ECX` = shape and three
/// stack words; the body is empty.
pub fn hkp_phantom_callback_shape_cast_ray_with_collector_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d213f0
/// A virtual method of the shape collection (no map name) that does nothing and takes two
/// arguments.
pub fn hkpshapecollection_empty_callback(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d21400
/// A virtual method of the shape collection (no map name) that does nothing and takes one
/// argument.
pub fn hkpshapecollection_empty_callback_ov2(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d07120
/// No Xbox PDB name. An empty function (a single `RET`); callers pass an
/// island or a world in `ECX` and it does nothing with it.
pub fn hkpsimulationisland_empty_callback(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d892d0
/// `hkSolveUpload` (engine map): a bare `RET`.
pub fn hk_solve_upload(_e: &mut Engine) {}

// Typed from 00d3dd00
/// A function that does nothing (the map gives it no name): `this` and four words, which it
/// pops (`RET 0x10`).
pub fn hkpspheretriangleagent_empty_callback(
    _e: &mut Engine,
    _this: Ptr,
    _a: u32,
    _b: u32,
    _c: u32,
    _d: u32,
) {
}

// Typed from 00d5e890
/// `hkSolverAllocator::blockFree` (Xbox PDB), virtual, `RET 8` (two words, not read): does
/// nothing.
pub fn hk_solver_allocator_block_free(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {
}

// Typed from 00cfb060
/// Unnamed in the engine map (cdecl, five words, none of them read): `00cfb080` (it sets up a
/// collision dispatcher's tables) stores its address in the word at `+0x16b4` of the agent
/// record, the destroy
/// function the agent machine calls with `(entry, agent data, partner data, context,
/// dispatcher)`. It does nothing.
pub fn registry_empty_callback(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00cfc580
/// A virtual method that does nothing (its only references are the vtable slots at `010cc8a4` and
/// `010cd560`; the class is unconfirmed): the `RET 0x14` takes five words it never reads.
pub fn object_empty_callback_ov2(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d05db0
/// Does nothing (an empty constructor body; its caller `buildAndAddCastJobs` sets `ECX` to a
/// local object first and pushes nothing). The class is unconfirmed.
pub fn object_empty_callback_ov3(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d05de0
/// Does nothing (an empty constructor body, called with `ECX` set to a local object and no
/// stack arguments). The class is unconfirmed.
pub fn object_empty_callback_ov4(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d08370
/// A virtual method that does nothing (its only reference is the vtable slot at `010cd06c`; the
/// class is unconfirmed): the `RET 4` takes one word it never reads.
pub fn object_empty_callback_ov5(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d08380
/// A virtual method that does nothing (its only reference is the vtable slot at `010cd028`): the
/// `RET 4` takes one word it never reads.
pub fn object_empty_callback_ov6(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0a2a0
/// Does nothing (`RET 4`): a virtual method that ignores `this` and its stack word.
pub fn object_empty_callback_ov7(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0b520
/// A virtual method that does nothing (its only reference is the vtable slot at `010cd3a8`; the
/// class is unconfirmed): the `RET 4` takes one word it never reads.
pub fn object_empty_callback_ov8(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d10760
pub fn object_empty_callback_ov9(_e: &mut Engine) {}

// Typed from 00d10770
pub fn object_empty_callback_ov10(_e: &mut Engine) {}

// Typed from 00d10780
pub fn object_empty_callback_ov11(_e: &mut Engine) {}

// Typed from 00d1f100
pub fn registry_empty_callback_ov2(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d1f120
pub fn registry_empty_callback_ov3(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d1f170
pub fn registry_empty_callback_ov4(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00d1fa10
/// No map name (thiscall, no stack words): does nothing. `00ca1fb0` calls it on every 0x30-byte
/// element of an array it empties.
pub fn object_empty_callback_ov12(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d39090
pub fn object_empty_callback_ov13(_e: &mut Engine) {}

// Typed from 00d3fde0
/// No map name (the function `00d400f0` stores it at `+0x14` of the agent record it fills): a
/// bare `RET`; no instruction reads a stack word and the exe has no direct caller, so it is
/// declared without words. It does nothing.
pub fn registry_empty_callback_ov5(_e: &mut Engine) {}

// Typed from 00d42780
/// No name in the engine map: a lone `RET`, so it reads nothing and does nothing. It is the word at
pub fn registry_empty_callback_ov6(_e: &mut Engine) {}

// Typed from 00d4b150
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b5178). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov14(_e: &mut Engine) {}

// Typed from 00d4b290
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b5210). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov15(_e: &mut Engine) {}

// Typed from 00d4b2b0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b5228). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov16(_e: &mut Engine) {}

// Typed from 00d4b360
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b520c). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov17(_e: &mut Engine) {}

// Typed from 00d4b370
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b5224). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov18(_e: &mut Engine) {}

// Typed from 00d4bef0
pub fn registry_empty_callback_ov7(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d6add0
pub fn registry_empty_callback_ov8(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d87bd0
/// Empty `thiscall` with one stack word (`RET 4`): does nothing. The class is unconfirmed.
pub fn object_empty_callback_ov19(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d87be0
/// Empty `thiscall` with one stack word (`RET 4`): does nothing, as `00d87bd0`. The class is
/// unconfirmed.
pub fn object_empty_callback_ov20(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00da0600
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b70d0). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov21(_e: &mut Engine) {}

// Typed from 00da0620
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b70e8). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov22(_e: &mut Engine) {}

// Typed from 00da0640
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b70e4). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov23(_e: &mut Engine) {}

// Typed from 00da0650
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011b7144). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov24(_e: &mut Engine) {}

// Typed from 00da0960
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_material_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0980
///
/// What it does:
/// an empty function (a lone `RET`) that reads neither word.
pub fn hkp_material_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00da0990
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_range_real_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09b0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_range_int32_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09d0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_ui_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09f0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_gizmo_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a10
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_modeler_node_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a30
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_link_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a50
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_semantics_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a70
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_description_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a90
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_array_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0ab0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_data_object_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0ad0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_documentation_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da2da0
/// A function that only returns (a plain `RET`: no arguments, no result). The exe's name for it
/// is unknown (it sits between the stack tracer's deleting destructor and the job tables).
pub fn object_empty_callback_ov25(_e: &mut Engine) {}

// Typed from 00dccb20
pub fn registry_empty_callback_ov9(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dccb40
pub fn registry_empty_callback_ov10(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dd4b00
/// Unnamed in the engine map: a bare `RET` (no arguments, no result).
pub fn object_empty_callback_ov26(_e: &mut Engine) {}

// Typed from 00df64a0
pub fn registry_empty_callback_ov11(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00df6540
pub fn registry_empty_callback_ov12(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb250
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb350
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_mesh_section_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb370
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hk_mesh_section_cinfo_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb4b0
///
/// What it does:
/// an empty function (a lone `RET`) that reads neither word.
pub fn hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfb4c0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb4e0
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hka_key_frame_hierarchy_utility_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb500
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb520
///
/// What it does:
/// an empty function (a lone `RET`) that reads neither word.
pub fn hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfb530
///
/// What it does:
/// an empty function (a lone `RET`) that does not read its word.
pub fn hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb850
pub fn registry_empty_callback_ov13(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb870
pub fn registry_empty_callback_ov14(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb910
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011ba09c). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov27(_e: &mut Engine) {}

// Typed from 00dfb930
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011ba0b4). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov28(_e: &mut Engine) {}

// Typed from 00dfb9c0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011ba230). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov29(_e: &mut Engine) {}

// Typed from 00dfbab0
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011ba274). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov30(_e: &mut Engine) {}

// Typed from 00dfbb00
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011ba300). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov31(_e: &mut Engine) {}

// Typed from 00dfbb10
/// No name in the engine map (Ghidra never created it; ghidra_gaps.tsv: data 011ba304). A bare `RET`: it reads no stack
/// word and leaves no result.
pub fn object_empty_callback_ov32(_e: &mut Engine) {}

// Typed from 00e360e0
/// No name in the engine map: a method that does nothing (`RET 4`: it takes one stack word it
/// never reads). The class is unconfirmed.
pub fn object_empty_callback_ov33(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e467c0
/// Virtual, `RET 4`: does nothing; the stack word is not read.
pub fn object_empty_callback_ov34(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e5cee0
/// An empty function (a single `RET`, no arguments).
pub fn object_empty_callback_ov35(_e: &mut Engine) {}

// Typed from 00e52f10
/// No name in the engine map (address held in the static data word at 011be4ac): reads no argument and only returns; how many words its callers push is not confirmed.
pub fn signedquaternion_empty_callback(_e: &mut Engine) {}

// Typed from 00e52f20
/// No name in the engine map (address held in the static data word at 011be4b0): reads no argument and only returns; how many words its callers push is not confirmed.
pub fn signedquaternion_empty_callback_ov2(_e: &mut Engine) {}

// Typed from 00e52f30
/// No name in the engine map (address held in the static data word at 011be4a4): reads no argument and only returns; how many words its callers push is not confirmed.
pub fn signedquaternion_empty_callback_ov3(_e: &mut Engine) {}

// Typed from 00e46e70
/// Virtual, `RET 4`: does nothing; the stack word is not read.
pub fn object_empty_callback_ov36(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d1f1a0
pub fn object_read_constructed_vtable(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x220, 0x00c9_ce00)
}

// Typed from 00d4b1a0
pub fn object_read_constructed_vtable_ov2(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x70, 0x00d4_a170)
}

// Typed from 00d4b200
pub fn object_read_constructed_vtable_ov3(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x30, 0x00d4_9c40)
}

// Typed from 00d4b260
pub fn object_read_constructed_vtable_ov4(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x110, 0x00d4_a180)
}

// Typed from 00d4b330
pub fn object_read_constructed_vtable_ov5(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0xf0, 0x00d5_6f10)
}

// Typed from 00d4be60
pub fn object_read_constructed_vtable_ov6(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x50, 0x00d4_b3b0)
}

// Typed from 00d4bec0
pub fn object_read_constructed_vtable_ov7(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x70, 0x00d4_ba30)
}

// Typed from 00d4bf40
pub fn object_read_constructed_vtable_ov8(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x60, 0x00dc_d380)
}

// Typed from 00d6aec0
pub fn object_read_constructed_vtable_ov9(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0xf0, 0x00c9_0e00)
}

// Typed from 00dced70
pub fn object_read_constructed_vtable_ov10(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x30, 0x00d4_dfc0)
}

// Typed from 00dfb2b0
pub fn object_read_constructed_vtable_ov11(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x40, 0x00df_b2d0)
}

// Typed from 00dfb400
pub fn object_read_constructed_vtable_ov12(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x20, 0x00e2_ea20)
}

// Typed from 00dfb460
pub fn object_read_constructed_vtable_ov13(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x30, 0x00e2_ebc0)
}

// Typed from 00dfba80
pub fn object_read_constructed_vtable_ov14(e: &mut Engine) -> u32 {
    constructed_vtable(e, 0x30, 0x00e3_4800)
}

// Typed from 00d4b170
pub fn object_finish_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00d4_a170, &args![object, flag]);
    }
}

// Typed from 00d4b1d0
pub fn object_finish_object_ov2(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00d4_9c40, &args![object, flag]);
    }
}

// Typed from 00d4b230
pub fn object_finish_object_ov3(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00d4_a180, &args![object, flag]);
    }
}

// Typed from 00d4b2d0
pub fn object_finish_object_ov4(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00d5_6470, &args![object, flag]);
    }
}

// Typed from 00d4b300
pub fn object_finish_object_ov5(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00d5_6f10, &args![object, flag]);
    }
}

// Typed from 00dfb3d0
pub fn hk_memory_resource_handle_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00e2_ea20, &args![object, flag]);
    }
}

// Typed from 00dfb430
pub fn hk_memory_resource_container_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00e2_ebc0, &args![object, flag]);
    }
}

// Typed from 00dfb950
pub fn object_finish_object_ov6(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00ce_5360, &args![object, flag]);
    }
}

// Typed from 00dfba50
pub fn object_finish_object_ov7(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        e.call(0x00e3_4800, &args![object, flag]);
    }
}

// Typed from 00d1f180
pub fn registry_finish_loaded_object(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00c9_ce00, &args![object.addr(), finishing]);
    }
}

// Typed from 00d47f40
pub fn registry_finish_loaded_object_ov2(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00d4_8300, &args![object.addr(), finishing]);
    }
}

// Typed from 00d47f70
pub fn registry_finish_loaded_object_ov3(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00d4_8320,
            super::fields::object_pass_through(e, object, finishing)
        );
    }
}

// Typed from 00d4be30
pub fn registry_finish_loaded_object_ov4(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00d4_b3b0, &args![object.addr(), finishing]);
    }
}

// Typed from 00d4be90
pub fn registry_finish_loaded_object_ov5(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00d4_ba30, &args![object.addr(), finishing]);
    }
}

// Typed from 00d4bf10
pub fn registry_finish_loaded_object_ov6(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00dc_d380, &args![object.addr(), finishing]);
    }
}

// Typed from 00d6ae90
pub fn registry_finish_loaded_object_ov7(e: &mut Engine, object: Ptr, finishing: u32) {
    if !object.is_null() {
        e.call(0x00c9_0e00, &args![object.addr(), finishing]);
    }
}
