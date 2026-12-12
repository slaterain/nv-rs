use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const NO_OWNED_MEMORY: u32 = 0x8000_0000;
fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NO_OWNED_MEMORY == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(alloc, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NO_OWNED_MEMORY);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn grow_if_full(e: &mut Engine, allocator: u32, array: u32) {
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x14u32 as i32
            )
        );
    }
}
const COMPARE_PAIRS: u32 = 0x00cf_74b0;
const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;
fn run_merges(e: &mut Engine, queue: u32) {
    let pending = e.mem.u32(queue + 0x14);
    if pending == 0 {
        return;
    }
    if (pending as i32) > 1 {
        let data = e.mem.u32(queue + 0x10);
        typed_call!(FAMILY,0x00cf_8510, crate::havok::group_ops::support_91_compares_the_second_words_when_the_first_words_match::sort_20_orders_ascending_through_the_hidden_result(e, data, 0i32, pending as i32 - 1i32, COMPARE_MERGES));
    }
    if e.mem.u32(queue + 0x14) == 0 {
        return;
    }
    loop {
        let count = e.mem.u32(queue + 0x14);
        let data = e.mem.u32(queue + 0x10);
        let request = data
            .wrapping_add(count.wrapping_mul(0x14))
            .wrapping_sub(0x14);
        let first = e.mem.u32(request + 4);
        let second = e.mem.u32(request + 8);
        e.mem.set_u32(queue + 0x14, count.wrapping_sub(1));
        let world = e.mem.u32(queue + 0xc);
        let same_world = e.mem.u32(first + 8) == world && e.mem.u32(second + 8) == world;

        if same_world
            && e.mem.u8(first + 0xe8) != 5
            && e.mem.u8(second + 0xe8) != 5
            && e.mem.u32(first + 0xcc) != e.mem.u32(second + 0xcc)
        {
            let island_world = e.mem.u32(first + 8);
            typed_call!(FAMILY,0x00cb_5570, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_merge_islands(e, Ptr::new(island_world), Ptr::new(first), Ptr::new(second)));
        }
        e.call(REMOVE_REFERENCE, &args![first]);
        e.call(REMOVE_REFERENCE, &args![second]);
        if e.mem.u32(queue + 0x14) == 0 {
            break;
        }
    }
}
fn run_record(e: &mut Engine, queue: u32, record: u32, frame: u32) {
    let world = e.mem.u32(queue + 0xc);
    let a = e.mem.u32(record + 4);
    let b = e.mem.u32(record + 8);
    let in_world = |e: &Engine, object: u32| e.mem.u32(object + 8) == world;
    let release = match e.mem.u8(record) {
        1 => {
            if e.mem.u32(a + 8) == 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_14d0,
                    crate::havok::hkpworld_j::add_entity(e, Ptr::new(world), Ptr::new(a), b)
                );
            }
            Release::First
        }
        2 => {
            if in_world(e, a) {
                typed_call!(
                    FAMILY,
                    0x00c9_1620,
                    crate::havok::hkpworld_i::remove_entity(
                        e,
                        Ptr::new(world),
                        Ptr::new(frame + 0x1a),
                        Ptr::new(a)
                    )
                );
            }
            Release::First
        }
        3 => {
            if in_world(e, a) {
                typed_call!(FAMILY,0x00cb_5750, crate::havok::link_ops::hkpworldoperationutil::hkp_world_operation_util_update_entity_bp(e, Ptr::new(world), Ptr::new(a)));
            }
            Release::First
        }
        4 => {
            let kind = u32::from(e.mem.u8(record + 8));
            let first = u32::from(e.mem.u8(record + 9));
            let second = u32::from(e.mem.u8(record + 10));
            e.call(0x00ca_8420, &args![a, kind, first, second]);
            Release::First
        }
        5 => {
            e.vcall(a, 0xc, &args![b]);
            e.call(REMOVE_REFERENCE, &args![a]);
            Release::Second
        }
        6 => {
            let count = u32::from(e.mem.u16(record + 8));
            let flag = u32::from(e.mem.u8(record + 10));
            typed_call!(
                FAMILY,
                0x00c9_4bd0,
                crate::havok::hkpworld_l::add_entity_batch(
                    e,
                    Ptr::new(world),
                    a,
                    count as i32,
                    flag as i32
                )
            );
            release_batch(e, a, u32::from(e.mem.u16(record + 8)));
            Release::Nothing
        }
        7 => {
            let count = u32::from(e.mem.u16(record + 8));
            typed_call!(
                FAMILY,
                0x00c9_51b0,
                crate::havok::hkpworld_k::remove_entity_batch(e, Ptr::new(world), a, count as i32)
            );
            release_batch(e, a, u32::from(e.mem.u16(record + 8)));
            Release::Nothing
        }
        8 => {
            if e.mem.u32(a + 8) == 0 {
                let first_body = e.mem.u32(a + 0x14);
                if in_world(e, first_body) {
                    let second_body = e.mem.u32(a + 0x18);
                    if in_world(e, second_body) {
                        typed_call!(
                            FAMILY,
                            0x00c9_7d30,
                            crate::havok::hkpworld_h::add_constraint(e, Ptr::new(world), a)
                        );
                    }
                }
            }
            Release::First
        }
        9 => {
            if e.mem.u32(a + 8) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_7e80,
                    crate::havok::hkpworld_g::remove_constraint(
                        e,
                        Ptr::new(world),
                        Ptr::new(frame + 0x1b),
                        a
                    )
                );
            }
            Release::First
        }
        10 => {
            if e.mem.u32(a + 8) == 0 {
                add_action_if_all_in_world(e, world, a, frame + 0x28);
            }
            Release::First
        }
        11 => {
            if e.mem.u32(a + 0xc) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_7f50,
                    crate::havok::hkpworld_c::remove_action(e, Ptr::new(world), a)
                );
            }
            Release::First
        }
        13 => {
            if e.mem.u32(a + 8) == 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_36a0,
                    crate::havok::hkpworld_f::add_phantom(e, Ptr::new(world), a)
                );
            }
            Release::First
        }
        14 => {
            if in_world(e, a) {
                typed_call!(
                    FAMILY,
                    0x00c9_2c70,
                    crate::havok::hkpworld_h::remove_phantom(e, Ptr::new(world), a)
                );
            }
            Release::First
        }
        15 => {
            let count = u32::from(e.mem.u16(record + 8));
            typed_call!(
                FAMILY,
                0x00c9_54e0,
                crate::havok::hkpworld_j::add_phantom_batch(e, Ptr::new(world), a, count as i32)
            );
            release_batch(e, a, u32::from(e.mem.u16(record + 8)));
            Release::Nothing
        }
        16 => {
            let count = u32::from(e.mem.u16(record + 8));
            typed_call!(
                FAMILY,
                0x00c9_5800,
                crate::havok::hkpworld_l::remove_phantom_batch(e, Ptr::new(world), a, count as i32)
            );
            release_batch(e, a, u32::from(e.mem.u16(record + 8)));
            Release::Nothing
        }
        17 => {
            if in_world(e, a) {
                typed_call!(
                    FAMILY,
                    0x00d0_7ec0,
                    crate::havok::service_ops::hkpphantom::hkp_phantom_update_broad_phase(
                        e,
                        Ptr::new(a),
                        Ptr::new(b)
                    )
                );
            }
            e.call(REMOVE_REFERENCE, &args![a]);
            if b != 0 {
                let alloc = allocator(e);
                e.vcall(alloc, 8, &args![b, 0x20u32]);
            }
            Release::Nothing
        }
        18 => {
            if in_world(e, a) {
                let first = u32::from(e.mem.u8(record + 8));
                let second = u32::from(e.mem.u8(record + 9));
                typed_call!(
                    FAMILY,
                    0x00c9_46e0,
                    crate::havok::hkpworld_k::update_collision_filter_on_entity(
                        e,
                        Ptr::new(world),
                        a,
                        first as i32,
                        second
                    )
                );
            }
            Release::First
        }
        19 => {
            if in_world(e, a) && in_world(e, b) {
                typed_call!(
                    FAMILY,
                    0x00c9_13b0,
                    crate::havok::hkpworld_f::reenable_collision_between_entity_pair(
                        e,
                        Ptr::new(world),
                        Ptr::new(a),
                        Ptr::new(b)
                    )
                );
            }
            e.call(REMOVE_REFERENCE, &args![a]);
            Release::Second
        }
        20 => {
            if in_world(e, a) {
                let flag = u32::from(e.mem.u8(record + 8));
                typed_call!(
                    FAMILY,
                    0x00c9_44a0,
                    crate::havok::hkpworld_f::update_collision_filter_on_phantom(
                        e,
                        Ptr::new(world),
                        a,
                        flag
                    )
                );
            }
            Release::First
        }
        21 => {
            let first = u32::from(e.mem.u8(record + 1));
            let second = u32::from(e.mem.u8(record + 2));
            typed_call!(
                FAMILY,
                0x00c9_6ff0,
                crate::havok::hkpworld_k::update_collision_filter_on_world(
                    e,
                    Ptr::new(world),
                    first as i32,
                    second
                )
            );
            Release::Nothing
        }
        22 => {
            e.call(UPDATE_WARPED_BODY, &args![a]);
            Release::First
        }
        23 => {
            activate_batch(e, world, record);
            Release::Nothing
        }
        24 => {
            typed_call!(
                FAMILY,
                0x00ca_8860,
                crate::havok::world::body_set_position_and_rotation(
                    e,
                    Ptr::new(a),
                    Ptr::new(b),
                    Ptr::new(b + 0x10)
                )
            );
            let alloc = allocator(e);
            e.vcall(alloc, 8, &args![b, 0x20u32]);
            Release::First
        }
        25 => {
            let vector = operation_vector(e, record + 8, frame + 0x40);
            typed_call!(
                FAMILY,
                0x0056_16d0,
                crate::havok::keyframe::rigid_set_linear_velocity(e, Ptr::new(a), Ptr::new(vector))
            );
            Release::First
        }
        26 => {
            let vector = operation_vector(e, record + 8, frame + 0x50);
            typed_call!(
                FAMILY,
                0x0056_1800,
                crate::havok::keyframe::rigid_set_angular_velocity(
                    e,
                    Ptr::new(a),
                    Ptr::new(vector)
                )
            );
            Release::First
        }
        27 | 29 => {
            let (slot, at) = if e.mem.u8(record) == 27 {
                (0x4c, frame + 0x60)
            } else {
                (0x54, frame + 0x70)
            };
            let vector = operation_vector(e, record + 8, at);
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(a))
            );
            e.vcall(a + 0xe0, slot, &args![vector]);
            Release::First
        }
        28 => {
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(a))
            );
            e.vcall(a + 0xe0, 0x50, &args![b + 0x10, b]);
            let alloc = allocator(e);
            e.vcall(alloc, 8, &args![b, 0x20u32]);
            Release::First
        }
        32 => {
            typed_call!(
                FAMILY,
                0x00c9_3c30,
                crate::havok::hkpworld_e::activate_region(e, Ptr::new(world), a)
            );
            let alloc = allocator(e);
            e.vcall(alloc, 8, &args![a, 0x20u32]);
            Release::Nothing
        }
        33 => {
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(a))
            );
            Release::First
        }
        34 => {
            if in_world(e, a) {
                typed_call!(
                    FAMILY,
                    0x00c9_c240,
                    crate::havok::sdk::hkpentity::hkp_entity_deactivate(e, Ptr::new(a))
                );
            }
            Release::First
        }
        35 => {
            let flag = u32::from(e.mem.u8(record + 12));
            typed_call!(FAMILY,0x00d8_7c20, crate::havok::sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::picks_slot_8_for_a_set_flag_and_slot_4_otherwise(e, Ptr::new(a), b, flag.to_le_bytes()[0]); words a,b,flag);
            e.call(REMOVE_REFERENCE, &args![a]);
            Release::Second
        }
        36 => {
            e.vcall(a, 0xc, &args![b]);
            Release::First
        }
        _ => Release::Nothing,
    };
    match release {
        Release::Nothing => {}
        Release::First => {
            e.call(REMOVE_REFERENCE, &args![a]);
        }
        Release::Second => {
            e.call(REMOVE_REFERENCE, &args![b]);
        }
    }
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
const COMPARE_MERGES: u32 = 0x00cf_74e0;
const UPDATE_WARPED_BODY: u32 = 0x00ca_8700;
fn activate_batch(e: &mut Engine, world: u32, record: u32) {
    let array = e.mem.u32(record + 4);
    let total = u32::from(e.mem.u16(record + 8));
    let mut remaining = total;
    let mut last = array.wrapping_add(total * 4).wrapping_sub(4);
    let mut scan = last;
    while scan >= array {
        let object = e.mem.u32(scan);
        if e.mem.u32(object + 8) != world {
            let other = e.mem.u32(last);
            e.mem.set_u32(scan, other);
            e.mem.set_u32(last, object);
            last = last.wrapping_sub(4);
            remaining -= 1;
        }
        scan = scan.wrapping_sub(4);
    }
    if remaining != 0 {
        let flag = u32::from(e.mem.u8(record + 10));
        let manager = e.mem.u32(world + 8);
        e.vcall(manager, 0x30, &args![array, remaining, world, flag]);
    }
    let end = array.wrapping_add(u32::from(e.mem.u16(record + 8)) * 4);
    let mut cursor = array;
    while cursor < end {
        let object = e.mem.u32(cursor);
        cursor += 4;
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    let alloc = allocator(e);
    let count = u32::from(e.mem.u16(record + 8));
    e.vcall(alloc, 8, &args![array, count * 4]);
}
fn add_action_if_all_in_world(e: &mut Engine, world: u32, action: u32, entities: u32) {
    e.mem.set_u32(entities, 0);
    e.mem.set_u32(entities + 4, 0);
    e.mem.set_u32(entities + 8, NO_OWNED_MEMORY);
    e.vcall(action, 0x10, &args![entities]);
    let count = e.mem.u32(entities + 4) as i32;
    let mut all_in_world = true;
    let mut index = 0;
    while index < count {
        let entity = e.mem.u32(e.mem.u32(entities) + 4 * index as u32);
        if e.mem.u32(entity + 8) != world {
            all_in_world = false;
            break;
        }
        index += 1;
    }
    if all_in_world {
        typed_call!(
            FAMILY,
            0x00c9_7370,
            crate::havok::hkpworld_i::add_action(e, Ptr::new(world), action)
        );
    }
    let alloc = allocator(e);
    e.mem.set_u32(entities + 4, 0);
    let capacity_flags = e.mem.u32(entities + 8);
    if (capacity_flags as i32) >= 0 {
        let bytes = (capacity_flags & CAPACITY_MASK) * 4;
        let data = e.mem.u32(entities);
        e.vcall(alloc, 0x10, &args![data, bytes]);
    }
}
fn operation_vector(e: &mut Engine, words: u32, block: u32) -> u32 {
    for lane in 0..3 {
        let value = e.mem.u32(words + 4 * lane);
        e.mem.set_u32(block + 4 * lane, value);
    }
    let fourth = e.mem.u32(VECTOR_FOURTH_LANE);
    e.mem.set_u32(block + 12, fourth);
    block
}
fn release_batch(e: &mut Engine, array: u32, count: u32) {
    e.call(RELEASE_BATCH, &args![array, count, 4u32]);
    let alloc = allocator(e);
    e.vcall(alloc, 8, &args![array, count * 4]);
}
const RELEASE_BATCH: u32 = 0x00c9_0740;
const VECTOR_FOURTH_LANE: u32 = 0x0101_1d78;
fn swap_elements(e: &mut Engine, base: u32, i: i32, j: i32, size: u32) {
    let first = base.wrapping_add((i as u32).wrapping_mul(size));
    let second = base.wrapping_add((j as u32).wrapping_mul(size));
    let first_bytes = e.mem.bytes(first, size);
    let second_bytes = e.mem.bytes(second, size);
    e.mem.write(first, &second_bytes);
    e.mem.write(second, &first_bytes);
}
fn compare_flag(e: &mut Engine, compare: u32, result: u32, a: u32, b: u32) -> bool {
    let flag = e.call(compare, &args![result, a, b]).u32();
    e.mem.u8(flag) != 0
}
// Typed from 00cf74b0
pub fn compares_the_second_words_when_the_first_words_match(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
) -> u32 {
    let first_object = e.mem.u32(first.addr());
    let second_object = e.mem.u32(second.addr());
    if first_object == second_object {
        let first_key = e.mem.u32(first.addr().wrapping_add(8));
        let second_key = e.mem.u32(second.addr().wrapping_add(8));
        return u32::from(second_key < first_key);
    }
    let first_key = e.mem.u32(first_object.wrapping_add(0xd4));
    let second_key = e.mem.u32(second_object.wrapping_add(0xd4));
    u32::from(first_key < second_key)
}

// Typed from 00cf74e0
pub fn decides_by_the_first_keys(e: &mut Engine, out: Ptr, first: Ptr, second: Ptr) -> u32 {
    let key = |e: &Engine, record: u32, offset: u32| -> u32 {
        let object = e.mem.u32(record.wrapping_add(offset));
        let group = e.mem.u32(object.wrapping_add(0xcc));
        u32::from(e.mem.u16(group.wrapping_add(0x20)))
    };
    let first_key = key(e, first.addr(), 4);
    let second_key = key(e, second.addr(), 4);
    let less = if first_key < second_key {
        true
    } else if first_key != second_key {
        false
    } else {
        key(e, first.addr(), 8) < key(e, second.addr(), 8)
    };
    e.mem.set_u8(out.addr(), u8::from(less));
    out.addr()
}

// Typed from 00cf7540
pub fn a_pair_is_queued_under_the_lock(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    let queue = this.addr();
    typed_call!(FAMILY,0x00c9_0490, crate::havok::dispatch_ops::hkreferencedobject::lock_enter_takes_the_critical_section_once_and_recurses(e));
    let world = e.mem.u32(queue + 0xc);
    let pending = e.mem.u32(world + 0x90);
    e.mem.set_u32(world + 0x90, pending.wrapping_add(1));
    let array = queue + 0x1c;
    let alloc = allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(alloc), Ptr::new(array), 0x10u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let record = size.wrapping_shl(4).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(record + 8, c);
    e.mem.set_u32(record, a);
    e.mem.set_u32(record + 4, b);
    e.mem.set_u32(record + 0xc, d);
    e.call(ADD_REFERENCE, &args![a]);
    e.call(ADD_REFERENCE, &args![b]);
    typed_call!(
        FAMILY,
        0x00c9_04e0,
        crate::havok::dispatch_ops::hkreferencedobject::lock_leave_releases_at_depth_zero(e)
    );
}

// Typed from 00cf75c0
pub fn a_pair_is_queued_under_the_lock_ov2(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    let base = this.addr();
    for array in [0x0, 0x10, 0x1c] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32(base + array + 4, 0);
        e.mem.set_u32(base + array + 8, NO_OWNED_MEMORY);
    }
    e.mem.set_u32(base + 0xc, world);
    this
}

