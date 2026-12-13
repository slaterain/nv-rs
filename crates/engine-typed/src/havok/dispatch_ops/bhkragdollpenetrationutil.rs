use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SYSTEM_ARRAY_VTABLE: u32 = 0x010c_7310;
const BODY_LIST_TYPE: u32 = 0x0120_43f8;
fn cast_collision_object(e: &mut Engine, object: u32, to: u32) -> u32 {
    e.call(DYNAMIC_CAST, &args![object, to]).u32()
}
fn push_resize(e: &mut Engine, list: u32, value: u32) {
    let size = e.mem.u32(list + 8);
    let capacity = e.mem.u32(list + 0xc);
    if size == capacity {
        if capacity == 0 {
            let data = e.vcall(list, 4, &args![4u32]).u32();
            e.mem.set_u32(list + 8, size + 1);
            e.mem.set_u32(list + 4, data);
            e.mem.set_u32(list + 0xc, 4);
            e.mem.set_u32(data, value);
            return;
        }
        let new_capacity = if capacity > 0x400 {
            capacity + 0x400
        } else {
            capacity * 2
        };
        e.call(SIMPLE_ARRAY_RESIZE, &args![list, new_capacity, size]);
        e.mem.set_u32(list + 0xc, new_capacity);
    }
    let size = e.mem.u32(list + 8) + 1;
    e.mem.set_u32(list + 8, size);
    let data = e.mem.u32(list + 4);
    e.mem.set_u32(data + 4 * (size - 1), value);
}
const DYNAMIC_CAST: u32 = 0x0065_3290;
const SIMPLE_ARRAY_RESIZE: u32 = 0x0042_fc00;
const LISTED_ITEM_RTTI: u32 = 0x0126_818c;
const PROPERTY_CAST_TYPE: u32 = 0x0126_817c;
const PROPERTY_KEY: u32 = 0x0126_7b70;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn hk_array_push(e: &mut Engine, array: u32, value: u32) {
    let heap = allocator(e);
    let size = e.mem.i32(array + 4);
    if size as u32 == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(heap), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + 4 * size, value);
    e.mem.set_u32(array + 4, size + 1);
}
// Typed from 00ca0d40
pub fn the_array_destructor_frees_the_buffer_through_the_static_slot(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SYSTEM_ARRAY_VTABLE);
    let buffer = e.mem.u32(this.addr() + 4);
    if buffer != 0 {
        let free = e.mem.u32(SYSTEM_ARRAY_VTABLE + 8);
        e.call(free, &args![this, buffer]);
        e.mem.set_u32(this.addr() + 4, 0);
        e.mem.set_u32(this.addr() + 0xc, 0);
        e.mem.set_u32(this.addr() + 8, 0);
    }
}

// Typed from 00ca0f00
pub fn collecting_visits_the_children_and_grows_a_full_list(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    list: u32,
) {
    visit_collecting_visits_the_children_and_grows_a_full_list(e, this, node, list)
}

#[allow(clippy::only_used_in_recursion)] // Forward the complete argument list to child calls.
fn visit_collecting_visits_the_children_and_grows_a_full_list(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    list: u32,
) {
    if node == 0 {
        return;
    }
    let owner = e.mem.u32(node + 0x1c);
    if owner != 0 {
        let casted = cast_collision_object(e, owner, BODY_LIST_TYPE);
        if casted != 0 {
            let holder = e.mem.u32(casted + 0x10);
            if holder != 0 {
                let bodies = e.mem.u32(holder + 8);
                if bodies != 0 {
                    let mut all_kind_b = true;
                    let mut index = 0;
                    while index < u32::from(e.mem.u16(bodies + 0xb0)) && all_kind_b {
                        let item = e.mem.u32(e.mem.u32(bodies + 0xac) + 0x30 * index);
                        let object = e.mem.u32(item + 0xc);
                        all_kind_b = e.vcall(object, 0x20, &args![]).u32() == 0xb;
                        index += 1;
                    }
                    let mut other_kind = false;
                    let mut index = 0;
                    while (index as i32) < e.mem.i32(bodies + 0xb8) && !other_kind {
                        let item = e.mem.u32(e.mem.u32(bodies + 0xb4) + 4 * index);
                        let object = e.mem.u32(item + 0xc);
                        other_kind = e.vcall(object, 0x20, &args![]).u32() != 0xb;
                        index += 1;
                    }
                    if all_kind_b && other_kind {
                        push_resize(e, list, node);
                    }
                }
            }
        }
    }
    let as_node = e.vcall(node, 0xc, &args![]).u32();
    if as_node != 0 {
        let mut index = 0;
        if u32::from(e.mem.u16(as_node + 0xa6)) > 0 {
            loop {
                let children = e.mem.u32(as_node + 0xa0);
                let child = e.mem.u32(children + 4 * index);
                visit_collecting_visits_the_children_and_grows_a_full_list(e, this, child, list);
                index += 1;
                if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                    break;
                }
            }
        }
    }
}

