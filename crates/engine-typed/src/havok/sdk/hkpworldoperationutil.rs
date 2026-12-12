use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WORLD_CONSTRAINT_UTIL_ADD: u32 = 0x00d2_7ac0;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const ISLAND_FLAGS_26: u32 = 0x26;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const WORLD_CRITICAL_SECTION: u32 = 0xc0;
fn mark_island_dirty(e: &mut Engine, world: u32, island: u32) {
    if e.mem.u16(island + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST {
        let dirty_count = e.mem.u16(world + WORLD_DIRTY_ISLANDS + 4);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, dirty_count);
        push_word(e, world + WORLD_DIRTY_ISLANDS, island);
    }
}
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
fn push_word(e: &mut Engine, array: u32, value: u32) {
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
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
// Typed from 00cb3c80
pub fn hkp_world_operation_util_add_constraint_to_critical_locked_island(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
) {
    e.call(WORLD_CONSTRAINT_UTIL_ADD, &args![world, constraint]);
    typed_call!(
        FAMILY,
        0x00d0_0960,
        crate::havok::callbacks::fire_constraint_added(e, world, constraint.addr())
    );
}

// Typed from 00cb5480
pub fn island_goes_into_the_dirty_list_once_inside_the_critical_section(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
) {
    let (world, island) = (world.addr(), island.addr());
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xf3);
    let lock = e.mem.u32(world + WORLD_CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    mark_island_dirty(e, world, island);
    let lock = e.mem.u32(world + WORLD_CRITICAL_SECTION);
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}

// Typed from 00cb7480
pub fn owner_info_is_taken_off_the_owner_and_the_record(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
    info: Ptr,
) {
    if e.mem.u32(instance.addr() + 0x30) == 0 {
        return;
    }
    let (owner, info) = (this.addr(), info.addr());
    for (field, word) in [(0xc, 4), (0x10, 8), (0x14, 0xc)] {
        let amount = e.mem.u32(info + word);
        add_word(e, owner + field, amount.wrapping_neg());
    }
    let record = e.mem.u32(instance.addr() + 0x30);
    let first = u32::from(e.mem.u16(record + 0x14));
    let third = u32::from(e.mem.u16(record + 0x18));
    let first = first.wrapping_sub(e.mem.u32(info + 4));
    let third = third.wrapping_sub(e.mem.u32(info + 0xc));
    let second = e.mem.u16(info + 8);
    let current = e.mem.u16(record + 0x16);
    e.mem.set_u16(record + 0x16, current.wrapping_sub(second));
    e.mem.set_u16(
        record + 0x14,
        u16::from_le_bytes([first.to_le_bytes()[0], first.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        record + 0x18,
        u16::from_le_bytes([third.to_le_bytes()[0], third.to_le_bytes()[1]]),
    );
}
