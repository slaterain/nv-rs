use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d0a4f0
pub fn destroys_the_tree_and_frees_it(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_d278);
    e.mem.set_u32(base + 0x14, 0x010c_d25c);
    e.mem.set_u32(base + 0x18, 0x010c_d244);
    let owner = e.mem.u32(base + 0x1c);
    typed_call!(
        FAMILY,
        0x00c9_17a0,
        crate::havok::hkpworld_a::null_entity_listener(e, Ptr::new(owner), base + 0x14)
    );
    let owner = e.mem.u32(base + 0x1c);
    typed_call!(
        FAMILY,
        0x00c9_17f0,
        crate::havok::hkpworld_a::null_phantom_listener(e, Ptr::new(owner), base + 0x18)
    );
    let tree = e.mem.u32(base + 0x10);
    if tree != 0 {
        typed_call!(
            FAMILY,
            0x00d9_7850,
            crate::havok::sdk::hkkdtree::hk_kd_tree_destructor(e, Ptr::new(tree))
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![tree, 0x50u32]);
    }
    e.mem.set_u32(base, 0x0102_e388);
    e.mem.set_u32(base + 0x18, 0x0104_e3d0);
    e.mem.set_u32(base + 0x14, 0x0102_f13c);
}
