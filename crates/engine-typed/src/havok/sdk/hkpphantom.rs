use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn remove_word_at(e: &mut Engine, array: u32, index: i32) {
    let size = e.mem.i32(array + 4).wrapping_sub(1);
    e.mem.set_i32(array + 4, size);
    let bytes = size.wrapping_sub(index).wrapping_mul(4);
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add((index as u32).wrapping_mul(4));
    if bytes > 0 {
        let words = ((bytes - 1) as u32 >> 2) + 1;
        for _ in 0..words {
            let next = e.mem.u32(slot.wrapping_add(4));
            e.mem.set_u32(slot, next);
            slot = slot.wrapping_add(4);
        }
    }
}
const NAME_OVERLAP_LISTENERS: u32 = 0x010c_cf68;
const NAME_PHANTOM_LISTENERS: u32 = 0x010c_cf58;
const PHANTOM_CLASS_RECORD: u32 = 0x0126_8808;
fn report_pointer_array(e: &mut Engine, collector: u32, array: u32, name: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
        let data = e.mem.u32(array);
        let used = e.mem.u32(array + 4).wrapping_mul(4);
        e.vcall(collector, 0x14, &args![3u32, name, data, used, allocated]);
    }
}
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn release_pointer_array(e: &mut Engine, array: u32) {
    let allocator = router_allocator(e);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00d07c10
pub fn remove_listener_shifts_the_rest_down(e: &mut Engine, this: Ptr, listener: u32) {
    let array = this.addr() + 0x98;
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let mut index = -1;
    for candidate in 0..count.max(0) {
        if e.mem.u32(data + candidate as u32 * 4) == listener {
            index = candidate;
            break;
        }
    }
    remove_word_at(e, array, index);
}

// Typed from 00d07c80
pub fn hkp_phantom_remove_phantom_overlap_listener(e: &mut Engine, this: Ptr, listener: u32) {
    let array = this.addr() + 0x8c;
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let mut index = -1;
    for candidate in 0..count.max(0) {
        if e.mem.u32(data + candidate as u32 * 4) == listener {
            index = candidate;
            break;
        }
    }
    remove_word_at(e, array, index);
}

// Typed from 00d07cf0
pub fn hkp_phantom_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused: u32,
) {
    typed_call!(
        FAMILY,
        0x00cd_2b00,
        crate::havok::sdk::hkpworldobject::hkp_world_object_calc_content_statistics(
            e,
            this,
            Ptr::new(collector),
            PHANTOM_CLASS_RECORD
        )
    );
    report_pointer_array(e, collector, this.addr() + 0x8c, NAME_OVERLAP_LISTENERS);
    report_pointer_array(e, collector, this.addr() + 0x98, NAME_PHANTOM_LISTENERS);
}

// Typed from 00d07da0
pub fn add_listener_grows_a_full_array_first(e: &mut Engine, this: Ptr, listener: u32) {
    let array = this.addr() + 0x98;
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), listener);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

// Typed from 00d07de0
pub fn hkp_phantom_add_phantom_overlap_listener(e: &mut Engine, this: Ptr, listener: u32) {
    let array = this.addr() + 0x8c;
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), listener);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

// Typed from 00d07e20
pub fn hkp_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if e.mem.u32(me + 0x90) == 0 {
        release_pointer_array(e, me + 0x8c);
    }
    if e.mem.u32(me + 0x9c) == 0 {
        release_pointer_array(e, me + 0x98);
    }
}
