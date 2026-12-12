use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_CAPACITY_MASK: u32 = 0x3fff_ffff;
const ARRAY_NOT_OWNED: u32 = 0x8000_0000;
const MEMORY_SYSTEM_PRINT: u32 = 0x00cb_c220;
const STATISTICS_TEXT_FIRST: u32 = 0x010c_ade0;
const STATISTICS_TEXT_SECOND: u32 = 0x010c_adb4;
const SUB_OBJECT_1C: u32 = 0x1c;
const THREAD_MEMORIES: u32 = 0xc6c;
const THREAD_MEMORY_COUNT: u32 = 32;
const THREAD_MEMORY_SIZE: u32 = 0x138;
// Typed from 00cd0b30
pub fn hk_free_list_memory_system_print_statistics(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(STATISTICS_TEXT_FIRST)
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(STATISTICS_TEXT_SECOND)
        )
    );
    e.with_stack(0x24, |e, input| {
        let at = input.addr();
        e.mem.set_u32(at + 0xc, ARRAY_NOT_OWNED);
        e.mem.set_u32(at + 0x18, ARRAY_NOT_OWNED);
        for offset in [0x4, 0x8, 0x10, 0x14, 0x1c, 0x20] {
            e.mem.set_u32(at + offset, 0);
        }
        let limit = e.vcall(base + SUB_OBJECT_1C, 0x50, &args![]).u32();
        e.mem.set_u32(at + 0x20, limit);
        let word = e.mem.u32(base + 0xb08);
        e.mem.set_u32(at, word);
        for index in 0..THREAD_MEMORY_COUNT {
            let record = base + THREAD_MEMORIES + index * THREAD_MEMORY_SIZE;
            if e.mem.u8(record + 0x12c) == 0 {
                continue;
            }
            for (array, value) in [(at + 4, record), (at + 0x10, e.mem.u32(record + 0x134))] {
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                let capacity = e.mem.u32(array + 8) & ARRAY_CAPACITY_MASK;
                if e.mem.u32(array + 4) == capacity {
                    let allocator = e.mem.u32(router + 0x14);
                    typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32));
                }
                let data = e.mem.u32(array);
                let size = e.mem.u32(array + 4);
                e.mem
                    .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
                e.mem.set_u32(array + 4, size.wrapping_add(1));
            }
        }
        // 00cd0c37: `00cbc220` is stdcall (RET 8) and does not read the ECX (this) the
        // caller sets.
        e.call(MEMORY_SYSTEM_PRINT, &args![stream, input]);
        typed_call!(FAMILY,0x00cd_0c80, crate::havok::dispatch_ops::hkfreelistmemorysystem::hk_memory_system_print_statistics_input_destructor(e, input));
    });
}

// Typed from 00cd0c70
pub fn hk_free_list_memory_system_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cd_09d0,
        crate::havok::dispatch_ops::hkfreelistmemorysystem::hk_free_list_memory_system_destructor(
            e, this
        )
    );
    this
}
