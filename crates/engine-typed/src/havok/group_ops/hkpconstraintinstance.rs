use engine_core::prelude::*;

// Typed from 00cf2fb0
pub fn is_constrained_to_world(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let second = e.mem.u32(this.addr() + 0x18);
    let constrained = if second == 0 {
        true
    } else {
        let first = e.mem.u32(this.addr() + 0x14);
        let world = e.mem.u32(first + 8);
        world != 0 && second == e.mem.u32(world + 0x24)
    };
    e.mem.set_u8(out.addr(), u8::from(constrained));
    out
}
