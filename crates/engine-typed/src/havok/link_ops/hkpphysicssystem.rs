use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTIONS: u32 = 0x20;
const BODIES: u32 = 0x08;
const CONSTRAINTS: u32 = 0x14;
const CONSTRAINT_CLONE: u32 = 0x00cf_3fa0;
const CONSTRAINT_IS_CONSTRAINED_TO_WORLD: u32 = 0x00cf_2fb0;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const NAME: u32 = 0x38;
const PHANTOMS: u32 = 0x2c;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn array_release(e: &mut Engine, array: u32) {
    let allocator = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & DONT_DEALLOCATE == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, DONT_DEALLOCATE);
}
fn array_set_size(e: &mut Engine, array: u32, size: i32) {
    let allocator = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if size < doubled { doubled } else { size };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                4u32 as i32
            )
        );
    }
    e.mem.set_i32(array + 4, size);
}
fn element(e: &Engine, array: u32, index: i32) -> u32 {
    let data = e.mem.u32(array);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}
fn index_of(e: &Engine, array: u32, value: u32) -> i32 {
    let count = e.mem.i32(array + 4);
    if count > 0 {
        let data = e.mem.u32(array);
        for index in 0..count {
            if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == value {
                return index;
            }
        }
    }
    -1
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d06720
pub fn physics_system_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let this = this.addr();
    let allocator_object = allocator(e);
    let block = e.vcall(allocator_object, 4, &args![0x44u32]).u32();
    e.mem.set_u16(block + 4, 0x44);
    let copy = typed_call!(
        FAMILY,
        0x00d0_65e0,
        crate::havok::dispatch_ops::hkpphysicssystem::physics_system_construct(e, Ptr::new(block))
    )
    .cast::<()>()
    .addr();
    e.call(STRING_PTR_ASSIGN, &args![copy + NAME, this + NAME]);
    let word = e.mem.u32(this + 0x3c);
    e.mem.set_u32(copy + 0x3c, word);
    let flag = e.mem.u8(this + 0x40);
    e.mem.set_u8(copy + 0x40, flag);
    let size = e.mem.i32(this + 0xc);
    array_set_size(e, copy + BODIES, size);
    let size = e.mem.i32(this + 0x30);
    array_set_size(e, copy + PHANTOMS, size);
    let size = e.mem.i32(this + 0x18);
    array_set_size(e, copy + CONSTRAINTS, size);
    let size = e.mem.i32(this + 0x24);
    array_set_size(e, copy + ACTIONS, size);

    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0xc) {
        let source_data = e.mem.u32(this + BODIES);
        let copy_data = e.mem.u32(copy + BODIES);
        let body = e.mem.u32(source_data.wrapping_add(4 * index));
        let cloned = e.vcall(body, 0x18, &args![]).u32();
        e.mem.set_u32(copy_data.wrapping_add(4 * index), cloned);
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0x30) {
        let source_data = e.mem.u32(this + PHANTOMS);
        let copy_data = e.mem.u32(copy + PHANTOMS);
        let phantom = e.mem.u32(source_data.wrapping_add(4 * index));
        let cloned = e.vcall(phantom, 0x2c, &args![]).u32();
        e.mem.set_u32(copy_data.wrapping_add(4 * index), cloned);
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0x18) {
        let constraint = element(e, this + CONSTRAINTS, index as i32);
        let entity_a = e.mem.u32(constraint + 0x14);
        let found = index_of(e, this + BODIES, entity_a);
        let copy_a = element(e, copy + BODIES, found);
        let to_world = e.with_stack(4, |e, out| {
            let flag_pointer = e
                .call(CONSTRAINT_IS_CONSTRAINED_TO_WORLD, &args![constraint, out])
                .u32();
            e.mem.u8(flag_pointer)
        });
        let copy_b = if to_world != 0 {
            0
        } else {
            let entity_b = e.mem.u32(constraint + 0x18);
            let found = index_of(e, this + BODIES, entity_b);
            element(e, copy + BODIES, found)
        };
        let destination = e.mem.u32(copy + CONSTRAINTS).wrapping_add(4 * index);
        let cloned = e
            .call(CONSTRAINT_CLONE, &args![constraint, copy_a, copy_b, 0u32])
            .u32();
        e.mem.set_u32(destination, cloned);
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0x24) {
        let action = element(e, this + ACTIONS, index as i32);
        if action == 0 {
            let data = e.mem.u32(copy + ACTIONS);
            e.mem.set_u32(data.wrapping_add(4 * index), 0);
        } else {
            // Four temporary arrays (data, size, capacity): the action's entities, their
            // copies, the action's phantoms and their copies.
            e.with_stack(0x30, |e, arrays| {
                let entities = arrays.addr();
                let entity_copies = arrays.addr() + 0xc;
                let phantoms = arrays.addr() + 0x18;
                let phantom_copies = arrays.addr() + 0x24;
                e.mem.set_u32(entities, 0);
                e.mem.set_u32(entities + 4, 0);
                e.mem.set_u32(entities + 8, DONT_DEALLOCATE);
                e.vcall(action, 0x10, &args![entities]);
                let count = e.mem.i32(entities + 4);
                e.mem.set_u32(entity_copies, 0);
                e.mem.set_u32(entity_copies + 4, 0);
                e.mem.set_u32(entity_copies + 8, DONT_DEALLOCATE);
                array_set_size(e, entity_copies, count);
                for position in 0..count.max(0) as u32 {
                    let entity = element(e, entities, position as i32);
                    let found = index_of(e, this + BODIES, entity);
                    let mapped = element(e, copy + BODIES, found);
                    let data = e.mem.u32(entity_copies);
                    e.mem.set_u32(data.wrapping_add(4 * position), mapped);
                }
                e.mem.set_u32(phantoms, 0);
                e.mem.set_u32(phantoms + 4, 0);
                e.mem.set_u32(phantoms + 8, DONT_DEALLOCATE);
                e.vcall(action, 0x14, &args![phantoms]);
                let count = e.mem.i32(phantoms + 4);
                e.mem.set_u32(phantom_copies, 0);
                e.mem.set_u32(phantom_copies + 4, 0);
                e.mem.set_u32(phantom_copies + 8, DONT_DEALLOCATE);
                array_set_size(e, phantom_copies, count);
                for position in 0..count.max(0) as u32 {
                    let phantom = element(e, phantoms, position as i32);
                    let found = index_of(e, this + PHANTOMS, phantom);
                    let mapped = element(e, copy + PHANTOMS, found);
                    let data = e.mem.u32(phantom_copies);
                    e.mem.set_u32(data.wrapping_add(4 * position), mapped);
                }
                let destination = e.mem.u32(copy + ACTIONS).wrapping_add(4 * index);
                let cloned = e
                    .vcall(action, 0x1c, &args![entity_copies, phantom_copies])
                    .u32();
                e.mem.set_u32(destination, cloned);
                array_release(e, phantom_copies);
                array_release(e, phantoms);
                array_release(e, entity_copies);
                array_release(e, entities);
            });
        }
        index += 1;
    }
    Ptr::new(copy)
}
