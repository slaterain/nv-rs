use engine_core::prelude::*;

// Typed from 00e52860
pub fn the_float_copies_quiet_a_signalling_nan_1(e: &mut Engine, source: Ptr, out: Ptr) {
    for lane in 0..4u32 {
        let bits = x87_quiet_bits(e.mem.u32(source.addr() + 4 * lane));
        e.mem.set_u32(out.addr() + 4 * lane, bits);
    }
}

// Typed from 00e52ef0
pub fn the_float_copies_quiet_a_signalling_nan_2(e: &mut Engine, source: Ptr, out: Ptr) {
    for lane in 0..4u32 {
        let bits = x87_quiet_bits(e.mem.u32(source.addr() + 4 * lane));
        e.mem.set_u32(out.addr() + 4 * lane, bits);
    }
}
