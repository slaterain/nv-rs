use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn item_address(table: u32, index: i32) -> u32 {
    table.wrapping_add((index as u32).wrapping_mul(4))
}
const FIRE_COLLIDABLE_REMOVED: u32 = 0x00ca_9520;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const OVERLAP_PTR_NAME: u32 = 0x010c_e148;
const PHANTOM_CLASS: u32 = 0x0126_902c;
const FIRE_COLLIDABLE_ADDED: u32 = 0x00ca_94c0;
fn free_pointer_array(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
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
// Typed from 00d1f230
pub fn hkp_simple_shape_phantom_is_overlapping_collidable_added(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    collidable: u32,
) -> Ptr {
    let base = this.addr();
    let size = e.mem.i32(base + 0x164);
    let table = e.mem.u32(base + 0x160);
    let found = (0..size).any(|index| e.mem.u32(item_address(table, index)) == collidable);
    e.mem.set_u8(result.addr(), u8::from(found));
    result
}

// Typed from 00d1f5a0
pub fn hkp_simple_shape_phantom_remove_overlapping_collidable(
    e: &mut Engine,
    this: Ptr,
    collidable: u32,
) {
    let base = this.addr();
    if e.mem.u32(collidable) == 0 {
        return;
    }
    let table = e.mem.u32(base + 0x160);
    let mut index = e.mem.i32(base + 0x164).wrapping_sub(1);
    let mut found = false;
    while index >= 0 {
        if e.mem.u32(item_address(table, index)) == collidable {
            found = true;
            break;
        }
        index = index.wrapping_sub(1);
    }
    let flag = (collidable & 0xffff_ff00) | u32::from(found);
    e.call(FIRE_COLLIDABLE_REMOVED, &args![this, collidable, flag]);
    if !found {
        return;
    }
    let size = e.mem.u32(base + 0x164).wrapping_sub(1);
    e.mem.set_u32(base + 0x164, size);
    if size as i32 != index {
        let table = e.mem.u32(base + 0x160);
        let last = e.mem.u32(item_address(table, size as i32));
        e.mem.set_u32(item_address(table, index), last);
    }
    e.mem.set_u8(base + 0x16c, 1);
}

// Typed from 00d1f620
pub fn hkp_simple_shape_phantom_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00d0_7cf0,
        crate::havok::sdk::hkpphantom::hkp_phantom_calc_content_statistics(
            e,
            this,
            collector,
            PHANTOM_CLASS
        )
    );
    let capacity = e.mem.u32(base + 0x168);
    if (capacity as i32) < 0 && e.mem.u8(collector + 0x10) == 0 {
        return;
    }
    let data = e.mem.u32(base + 0x160);
    let allocated = e
        .call(
            GET_ALLOCATED_SIZE,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        )
        .u32();
    let data = e.mem.u32(base + 0x160);
    let used = e.mem.u32(base + 0x164).wrapping_mul(4);
    e.vcall(
        collector,
        0x14,
        &args![3u32, OVERLAP_PTR_NAME, data, used, allocated],
    );
}

// Typed from 00d1f690
pub fn hkp_simple_shape_phantom_add_overlapping_collidable(
    e: &mut Engine,
    this: Ptr,
    collidable: u32,
) {
    let base = this.addr();
    if e.mem.u32(collidable) == 0 {
        return;
    }
    if e.call(FIRE_COLLIDABLE_ADDED, &args![this, collidable])
        .u32()
        != 0
    {
        return;
    }
    let array = base + 0x160;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), collidable);
    e.mem.set_u8(base + 0x16c, 1);
}

// Typed from 00d1f960
pub fn hkp_simple_shape_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x164) == 0 {
        free_pointer_array(e, base + 0x160);
    }
    typed_call!(
        FAMILY,
        0x00c9_e820,
        crate::havok::sdk::hkpshapephantom::hkp_shape_phantom_deallocate_internal_arrays(e, this)
    );
}
