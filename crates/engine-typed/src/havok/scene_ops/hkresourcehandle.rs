use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const RESOURCE_MAP_VTABLE: u32 = 0x010e_b19c;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const EMPTY_NAME: u32 = 0x010e_b1a4;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
fn grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn push_pointer(e: &mut Engine, array: u32, value: u32) {
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    e.mem.set_u32(slot, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn index_of_pointer(e: &Engine, data: u32, count: i32, item: u32) -> i32 {
    for index in 0..count.max(0) {
        if e.mem.u32(data.wrapping_add(4 * index as u32)) == item {
            return index;
        }
    }
    -1
}
fn shift_down(e: &mut Engine, data: u32, index: i32, size: i32) {
    let bytes = size.wrapping_sub(index).wrapping_mul(4);
    let mut slot = data.wrapping_add((index as u32).wrapping_mul(4));
    if bytes > 0 {
        let mut steps = (((bytes - 1) as u32) >> 2) + 1;
        while steps != 0 {
            let next = e.mem.u32(slot.wrapping_add(4));
            e.mem.set_u32(slot, next);
            slot = slot.wrapping_add(4);
            steps -= 1;
        }
    }
}
const LOGGER_GLOBAL: u32 = 0x0126_8360;
const RESOURCE_FILE_NAME: u32 = 0x010e_b1c4;
const TEXT_CANNOT_PARENT: u32 = 0x010e_b23c;
const TEXT_CIRCULAR: u32 = 0x010e_b254;
const TEXT_PARENT_TO: u32 = 0x010e_b24c;
fn free_storage(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element_size: u32) {
    if (capacity as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
}
const MEMORY_HANDLE_VTABLE: u32 = 0x010e_b288;
const BASE_VTABLE: u32 = 0x0102_e388;
const MEMORY_CONTAINER_VTABLE: u32 = 0x010e_b2c4;
const STRING_PTR_CONSTRUCT_COPY: u32 = 0x00cb_0b80;
fn release_pointers(e: &mut Engine, data: u32, count: i32) {
    let mut index: u32 = 0;
    while (index as i32) < count {
        let slot = data.wrapping_add(4 * index);
        let held = e.mem.u32(slot);
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
        e.mem.set_u32(slot, 0);
        index += 1;
    }
}
// Typed from 00e2def0
pub fn hk_resource_map_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), RESOURCE_MAP_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00e2df10
pub fn hk_memory_resource_handle_set_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.call(STRING_PTR_ASSIGN, &args![this.addr() + 0xc, name])
        .u32()
}

// Typed from 00e2df20
pub fn hk_memory_resource_handle_get_class(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x00d4_77a0,
        crate::havok::sdk::hkrefvariant::hk_ref_variant_get_class(e, Ptr::new(this.addr() + 8))
    )
}

// Typed from 00e2df30
pub fn hk_memory_resource_handle_set_object(e: &mut Engine, this: Ptr, object: u32, unused_2: u32) {
    typed_call!(
        FAMILY,
        0x00d4_7770,
        crate::havok::sdk::hkrefvariant::hk_ref_variant_set(
            e,
            Ptr::new(this.addr() + 8),
            Ptr::new(object),
            unused_2
        )
    );
}

// Typed from 00e2df40
pub fn hk_memory_resource_handle_get_name(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let name = e.mem.u32(this.addr() + 0xc) & 0xffff_fffe;
    if name == 0 {
        EMPTY_NAME
    } else {
        name
    }
}

// Typed from 00e2df80
pub fn hk_container_resource_map_find_object_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    out_class: Ptr,
) -> u32 {
    if out_class.addr() != 0 {
        e.mem.set_u32(out_class.addr(), 0);
    }
    let object = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(this.addr() + 4),
            Ptr::new(name),
            0u32
        )
    );
    if object == 0 {
        return object;
    }
    if out_class.addr() != 0 {
        let class = e.vcall(object, 0x1c, &args![]).u32();
        e.mem.set_u32(out_class.addr(), class);
    }
    e.vcall(object, 0x18, &args![]).u32()
}

