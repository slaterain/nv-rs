use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECOMPUTE_CLASS_MEMBER_OFFSETS: u32 = 0x00db_7a80;
const STRING_COMPARE: u32 = 0x00cb_0fa0;
// Typed from 00db7ae0
pub fn hk_static_class_name_registry_get_class_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    let base = this.addr();
    e.call(RECOMPUTE_CLASS_MEMBER_OFFSETS, &args![this]);
    let classes = e.mem.u32(base + 0xc);
    if e.mem.u32(classes) == 0 {
        return 0;
    }
    let mut classes = classes;
    let mut index: u32 = 0;
    loop {
        let class = e.mem.u32(classes.wrapping_add(index.wrapping_mul(4)));
        let class_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let different = e.call(STRING_COMPARE, &args![name, class_name]).u32();
        classes = e.mem.u32(base + 0xc);
        if different == 0 {
            return e.mem.u32(classes.wrapping_add(index.wrapping_mul(4)));
        }
        index += 1;
        if e.mem.u32(classes.wrapping_add(index.wrapping_mul(4))) == 0 {
            return 0;
        }
    }
}
