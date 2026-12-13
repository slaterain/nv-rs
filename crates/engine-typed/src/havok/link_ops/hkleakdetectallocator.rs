use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_MASK: u32 = 0x7fff_ffff;
const EMPTY: u32 = 0xffff_ffff;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;
const STRING_MEM_COPY: u32 = 0x00cb_1260;
// Typed from 00d5ef20
pub fn hk_leak_detect_allocator_get_memory_snapshot(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let base = this.addr();
    let section = base + 0x18;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    e.call(SNAPSHOT_CLEAR, &args![out]);
    let map = e.mem.u32(base + 0x40);
    let count = e.mem.u32(map + 4) & COUNT_MASK;
    if count == 0 {
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return 0;
    }
    e.mem.set_u32(out.addr() + 8, count);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let second = e.mem.u32(router + 0x14);
    let bytes = count.wrapping_mul(9).wrapping_mul(8);
    let records = e.vcall(second, 4, &args![bytes]).u32();
    e.mem.set_u32(out.addr() + 4, records);
    typed_call!(
        FAMILY,
        0x00d2_cab0,
        crate::havok::object_ops::hkmemutil::hk_mem_util_mem_set(
            e,
            Ptr::new(records),
            0u32 as i32,
            bytes
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let second = e.mem.u32(router + 0x14);
    let addresses = e.vcall(second, 4, &args![count.wrapping_mul(4)]).u32();
    let mut record = e.mem.u32(out.addr() + 4);
    e.mem.set_u32(out.addr(), addresses);
    let mut address_cursor = addresses;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let first_slot = |e: &Engine, from: i32| -> i32 {
        let mask = e.mem.i32(map + 8);
        let slots = e.mem.u32(map);
        let mut slot = from;
        if mask >= 0 {
            while e
                .mem
                .u32(slots.wrapping_add((slot as u32).wrapping_mul(16)))
                == EMPTY
            {
                slot += 1;
                if slot > mask {
                    break;
                }
            }
        }
        slot
    };
    let mut slot = first_slot(&*e, 0);
    if slot <= e.mem.i32(map + 8) {
        e.with_stack(0x40, |e, stack| loop {
            let slots = e.mem.u32(map);
            let entry = slots.wrapping_add((slot as u32).wrapping_mul(16));
            let call_entry = e.mem.u32(entry + 4);
            let size = e.mem.u32(entry + 8);
            let key = e.mem.u32(entry);
            e.mem.set_u32(address_cursor, key);
            let words = typed_call!(
                FAMILY,
                0x00da_2b50,
                crate::havok::dispatch_ops::hkstacktracer::hk_stack_tracer_call_tree_get_call_stack(
                    e,
                    Ptr::new(base + 8),
                    call_entry as i32,
                    stack.addr(),
                    0x10u32 as i32
                )
            ) as u32;
            e.mem.set_u32(record + 0x44, words);
            e.call(
                STRING_MEM_COPY,
                &args![record + 4, stack, words.wrapping_mul(4)],
            );
            e.mem.set_u32(record, size);
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 0x2c, &args![key, size]);
            slot += 1;
            record = record.wrapping_add(0x48);
            address_cursor = address_cursor.wrapping_add(4);
            if slot > e.mem.i32(map + 8) {
                break;
            }
            slot = first_slot(&*e, slot);
            if slot > e.mem.i32(map + 8) {
                break;
            }
        });
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    0
}

// Typed from 00d5f260
pub fn hk_leak_detect_allocator_block_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    e.call(0x00d5_f0a0, &args![this, 0, size]).u32()
}

// Typed from 00d5f270
pub fn hk_leak_detect_allocator_block_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    e.call(0x00d5_f150, &args![this, 0, block, size]);
}

// Typed from 00d5f290
pub fn hk_leak_detect_allocator_buf_alloc(e: &mut Engine, this: Ptr, size_cell: Ptr) -> u32 {
    let size = e.mem.u32(size_cell.addr());
    e.call(0x00d5_f0a0, &args![this, 1, size]).u32()
}

// Typed from 00d5f2d0
pub fn hk_leak_detect_allocator_buf_realloc(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    old_bytes: i32,
    size_cell: Ptr,
) -> u32 {
    let wanted = e.mem.u32(size_cell.addr());
    let new_block = e.call(0x00d5_f0a0, &args![this, 1, wanted]).u32();
    let mut copied = e.mem.i32(size_cell.addr());
    if old_bytes < copied {
        copied = old_bytes;
    }
    typed_call!(
        FAMILY,
        0x00d2_caa0,
        crate::havok::dispatch_ops::hkmemutil::hk_mem_util_mem_cpy(
            e,
            Ptr::new(new_block),
            Ptr::new(block),
            copied as u32
        )
    );
    e.call(0x00d5_f150, &args![this, 1, block, old_bytes as u32]);
    new_block
}
