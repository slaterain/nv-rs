use engine_core::prelude::*;

// Typed from 00e455f0
pub fn the_layer_filter_answers_its_out_pointer(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    layers: u32,
    against: u32,
) -> u32 {
    let this = this.addr();
    if layers == 0 || against == 0 {
        let default = e.mem.u8(this.wrapping_add(0x30));
        e.mem.set_u8(out, default);
        return out;
    }
    let mut combined = 0u32;
    for bit in 0..32u32 {
        if layers & (1 << bit) != 0 {
            combined |= e.mem.u32(this.wrapping_add(0x34 + 4 * bit));
        }
    }
    e.mem.set_u8(out, u8::from(against & combined != 0));
    out
}
