use engine_core::prelude::*;
const MINUS_FOUR_TENTHS: u32 = 0x010d_3d48;
const MINUS_SIXTH_TENTHS: u32 = 0x010d_3d58;
const ONE_SIXTY_FOURTH: u32 = 0x010d_3d50;
fn fistp_truncate_low(value: f64) -> u32 {
    u32::from_le_bytes(
        engine_core::x87::fistp_chop64(value).to_le_bytes()[..4]
            .try_into()
            .unwrap(),
    )
}
// Typed from 00d881d0
pub fn nothing_beyond_the_record_is_written(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    start: u32,
    size: u32,
    out: u32,
) {
    e.mem.set_u32(out + 4, second);
    e.mem.set_u32(out, first);
    // `size & 0x8000000f`, then the remainder the compiler makes of it (the sign of `size`).
    let remainder = (size as i32) % 16;
    e.mem.set_u32(out + 8, third);
    let n = (size as i32).wrapping_sub(remainder);
    let aligned_start = start.wrapping_add(0xf) & 0xffff_fff0;
    let times_ten = n.wrapping_mul(10);
    let scaled_ten = (times_ten.wrapping_add((times_ten >> 31) & 0x3f)) >> 6;
    let b = (scaled_ten as u32).wrapping_add(aligned_start) & 0xffff_fff0;
    let times_four = n.wrapping_mul(4);
    let scaled_four = (times_four.wrapping_add((times_four >> 31) & 0x3f)) >> 6;
    let c = (scaled_four as u32).wrapping_add(b) & 0xffff_fff0;
    e.mem.set_u32(out + 0x20, c);
    e.mem.set_u32(out + 0x1c, c);
    e.mem.set_u32(out + 0x10, b);
    e.mem.set_u32(out + 0x18, b);
    e.mem.set_u32(out + 0xc, aligned_start);
    // `FILD` of `n * 40` then `FSTP`/`FLD` as a float.
    let forty = f64::from(n.wrapping_mul(40) as f32);
    let scale: f64 = e.mem.f64(MINUS_SIXTH_TENTHS);
    let sixty_fourth: f64 = e.mem.f64(ONE_SIXTY_FOURTH);
    let first_shift = fistp_truncate_low(rounded(rounded(scale * forty) * sixty_fourth));
    let d = c.wrapping_sub(first_shift) & 0xffff_fff0;
    e.mem.set_u32(out + 0x30, d);
    e.mem.set_u32(out + 0x24, d);
    let second_scale: f64 = e.mem.f64(MINUS_FOUR_TENTHS);
    let second_shift = fistp_truncate_low(rounded(sixty_fourth * rounded(forty * second_scale)));
    let f = d.wrapping_sub(second_shift) & 0xffff_fff0;
    e.mem.set_u32(out + 0x14, aligned_start);
    let stored_c = e.mem.u32(out + 0x20);
    e.mem.set_u32(out + 0x44, start.wrapping_add(n as u32));
    e.mem.set_u32(out + 0x28, stored_c);
    e.mem.set_u32(out + 0x2c, stored_c);
    let stored_d = e.mem.u32(out + 0x30);
    e.mem.set_u32(out + 0x34, f);
    e.mem.set_u32(out + 0x40, f);
    e.mem.set_u32(out + 0x48, f);
    e.mem.set_u32(out + 0x4c, f);
    e.mem.set_u32(out + 0x38, stored_d);
    e.mem.set_u32(out + 0x3c, stored_d);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