// Typed from 00cf75f0
pub fn constructor_and_destructor_of_the_queue(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    empty_array(e, base + 0x1c, 0x10);
    empty_array(e, base + 0x10, 0x14);
    empty_array(e, base, 0x14);
}

// Typed from 00cf7690
pub fn execute_object_calls_collision_updates_and_activation(e: &mut Engine, this: Ptr, op: Ptr) {
    let queue = this.addr();
    typed_call!(FAMILY,0x00c9_0490, crate::havok::dispatch_ops::hkreferencedobject::lock_enter_takes_the_critical_section_once_and_recurses(e));
    let alloc = allocator(e);
    grow_if_full(e, alloc, queue);
    let slot = e
        .mem
        .u32(queue)
        .wrapping_add(e.mem.u32(queue + 4).wrapping_mul(0x14));
    if slot != 0 {
        e.mem.set_u8(slot, 0);
    }
    let size = e.mem.u32(queue + 4);
    let data = e.mem.u32(queue);
    e.mem.set_u32(queue + 4, size.wrapping_add(1));
    let world = e.mem.u32(queue + 0xc);
    let pending = e.mem.u32(world + 0x8c);
    e.mem.set_u32(world + 0x8c, pending.wrapping_add(1));
    let record = data.wrapping_add(size.wrapping_mul(0x14));
    for word in 0..5 {
        let value = e.mem.u32(op.addr() + 4 * word);
        e.mem.set_u32(record + 4 * word, value);
    }
    let a = e.mem.u32(record + 4);
    let b = e.mem.u32(record + 8);
    match e.mem.u8(record) {
        1..=4 | 8..=11 | 13 | 14 | 18 | 20 | 22 | 24..=29 | 33 | 34 | 36 => {
            e.call(ADD_REFERENCE, &args![a]);
        }
        5 | 19 | 35 => {
            e.call(ADD_REFERENCE, &args![a]);
            e.call(ADD_REFERENCE, &args![b]);
        }
        6 | 7 | 15 | 16 | 23 => {
            let count = u32::from(e.mem.u16(op.addr() + 8));
            let alloc = allocator(e);
            let buffer = e.vcall(alloc, 4, &args![count * 4]).u32();
            e.mem.set_u32(record + 4, buffer);
            let source = e.mem.u32(op.addr() + 4);
            typed_call!(
                FAMILY,
                0x00cb_1260,
                crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
                    e,
                    Ptr::new(buffer),
                    Ptr::new(source),
                    count * 4
                )
            );
            let count = u32::from(e.mem.u16(record + 8));
            let end = buffer.wrapping_add(count * 4);
            let mut cursor = buffer;
            while cursor < end {
                let object = e.mem.u32(cursor);
                cursor += 4;
                e.call(ADD_REFERENCE, &args![object]);
            }
        }
        12 => {
            e.call(ADD_REFERENCE, &args![a]);
            e.call(ADD_REFERENCE, &args![b]);
            let second = queue + 0x10;
            let alloc = allocator(e);
            grow_if_full(e, alloc, second);
            let target = e
                .mem
                .u32(second)
                .wrapping_add(e.mem.u32(second + 4).wrapping_mul(0x14));
            if target != 0 {
                for word in 0..5 {
                    let value = e.mem.u32(record + 4 * word);
                    e.mem.set_u32(target + 4 * word, value);
                }
            }
            let second_size = e.mem.u32(second + 4);
            e.mem.set_u32(second + 4, second_size.wrapping_add(1));
            let first_size = e.mem.u32(queue + 4);
            e.mem.set_u32(queue + 4, first_size.wrapping_sub(1));
        }
        17 => {
            e.call(ADD_REFERENCE, &args![a]);
            let alloc = allocator(e);
            let copy = e.vcall(alloc, 4, &args![0x20u32]).u32();
            if copy != 0 {
                let source = e.mem.u32(op.addr() + 8);
                for word in 0..8 {
                    let value = e.mem.u32(source + 4 * word);
                    e.mem.set_u32(copy + 4 * word, value);
                }
                e.mem.set_u32(record + 8, copy);
            } else {
                e.mem.set_u32(record + 8, 0);
            }
        }
        30 | 31 => {
            if e.mem.u8(record) == 30 {
                e.call(ADD_REFERENCE, &args![a]);
            } else {
                e.call(REMOVE_REFERENCE, &args![a]);
            }
            let size = e.mem.u32(queue + 4);
            e.mem.set_u32(queue + 4, size.wrapping_sub(1));
            let pending = e.mem.u32(world + 0x8c);
            e.mem.set_u32(world + 0x8c, pending.wrapping_sub(1));
        }
        _ => {}
    }
    typed_call!(
        FAMILY,
        0x00c9_04e0,
        crate::havok::dispatch_ops::hkreferencedobject::lock_leave_releases_at_depth_zero(e)
    );
}

