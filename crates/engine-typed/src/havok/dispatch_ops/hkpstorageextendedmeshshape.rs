use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SHAPE_SECONDARY_VTABLE: u32 = 0x010c_fd20;
const SHAPE_VTABLE: u32 = 0x010c_fd44;
fn current_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn release_references(e: &mut Engine, array: u32) {
    if (e.mem.u32(array + 4) as i32) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let data = e.mem.u32(array);
        let element = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
        e.call(REMOVE_REFERENCE, &args![element]);
        index = index.wrapping_add(1);
        if index as i32 >= e.mem.u32(array + 4) as i32 {
            break;
        }
    }
}
fn release_storage(e: &mut Engine, allocator: u32, array: u32, scale: u32) {
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(scale);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const TRIANGLES_STORAGE_VTABLE: u32 = 0x010c_fd84;
const BASE_VTABLE: u32 = 0x0102_e388;
const SHAPES_STORAGE_VTABLE: u32 = 0x010c_fd10;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00d49cb0
pub fn the_shape_destructor_releases_the_pointers_and_subparts_and_frees_the_arrays(
    e: &mut Engine,
    this: Ptr,
) {
    let object = this.addr();
    e.mem.set_u32(object, SHAPE_VTABLE);
    e.mem.set_u32(object + 0x10, SHAPE_SECONDARY_VTABLE);
    release_references(e, object + 0xf0);
    let count = e.mem.u32(object + 0xc4);
    let mut subpart = e.mem.u32(object + 0xc0);
    if count as i32 > 0 {
        for _ in 0..count {
            typed_call!(FAMILY,0x00d5_6800, crate::havok::sdk::hkpextendedmeshshape::releases_the_shapes_and_frees_an_owned_list(e, Ptr::new(subpart)));
            subpart = subpart.wrapping_add(0x40);
        }
    }
    e.mem.set_u32(object + 0xc4, 0);
    release_references(e, object + 0xfc);
    let storage_allocator = current_allocator(e);
    release_storage(e, storage_allocator, object + 0xfc, 4);
    let pointer_allocator = current_allocator(e);
    release_storage(e, pointer_allocator, object + 0xf0, 4);
    typed_call!(FAMILY,0x00d5_6e00, crate::havok::dispatch_ops::support_94_destroys_the_elements_and_frees_the_three_arrays::destroys_the_elements_and_frees_the_three_arrays(e, this));
}

// Typed from 00d4a170
pub fn the_triangle_storage_vtable_setter_returns_this(
    e: &mut Engine,
    this: Ptr,
    _flag: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), TRIANGLES_STORAGE_VTABLE);
    this
}

// Typed from 00d4a180
pub fn the_loading_constructor_without_the_flag_only_sets_the_vtables(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let object = this.addr();
    typed_call!(FAMILY,0x00d5_6f10, crate::havok::dispatch_ops::support_94_destroys_the_elements_and_frees_the_three_arrays::without_build_only_writes_the_vtables(e, this, flag));
    e.mem.set_u32(object, SHAPE_VTABLE);
    e.mem.set_u32(object + 0x10, SHAPE_SECONDARY_VTABLE);
    if flag == 0 {
        return this;
    }
    if e.mem.u32(object + 0xb8) as i32 > 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let storage = e
                .mem
                .u32(e.mem.u32(object + 0xf0).wrapping_add(index.wrapping_mul(4)));
            let subpart = e.mem.u32(object + 0xb4).wrapping_add(offset);
            if storage != 0 {
                typed_call!(FAMILY,0x00d4_a170, crate::havok::dispatch_ops::hkpstorageextendedmeshshape::the_triangle_storage_vtable_setter_returns_this(e, Ptr::new(storage), flag));
            }
            let storage = e
                .mem
                .u32(e.mem.u32(object + 0xf0).wrapping_add(index.wrapping_mul(4)));
            let positions = e.mem.u32(storage + 8);
            e.mem.set_u32(subpart + 0x18, positions);
            let indices = match e.mem.u8(subpart + 0x48) {
                1 => e.mem.u32(storage + 0x14),
                2 => e.mem.u32(storage + 0x20),
                _ => e.mem.u32(storage + 0x2c),
            };
            e.mem.set_u32(subpart + 0x40, indices);
            let materials = if e.mem.u8(subpart + 1) == 1 {
                e.mem.u32(storage + 0x38)
            } else {
                e.mem.u32(storage + 0x5c)
            };
            e.mem.set_u32(subpart + 4, materials);
            let vertices = if e.mem.u32(storage + 0x54) != 0 {
                e.mem.u32(storage + 0x50)
            } else {
                e.mem.u32(storage + 0x44)
            };
            e.mem.set_u32(subpart + 0xc, vertices);
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x60);
            if index as i32 >= e.mem.u32(object + 0xb8) as i32 {
                break;
            }
        }
    }
    if e.mem.u32(object + 0xc4) as i32 > 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let storage = e
                .mem
                .u32(e.mem.u32(object + 0xfc).wrapping_add(index.wrapping_mul(4)));
            let subpart = e.mem.u32(object + 0xc0).wrapping_add(offset);
            if storage != 0 {
                typed_call!(FAMILY,0x00d4_9c40, crate::havok::dispatch_ops::support_93_writes_the_vtable_word::writes_the_vtable_word(e, Ptr::new(storage), flag));
            }
            let storage = e
                .mem
                .u32(e.mem.u32(object + 0xfc).wrapping_add(index.wrapping_mul(4)));
            let materials = if e.mem.u8(subpart + 1) == 1 {
                e.mem.u32(storage + 8)
            } else {
                e.mem.u32(storage + 0x20)
            };
            e.mem.set_u32(subpart + 4, materials);
            let vertices = e.mem.u32(storage + 0x14);
            e.mem.set_u32(subpart + 0xc, vertices);
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x40);
            if index as i32 >= e.mem.u32(object + 0xc4) as i32 {
                break;
            }
        }
    }
    this
}

// Typed from 00d4ac70
pub fn the_shapes_storage_destructor_empties_its_three_arrays(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, SHAPES_STORAGE_VTABLE);
    for (array, scale) in [(0x20, 2), (0x14, 12), (8, 1)] {
        let allocator = current_allocator(e);
        release_storage(e, allocator, object + array, scale);
    }
    e.mem.set_u32(object, BASE_VTABLE);
}

// Typed from 00d4af60
pub fn the_triangle_storage_destructor_frees_the_arrays_and_destroys_the_names(
    e: &mut Engine,
    this: Ptr,
) {
    let object = this.addr();
    e.mem.set_u32(object, TRIANGLES_STORAGE_VTABLE);
    for (array, scale) in [
        (0x5c, 2),
        (0x50, 8),
        (0x44, 12),
        (0x38, 1),
        (0x2c, 4),
        (0x20, 2),
        (0x14, 1),
        (8, 16),
    ] {
        let allocator = current_allocator(e);
        if array == 0x50 {
            let count = e.mem.u32(object + 0x54);
            let data = e.mem.u32(object + 0x50);
            if count as i32 > 0 {
                let mut name = data.wrapping_add(4);
                for _ in 0..count {
                    e.call(STRING_PTR_DESTRUCT, &args![name]);
                    name = name.wrapping_add(8);
                }
            }
        }
        release_storage(e, allocator, object + array, scale);
    }
    e.mem.set_u32(object, BASE_VTABLE);
}
