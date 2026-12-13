use engine_core::prelude::*;

// Typed from 00df71c0
pub fn returns_the_float(e: &mut Engine, this: Ptr) -> f32 {
    let inner = e.mem.u32(this.addr() + 0x10);
    x87_quiet(e.mem.f32(inner + 4))
}