// Typed from 00cf7ae0
pub fn flush_pairs_sorts_calls_the_listeners_and_releases(e: &mut Engine, this: Ptr) {
    // The exe's frame (`SUB ESP,0x14`, four pushes): 0x24 bytes, the swapped-out array at +0x18
    // (00cf7afc..00cf7b04), the listener's answer byte at +0x13 (00cf7b82).
    e.with_stack(0x24, |e, frame| {
        let frame = frame.addr();
        let queue = this.addr();
        while e.mem.u32(queue + 0x20) != 0 {
            let local = frame + 0x18;
            e.mem.set_u32(local, 0);
            e.mem.set_u32(local + 4, 0);
            e.mem.set_u32(local + 8, NO_OWNED_MEMORY);
            typed_call!(FAMILY,0x00d9_ec10, crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(e, Ptr::new(local), Ptr::new(queue + 0x1c)));
            let world = e.mem.u32(queue + 0xc);
            e.mem.set_u32(world + 0x90, 0);
            let alloc = allocator(e);
            let capacity = e.mem.u32(queue + 0x24) & CAPACITY_MASK;
            if (capacity as i32) < 0x10 {
                let doubled = (capacity as i32).wrapping_add(capacity as i32);
                let wanted = if doubled > 0x10 { doubled } else { 0x10 };
                typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(alloc), Ptr::new(queue + 0x1c), wanted, 0x10u32 as i32));
            }
            let count = e.mem.u32(local + 4) as i32;
            if count > 1 {
                let data = e.mem.u32(local);
                typed_call!(FAMILY,0x00cf_83c0, crate::havok::group_ops::support_91_compares_the_second_words_when_the_first_words_match::sort_16_orders_ascending_and_moves_whole_elements(e, data, 0i32, count - 1i32, COMPARE_PAIRS));
            }
            let flag = frame + 0x13;
            for index in 0..count.max(0) as u32 {
                let item = e.mem.u32(local) + index * 16;
                e.mem.set_u8(flag, 0);
                let first = e.mem.u32(item);
                let listener = e.mem.u32(item + 4);
                e.vcall(listener, 0xc, &args![first, flag]);
            }
            typed_call!(FAMILY,0x00c9_0490, crate::havok::dispatch_ops::hkreferencedobject::lock_enter_takes_the_critical_section_once_and_recurses(e));
            for index in 0..count.max(0) as u32 {
                let item = e.mem.u32(local) + index * 16;
                let first = e.mem.u32(item);
                let listener = e.mem.u32(item + 4);
                e.call(REMOVE_REFERENCE_UNCHECKED, &args![first]);
                e.call(REMOVE_REFERENCE_UNCHECKED, &args![listener]);
            }
            typed_call!(FAMILY,0x00c9_04e0, crate::havok::dispatch_ops::hkreferencedobject::lock_leave_releases_at_depth_zero(e));
            let alloc = allocator(e);
            e.mem.set_u32(local + 4, 0);
            let capacity_flags = e.mem.u32(local + 8);
            if (capacity_flags as i32) >= 0 {
                let bytes = (capacity_flags & CAPACITY_MASK) << 4;
                let data = e.mem.u32(local);
                e.vcall(alloc, 0x10, &args![data, bytes]);
            }
        }
    })
}

