use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00df8800
pub fn wrap_job_array(e: &mut Engine, owner: u32, job: u32) -> u32 {
    crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record(e, 0x010d_bab0);
    // The exe's frame: A at +4 (data, size, capacity), B at +0x10.
    e.with_stack(0x1c, |e, frame| {
        let array = frame.addr() + 4;
        let object = frame.addr() + 0x10;
        let data = e.mem.u32(job + 0x50);
        e.mem.set_u32(array, data);
        let size = e.mem.u32(job + 0x5c);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, size | 0x8000_0000);
        typed_call!(FAMILY,0x00d9_df50, crate::havok::scene_ops::hkpcollidablemediator::hkp_collidable_mediator_ctor(e, Ptr::new(object), Ptr::new(array), Ptr::new(0u32)));
        let first = e.mem.u32(job + 0x58);
        let second = e.mem.u32(job + 0x5c);
        let third = e.mem.u32(job + 0x54);
        typed_call!(FAMILY,0x00d9_dab0, crate::havok::dispatch_ops::hkkdtreebuildingutils::hk_kd_tree_building_utils_project_primitives(e, Ptr::new(object), first as i32, second as i32, Ptr::new(third)));
        let result = typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(owner), job, Ptr::new(job), 0u32));
        e.mem.set_u32(object, 0x0102_e388);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let storage = e.mem.u32(array);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![storage, bytes]);
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record(e, 0x010c_41f8);
        result
    })
}
