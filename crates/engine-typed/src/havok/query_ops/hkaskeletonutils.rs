use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
// Typed from 00cddef0
pub fn hka_skeleton_utils_transform_model_pose_to_local_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    model: u32,
    out: u32,
) {
    typed_call!(FAMILY,0x00cd_dd20, crate::havok::vector_ops::hkaskeletonutils::hka_skeleton_utils_transform_world_pose_to_local_pose(e, count, parents, IDENTITY_TRANSFORM, model, out));
}