// Typed from 00ca11e0
pub fn gathering_collects_the_items_and_the_body(
    e: &mut Engine,
    _this: Ptr,
    body: u32,
    list_a: u32,
    list_b: u32,
) {
    if body == 0 {
        return;
    }
    let hk_object = e.mem.u32(body + 8);
    let property = e.with_stack(8, |e, out| {
        typed_call!(
            FAMILY,
            0x00c8_5ef0,
            crate::havok::bodies::world_object_property(e, out, hk_object, PROPERTY_KEY)
        );
        e.mem.u32(out.addr())
    });
    let property_cast = if property == 0 {
        0
    } else {
        cast_collision_object(e, property, PROPERTY_CAST_TYPE)
    };
    e.with_stack(12, |e, local| {
        let local = local.addr();
        // The local hkArray: data, size, capacity-and-flags (not owned, empty).
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        let mut cursor = body + 0x14;
        let mut blocked = false;
        while cursor != 0 && !blocked {
            let item = e.mem.u32(cursor);
            if item == 0 {
                break;
            }
            let mut rtti = e.vcall(item, 8, &args![]).u32();
            let mut listed = false;
            while rtti != 0 {
                if rtti == LISTED_ITEM_RTTI {
                    listed = true;
                    break;
                }
                rtti = e.mem.u32(rtti + 4);
            }
            if listed {
                let first = e.mem.u32(item + 8);
                let owner = if first != 0 {
                    e.mem.u32(first + 0xc)
                } else {
                    let second = e.mem.u32(item + 0xc);
                    if second != 0 {
                        e.mem.u32(second)
                    } else {
                        0
                    }
                };
                if e.vcall(owner, 0x20, &args![]).u32() == 0xc {
                    blocked = true;
                } else {
                    let value = e.mem.u32(item + 8);
                    hk_array_push(e, local, value);
                }
            }
            cursor = e.mem.u32(cursor + 4);
        }
        let collected = e.mem.i32(local + 4);
        if (property_cast == 0 || collected > 0) && !blocked {
            let own = e.mem.u32(body + 8);
            hk_array_push(e, list_a, own);
            let mut index = 0;
            while index < e.mem.i32(local + 4) {
                let value = e.mem.u32(e.mem.u32(local) + 4 * index as u32);
                hk_array_push(e, list_b, value);
                index += 1;
            }
        }
        let heap = allocator(e);
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if capacity & 0x8000_0000 == 0 {
            let data = e.mem.u32(local);
            e.vcall(heap, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
        }
    });
}

// Typed from 00ca1fb0
pub fn emptying_the_penetration_array_destroys_items_and_frees_owned_buffers(
    e: &mut Engine,
    this: Ptr,
) {
    let heap = allocator(e);
    let array = this.addr();
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    if size > 0 {
        for item in 0..size as u32 {
            typed_call!(
                FAMILY,
                0x00d1_fa10,
                crate::havok::registry::object_empty_callback_ov12(e, Ptr::new(data + 0x30 * item))
            );
        }
    }
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(heap, 0x10, &args![data, (capacity & 0x3fff_ffff) * 0x30]);
    }
    e.mem.set_u32(array + 8, 0x8000_0000);
    e.mem.set_u32(array, 0);
}
