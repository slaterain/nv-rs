use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INIT_BYTES: u32 = 0x011b_7b88;
const INIT_STRING: u32 = 0x0126_cae8;
const WRITE_BYTE: u32 = 0x00d6_05d0;
const WRITE_U32: u32 = 0x00d6_0960;
const WRITE_U64: u32 = 0x00d6_09a0;
const BASE_VTABLE: u32 = 0x0102_e388;
const BASE_VTABLE_AT_8: u32 = 0x010d_1508;
const LISTENER_CALLBACK: u32 = 0x00dd_b5d0;
const NOT_OWNED: u32 = 0x8000_0000;
const PROCESS_VTABLE: u32 = 0x010d_7e0c;
const PROCESS_VTABLE_AT_8: u32 = 0x010d_7dec;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00ddb3a0
pub fn hk_inspect_process_init(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let context = e.mem.u32(at + 0x24);
    if context == 0 {
        return;
    }
    let archive = e.mem.u32(at + 0xc);
    e.call(WRITE_U32, &args![archive, 0xdu32]);
    let archive = e.mem.u32(at + 0xc);
    e.call(WRITE_BYTE, &args![archive, 0x20u32]);
    let archive = e.mem.u32(at + 0xc);
    e.call(WRITE_U64, &args![archive, INIT_STRING, 0u32]);
    for offset in 0..4 {
        let byte = u32::from(e.mem.u8(INIT_BYTES + offset));
        let archive = e.mem.u32(at + 0xc);
        e.call(WRITE_BYTE, &args![archive, byte]);
    }
    let list = e.mem.u32(at + 0x24) + 0x28;
    let mut index = 0i32;
    if e.mem.i32(list + 4) > 0 {
        let mut offset = 0u32;
        loop {
            let data = e.mem.u32(list);
            let entry = data.wrapping_add(offset);
            let object = e.mem.u32(entry);
            let class = e.mem.u32(entry + 4);
            let extra = e.mem.u32(entry + 8);
            typed_call!(FAMILY,0x00dd_b310, crate::havok::dispatch_ops::hkinspectprocess::hk_inspect_process_add_top_level_object(e, Ptr::<()>::new(at - 8), object, class, extra));
            index += 1;
            offset = offset.wrapping_add(0xc);
            if index >= e.mem.i32(list + 4) {
                break;
            }
        }
    }
}

// Typed from 00ddb670
pub fn the_constructor_registers_with_the_context_and_the_destructor_undoes_it(
    e: &mut Engine,
    this: Ptr,
) {
    let at = this.addr();
    let context = e.mem.u32(at + 0x2c);
    e.mem.set_u32(at, PROCESS_VTABLE);
    e.mem.set_u32(at + 8, PROCESS_VTABLE_AT_8);
    if context != 0 {
        let mut index = 0i32;
        if e.mem.i32(context + 0x2c) > 0 {
            let mut offset = 0u32;
            loop {
                let entries = e.mem.u32(context + 0x28);
                let object = e.mem.u32(entries.wrapping_add(offset));
                typed_call!(FAMILY,0x00dd_b550, crate::havok::dispatch_ops::hkinspectprocess::hk_inspect_process_remove_top_level_object(e, this, object));
                index += 1;
                offset = offset.wrapping_add(0xc);
                if index >= e.mem.i32(context + 0x2c) {
                    break;
                }
            }
        }
        let current = e.mem.u32(at + 0x2c);
        typed_call!(FAMILY,0x00cd_1140, crate::havok::sdk::hkvisualdebugger::the_listener_removal_takes_the_function_and_its_user_word(e, Ptr::new(current), LISTENER_CALLBACK));
        let current = e.mem.u32(at + 0x2c);
        e.call(REMOVE_REFERENCE, &args![current]);
    }
    empty_array(e, at + 0x20, 8);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u32(at + 0x28, NOT_OWNED);
    e.mem.set_u32(at + 8, BASE_VTABLE_AT_8);
    e.mem.set_u32(at, BASE_VTABLE);
}

// Typed from 00ddba20
pub fn hk_inspect_process_step(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let at = this.addr();
    e.with_stack(0xc, |e, visited| {
        let list = visited.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, NOT_OWNED);
        let count = e.mem.i32(at + 0x1c);
        if count > 0 {
            let mut index = 0u32;
            loop {
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                let capacity = e.mem.u32(list + 8) & CAPACITY_MASK;
                if (capacity as i32) < 0 {
                    // Never taken: the masked capacity is not negative.
                    let doubled = capacity.wrapping_add(capacity);
                    let keep = u32::from((doubled as i32) <= 0).wrapping_sub(1);
                    typed_call!(
                        FAMILY,
                        0x00c9_08c0,
                        crate::havok::world::reserve(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(list),
                            (doubled & keep) as i32,
                            8u32 as i32
                        )
                    );
                }
                e.mem.set_u32(list + 4, 0);
                let entries = e.mem.u32(at + 0x18);
                let entry = entries.wrapping_add(index.wrapping_mul(8));
                let object = e.mem.u32(entry);
                let class = e.mem.u32(entry + 4);
                typed_call!(
                    FAMILY,
                    0x00dd_b770,
                    crate::havok::dispatch_ops::hkinspectprocess::hk_inspect_process_write_object(
                        e,
                        Ptr::<()>::new(at - 8),
                        object,
                        class,
                        list & 0xffff_ff00,
                        list
                    )
                );
                index += 1;
                if (index as i32) >= e.mem.i32(at + 0x1c) {
                    break;
                }
            }
        }
        empty_array(e, list, 8);
    });
}