// Typed from 00e2dfd0
pub fn hk_memory_resource_container_find_container_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    after: u32,
) -> u32 {
    let mut index: i32 = 0;
    while after != 0 && index < e.mem.u32(this.addr() + 0x20) as i32 {
        let slot = e
            .mem
            .u32(this.addr() + 0x1c)
            .wrapping_add((index as u32).wrapping_mul(4));
        index += 1;
        if e.mem.u32(slot) == after {
            break;
        }
    }
    while index < e.mem.u32(this.addr() + 0x20) as i32 {
        let list = e.mem.u32(this.addr() + 0x1c);
        let container = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        if name == 0 {
            return container;
        }
        let container_name = e.mem.u32(container + 8) & 0xffff_fffe;
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(container_name)
            )
        ) == 0
        {
            return container;
        }
        index += 1;
    }
    0
}

// Typed from 00e2e040
pub fn hk_memory_resource_handle_add_external_link(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    let array = this.addr() + 0x10;
    grow_if_full(e, array, 8);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.call(STRING_PTR_CONSTRUCT, &args![slot]);
        e.call(STRING_PTR_CONSTRUCT, &args![slot + 4]);
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(STRING_PTR_ASSIGN, &args![slot, a]);
    e.call(STRING_PTR_ASSIGN, &args![slot + 4, b]);
}

// Typed from 00e2e2e0
pub fn collectors_walk_the_container_tree(e: &mut Engine, this: Ptr, array: Ptr) {
    visit_collectors_walk_the_container_tree(e, this, array)
}

fn visit_collectors_walk_the_container_tree(e: &mut Engine, this: Ptr, array: Ptr) {
    let mut child = e.vcall(this.addr(), 0x34, &args![0u32, 0u32]).u32();
    while child != 0 {
        visit_collectors_walk_the_container_tree(e, Ptr::new(child), array);
        child = e.vcall(this.addr(), 0x34, &args![0u32, child]).u32();
    }
    let mut resource = e.vcall(this.addr(), 0x20, &args![0u32, 0u32, 0u32]).u32();
    while resource != 0 {
        push_pointer(e, array.addr(), resource);
        resource = e
            .vcall(this.addr(), 0x20, &args![0u32, 0u32, resource])
            .u32();
    }
}

// Typed from 00e2e380
pub fn collectors_walk_the_container_tree_ov2(e: &mut Engine, this: Ptr, array: Ptr) {
    visit_collectors_walk_the_container_tree_ov2(e, this, array)
}

fn visit_collectors_walk_the_container_tree_ov2(e: &mut Engine, this: Ptr, array: Ptr) {
    push_pointer(e, array.addr(), this.addr());
    let mut child = e.vcall(this.addr(), 0x34, &args![0u32, 0u32]).u32();
    while child != 0 {
        visit_collectors_walk_the_container_tree_ov2(e, Ptr::new(child), array);
        child = e.vcall(this.addr(), 0x34, &args![0u32, child]).u32();
    }
}

// Typed from 00e2e3f0
pub fn hk_memory_resource_handle_clear_external_links(e: &mut Engine, this: Ptr) {
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let mut link = e.mem.u32(this.addr() + 0x10);
    if count > 0 {
        let mut remaining = count;
        while remaining != 0 {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(link + 4))
            );
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(link))
            );
            link = link.wrapping_add(8);
            remaining -= 1;
        }
    }
    e.mem.set_u32(this.addr() + 0x14, 0);
}

