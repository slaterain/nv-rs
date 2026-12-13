use engine_core::prelude::*;
fn write_byte(e: &mut Engine, this: Ptr, value: u8) -> u32 {
    let writer = e.mem.u32(this.addr() + 8);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), u32::from(value));
        e.vcall(writer, 0x10, &args![slot, 1u32]).u32()
    })
}
// Typed from 00d605b0
pub fn hk_oarchive_write8(e: &mut Engine, this: Ptr, value: u8) -> u32 {
    write_byte(e, this, value)
}

// Typed from 00d605d0
pub fn writes_the_low_byte(e: &mut Engine, this: Ptr, value: u8) -> u32 {
    write_byte(e, this, value)
}
