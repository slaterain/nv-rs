use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PHANTOMS: u32 = 0x18;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WORLD: u32 = 0x14;
const ON_EXIT_ACTION: u32 = 0x30;
const SET_MOTION_TYPE: u32 = 0x00ca_8420;
const ARRAY_FREE: u32 = 0x00c9_0740;
const ENTITY_LESS: u32 = 0x00d0_b5d0;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const COLLECT_FLAG: u32 = 0x34;
const EARLY_DELETION_LISTENER: u32 = 0x010c_b1c4;
const EARLY_OVERLAP_LISTENER: u32 = 0x010c_925c;
const EARLY_POST_SIMULATION_LISTENER: u32 = 0x010c_cf7c;
const ENTITIES: u32 = 0x38;
const PHANTOM_KIND: u8 = 3;
const PHANTOM_SIZE: u32 = 0xe0;
const VTABLE_BORDER: u32 = 0x010c_d3c4;
const VTABLE_DELETION_LISTENER: u32 = 0x010c_d3b4;
const VTABLE_OVERLAP_LISTENER: u32 = 0x010c_d3a4;
const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010c_d394;
const WORLD_BOUNDS_MAX: u32 = 0x320;
const WORLD_BOUNDS_MIN: u32 = 0x310;
fn face(zero: u32, low: [u32; 3], high: [u32; 3]) -> [u32; 8] {
    [
        low[0], low[1], low[2], zero, high[0], high[1], high[2], zero,
    ]
}
const ZERO_F32: u32 = 0x0101_1d78;
// Typed from 00d0b570
pub fn hkp_broad_phase_border_deactivate(e: &mut Engine, this: Ptr) {
    let border = this.addr();
    let world = e.mem.u32(border + WORLD);
    if world == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c9_5800,
        crate::havok::hkpworld_l::remove_phantom_batch(
            e,
            Ptr::new(world),
            border + PHANTOMS,
            6u32 as i32
        )
    );
    for slot in 0..6 {
        let at = border + PHANTOMS + 4 * slot;
        let phantom = e.mem.u32(at);
        typed_call!(
            FAMILY,
            0x00d0_7c80,
            crate::havok::sdk::hkpphantom::hkp_phantom_remove_phantom_overlap_listener(
                e,
                Ptr::new(phantom),
                border + 0xc
            )
        );
        let phantom = e.mem.u32(at);
        e.call(REMOVE_REFERENCE, &args![phantom]);
        e.mem.set_u32(at, 0);
    }
    let world = e.mem.u32(border + WORLD);
    e.vcall(border + 8, 4, &args![world]);
    e.mem.set_u32(border + WORLD, 0);
}

// Typed from 00d0b5f0
pub fn hkp_broad_phase_border_max_position_exceeded_callback(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    let border = this.addr();
    match e.mem.u32(border + ON_EXIT_ACTION) {
        0 | 1 => {
            e.call(SET_MOTION_TYPE, &args![entity, 5u32, 1u32, 0u32]);
        }
        2 => {
            let world = e.mem.u32(border + WORLD);
            if e.mem.u32(entity.addr() + 8) == world {
                e.with_stack(4, |e, result| {
                    e.mem.set_u32(result.addr(), entity.addr());
                    typed_call!(
                        FAMILY,
                        0x00c9_1620,
                        crate::havok::hkpworld_i::remove_entity(e, Ptr::new(world), result, entity)
                    );
                });
            }
        }
        _ => {}
    }
}

// Typed from 00d0b630
pub fn collected_entities_are_sorted_handled_and_freed(e: &mut Engine, this: Ptr, _unused: u32) {
    let listener = this.addr();
    let size = e.mem.u32(listener + 0x2c) as i32;
    if size == 0 {
        return;
    }
    if size > 1 {
        let data = e.mem.u32(listener + 0x28);
        typed_call!(
            FAMILY,
            0x00e1_0760,
            crate::havok::group_ops::hkpbroadphaseborder::quick_sort_recursive_entities(
                e,
                data,
                0i32,
                size - 1i32,
                ENTITY_LESS
            )
        );
    }
    let mut index = 0u32;
    if (e.mem.u32(listener + 0x2c) as i32) > 0 {
        loop {
            let data = e.mem.u32(listener + 0x28);
            let entity = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            e.vcall(listener - 0x10, 0xc, &args![entity]);
            index += 1;
            if (index as i32) >= (e.mem.u32(listener + 0x2c) as i32) {
                break;
            }
        }
    }
    let size = e.mem.u32(listener + 0x2c);
    let data = e.mem.u32(listener + 0x28);
    e.call(ARRAY_FREE, &args![data, size, 4u32]);
    e.mem.set_u32(listener + 0x2c, 0);
}

// Typed from 00d0b6a0
pub fn an_overlap_of_a_non_body_collidable_is_ignored(e: &mut Engine, this: Ptr, event: Ptr) {
    let listener = this.addr();
    let collidable = e.mem.u32(event.addr() + 4);
    if e.mem.u8(collidable + 0x18) != 1 {
        return;
    }
    let owner = i32::from(e.mem.u8(collidable + 0x10) as i8) as u32;
    let owner = owner.wrapping_add(collidable);
    if owner == 0 {
        return;
    }
    if e.mem.u8(listener + 0x28) != 0 {
        let array = listener + 0x2c;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(
                FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    4u32 as i32
                )
            );
        }
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(4)), owner);
        e.mem
            .set_u32(array + 4, e.mem.u32(array + 4).wrapping_add(1));
        e.call(ADD_REFERENCE, &args![owner]);
        return;
    }
    e.vcall(listener - 0xc, 0xc, &args![owner]);
}

