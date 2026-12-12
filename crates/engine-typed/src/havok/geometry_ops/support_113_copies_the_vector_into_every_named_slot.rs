use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn record_address(e: &Engine, this: u32, index: i32) -> u32 {
    e.mem
        .u32(this + 8)
        .wrapping_add((index as u32).wrapping_mul(12))
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e3a4d0
pub fn copies_the_vector_into_every_named_slot(e: &mut Engine, this: Ptr, index: i32, vector: Ptr) {
    let record = record_address(e, this.addr(), index);
    if (e.mem.u32(record + 4) as i32) <= 0 {
        return;
    }
    let mut entry_index: i32 = 0;
    loop {
        let first = e.mem.u32(record);
        let table = e.mem.u32(this.addr() + 0x14);
        let words: [u32; 4] = std::array::from_fn(|word| {
            e.mem
                .u32(vector.addr() + 4 * u32::try_from(word).expect("index fits in a game word"))
        });
        let entry = table.wrapping_add(first.wrapping_add(entry_index as u32).wrapping_mul(8));
        let slot = e.mem.u32(entry + 4);
        let object = e.mem.u32(entry);
        let storage = e.mem.u32(object + 0x18);
        let target = slot
            .wrapping_mul(0x50)
            .wrapping_add(storage)
            .wrapping_add(0x20);
        for (word, value) in words.into_iter().enumerate() {
            e.mem.set_u32(
                target + 4 * u32::try_from(word).expect("index fits in a game word"),
                value,
            );
        }
        entry_index = entry_index.wrapping_add(1);
        if entry_index >= e.mem.u32(record + 4) as i32 {
            break;
        }
    }
}

// Typed from 00e3a520
pub fn appends_the_non_null_words(e: &mut Engine, this: Ptr, index: i32, field: u32, array: Ptr) {
    let record = record_address(e, this.addr(), index);
    if (e.mem.u32(record + 4) as i32) <= 0 {
        return;
    }
    let mut entry_index: i32 = 0;
    loop {
        let first = e.mem.u32(record);
        let table = e.mem.u32(this.addr() + 0x14);
        let entry = table.wrapping_add(first.wrapping_add(entry_index as u32).wrapping_mul(8));
        let slot = e.mem.u32(entry + 4);
        let object = e.mem.u32(entry);
        let storage = e.mem.u32(object + 0x18);
        let offset = field.wrapping_mul(4).wrapping_add(slot.wrapping_mul(0x50));
        let value = e.mem.u32(storage.wrapping_add(0x40).wrapping_add(offset));
        if value != 0 {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(array.addr() + 8) & CAPACITY_MASK;
            if e.mem.u32(array.addr() + 4) == capacity {
                let heap = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(e, Ptr::new(heap), array, 4u32 as i32)
                );
            }
            let size = e.mem.u32(array.addr() + 4);
            let data = e.mem.u32(array.addr());
            e.mem
                .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
            e.mem.set_u32(array.addr() + 4, size.wrapping_add(1));
        }
        entry_index = entry_index.wrapping_add(1);
        if entry_index >= e.mem.u32(record + 4) as i32 {
            break;
        }
    }
}

// Typed from 00e3ae70
pub fn stores_the_averages(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    field: u32,
    first: f32,
    second: f32,
) {
    e.with_stack(12, |e, list| {
        e.mem.set_u32(list.addr(), 0);
        e.mem.set_u32(list.addr() + 4, 0);
        e.mem.set_u32(list.addr() + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00e3_a520, crate::havok::geometry_ops::support_113_copies_the_vector_into_every_named_slot::appends_the_non_null_words(e, this, index, field, list));
        let count = e.mem.u32(list.addr() + 4) as i32;
        if count != 0 {
            let divisor = x87_load32(store_float(f64::from(count)));
            let average_first = store_float(rounded(x87_load32(first.to_bits()) /  divisor));
            let average_second = store_float(rounded(x87_m32(second.to_bits()) /  divisor));
            if count > 0 {
                let mut position: i32 = 0;
                loop {
                    let data = e.mem.u32(list.addr());
                    let object = e
                        .mem
                        .u32(data.wrapping_add((position as u32).wrapping_mul(4)));
                    e.mem.set_u32(object + 0xc, x87_quiet_bits(average_first));
                    position = position.wrapping_add(1);
                    e.mem.set_u32(object + 0x10, x87_quiet_bits(average_second));
                    if position >= e.mem.u32(list.addr() + 4) as i32 {
                        break;
                    }
                }
            }
        }
        let heap = allocator(e);
        let capacity = e.mem.u32(list.addr() + 8);
        e.mem.set_u32(list.addr() + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(list.addr());
            e.vcall(
                heap,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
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
