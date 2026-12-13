use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const KEY_FRAME_APPLY: u32 = 0x00d6_b8e0;
const NOT_OWNED: u32 = 0x8000_0000;
fn skeleton_count(e: &Engine, instance: u32) -> i32 {
    e.mem.u32(e.mem.u32(instance + 0x2c) + 0x1c) as i32
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00cdb3e0
pub fn hka_ragdoll_rigid_body_controller_reinitialize(e: &mut Engine, this: Ptr) {
    let states = e.mem.u32(this.addr() + 0x2c);
    typed_call!(FAMILY,0x00d6_b4b0, crate::havok::vector_ops::hkakeyframehierarchyutility::hka_key_frame_hierarchy_utility_initialize(e, Ptr::new(this.addr() + 0x18), Ptr::new(states)));
}

// Typed from 00cdb7c0
pub fn hka_ragdoll_rigid_body_controller_drive_to_pose(
    e: &mut Engine,
    this: Ptr,
    time_step: f32,
    poses: Ptr,
    transform: Ptr,
    errors: Ptr,
) {
    let controller = this.addr();
    let poses = poses.addr();
    let states = e.mem.u32(controller + 0x2c);
    e.with_stack(0x38, |e, target| {
        let target = target.addr();
        for offset in [0, 0x10, 0x20] {
            copy_vec(e, transform.addr() + offset, target + offset);
        }
        e.mem.set_u32(target + 0x34, states);
        let list = controller + 0x18;
        let count = e.mem.u32(list);
        let indices = if e.mem.u32(controller + 0x10) == count {
            e.mem.u32(controller + 0xc)
        } else {
            0
        };
        e.mem.set_u32(controller + 0x24, indices);
        let instance = e.mem.u32(controller + 0x38);
        let time = x87_quiet(time_step);
        if e.mem.u32(instance + 0xc) as i32 == skeleton_count(e, instance) {
            e.mem.set_u32(target + 0x30, poses);
            let controls = e.mem.u32(controller);
            e.call(
                KEY_FRAME_APPLY,
                &args![time, target, list, controls, errors],
            );
        } else {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let base = e.mem.u32(router);
            let size = count.wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
            e.mem.set_u32(router, size.wrapping_add(base));
            let mut bone = 0u32;
            while (bone as i32) < skeleton_count(e, instance) {
                let bodies = e.mem.u32(instance + 0x20);
                let body = e.mem.i32(bodies.wrapping_add(4 * bone));
                if body >= 0 {
                    let from = poses.wrapping_add(bone.wrapping_mul(0x30));
                    let to = base.wrapping_add((body as u32).wrapping_mul(0x30));
                    for offset in [0, 0x10, 0x20] {
                        copy_vec(e, from + offset, to + offset);
                    }
                }
                bone += 1;
            }
            e.mem.set_u32(target + 0x30, base);
            let controls = e.mem.u32(controller);
            e.call(
                KEY_FRAME_APPLY,
                &args![time, target, list, controls, errors],
            );
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.set_u32(router, base);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            if ((count | NOT_OWNED) as i32) >= 0 {
                let allocator = e.mem.u32(router + 0x10);
                let bytes = (count & CAPACITY_MASK).wrapping_mul(0x30);
                e.vcall(allocator, 0x10, &args![base, bytes]);
            }
        }
    });
}