// Typed from 00cf7c10
pub fn execute_runs_entity_operations_and_releases_their_objects(e: &mut Engine, this: Ptr) {
    visit_execute_runs_entity_operations_and_releases_their_objects(e, this)
}

fn visit_execute_runs_entity_operations_and_releases_their_objects(e: &mut Engine, this: Ptr) {
    // The exe aligns ESP, then `SUB ESP,0x84` and three pushes: a 0x90-byte frame with the
    // swapped-out array at +0x34 (00cf7c29), the answer bytes at +0x1a and +0x1b, the action's
    // entity array at +0x28 and the operation vectors at +0x40..+0x70 (see `run_record`).
    with_aligned_frame(e, 0x90, |e, frame| {
        let queue = this.addr();
        typed_call!(FAMILY,0x00c9_0490, crate::havok::dispatch_ops::hkreferencedobject::lock_enter_takes_the_critical_section_once_and_recurses(e));
        let local = frame + 0x34;
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, NO_OWNED_MEMORY);
        typed_call!(
            FAMILY,
            0x00d9_ec10,
            crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                e,
                Ptr::new(local),
                Ptr::new(queue)
            )
        );
        let world = e.mem.u32(queue + 0xc);
        let nesting = e.mem.u32(world + 0xa4);
        e.mem.set_u32(world + 0xa4, nesting.wrapping_add(1));
        run_merges(e, queue);
        let count = e.mem.u32(local + 4) as i32;
        if count > 0 {
            let mut record = e.mem.u32(local);
            for _ in 0..count {
                run_record(e, queue, record, frame);
                if e.mem.u32(queue + 4) != 0 {
                    visit_execute_runs_entity_operations_and_releases_their_objects(e, this);
                }
                record = record.wrapping_add(0x14);
            }
        }
        typed_call!(
            FAMILY,
            0x00d9_ec10,
            crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                e,
                Ptr::new(local),
                Ptr::new(queue)
            )
        );
        e.mem.set_u32(queue + 4, 0);
        let world = e.mem.u32(queue + 0xc);
        let nesting = e.mem.u32(world + 0xa4);
        e.mem.set_u32(world + 0xa4, nesting.wrapping_sub(1));
        typed_call!(
            FAMILY,
            0x00c9_04e0,
            crate::havok::dispatch_ops::hkreferencedobject::lock_leave_releases_at_depth_zero(e)
        );
        let alloc = allocator(e);
        let capacity_flags = e.mem.u32(local + 8);
        if (capacity_flags as i32) >= 0 {
            let bytes = (capacity_flags & CAPACITY_MASK).wrapping_mul(0x14);
            let data = e.mem.u32(local);
            e.vcall(alloc, 0x10, &args![data, bytes]);
        }
    })
}

