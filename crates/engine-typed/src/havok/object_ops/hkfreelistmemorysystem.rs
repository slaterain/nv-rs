use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const THREAD_MEMORY_RELEASE_CACHED: u32 = 0x00d2_c7a0;
const THREAD_MEMORY_VTABLE: u32 = 0x010c_acd0;
const SUB_OBJECT_1C: u32 = 0x1c;
const FRAME_INFO: u32 = 0xb00;
const MEMORY_ROUTER: u32 = 0xb0c;
const ROUTER_NAME_WORD: u32 = 0x0109_4d90;
const SOLVER_ALLOCATOR: u32 = 0xb30;
const CRITICAL_SECTION_B: u32 = 0x336c;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const THREAD_MEMORIES: u32 = 0xc6c;
const THREAD_MEMORY_COUNT: u32 = 32;
const THREAD_MEMORY_SETTER: u32 = 0x00d2_c3a0;
const THREAD_MEMORY_SIZE: u32 = 0x138;
const CRITICAL_SECTION_A: u32 = 0xad0;
const SUB_OBJECT_8: u32 = 0x08;
const SYSTEM_ALLOCATOR_GLOBAL: u32 = 0x0126_86cc;
const VTABLE: u32 = 0x010c_ad74;
const VTABLE_AT_0AB8: u32 = 0x010c_ad3c;
// Typed from 00cd06a0
pub fn hk_thread_memory_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), THREAD_MEMORY_VTABLE);
    e.call(THREAD_MEMORY_RELEASE_CACHED, &args![this]);
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, this)
    );
    this
}

// Typed from 00cd06d0
pub fn hk_free_list_memory_system_walk_memory(
    e: &mut Engine,
    this: Ptr,
    callback: u32,
    user: u32,
) -> u32 {
    e.vcall(this.addr() + SUB_OBJECT_1C, 0x5c, &args![callback, user])
        .u32()
}

// Typed from 00cd0740
pub fn hk_free_list_memory_system_main_init(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
    flags: u32,
) -> u32 {
    let base = this.addr();
    let first = e.mem.u32(info.addr());
    e.mem.set_u32(base + FRAME_INFO, first);
    let second = e.mem.u32(info.addr() + 4);
    e.mem.set_u32(base + FRAME_INFO + 4, second);
    if flags & 1 != 0 {
        e.vcall(
            base,
            0xc,
            &args![base + MEMORY_ROUTER, ROUTER_NAME_WORD, flags],
        );
    }
    if flags & 2 != 0 {
        let size = e.mem.u32(info.addr() + 4);
        if size != 0 {
            let allocator = e.mem.u32(base + 4);
            let buffer = e.vcall(allocator, 4, &args![size]).u32();
            typed_call!(
                FAMILY,
                0x00d5_e960,
                crate::havok::object_ops::hksolverallocator::hk_solver_allocator_set_buffer(
                    e,
                    Ptr::new(base + SOLVER_ALLOCATOR),
                    buffer,
                    size
                )
            );
        }
    }
    base + MEMORY_ROUTER
}

// Typed from 00cd07b0
pub fn hk_free_list_memory_system_main_quit(e: &mut Engine, this: Ptr, flags: u32) {
    let base = this.addr();
    if flags & 2 != 0 {
        let size = e
            .mem
            .u32(base + SOLVER_ALLOCATOR + 8)
            .wrapping_sub(e.mem.u32(base + SOLVER_ALLOCATOR + 4));
        if size != 0 {
            let allocator = e.mem.u32(base + 4);
            let buffer = e.mem.u32(base + SOLVER_ALLOCATOR + 4);
            e.vcall(allocator, 8, &args![buffer, size]);
            typed_call!(
                FAMILY,
                0x00d5_e960,
                crate::havok::object_ops::hksolverallocator::hk_solver_allocator_set_buffer(
                    e,
                    Ptr::new(base + SOLVER_ALLOCATOR),
                    0u32,
                    0u32
                )
            );
        }
    }
    if flags & 1 != 0 {
        e.vcall(base, 0x10, &args![base + MEMORY_ROUTER, flags]);
        e.vcall(base + SUB_OBJECT_1C, 0x40, &args![]);
    }
    e.mem.set_u32(base + 4, 0);
}

