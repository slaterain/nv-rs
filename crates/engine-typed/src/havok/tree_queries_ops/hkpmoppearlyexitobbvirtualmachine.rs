use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn big_endian(e: &Engine, at: u32, count: u32) -> u32 {
    let mut value = 0u32;
    for i in 0..count {
        value = (value << 8) | byte(e, at + i);
    }
    value
}
fn byte(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at))
}
fn copy_query(e: &mut Engine, to: u32, from: u32) {
    for i in 0..18 {
        let value = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, value);
    }
}
fn report_corrupted(e: &mut Engine, stream: u32, buffer: u32) {
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(CORRUPTED_TEXT)
        )
    );
    let reporter: u32 = e.global(ERROR_REPORTER);
    let wanted_break = e
        .vcall(
            reporter,
            0xc,
            &args![3u32, 0x1298_feddu32, buffer, ERROR_FILE, 0x156u32],
        )
        .u32();
    if wanted_break != 0 {
        panic!("00e64494: the exe's INT3 trap (the error reporter asked for a break)");
    }
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
fn sbyte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at))
}
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010e_cfbc;
const ERROR_REPORTER: u32 = 0x0126_8360;
// Typed from 00e63f10
pub fn stop_at_first_leaf(e: &mut Engine, this: Ptr, query: Ptr, code: Ptr) {
    visit_stop_at_first_leaf(e, this, query, code)
}