// Typed from 00d0b710
pub fn hkp_broad_phase_border_construct(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    action: u32,
    collect: u8,
) -> Ptr {
    let border = this.addr();
    e.mem.set_u16(border + 6, 1);
    e.mem.set_u32(border + 8, EARLY_DELETION_LISTENER);
    e.mem.set_u32(border + 0xc, EARLY_OVERLAP_LISTENER);
    e.mem.set_u32(border + 0x10, EARLY_POST_SIMULATION_LISTENER);
    e.mem.set_u32(border, VTABLE_BORDER);
    e.mem.set_u32(border + 8, VTABLE_DELETION_LISTENER);
    e.mem.set_u32(border + 0xc, VTABLE_OVERLAP_LISTENER);
    e.mem
        .set_u32(border + 0x10, VTABLE_POST_SIMULATION_LISTENER);
    e.mem.set_u32(border + ENTITIES, 0);
    e.mem.set_u32(border + ENTITIES + 4, 0);
    e.mem.set_u32(border + ENTITIES + 8, 0x8000_0000);
    e.mem.set_u32(border + ON_EXIT_ACTION, action);
    e.mem.set_u32(border + WORLD, world);
    e.mem.set_u8(border + COLLECT_FLAG, collect);
    e.call(ADD_REFERENCE, &args![this]);
    typed_call!(
        FAMILY,
        0x00c9_3a60,
        crate::havok::hkpworld_b::push_world_deletion_listener(e, Ptr::new(world), border + 8)
    );
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            Ptr::new(world),
            border + 0x10
        )
    );
    let low = [0, 4, 8].map(|offset| e.mem.u32(world + WORLD_BOUNDS_MIN + offset));
    let high = [0, 4, 8].map(|offset| e.mem.u32(world + WORLD_BOUNDS_MAX + offset));
    let zero = e.mem.u32(ZERO_F32);
    let faces = [
        face(zero, [high[0], low[1], low[2]], high),
        face(zero, low, [low[0], high[1], high[2]]),
        face(zero, [low[0], high[1], low[2]], high),
        face(zero, low, [high[0], low[1], high[2]]),
        face(zero, [low[0], low[1], high[2]], high),
        face(zero, low, [high[0], high[1], low[2]]),
    ];
    for (slot, words) in faces.into_iter().enumerate() {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let memory = e.vcall(allocator, 4, &args![PHANTOM_SIZE]).u32();
        e.mem.set_u16(
            memory + 4,
            u16::from_le_bytes([PHANTOM_SIZE.to_le_bytes()[0], PHANTOM_SIZE.to_le_bytes()[1]]),
        );
        let phantom = e.with_stack(0x20, |e, aabb| {
            for (index, word) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    aabb.addr() + 4 * u32::try_from(index).expect("index fits in a game word"),
                    word,
                );
            }
            typed_call!(
                FAMILY,
                0x00cf_2cb0,
                crate::havok::dispatch_ops::hkpaabbphantom::hkp_aabb_phantom_construct(
                    e,
                    Ptr::new(memory),
                    aabb,
                    0u32
                )
            )
            .addr()
        });
        e.mem.set_u8(phantom + 0x28, PHANTOM_KIND);
        typed_call!(
            FAMILY,
            0x00d0_7de0,
            crate::havok::sdk::hkpphantom::hkp_phantom_add_phantom_overlap_listener(
                e,
                Ptr::new(phantom),
                border + 0xc
            )
        );
        e.mem.set_u32(
            border + PHANTOMS + 4 * u32::try_from(slot).expect("index fits in a game word"),
            phantom,
        );
        typed_call!(
            FAMILY,
            0x00c9_36a0,
            crate::havok::hkpworld_f::add_phantom(e, Ptr::new(world), phantom)
        );
    }
    this
}

// Typed from 00e10760
pub fn quick_sort_recursive_entities(e: &mut Engine, array: u32, first: i32, last: i32, less: u32) {
    visit_quick_sort_recursive_entities(e, array, first, last, less)
}

fn visit_quick_sort_recursive_entities(
    e: &mut Engine,
    array: u32,
    first: i32,
    last: i32,
    less: u32,
) {
    let item = |e: &Engine, index: i32| {
        e.mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)))
    };
    let precedes = |e: &mut Engine, a: u32, b: u32| e.call(less, &args![a, b]).eax & 0xff != 0;
    let mut first = first;
    loop {
        let mut low = first;
        let mut high = last;
        let pivot = item(e, low.wrapping_add(high) >> 1);
        loop {
            loop {
                let candidate = item(e, low);
                if !precedes(e, candidate, pivot) {
                    break;
                }
                low += 1;
            }
            loop {
                let candidate = item(e, high);
                if !precedes(e, pivot, candidate) {
                    break;
                }
                high -= 1;
            }
            if high < low {
                break;
            }
            if high != low {
                let at_low = item(e, low);
                let at_high = item(e, high);
                e.mem
                    .set_u32(array.wrapping_add((high as u32).wrapping_mul(4)), at_low);
                e.mem
                    .set_u32(array.wrapping_add((low as u32).wrapping_mul(4)), at_high);
            }
            high -= 1;
            low += 1;
            if low > high {
                break;
            }
        }
        if first < high {
            visit_quick_sort_recursive_entities(e, array, first, high, less);
        }
        if low < last {
            first = low;
        } else {
            return;
        }
    }
}
