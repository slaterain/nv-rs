use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_TAG: u32 = 0x0126_9000;
// Typed from 00d67ce0
pub fn hkp_toi_count_viewer_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    let object = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            this,
            Ptr::new(world)
        )
    );
    e.mem.set_u32(object + 0x28, 0x0104_dd7c);
    e.mem.set_u32(object + 0x2c, 0x010c_cf7c);
    e.mem.set_u32(object + 0x30, 0x0102_f13c);
    e.mem.set_u32(object, 0x010d_1e6c);
    e.mem.set_u32(object + 8, 0x010d_1e4c);
    e.mem.set_u32(object + 0x20, 0x010d_1e3c);
    e.mem.set_u32(object + 0x28, 0x010d_1e1c);
    e.mem.set_u32(object + 0x2c, 0x010d_1e0c);
    e.mem.set_u32(object + 0x30, 0x010d_1df0);
    let map = object + 0x34;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    this
}

// Typed from 00d67e10
pub fn hkp_toi_count_viewer_register_viewer(e: &mut Engine) {
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = typed_call!(
        FAMILY,
        0x00dd_9380,
        crate::havok::scene_ops::hkprocessfactory::hk_process_factory_register_process(
            e,
            Ptr::new(factory),
            0x010d_1de0u32,
            0x00d6_7d60u32
        )
    );
    e.mem.set_u32(PROCESS_TAG, id);
}
