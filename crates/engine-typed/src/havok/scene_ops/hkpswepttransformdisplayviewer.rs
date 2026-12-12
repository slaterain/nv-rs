use super::{add_lanes, load_vec, mul, shufps, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_POST_SIMULATION: u32 = 0x010d_1894;
fn element(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(4))
}
fn show_swept_transforms(e: &mut Engine, this: u32, body: u32) {
    e.with_stack(0x40, |e, buffer| {
        let buffer = buffer.addr();
        pose_transform(e, body, 0x150, 0x130, buffer);
        let handler = e.mem.u32(this.wrapping_sub(0x14));
        let tag = e.mem.u32(DISPLAY_TAG);
        e.vcall(handler, 0x10, &args![buffer, body + 0x11, tag]);
        pose_transform(e, body, 0x160, 0x140, buffer);
        let handler = e.mem.u32(this.wrapping_sub(0x14));
        let tag = e.mem.u32(DISPLAY_TAG);
        e.vcall(handler, 0x10, &args![buffer, body + 0x12, tag]);
    });
}
const DISPLAY_TAG: u32 = 0x0126_8fd0;
fn pose_transform(e: &mut Engine, body: u32, rotation: u32, origin: u32, buffer: u32) {
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(
            e,
            Ptr::new(buffer),
            Ptr::new(body + rotation)
        )
    );
    let offset = load_vec(e, body + 0x170);
    let column0 = load_vec(e, buffer);
    let column1 = load_vec(e, buffer + 0x10);
    let column2 = load_vec(e, buffer + 0x20);
    let rotated = add_lanes(
        add_lanes(
            mul(splat(offset, 1), column1),
            mul(splat(offset, 0), column0),
        ),
        mul(splat(offset, 2), column2),
    );
    let translation = sub(load_vec(e, body + origin), rotated);
    store_vec(e, buffer + 0x30, translation);
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];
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
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

const PROFILE_END: u32 = 0x010c_41f8;

