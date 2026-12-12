use super::{load_vec, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const LARGEST_NEGATIVE: u32 = 0x0104_e148;
const LARGEST_POSITIVE: u32 = 0x0104_da48;
const PROFILE_ISLAND_VIEWER: u32 = 0x010d_1a34;
const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;
fn grow_display_boxes(e: &mut Engine, array: u32, wanted: i32) {
    if wanted <= e.mem.i32(array + 4) {
        return;
    }
    reserve_array(e, 0x10, array, wanted, 0x80);
    let surplus = e.mem.i32(array + 4).wrapping_sub(wanted);
    let mut element = (wanted as u32)
        .wrapping_shl(7)
        .wrapping_add(e.mem.u32(array));
    for _ in 0..surplus.max(0) {
        e.vcall(element, 0, &args![0u32]);
        element = element.wrapping_add(0x80);
    }
    let size = e.mem.u32(array + 4);
    let missing = wanted.wrapping_sub(size as i32);
    let mut element = size.wrapping_shl(7).wrapping_add(e.mem.u32(array));
    for _ in 0..missing.max(0) {
        if element != 0 {
            typed_call!(
                FAMILY,
                0x00de_1210,
                crate::havok::sdk::hkdisplayaabb::hk_display_aabb_construct(e, Ptr::new(element))
            );
        }
        element = element.wrapping_add(0x80);
    }
    e.mem.set_i32(array + 4, wanted);
}
fn init_frame_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn release_frame_array(e: &mut Engine, allocator_field: u32, array: u32, shift: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + allocator_field);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff) << shift],
        );
    }
}
fn reserve_array(e: &mut Engine, allocator_field: u32, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + allocator_field);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}
fn set_island_box(e: &mut Engine, world: u32, island: u32, display_box: u32, scratch: u32) {
    let largest_positive = e.global::<f32>(LARGEST_POSITIVE);
    let largest_negative = e.global::<f32>(LARGEST_NEGATIVE);
    let mut minimum = [largest_positive; 4];
    let mut maximum = [largest_negative; 4];
    let entities = island + 0x48;
    let mut index = 0u32;
    while e.mem.i32(entities + 4) > index as i32 {
        let entity = e.mem.u32(e.mem.u32(entities) + 4 * index);
        if e.mem.u32(entity + 0x10) != 0 {
            let object = e.mem.u32(world + 0x58);
            e.vcall(object, 0x3c, &args![entity + 0x24, scratch + 0x20]);
            let entity_max = load_vec(e, scratch + 0x30);
            maximum = zip_with(maximum, entity_max, maxps);
            let entity_min = load_vec(e, scratch + 0x20);
            minimum = zip_with(minimum, entity_min, minps);
        }
        index += 1;
    }
    store_vec(e, scratch, minimum);
    store_vec(e, scratch + 0x10, maximum);
    typed_call!(
        FAMILY,
        0x00de_1170,
        crate::havok::sdk::hkdisplayaabb::hk_display_aabb_set_extents(
            e,
            Ptr::new(display_box),
            Ptr::new(scratch),
            Ptr::new(scratch + 0x10)
        )
    );
}
const PROFILE_END: u32 = 0x010c_41f8;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

// Typed from 00d64c00
pub fn hkp_simulation_island_viewer_post_simulation_callback(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    let base = this.addr();
    profile_record(e, PROFILE_ISLAND_VIEWER);
    // Frame: box pointer array at +0, starting-bounds array at +0x10, bounds scratch at +0x20
    // (0x20 bytes) followed by the entity's AABB at +0x40.
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        if e.mem.u8(base + 4) != 0 {
            let islands = e.mem.i32(world + 0x2c);
            grow_display_boxes(e, base + 0x14, islands);
            let count = e.mem.i32(world + 0x2c);
            init_frame_array(e, frame);
            reserve_array(e, 0xc, frame, count, 4);
            e.mem.set_i32(frame + 4, count);
            let bounds_count = e.mem.i32(world + 0x2c);
            init_frame_array(e, frame + 0x10);
            reserve_array(e, 0xc, frame + 0x10, bounds_count, 0x20);
            e.mem.set_i32(frame + 0x14, bounds_count);
            let largest_positive = e.global::<f32>(LARGEST_POSITIVE);
            let largest_negative = e.global::<f32>(LARGEST_NEGATIVE);
            let mut index = 0u32;
            while e.mem.i32(world + 0x2c) > index as i32 {
                let island = e.mem.u32(e.mem.u32(world + 0x28) + 4 * index);
                let entry = e.mem.u32(frame + 0x10) + 0x20 * index;
                store_vec(e, entry + 0x10, [largest_negative; 4]);
                store_vec(e, entry, [largest_positive; 4]);
                let display_box = e.mem.u32(base + 0x14) + 0x80 * index;
                set_island_box(e, world, island, display_box, frame + 0x20);
                let display_box = e.mem.u32(base + 0x14) + 0x80 * index;
                e.mem.set_u32(e.mem.u32(frame) + 4 * index, display_box);
                index += 1;
            }
            let process = e.mem.u32(base.wrapping_sub(0x10));
            let tag = e.global::<u32>(VIEWER_PROCESS_TAG);
            e.vcall(process, 0x38, &args![frame, 0xff00_00ffu32, 0u32, tag]);
            release_frame_array(e, 0xc, frame + 0x10, 5);
            e.mem.set_u32(frame + 0x10, 0);
            e.mem.set_u32(frame + 0x18, 0x8000_0000);
            release_frame_array(e, 0xc, frame, 2);
        }
        if e.mem.u8(base + 5) != 0 {
            let islands = e.mem.i32(world + 0x38);
            grow_display_boxes(e, base + 8, islands);
            let count = e.mem.i32(world + 0x38);
            init_frame_array(e, frame);
            reserve_array(e, 0x10, frame, count, 4);
            e.mem.set_i32(frame + 4, count);
            let mut index = 0u32;
            while e.mem.i32(world + 0x38) > index as i32 {
                let island = e.mem.u32(e.mem.u32(world + 0x34) + 4 * index);
                let display_box = e.mem.u32(base + 8) + 0x80 * index;
                set_island_box(e, world, island, display_box, frame + 0x20);
                let display_box = e.mem.u32(base + 8) + 0x80 * index;
                e.mem.set_u32(e.mem.u32(frame) + 4 * index, display_box);
                index += 1;
            }
            let process = e.mem.u32(base.wrapping_sub(0x10));
            let tag = e.global::<u32>(VIEWER_PROCESS_TAG);
            e.vcall(process, 0x38, &args![frame, 0xff00_8000u32, 0u32, tag]);
            release_frame_array(e, 0x10, frame, 2);
        }
    });
    profile_record(e, PROFILE_END);
}
