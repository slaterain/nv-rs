use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHUNK_KIND_NORMAL: u32 = 1;
const CHUNK_KIND_STRING: u32 = 3;
// Typed from 00d06fb0
pub fn hk_statistics_collector_add_normal_chunk(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    chunk: u32,
    used_size: i32,
    allocated_size: u32,
) {
    let mut allocated_size = allocated_size;
    if used_size > 0 && allocated_size == 0 {
        allocated_size = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, chunk, used_size as u32));
    }
    e.vcall(
        this.addr(),
        0x14,
        &args![CHUNK_KIND_NORMAL, name, chunk, used_size, allocated_size],
    );
}

// Typed from 00d07030
pub fn hk_statistics_collector_add_string_ptr(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    string_ptr: u32,
) {
    let text = e.mem.u32(string_ptr) & 0xffff_fffe;
    if text == 0 {
        return;
    }
    let length = typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(text))
    ) as u32;
    let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, text, length));
    e.vcall(
        this.addr(),
        0x14,
        &args![CHUNK_KIND_STRING, name, text, length, allocated],
    );
}
