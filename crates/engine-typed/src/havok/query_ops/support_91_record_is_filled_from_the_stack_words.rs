use engine_core::prelude::*;

// Typed from 00cfcba0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn record_is_filled_from_the_stack_words(
    e: &mut Engine,
    this: Ptr,
    w0: u16,
    p1: Ptr,
    w2: u32,
    w3: u32,
    w4: u32,
    w5: u32,
    w6: u32,
    w7: u32,
    w8: u32,
    f9: f32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 4, w5);
    e.mem.set_u32(base, w4);
    e.mem.set_u32(base + 8, 1);
    e.mem.set_u32(base + 0x1c, x87_quiet_bits(f9.to_bits()));
    e.mem.set_u32(base + 0x14, w7);
    e.mem.set_u32(base + 0x10, w6);
    e.mem.set_u32(base + 0x28, w2);
    e.mem.set_u32(base + 0x18, w8);
    e.mem.set_u32(base + 0x2c, w3);
    e.mem.set_u32(base + 0x24, p1.addr());
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u16(base + 0x30, w0);
    if e.mem.u32(p1.addr() + 8) == 0 {
        let word = e.mem.u16(p1.addr() + 0x12);
        e.mem.set_u16(base + 0x32, word);
    } else {
        e.mem.set_u16(base + 0x32, 0);
    }
    this
}
