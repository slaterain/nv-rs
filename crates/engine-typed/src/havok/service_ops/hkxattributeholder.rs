use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e5c4d0
pub fn hkx_attribute_holder_find_attribute_variant_by_name(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    name: u32,
) -> Ptr {
    let index = typed_call!(FAMILY,0x00e5_c490, crate::havok::dispatch_ops::hkxattributeholder::the_name_search_ignores_case_and_the_flag_bit(e, this, name));
    // The exe's frame (`SUB ESP,0x8`, two pushes) taken with the arguments: the null source at
    // +0x8 (00e5c4e7); the temporary is the `name` argument's own slot, +0x18 past the return
    // address at +0x10 (00e5c4f8).
    e.with_stack(0x1c, |e, frame| {
        let frame = frame.addr();
        let null_source = frame + 8;
        e.mem.set_u32(null_source, 0);
        e.mem.set_u32(null_source + 4, 0);
        let temporary = frame + 0x18;
        e.mem.set_u32(frame + 0x14, out.addr());
        e.mem.set_u32(temporary, name);
        let slot = if index >= 0 {
            e
                .mem
                .u32(this.addr() + 4)
                .wrapping_add((index as u32).wrapping_mul(8))
                .wrapping_add(4)
        } else {
            typed_call!(FAMILY,0x00d4_7750, crate::havok::object_ops::support_93_copies_the_pointer_and_adds_a_reference::copies_the_pointer_and_adds_a_reference(e, Ptr::new(temporary), Ptr::new(null_source))).addr()
        };
        let value = e.mem.u32(slot);
        if value != 0 {
            e.call(ADD_REFERENCE, &args![value]);
        }
        let value = e.mem.u32(slot);
        e.mem.set_u32(out.addr(), value);
        if index < 0 {
            let held = e.mem.u32(temporary);
            if held != 0 {
                e.call(REMOVE_REFERENCE, &args![held]);
            }
        }
    });
    out
}
