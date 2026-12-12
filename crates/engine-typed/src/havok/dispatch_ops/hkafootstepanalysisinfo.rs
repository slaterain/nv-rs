use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INFO_VTABLE: u32 = 0x010e_bd64;
const NOT_OWNED: u32 = 0x8000_0000;
fn new_float_array(e: &mut Engine, array: u32, count: u32, fill: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    let allocator = router_allocator(e);
    let (data, capacity) = if count == 0 {
        (0, 0)
    } else {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), count.wrapping_mul(4));
            let data = e.vcall(allocator, SLOT_ALLOCATE_SIZED, &args![slot]).u32();
            let bytes = e.mem.u32(slot.addr()) as i32;
            (data, bytes / 4)
        })
    };
    let flags = if capacity == 0 {
        NOT_OWNED
    } else {
        capacity as u32
    };
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, capacity as u32);
    e.mem.set_u32(array + 8, flags);
    if capacity > 0 {
        for index in 0..capacity as u32 {
            e.mem.set_u32(data.wrapping_add(4 * index), fill);
        }
    }
}
fn set_string(e: &mut Engine, array: u32, source: u32) {
    let needed = (typed_call!(
        FAMILY,
        0x00cb_10d0,
        crate::havok::dispatch_ops::hkstring::hk_string_str_len(e, Ptr::new(source))
    ) as u32)
        .wrapping_add(1);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < (needed as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if (needed as i32) < (doubled as i32) {
            doubled
        } else {
            needed
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted as i32,
                1u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, needed);
    let data = e.mem.u32(array);
    typed_call!(
        FAMILY,
        0x00cb_1090,
        crate::havok::dispatch_ops::hkstring::hk_string_str_cpy(
            e,
            Ptr::new(data),
            Ptr::new(source)
        )
    );
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const SLOT_ALLOCATE_SIZED: u32 = 0xc;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_VTABLE: u32 = 0x0102_e388;
fn release_array(e: &mut Engine, array: u32, element: u32) {
    let allocator = router_allocator(e);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT_FREE_ARRAY,
            &args![data, (flags & CAPACITY_MASK).wrapping_mul(element)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
const SLOT_FREE_ARRAY: u32 = 0x10;
const CONTAINER_VTABLE: u32 = 0x010e_56d4;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e40800
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_footstep_analysis_info(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    a: f32,
    b: f32,
    c: f32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, INFO_VTABLE);
    e.mem.set_u16(t + 6, 1);
    for array in [0x8, 0x14, 0x20, 0x2c, 0x38, 0x44] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, NOT_OWNED);
    }
    new_float_array(e, t + 0x44, count, 0x7f7f_ffee);
    new_float_array(e, t + 0x50, count, 0xff7f_ffee);
    new_float_array(e, t + 0x5c, count, 0x7f7f_ffee);
    new_float_array(e, t + 0x68, count, 0xff7f_ffee);
    new_float_array(e, t + 0x74, count, 0);
    new_float_array(e, t + 0x80, count, 0x3f80_0000);
    e.mem.set_f32(t + 0x8c, x87_quiet(b));
    e.mem.set_f32(t + 0x90, x87_quiet(c));
    e.mem.set_f32(t + 0x94, x87_quiet(a));
    set_string(e, t + 0x8, first);
    set_string(e, t + 0x14, second);
    set_string(e, t + 0x20, third);
    set_string(e, t + 0x2c, fourth);
    set_string(e, t + 0x38, fifth);
    this
}

// Typed from 00e40cb0
pub fn hka_footstep_analysis_info_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, INFO_VTABLE);
    for array in [0x80, 0x74, 0x68, 0x5c, 0x50, 0x44] {
        release_array(e, t + array, 4);
    }
    for array in [0x38, 0x2c, 0x20, 0x14, 0x8] {
        release_array(e, t + array, 1);
    }
    e.mem.set_u32(t, BASE_VTABLE);
}

// Typed from 00e40fd0
pub fn container_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, CONTAINER_VTABLE);
    let allocator = router_allocator(e);
    let count = e.mem.u32(t + 0xc) as i32;
    let data = e.mem.u32(t + 8);
    let mut index = 0u32;
    if count > 0 {
        loop {
            let entry = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            if entry != 0 {
                e.call(REMOVE_REFERENCE, &args![entry]);
            }
            e.mem.set_u32(data.wrapping_add(index.wrapping_mul(4)), 0);
            index = index.wrapping_add(1);
            if (index as i32) >= count {
                break;
            }
        }
    }
    let flags = e.mem.u32(t + 0x10);
    e.mem.set_u32(t + 0xc, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(t + 8);
        e.vcall(
            allocator,
            SLOT_FREE_ARRAY,
            &args![data, (flags & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0x10, NOT_OWNED);
    e.mem.set_u32(t, BASE_VTABLE);
}
