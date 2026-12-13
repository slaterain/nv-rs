use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010e_cffc;
const ERROR_REPORTER: u32 = 0x0126_8360;
const LICENSE_FLAG: u32 = 0x0126_efbb;
fn big_endian(e: &Engine, at: u32, count: u32) -> i32 {
    (0..count).fold(0i32, |acc, i| (acc << 8).wrapping_add(byte(e, at + i)))
}
fn byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at))
}
fn copy_record(e: &mut Engine, from: u32, to: u32) {
    for i in 0..10 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn int(e: &Engine, at: u32) -> i32 {
    e.mem.u32(at) as i32
}
fn radius_one_and_a_half(radius: i32) -> i32 {
    radius.wrapping_add(radius >> 1).wrapping_add(1)
}
// Typed from 00e64870
pub fn hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: Ptr,
) {
    visit_hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(e, this, state, code)
}

fn visit_hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: Ptr,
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
    e.with_stack(0x240, |e, frame| {
        // The frame: the local record at +0, the slots of commands 0x60 to 0x6B at +0x24
        // (the record's last word) to +0x30, the error stream at +0x30 and its 0x200-byte
        // buffer behind it.
        let local = frame.addr();
        let mut s = state.addr();
        let mut c = code.addr();
        loop {
            let op = u32::from(e.mem.u8(c));
            match op {
                0 => return,
                1..=4 => {
                    let shift = int(e, s + 0x20).wrapping_sub(op as i32);
                    let count = (shift as u32) & 31;
                    let origin_words = [int(e, s + 0x10), int(e, s + 0x14), int(e, s + 0x18)];
                    let id_offset = e.mem.u32(s + 0x1c);
                    let last_word = e.mem.u32(s + 0x24);
                    for (i, origin_word) in origin_words.into_iter().enumerate() {
                        let i = u32::try_from(i).expect("index fits in a game word");
                        let origin = byte(e, c + 1 + i)
                            .wrapping_add(origin_word)
                            .wrapping_shl(op);
                        e.mem.set_u32(local + 0x10 + 4 * i, origin as u32);
                        let relative = (int(e, t + 0x10 + 4 * i) >> count).wrapping_sub(origin);
                        e.mem.set_u32(local + 4 * i, relative as u32);
                    }
                    let radius = (int(e, t + 0x1c) >> count).wrapping_add(1);
                    e.mem.set_u32(local + 0xc, radius as u32);
                    e.mem.set_u32(local + 0x1c, id_offset);
                    e.mem.set_u32(local + 0x20, shift as u32);
                    e.mem.set_u32(local + 0x24, last_word);
                    s = local;
                    c += 4;
                }
                5 => c = c.wrapping_add(byte(e, c + 1) as u32 + 2),
                6 => c = c.wrapping_add(big_endian(e, c + 1, 2) as u32 + 3),
                7 => c = c.wrapping_add(big_endian(e, c + 1, 3) as u32 + 4),
                9..=11 => {
                    let (amount, length) = match op {
                        9 => (byte(e, c + 1), 2),
                        10 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    let id_offset = if op == 11 {
                        amount
                    } else {
                        int(e, local + 0x1c).wrapping_add(amount)
                    };
                    e.mem.set_u32(local + 0x1c, id_offset as u32);
                    c += length;
                }
                0x10..=0x1c => {
                    let words = [int(e, s), int(e, s + 4), int(e, s + 8)];
                    let [x, y, z] = words;
                    let radius = int(e, s + 0xc);
                    let (value, radius, factor) = match op {
                        0x10..=0x12 => (words[(op - 0x10) as usize], radius, 1),
                        0x13 => (z.wrapping_add(y), radius_one_and_a_half(radius), 2),
                        0x14 => (
                            y.wrapping_sub(z).wrapping_add(0xff),
                            radius_one_and_a_half(radius),
                            2,
                        ),
                        0x15 => (z.wrapping_add(x), radius_one_and_a_half(radius), 2),
                        0x16 => (
                            x.wrapping_sub(z).wrapping_add(0xff),
                            radius_one_and_a_half(radius),
                            2,
                        ),
                        0x17 => (y.wrapping_add(x), radius_one_and_a_half(radius), 2),
                        0x18 => (
                            x.wrapping_sub(y).wrapping_add(0xff),
                            radius_one_and_a_half(radius),
                            2,
                        ),
                        0x19 => (z.wrapping_add(y).wrapping_add(x), radius.wrapping_mul(4), 3),
                        0x1a => (
                            y.wrapping_sub(z).wrapping_add(x).wrapping_add(0xff),
                            radius.wrapping_mul(4),
                            3,
                        ),
                        0x1b => (
                            z.wrapping_sub(y).wrapping_add(x).wrapping_add(0xff),
                            radius.wrapping_mul(4),
                            3,
                        ),
                        _ => (
                            x.wrapping_sub(z).wrapping_sub(y).wrapping_add(0x1fe),
                            radius.wrapping_mul(4),
                            3,
                        ),
                    };
                    let upper = byte(e, c + 1) * factor;
                    let lower = byte(e, c + 2) * factor;
                    c += 4;
                    if radius.wrapping_add(value) >= lower {
                        let skip = u32::from(e.mem.u8(c - 1));
                        c += skip;
                        if value <= radius.wrapping_add(upper) {
                            visit_hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(c - skip),
                            );
                        }
                    }
                }
                0x20..=0x22 => {
                    let value = int(e, s + 4 * (op - 0x20));
                    let radius = int(e, s + 0xc);
                    let lower = byte(e, c + 1);
                    c += 3;
                    if radius.wrapping_add(value) >= lower {
                        let skip = u32::from(e.mem.u8(c - 1));
                        c += skip;
                        if value <= radius.wrapping_add(lower).wrapping_add(1) {
                            visit_hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(c - skip),
                            );
                        }
                    }
                }
                0x23..=0x25 => {
                    let value = int(e, s + 4 * (op - 0x23));
                    let upper = byte(e, c + 1);
                    let lower = byte(e, c + 2);
                    let near = big_endian(e, c + 3, 2) as u32;
                    let radius = int(e, s + 0xc);
                    // The exe keeps these two in frame slots (`ESP+0x3c` and `ESP+0x40`).
                    e.mem.set_u32(local + 0x28, value as u32);
                    e.mem.set_u32(local + 0x2c, upper as u32);
                    c += 7;
                    if value.wrapping_add(radius) < lower {
                        c = c.wrapping_add(near);
                    } else {
                        let far = big_endian(e, c - 2, 2) as u32;
                        let near_target = c.wrapping_add(near);
                        c = c.wrapping_add(far);
                        if value <= radius.wrapping_add(upper) {
                            visit_hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(
                                e,
                                this,
                                Ptr::new(s),
                                Ptr::new(near_target),
                            );
                        }
                    }
                }
                0x26..=0x28 => {
                    let value = int(e, s + 4 * (op - 0x26));
                    let radius = int(e, s + 0xc);
                    if radius.wrapping_add(value) < byte(e, c + 1) {
                        return;
                    }
                    if value > byte(e, c + 2).wrapping_add(radius) {
                        return;
                    }
                    c += 3;
                }
                0x29..=0x2b => {
                    let value = int(e, t + 0x10 + 4 * (op - 0x29));
                    let base = int(e, t + 0x1c);
                    if base.wrapping_add(value) < big_endian(e, c + 1, 3) {
                        return;
                    }
                    if value > big_endian(e, c + 4, 3).wrapping_add(base) {
                        return;
                    }
                    c += 7;
                }
                0x30..=0x53 => {
                    let amount = match op {
                        0x30..=0x4f => op as i32 - 0x30,
                        0x50 => byte(e, c + 1),
                        0x51 => big_endian(e, c + 1, 2),
                        0x52 => big_endian(e, c + 1, 3),
                        _ => big_endian(e, c + 1, 4),
                    };
                    let value = amount.wrapping_add(int(e, s + 0x1c)) as u32;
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
                0x60..=0x6b => {
                    let (value, length) = match op {
                        0x60..=0x63 => (byte(e, c + 1), 2),
                        0x64..=0x67 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    e.mem.set_u32(local + 0x24 + 4 * (op & 3), value as u32);
                    c += length;
                    // The exe keeps the record's last word in a register across the copy.
                    let kept = e.mem.u32(local + 0x24);
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    e.mem.set_u32(local + 0x24, kept);
                }
                _ => {
                    let stream = local + 0x30;
                    let buffer = stream + 0xc;
                    typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), buffer, 0x200u32));
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(CORRUPTED_TEXT)));
                    let reporter: u32 = e.global(ERROR_REPORTER);
                    let wanted_break = e
                        .vcall(
                            reporter,
                            0xc,
                            &args![3u32, 0x1298_feddu32, buffer, ERROR_FILE, 0x124u32],
                        )
                        .u32();
                    if wanted_break != 0 {
                        panic!(
                            "00e64870: the exe's INT3 trap (the error reporter asked for a break)"
                        );
                    }
                    typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
                }
            }
        }
    });
}
