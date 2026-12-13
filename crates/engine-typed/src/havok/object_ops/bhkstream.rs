use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_MOPP_CODE: u32 = 0x0102_e368;
fn read_from_stream(e: &mut Engine, stream: u32, buffer: u32, size: u32, counted: bool) {
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, buffer, size, counted);
}
fn swap_four_words(e: &mut Engine, address: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(address + 4 * lane);
        e.mem.set_u32(address + 4 * lane, word.swap_bytes());
    }
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn stream_transfer(e: &mut Engine, io: u32, offset: u32, buffer: u32, size: u32, counted: bool) {
    let function = e.mem.u32(io + offset);
    let done = if counted {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), size);
            e.call(function, &args![io, buffer, size, slot, 1u32]).u32()
        })
    } else {
        e.call(function, &args![io, buffer, size, 0u32, 0u32]).u32()
    };
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
}
// Typed from 00cf1270
pub fn bhk_stream_load_binary_ov3(e: &mut Engine, stream: u32, out: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let heap = allocator(e);
    let object = e.vcall(heap, 4, &args![0x30u32]).u32();
    e.mem.set_u32(object, VTABLE_MOPP_CODE);
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u16(object + 4, 0x30);
    e.mem.set_u32(object + 0x20, 0);
    e.mem.set_u32(object + 0x24, 0);
    e.mem.set_u32(object + 0x28, 0x8000_0000);
    e.mem.set_u8(object + 0x2c, 2);
    for lane in 0..4 {
        e.mem.set_u32(object + 0x10 + 4 * lane, 0);
    }
    e.mem.set_u32(out.addr(), object);
    let result = e.with_stack(4, |e, cell| {
        let cell = cell.addr();
        read_from_stream(e, stream, cell, 4, true);
        let object = e.mem.u32(out.addr());
        read_from_stream(e, stream, object + 0x10, 0x10, false);
        if e.mem.u32(stream + 4) < 6 && e.mem.u32(cell) != 0 {
            let reduced = e.mem.u32(cell).wrapping_sub(0x30);
            e.mem.set_u32(cell, reduced);
            // exe 00cf136a-00cf1396: the count slot holds 4, not the size (00cf1389), so the
            // reader takes the 0x20 bytes as eight 4-byte words; flag 1.
            e.with_stack(0x20, |e, dropped| {
                let io = e.mem.u32(stream + 0x24c);
                let function = e.mem.u32(io + 8);
                let done = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), 4);
                    e.call(function, &args![io, dropped.addr(), 0x20u32, slot, 1u32])
                        .u32()
                });
                let position = e.mem.u32(io + 4);
                e.mem.set_u32(io + 4, position.wrapping_add(done));
            });
        }
        let count = e.mem.u32(cell);
        if count != 0 {
            let object = e.mem.u32(out.addr());
            let array = object + 0x20;
            let heap = allocator(e);
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
            if capacity < count as i32 {
                let doubled = capacity.wrapping_add(capacity);
                let wanted = if count as i32 >= doubled {
                    count as i32
                } else {
                    doubled
                };
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(heap),
                        Ptr::new(array),
                        wanted,
                        1u32 as i32
                    )
                );
            }
            e.mem.set_u32(array + 4, count);
            let object = e.mem.u32(out.addr());
            let data = e.mem.u32(object + 0x20);
            let count = e.mem.u32(cell);
            read_from_stream(e, stream, data, count, false);
        }
        if e.mem.u8(stream + 0x1e5) != 1 {
            let object = e.mem.u32(out.addr());
            swap_four_words(e, object + 0x10);
        }
        e.mem.u32(cell)
    });
    e.mem.set_u32(word, saved);
    result
}
