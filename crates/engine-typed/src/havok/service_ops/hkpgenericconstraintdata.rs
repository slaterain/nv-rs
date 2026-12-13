use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const RELEASE_OBJECT: u32 = 0x00c9_05b0;
const VTABLE: u32 = 0x010d_0b9c;
// Typed from 00d50c50
pub fn releases_the_objects_and_empties_the_member(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(t + 0x50) {
        let list = e.mem.u32(t + 0x4c);
        let object = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
        e.call(RELEASE_OBJECT, &args![object]);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00d5_1620,
        crate::havok::dispatch_ops::hkpgenericconstraintdata::empties_the_four_arrays(
            e,
            Ptr::<()>::new(t + 0x18)
        )
    );
    e.mem.set_u32(t, BASE_VTABLE);
}
