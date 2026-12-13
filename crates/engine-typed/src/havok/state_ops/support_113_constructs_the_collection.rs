use engine_core::prelude::*;
const ONE: u32 = 0x0101_2068;
const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;
// Typed from 00e3dae0
pub fn constructs_the_collection(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    let base = this.addr();
    e.call(SHAPE_COLLECTION_CONSTRUCT, &args![this, 0x10u32, 6u32]);
    e.mem.set_u32(base + 0x28, x87_quiet_bits(value.to_bits()));
    e.mem.set_u32(base, 0x010e_ba5c);
    e.mem.set_u32(base + 0x10, 0x010e_ba3c);
    e.mem.set_u32(base + 0x18, 0x11);
    e.mem.set_u32(base + 0x1c, 0x12);
    e.mem.set_u32(base + 0x20, 0x3ffff);
    e.mem.set_u32(base + 0x24, 0x1ffff);
    let one: u32 = e.global(ONE);
    for array in [0x30u32, 0x3c, 0x48, 0x54, 0x60, 0x6c, 0x78, 0x84] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32(base + array + 4, 0);
        e.mem.set_u32(base + array + 8, 0x8000_0000);
    }
    e.mem.set_u32(base + 0xc0, 0);
    e.mem.set_u16(base + 0xc4, 0);
    e.mem.set_u16(base + 0xc6, 0);
    e.mem.set_u32(base + 0xc8, 0);
    e.mem.set_u32(base + 0xcc, 0);
    e.mem.set_u32(base + 0xd0, 0x8000_0000);
    e.mem.set_u8(base + 0x2c, 6);
    for lane in 0..4 {
        e.mem.set_u32(base + 0xe0 + 4 * lane, one);
    }
    this
}
