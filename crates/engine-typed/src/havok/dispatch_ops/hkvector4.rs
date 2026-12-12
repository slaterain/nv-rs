use engine_core::prelude::*;

// Typed from 00c7f4a0
pub fn the_finite_check_stops_at_the_first_infinity_or_nan(
    e: &mut Engine,
    out: Ptr,
    count: i32,
    floats: Ptr,
) {
    let mut index = 0u32;
    while (index as i32) < count {
        let bits = x87_quiet_bits(e.mem.u32(floats.addr().wrapping_add(4 * index)));
        if bits & 0x7f80_0000 == 0x7f80_0000 {
            e.mem.set_u8(out.addr(), 0);
            return;
        }
        index += 1;
    }
    e.mem.set_u8(out.addr(), 1);
}
