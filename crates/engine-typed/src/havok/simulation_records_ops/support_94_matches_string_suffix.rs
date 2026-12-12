use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d61700
pub fn matches_string_suffix(e: &mut Engine, this: Ptr, suffix: u32) -> bool {
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(suffix))
    );
    let size = e.mem.i32(this.addr().wrapping_add(4));
    if length > size.wrapping_sub(1) {
        return false;
    }
    let offset = size.wrapping_sub(length).wrapping_sub(1);
    if length > 0 {
        let data = e.mem.u32(this.addr()).wrapping_add(offset as u32);
        for index in 0..length as u32 {
            let ours = e.mem.u8(data.wrapping_add(index));
            let theirs = e.mem.u8(suffix.wrapping_add(index));
            if ours != theirs {
                return false;
            }
        }
    }
    true
}