// Typed from 00cd0830
pub fn hk_free_list_memory_system_thread_init(
    e: &mut Engine,
    this: Ptr,
    router: u32,
    name: u32,
    flags: u32,
) {
    let base = this.addr();
    let mut index = 0u32;
    if flags & 1 != 0 {
        e.call(ENTER_CRITICAL_SECTION, &args![base + CRITICAL_SECTION_B]);
        let mut flag = base + THREAD_MEMORIES + 0x12c;
        while e.mem.u8(flag) != 0 {
            index += 1;
            flag += THREAD_MEMORY_SIZE;
            if index >= THREAD_MEMORY_COUNT {
                break;
            }
        }
        if index < THREAD_MEMORY_COUNT {
            e.mem.set_u8(flag, 1);
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![base + CRITICAL_SECTION_B]);
        let record = base + THREAD_MEMORIES + index * THREAD_MEMORY_SIZE;
        e.mem.set_u32(record + 0x128, name);
        let word = e.mem.u32(base + 0xb08);
        e.call(THREAD_MEMORY_SETTER, &args![record, word, 8u32]);
        e.mem.set_u32(router + 0xc, 0);
        e.mem.set_u32(router + 0x10, record);
        e.mem.set_u32(router + 0x1c, word);
        let allocator = e.mem.u32(base + 4);
        e.mem.set_u32(router + 0x14, allocator);
        e.mem.set_u32(router + 0x18, 0);
        e.mem.set_u32(router + 0x20, index);
        e.mem.set_u32(router + 4, 0);
        e.mem.set_u32(router, 0);
        e.mem.set_u32(router + 8, 0);
    }
    if flags & 2 != 0 {
        let record_index = e.mem.u32(router + 0x20);
        let size = e.mem.u32(base + 0xb00);
        let record = base + THREAD_MEMORIES + record_index.wrapping_mul(THREAD_MEMORY_SIZE);
        if size != 0 {
            let buffer = e.vcall(base + SUB_OBJECT_1C, 4, &args![size]).u32();
            e.mem.set_u32(router + 4, buffer);
            e.mem.set_u32(router, buffer);
            e.mem.set_u32(router + 8, buffer.wrapping_add(size));
            e.mem.set_u32(record + 0x130, size);
            e.mem.set_u32(record + 0x134, router);
        }
        e.mem.set_u32(router + 0xc, record);
        e.mem.set_u32(router + 0x18, base + SOLVER_ALLOCATOR);
    }
}

// Typed from 00cd0940
pub fn hk_free_list_memory_system_thread_quit(e: &mut Engine, this: Ptr, router: u32, flags: u32) {
    let base = this.addr();
    let record = e
        .mem
        .u32(router + 0x20)
        .wrapping_mul(THREAD_MEMORY_SIZE)
        .wrapping_add(base)
        .wrapping_add(THREAD_MEMORIES);
    if flags & 2 != 0 {
        if e.mem.u32(record + 0x130) != 0 {
            let start = e.mem.u32(router + 4);
            let size = e.mem.u32(router + 8).wrapping_sub(start);
            if size != 0 {
                e.vcall(base + SUB_OBJECT_1C, 8, &args![start, size]);
                e.mem.set_u32(router + 4, 0);
                e.mem.set_u32(router, 0);
                e.mem.set_u32(router + 8, 0);
            }
        }
        e.vcall(record, 0x34, &args![]);
        e.mem.set_u32(router + 0xc, 0);
        e.mem.set_u32(router + 0x18, 0);
    }
    if flags & 1 != 0 {
        e.vcall(record, 0x34, &args![]);
        e.mem.set_u32(record + 0x128, 0);
        e.mem.set_u8(record + 0x12c, 0);
        typed_call!(
            FAMILY,
            0x00d2_cab0,
            crate::havok::object_ops::hkmemutil::hk_mem_util_mem_set(
                e,
                Ptr::new(router),
                0u32 as i32,
                0x24u32
            )
        );
    }
}

// Typed from 00cd0a60
pub fn hk_free_list_memory_system_hk_free_list_memory_system(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + 4, 0);
    typed_call!(
        FAMILY,
        0x00d6_0500,
        crate::havok::scalar::initialize_pair(e, Ptr::new(base + SUB_OBJECT_8), 0u32, 0u32)
    );
    e.call(
        0x00d6_0270,
        &args![base + SUB_OBJECT_1C, base + SUB_OBJECT_8],
    );
    e.mem.set_u32(base + 0xab8, VTABLE_AT_0AB8);
    e.mem.set_u32(base + 0xac0, 0);
    e.mem.set_u32(base + 0xac4, 0);
    e.mem.set_u32(base + 0xac8, 0x8000_0000);
    e.mem.set_u32(base + 0xacc, 0);
    e.call(0x00cf_6da0, &args![base + CRITICAL_SECTION_A, 0u32]);
    e.call(0x00cb_bfa0, &args![base + FRAME_INFO]);
    typed_call!(
        FAMILY,
        0x00c8_5770,
        crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(
            e,
            Ptr::new(base + MEMORY_ROUTER)
        )
    );
    typed_call!(
        FAMILY,
        0x00d5_e900,
        crate::havok::object_ops::hksolverallocator::hk_solver_allocator_hk_solver_allocator(
            e,
            Ptr::new(base + SOLVER_ALLOCATOR)
        )
    );
    for index in 0..THREAD_MEMORY_COUNT {
        let record = base + THREAD_MEMORIES + index * THREAD_MEMORY_SIZE;
        e.call(0x00d2_c720, &args![record]);
        e.mem.set_u32(record + 0x128, 0);
        e.mem.set_u8(record + 0x12c, 0);
        e.mem.set_u32(record + 0x130, 0);
    }
    e.call(0x00cf_6da0, &args![base + CRITICAL_SECTION_B, 0u32]);
    e.set_global(SYSTEM_ALLOCATOR_GLOBAL, base + SUB_OBJECT_1C);
    e.mem.set_u32(base + 0xb08, base + SUB_OBJECT_1C);
    this
}
