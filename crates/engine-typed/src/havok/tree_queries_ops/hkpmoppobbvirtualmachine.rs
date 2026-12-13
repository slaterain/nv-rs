use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010d_7af8;
const ERROR_REPORTER: u32 = 0x0126_8360;
const LICENSE_FLAG: u32 = 0x0126_9cbc;
fn big_endian(e: &Engine, at: u32, count: u32) -> i32 {
    (0..count).fold(0i32, |acc, i| (acc << 8).wrapping_add(byte(e, at + i)))
}
fn byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at))
}
fn copy_record(e: &mut Engine, from: u32, to: u32) {
    for i in 0..0x10 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn int(e: &Engine, at: u32) -> i32 {
    e.mem.u32(at) as i32
}
// Typed from 00dd1400
pub fn hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: Ptr,
    offset: i32,
) {
    visit_hkp_mopp_obb_virtual_machine_query_aabb_on_tree(e, this, state, code, offset)
}

fn visit_hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: Ptr,
    offset: i32,
) {
    if e.mem.u8(LICENSE_FLAG) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(LICENSE_FLAG)
            )
        );
        if e.mem.u8(LICENSE_FLAG) == 0 {
            return;
        }
    }
    let t = this.addr();
    e.with_stack(0x280, |e, frame| {
        let f = frame.addr();
        for i in 0..0x1c {
            e.mem.set_u32(f + 4 * i, 0);
        }
        let local = f + 0x20;
        let mut s = state.addr();
        let mut c = code.addr();
        let mut a3 = offset;
        loop {
            let op = u32::from(e.mem.u8(c));
            // The compiler's switch on the command byte: the case of each byte from 0 to 0x70
            // (case 34 is the corrupted-data error, also the case of a byte past 0x70).
            let case = match op {
                0 => 0,
                1..=4 => 1,
                5 => 2,
                6 => 3,
                7 => 4,
                9 => 5,
                10 => 6,
                11 => 7,
                12 => 8,
                13 => 9,
                16..=18 => 10,
                19 => 11,
                20 => 12,
                21 => 13,
                22 => 14,
                23 => 15,
                24 => 16,
                25 => 17,
                26 => 18,
                27 => 19,
                28 => 20,
                32..=34 => 21,
                35..=37 => 22,
                38..=40 => 23,
                41..=43 => 24,
                48..=79 => 25,
                80 => 26,
                81 => 27,
                82 => 28,
                83 => 29,
                96..=99 => 30,
                100..=103 => 31,
                104..=107 => 32,
                112 => 33,
                _ => 34,
            };
            match case {
                0 => return,
                1 => {
                    let shift = op;
                    let x = (byte(e, c + 1).wrapping_add(int(e, s + 0x20))) << shift;
                    let y = (byte(e, c + 2).wrapping_add(int(e, s + 0x24))) << shift;
                    let z = (byte(e, c + 3).wrapping_add(int(e, s + 0x28))) << shift;
                    e.mem.set_u32(local + 0x20, x as u32);
                    e.mem.set_u32(local + 0x24, y as u32);
                    e.mem.set_u32(local + 0x28, z as u32);
                    let total = int(e, s + 0x30).wrapping_add(shift as i32);
                    e.mem.set_u32(local + 0x30, total as u32);
                    let count = (0x10i32.wrapping_sub(total) as u32) & 31;
                    for (i, origin) in [x, y, z].into_iter().enumerate() {
                        let i = u32::try_from(i).expect("index fits in a game word");
                        let low = (int(e, t + 0x20 + 4 * i) >> count).wrapping_sub(origin);
                        e.mem.set_u32(local + 0x10 + 4 * i, low as u32);
                        let high = (int(e, t + 0x10 + 4 * i) >> count)
                            .wrapping_sub(origin)
                            .wrapping_add(1);
                        e.mem.set_u32(local + 4 * i, high as u32);
                    }
                    let mask_word = e.mem.u32(s + 0x34);
                    e.mem.set_u32(local + 0x34, mask_word);
                    let id_offset = e.mem.u32(s + 0x2c);
                    e.mem.set_u32(local + 0x2c, id_offset);
                    s = local;
                    c += 4;
                }
                2 => c += 2 + byte(e, c + 1) as u32,
                3 => c += 3 + big_endian(e, c + 1, 2) as u32,
                4 => c += 4 + big_endian(e, c + 1, 3) as u32,
                5..=7 => {
                    let value = big_endian(e, c + 1, [1, 2, 4][case as usize - 5]);
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    let id_offset = int(e, local + 0x2c);
                    let updated = if case == 7 {
                        value
                    } else {
                        id_offset.wrapping_add(value)
                    };
                    e.mem.set_u32(local + 0x2c, updated as u32);
                    c += [2, 3, 5][case as usize - 5];
                }
                8 => {
                    let base = e.mem.u32(e.mem.u32(t + 0x30) + 0x20);
                    a3 = big_endian(e, c + 1, 2) << 9;
                    c = base.wrapping_add(a3 as u32);
                }
                9 => c += 5,
                10 => {
                    let k = (op - 0x10) * 4;
                    let b1 = byte(e, c + 1);
                    let b2 = byte(e, c + 2);
                    c += 4;
                    let low = int(e, s + k);
                    let high = int(e, s + 0x10 + k);
                    if low > b2 {
                        let skip = u32::from(e.mem.u8(c - 1));
                        c += skip;
                        if high < b1 {
                            visit_hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(c - skip),
                                a3,
                            );
                        }
                    } else if high >= b1 {
                        return;
                    }
                }
                11..=20 => {
                    let b1 = byte(e, c + 1);
                    let b2 = byte(e, c + 2);
                    let (s0, s4, s8) = (int(e, s), int(e, s + 4), int(e, s + 8));
                    let (s10, s14, s18) = (int(e, s + 0x10), int(e, s + 0x14), int(e, s + 0x18));
                    let (a, b, cc, d) = match case {
                        11 => (s8.wrapping_add(s4), 2 * b2, s18.wrapping_add(s14), 2 * b1),
                        12 => (
                            s4.wrapping_sub(s18),
                            2 * b2 - 255,
                            s14.wrapping_sub(s8),
                            2 * b1 - 255,
                        ),
                        13 => (s8.wrapping_add(s0), 2 * b2, s18.wrapping_add(s10), 2 * b1),
                        14 => (
                            s0.wrapping_sub(s18),
                            2 * b2 - 255,
                            s10.wrapping_sub(s8),
                            2 * b1 - 255,
                        ),
                        15 => (s4.wrapping_add(s0), 2 * b2, s14.wrapping_add(s10), 2 * b1),
                        16 => (
                            s0.wrapping_sub(s14),
                            2 * b2 - 255,
                            s10.wrapping_sub(s4),
                            2 * b1 - 255,
                        ),
                        17 => (
                            s8.wrapping_add(s4).wrapping_add(s0),
                            3 * b2,
                            s18.wrapping_add(s14).wrapping_add(s10),
                            3 * b1,
                        ),
                        18 => (
                            s4.wrapping_sub(s18).wrapping_add(s0),
                            3 * (b2 - 0x55),
                            s14.wrapping_sub(s8).wrapping_add(s10),
                            3 * (b1 - 0x55),
                        ),
                        19 => (
                            s8.wrapping_sub(s14).wrapping_add(s0),
                            3 * (b2 - 0x55),
                            s18.wrapping_sub(s4).wrapping_add(s10),
                            3 * (b1 - 0x55),
                        ),
                        _ => (
                            s0.wrapping_sub(s18).wrapping_sub(s14),
                            3 * (b2 - 0xaa),
                            s10.wrapping_sub(s8).wrapping_sub(s4),
                            3 * (b1 - 0xaa),
                        ),
                    };
                    c += 4;
                    if a > b {
                        let skip = u32::from(e.mem.u8(c - 1));
                        if cc < d {
                            visit_hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(c),
                                a3,
                            );
                        }
                        c += skip;
                    } else if cc >= d {
                        return;
                    }
                }
                21 => {
                    let k = (op - 0x20) * 4;
                    let b1 = byte(e, c + 1);
                    c += 3;
                    let low = int(e, s + k);
                    let high = int(e, s + 0x10 + k);
                    if low > b1 {
                        let skip = u32::from(e.mem.u8(c - 1));
                        c += skip;
                        if high <= b1 {
                            visit_hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(c - skip),
                                a3,
                            );
                        }
                    }
                }
                22 => {
                    let k = (op - 0x23) * 4;
                    let b1 = byte(e, c + 1);
                    let b2 = byte(e, c + 2);
                    let high = int(e, s + 0x10 + k);
                    let long_skip = big_endian(e, c + 3, 2) as u32;
                    c += 7;
                    if int(e, s + k) > b2 {
                        let short_skip = big_endian(e, c - 2, 2) as u32;
                        c += short_skip;
                        if high < b1 {
                            visit_hkp_mopp_obb_virtual_machine_query_aabb_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(c.wrapping_add(long_skip).wrapping_sub(short_skip)),
                                a3,
                            );
                        }
                    } else if high >= b1 {
                        return;
                    } else {
                        c += long_skip;
                    }
                }
                23 => {
                    let k = (op - 0x26) * 4;
                    if int(e, s + k) < byte(e, c + 1) {
                        return;
                    }
                    if int(e, s + 0x10 + k) >= byte(e, c + 2) {
                        return;
                    }
                    c += 3;
                }
                24 => {
                    let k = (op - 0x29) * 4;
                    if int(e, t + 0x10 + k) < big_endian(e, c + 1, 3) {
                        return;
                    }
                    if int(e, t + 0x20 + k) > big_endian(e, c + 4, 3) {
                        return;
                    }
                    c += 7;
                }
                25..=29 => {
                    let amount = match case {
                        25 => op as i32 - 0x30,
                        26 => big_endian(e, c + 1, 1),
                        27 => big_endian(e, c + 1, 2),
                        28 => big_endian(e, c + 1, 3),
                        _ => big_endian(e, c + 1, 4),
                    };
                    let masked = ((a3 >> 9) << 8) as u32 & e.mem.u32(t + 0x34);
                    let value = masked | int(e, s + 0x2c).wrapping_add(amount) as u32;
                    let array = e.mem.u32(t);
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                    if e.mem.u32(array + 4) == capacity {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32));
                    }
                    let size = e.mem.u32(array + 4);
                    let data = e.mem.u32(array);
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                    e.mem
                        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
                    return;
                }
                30..=32 => {
                    let (slot, value, length) = match case {
                        30 => (f + op * 4 - 0x12c, big_endian(e, c + 1, 1), 2),
                        31 => (f + op * 4 - 0x13c, big_endian(e, c + 1, 2), 3),
                        _ => (f + op * 4 - 0x14c, big_endian(e, c + 1, 4), 5),
                    };
                    e.mem.set_u32(slot, value as u32);
                    c += length;
                    // The exe keeps the word at +0x54 in a register across the copy, so only
                    // that slot survives it.
                    let kept = e.mem.u32(f + 0x54);
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    e.mem.set_u32(f + 0x54, kept);
                }
                33 => {
                    let base = e.mem.u32(e.mem.u32(t + 0x30) + 0x20);
                    a3 = big_endian(e, c + 1, 4);
                    c = base.wrapping_add(a3 as u32);
                }
                _ => {
                    let stream = f + 0x64;
                    let buffer = f + 0x70;
                    typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), buffer, 0x200u32));
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(CORRUPTED_TEXT)));
                    let reporter: u32 = e.global(ERROR_REPORTER);
                    let wanted_break = e
                        .vcall(
                            reporter,
                            0xc,
                            &args![3u32, 0x1298_feddu32, buffer, ERROR_FILE, 0x1cbu32],
                        )
                        .u32();
                    if wanted_break != 0 {
                        panic!(
                            "00dd1400: the exe's INT3 trap (the error reporter asked for a break)"
                        );
                    }
                    typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
                }
            }
        }
    });
}
