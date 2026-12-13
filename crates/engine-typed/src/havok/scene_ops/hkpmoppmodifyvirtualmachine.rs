use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010e_d0ac;
const ERROR_REPORTER: u32 = 0x0126_8360;
fn big_endian(e: &Engine, at: u32, count: u32) -> i32 {
    (0..count).fold(0i32, |acc, i| (acc << 8).wrapping_add(byte(e, at + i)))
}
fn byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at))
}
fn code_base(e: &Engine, this: u32) -> u32 {
    e.mem.u32(e.mem.u32(this + 0x30) + 0x20)
}
fn copy_record(e: &mut Engine, from: u32, to: u32) {
    for i in 0..16 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn int(e: &Engine, at: u32) -> i32 {
    e.mem.u32(at) as i32
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn query_halves(
    e: &mut Engine,
    this: u32,
    scratch: u32,
    state: u32,
    code: u32,
    jump_offset: i32,
    (a, b, c, d): (i32, i32, i32, i32),
    (near, second): (u32, u32),
) -> u8 {
    let mut first_hit = 0u8;
    let mut second_hit = 0u8;
    if a <= b {
        if c >= d {
            return 0;
        }
        first_hit = query_at(
            e,
            this,
            scratch,
            state,
            code.wrapping_add(near),
            jump_offset,
        );
    } else if c >= d {
        second_hit = query_at(
            e,
            this,
            scratch,
            state,
            code.wrapping_add(second),
            jump_offset,
        );
    } else {
        first_hit = query_at(
            e,
            this,
            scratch,
            state,
            code.wrapping_add(near),
            jump_offset,
        );
        second_hit = query_at(
            e,
            this,
            scratch,
            state,
            code.wrapping_add(second),
            jump_offset,
        );
    }
    let collector = e.mem.u32(this + 0x44);
    if first_hit != 0 && second_hit == 0 {
        let offset = near.wrapping_sub(code_base(e, this)).wrapping_add(code);
        e.vcall(collector, 8, &args![offset]);
    }
    if second_hit != 0 && first_hit == 0 {
        let offset = second.wrapping_sub(code_base(e, this)).wrapping_add(code);
        e.vcall(collector, 8, &args![offset]);
    }
    u8::from(first_hit != 0 && second_hit != 0)
}
fn query_at(
    e: &mut Engine,
    this: u32,
    scratch: u32,
    state: u32,
    code: u32,
    jump_offset: i32,
) -> u8 {
    typed_call!(FAMILY,0x00e6_6950, crate::havok::scene_ops::hkpmoppmodifyvirtualmachine::hkp_mopp_modify_virtual_machine_query_modication_points_recursive(e, Ptr::new(this), Ptr::new(scratch), Ptr::new(state), Ptr::new(code), jump_offset)).cast::<()>();
    e.mem.u8(scratch)
}
const LICENSE_FLAG: u32 = 0x0126_efbc;
fn fistp(value: f32) -> i32 {
    let v = f64::from(value);
    let mut r = v.round();
    if (v - v.trunc()).abs() == 0.5 && r % 2.0 != 0.0 {
        r -= v.signum();
    }
    if r.is_nan() || r < f64::from(i32::MIN) || r > f64::from(i32::MAX) {
        i32::MIN
    } else {
        engine_core::x87::fistp_chop(r)
    }
}
// Typed from 00e66950
pub fn hkp_mopp_modify_virtual_machine_query_modication_points_recursive(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    state: Ptr,
    code: Ptr,
    jump_offset: i32,
) -> Ptr {
    let t = this.addr();
    e.with_stack(0x260, |e, frame| {
        // The frame: the local record at +0, the slots of commands 0x60 to 0x6B from +0x34
        // (the fourth at +0x40), the error stream at +0x44, its 0x200-byte buffer behind it
        // and a result byte at +0x250.
        let local = frame.addr();
        let scratch = local + 0x250;
        let mut s = state.addr();
        let mut c = code.addr();
        let mut offset = jump_offset;
        loop {
            let op = e.mem.u8(c) as u32;
            match op {
                0 => {
                    let last = e.mem.u8(t + 0x40);
                    e.mem.set_u8(out.addr(), last);
                    return;
                }
                1..=4 => {
                    let words = |e: &Engine, first: u32| [0, 4, 8].map(|i| int(e, s + first + i));
                    let cell = words(e, 0x20);
                    let id_offset = e.mem.u32(s + 0x2c);
                    let total = int(e, s + 0x30).wrapping_add(op as i32);
                    let extra = e.mem.u32(s + 0x34);
                    let count = (0x10u32.wrapping_sub(total as u32)) & 31;
                    for axis in 0..3u32 {
                        let origin = byte(e, c + 1 + axis)
                            .wrapping_add(cell[axis as usize])
                            .wrapping_shl(op);
                        e.mem.set_u32(local + 0x20 + 4 * axis, origin as u32);
                        let lower = (int(e, t + 0x20 + 4 * axis) >> count).wrapping_sub(origin);
                        e.mem.set_u32(local + 0x10 + 4 * axis, lower as u32);
                        let upper = (int(e, t + 0x10 + 4 * axis) >> count)
                            .wrapping_sub(origin)
                            .wrapping_add(1);
                        e.mem.set_u32(local + 4 * axis, upper as u32);
                    }
                    e.mem.set_u32(local + 0x30, total as u32);
                    e.mem.set_u32(local + 0x34, extra);
                    e.mem.set_u32(local + 0x2c, id_offset);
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
                        int(e, local + 0x2c).wrapping_add(amount)
                    };
                    e.mem.set_u32(local + 0x2c, id_offset as u32);
                    c += length;
                }
                0xd => c += 5,
                0xc | 0x70 => {
                    offset = if op == 0xc {
                        big_endian(e, c + 1, 2).wrapping_shl(9)
                    } else {
                        big_endian(e, c + 1, 4)
                    };
                    c = code_base(e, t).wrapping_add(offset as u32);
                }
                0x10..=0x1c | 0x20..=0x25 => {
                    let r = |e: &Engine, word: u32| int(e, s + 4 * word);
                    let (r0, r1, r2) = (r(e, 0), r(e, 1), r(e, 2));
                    let (r4, r5, r6) = (r(e, 4), r(e, 5), r(e, 6));
                    let (b1, b2, b3) = (byte(e, c + 1), byte(e, c + 2), byte(e, c + 3));
                    let (test, near, second, length) = match op {
                        0x10..=0x12 => {
                            let k = op - 0x10;
                            ((r(e, k), b2, r(e, 4 + k), b1), 0, b3 as u32, 4)
                        }
                        0x13 => (
                            (r2.wrapping_add(r1), 2 * b2, r6.wrapping_add(r5), 2 * b1),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x14 => (
                            (
                                r1.wrapping_sub(r6),
                                (2 * b2).wrapping_sub(255),
                                r5.wrapping_sub(r2),
                                (2 * b1).wrapping_sub(255),
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x15 => (
                            (r2.wrapping_add(r0), 2 * b2, r6.wrapping_add(r4), 2 * b1),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x16 => (
                            (
                                r0.wrapping_sub(r6),
                                (2 * b2).wrapping_sub(255),
                                r4.wrapping_sub(r2),
                                (2 * b1).wrapping_sub(255),
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x17 => (
                            (r1.wrapping_add(r0), 2 * b2, r5.wrapping_add(r4), 2 * b1),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x18 => (
                            (
                                r0.wrapping_sub(r5),
                                (2 * b2).wrapping_sub(255),
                                r4.wrapping_sub(r1),
                                (2 * b1).wrapping_sub(255),
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x19 => (
                            (
                                r2.wrapping_add(r1).wrapping_add(r0),
                                3 * b2,
                                r6.wrapping_add(r5).wrapping_add(r4),
                                3 * b1,
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x1a => (
                            (
                                r1.wrapping_sub(r6).wrapping_add(r0),
                                (b2 - 0x55) * 3,
                                r5.wrapping_sub(r2).wrapping_add(r4),
                                (b1 - 0x55) * 3,
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x1b => (
                            (
                                r2.wrapping_sub(r5).wrapping_add(r0),
                                (b2 - 0x55) * 3,
                                r6.wrapping_sub(r1).wrapping_add(r4),
                                (b1 - 0x55) * 3,
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x1c => (
                            (
                                r0.wrapping_sub(r6).wrapping_sub(r5),
                                (b2 - 0xaa) * 3,
                                r4.wrapping_sub(r2).wrapping_sub(r1),
                                (b1 - 0xaa) * 3,
                            ),
                            0,
                            b3 as u32,
                            4,
                        ),
                        0x20..=0x22 => {
                            let k = op - 0x20;
                            ((r(e, k), b1, r(e, 4 + k), b1 + 1), 0, b2 as u32, 3)
                        }
                        _ => {
                            let k = op - 0x23;
                            (
                                (r(e, k), b2, r(e, 4 + k), b1),
                                big_endian(e, c + 3, 2) as u32,
                                big_endian(e, c + 5, 2) as u32,
                                7,
                            )
                        }
                    };
                    let result =
                        query_halves(e, t, scratch, s, c + length, offset, test, (near, second));
                    e.mem.set_u8(out.addr(), result);
                    return;
                }
                0x26..=0x28 => {
                    let k = op - 0x26;
                    if int(e, s + 4 * k) < byte(e, c + 1)
                        || byte(e, c + 2) <= int(e, s + 0x10 + 4 * k)
                    {
                        e.mem.set_u8(out.addr(), 0);
                        return;
                    }
                    c += 3;
                }
                0x29..=0x2b => {
                    let k = op - 0x29;
                    if int(e, t + 0x10 + 4 * k) < big_endian(e, c + 1, 3)
                        || big_endian(e, c + 4, 3) < int(e, t + 0x20 + 4 * k)
                    {
                        e.mem.set_u8(out.addr(), 0);
                        return;
                    }
                    c += 7;
                }
                0x30..=0x53 => {
                    let id = match op {
                        0x30..=0x4f => op as i32 - 0x30,
                        0x50 => byte(e, c + 1),
                        0x51 => big_endian(e, c + 1, 2),
                        0x52 => big_endian(e, c + 1, 3),
                        _ => big_endian(e, c + 1, 4),
                    };
                    let masked = ((offset >> 9) << 8) as u32 & e.mem.u32(t + 0x48);
                    let value = masked | int(e, s + 0x2c).wrapping_add(id) as u32;
                    let collector = e.mem.u32(t + 0x44);
                    let result = e
                        .vcall(collector, 4, &args![scratch, value, s + 0x34])
                        .u32();
                    let hit = e.mem.u8(result);
                    e.mem.set_u8(t + 0x40, hit);
                    e.mem.set_u8(out.addr(), hit);
                    return;
                }
                0x60..=0x6b => {
                    let (value, length) = match op {
                        0x60..=0x63 => (byte(e, c + 1), 2),
                        0x64..=0x67 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    e.mem.set_u32(local + 0x34 + 4 * (op & 3), value as u32);
                    c += length;
                    // The exe keeps the record's word +0x34 in a register across the copy.
                    let kept = e.mem.u32(local + 0x34);
                    if s != local {
                        copy_record(e, s, local);
                        s = local;
                    }
                    e.mem.set_u32(local + 0x34, kept);
                }
                _ => {
                    let stream = local + 0x44;
                    let buffer = stream + 0xc;
                    typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), buffer, 0x200u32));
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(CORRUPTED_TEXT)));
                    let reporter: u32 = e.global(ERROR_REPORTER);
                    let wanted_break = e
                        .vcall(
                            reporter,
                            0xc,
                            &args![3u32, 0x1298_feddu32, buffer, ERROR_FILE, 0x125u32],
                        )
                        .u32();
                    if wanted_break != 0 {
                        panic!(
                            "00e66950: the exe's INT3 trap (the error reporter asked for a break)"
                        );
                    }
                    typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
                }
            }
        }
    });
    out
}

// Typed from 00e67230
pub fn hkp_mopp_modify_virtual_machine_query_aabb(
    e: &mut Engine,
    this: Ptr,
    mopp: Ptr,
    aabb: Ptr,
    collector: Ptr,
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
    let (m, b) = (mopp.addr(), aabb.addr());
    e.mem.set_u32(t + 0x30, m);
    e.mem.set_u32(t + 0x44, collector.addr());
    e.mem.set_u32(t, 0);
    let scale = f64::from(x87_quiet(e.mem.f32(m + 0x1c)));
    let converted = |e: &Engine, at: u32, origin_at: u32| {
        let origin = f64::from(x87_quiet(e.mem.f32(origin_at)));
        let value = f64::from(x87_quiet(e.mem.f32(at)));
        fistp(crate::native::to_float((value - origin) * scale))
    };
    let lower_x = converted(e, b, m + 0x10).wrapping_sub(1);
    e.mem.set_u32(t + 0x20, lower_x as u32);
    let upper_x = converted(e, b + 0x10, m + 0x10).wrapping_add(1);
    e.mem.set_u32(t + 0x10, upper_x as u32);
    let lower_y = converted(e, b + 4, m + 0x14).wrapping_sub(1);
    e.mem.set_u32(t + 0x24, lower_y as u32);
    let upper_y = converted(e, b + 0x14, m + 0x14).wrapping_add(1);
    e.mem.set_u32(t + 0x14, upper_y as u32);
    let lower_z = converted(e, b + 8, m + 0x18).wrapping_sub(1);
    e.mem.set_u32(t + 0x28, lower_z as u32);
    let upper_z = converted(e, b + 0x18, m + 0x18).wrapping_add(1);
    e.mem.set_u32(t + 0x18, upper_z as u32);
    e.with_stack(0x50, |e, frame| {
        // The record is at +0 and the result byte at +0x40.
        let record = frame.addr();
        let high_half = |e: &Engine, at: u32| i32::from(e.mem.u16(at) as i16);
        let words = [
            (0, high_half(e, t + 0x12).wrapping_add(1)),
            (4, high_half(e, t + 0x16).wrapping_add(1)),
            (8, (upper_z >> 16).wrapping_add(1)),
            (0x10, high_half(e, t + 0x22)),
            (0x14, high_half(e, t + 0x26)),
            (0x18, high_half(e, t + 0x2a)),
        ];
        for (offset, word) in words {
            e.mem.set_u32(record + offset, word as u32);
        }
        for offset in [0x20, 0x24, 0x28, 0x2c, 0x30, 0x34] {
            e.mem.set_u32(record + offset, 0);
        }
        let code = e.mem.u32(m + 0x20);
        let mask = if e.mem.u8(code) != 0xd {
            0
        } else {
            0xffff_ffff
        };
        e.mem.set_u32(t + 0x48, mask);
        let result = query_at(e, t, record + 0x40, record, code, 0);
        if result != 0 {
            let code = e.mem.u32(e.mem.u32(t + 0x30) + 0x20);
            let kind = if e.mem.u8(code) != 0xd { 0u32 } else { 5 };
            e.vcall(collector.addr(), 8, &args![kind]);
        }
    });
}
