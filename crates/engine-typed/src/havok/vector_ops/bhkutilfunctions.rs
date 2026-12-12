use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INIT_THREAD: u32 = 0x00cb_b930;
const ROUTER_NAME: u32 = 0x010c_53c4;
const THREAD_SECTION: u32 = 0x0126_7e48;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}
const SCOPE_WORD: u32 = 0x2b4;
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}
// Typed from 00c80130
pub fn do_thread_setup(e: &mut Engine, slot: Ptr) {
    let old = enter_scope(e);
    let me = slot.addr();
    if e.mem.u32(me) == 0 {
        e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![THREAD_SECTION]);
        e.with_stack(0x20, |e, temporary| {
            typed_call!(
                FAMILY,
                0x00c8_5770,
                crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(e, temporary)
            );
        });
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 0x24u32]).u32();
        let mut router = 0;
        if block != 0 {
            router = typed_call!(
                FAMILY,
                0x00c8_5770,
                crate::havok::sdk::hkmemoryrouter::hk_memory_router_hk_memory_router(
                    e,
                    Ptr::new(block)
                )
            )
            .addr();
        }
        let system = typed_call!(
            FAMILY,
            0x00cb_bfc0,
            crate::havok::sdk::hkmemorysystem::hk_memory_system_get_instance(e)
        );
        e.vcall(system, 0xc, &args![router, ROUTER_NAME, 1u32]);
        e.call(INIT_THREAD, &args![router]);
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x18, allocator);
        let memory = e.vcall(allocator, 4, &args![0x5000u32]).u32();
        e.mem.set_u32(me + 4, memory);
        e.mem.set_u32(router + 4, memory);
        e.mem.set_u32(router, memory);
        e.mem.set_u32(router + 8, memory.wrapping_add(0x5000));
        e.mem.set_u32(me, router);
        e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![THREAD_SECTION]);
    }
    leave_scope(e, old);
}