fn visit_stop_at_first_leaf(e: &mut Engine, this: Ptr, query: Ptr, code: Ptr) {
    let me = this.addr();
    if e.mem.u8(me + 0x40) != 0 {
        return;
    }
    // The frame is laid out like the exe's: the local query at +0x18, the kept word of the
    // 0x60 to 0x6B commands at +0x5C, the error stream at +0x6C and its buffer at +0x78.
    e.with_stack(0x280, |e, frame| {
        let f = frame.addr();
        let local = f + 0x18;
        let mut q = query.addr();
        let mut pc = code.addr();
        loop {
            let op = byte(e, pc);
            let word = |e: &Engine, index: u32| e.mem.u32(q + 4 * index) as i32;
            let this_word = |e: &Engine, offset: u32| e.mem.u32(me + offset) as i32;
            match op {
                0 => return,
                1..=4 => {
                    let shift = op;
                    let x = (byte(e, pc + 1) as i32).wrapping_add(word(e, 12)) << shift;
                    let y = (byte(e, pc + 2) as i32).wrapping_add(word(e, 13)) << shift;
                    let z = (byte(e, pc + 3) as i32).wrapping_add(word(e, 14)) << shift;
                    let total = word(e, 16).wrapping_add(op as i32);
                    let down = (0x10i32.wrapping_sub(total) & 0x1f) as u32;
                    let sar = |value: i32| value >> down;
                    let values = [
                        sar(this_word(e, 0x20)).wrapping_sub(x),
                        sar(this_word(e, 0x24)).wrapping_sub(y),
                        sar(this_word(e, 0x28)).wrapping_sub(z),
                        0,
                        sar(this_word(e, 0x10)).wrapping_add(1).wrapping_sub(x),
                        sar(this_word(e, 0x14)).wrapping_add(1).wrapping_sub(y),
                        sar(this_word(e, 0x18)).wrapping_add(1).wrapping_sub(z),
                    ];
                    let centers = [
                        sar(this_word(e, 0x30)).wrapping_sub(x),
                        sar(this_word(e, 0x34)).wrapping_sub(y),
                        sar(this_word(e, 0x38)).wrapping_sub(z),
                        sar(this_word(e, 0x3c)).wrapping_add(1),
                    ];
                    let kept_id = word(e, 15);
                    let kept_word = word(e, 17);
                    // The upper bounds [0] to [2], the lower ones [4] to [6].
                    e.mem.set_u32(local + 0x10, values[0] as u32);
                    e.mem.set_u32(local + 0x14, values[1] as u32);
                    e.mem.set_u32(local + 0x18, values[2] as u32);
                    e.mem.set_u32(local, values[4] as u32);
                    e.mem.set_u32(local + 4, values[5] as u32);
                    e.mem.set_u32(local + 8, values[6] as u32);
                    for (i, center) in centers.iter().enumerate() {
                        e.mem.set_u32(
                            local + 0x20 + 4 * u32::try_from(i).expect("index fits in a game word"),
                            *center as u32,
                        );
                    }
                    e.mem.set_u32(local + 0x30, x as u32);
                    e.mem.set_u32(local + 0x34, y as u32);
                    e.mem.set_u32(local + 0x38, z as u32);
                    e.mem.set_u32(local + 0x40, total as u32);
                    e.mem.set_u32(local + 0x44, kept_word as u32);
                    e.mem.set_u32(local + 0x3c, kept_id as u32);
                    q = local;
                    pc = pc.wrapping_add(4);
                }
                5 => pc = pc.wrapping_add(byte(e, pc + 1)).wrapping_add(2),
                6 => pc = pc.wrapping_add(big_endian(e, pc + 1, 2)).wrapping_add(3),
                7 => pc = pc.wrapping_add(big_endian(e, pc + 1, 3)).wrapping_add(4),
                9..=0xb => {
                    let (value, length) = match op {
                        9 => (byte(e, pc + 1), 2),
                        0xa => (big_endian(e, pc + 1, 2), 3),
                        _ => (big_endian(e, pc + 1, 4), 5),
                    };
                    if q != local {
                        copy_query(e, local, q);
                        q = local;
                    }
                    let id = if op == 0xb {
                        value
                    } else {
                        e.mem.u32(local + 0x3c).wrapping_add(value)
                    };
                    e.mem.set_u32(local + 0x3c, id);
                    pc = pc.wrapping_add(length);
                }
                0x10..=0x12 => {
                    let a = op - 0x10;
                    let b1 = sbyte(e, pc + 1);
                    let b2 = sbyte(e, pc + 2);
                    let near = byte(e, pc + 3);
                    let first = pc.wrapping_add(4);
                    pc = first;
                    if b2 < word(e, a) {
                        pc = pc.wrapping_add(near);
                        if word(e, a + 4) < b1 {
                            visit_stop_at_first_leaf(e, this, Ptr::new(q), Ptr::new(first));
                        }
                    }
                }
                0x13..=0x1c => {
                    let b1 = sbyte(e, pc + 1);
                    let b2 = sbyte(e, pc + 2);
                    let (first_edge, second_edge, edge, scale) = match op {
                        0x13 | 0x15 | 0x17 => {
                            let sum = match op {
                                0x13 => word(e, 10).wrapping_add(word(e, 9)),
                                0x15 => word(e, 10).wrapping_add(word(e, 8)),
                                _ => word(e, 9).wrapping_add(word(e, 8)),
                            };
                            let half = word(e, 11);
                            (
                                b1 * 2,
                                b2 * 2,
                                sum,
                                (half >> 1).wrapping_add(1).wrapping_add(half),
                            )
                        }
                        0x14 | 0x16 | 0x18 => {
                            let diff = match op {
                                0x14 => word(e, 9).wrapping_sub(word(e, 10)),
                                0x16 => word(e, 8).wrapping_sub(word(e, 10)),
                                _ => word(e, 8).wrapping_sub(word(e, 9)),
                            };
                            let half = word(e, 11);
                            (
                                b1 * 2,
                                b2 * 2,
                                diff.wrapping_add(0xff),
                                (half >> 1).wrapping_add(1).wrapping_add(half),
                            )
                        }
                        _ => {
                            let edge = match op {
                                0x19 => word(e, 10)
                                    .wrapping_add(word(e, 9))
                                    .wrapping_add(word(e, 8)),
                                0x1a => word(e, 9)
                                    .wrapping_sub(word(e, 10))
                                    .wrapping_add(word(e, 8))
                                    .wrapping_add(0xff),
                                0x1b => word(e, 10)
                                    .wrapping_sub(word(e, 9))
                                    .wrapping_add(word(e, 8))
                                    .wrapping_add(0xff),
                                _ => word(e, 8)
                                    .wrapping_sub(word(e, 10))
                                    .wrapping_sub(word(e, 9))
                                    .wrapping_add(0x1fe),
                            };
                            (b1 * 3, b2 * 3, edge, word(e, 11).wrapping_mul(4))
                        }
                    };
                    let near = byte(e, pc + 3);
                    let first = pc.wrapping_add(4);
                    pc = first;
                    if second_edge < scale.wrapping_add(edge) {
                        pc = pc.wrapping_add(near);
                        if edge < scale.wrapping_add(first_edge) {
                            visit_stop_at_first_leaf(e, this, Ptr::new(q), Ptr::new(first));
                        }
                    }
                }
                0x20..=0x22 => {
                    let a = op - 0x20;
                    let b1 = sbyte(e, pc + 1);
                    let near = byte(e, pc + 2);
                    let first = pc.wrapping_add(3);
                    pc = first;
                    if b1 < word(e, a) {
                        pc = pc.wrapping_add(near);
                        if word(e, a + 4) <= b1 {
                            visit_stop_at_first_leaf(e, this, Ptr::new(q), Ptr::new(first));
                        }
                    }
                }
                0x23..=0x25 => {
                    let a = op - 0x23;
                    let b1 = sbyte(e, pc + 1);
                    let b2 = sbyte(e, pc + 2);
                    let far = big_endian(e, pc + 3, 2);
                    let near = big_endian(e, pc + 5, 2);
                    let start = pc.wrapping_add(7);
                    if b2 < word(e, a) {
                        pc = start.wrapping_add(near);
                        if word(e, a + 4) < b1 {
                            visit_stop_at_first_leaf(
                                e,
                                this,
                                Ptr::new(q),
                                Ptr::new(start.wrapping_add(far)),
                            );
                        }
                    } else {
                        pc = start.wrapping_add(far);
                    }
                }
                0x26..=0x28 => {
                    let a = op - 0x26;
                    if word(e, a) < sbyte(e, pc + 1) {
                        return;
                    }
                    if word(e, a + 4) >= sbyte(e, pc + 2) {
                        return;
                    }
                    pc = pc.wrapping_add(3);
                }
                0x29..=0x2b => {
                    let a = op - 0x29;
                    let first = big_endian(e, pc + 1, 3) as i32;
                    if this_word(e, 0x10 + 4 * a) < first {
                        return;
                    }
                    let second = big_endian(e, pc + 4, 3) as i32;
                    if this_word(e, 0x20 + 4 * a) > second {
                        return;
                    }
                    pc = pc.wrapping_add(7);
                }
                0x30..=0x53 => {
                    e.mem.set_u8(me + 0x40, 1);
                    return;
                }
                0x60..=0x6b => {
                    let (value, length) = match op {
                        0x60..=0x63 => (byte(e, pc + 1), 2),
                        0x64..=0x67 => (big_endian(e, pc + 1, 2), 3),
                        _ => (big_endian(e, pc + 1, 4), 5),
                    };
                    pc = pc.wrapping_add(length);
                    e.mem.set_u32(f + 0x5c + 4 * (op & 3), value);
                    let kept = e.mem.u32(local + 0x44);
                    if q != local {
                        copy_query(e, local, q);
                        q = local;
                    }
                    e.mem.set_u32(local + 0x44, kept);
                }
                _ => report_corrupted(e, f + 0x6c, f + 0x78),
            }
            if e.mem.u8(me + 0x40) != 0 {
                return;
            }
        }
    });
}
