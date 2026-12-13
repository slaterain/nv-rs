use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTOR_VTABLE: u32 = 0x010c_ce98;
// Typed from 00d06d90
pub fn hk_statistics_collector_get_referenced_object_size(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) -> u32 {
    let base = this.addr();
    let size = u32::from(e.mem.u16(object + 4)) & 0x7fff;
    if size != 0 || e.mem.u8(base + 0x10) == 0 {
        return size;
    }
    let finder = e.mem.u32(base + 0xc);
    let class = e.vcall(finder, 0x10, &args![object]).u32();
    if class == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00d4_70d0,
        crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
    ) as u32
}

// Typed from 00d06f50
pub fn hk_statistics_collector_constructor(e: &mut Engine, this: Ptr, class_finder: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, COLLECTOR_VTABLE);
    e.mem.set_u32(base + 0xc, class_finder);
    e.mem.set_u8(base + 0x10, 0);
    this
}
