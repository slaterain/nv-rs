use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLOCK_SERVER_VTABLE: u32 = 0x010c_ad0c;
const CRITICAL_SECTION_B: u32 = 0x336c;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const FREE_LIST_ALLOCATOR_DESTRUCTOR: u32 = 0x00d5_ffd0;
const SOLVER_ALLOCATOR: u32 = 0xb30;
const SOLVER_ALLOCATOR_DESTRUCTOR: u32 = 0x00d5_e940;
const SUB_OBJECT_1C: u32 = 0x1c;
const SUB_OBJECT_8: u32 = 0x08;
const SYSTEM_ALLOCATOR_GLOBAL: u32 = 0x0126_86cc;
const THREAD_MEMORY_RELEASE_CACHED: u32 = 0x00d2_c7a0;
const THREAD_MEMORY_SIZE: u32 = 0x138;
const THREAD_MEMORY_VTABLE: u32 = 0x010c_acd0;
const VTABLE: u32 = 0x010c_ad74;
const ARRAY_CAPACITY_MASK: u32 = 0x3fff_ffff;
const ARRAY_NOT_OWNED: u32 = 0x8000_0000;
// Typed from 00cd09d0
pub fn hk_free_list_memory_system_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.set_global(SYSTEM_ALLOCATOR_GLOBAL, 0u32);
    e.call(DELETE_CRITICAL_SECTION, &args![base + CRITICAL_SECTION_B]);
    let mut record = base + CRITICAL_SECTION_B;
    let mut remaining = 0x1fi32;
    loop {
        record = record.wrapping_sub(THREAD_MEMORY_SIZE);
        e.mem.set_u32(record, THREAD_MEMORY_VTABLE);
        e.call(THREAD_MEMORY_RELEASE_CACHED, &args![record]);
        typed_call!(
            FAMILY,
            0x00cb_f1a0,
            crate::havok::fields::object_reset_word(e, Ptr::new(record))
        );
        remaining -= 1;
        if remaining < 0 {
            break;
        }
    }
    e.call(SOLVER_ALLOCATOR_DESTRUCTOR, &args![base + SOLVER_ALLOCATOR]);
    e.call(DELETE_CRITICAL_SECTION, &args![base + 0xab8 + 0x18]);
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, Ptr::new(base + 0xab8))
    );
    e.call(FREE_LIST_ALLOCATOR_DESTRUCTOR, &args![base + SUB_OBJECT_1C]);
    e.mem.set_u32(base + SUB_OBJECT_8, BLOCK_SERVER_VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_bfe0,
        crate::havok::fields::hk_memory_system_destructor(e, Ptr::new(base))
    );
}

// Typed from 00cd0c80
pub fn hk_memory_system_print_statistics_input_destructor(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    for array in [at + 0x10, at + 4] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x14);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & ARRAY_CAPACITY_MASK).wrapping_mul(4);
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, ARRAY_NOT_OWNED);
    }
}
