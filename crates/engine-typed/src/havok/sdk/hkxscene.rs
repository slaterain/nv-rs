use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SCENE_VTABLE: u32 = 0x010e_99d8;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
// Typed from 00e4a6a0
pub fn hkx_scene_hkx_scene(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, SCENE_VTABLE);
    e.call(STRING_PTR_CONSTRUCT, &args![base + 8]);
    e.call(STRING_PTR_CONSTRUCT, &args![base + 0xc]);
    e.mem.set_f32(base + 0x10, 0.0);
    e.mem.set_u32(base + 0x14, 0);
    for array in 0..8u32 {
        let at = base + 0x18 + 0xc * array;
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
    }
    let identity = typed_call!(
        FAMILY,
        0x00cd_4b50,
        crate::havok::registry::hk_matrix3_get_identity(e)
    );
    for row in 0..3u32 {
        for lane in 0..4u32 {
            let word = e.mem.u32(identity + 0x10 * row + 4 * lane);
            e.mem.set_u32(base + 0x80 + 0x10 * row + 4 * lane, word);
        }
    }
    this
}
