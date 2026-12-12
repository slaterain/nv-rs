use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;
const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;
const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cd0e00
pub fn hk_visual_debugger_write_step(e: &mut Engine, this: Ptr, index: u32, step: f32) {
    let clients = e.mem.u32(this.addr() + 0x10);
    let entry = clients.wrapping_add(index.wrapping_mul(8));
    let client = e.mem.u32(entry + 4);
    if !e.vcall(client + 0xc, 0x10, &args![]).bool() {
        return;
    }
    let client = e.mem.u32(entry + 4);
    let archive = e.mem.u32(client + 0x18);
    e.call(ARCHIVE_WRITE32U, &args![archive, 5u32]);
    e.call(ARCHIVE_WRITE_FLAG, &args![archive, 0u32]);
    e.call(ARCHIVE_WRITE_FLOAT32, &args![archive, x87_quiet(step)]);
    let writer = typed_call!(
        FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, Ptr::new(archive))
    );
    e.vcall(writer, 0x14, &args![]);
}

// Typed from 00cd0e60
pub fn hk_visual_debugger_delete_client(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    let entry = e.mem.u32(base + 0x10).wrapping_add(index.wrapping_mul(8));
    let client = e.mem.u32(entry + 4);
    if client != 0 {
        e.call(REMOVE_REFERENCE, &args![client]);
    }
    let first = e.mem.u32(entry);
    if first != 0 {
        e.call(REMOVE_REFERENCE, &args![first]);
    }
    let count = e.mem.u32(base + 0x14).wrapping_sub(1);
    e.mem.set_u32(base + 0x14, count);
    if count != index {
        let data = e.mem.u32(base + 0x10);
        let target = data.wrapping_add(index.wrapping_mul(8));
        let last = data.wrapping_add(count.wrapping_mul(8));
        for word in 0..2 {
            let moved = e.mem.u32(last + 4 * word);
            e.mem.set_u32(target + 4 * word, moved);
        }
    }
}

// Typed from 00cd12e0
pub fn a_name_is_added_to_the_string_array_and_assigned(
    e: &mut Engine,
    this: Ptr,
    text: u32,
) -> u32 {
    let array = this.addr() + 0x50;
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
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if entry != 0 {
        e.call(STRING_PTR_CONSTRUCT, &args![entry]);
    }
    let size = e.mem.u32(array + 4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(STRING_PTR_ASSIGN_TEXT, &args![entry, text]).u32()
}
