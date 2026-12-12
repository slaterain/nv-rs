use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESS_REGISTRY: u32 = 0x0126_9cd0;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d60e20
pub fn removes_the_process_by_swapping_in_the_last(e: &mut Engine, this: u32, id: u32) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x00d6_0d40,
        crate::havok::dispatch_ops::hkserverprocesshandler::finds_the_index_of_a_process_by_id(
            e,
            this.wrapping_sub(8),
            id
        )
    );
    if index < 0 {
        return 0;
    }
    let data = e.mem.u32(this + 0x30);
    let slot = (index as u32).wrapping_mul(4);
    let process = e.mem.u32(slot.wrapping_add(data));
    let count = e.mem.u32(this + 0x34).wrapping_sub(1);
    e.mem.set_u32(this + 0x34, count);
    if count != index as u32 {
        let data = e.mem.u32(this + 0x30);
        let last = e.mem.u32(data.wrapping_add(count.wrapping_mul(4)));
        e.mem.set_u32(data.wrapping_add(slot), last);
    }
    typed_call!(
        FAMILY,
        0x00dd_95b0,
        crate::havok::sdk::support_99_every_byte_is_added_in_order::every_byte_is_added_in_order(
            e,
            this + 0x1c,
            process
        )
    );
    if process != 0 {
        e.vcall(process, 0, &args![1u32]);
    }
    0
}

// Typed from 00d60e80
pub fn adds_a_new_process_and_registers_it(e: &mut Engine, this: u32, id: u32) -> u32 {
    if typed_call!(
        FAMILY,
        0x00d6_0d40,
        crate::havok::dispatch_ops::hkserverprocesshandler::finds_the_index_of_a_process_by_id(
            e,
            this.wrapping_sub(8),
            id
        )
    ) >= 0
    {
        return 0;
    }
    let registry = e.mem.u32(PROCESS_REGISTRY);
    let process = typed_call!(FAMILY,0x00dd_92f0, crate::havok::dispatch_ops::support_99_the_archive_destructor_releases_its_reader::the_function_of_an_entry_is_called_with_the_argument(e, registry, id, this + 0x3c));
    if process == 0 {
        return 1;
    }
    let input = e.mem.u32(this + 0xc);
    // `-(this - 8 != 0) & this`: `this` unless the whole object's address is 0.
    let handler = if this.wrapping_sub(8) != 0 { this } else { 0 };
    e.mem.set_u32(process + 8, input);
    let output = e.mem.u32(this + 0x10);
    e.mem.set_u32(process + 0xc, output);
    e.mem.set_u32(process + 0x14, handler);
    let third = e.mem.u32(this + 0x14);
    e.mem.set_u32(process + 0x10, third);
    e.vcall(process, 0x14, &args![]);
    let array = this + 0x30;
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), process);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    typed_call!(FAMILY,0x00dd_9600, crate::havok::sdk::support_99_every_byte_is_added_in_order::the_allocator_form_passes_the_allocator_and_the_source(e, this + 0x1c, process));
    0
}