// Typed from 00e2e430
pub fn hk_memory_resource_handle_remove_external_link(e: &mut Engine, this: Ptr, name: u32) {
    let mut index: i32 = 0;
    if e.mem.u32(this.addr() + 0x14) as i32 <= 0 {
        return;
    }
    loop {
        let table = e.mem.u32(this.addr() + 0x10);
        let link_name = e
            .mem
            .u32(table.wrapping_add((index as u32).wrapping_mul(8)))
            & 0xffff_fffe;
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                e,
                Ptr::new(link_name),
                Ptr::new(name)
            )
        ) == 0
        {
            break;
        }
        index += 1;
        if index >= e.mem.u32(this.addr() + 0x14) as i32 {
            return;
        }
    }
    let offset = (index as u32).wrapping_mul(8);
    let link = e.mem.u32(this.addr() + 0x10).wrapping_add(offset);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(link + 4))
    );
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(link))
    );
    let count = e.mem.u32(this.addr() + 0x14).wrapping_sub(1);
    e.mem.set_u32(this.addr() + 0x14, count);
    if count as i32 != index {
        let table = e.mem.u32(this.addr() + 0x10);
        let last = table.wrapping_add(count.wrapping_mul(8));
        let slot = table.wrapping_add(offset);
        for word in 0..2 {
            let value = e.mem.u32(last + 4 * word);
            e.mem.set_u32(slot + 4 * word, value);
        }
    }
}

// Typed from 00e2e670
pub fn hk_memory_resource_container_destroy_resource(e: &mut Engine, this: Ptr, resource: Ptr) {
    let resource = resource.addr();
    if resource != 0 {
        e.call(ADD_REFERENCE, &args![resource]);
    }
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let data = e.mem.u32(this.addr() + 0x10);
    let index = index_of_pointer(e, data, count, resource);
    if resource != 0 {
        e.call(REMOVE_REFERENCE, &args![resource]);
    }
    if index > -1 {
        let data = e.mem.u32(this.addr() + 0x10);
        let slot = data.wrapping_add((index as u32).wrapping_mul(4));
        let held = e.mem.u32(slot);
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
        e.mem.set_u32(slot, 0);
        let size = e.mem.u32(this.addr() + 0x14).wrapping_sub(1);
        e.mem.set_u32(this.addr() + 0x14, size);
        let data = e.mem.u32(this.addr() + 0x10);
        shift_down(e, data, index, size as i32);
    }
}

// Typed from 00e2e710
pub fn hk_memory_resource_container_destroy_container(e: &mut Engine, this: Ptr, container: Ptr) {
    let container = container.addr();
    if container != 0 {
        e.call(ADD_REFERENCE, &args![container]);
    }
    let count = e.mem.u32(this.addr() + 0x20) as i32;
    let data = e.mem.u32(this.addr() + 0x1c);
    let index = index_of_pointer(e, data, count, container);
    if container != 0 {
        e.call(REMOVE_REFERENCE, &args![container]);
    }
    if index > -1 {
        let data = e.mem.u32(this.addr() + 0x1c);
        let offset = (index as u32).wrapping_mul(4);
        let held = e.mem.u32(data.wrapping_add(offset));
        if held != 0 {
            e.call(REMOVE_REFERENCE, &args![held]);
        }
        e.mem.set_u32(data.wrapping_add(offset), 0);
        let size = e.mem.u32(this.addr() + 0x20).wrapping_sub(1);
        e.mem.set_u32(this.addr() + 0x20, size);
        if size as i32 != index {
            let data = e.mem.u32(this.addr() + 0x1c);
            let last = e.mem.u32(data.wrapping_add(size.wrapping_mul(4)));
            e.mem.set_u32(data.wrapping_add(offset), last);
        }
    }
}

