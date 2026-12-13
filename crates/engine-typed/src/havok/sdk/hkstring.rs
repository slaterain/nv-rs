use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cb0fe0
pub fn hk_string_str_casecmp(e: &mut Engine, left: u32, right: u32) -> i32 {
    let mut index = 0;
    loop {
        let left_byte = e.mem.u8(left + index);
        if left_byte == 0 && e.mem.u8(right + index) == 0 {
            return 0;
        }
        let mapped_left = u32::from(typed_call!(
            FAMILY,
            0x00cb_0f30,
            crate::havok::world::to_lower(e, left_byte as u32)
        ))
        .to_le_bytes()[0] as i8;
        let right_byte = e.mem.u8(right + index);
        let mapped_right = u32::from(typed_call!(
            FAMILY,
            0x00cb_0f30,
            crate::havok::world::to_lower(e, right_byte as u32)
        ))
        .to_le_bytes()[0] as i8;
        if mapped_left < mapped_right {
            return -1;
        }
        if mapped_left > mapped_right {
            return 1;
        }
        index += 1;
    }
}
