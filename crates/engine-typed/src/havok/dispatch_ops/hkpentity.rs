use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
const ENTITY_SHAPE: u32 = 0x10;
const ENTITY_WORLD: u32 = 0x08;
fn small_array_remove(e: &mut Engine, array: u32, listener: u32) {
    let count = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    if count != 0 {
        for index in 0..count {
            if e.mem.u32(data + index * 4) == listener {
                e.mem.set_u32(data + index * 4, 0);
                return;
            }
        }
    }
    e.mem.set_u32(data.wrapping_sub(4), 0);
}
const ENTITY_SLAVES_SIZE: u32 = 0xb8;
fn array_slot(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(4))
}
fn constraint_less(e: &mut Engine, a: u32, b: u32, owner: u32) -> bool {
    let key_a = e.mem.u32(a + 0x34);
    let key_b = e.mem.u32(b + 0x34);
    if key_a != key_b {
        return key_a < key_b;
    }
    let other_a = e.mem.u32(a + 0x18) ^ e.mem.u32(a + 0x14) ^ owner;
    let other_b = e.mem.u32(b + 0x18) ^ e.mem.u32(b + 0x14) ^ owner;
    e.mem.u32(other_a + 0xd4) < e.mem.u32(other_b + 0xd4)
}
fn small_array_free_block(e: &mut Engine, array: u32, element_size: u32) {
    let capacity = u32::from(e.mem.u16(array + 6));
    if capacity & 0x8000 == 0 {
        let data = e.mem.u32(array);
        let allocator = router_allocator(e);
        e.vcall(
            allocator,
            8,
            &args![data, (capacity & 0x3fff) * element_size],
        );
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
const WORLD_OBJECT_VTABLE: u32 = 0x010c_6f64;
fn big_array_release(e: &mut Engine, array: u32, element_shift: u32) {
    let allocator = router_allocator(e);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff) << element_shift],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00c9bfa0
pub fn hkp_entity_update_cached_aabb(e: &mut Engine, this: Ptr) {
    let world = e.mem.u32(this.addr() + ENTITY_WORLD);
    if world != 0 && e.mem.u32(this.addr() + ENTITY_SHAPE) != 0 {
        let input = e.mem.u32(world + 0x78);
        e.with_stack(4, |e, list| {
            e.mem.set_u32(list.addr(), this.addr());
            e.call(ENTITY_BATCH_RECALC_AABB, &args![input, list, 1u32]);
        });
    }
}

// Typed from 00c9c140
pub fn listener_removal_nulls_the_first_match_or_the_element_before_the_data(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    small_array_remove(e, this.addr() + 0x200, listener);
}

// Typed from 00c9c380
pub fn constraint_count_and_lookup_span_masters_then_slaves(e: &mut Engine, this: Ptr) -> i32 {
    let masters = i32::from(e.mem.u16(this.addr() + 0xb0));
    masters.wrapping_add(e.mem.i32(this.addr() + ENTITY_SLAVES_SIZE))
}

// Typed from 00c9d250
pub fn hk_algorithm_quick_sort_recursive_cmp_less_constraint(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    owner: u32,
) {
    visit_hk_algorithm_quick_sort_recursive_cmp_less_constraint(e, array, low, high, owner)
}

fn visit_hk_algorithm_quick_sort_recursive_cmp_less_constraint(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    owner: u32,
) {
    let mut low = low;
    loop {
        let pivot = e.mem.u32(array_slot(array, (low + high) >> 1));
        let mut left = low;
        let mut right = high;
        loop {
            loop {
                let item = e.mem.u32(array_slot(array, left));
                if !constraint_less(e, item, pivot, owner) {
                    break;
                }
                left += 1;
            }
            loop {
                let item = e.mem.u32(array_slot(array, right));
                if !constraint_less(e, pivot, item, owner) {
                    break;
                }
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let from_right = e.mem.u32(array_slot(array, right));
                let from_left = e.mem.u32(array_slot(array, left));
                e.mem.set_u32(array_slot(array, right), from_left);
                e.mem.set_u32(array_slot(array, left), from_right);
            }
            left += 1;
            right -= 1;
            if left > right {
                break;
            }
        }
        if low < right {
            visit_hk_algorithm_quick_sort_recursive_cmp_less_constraint(
                e, array, low, right, owner,
            );
        }
        low = left;
        if low >= high {
            return;
        }
    }
}

// Typed from 00c9d340
pub fn listener_block_destructor_frees_the_second_array_then_the_first(e: &mut Engine, this: Ptr) {
    small_array_free_block(e, this.addr() + 8, 4);
    small_array_free_block(e, this.addr(), 4);
}

// Typed from 00c9d3b0
pub fn hkp_world_object_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, WORLD_OBJECT_VTABLE);
    let first = e.mem.u32(me + 0x10);
    if first != 0 {
        e.call(REFERENCED_OBJECT_RELEASE, &args![first]);
    }
    let second = e.mem.u32(me + 0x84);
    if second != 0 {
        e.call(REFERENCED_OBJECT_RELEASE, &args![second]);
    }
    big_array_release(e, me + 0x78, 4);
    e.call(STRING_PTR_DESTRUCT, &args![me + 0x74]);
    big_array_release(e, me + 0x60, 3);
    e.mem.set_u32(me, BASE_OBJECT_VTABLE);
}