// Typed from 00e2e790
pub fn hk_memory_resource_container_parent_to(e: &mut Engine, this: Ptr, new_parent: Ptr) -> u32 {
    let me = this.addr();
    let mut cursor = new_parent.addr();
    while cursor != 0 {
        if cursor == me {
            e.with_stack(0x20c, |e, stream| {
                let buffer = stream.addr() + 0xc;
                typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, stream, buffer, 0x200u32));
                let mut current = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, stream, Ptr::new(TEXT_CANNOT_PARENT))).addr();
                current = typed_call!(FAMILY,0x00cc_05a0, crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(e, Ptr::new(current), Ptr::new(me + 8))).addr();
                current = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(current), Ptr::new(TEXT_PARENT_TO))).addr();
                current = typed_call!(FAMILY,0x00cc_05a0, crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(e, Ptr::new(current), Ptr::new(new_parent.addr() + 8))).addr();
                typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(current), Ptr::new(TEXT_CIRCULAR)));
                let logger = e.mem.u32(LOGGER_GLOBAL);
                e.vcall(
                    logger,
                    0xc,
                    &args![1u32, 0xabba_4554u32, buffer, RESOURCE_FILE_NAME, 0x198u32],
                );
                typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, stream.cast()));
            });
            return 1;
        }
        cursor = e.vcall(cursor, 0x24, &args![]).u32();
    }
    e.call(ADD_REFERENCE, &args![this]);
    if me != 0 {
        e.call(ADD_REFERENCE, &args![this]);
    }
    let old_parent = e.mem.u32(me + 0xc);
    let count = e.mem.u32(old_parent + 0x20) as i32;
    let data = e.mem.u32(old_parent + 0x1c);
    let index = index_of_pointer(e, data, count, me);
    e.call(REMOVE_REFERENCE, &args![this]);
    let old_parent = e.mem.u32(me + 0xc);
    let array = old_parent + 0x1c;
    let data = e.mem.u32(array);
    let slot = data.wrapping_add((index as u32).wrapping_mul(4));
    let held = e.mem.u32(slot);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(slot, 0);
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    let data = e.mem.u32(array);
    shift_down(e, data, index, size as i32);
    e.call(ADD_REFERENCE, &args![this]);
    let array = new_parent.addr() + 0x1c;
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        e.call(ADD_REFERENCE, &args![this]);
        e.mem.set_u32(slot, me);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(REMOVE_REFERENCE, &args![this]);
    e.mem.set_u32(me + 0xc, new_parent.addr());
    e.call(REMOVE_REFERENCE, &args![this]);
    0
}

// Typed from 00e2e960
pub fn hk_resource_container_try_to_resolve_links(e: &mut Engine, this: Ptr, resolver: Ptr) {
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        typed_call!(
            FAMILY,
            0x00e2_e2e0,
            crate::havok::scene_ops::hkresourcehandle::collectors_walk_the_container_tree(
                e,
                this,
                Ptr::new(array)
            )
        );
        let mut index: i32 = 0;
        while index < e.mem.u32(array + 4) as i32 {
            let resource = e.mem.u32(e.mem.u32(array).wrapping_add(4 * index as u32));
            e.vcall(resource, 0x34, &args![resolver]);
            index += 1;
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        let data = e.mem.u32(array);
        free_storage(e, allocator, data, capacity, 4);
    });
}

// Typed from 00e2e9e0
pub fn hk_memory_resource_handle_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), MEMORY_HANDLE_VTABLE);
    e.mem.set_u32(this.addr() + 8, 0);
    e.call(STRING_PTR_CONSTRUCT, &args![this.addr() + 0xc]);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x14, 0);
    e.mem.set_u32(this.addr() + 0x18, 0x8000_0000);
    this
}

// Typed from 00e2ea20
pub fn handle_constructors_and_destructor(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MEMORY_HANDLE_VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.addr() + 0xc),
            text
        )
    );
    this
}

// Typed from 00e2ea40
pub fn hk_memory_resource_handle_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_HANDLE_VTABLE);
    let allocator = heap_allocator(e);
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let mut link = e.mem.u32(this.addr() + 0x10);
    if count > 0 {
        let mut remaining = count;
        while remaining != 0 {
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(link + 4))
            );
            typed_call!(
                FAMILY,
                0x00cb_0c00,
                crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(link))
            );
            link = link.wrapping_add(8);
            remaining -= 1;
        }
    }
    let capacity = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x14, 0);
    let data = e.mem.u32(this.addr() + 0x10);
    free_storage(e, allocator, data, capacity, 8);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x18, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(this.addr() + 0xc))
    );
    let object = e.mem.u32(this.addr() + 8);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e2eb70
pub fn hk_memory_resource_container_constructor(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), MEMORY_CONTAINER_VTABLE);
    e.call(STRING_PTR_CONSTRUCT_COPY, &args![this.addr() + 8, name]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x14, 0);
    e.mem.set_u32(this.addr() + 0x18, 0x8000_0000);
    e.mem.set_u32(this.addr() + 0x1c, 0);
    e.mem.set_u32(this.addr() + 0x20, 0);
    e.mem.set_u32(this.addr() + 0x24, 0x8000_0000);
    this
}

