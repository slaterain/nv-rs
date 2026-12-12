use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONTACTS: u32 = 0x44;
const ADD_REFERENCE: u32 = 0x00c9_0510;
// Typed from 00dcebd0
pub fn assignment_copies_the_words_into_storage_that_is_large_enough(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) {
    let (me, source) = (this.addr(), source.addr());
    typed_call!(FAMILY,0x00d0_6290, crate::havok::sdk::hkpphysicssystem::assignment_copies_the_arrays_the_name_and_the_trailing_fields(e, this, Ptr::new(source)));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(me + CONTACTS + 8);
    let capacity = (capacity_word & 0x3fff_ffff) as i32;
    if capacity < e.mem.i32(source + CONTACTS + 4) {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(me + CONTACTS);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let bytes = e.mem.u32(source + CONTACTS + 4).wrapping_mul(4);
        let (block, given) = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        e.mem.set_u32(me + CONTACTS, block);
        e.mem.set_i32(
            me + CONTACTS + 8,
            given.wrapping_add((given >> 31) & 3) >> 2,
        );
    }
    let count = e.mem.i32(source + CONTACTS + 4);
    let to = e.mem.u32(me + CONTACTS);
    e.mem.set_i32(me + CONTACTS + 4, count);
    let from = e.mem.u32(source + CONTACTS);
    for index in 0..count.max(0) as u32 {
        let word = e.mem.u32(from.wrapping_add(index * 4));
        e.mem.set_u32(to.wrapping_add(index * 4), word);
    }
}

// Typed from 00dcec70
pub fn adding_takes_a_reference_and_grows_a_full_array(e: &mut Engine, this: Ptr, object: u32) {
    let me = this.addr();
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
        let array = me + CONTACTS;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    4u32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(4)), object);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
    }
}
