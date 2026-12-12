use engine_core::prelude::*;

// Typed from 00c761f0
pub fn flags_the_kinds_four_and_five(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let kind = e.mem.u8(this.addr() + 0xe8);
    e.mem.set_u8(out.addr(), u8::from(kind == 5 || kind == 4));
    out
}
