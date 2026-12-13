use engine_core::prelude::*;

// Typed from 00da0b30
pub fn hk_aabb_is_valid(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let this = this.addr();
    let mut valid = true;
    for lane in 0..3u32 {
        let minimum_bits = x87_quiet_bits(e.mem.u32(this + 4 * lane));
        if minimum_bits & 0x7f80_0000 == 0x7f80_0000 {
            valid = false;
            break;
        }
        let maximum_bits = x87_quiet_bits(e.mem.u32(this + 0x10 + 4 * lane));
        if maximum_bits & 0x7f80_0000 == 0x7f80_0000 {
            valid = false;
            break;
        }
        let minimum = e.mem.f32(this + 4 * lane);
        let maximum = e.mem.f32(this + 0x10 + 4 * lane);
        let unordered = minimum.is_nan() || maximum.is_nan();
        let below = unordered || maximum < minimum;
        let flags = u8::from(below) | (u8::from(unordered) << 2);
        if flags.count_ones() % 2 == 1 {
            valid = false;
            break;
        }
    }
    // 00da0b78 / 00da0b85: EAX = the `result` word, then the byte is written through it.
    e.mem.set_u8(result.addr(), u8::from(valid));
    result
}