fn remove_pointer(e: &mut Engine, record: u32, value: u32) {
    let count = e.mem.u32(record + 8) as i32;
    let mut index = 0i32;
    if count > 0 {
        let data = e.mem.u32(record + 4);
        loop {
            if e.mem.u32(element(data, index)) == value {
                let last = e.mem.u32(record + 8).wrapping_sub(1);
                e.mem.set_u32(record + 8, last);
                if last != index as u32 {
                    let data = e.mem.u32(record + 4);
                    let moved = e.mem.u32(data.wrapping_add(last.wrapping_mul(4)));
                    e.mem.set_u32(element(data, index), moved);
                }
                return;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
}
fn show_new_body(e: &mut Engine, frame: u32, this: u32, body: u32, record: u32) {
    let geometries = frame + 0x14;
    let string_buffer = frame + 0x28;
    let environment = frame + 0x34;
    let builder = frame + 0x3c;
    let message = frame + 0xd0;
    e.mem.set_u32(geometries, 0);
    e.mem.set_u32(geometries + 4, 0);
    e.mem.set_u32(geometries + 8, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00dd_fb70,
        crate::havok::scalar::hkp_shape_display_builder_environment_constructor(
            e,
            Ptr::new(environment)
        )
    );
    typed_call!(
        FAMILY,
        0x00dd_fb80,
        crate::havok::scalar::hkp_shape_display_builder_constructor(
            e,
            Ptr::new(builder),
            Ptr::new(environment)
        )
    );
    let shape = e.mem.u32(body + 0x10);
    e.call(BUILD_DISPLAY_GEOMETRIES, &args![builder, shape, geometries]);
    let mut count = e.mem.u32(geometries + 4) as i32;
    let mut index = count.wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(geometries);
        let geometry = e.mem.u32(element(data, index));
        if e.mem.u32(geometry + 0x50) == 6 && e.mem.u32(geometry + 8) == 0 {
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(string_buffer), message, 0x200u32));
            typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                    e,
                    Ptr::new(string_buffer),
                    Ptr::new(WARNING_TEXT)
                )
            );
            let logger = e.mem.u32(LOGGER);
            e.vcall(
                logger,
                0xc,
                &args![0u32, 0xffff_ffffu32, message, WARNING_FILE, 0xa8u32],
            );
            typed_call!(
                FAMILY,
                0x00cc_00e0,
                crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                    e,
                    Ptr::new(string_buffer)
                )
            );
            count = (e.mem.u32(geometries + 4) as i32).wrapping_sub(1);
            e.mem.set_u32(geometries + 4, count as u32);
            if count != index {
                let data = e.mem.u32(geometries);
                let moved = e.mem.u32(element(data, count));
                e.mem.set_u32(element(data, index), moved);
                count = e.mem.u32(geometries + 4) as i32;
            }
        }
        index = index.wrapping_sub(1);
    }
    if count > 0 && e.mem.u8(body + 0xe8) != 5 {
        let ids = record + 4;
        push_pointer(e, ids, body + 0x11);
        pose_transform(e, body, 0x150, 0x130, frame + 0x50);
        pose_transform(e, body, 0x160, 0x140, frame + 0x90);
        let handler = e.mem.u32(this.wrapping_sub(0x10));
        let tag = e.mem.u32(DISPLAY_TAG);
        e.vcall(
            handler,
            4,
            &args![geometries, frame + 0x50, body + 0x11, tag, 0u32],
        );
        let handler = e.mem.u32(this.wrapping_sub(0x10));
        let tag = e.mem.u32(DISPLAY_TAG);
        let end = e.mem.u32(ATTRIBUTE_END_A);
        e.vcall(handler, 0xc, &args![end, body + 0x11, tag]);
        push_pointer(e, ids, body + 0x12);
        let tag = e.mem.u32(DISPLAY_TAG);
        let handler = e.mem.u32(this.wrapping_sub(0x10));
        e.vcall(
            handler,
            4,
            &args![geometries, frame + 0x90, body + 0x12, tag, 0u32],
        );
        let tag = e.mem.u32(DISPLAY_TAG);
        let handler = e.mem.u32(this.wrapping_sub(0x10));
        let end = e.mem.u32(ATTRIBUTE_END_B);
        e.vcall(handler, 0xc, &args![end, body + 0x12, tag]);
        count = e.mem.u32(geometries + 4) as i32;
    }
    let mut position = 0i32;
    if count > 0 {
        loop {
            let data = e.mem.u32(geometries);
            let geometry = e.mem.u32(element(data, position));
            if geometry != 0 {
                e.vcall(geometry, 0, &args![1u32]);
                count = e.mem.u32(geometries + 4) as i32;
            }
            position = position.wrapping_add(1);
            if position >= count {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(geometries + 8);
    e.mem.set_u32(geometries + 4, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(geometries);
        let bytes = (flags & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const ATTRIBUTE_END_A: u32 = 0x0126_8fd8;
const ATTRIBUTE_END_B: u32 = 0x0126_8fd4;
const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;
const LOGGER: u32 = 0x0126_8360;
const WARNING_FILE: u32 = 0x010d_1928;
const WARNING_TEXT: u32 = 0x010d_196c;
fn push_pointer(e: &mut Engine, array: u32, value: u32) {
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
const PROCESS_CREATOR: u32 = 0x00d6_45f0;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_NAME: u32 = 0x010d_1880;
// Typed from 00d63e40
pub fn hkp_swept_transform_display_viewer_post_simulation_callback(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let this = this.addr();
    let world = world.addr();
    profile_record(e, LABEL_POST_SIMULATION);
    let mut island_index = 0i32;
    if (e.mem.u32(world + 0x2c) as i32) > 0 {
        loop {
            let islands = e.mem.u32(world + 0x28);
            let island = e.mem.u32(element(islands, island_index));
            let bodies = island + 0x48;
            let mut body_index = 0i32;
            if (e.mem.u32(bodies + 4) as i32) > 0 {
                loop {
                    let list = e.mem.u32(bodies);
                    let body = e.mem.u32(element(list, body_index));
                    show_swept_transforms(e, this, body);
                    body_index = body_index.wrapping_add(1);
                    if body_index >= e.mem.u32(bodies + 4) as i32 {
                        break;
                    }
                }
            }
            island_index = island_index.wrapping_add(1);
            if island_index >= e.mem.u32(world + 0x2c) as i32 {
                break;
            }
        }
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00d63ff0
pub fn find_record_returns_the_index_of_the_first_matching_key_or_minus_one(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) -> i32 {
    let object = this.addr();
    let count = e.mem.u32(object + 0x34) as i32;
    let mut index = 0i32;
    if count > 0 {
        let mut cursor = e.mem.u32(object + 0x30);
        loop {
            let record = e.mem.u32(cursor);
            if e.mem.u32(record) == key {
                return index;
            }
            index = index.wrapping_add(1);
            cursor = cursor.wrapping_add(4);
            if index >= count {
                break;
            }
        }
    }
    -1
}

// Typed from 00d64020
pub fn show_transforms_builds_both_poses_and_hands_them_to_the_handler(
    e: &mut Engine,
    this: Ptr,
    body: Ptr,
) {
    show_swept_transforms(e, this.addr(), body.addr());
}

// Typed from 00d64120
pub fn removing_a_body_drops_both_ids_and_moves_the_last_id_into_the_hole(
    e: &mut Engine,
    this: Ptr,
    body: Ptr,
) {
    let this = this.addr();
    let body = body.addr();
    if e.mem.u32(body + 0x10) == 0 {
        return;
    }
    let key = e.mem.u32(body + 8);
    let index = typed_call!(FAMILY,0x00d6_3ff0, crate::havok::scene_ops::hkpswepttransformdisplayviewer::find_record_returns_the_index_of_the_first_matching_key_or_minus_one(e, Ptr::new(this.wrapping_sub(0x28)), key));
    if index < 0 {
        return;
    }
    let records = e.mem.u32(this + 8);
    let record = e.mem.u32(element(records, index));
    for id in [body + 0x11, body + 0x12] {
        let handler = e.mem.u32(this.wrapping_sub(0x10));
        let tag = e.mem.u32(DISPLAY_TAG);
        e.vcall(handler, 0x14, &args![id, tag, 0u32]);
        remove_pointer(e, record, id);
    }
}

// Typed from 00d641f0
pub fn clearing_a_record_drops_each_id_and_empties_it(e: &mut Engine, this: Ptr, index: u32) {
    let object = this.addr();
    let records = e.mem.u32(object + 0x30);
    let record = e.mem.u32(element(records, index as i32));
    let mut position = 0i32;
    if (e.mem.u32(record + 8) as i32) > 0 {
        loop {
            let tag = e.mem.u32(DISPLAY_TAG);
            let handler = e.mem.u32(object + 0x18);
            let ids = e.mem.u32(record + 4);
            let id = e.mem.u32(element(ids, position));
            e.vcall(handler, 0x14, &args![id, tag, 0u32]);
            position = position.wrapping_add(1);
            if position >= e.mem.u32(record + 8) as i32 {
                break;
            }
        }
    }
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(record + 8, 0);
}

// Typed from 00d64260
pub fn the_constructor_runs_the_base_constructor_and_stores_the_vtables(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) -> Ptr {
    let object = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            this,
            Ptr::new(world)
        )
    );
    e.mem.set_u32(object + 0x28, 0x0102_f13c);
    e.mem.set_u32(object + 0x2c, 0x010c_cf7c);
    e.mem.set_u32(object, 0x010d_1918);
    e.mem.set_u32(object + 8, 0x010d_18f8);
    e.mem.set_u32(object + 0x20, 0x010d_18e8);
    e.mem.set_u32(object + 0x28, 0x010d_18cc);
    e.mem.set_u32(object + 0x2c, 0x010d_18bc);
    e.mem.set_u32(object + 0x30, 0);
    e.mem.set_u32(object + 0x34, 0);
    e.mem.set_u32(object + 0x38, 0x8000_0000);
    this
}

// Typed from 00d642c0
pub fn hkp_swept_transform_display_viewer_entity_added_callback(
    e: &mut Engine,
    this: Ptr,
    body: Ptr,
) {
    let this = this.addr();
    let body = body.addr();
    if e.mem.u32(body + 0x10) == 0 {
        return;
    }
    let key = e.mem.u32(body + 8);
    let index = typed_call!(FAMILY,0x00d6_3ff0, crate::havok::scene_ops::hkpswepttransformdisplayviewer::find_record_returns_the_index_of_the_first_matching_key_or_minus_one(e, Ptr::new(this.wrapping_sub(0x28)), key));
    if index < 0 {
        return;
    }
    let records = e.mem.u32(this + 8);
    let record = e.mem.u32(element(records, index));
    e.with_stack(0x2e0, |e, frame| {
        show_new_body(e, frame.addr(), this, body, record);
    });
}

// Typed from 00d64630
pub fn hkp_swept_transform_display_viewer_register_viewer(e: &mut Engine) {
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = typed_call!(
        FAMILY,
        0x00dd_9380,
        crate::havok::scene_ops::hkprocessfactory::hk_process_factory_register_process(
            e,
            Ptr::new(factory),
            PROCESS_NAME,
            PROCESS_CREATOR
        )
    );
    e.mem.set_u32(DISPLAY_TAG, id);
}
