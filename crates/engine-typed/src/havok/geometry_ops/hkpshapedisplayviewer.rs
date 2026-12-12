use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn find_property(e: &Engine, object: u32, key: u32) -> Option<u32> {
    let count = e.mem.i32(object + 0x7c);
    let mut index = 0;
    if count > 0 {
        let records = e.mem.u32(object + 0x78);
        loop {
            if e.mem.u32(records + 16 * index) == key {
                return Some(index);
            }
            index += 1;
            if index as i32 >= count {
                break;
            }
        }
    }
    None
}
// Typed from 00d652c0
pub fn property_choice_takes_the_first_record_that_is_present(
    e: &mut Engine,
    object: Ptr,
    use_first: u8,
    out: Ptr,
) -> u32 {
    let object = object.addr();
    let out = out.addr();
    let (a_1135, a_1235, a_1234) = e.with_stack(0x10, |e, frame| {
        let first = frame.addr();
        let second = frame.addr() + 8;
        let found = typed_call!(
            FAMILY,
            0x00c6_d840,
            crate::havok::bodies::get_property(
                e,
                Ptr::new(object),
                Ptr::new(first),
                0x1135u32,
                0u32
            )
        )
        .addr();
        let value_1135 = e.mem.u32(found);
        e.mem.set_u32(first, value_1135);
        let found = typed_call!(
            FAMILY,
            0x00c6_d840,
            crate::havok::bodies::get_property(
                e,
                Ptr::new(object),
                Ptr::new(second),
                0x1235u32,
                0u32
            )
        )
        .addr();
        let value_1235 = e.mem.u32(found);
        let found = typed_call!(
            FAMILY,
            0x00c6_d840,
            crate::havok::bodies::get_property(
                e,
                Ptr::new(object),
                Ptr::new(second),
                0x1234u32,
                0u32
            )
        )
        .addr();
        let value_1234 = e.mem.u32(found);
        (e.mem.u32(first), value_1235, value_1234)
    });
    e.mem.set_u8(out, 0);
    if use_first != 0 && find_property(e, object, 0x1234).is_some() {
        if a_1234 != 0 {
            return a_1234;
        }
        e.mem.set_u8(out, 1);
        return a_1234;
    }
    if find_property(e, object, 0x1235).is_some() {
        if a_1235 != 0 {
            return a_1235;
        }
        e.mem.set_u8(out, 1);
        return 0;
    }
    if find_property(e, object, 0x1135).is_some() {
        if a_1135 != 0 {
            return a_1135;
        }
        e.mem.set_u8(out, 1);
        return 0;
    }
    0
}
