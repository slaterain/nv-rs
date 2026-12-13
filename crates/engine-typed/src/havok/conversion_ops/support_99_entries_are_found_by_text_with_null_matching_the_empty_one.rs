use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00dd9270
pub fn entries_are_found_by_text_with_null_matching_the_empty_one(
    e: &mut Engine,
    this: u32,
    name: u32,
) -> i32 {
    let section = e.mem.u32(this + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let mut index = 0i32;
    if e.mem.i32(this + 0x10) > 0 {
        let mut offset = 0u32;
        loop {
            let table = e.mem.u32(this + 0xc);
            let text = e.mem.u32(table.wrapping_add(offset)) & 0xffff_fffe;
            let found = if text == 0 {
                name == 0
            } else if name == 0 {
                false
            } else {
                typed_call!(
                    FAMILY,
                    0x00cb_0fa0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                        e,
                        Ptr::new(text),
                        Ptr::new(name)
                    )
                ) == 0
            };
            if found {
                let section = e.mem.u32(this + 0x18);
                e.call(LEAVE_CRITICAL_SECTION, &args![section]);
                return index;
            }
            index += 1;
            offset = offset.wrapping_add(0xc);
            if index >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
    let section = e.mem.u32(this + 0x18);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    -1
}
