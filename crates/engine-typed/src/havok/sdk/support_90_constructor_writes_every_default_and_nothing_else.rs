use engine_core::prelude::*;
const OBJECT_VTABLE: u32 = 0x0102_f0ec;
fn copy_float(e: &mut Engine, source: u32, destination: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}
fn release_field(e: &mut Engine, field: u32) {
    let pointer = e.mem.u32(field);
    if pointer != 0 {
        e.call(RELEASE_FIELD, &args![pointer]);
    }
    e.mem.set_u32(field, 0);
}
const RELEASE_FIELD: u32 = 0x00c9_05b0;
// Typed from 00c90b80
pub fn constructor_writes_every_default_and_nothing_else(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, OBJECT_VTABLE);
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 0x58, 0);
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u32(base + 0x6c, 0);
    // Vectors, lane by lane (MOVSS loads keep the bits).
    let zero = e.mem.u32(0x0101_1d78);
    let down = e.mem.u32(0x010c_6370);
    for (lane, word) in [zero, down, zero, zero].into_iter().enumerate() {
        e.mem.set_u32(
            base + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
    e.mem.set_u8(base + 0xd2, 1);
    e.mem.set_u32(base + 0x20, 0x400);
    e.mem.set_u8(base + 0x29, 0);
    let low = e.mem.u32(0x0105_9ac8);
    for (lane, word) in [low, low, low, zero].into_iter().enumerate() {
        e.mem.set_u32(
            base + 0x30 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
    let high = e.mem.u32(0x0101_3d84);
    for (lane, word) in [high, high, high, zero].into_iter().enumerate() {
        e.mem.set_u32(
            base + 0x40 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
    release_field(e, base + 0x58);
    release_field(e, base + 0x5c);
    copy_float(e, 0x0101_8180, base + 0x78);
    e.mem.set_u32(base + 0x70, 0);
    e.mem.set_u32(base + 0x64, 0xfa);
    e.mem.set_u32(base + 0x7c, 0x3f80_0000);
    e.mem.set_u32(base + 0x84, 1);
    e.mem.set_u32(base + 0x24, 0x3f80_0000);
    e.mem.set_u32(base + 0x80, 4);
    copy_float(e, 0x0104_da48, base + 0x88);
    e.mem.set_u8(base + 0x8c, 0);
    copy_float(e, 0x010c_636c, base + 0x90);
    copy_float(e, 0x010c_6368, base + 0x94);
    copy_float(e, 0x0101_e2bc, base + 0x54);
    e.mem.set_u8(base + 0x98, 0);
    e.mem.set_u8(base + 0x28, 0);
    copy_float(e, 0x0101_df44, base + 0xac);
    e.mem.set_u8(base + 0x52, 0);
    e.mem.set_u8(base + 0x50, 0);
    e.mem.set_u8(base + 0x51, 0);
    e.mem.set_u8(base + 0x53, 1);
    // One FLD, stored twice (FST, then FSTP).
    let three = x87_quiet_bits(e.mem.u32(0x0101_7718));
    e.mem.set_u8(base + 0xb4, 1);
    e.mem.set_u32(base + 0xc0, three);
    e.mem.set_u32(base + 0xb0, 4);
    e.mem.set_u32(base + 0xc4, three);
    e.mem.set_u32(base + 0xb8, 8);
    copy_float(e, 0x0101_e570, base + 0xc8);
    e.mem.set_u32(base + 0xbc, 1);
    copy_float(e, 0x0101_7868, base + 0xcc);
    copy_float(e, 0x0102_d934, base + 0xa8);
    copy_float(e, 0x0102_226c, base + 0x60);
    copy_float(e, 0x0102_09a0, base + 0x68);
    copy_float(e, 0x0101_3ea4, base + 0x9c);
    e.mem.set_u8(base + 0x99, 0);
    e.mem.set_u32(base + 0xa0, 0x14);
    e.mem.set_u8(base + 0xd0, 1);
    e.mem.set_u8(base + 0xa7, 1);
    e.mem.set_u32(base + 0xd4, 0x40);
    e.mem.set_u8(base + 0xa4, 0);
    e.mem.set_u8(base + 0xa5, 0);
    e.mem.set_u8(base + 0xa6, 0);
    e.mem.set_u8(base + 0x74, 2);
    e.mem.set_u8(base + 0x75, 0);
    copy_float(e, 0x0101_41cc, base + 0xdc);
    e.mem.set_u8(base + 0xd1, 2);
    release_field(e, base + 0x6c);
    e.mem.set_u8(base + 0xd8, 1);
    e.mem.set_u8(base + 0xd9, 0);
    e.mem.set_u8(base + 0xe0, 0);
    this
}

// Typed from 00c90db0
pub fn half_extents_are_minus_and_plus_half_of_the_argument(e: &mut Engine, this: Ptr, x: f32) {
    let base = this.addr();
    let value = x87_load32(x.to_bits());
    let minus_half: f64 = e.global(0x0101_1598);
    let half: f64 = e.global(0x0101_1588);
    let low = store_float(rounded(minus_half * value));
    let high = store_float(rounded(value * half));
    for lane in 0..4 {
        e.mem.set_u32(base + 0x30 + 4 * lane, low);
        e.mem.set_u32(base + 0x40 + 4 * lane, high);
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
