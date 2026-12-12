use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
const CHILD_AABBS_TEXT: u32 = 0x010c_b2c8;
const COLLISION_AGENT_TEXT: u32 = 0x010c_b2d8;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const PROPERTIES_TEXT: u32 = 0x0102_0e44;
const SHAPE_TEXT: u32 = 0x0105_c390;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const COLLIDABLE_CONSTRUCT: u32 = 0x00cd_2d80;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const WORLD_OBJECT_VTABLE: u32 = 0x010c_6f64;
// Typed from 00cd2a50
pub fn hkp_world_object_remove_property(e: &mut Engine, this: Ptr, out: Ptr, key: u32) {
    let me = this.addr();
    let count = e.mem.i32(me + 0x7c);
    if count > 0 {
        let array = e.mem.u32(me + 0x78);
        let mut index = 0i32;
        let mut element = array;
        loop {
            if e.mem.u32(element) == key {
                let offset = (index as u32) << 4;
                let first_value = e.mem.u32(array.wrapping_add(offset) + 8);
                let second_value = e.mem.u32(array.wrapping_add(offset) + 0xc);
                let new_count = e.mem.u32(me + 0x7c).wrapping_sub(1);
                e.mem.set_u32(me + 0x7c, new_count);
                let bytes = new_count.wrapping_sub(index as u32) << 4;
                let base = e.mem.u32(me + 0x78);
                let mut target = offset.wrapping_add(base);
                if (bytes as i32) > 0 {
                    let mut left = (bytes.wrapping_sub(1) >> 3) + 1;
                    while left != 0 {
                        let low = e.mem.u32(target + 0x10);
                        e.mem.set_u32(target, low);
                        let high = e.mem.u32(target + 0x14);
                        e.mem.set_u32(target + 4, high);
                        target += 8;
                        left -= 1;
                    }
                }
                e.mem.set_u32(out.addr(), first_value);
                e.mem.set_u32(out.addr() + 4, second_value);
                return;
            }
            index += 1;
            element += 0x10;
            if index >= count {
                break;
            }
        }
    }
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, 0);
}

// Typed from 00cd2b00
pub fn hkp_world_object_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let me = this.addr();
    let sink = collector.addr();
    let shape = e.mem.u32(me + 0x10);
    e.vcall(sink, 0xc, &args![SHAPE_TEXT, shape, 0u32]);
    let agents = e.mem.i32(me + 0x68);
    if agents >= 0 || e.mem.u8(sink + 0x10) != 0 {
        let data = e.mem.u32(me + 0x60);
        let reserved = (agents as u32 & 0x3fff_ffff) << 3;
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, reserved]).u32();
        let data = e.mem.u32(me + 0x60);
        let used = e.mem.u32(me + 0x64) << 3;
        e.vcall(
            sink,
            0x14,
            &args![3u32, COLLISION_AGENT_TEXT, data, used, allocated],
        );
    }
    let capacity = e.mem.i32(me + 0x80);
    if capacity >= 0 || e.mem.u8(sink + 0x10) != 0 {
        let data = e.mem.u32(me + 0x78);
        let reserved = (capacity as u32 & 0x3fff_ffff) << 4;
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, reserved]).u32();
        let data = e.mem.u32(me + 0x78);
        let used = e.mem.u32(me + 0x7c) << 4;
        e.vcall(
            sink,
            0x14,
            &args![3u32, PROPERTIES_TEXT, data, used, allocated],
        );
    }
    let boxes = e.mem.u32(me + 0x54);
    if boxes != 0 {
        let count = u32::from(e.mem.u16(me + 0x52));
        e.call(
            ADD_NORMAL_CHUNK,
            &args![collector, CHILD_AABBS_TEXT, boxes, count << 5, 0u32],
        );
        let array = e.mem.u32(me + 0x58);
        let count = u32::from(e.mem.u16(me + 0x52));
        e.call(
            ADD_NORMAL_CHUNK,
            &args![collector, CHILD_AABBS_TEXT, array, count << 2, 0u32],
        );
    }
}

// Typed from 00cd2be0
pub fn hkp_world_object_add_property(e: &mut Engine, this: Ptr, key: u32, first: u32, second: u32) {
    let me = this.addr();
    let count = e.mem.i32(me + 0x7c);
    if count > 0 {
        let mut element = e.mem.u32(me + 0x78);
        let mut index = 0i32;
        loop {
            if e.mem.u32(element) == key {
                return;
            }
            index += 1;
            element += 0x10;
            if index >= count {
                break;
            }
        }
    }
    let array = me + 0x78;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x10u32 as i32
            )
        );
    }
    let used = e.mem.u32(array + 4);
    let entry = (used << 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, used + 1);
    e.mem.set_u32(entry + 8, first);
    e.mem.set_u32(entry + 0xc, second);
    e.mem.set_u32(entry, key);
}

// Typed from 00cd2ce0
pub fn hkp_world_object_construct(e: &mut Engine, this: Ptr, shape: Ptr, second: u32) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, WORLD_OBJECT_VTABLE);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 0);
    e.call(COLLIDABLE_CONSTRUCT, &args![me + 0x10, shape, 0u32, second]);
    e.mem.set_u32(me + 0x60, 0);
    e.mem.set_u32(me + 0x64, 0);
    e.mem.set_u32(me + 0x68, 0x8000_0000);
    e.mem.set_u32(me + 0x6c, 0xffff_fff1);
    e.mem.set_u16(me + 0x70, 0x8000);
    e.call(STRING_PTR_CONSTRUCT, &args![me + 0x74]);
    e.mem.set_u32(me + 0x78, 0);
    e.mem.set_u32(me + 0x7c, 0);
    e.mem.set_u32(me + 0x80, 0x8000_0000);
    e.mem.set_u32(me + 0x84, 0);
    e.mem.set_u32(me + 0x88, 0xffff_ffff);
    e.mem.set_u8(me + 0x20, 0xf0);
    if shape.addr() != 0 {
        e.call(ADD_REFERENCE, &args![shape]);
    }
    this
}
