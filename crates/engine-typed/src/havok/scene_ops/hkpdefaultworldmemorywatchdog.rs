use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn memory_check(e: &mut Engine, amount: u32) -> bool {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let object = e.mem.u32(router + 0x10);
    (e.vcall(object, SLOT_MEMORY_CHECK, &args![amount]).u32()).to_le_bytes()[0] != 0
}
const SLOT_MEMORY_CHECK: u32 = 0x24;
const FIRST_THRESHOLD: i32 = 0x7f;
fn island_at(e: &Engine, world: u32, index: i32) -> u32 {
    if index >= 0 {
        e.mem.u32(e.mem.u32(world + 0x28) + 4 * index as u32)
    } else {
        let data = e.mem.u32(world + 0x34);
        e.mem
            .u32(data.wrapping_sub((index as u32).wrapping_mul(4).wrapping_add(4)))
    }
}
// Typed from 00e48270
pub fn hkp_default_world_memory_watch_dog_reduce_constraints_in_island(
    e: &mut Engine,
    _this: Ptr,
    island: Ptr,
    _unused_2: u32,
) {
    let entities = e.mem.u32(island.addr() + 0x48);
    let entity = e.mem.u32(entities);
    let world = e.mem.u32(island.addr() + 0x18);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), island.addr());
        typed_call!(
            FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                Ptr::new(world),
                Ptr::new(slot.addr()),
                Ptr::new(entity)
            )
        );
    });
}

// Typed from 00e48290
pub fn hkp_default_world_memory_watch_dog_remove_objects_from_island(
    e: &mut Engine,
    island: Ptr,
    threshold: i32,
    amount: u32,
    highest: Ptr,
) {
    let island = island.addr();
    let mut index = e.mem.i32(island + 0x4c).wrapping_sub(1);
    while index >= 0 {
        let entities = e.mem.u32(island + 0x48);
        let entity = e.mem.u32(entities + 4 * index as u32);
        let priority = i32::from(e.mem.u8(entity + 0xd0) as i8);
        if priority < threshold {
            let current = e.mem.i32(highest.addr());
            let kept = current.max(priority);
            e.mem.set_u32(highest.addr(), kept as u32);
        } else {
            let world = e.mem.u32(island + 0x18);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), island);
                typed_call!(
                    FAMILY,
                    0x00c9_1620,
                    crate::havok::hkpworld_i::remove_entity(
                        e,
                        Ptr::new(world),
                        Ptr::new(slot.addr()),
                        Ptr::new(entity)
                    )
                );
            });
            if !memory_check(e, amount) {
                return;
            }
        }
        index -= 1;
    }
}

// Typed from 00e48300
pub fn hkp_default_world_memory_watch_dog_free_heap_memory_till_requested_amount_is_available(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let amount = e.mem.u32(this.addr() + 8);
    let world = world.addr();
    e.with_stack(4, |e, highest| {
        let mut threshold = FIRST_THRESHOLD;
        loop {
            let mut index = e.mem.i32(world + 0x2c).wrapping_sub(1);
            let mut lowest = e.mem.i32(world + 0x38).wrapping_neg();
            e.mem.set_u32(highest.addr(), 0);
            if index < lowest {
                return;
            }
            loop {
                let active = e.mem.i32(world + 0x2c);
                if index >= active {
                    index = active.wrapping_sub(1);
                    if index < lowest {
                        return;
                    }
                }
                let island = island_at(e, world, index);
                typed_call!(FAMILY,0x00e4_8290, crate::havok::scene_ops::hkpdefaultworldmemorywatchdog::hkp_default_world_memory_watch_dog_remove_objects_from_island(e, Ptr::new(island), threshold, amount, highest));
                if memory_check(e, amount) {
                    return;
                }
                lowest = e.mem.i32(world + 0x38).wrapping_neg();
                index = index.wrapping_sub(1);
                if index < lowest {
                    break;
                }
            }
            threshold = e.mem.i32(highest.addr());
            if threshold <= 0 {
                return;
            }
        }
    });
}
