use engine_core::prelude::*;

// Typed from 00c84f10
pub fn asks_the_object_unless_the_index_is_minus_one(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    if index != -1 {
        let object = e.vcall(this.addr(), 0xcc, &args![]).u32();
        if object != 0 {
            return e.vcall(object, 0xe0, &args![index]).u32();
        }
    }
    e.mem.u32(this.addr() + 0x10) & 0x1f
}

// Typed from 00c84f50
pub fn tests_the_end_of_the_chain(e: &mut Engine, this: u32, selector: u32, mask: u32) -> u32 {
    let mut object = this;
    if selector != 0xffff_ffff {
        loop {
            let next = e.vcall(object, 0xcc, &args![]).u32();
            if next == 0 || next == object {
                break;
            }
            object = next;
        }
    }
    let masked_non_zero = u32::from(e.mem.u32(object + 0x10) & mask != 0);
    (mask & 0xffff_ff00) | u32::from(masked_non_zero == mask)
}
