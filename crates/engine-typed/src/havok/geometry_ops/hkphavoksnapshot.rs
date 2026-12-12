use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LIST_BASE_VTABLE: u32 = 0x0102_e388;
const LIST_VTABLE: u32 = 0x010c_93e4;
// Typed from 00cc0ae0
pub fn the_list_destructor_destroys_its_items_and_frees_an_owned_block(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, LIST_VTABLE);
    if e.mem.i32(me + 0xc) > 0 {
        let mut index = 0u32;
        loop {
            let item = e.mem.u32(e.mem.u32(me + 8) + index * 4);
            if item != 0 {
                e.vcall(item, 0, &args![1u32]);
            }
            index += 1;
            if (index as i32) >= e.mem.i32(me + 0xc) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x10);
    e.mem.set_u32(me + 0xc, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 8);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
    }
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x10, 0x8000_0000);
    e.mem.set_u32(me, LIST_BASE_VTABLE);
}
