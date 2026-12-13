use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const MESSAGE_INCORRECT_SIZE: u32 = 0x010d_11a8;
const MESSAGE_NONZERO_BYTES_FOR_NULL: u32 = 0x010d_11f0;
const MESSAGE_NOT_FROM_THIS_ALLOCATOR: u32 = 0x010d_11c8;
const MESSAGE_ZERO_BYTES_FOR_BLOCK: u32 = 0x010d_1224;
fn print(e: &mut Engine, base: u32, text: u32) {
    let context = e.mem.u32(base + 0x3c);
    let function = e.mem.u32(base + 0x38);
    e.call(function, &args![text, context]);
}
// Typed from 00d5f0a0
pub fn hk_leak_detect_allocator_checked_alloc(
    e: &mut Engine,
    this: Ptr,
    is_buffer: u32,
    size: u32,
) -> u32 {
    let base = this.addr();
    let section = base + 0x18;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let child = e.mem.u32(base + 0x30);
    let block = e.vcall(child, 4, &args![size]).u32();
    let child = e.mem.u32(base + 0x30);
    let allocated = e.vcall(child, 0x2c, &args![block, size]).u32();
    let total = e.mem.u32(base + 0x44).wrapping_add(allocated);
    e.mem.set_u32(base + 0x44, total);
    let flag = u32::from(is_buffer != 0);
    let tracer = e.mem.u32(base + 4);
    let entry = if tracer == 0 {
        0
    } else {
        e.with_stack(0x80, |e, stack| {
            let words = typed_call!(FAMILY,0x00da_2b20, crate::havok::registry::hk_stack_tracer_get_stack_trace(e, Ptr::new(tracer), stack.addr(), 0x20u32));
            typed_call!(FAMILY,0x00da_2bd0, crate::havok::geometry_ops::hkstacktracer::hk_stack_tracer_call_tree_insert_call_stack(e, Ptr::new(base + 8), stack.addr(), words as i32)) as u32
        })
    };
    let map = e.mem.u32(base + 0x40);
    let word = e.mem.u32(base + 0x34);
    typed_call!(
        FAMILY,
        0x00d5_f480,
        crate::havok::sdk::support_94_inserts_overwrites_and_probes::inserts_overwrites_and_probes(
            e,
            Ptr::new(map),
            word,
            block,
            entry,
            size,
            flag
        )
    );
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    block
}

// Typed from 00d5f150
pub fn hk_leak_detect_allocator_checked_free(
    e: &mut Engine,
    this: Ptr,
    _is_buffer: u32,
    block: u32,
    size: u32,
) {
    let base = this.addr();
    let section = base + 0x18;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    if block == 0 {
        if size != 0 {
            print(e, base, MESSAGE_NONZERO_BYTES_FOR_NULL);
            panic!("INT3 at 00d5f1b2 (hkLeakDetectAllocator::checkedFree)");
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return;
    }
    if size == 0 {
        print(e, base, MESSAGE_ZERO_BYTES_FOR_BLOCK);
        panic!("INT3 at 00d5f188 (hkLeakDetectAllocator::checkedFree)");
    }
    let map = e.mem.u32(base + 0x40);
    let slot = typed_call!(FAMILY,0x00d5_f520, crate::havok::dispatch_ops::hkleakdetectallocator::the_map_lookup_and_removal_use_16_byte_slots(e, Ptr::new(map), block));
    let map = e.mem.u32(base + 0x40);
    if (slot as i32) > e.mem.i32(map + 8) {
        print(e, base, MESSAGE_NOT_FROM_THIS_ALLOCATOR);
        panic!("INT3 at 00d5f1e7 (hkLeakDetectAllocator::checkedFree)");
    }
    let slots = e.mem.u32(map);
    let entry = slots.wrapping_add(slot.wrapping_shl(4)).wrapping_add(4);
    let first = e.mem.u32(entry);
    let recorded = e.mem.u32(entry + 4);
    let third = e.mem.u32(entry + 8);
    if recorded != size {
        e.with_stack(12, |e, record| {
            e.mem.set_u32(record.addr(), first);
            e.mem.set_u32(record.addr() + 4, recorded);
            e.mem.set_u32(record.addr() + 8, third);
            typed_call!(
                FAMILY,
                0x00d5_edc0,
                crate::havok::service_ops::hkleakdetectallocator::hk_leak_detect_allocator_danger(
                    e,
                    this,
                    MESSAGE_INCORRECT_SIZE,
                    block,
                    record
                )
            );
        });
        panic!("INT3 at 00d5f220 (hkLeakDetectAllocator::checkedFree)");
    }
    let map = e.mem.u32(base + 0x40);
    typed_call!(FAMILY,0x00d5_f570, crate::havok::dispatch_ops::hkleakdetectallocator::the_map_lookup_and_removal_use_16_byte_slots_ov2(e, Ptr::new(map), slot));
    let child = e.mem.u32(base + 0x30);
    let allocated = e.vcall(child, 0x2c, &args![block, size]).u32();
    let total = e.mem.u32(base + 0x44).wrapping_sub(allocated);
    e.mem.set_u32(base + 0x44, total);
    let child = e.mem.u32(base + 0x30);
    e.vcall(child, 8, &args![block, size]);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}
