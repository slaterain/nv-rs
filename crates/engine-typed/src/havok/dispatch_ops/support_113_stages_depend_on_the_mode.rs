use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
fn clear_with(e: &mut Engine, heap: u32, array: u32, element_size: u32) {
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            heap,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00e3dbd0
pub fn stages_depend_on_the_mode(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_05a8);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 0);
    }
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x010c_c364);
    e.mem.set_u32(base + 0x10, 0x010c_c344);
    if mode != 0 {
        e.mem.set_u32(base + 0xc, 7);
        e.mem.set_u8(base + 0x15, 3);
    }
    e.mem.set_u32(base, 0x010e_ba5c);
    e.mem.set_u32(base + 0x10, 0x010e_ba3c);
    if mode != 0 {
        let has_extra = e.mem.u32(base + 0xcc) != 0;
        e.mem.set_u32(base + 0xc, 0x10);
        e.mem.set_u8(base + 0x15, 6);
        if has_extra {
            let value = e.mem.u32(base + 0xc8);
            e.mem.set_u32(base + 0xc0, value);
        }
    }
    this
}

// Typed from 00e3dc50
pub fn destroys_the_elements_and_frees_every_array(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let heap = allocator(e);
    let count = e.mem.u32(base + 0xcc) as i32;
    let data = e.mem.u32(base + 0xc8);
    if count > 0 {
        let mut member = data.wrapping_add(4);
        for _ in 0..count {
            e.call(STRING_PTR_DESTRUCT, &args![member]);
            member = member.wrapping_add(8);
        }
    }
    clear_with(e, heap, base + 0xc8, 8);
    let heap = allocator(e);
    let count = e.mem.u32(base + 0x88) as i32;
    let data = e.mem.u32(base + 0x84);
    if count > 0 {
        let mut element = data;
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00df_d440,
                crate::havok::type_info_105::release_3_arrays(e, Ptr::new(element))
            );
            element = element.wrapping_add(0x40);
        }
    }
    clear_with(e, heap, base + 0x84, 0x40);
    let heap = allocator(e);
    let count = e.mem.u32(base + 0x7c) as i32;
    let data = e.mem.u32(base + 0x78);
    if count > 0 {
        let mut element = data;
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00df_d380,
                crate::havok::type_info_105::release_4_arrays(e, Ptr::new(element))
            );
            element = element.wrapping_add(0x50);
        }
    }
    clear_with(e, heap, base + 0x78, 0x50);
    release_array(e, base + 0x6c, 16);
    release_array(e, base + 0x60, 16);
    release_array(e, base + 0x54, 64);
    release_array(e, base + 0x48, 1);
    release_array(e, base + 0x3c, 2);
    release_array(e, base + 0x30, 4);
    e.mem.set_u32(base + 0x10, 0x010c_6fb0);
    e.mem.set_u32(base, 0x0102_e388);
}