// Typed from 00cf83c0
pub fn sort_16_orders_ascending_and_moves_whole_elements(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    compare: u32,
) {
    visit_sort_16_orders_ascending_and_moves_whole_elements(e, base, lo, hi, compare)
}

fn visit_sort_16_orders_ascending_and_moves_whole_elements(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    compare: u32,
) {
    // The exe aligns ESP, then `SUB ESP,0x24` and three pushes: a 0x30-byte frame, the pivot
    // element copied to +0x10 (00cf83eb..00cf8406).
    with_aligned_frame(e, 0x30, |e, frame| {
        let mut lo = lo;
        let pivot = frame + 0x10;
        loop {
            let middle = (lo.wrapping_add(hi)) >> 1;
            let source = base.wrapping_add((middle as u32) << 4);
            let bytes = e.mem.bytes(source, 16);
            e.mem.write(pivot, &bytes);
            let mut i = lo;
            let mut j = hi;
            loop {
                let mut left = base.wrapping_add((i as u32) << 4);
                while e.call(compare, &args![left, pivot]).u8() != 0 {
                    left = left.wrapping_add(0x10);
                    i = i.wrapping_add(1);
                }
                let mut right = base.wrapping_add((j as u32) << 4);
                while e.call(compare, &args![pivot, right]).u8() != 0 {
                    right = right.wrapping_sub(0x10);
                    j = j.wrapping_sub(1);
                }
                if j < i {
                    break;
                }
                if j != i {
                    swap_elements(e, base, i, j, 16);
                }
                j = j.wrapping_sub(1);
                i = i.wrapping_add(1);
                if i > j {
                    break;
                }
            }
            if lo < j {
                visit_sort_16_orders_ascending_and_moves_whole_elements(e, base, lo, j, compare);
            }
            if i < hi {
                lo = i;
            } else {
                break;
            }
        }
    })
}

