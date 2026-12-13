use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const RANGE_DIVISOR: u32 = 0x0102_17d0;
const RANGE_MAXIMUM_START: u32 = 0x0104_e148;
const RANGE_MINIMUM_START: u32 = 0x0104_da48;
fn fistp_truncate_i32(value: f64) -> i32 {
    engine_core::x87::fistp_chop(value)
}
fn source_height(e: &mut Engine, source: u32, x: i32, y: i32) -> u32 {
    let height = e.vcall(source, 0x34, &args![x, y]).f64();
    store_float(height)
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}

const ADD_REFERENCE: u32 = 0x00c9_0510;
const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
fn store_array_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010e_90e8);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_90dc);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_90c8);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_90bc);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_90b0);
}
fn reserve_block(e: &mut Engine, allocator: u32, array: u32, count: i32, size: i32) {
    let flags = e.mem.u32(array.wrapping_add(8));
    let capacity = flags & 0x3fff_ffff;
    if (capacity as i32) >= count {
        return;
    }
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            FREE_SLOT,
            &args![data, (capacity as i32).wrapping_mul(size)],
        );
    }
    let bytes = count.wrapping_mul(size);
    let granted = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_i32(slot, bytes);
        let block = e.vcall(allocator, ALLOCATE_SLOT, &args![slot]).u32();
        e.mem.set_u32(array, block);
        e.mem.i32(slot)
    });
    e.mem.set_i32(array.wrapping_add(8), granted / size);
}
const ALLOCATE_SLOT: u32 = 0xc;
const FREE_SLOT: u32 = 0x10;

// Typed from 00e499d0
pub fn heights_are_quantised_to_16_bits_by_truncation(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    let this = this.addr();
    let array = this.wrapping_add(0x60);
    e.mem.set_u16(this.wrapping_add(6), 1);
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u32(this.wrapping_add(0xc), 0xd);
    e.mem.set_u32(this, 0x010e_901c);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
    e.mem.set_u8(this.wrapping_add(0x1d), 1);
    let width = e.mem.u32(source.wrapping_add(0x10));
    e.mem.set_u32(this.wrapping_add(0x10), width);
    let height = e.mem.u32(source.wrapping_add(0x14));
    e.mem.set_u32(this.wrapping_add(0x14), height);
    let flag = e.with_stack(0x10, |e, local| {
        e.vcall(source, 0x38, &args![local]);
        e.mem.u8(local.addr())
    });
    e.mem.set_u8(this.wrapping_add(0x6c), flag);
    let spacing = x87_quiet_bits(e.mem.u32(source.wrapping_add(0x18)));
    e.mem.set_u32(this.wrapping_add(0x18), spacing);
    for row in 0..4u32 {
        let value = load_vec(e, source.wrapping_add(0x20 + 16 * row));
        store_vec(e, this.wrapping_add(0x20 + 16 * row), value);
    }
    let cells = e
        .mem
        .i32(this.wrapping_add(0x14))
        .wrapping_mul(e.mem.i32(this.wrapping_add(0x10)));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < cells {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if cells < doubled { doubled } else { cells };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                2u32 as i32
            )
        );
    }
    e.mem.set_i32(array.wrapping_add(4), cells);
    let mut minimum = x87_quiet_bits(e.mem.u32(RANGE_MINIMUM_START));
    let mut maximum = x87_quiet_bits(e.mem.u32(RANGE_MAXIMUM_START));
    let mut row = 0i32;
    if e.mem.i32(this.wrapping_add(0x14)) > 0 {
        loop {
            let mut column = 0i32;
            if e.mem.i32(this.wrapping_add(0x10)) > column {
                loop {
                    let value = x87_load32(source_height(e, source, column, row));
                    // FCOMP of the minimum with the value, `TEST AH, 0x41`: a smaller value only.
                    if fcom_status(x87_load32(minimum), value) & 0x41 == 0 {
                        minimum = store_float(value);
                    }
                    // FCOMP of the maximum with the value, `TEST AH, 5` and `JP`: C0 set, C2
                    // clear, a larger value only.
                    if fcom_status(x87_load32(maximum), value) & 0x05 == 0x01 {
                        maximum = store_float(value);
                    }
                    column += 1;
                    if column >= e.mem.i32(this.wrapping_add(0x10)) {
                        break;
                    }
                }
            }
            row += 1;
            if row >= e.mem.i32(this.wrapping_add(0x14)) {
                break;
            }
        }
    }
    let minimum_value = x87_load32(minimum);
    e.mem
        .set_u32(this.wrapping_add(0x70), store_float(minimum_value));
    let range = rounded(x87_m32(maximum) - minimum_value);
    let scale = rounded(range / e.mem.f64(RANGE_DIVISOR));
    e.mem.set_u32(this.wrapping_add(0x74), store_float(scale));
    let mut row = 0i32;
    if e.mem.i32(this.wrapping_add(0x14)) > 0 {
        loop {
            let mut column = 0i32;
            if e.mem.i32(this.wrapping_add(0x10)) > column {
                loop {
                    let value = x87_load32(source_height(e, source, column, row));
                    let offset = rounded(value - x87_m32(e.mem.u32(this.wrapping_add(0x70))));
                    let width = e.mem.i32(this.wrapping_add(0x10));
                    let quantised = rounded(offset / x87_m32(e.mem.u32(this.wrapping_add(0x74))));
                    let index = width.wrapping_mul(row).wrapping_add(column);
                    column += 1;
                    let integer = fistp_truncate_i32(quantised);
                    let data = e.mem.u32(array);
                    e.mem.set_u16(
                        data.wrapping_add((index as u32).wrapping_mul(2)),
                        u16::from_le_bytes([integer.to_le_bytes()[0], integer.to_le_bytes()[1]]),
                    );
                    if column >= e.mem.i32(this.wrapping_add(0x10)) {
                        break;
                    }
                }
            }
            row += 1;
            if row >= e.mem.i32(this.wrapping_add(0x14)) {
                break;
            }
        }
    }
    this
}

// Typed from 00e49e50
pub fn array_constructor_copies_the_pointers_and_references_them(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    let this = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    store_array_vtables(e, this);
    e.mem.set_u32(this.wrapping_add(0x30), 0);
    e.mem.set_u32(this.wrapping_add(0x34), 0);
    e.mem.set_u32(this.wrapping_add(0x38), 0x8000_0000);
    e.mem.set_u32(this.wrapping_add(0x20), 3);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let count = e.mem.i32(source.wrapping_add(4));
    reserve_block(e, allocator, this.wrapping_add(0x30), count, 4);
    let count = e.mem.i32(source.wrapping_add(4));
    let target = e.mem.u32(this.wrapping_add(0x30));
    e.mem.set_i32(this.wrapping_add(0x34), count);
    let data = e.mem.u32(source);
    for index in 0..count.max(0) as u32 {
        let value = e.mem.u32(data.wrapping_add(4 * index));
        e.mem.set_u32(target.wrapping_add(4 * index), value);
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.wrapping_add(0x34)) {
        let objects = e.mem.u32(this.wrapping_add(0x30));
        let object = e.mem.u32(objects.wrapping_add(4 * index));
        e.call(ADD_REFERENCE, &args![object]);
        index += 1;
    }
    this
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
