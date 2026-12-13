//! Expand primitive records into triangle lists and resolve section-relative indices.
use crate::havok::{self, FAMILY};
use engine_core::{prelude::*, typed_call};

fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, havok::agents::memory_router(e))
}
fn append(
    e: &mut Engine,
    mode: i32,
    source: Option<Ptr>,
    count: i32,
    offset: i32,
    out: Ptr,
    width: i32,
) {
    let added = match mode {
        3 => count,
        4 => count.wrapping_mul(3).wrapping_sub(6),
        _ => return,
    };
    let memory = router(e);
    let allocator = Ptr::new(e.mem.u32(memory + 16));
    let array = out.addr();
    let size = e.mem.i32(array + 4);
    let needed = size.wrapping_add(added);
    let capacity = e.mem.i32(array + 8) & 0x3fff_ffff;
    if needed > capacity {
        let target = needed.max(capacity * 2);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            havok::world::reserve(e, allocator, out, target, width)
        );
    }
    e.mem
        .set_u32(array + 4, e.mem.i32(array + 4).wrapping_add(added) as u32);
    let stride = width as u32;
    let mut dst = e
        .mem
        .u32(array)
        .wrapping_add((size as u32).wrapping_mul(stride));
    if let Some(src) = source {
        if mode == 3 && offset == 0 {
            let bytes = (count as u32).wrapping_mul(stride);
            typed_call!(
                FAMILY,
                0x00cb_1260,
                havok::callback_ops::hkstring::hk_string_mem_cpy(e, Ptr::new(dst), src, bytes)
            );
            return;
        }
    }
    let mut emit = |i: u32| {
        let value = match source {
            None => i.wrapping_add(offset as u32) & if mode == 3 { 0xffff } else { u32::MAX },
            Some(src) => {
                let address = src.addr() + stride * i;
                let raw = if width == 2 {
                    u32::from(e.mem.u16(address))
                } else {
                    e.mem.u32(address)
                };
                raw.wrapping_add(offset as u32)
            }
        };
        if width == 2 {
            e.mem
                .set_u16(dst, u16::try_from(value & 0xffff).expect("low word"));
        } else {
            e.mem.set_u32(dst, value);
        }
        dst = dst.wrapping_add(stride);
    };
    if mode == 3 {
        for i in 0..count {
            emit(i as u32);
        }
    } else {
        for end in 2..count {
            let k = (end as u32) - 2;
            emit(k);
            emit(k + 1 + (k & 1));
            emit(k + 2 - (k & 1));
        }
    }
}
// Typed from 00e60e40
pub fn consecutive(e: &mut Engine, mode: i32, count: i32, first: i32, out: Ptr) {
    append(e, mode, None, count, first, out, 4);
}
// Typed from 00e60f50
pub fn append_word_indices(
    e: &mut Engine,
    mode: i32,
    indexes: Ptr,
    count: i32,
    offset: i32,
    out: Ptr,
) {
    append(e, mode, Some(indexes), count, offset, out, 4);
}
// Typed from 00e61090
pub fn shorts(e: &mut Engine, mode: i32, indexes: Ptr, count: i32, offset: i32, out: Ptr) {
    append(e, mode, Some(indexes), count, offset, out, 2);
}
// Typed from 00e61280
pub fn primitive(e: &mut Engine, record: Ptr, out: Ptr) {
    let r = record.addr();
    let kind = e.mem.u8(r + 20);
    let mode = e.mem.i32(r);
    if kind == 0 {
        let count = e.mem.i32(r + 8);
        let first = e.mem.i32(r + 12);
        typed_call!(FAMILY, 0x00e6_0e40, consecutive(e, mode, count, first, out));
        return;
    }
    if !matches!(mode, 3 | 4) {
        return;
    }
    if kind == 2 {
        let source = Ptr::new(e.mem.u32(r + 24));
        let count = e.mem.i32(r + 8);
        typed_call!(
            FAMILY,
            0x00e6_0f50,
            append_word_indices(e, mode, source, count, 0, out)
        );
    } else if kind == 1 {
        e.with_stack(0x300, |e, frame| {
            let tmp = frame.addr() + 0x1f0;
            let count = e.mem.u32(r + 8);
            e.mem.set_u32(tmp, 0);
            e.mem.set_u32(tmp + 4, 0);
            e.mem.set_u32(tmp + 8, 0x8000_0000);
            let memory = router(e);
            let scratch = e.mem.u32(memory);
            let bytes = count.wrapping_mul(2).wrapping_add(127) & !127;
            e.mem.set_u32(memory, scratch.wrapping_add(bytes));
            e.mem.set_u32(tmp, scratch);
            e.mem.set_u32(tmp + 8, count | 0x8000_0000);
            let source = Ptr::new(e.mem.u32(r + 24));
            let length = e.mem.i32(r + 8);
            typed_call!(
                FAMILY,
                0x00e6_1090,
                shorts(e, mode, source, length, 0, Ptr::new(tmp))
            );
            let array = out.addr();
            let mut i = 0;
            while i < e.mem.i32(r + 8) {
                let value = u32::from(e.mem.u16(e.mem.u32(tmp) + 2 * (i as u32)));
                let memory = router(e);
                if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
                    let allocator = Ptr::new(e.mem.u32(memory + 16));
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        havok::world::reserve_more(e, allocator, out, 4)
                    );
                }
                let size = e.mem.u32(array + 4);
                e.mem.set_u32(e.mem.u32(array) + 4 * size, value);
                e.mem.set_u32(array + 4, size + 1);
                i += 1;
            }
            if scratch == e.mem.u32(tmp) {
                e.mem.set_u32(tmp + 4, 0);
            }
            let memory = router(e);
            e.mem.set_u32(memory, scratch);
            let memory = router(e);
            let allocator = e.mem.u32(memory + 16);
            let cap = e.mem.i32(tmp + 8);
            e.mem.set_u32(tmp + 4, 0);
            if cap >= 0 {
                e.vcall(
                    allocator,
                    16,
                    &[e.mem.u32(tmp), 2 * ((cap as u32) & 0x3fff_ffff)],
                );
            }
        });
    }
}
fn sections(
    e: &mut Engine,
    this: Ptr,
    mut visit: impl FnMut(&mut Engine, u32, u32, u32) -> bool,
) -> u32 {
    let mut total = 0u32;
    let mut i = 0;
    while i < e.mem.i32(this.addr() + 16) {
        let section = e.mem.u32(e.mem.u32(this.addr() + 12) + 4 * (i as u32));
        let next = total.wrapping_add(e.call(0x00e6_73f0, &[section]).u32());
        if visit(e, section, total, next) {
            break;
        }
        total = next;
        i += 1;
    }
    total
}
// Typed from 00e613f0
pub fn triangle_count(e: &mut Engine, this: Ptr) -> i32 {
    sections(e, this, |_, _, _, _| false) as i32
}
// Typed from 00e61420
pub fn triangle(e: &mut Engine, this: Ptr, index: u32, second: u32, third: u32, fourth: u32) {
    sections(e, this, |e, section, start, end| {
        if index >= end {
            return false;
        }
        e.call(
            0x00e6_7420,
            &[section, index.wrapping_sub(start), second, third, fourth],
        );
        true
    });
}
