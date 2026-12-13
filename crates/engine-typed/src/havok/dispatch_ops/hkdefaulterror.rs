use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FORMAT_INTO: u32 = 0x00cb_0f60;
const FORMAT_LOCATED: u32 = 0x010c_e5b0;
const FORMAT_TEXT: u32 = 0x010c_e5cc;
const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
const STACK_TRACER: u32 = 0x0126_9a84;
const STACK_TRACER_CREATE: u32 = 0x00da_2bc0;
const TRACE_HEADER: u32 = 0x010c_e59c;
const MAP_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_DESTRUCT: u32 = 0x00a2_9680;
// Typed from 00d2b3e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_default_error_show_message(
    e: &mut Engine,
    this: Ptr,
    label: u32,
    id: u32,
    text: u32,
    file: u32,
    line: u32,
    trace: u8,
) {
    let handler = this.addr();
    e.with_stack(0x800, |e, buffer| {
        let buffer = buffer.addr();
        if id == 0 && file == 0 {
            e.call(FORMAT_INTO, &args![buffer, 0x800u32, FORMAT_TEXT, text]);
        } else {
            e.call(
                FORMAT_INTO,
                &args![
                    buffer,
                    0x800u32,
                    FORMAT_LOCATED,
                    file,
                    line,
                    id,
                    label,
                    text
                ],
            );
        }
        let callback = e.mem.u32(handler + 0x20);
        let user = e.mem.u32(handler + 0x24);
        e.mem.set_u8(buffer + 0x7ff, 0);
        e.call(callback, &args![buffer, user]);
    });
    if trace == 0 {
        return;
    }
    if e.global::<u32>(STACK_TRACER) == 0 {
        let created = e.call(STACK_TRACER_CREATE, &args![]).u32();
        let current = e.global::<u32>(STACK_TRACER);
        if current != 0 {
            e.call(REMOVE_REFERENCE, &args![current]);
        }
        e.set_global(STACK_TRACER, created);
    }
    e.with_stack(0x50, |e, frames| {
        // 00d2b4a1: `00da2b20` (RET 8) is called with ECX = the tracer (01269a84, loaded at
        // 00d2b471 or set at 00d2b492).
        let tracer = e.global::<u32>(STACK_TRACER);
        let count = typed_call!(FAMILY,0x00da_2b20, crate::havok::registry::hk_stack_tracer_get_stack_trace(e, Ptr::new(tracer), frames.addr(), 0x14u32)) as i32;
        if count > 2 {
            let callback = e.mem.u32(handler + 0x20);
            let user = e.mem.u32(handler + 0x24);
            e.call(callback, &args![TRACE_HEADER, user]);
            let callback = e.mem.u32(handler + 0x20);
            let user = e.mem.u32(handler + 0x24);
            let tracer = e.global::<u32>(STACK_TRACER);
            typed_call!(FAMILY,0x00da_2990, crate::havok::dispatch_ops::hkleakdetectallocator::prints_a_line_per_address_until_win_main(e, Ptr::new(tracer), Ptr::new(frames.addr() + 8), count - 2, callback, user));
        }
    });
}

// Typed from 00d2b6b0
pub fn hk_default_error_destruct(e: &mut Engine, this: Ptr) {
    let handler = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(handler + 0x1c);
    e.mem.set_u32(handler + 0x18, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        let data = e.mem.u32(handler + 0x14);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(handler + 0x14, 0);
    e.mem.set_u32(handler + 0x1c, 0x8000_0000);
    let map = handler + 8;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_DEALLOCATE, &args![map, allocator]);
    e.call(MAP_DESTRUCT, &args![map]);
    e.mem.set_u32(handler, 0x0102_e388);
}
