use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d3fd60
pub fn answers_the_slot_count_when_the_value_is_not_there(
    e: &mut Engine,
    first: Ptr,
    object: Ptr,
    value: u32,
) -> u32 {
    let base = object.addr();
    let count = u32::from(e.mem.u8(base.wrapping_add(0x21)));
    if count == 0 {
        return 0;
    }
    let wanted = u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]);
    let mut index = 0u32;
    let mut slot = base.wrapping_add(2);
    loop {
        if e.mem.u16(slot) == wanted {
            typed_call!(
                FAMILY,
                0x00db_0900,
                crate::havok::sdk::hkpboxboxmanifold::hkp_box_box_manifold_remove_point(
                    e, object, index
                )
            );
            let counter = e.mem.u8(first.addr().wrapping_add(2)).wrapping_sub(1);
            e.mem.set_u8(first.addr().wrapping_add(2), counter);
            return first.addr();
        }
        index += 1;
        slot = slot.wrapping_add(4);
        if index >= count {
            return index;
        }
    }
}

// Typed from 00d3fda0
pub fn stores_into_the_first_free_slot(
    e: &mut Engine,
    _unused_1: u32,
    object: Ptr,
    value: u32,
) -> u32 {
    let base = object.addr();
    let count = u32::from(e.mem.u8(base + 0x21));
    let mut index = 0u32;
    if count == 0 {
        return 0;
    }
    let mut slot = base + 2;
    loop {
        if e.mem.u16(slot) == 0xffff {
            e.mem.set_u16(
                base + index * 4 + 2,
                u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
            );
            return index;
        }
        index += 1;
        slot += 4;
        if index >= count {
            return index;
        }
    }
}
