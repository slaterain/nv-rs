use super::layouts::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dbedb0
pub fn reserve_picks_the_power_of_two_slot_count(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    count: i32,
) {
    let wanted = count.wrapping_add(count);
    let mut slots = 8i32;
    if wanted > slots {
        loop {
            slots = slots.wrapping_add(slots);
            if slots >= wanted {
                break;
            }
        }
    }
    typed_call!(FAMILY,0x00db_ec60, crate::havok::link_ops::hkbinarytagfilewriter::resize_moves_every_element_and_frees_the_old_table(e, this.cast(), allocator, slots));
}
