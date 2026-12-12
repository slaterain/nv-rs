use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NULL_TEXT: u32 = 0x010c_9308;
const ARRAY_WRITER_VTABLE: u32 = 0x010c_9368;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00cc0080
pub fn writes_the_text_or_the_null_marker(e: &mut Engine, stream: Ptr, text: Ptr) -> u32 {
    if text.addr() != 0 {
        let length = typed_call!(
            FAMILY,
            0x00cb_10d0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, text)
        ) as u32;
        e.vcall(stream.addr(), 0x10, &args![text, length]).u32()
    } else {
        e.vcall(stream.addr(), 0x10, &args![NULL_TEXT, 6u32]).u32()
    }
}

// Typed from 00cc01a0
pub fn hk_ostream_shl_ov2(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    let writer = e.mem.u32(this.addr() + 8);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), u32::from(value));
        e.vcall(writer, 0x10, &args![slot, 1u32]);
    });
    this
}

// Typed from 00cc06f0
pub fn hk_array_stream_writer_constructor(e: &mut Engine, this: Ptr, array: Ptr, flag: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), ARRAY_WRITER_VTABLE);
    e.mem.set_u32(this.addr() + 8, array.addr());
    let size = e.mem.u32(array.addr() + 4);
    e.mem.set_u32(this.addr() + 0xc, size);
    e.mem.set_u32(this.addr() + 0x10, flag);
    let wanted = e.mem.u32(array.addr() + 4).wrapping_add(1) as i32;
    let heap = allocator(e);
    let capacity = (e.mem.u32(array.addr() + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(heap), array, new_capacity, 1u32 as i32)
        );
    }
    let held = e.mem.u32(this.addr() + 8);
    let end = e.mem.u32(held).wrapping_add(e.mem.u32(held + 4));
    e.mem.set_u8(end, 0);
    this
}

// Typed from 00cc0780
pub fn hk_array_stream_writer_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_WRITER_VTABLE);
    if e.mem.u32(this.addr() + 0x10) == 0 {
        let record = e.mem.u32(this.addr() + 8);
        if record != 0 {
            let heap = allocator(e);
            let capacity = e.mem.u32(record + 8);
            e.mem.set_u32(record + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(record);
                e.vcall(heap, 0x10, &args![data, capacity & 0x3fff_ffff]);
            }
            e.mem.set_u32(record, 0);
            e.mem.set_u32(record + 8, 0x8000_0000);
            let heap = allocator(e);
            e.vcall(heap, 8, &args![record, 0xcu32]);
        }
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