// Typed from 00cf8510
pub fn sort_20_orders_ascending_through_the_hidden_result(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    compare: u32,
) {
    visit_sort_20_orders_ascending_through_the_hidden_result(e, base, lo, hi, compare)
}

fn visit_sort_20_orders_ascending_through_the_hidden_result(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    compare: u32,
) {
    // The exe aligns ESP, then `SUB ESP,0x54` and three pushes: a 0x60-byte frame, the pivot
    // element copied to +0x40 (00cf853b..00cf8566), the comparison's answer byte at +0x1a
    // (00cf8570).
    with_aligned_frame(e, 0x60, |e, frame| {
        let mut lo = lo;
        let pivot = frame + 0x40;
        let result = frame + 0x1a;
        loop {
            let middle = (lo.wrapping_add(hi)) >> 1;
            let source = base.wrapping_add((middle as u32).wrapping_mul(0x14));
            let bytes = e.mem.bytes(source, 0x14);
            e.mem.write(pivot, &bytes);
            let mut i = lo;
            let mut j = hi;
            loop {
                let mut left = base.wrapping_add((i as u32).wrapping_mul(0x14));
                while compare_flag(e, compare, result, left, pivot) {
                    left = left.wrapping_add(0x14);
                    i = i.wrapping_add(1);
                }
                let mut right = base.wrapping_add((j as u32).wrapping_mul(0x14));
                while compare_flag(e, compare, result, pivot, right) {
                    right = right.wrapping_sub(0x14);
                    j = j.wrapping_sub(1);
                }
                if j < i {
                    break;
                }
                if j != i {
                    swap_elements(e, base, i, j, 0x14);
                }
                j = j.wrapping_sub(1);
                i = i.wrapping_add(1);
                if i > j {
                    break;
                }
            }
            if lo < j {
                visit_sort_20_orders_ascending_through_the_hidden_result(e, base, lo, j, compare);
            }
            if i < hi {
                lo = i;
            } else {
                break;
            }
        }
    })
}

// Typed from 00cf8690
pub fn copies_and_float_helpers(e: &mut Engine, destination: Ptr, source: Ptr) {
    for word in 0..8 {
        let value = e.mem.u32(source.addr() + 4 * word);
        e.mem.set_u32(destination.addr() + 4 * word, value);
    }
}

// Typed from 00cf86e0
pub fn copies_and_float_helpers_ov2(e: &mut Engine, this: Ptr, value: f32) {
    let base = this.addr();
    let current = x87_load32(e.mem.u32(base + 0x14));
    let sum = rounded(current + x87_m32(value.to_bits()));
    e.mem.set_u32(base + 0x20, store_float(sum));
}

// Typed from 00cf86f0
pub fn copies_and_float_helpers_ov3(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let first = x87_load32(e.mem.u32(base + 0x14));
    let second = x87_load32(e.mem.u32(base + 0x20));
    second == first
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Release {
    Nothing,
    First,
    Second,
}
