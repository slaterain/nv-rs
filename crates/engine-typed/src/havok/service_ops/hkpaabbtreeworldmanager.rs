use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AABB_TREE_CONSTRUCT: u32 = 0x00d9_c180;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const WORLD_ADD_LISTENERS: [u32; 4] = [0x00c9_3820, 0x00c9_3860, 0x00c9_38a0, 0x00c9_3920];
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d08cf0
pub fn hkp_aabb_tree_world_manager_construct(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    mode: u32,
    margin: f32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 0x14, 0x0102_f13c);
    e.mem.set_u32(base + 0x18, 0x0104_e3d0);
    e.mem.set_u32(base + 0x1c, 0x0104_de10);
    e.mem.set_u32(base + 0x20, 0x010c_cf7c);
    e.mem.set_u32(base, 0x010c_d078);
    e.mem.set_u32(base + 0x14, 0x010c_d05c);
    e.mem.set_u32(base + 0x18, 0x010c_d044);
    e.mem.set_u32(base + 0x1c, 0x010c_d034);
    e.mem.set_u32(base + 0x20, 0x010c_d024);
    e.mem.set_u32(base + 0x28, world);
    e.mem.set_u32(base + 0x44, 0);
    e.mem.set_u32(base + 0x48, 0);
    e.mem.set_u32(base + 0x4c, 0x8000_0000);
    e.mem.set_u32(base + 0x50, 0);
    e.mem.set_u32(base + 0x54, 0);
    e.mem.set_u32(base + 0x58, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(MAP_RESERVE, &args![base + 0x50, allocator, 0u32]);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x34, 0);
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x10u32]).u32();
    e.mem.set_u32(base + 0x3c, block);
    let allocator = router_allocator(e);
    let semaphore_block = e.vcall(allocator, 4, &args![4u32]).u32();
    let semaphore = if semaphore_block != 0 {
        typed_call!(
            FAMILY,
            0x00d0_4350,
            crate::havok::sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(
                e,
                Ptr::new(semaphore_block),
                0u32,
                1000u32
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base + 0x6c, semaphore);
    e.mem.set_u32(base + 0x40, x87_quiet_bits(margin.to_bits()));
    e.mem.set_u32(base + 8, 1);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0xc, 0);
    if mode == 0 {
        e.mem.set_u8(base + 0x24, 1);
    } else if mode == 1 {
        e.mem.set_u8(base + 0x24, 0);
    }
    for (index, add_lanes) in WORLD_ADD_LISTENERS.into_iter().enumerate() {
        let world = e.mem.u32(base + 0x28);
        e.call(
            add_lanes,
            &args![
                world,
                base + 0x14 + 4 * u32::try_from(index).expect("index fits in a game word")
            ],
        );
    }
    if e.mem.u8(base + 0x24) != 0 {
        let world = e.mem.u32(base + 0x28);
        let bounds = e.mem.u32(world + 0x78).wrapping_add(0x20);
        let allocator = router_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x80u32]).u32();
        let tree = if block != 0 {
            e.call(
                AABB_TREE_CONSTRUCT,
                &args![block, bounds, bounds + 0x10, bounds + 0x20],
            )
            .u32()
        } else {
            0
        };
        e.mem.set_u32(base + 0xc, tree);
    }
    e.mem.set_u8(base + 0x5c, 0);
    e.mem.set_u8(base + 0x68, 0);
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x64, 0x1e);
    typed_call!(
        FAMILY,
        0x00d0_8560,
        crate::havok::dispatch_ops::hkpaabbtreeworldmanager::resets_the_list_size_and_two_bytes(
            e, this
        )
    );
    this
}

// Typed from 00d099a0
pub fn builds_only_for_a_non_empty_active_list(
    e: &mut Engine,
    this: Ptr,
    array: u32,
    job_queue: u32,
    thread_pool: u32,
) {
    let base = this.addr();
    if e.mem.u32(base + 0x48) == 0 {
        return;
    }
    let world = e.mem.u32(base + 0x28);
    typed_call!(
        FAMILY,
        0x00d0_94a0,
        crate::havok::dispatch_ops::hkpaabbtreeworldmanager::build_kd_tree(
            e,
            this,
            base + 0x10,
            array,
            world,
            job_queue,
            thread_pool
        )
    );
}
