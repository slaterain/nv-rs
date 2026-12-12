use engine_core::prelude::*;

// Typed from 00d06d50
pub fn the_first_non_zero_answer_is_returned(e: &mut Engine, this: Ptr, object: Ptr) -> u32 {
    if object.is_null() {
        return 0;
    }
    let answer = e.vcall(object.addr(), 4, &args![]).u32();
    if answer != 0 {
        return answer;
    }
    let next = e.mem.u32(this.addr() + 0xc);
    if next == 0 {
        return 0;
    }
    e.vcall(next, 0x10, &args![object]).u32()
}
