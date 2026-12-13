use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
const STRING_MAP_GET_KEY: u32 = 0x00d8_7430;
const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
fn iterator_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        e.call(STRING_MAP_IS_VALID, &args![map, flag.addr(), iterator]);
        e.mem.u8(flag.addr()) != 0
    })
}
const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_INSERT: u32 = 0x00cb_1870;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn next_used_entry(e: &mut Engine, entries: u32, from: i32, mask: i32) -> i32 {
    let mut index = from;
    while index <= mask {
        let key = e
            .mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
        if key != 0xffff_ffff {
            break;
        }
        index += 1;
    }
    index
}
// Typed from 00d477c0
pub fn hk_builtin_type_registry_add_type(e: &mut Engine, _this: u32, type_info: u32, class: u32) {
    let class_names = e.mem.u32(CLASS_NAME_REGISTRY);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
    );
    e.vcall(class_names, 0x1c, &args![class, name]);
    let type_infos = e.mem.u32(TYPE_INFO_REGISTRY);
    e.vcall(type_infos, 0xc, &args![type_info]);
    let interfaces = typed_call!(
        FAMILY,
        0x00d4_6de0,
        crate::havok::reflection::hk_class_get_num_interfaces(e, Ptr::new(class))
    );
    if interfaces > 0 {
        let vtable_classes = e.mem.u32(VTABLE_CLASS_REGISTRY);
        let vtable = e.mem.u32(type_info + 0xc);
        e.vcall(vtable_classes, 0xc, &args![vtable, class]);
    }
}

// Typed from 00d47820
pub fn the_builtin_type_registry_waits_for_the_three_registries(e: &mut Engine) -> u32 {
    if e.mem.u32(0x0126_9b10) == 0 || e.mem.u32(0x0126_9b14) == 0 || e.mem.u32(0x0126_9b18) == 0 {
        return 0;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![8u32]).u32();
    e.mem.set_u16(block + 4, 8);
    e.call(0x00d4_78c0, &args![block]).u32()
}

// Typed from 00d478e0
pub fn hk_type_info_registry_register_type_info(e: &mut Engine, this: Ptr, type_info: u32) {
    let name = e.mem.u32(type_info);
    e.call(STRING_MAP_INSERT, &args![this.addr() + 8, name, type_info]);
}

// Typed from 00d47900
pub fn hk_type_info_registry_finish_loaded_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    name: u32,
) -> u32 {
    let t = this.addr();
    let entry = e
        .call(STRING_MAP_GET_WITH_DEFAULT, &args![t + 8, name, 0u32])
        .u32();
    if entry == 0 {
        return 0;
    }
    let finish = e.mem.u32(entry + 4);
    if finish != 0 {
        let extra = e.mem.u32(t + 0x18);
        e.call(finish, &args![object, extra]);
    }
    entry
}

// Typed from 00d47940
pub fn hk_type_info_registry_cleanup_loaded_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    name: u32,
) -> u32 {
    let entry = e
        .call(
            STRING_MAP_GET_WITH_DEFAULT,
            &args![this.addr() + 8, name, 0u32],
        )
        .u32();
    if entry == 0 {
        return 0;
    }
    let cleanup = e.mem.u32(entry + 8);
    if cleanup != 0 {
        e.call(cleanup, &args![object]);
    }
    entry
}

// Typed from 00d47970
pub fn hk_type_info_registry_merge(e: &mut Engine, this: Ptr, other: u32) {
    let source = other + 8;
    let target = this.addr() + 8;
    let mut iterator = e.call(STRING_MAP_GET_ITERATOR, &args![source]).u32();
    if !iterator_is_valid(e, source, iterator) {
        return;
    }
    loop {
        let value = e.call(STRING_MAP_GET_VALUE, &args![source, iterator]).u32();
        let key = e.call(STRING_MAP_GET_KEY, &args![source, iterator]).u32();
        e.call(STRING_MAP_INSERT, &args![target, key, value]);
        iterator = e.call(STRING_MAP_GET_NEXT, &args![source, iterator]).u32();
        if !iterator_is_valid(e, source, iterator) {
            break;
        }
    }
}

// Typed from 00d479e0
pub fn hk_type_info_registry_get_type_info(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.call(
        STRING_MAP_GET_WITH_DEFAULT,
        &args![this.addr() + 8, name, 0u32],
    )
    .u32()
}

