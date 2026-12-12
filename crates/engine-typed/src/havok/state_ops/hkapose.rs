use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_COPY: u32 = 0x00cb_1260;
fn bone_count(e: &Engine, pose: u32) -> i32 {
    e.mem.u32(e.mem.u32(pose) + 0x1c) as i32
}
fn flag_address(e: &Engine, pose: u32, index: i32) -> u32 {
    e.mem
        .u32(pose + 0x1c)
        .wrapping_add((index as u32).wrapping_mul(4))
}
// Typed from 00cd9f60
pub fn copying_transforms_in_marks_the_other_space_stale(e: &mut Engine, this: Ptr, source: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    let from = e.mem.u32(source.addr());
    let model = e.mem.u32(pose + 0x10);
    e.call(
        MEM_COPY,
        &args![model, from, (count as u32).wrapping_mul(0x30)],
    );
    let mut index = 0;
    while index < count {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 1);
        index += 1;
    }
    e.mem.set_u8(pose + 0x29, 0);
    e.mem.set_u8(pose + 0x28, 1);
}

// Typed from 00cdb0a0
pub fn the_local_space_accessors_sync_first(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00cd_a690,
        crate::havok::object_ops::hkapose::hka_pose_sync_local_space(e, this)
    );
    typed_call!(FAMILY,0x00cd_9fb0, crate::havok::object_ops::hkapose::the_local_transform_getter_marks_every_model_transform_stale(e, this))
}
