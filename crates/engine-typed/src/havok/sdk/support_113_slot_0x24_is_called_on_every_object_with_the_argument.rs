use engine_core::prelude::*;
const ELEMENT_SLOT_WITH_ARGUMENT: u32 = 0x24;
const ELEMENT_SLOT: u32 = 0x28;
// Typed from 00e42650
pub fn slot_0x24_is_called_on_every_object_with_the_argument(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
) {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0xc));
    for index in 0..count.max(0) as u32 {
        let list = e.mem.u32(this.wrapping_add(8));
        let object = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
        e.vcall(object, ELEMENT_SLOT_WITH_ARGUMENT, &args![argument]);
    }
}

// Typed from 00e42680
pub fn slot_0x28_is_called_on_every_object(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0xc));
    for index in 0..count.max(0) as u32 {
        let list = e.mem.u32(this.wrapping_add(8));
        let object = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
        e.vcall(object, ELEMENT_SLOT, &[]);
    }
}
