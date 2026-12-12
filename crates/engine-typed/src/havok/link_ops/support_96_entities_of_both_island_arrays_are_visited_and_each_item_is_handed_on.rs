use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_ITEM: u32 = 0x00c9_c390;
// Typed from 00d87ca0
pub fn entities_of_both_island_arrays_are_visited_and_each_item_is_handed_on(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    let this = this.addr();
    typed_call!(
        FAMILY,
        0x00cb_1e00,
        crate::havok::dispatch_ops::hkmap::clear_keeps_only_the_not_owned_flag(
            e,
            Ptr::new(this.wrapping_add(0x30))
        )
    );
    for array in [world.wrapping_add(0x28), world.wrapping_add(0x34)] {
        let mut island_index = 0i32;
        while island_index < e.mem.i32(array + 4) {
            let data = e.mem.u32(array);
            let island = e
                .mem
                .u32(data.wrapping_add((island_index as u32).wrapping_mul(4)));
            let mut entity_index = 0i32;
            while entity_index < e.mem.i32(island + 0x4c) {
                let entities = e.mem.u32(island + 0x48);
                let entity = e
                    .mem
                    .u32(entities.wrapping_add((entity_index as u32).wrapping_mul(4)));
                let count = typed_call!(FAMILY,0x00c9_c380, crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(e, Ptr::new(entity)));
                let mut item_index = 0i32;
                while item_index < count {
                    let item = e.call(ENTITY_ITEM, &args![entity, item_index]).u32();
                    // The object embedded at `this + 0x40`: its vtable's slot `+4`.
                    e.vcall(this.wrapping_add(0x40), 4, &args![item]);
                    item_index += 1;
                }
                entity_index += 1;
            }
            island_index += 1;
        }
    }
}
