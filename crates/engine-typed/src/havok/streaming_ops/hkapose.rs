use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cda8d0
pub fn hka_pose_get_synced_pose_model_space(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00cd_a340,
        crate::havok::object_ops::hkapose::hka_pose_sync_model_space(e, this)
    );
    this.addr() + 0x10
}