// Typed from 00d47a00
pub fn hk_default_builtin_type_registry_get_type_info_registry(e: &mut Engine) -> u32 {
    e.mem.u32(TYPE_INFO_REGISTRY)
}

// Typed from 00d47a50
pub fn hk_dynamic_class_name_registry_register_list(e: &mut Engine, this: Ptr, list: u32) {
    let mut cursor = list;
    loop {
        let class = e.mem.u32(cursor);
        if class == 0 {
            break;
        }
        e.vcall(this.addr(), 0x1c, &args![class, 0u32]);
        cursor += 4;
    }
}

// Typed from 00d47a80
pub fn hk_dynamic_class_name_registry_get_class_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    e.call(
        STRING_MAP_GET_WITH_DEFAULT,
        &args![this.addr() + 0xc, name, 0u32],
    )
    .u32()
}

// Typed from 00d47aa0
pub fn hk_dynamic_class_name_registry_register_class(
    e: &mut Engine,
    this: Ptr,
    class: u32,
    name: u32,
) {
    let name = if name == 0 {
        typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        )
    } else {
        name
    };
    e.call(STRING_MAP_INSERT, &args![this.addr() + 0xc, name, class]);
}

// Typed from 00d47ad0
pub fn hk_dynamic_class_name_registry_merge(e: &mut Engine, this: Ptr, other: u32) {
    let mut iterator = e.call(STRING_MAP_GET_ITERATOR, &args![other]).u32();
    if !iterator_is_valid(e, other, iterator) {
        return;
    }
    loop {
        let value = e.call(STRING_MAP_GET_VALUE, &args![other, iterator]).u32();
        e.vcall(this.addr(), 0x1c, &args![value, 0u32]);
        iterator = e.call(STRING_MAP_GET_NEXT, &args![other, iterator]).u32();
        if !iterator_is_valid(e, other, iterator) {
            break;
        }
    }
}

// Typed from 00d47bb0
pub fn hk_dynamic_class_name_registry_get_classes(e: &mut Engine, this: Ptr, array: u32) {
    let map = this.addr() + 0xc;
    let mut iterator = e.call(STRING_MAP_GET_ITERATOR, &args![map]).u32();
    if !iterator_is_valid(e, map, iterator) {
        return;
    }
    loop {
        let class = e.call(STRING_MAP_GET_VALUE, &args![map, iterator]).u32();
        array_push_word(e, array, class);
        iterator = e.call(STRING_MAP_GET_NEXT, &args![map, iterator]).u32();
        if !iterator_is_valid(e, map, iterator) {
            break;
        }
    }
}

// Typed from 00d47c40
pub fn hk_vtable_class_registry_get_class_from_virtual_instance(
    e: &mut Engine,
    this: Ptr,
    instance: u32,
) -> u32 {
    let vtable = e.mem.u32(instance);
    e.call(MAP_GET_WITH_DEFAULT, &args![this.addr() + 8, vtable, 0u32])
        .u32()
}

// Typed from 00d47c60
pub fn hk_vtable_class_registry_register_vtable(
    e: &mut Engine,
    this: Ptr,
    vtable: u32,
    class: u32,
) {
    let allocator = router_allocator(e);
    e.call(
        MAP_INSERT,
        &args![this.addr() + 8, allocator, vtable, class],
    );
}

// Typed from 00d47ce0
pub fn hk_vtable_class_registry_get_classes(e: &mut Engine, this: Ptr, array: u32) {
    let t = this.addr();
    let mask = e.mem.u32(t + 0x10) as i32;
    let entries = e.mem.u32(t + 8);
    let mut index = next_used_entry(e, entries, 0, mask);
    if index > mask {
        return;
    }
    loop {
        let entries = e.mem.u32(t + 8);
        let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
        let class = e.mem.u32(entry + 4);
        array_push_word(e, array, class);
        let mask = e.mem.u32(t + 0x10) as i32;
        let entries = e.mem.u32(t + 8);
        index = next_used_entry(e, entries, index + 1, mask);
        if index > mask {
            break;
        }
    }
}

// Typed from 00d47eb0
pub fn hk_dynamic_class_name_registry_merge_ov2(e: &mut Engine, this: Ptr, other: u32) {
    e.with_stack(12, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        e.vcall(other, 0x14, &args![array]);
        let mut index: i32 = 0;
        while index < e.mem.u32(array + 4) as i32 {
            let data = e.mem.u32(array);
            let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(this.addr(), 0x1c, &args![class, 0u32]);
            index += 1;
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}
