use super::layouts::HkStringPtr;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_STRING_WORD: u32 = 0x0126_8358;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cb0b10
pub fn assign(e: &mut Engine, eax: i32, ecx: Ptr, string_ptr: Ptr<HkStringPtr>) {
    let old = e.get(string_ptr, HkStringPtr::m_stringAndFlag);
    if old & 0xffff_fffe == ecx.addr() {
        return;
    }
    if old & 1 != 0 {
        let allocator = allocator(e);
        typed_call!(
            FAMILY,
            0x00c8_56c0,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                e,
                allocator,
                old.wrapping_sub(1)
            )
        );
    }
    if ecx.is_null() {
        let empty: u32 = e.global(EMPTY_STRING_WORD);
        e.set(string_ptr, HkStringPtr::m_stringAndFlag, empty);
        return;
    }
    let copy = if eax == -1 {
        typed_call!(
            FAMILY,
            0x00cb_0aa0,
            crate::havok::dispatch_ops::hkstringptr::str_dup(e, ecx)
        )
        .cast::<()>()
    } else {
        typed_call!(
            FAMILY,
            0x00cb_0ad0,
            crate::havok::dispatch_ops::hkstringptr::str_ndup(e, eax, ecx)
        )
        .cast::<()>()
    };
    e.set(
        string_ptr,
        HkStringPtr::m_stringAndFlag,
        copy.addr().wrapping_add(1),
    );
}
