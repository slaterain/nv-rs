use engine_core::prelude::*;

// Typed from 00d47750
pub fn copies_the_pointer_and_adds_a_reference(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let pointer = e.mem.u32(source.addr());
    if pointer != 0 {
        e.call(0x00c9_0510, &args![pointer]);
    }
    e.mem.set_u32(this.addr(), pointer);
    this
}
