use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn rebuild_welding_offsets(e: &mut Engine, me: u32) {
    let mut total = 0i32;
    if 0 < e.mem.i32(me + 0xb8) {
        let mut done = 0i32;
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xb4).wrapping_add(offset);
            e.mem.set_i32(subpart + 0x4c, total);
            total = total.wrapping_add(e.mem.i32(subpart + 0x14));
            done += 1;
            offset = offset.wrapping_add(0x60);
            if done >= e.mem.i32(me + 0xb8) {
                break;
            }
        }
    }
    let array = me + 0xcc;
    let allocator = router_allocator(e);
    if ((e.mem.u32(array + 8) & 0x3fff_ffff) as i32) < total {
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                total,
                2u32 as i32
            )
        );
    }
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < total {
        let doubled = capacity.wrapping_mul(2);
        let wanted = if total >= doubled { total } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                2u32 as i32
            )
        );
    }
    e.mem.set_i32(array + 4, total);
}
fn split_key(bits: u32, key: u32) -> (u32, u32) {
    (
        (key & 0x7fff_ffff) >> (32u32.wrapping_sub(bits) & 31),
        (0xffff_ffffu32 >> (bits & 31)) & key,
    )
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
// Typed from 00d55a90
pub fn checks_each_child_answer_against_the_kind_limit(
    e: &mut Engine,
    this: Ptr,
    query: u32,
    _unused_1: u32,
) -> i32 {
    let me = this.addr();
    let mut done = 0i32;
    if 0 < e.mem.i32(me + 0xc4) {
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xc0).wrapping_add(offset);
            let mut child = 0i32;
            if 0 < e.mem.i32(subpart + 0x18) {
                loop {
                    let list = e.mem.u32(subpart + 0x14);
                    let shape = e.mem.u32(list.wrapping_add((child as u32).wrapping_mul(4)));
                    let answer = e.vcall(shape, 0x18, &args![query, 0x100u32]).i32();
                    let limit = match e.mem.u32(subpart + 0x3c) & 0xc0ff_ffff {
                        0 => 0x200,
                        1 => 0x1d0,
                        _ => 0x1a0,
                    };
                    if !(0..=limit).contains(&answer) {
                        return -1;
                    }
                    child += 1;
                    if child >= e.mem.i32(subpart + 0x18) {
                        break;
                    }
                }
            }
            offset = offset.wrapping_add(0x40);
            done += 1;
            if done >= e.mem.i32(me + 0xc4) {
                break;
            }
        }
    }
    0xf0
}

// Typed from 00d56040
pub fn passes_the_extents_and_the_quieted_tolerance_to_calc_aabb(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    tolerance: f32,
    out: u32,
) {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00d2_6230,
        crate::havok::bounds::calc_aabb(
            e,
            Ptr::new(transform),
            Ptr::new(me + 0x90),
            Ptr::new(me + 0xa0),
            x87_quiet(tolerance),
            Ptr::new(out)
        )
    );
}

// Typed from 00d56070
pub fn builds_the_welding_offsets_then_stores_the_info(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    info: u16,
) {
    let me = this.addr();
    if e.mem.u32(me + 0xd0) == 0 {
        rebuild_welding_offsets(e, me);
    }
    if (key as i32) >= 0 {
        let bits = e.mem.u32(me + 0xb0);
        let (index, child) = split_key(bits, key);
        let subparts = e.mem.u32(me + 0xb4);
        let first = e
            .mem
            .u32(index.wrapping_mul(0x60).wrapping_add(subparts) + 0x4c);
        let entry = child.wrapping_add(first);
        let welding = e.mem.u32(me + 0xcc);
        e.mem
            .set_u16(welding.wrapping_add(entry.wrapping_mul(2)), info);
    }
}

// Typed from 00d56200
pub fn clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise(
    e: &mut Engine,
    this: Ptr,
    welding_type: u32,
) {
    let me = this.addr();
    e.mem.set_u8(me + 0xd8, welding_type.to_le_bytes()[0]);
    if welding_type != 6 {
        rebuild_welding_offsets(e, me);
        return;
    }
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(me + 0xd4);
    e.mem.set_u32(me + 0xd0, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xcc);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(me + 0xcc, 0);
    e.mem.set_u32(me + 0xd4, 0x8000_0000);
}

// Typed from 00d56800
pub fn releases_the_shapes_and_frees_an_owned_list(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let allocator = router_allocator(e);
    let size = e.mem.i32(me + 0x18);
    let data = e.mem.u32(me + 0x14);
    for index in 0..size.max(0) as u32 {
        let slot = data.wrapping_add(index.wrapping_mul(4));
        let shape = e.mem.u32(slot);
        if shape != 0 {
            e.call(REFERENCED_OBJECT_RELEASE, &args![shape]);
        }
        e.mem.set_u32(slot, 0);
    }
    let capacity = e.mem.u32(me + 0x1c);
    e.mem.set_u32(me + 0x18, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(me + 0x14);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(me + 0x1c, 0x8000_0000);
    e.mem.set_u32(me + 0x14, 0);
}

// Typed from 00d57090
pub fn copy_functions_copy_the_subpart_words(e: &mut Engine, dest: u32, source: u32) {
    for word in 0..24 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(dest.wrapping_add(4 * word), value);
    }
}
