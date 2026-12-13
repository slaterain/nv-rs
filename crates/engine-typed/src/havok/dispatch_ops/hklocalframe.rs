use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
const VTABLE_DURING_DESTRUCTION: u32 = 0x010d_461c;
// Typed from 00df66a0
pub fn the_world_transform_multiplies_the_parents_by_the_local_one(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    visit_the_world_transform_multiplies_the_parents_by_the_local_one(e, this, out)
}

fn visit_the_world_transform_multiplies_the_parents_by_the_local_one(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    let parent = e.vcall(this.addr(), 0x20, &args![]).u32();
    if parent != 0 {
        e.with_stack(0x80, |e, buffers| {
            let local = buffers.addr();
            let parents = buffers.addr() + 0x40;
            let parent = e.vcall(this.addr(), 0x20, &args![]).u32();
            visit_the_world_transform_multiplies_the_parents_by_the_local_one(
                e,
                Ptr::new(parent),
                Ptr::new(parents),
            );
            e.vcall(this.addr(), 0xc, &args![local]);
            typed_call!(
                FAMILY,
                0x00cb_2240,
                crate::havok::maths::set_mul(e, out, Ptr::new(parents), Ptr::new(local))
            );
        });
    } else {
        e.vcall(this.addr(), 0xc, &args![out]);
    }
}

// Typed from 00df67d0
pub fn the_destructor_body_releases_the_children_group_and_storage(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.i32(base + 0x54);
    e.mem.set_u32(base, VTABLE_DURING_DESTRUCTION);
    let mut index = 0i32;
    if count > 0 {
        loop {
            let children = e.mem.u32(base + 0x50);
            let child = e
                .mem
                .u32(children.wrapping_add((index as u32).wrapping_mul(4)));
            e.call(REMOVE_REFERENCE, &args![child]);
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    let group = e.mem.u32(base + 0x60);
    if group != 0 {
        e.call(REMOVE_REFERENCE, &args![group]);
    }
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x64]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x58);
    e.mem.set_u32(base + 0x54, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x50);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(base + 0x50, 0);
    e.mem.set_u32(base + 0x58, 0x8000_0000);
    e.mem.set_u32(base, BASE_VTABLE);
}
