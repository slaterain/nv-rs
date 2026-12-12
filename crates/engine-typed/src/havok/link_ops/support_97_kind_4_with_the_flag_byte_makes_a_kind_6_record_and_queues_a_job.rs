use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn finish_stage(e: &mut Engine, source: u32, p: u32, out: u32, units: u32) -> u32 {
    let remaining = e.mem.u32(p.wrapping_add(4)).wrapping_sub(units);
    e.mem.set_u32(p.wrapping_add(4), remaining);
    if remaining != 0 {
        return 1;
    }
    let record = out.wrapping_add(0x10);
    if record != 0 {
        let held = e.mem.u32(source.wrapping_add(0x18));
        e.mem.set_u8(record, 0xc);
        e.mem.set_u8(record + 1, 0);
        e.mem.set_u8(record + 2, 2);
        e.mem.set_u16(record + 4, 0x30);
        e.mem.set_u16(record + 6, 0xffff);
        let half = e.mem.u16(source.wrapping_add(0x10));
        e.mem.set_u16(record + 0x10, half);
        let word = e.mem.u32(source.wrapping_add(0x14));
        e.mem.set_u32(record + 0x14, word);
        let word = e.mem.u32(source.wrapping_add(0x18));
        e.mem.set_u32(record + 0x18, word);
        let word = e.mem.u32(source.wrapping_add(0x1c));
        e.mem.set_u32(record + 0x18, held);
        e.mem.set_u32(record + 0x1c, word);
        e.mem.set_u16(record + 0x20, 1);
    }
    e.mem.set_u32(out, 0);
    0
}
fn follow_stage_eight(e: &mut Engine, source: u32, p: u32, out: u32) -> u32 {
    let count = e.mem.u32(p).wrapping_sub(1);
    e.mem.set_u32(p, count);
    if count != 0 {
        return 1;
    }
    let stage = e.mem.u32(source.wrapping_add(0x2c));
    let width = u32::from(e.mem.u16(stage.wrapping_add(0x1e)));
    let next_count;
    if width != 0 {
        let record = start_record(e, out, 8, 1, 0x30, source);
        if record != 0 {
            copy_prefix(e, source, record);
            let stage = e.mem.u32(source.wrapping_add(0x2c));
            let word = e.mem.u32(stage.wrapping_add(0x20));
            e.mem.set_u32(record + 0x2c, word);
        }
        next_count = width;
    } else if e.mem.u32(source.wrapping_add(0x28)).wrapping_add(1)
        < e.mem.u32(source.wrapping_add(0x24))
    {
        let record = start_record(e, out, 8, 1, 0x30, source);
        if record == 0 {
            let value = e.mem.u32(0x28).wrapping_add(1);
            e.mem.set_u32(0x28, value);
            let word = e.mem.u32(p.wrapping_add(0x78));
            e.mem.set_u32(0x2c, word);
            next_count = u32::from(e.mem.u16(p.wrapping_add(0x7c)));
        } else {
            copy_prefix(e, source, record);
            let stage = e.mem.u32(source.wrapping_add(0x2c));
            let word = e.mem.u32(stage.wrapping_add(0x20));
            e.mem.set_u32(record + 0x2c, word);
            let value = e.mem.u32(record + 0x28).wrapping_add(1);
            e.mem.set_u32(record + 0x28, value);
            let word = e.mem.u32(p.wrapping_add(0x78));
            e.mem.set_u32(record + 0x2c, word);
            next_count = u32::from(e.mem.u16(p.wrapping_add(0x7c)));
        }
    } else {
        let record = start_record(e, out, 9, 1, 0x30, source);
        if record != 0 {
            let word = e.mem.u32(p.wrapping_add(0x30));
            e.mem.set_u32(record + 0x20, word);
            let word = e.mem.u32(p.wrapping_add(0x34));
            e.mem.set_u32(record + 0x24, word);
            let word = e.mem.u32(source.wrapping_add(0x20));
            e.mem.set_u32(record + 0x28, word);
            e.mem.set_u8(record + 0x2c, 0);
        }
        next_count = u32::from(e.mem.u16(p.wrapping_add(0x3a)));
    }
    e.mem.set_u32(out, 0);
    e.mem.set_u8(out.wrapping_add(0x12), 1);
    e.mem.set_u32(p, next_count);
    0
}
fn queue_job(e: &mut Engine, queue: u32, second: u32, source: u32) {
    e.with_stack(0x20, |e, record| {
        let record = record.addr();
        e.mem.set_u16(record + 4, 0x20);
        let half = e.mem.u16(source.wrapping_add(0x10));
        e.mem.set_u16(record + 6, 0xffff);
        let word = e.mem.u32(source.wrapping_add(0x14));
        e.mem.set_u16(record + 0x10, half);
        e.mem.set_u32(record + 0x14, word);
        let word = e.mem.u32(source.wrapping_add(0x18));
        e.mem.set_u32(record + 0x18, word);
        let word = e.mem.u32(source.wrapping_add(0x1c));
        e.mem.set_u8(record, 5);
        e.mem.set_u8(record + 1, 0);
        e.mem.set_u8(record + 2, 2);
        e.mem.set_u32(record + 0x1c, word);
        typed_call!(
            FAMILY,
            0x00d0_4b00,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_queue_locked(
                e,
                Ptr::new(queue),
                Ptr::new(second),
                Ptr::new(record),
                0u32
            )
        );
    });
}
fn start_record(e: &mut Engine, out: u32, ty: u8, flag: u8, size: u16, source: u32) -> u32 {
    let record = out.wrapping_add(0x10);
    if record == 0 {
        return 0;
    }
    e.mem.set_u8(record, ty);
    e.mem.set_u8(record + 1, 0);
    e.mem.set_u8(record + 2, flag);
    e.mem.set_u16(record + 4, size);
    e.mem.set_u16(record + 6, 0xffff);
    let half = e.mem.u16(source.wrapping_add(0x10));
    e.mem.set_u16(record + 0x10, half);
    for offset in [0x14u32, 0x18, 0x1c] {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(record + offset, word);
    }
    record
}
fn copy_prefix(e: &mut Engine, source: u32, record: u32) {
    for word in 0..12u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(record.wrapping_add(4 * word), value);
    }
}
// Typed from 00d969e0
pub fn kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job(
    e: &mut Engine,
    queue: u32,
    second: u32,
    source: u32,
    out: u32,
) -> u32 {
    let kind = e.mem.u8(source);
    let p = e.mem.u32(source.wrapping_add(0x18));
    match kind {
        1 | 2 => {
            let count = e.mem.u32(p).wrapping_sub(1);
            e.mem.set_u32(p, count);
            if count != 0 {
                return 1;
            }
            if e.mem.i32(p.wrapping_add(0x74)) <= 0 {
                e.call(0x00d9_6870, &args![p, source, out]).u32();
                return 0;
            }
            start_record(e, out, 3, 2, 0x20, source);
            e.mem.set_u32(out, 0);
            0
        }
        3 => {
            e.call(0x00d9_6870, &args![p, source, out]).u32();
            0
        }
        4 => {
            let count = e.mem.u32(p).wrapping_sub(1);
            e.mem.set_u32(p, count);
            if count != 0 {
                return 1;
            }
            let record = if e.mem.u8(p.wrapping_add(0x58)) != 0 {
                let record = start_record(e, out, 6, 1, 0x40, source);
                if record != 0 {
                    let start = e.mem.u32(p.wrapping_add(0x14));
                    e.mem.set_u32(record + 0x20, start);
                    let word = e.mem.u32(p.wrapping_add(0x30)).wrapping_sub(start);
                    e.mem.set_u32(record + 0x28, word);
                    let word = e
                        .mem
                        .u32(p.wrapping_add(0x3c))
                        .wrapping_sub(e.mem.u32(record + 0x20));
                    e.mem.set_u32(record + 0x2c, word);
                    let word = e
                        .mem
                        .u32(p.wrapping_add(0x40))
                        .wrapping_sub(e.mem.u32(record + 0x20));
                    e.mem.set_u32(record + 0x30, word);
                    let word = e.mem.u32(p.wrapping_add(0x18));
                    e.mem.set_u32(record + 0x24, word);
                    let word = e.mem.u32(p.wrapping_add(0x44));
                    e.mem.set_u32(record + 0x34, word);
                    let word = e.mem.u32(p.wrapping_add(0x48));
                    e.mem.set_u32(record + 0x38, word);
                }
                e.mem.set_u32(out, 0);
                let marker = u8::from(e.mem.u8(p.wrapping_add(0x59)) != 0).wrapping_add(1);
                e.mem.set_u8(out.wrapping_add(0x12), marker);
                record
            } else {
                let record = start_record(e, out, 7, 1, 0x30, source);
                if record != 0 {
                    let word = e.mem.u32(p.wrapping_add(0x30));
                    e.mem.set_u32(record + 0x20, word);
                    let word = e.mem.u32(p.wrapping_add(0x34));
                    e.mem.set_u32(record + 0x24, word);
                }
                e.mem.set_u32(out, 0);
                e.mem.set_u8(out.wrapping_add(0x12), 1);
                let value = u32::from(e.mem.u16(p.wrapping_add(0x38)));
                e.mem.set_u32(p, value);
                record
            };
            if e.mem.u8(p.wrapping_add(0x21)) != 0 {
                queue_job(e, queue, second, record);
            }
            0
        }
        5 => finish_stage(e, source, p, out, 1),
        6 => {
            e.mem.set_u8(p.wrapping_add(0x20), 1);
            1
        }
        7 => {
            let count = e.mem.u32(p).wrapping_sub(1);
            e.mem.set_u32(p, count);
            if count != 0 {
                return 1;
            }
            let record = start_record(e, out, 8, 1, 0x30, source);
            if record != 0 {
                let word = e.mem.u32(p.wrapping_add(0x78));
                e.mem.set_u32(record + 0x2c, word);
                e.mem.set_u32(record + 0x20, 0);
                e.mem.set_u32(record + 0x28, 0);
            }
            e.mem.set_u32(out, 0);
            e.mem.set_u8(out.wrapping_add(0x12), 1);
            let value = u32::from(e.mem.u16(p.wrapping_add(0x7c)));
            e.mem.set_u32(p, value);
            0
        }
        8 => follow_stage_eight(e, source, p, out),
        9 => {
            let count = e.mem.u32(p).wrapping_sub(1);
            e.mem.set_u32(p, count);
            if count != 0 {
                return 1;
            }
            if e.mem.u8(source.wrapping_add(0x2c)) == 0 {
                let record = start_record(e, out, 8, 1, 0x30, source);
                if record != 0 {
                    let word = e.mem.u32(p.wrapping_add(0x78));
                    e.mem.set_u32(record + 0x2c, word);
                    let word = e.mem.u32(source.wrapping_add(0x28)).wrapping_add(1);
                    e.mem.set_u32(record + 0x20, word);
                    e.mem.set_u32(record + 0x28, 0);
                }
                let value = u32::from(e.mem.u16(p.wrapping_add(0x7c)));
                e.mem.set_u32(out, 0);
                e.mem.set_u8(out.wrapping_add(0x12), 1);
                e.mem.set_u32(p, value);
            } else {
                let record = start_record(e, out, 0xb, 2, 0x40, source);
                if record != 0 {
                    let word = e.mem.u32(p.wrapping_add(0x78));
                    e.mem.set_u32(record + 0x20, word);
                    e.mem.set_u16(record + 0x36, 0);
                    let half = e.mem.u16(p.wrapping_add(0x54));
                    e.mem.set_u16(record + 0x34, half);
                    let word = e.mem.u32(p.wrapping_add(0x14));
                    e.mem.set_u32(record + 0x30, word);
                    e.mem.set_u8(record + 0x3c, 0);
                }
                let value = e.mem.u32(p.wrapping_add(0x6c));
                e.mem.set_u32(out, 0);
                e.mem.set_u8(out.wrapping_add(0x12), 1);
                e.mem.set_u32(p, value);
            }
            0
        }
        10 => {
            let count = e.mem.u32(p).wrapping_sub(1);
            e.mem.set_u32(p, count);
            let holder = e.mem.u32(source.wrapping_add(0x20));
            let node = e.mem.u32(holder.wrapping_add(0xc));
            if e.mem.u32(node) != 0 {
                let head = e.mem.u32(p.wrapping_add(0x24));
                e.mem.set_u32(node + 4, head);
                e.mem.set_u32(p.wrapping_add(0x24), node);
            }
            if e.mem.u32(p) == 0 {
                e.mem.set_u8(p.wrapping_add(0x20), 1);
            }
            1
        }
        11 => {
            if e.mem.i32(source.wrapping_add(0x38)) <= 5 {
                e.mem.set_u32(p.wrapping_add(8), 0);
            }
            let size = u32::from(e.mem.u16(source.wrapping_add(0x34)));
            let units = (size.wrapping_sub(1) >> 7).wrapping_add(1);
            finish_stage(e, source, p, out, units)
        }
        13 => {
            let node = e.mem.u32(source.wrapping_add(0x20));
            if node == 0 {
                return 1;
            }
            let count = e.mem.u32(node.wrapping_add(4)).wrapping_sub(1);
            e.mem.set_u32(node.wrapping_add(4), count);
            if count != 0 {
                return 1;
            }
            let record = start_record(e, out, 0xe, 2, 0x30, source);
            if record != 0 {
                let half = e.mem.u16(source.wrapping_add(0x10));
                e.mem.set_u16(record + 0x10, half);
                let word = e.mem.u32(source.wrapping_add(0x20));
                e.mem.set_u32(record + 0x20, word);
            }
            e.mem.set_u32(out, 0);
            0
        }
        _ => 1,
    }
}
