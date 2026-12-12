use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STOP_CLASS: u32 = 0x0126_8748;
// Typed from 00cf6170
pub fn hk_statistics_collector_util_has_contents(e: &mut Engine, out: u32, class: u32) -> u32 {
    let mut class = class;
    while class != 0 && class != STOP_CLASS {
        if typed_call!(
            FAMILY,
            0x00d4_6f70,
            crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(class))
        ) > 0
        {
            e.mem.set_u8(out, 1);
            return out;
        }
        class = typed_call!(
            FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, Ptr::new(class))
        );
    }
    e.mem.set_u8(out, 0);
    out
}