// Typed from 00e2ebc0
pub fn container_constructors_and_destructor(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MEMORY_CONTAINER_VTABLE);
    typed_call!(
        FAMILY,
        0x00cb_0a70,
        crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
            e,
            Ptr::new(this.addr() + 8),
            text
        )
    );
    if text != 0 && e.mem.u32(this.addr() + 0x20) as i32 > 0 {
        let mut index: u32 = 0;
        loop {
            let list = e.mem.u32(this.addr() + 0x1c);
            let child = e.mem.u32(list.wrapping_add(4 * index));
            index += 1;
            e.mem.set_u32(child + 0xc, this.addr());
            if index as i32 >= e.mem.u32(this.addr() + 0x20) as i32 {
                break;
            }
        }
    }
    this
}

// Typed from 00e2ec00
pub fn hk_memory_resource_container_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_CONTAINER_VTABLE);
    let allocator = heap_allocator(e);
    let count = e.mem.u32(this.addr() + 0x20) as i32;
    let data = e.mem.u32(this.addr() + 0x1c);
    release_pointers(e, data, count);
    let capacity = e.mem.u32(this.addr() + 0x24);
    e.mem.set_u32(this.addr() + 0x20, 0);
    let data = e.mem.u32(this.addr() + 0x1c);
    free_storage(e, allocator, data, capacity, 4);
    e.mem.set_u32(this.addr() + 0x1c, 0);
    e.mem.set_u32(this.addr() + 0x24, 0x8000_0000);
    let allocator = heap_allocator(e);
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let data = e.mem.u32(this.addr() + 0x10);
    release_pointers(e, data, count);
    let capacity = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x14, 0);
    let data = e.mem.u32(this.addr() + 0x10);
    free_storage(e, allocator, data, capacity, 4);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x18, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00cb_0c00,
        crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(this.addr() + 8))
    );
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e2ed00
pub fn hk_memory_resource_container_create_resource(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    object: u32,
    class: u32,
) -> Ptr {
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block + 4, 0x1c);
    let handle = typed_call!(
        FAMILY,
        0x00e2_e9e0,
        crate::havok::scene_ops::hkresourcehandle::hk_memory_resource_handle_constructor(
            e,
            Ptr::new(block)
        )
    )
    .cast::<()>()
    .addr();
    e.vcall(handle, 0x14, &args![name]);
    e.vcall(handle, 0x20, &args![object, class]);
    e.call(ADD_REFERENCE, &args![handle]);
    let array = this.addr() + 0x10;
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        e.call(ADD_REFERENCE, &args![handle]);
        e.mem.set_u32(slot, handle);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(REMOVE_REFERENCE, &args![handle]);
    e.call(REMOVE_REFERENCE, &args![handle]);
    Ptr::new(handle)
}

// Typed from 00e2efe0
pub fn hk_memory_resource_container_create_container(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let existing = e.vcall(this.addr(), 0x34, &args![name, 0u32]).u32();
    if existing != 0 {
        return existing;
    }
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(block + 4, 0x28);
    let container = typed_call!(
        FAMILY,
        0x00e2_eb70,
        crate::havok::scene_ops::hkresourcehandle::hk_memory_resource_container_constructor(
            e,
            Ptr::new(block),
            name
        )
    )
    .cast::<()>()
    .addr();
    if container != 0 {
        e.call(ADD_REFERENCE, &args![container]);
    }
    let array = this.addr() + 0x1c;
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        if container != 0 {
            e.call(ADD_REFERENCE, &args![container]);
        }
        e.mem.set_u32(slot, container);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    if container != 0 {
        e.call(REMOVE_REFERENCE, &args![container]);
    }
    e.mem.set_u32(container + 0xc, this.addr());
    e.call(REMOVE_REFERENCE, &args![container]);
    container
}

// Typed from 00e2f1e0
pub fn hk_container_resource_map_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
            e,
            Ptr::new(this.addr() + 4)
        )
    );
    e.mem.set_u32(this.addr(), RESOURCE_MAP_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
