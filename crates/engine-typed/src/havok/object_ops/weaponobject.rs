use super::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLEND_CLONE: u32 = 0x00c8_1580;
const BLEND_CONSTRUCT: u32 = 0x00c8_1600;
const WEAPON_VTABLE: u32 = 0x010c_5c1c;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
const GATHER_RIGID_BODIES: u32 = 0x00c8_0930;
const PROPERTY_KEY: u32 = 0x0126_7b70;
// Typed from 00c88760
pub fn weapon_object_create_clone(e: &mut Engine, this: u32, source: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let block = e.call(HEAP_ALLOCATE, &args![0x2cu32]).u32();
    if block != 0 {
        e.call(BLEND_CONSTRUCT, &args![block]);
        e.mem.set_u32(block, WEAPON_VTABLE);
    }
    e.call(BLEND_CLONE, &args![this, block, source]);
    e.mem.set_u32(word, saved);
    block
}

// Typed from 00c891c0
pub fn weapon_object_update_child_rb3d(e: &mut Engine, this: u32) {
    let node = e.mem.u32(this + 8);
    if node == 0 {
        return;
    }
    let collision = e.call(FIND_NEXT_COLLISION_OBJECT, &args![node]).u32();
    let body = if collision != 0 {
        e.mem.u32(collision + 0x10)
    } else {
        0
    };
    e.with_stack(0x20, |e, block| {
        let array = block.addr() + 8;
        let output = block.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        e.call(GATHER_RIGID_BODIES, &args![node, array]);
        let mut index = 0u32;
        if (e.mem.u32(array + 4) as i32) > 0 && body != 0 {
            let mut data = e.mem.u32(array);
            loop {
                if body == 0 {
                    break;
                }
                let own = e.mem.u32(body + 8);
                let object = e.mem.u32(data + 4 * index);
                if object != own && e.mem.u32(object + 8) == 0 {
                    let holder = typed_call!(
                        FAMILY,
                        0x00c8_5ef0,
                        crate::havok::bodies::world_object_property(
                            e,
                            Ptr::new(output),
                            object,
                            PROPERTY_KEY
                        )
                    )
                    .addr();
                    let target = e.mem.u32(holder);
                    let flags_owner = e.mem.u32(target + 8);
                    let flags = e.mem.u32(flags_owner + 0x30);
                    e.mem.set_u32(flags_owner + 0x30, flags | 1);
                    data = e.mem.u32(array);
                }
                index += 1;
                if (index as i32) >= (e.mem.u32(array + 4) as i32) {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(array + 4, 0);
        let capacity = e.mem.u32(array + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
        }
    });
}
