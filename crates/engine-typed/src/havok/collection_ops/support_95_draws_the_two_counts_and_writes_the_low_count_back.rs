use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const FORMAT_ONE_COUNT: u32 = 0x0102_0764;
const FORMAT_TWO_COUNTS: u32 = 0x010d_1e78;
const STRING_BUFFER_FORMAT: u32 = 0x00d6_1d00;
const TEXT_SCALE: u32 = 0x0101_e2bc;
fn show_island(e: &mut Engine, target: Ptr, island: u32, axis: i32) {
    let array = island.wrapping_add(0x48);
    if e.mem.i32(array.wrapping_add(4)) <= 0 {
        return;
    }
    let mut position = 0u32;
    loop {
        let data = e.mem.u32(array);
        let entity = e.mem.u32(data.wrapping_add(position.wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_8030, crate::havok::collection_ops::support_95_draws_the_two_counts_and_writes_the_low_count_back::draws_the_two_counts_and_writes_the_low_count_back(e, target, entity, axis));
        position = position.wrapping_add(1);
        if (position as i32) >= e.mem.i32(array.wrapping_add(4)) {
            break;
        }
    }
}
// Typed from 00d68030
pub fn draws_the_two_counts_and_writes_the_low_count_back(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
    face: i32,
) {
    let at = this.addr();
    e.with_stack(0x90, |e, frame| {
        let slot = frame.addr();
        let buffer = slot.wrapping_add(4);
        let map = at.wrapping_add(0x34);
        let index = typed_call!(FAMILY,0x00cb_18f0, crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, Ptr::new(map), entity)) as i32;
        e.mem.set_u32(slot, index as u32);
        if index > e.mem.i32(at.wrapping_add(0x3c)) {
            return;
        }
        let data = e.mem.u32(map);
        let value = e.mem.u32(
            data.wrapping_add((index as u32).wrapping_mul(8))
                .wrapping_add(4),
        );
        let high = value >> 0x18;
        typed_call!(FAMILY,0x00cb_bd80, crate::havok::group_ops::hkbasesystem::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e, buffer));
        let count = value & 0x00ff_ffff;
        if high != 0 {
            e.call(
                STRING_BUFFER_FORMAT,
                &args![buffer, FORMAT_TWO_COUNTS, count, high],
            );
        } else {
            e.call(
                STRING_BUFFER_FORMAT,
                &args![buffer, FORMAT_ONE_COUNT, count],
            );
        }
        let scale = x87_quiet_bits(e.mem.u32(TEXT_SCALE));
        // The word is the stale `ECX` (left behind by `00d61d00`) with its low byte set to 1; the
        // upper three bytes are not modelled and both users read the low byte only.
        let flag = 1u8;
        let text = e.mem.u32(buffer);
        let tag = e
            .vcall(
                at.wrapping_add(8),
                4,
                &args![entity, face, text, 0xff80_0000u32, scale, flag],
            )
            .u32();
        let handler = e.mem.u32(at.wrapping_add(0x18));
        typed_call!(FAMILY,0x00d6_7a50, crate::havok::conversion_ops::support_95_draws_an_arrow_from_the_centre_of_the_face::draws_an_arrow_from_the_centre_of_the_face(e, Ptr::new(handler), tag, Ptr::new(entity), face, text, 0xff80_0000u32, f32::from_bits(scale), flag));
        let data = e.mem.u32(map);
        let index = e.mem.u32(slot);
        e.mem.set_u32(
            data.wrapping_add(index.wrapping_mul(8)).wrapping_add(4),
            count,
        );
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0xc));
        let capacity = e.mem.u32(buffer.wrapping_add(8));
        e.mem.set_u32(buffer.wrapping_add(4), 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(buffer);
            e.vcall(allocator, 0x10, &args![data, capacity & CAPACITY_MASK]);
        }
    });
}

// Typed from 00d68130
pub fn shows_every_entity_with_the_largest_axis_of_the_world(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let at = this.addr();
    let world = world.addr();
    let axis = typed_call!(FAMILY,0x00d6_79c0, crate::havok::geometry_ops::support_95_finds_the_largest_component_and_adds_3_when_it_is_positive::finds_the_largest_component_and_adds_3_when_it_is_positive(e, Ptr::new(world.wrapping_add(0x10))));
    let target = Ptr::new(at.wrapping_sub(0x2c));
    let mut index = 0i32;
    if e.mem.i32(world.wrapping_add(0x2c)) > 0 {
        loop {
            let islands = e.mem.u32(world.wrapping_add(0x28));
            let island = e
                .mem
                .u32(islands.wrapping_add((index as u32).wrapping_mul(4)));
            show_island(e, target, island, axis);
            index = index.wrapping_add(1);
            if index >= e.mem.i32(world.wrapping_add(0x2c)) {
                break;
            }
        }
    }
    let island = e.mem.u32(world.wrapping_add(0x20));
    show_island(e, target, island, axis);
}
