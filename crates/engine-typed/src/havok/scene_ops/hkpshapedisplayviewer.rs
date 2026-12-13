use super::store_bits;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;
const KEY_DISPLAY_ID: u32 = 0x1134;
const PROCESS_ID: u32 = 0x0126_8fe0;
fn find_property(e: &Engine, object: u32, key: u32) -> Option<u32> {
    let count = e.mem.i32(object + 0x7c);
    let mut index = 0;
    if count > 0 {
        let records = e.mem.u32(object + 0x78);
        loop {
            if e.mem.u32(records + 16 * index) == key {
                return Some(index);
            }
            index += 1;
            if index as i32 >= count {
                break;
            }
        }
    }
    None
}
const LABEL_VIEWER: u32 = 0x010d_1a70;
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
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const OPTIONS_NAME: u32 = 0x010d_1a88;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;
const BUILD_FAILED_TEXT: u32 = 0x010d_196c;
const DIAGNOSTIC_SINK: u32 = 0x0126_8360;
const DISPLAY_CONVEX_CONSTRUCTOR: u32 = 0x00de_1d20;
const KEY_1135: u32 = 0x1135;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_INSERT: u32 = 0x00cb_1870;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SOURCE_FILE_TEXT: u32 = 0x010d_1b18;
fn push_back(e: &mut Engine, array: u32, value: u32) {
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
    e.mem.set_u32(data + 4 * size, value);
    e.mem.set_u32(array + 4, size + 1);
}

// Typed from 00d653f0
pub fn hkp_shape_display_viewer_synchronize_transforms(
    e: &mut Engine,
    this: Ptr,
    handler: Ptr,
    world: Ptr,
) {
    let this = this.addr();
    let handler = handler.addr();
    let world = world.addr();
    let stored = f32::from_bits(e.mem.u32(this + 0x68));
    let time_bits = if 0.0 < stored {
        x87_quiet_bits(stored.to_bits())
    } else {
        let now = f64::from(typed_call!(
            FAMILY,
            0x00c9_1020,
            crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
        ));
        crate::native::to_float(now).to_bits()
    };
    e.vcall(handler, 0x48, &args![]);
    e.with_stack(0x50, |e, transform| {
        let transform = transform.addr();
        let mut island_index = 0;
        while island_index < e.mem.i32(world + 0x2c) {
            let islands = e.mem.u32(world + 0x28);
            let island = e.mem.u32(islands + 4 * island_index as u32);
            let entities = island + 0x48;
            let mut entity_index = 0;
            while entity_index < e.mem.i32(entities + 4) {
                let data = e.mem.u32(entities);
                let entity = e.mem.u32(data + 4 * entity_index as u32);
                let record = match find_property(e, entity, KEY_DISPLAY_ID) {
                    Some(_) => match find_property(e, entity, KEY_DISPLAY_ID) {
                        Some(found) => {
                            let records = e.mem.u32(entity + 0x78);
                            e.mem.u32(records + 16 * found + 8)
                        }
                        None => 0,
                    },
                    None => entity + 0x10,
                };
                e.call(
                    APPROX_TRANSFORM_AT,
                    &args![entity + 0xe0, time_bits, transform],
                );
                let process_id: u32 = e.global(PROCESS_ID);
                e.vcall(handler, 0x10, &args![transform, record, process_id]);
                entity_index += 1;
            }
            island_index += 1;
        }
    });
    e.vcall(handler, 0x4c, &args![]);
}

// Typed from 00d65520
pub fn hkp_shape_display_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, world: u32) {
    let this = this.addr();
    profile_record(e, LABEL_VIEWER);
    if e.mem.u8(this + 0x34) != 0 {
        let target = e.mem.u32(this - 0x14);
        e.vcall(this - 0x2c, 0x10, &args![target, world]);
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00d657d0
pub fn hkp_shape_display_viewer_constructor(e: &mut Engine, this: Ptr, processes: Ptr) -> Ptr {
    let at = this.addr();
    let processes = processes.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            Ptr::new(at),
            Ptr::new(processes)
        )
    );
    e.mem.set_u32(at + 0x28, 0x0102_f13c);
    e.mem.set_u32(at + 0x2c, 0x010c_cf7c);
    e.mem.set_u32(at, 0x010d_1b04);
    e.mem.set_u32(at + 8, 0x010d_1ae4);
    e.mem.set_u32(at + 0x20, 0x010d_1ad4);
    e.mem.set_u32(at + 0x28, 0x010d_1ab8);
    e.mem.set_u32(at + 0x2c, 0x010d_1aa8);
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x34, 0);
    e.mem.set_u32(at + 0x38, 0x8000_0000);
    for map in [at + 0x3c, at + 0x48, at + 0x54] {
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = router_allocator(e);
        e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    }
    let start = x87_quiet_bits(e.global::<u32>(0x0101_2054));
    let hold_a: u32 = e.global(0x0126_8fe8);
    let hold_b: u32 = e.global(0x0126_8fe4);
    for (offset, value) in [
        (0x60, 1),
        (0x61, 0),
        (0x62, 0),
        (0x63, 1),
        (0x64, 1),
        (0x65, 1),
        (0x66, 0),
    ] {
        e.mem.set_u8(at + offset, value);
    }
    e.mem.set_u32(at + 0x68, start);
    e.mem.set_u32(at + 0x6c, hold_a);
    e.mem.set_u32(at + 0x70, hold_b);
    let count = e.mem.i32(processes + 4);
    let mut index = 0;
    if count > 0 {
        loop {
            let data = e.mem.u32(processes);
            let process = e.mem.u32(data + 4 * index as u32);
            let name = e.vcall(process, 4, &args![]).u32();
            let different = typed_call!(
                FAMILY,
                0x00cb_0fa0,
                crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                    e,
                    Ptr::new(OPTIONS_NAME),
                    Ptr::new(name)
                )
            );
            if different == 0 {
                let data = e.mem.u32(processes);
                let process = e.mem.u32(data + 4 * index as u32);
                let start = if process != 0 {
                    process.wrapping_sub(8)
                } else {
                    0
                };
                let option = e.mem.u8(start.wrapping_add(0x58));
                e.mem.set_u8(at + 0x60, option);
                break;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    this
}

// Typed from 00d65ad0
pub fn hkp_shape_display_viewer_entity_added_callback(e: &mut Engine, this: Ptr, body: Ptr) {
    let this = this.addr();
    let body = body.addr();
    e.with_stack(0x300, |e, frame| {
        let s = frame.addr();
        let use_first = e.mem.u32(this - 0x18) == 0 && e.mem.u32(this - 0x14) == 0;
        let value = e.call(0x00d6_52c0, &args![body, u8::from(use_first), Ptr::<()>::new(s + 0x16)]).u32();
        if e.mem.u8(s + 0x16) != 0 {
            return;
        }
        e.mem.set_u32(s + 0x68, value);
        let id_key = e.mem.u32(body + 8);
        let index = e.call(0x00d6_55e0, &args![Ptr::<()>::new(this - 0x28), id_key]).i32();
        if index < 0 {
            return;
        }
        let lists = e.mem.u32(this + 8);
        let list = e.mem.u32(lists + 4 * index as u32);
        let mut shape = value;
        if value == 0 {
            shape = e.mem.u32(body + 0x10);
            if shape == 0 {
                return;
            }
        }
        e.mem.set_u8(s + 0x17, 0);
        if e.mem.u8(this + 0x3a) != 0 {
            let seen = e
                .call(MAP_GET_WITH_DEFAULT, &args![this + 0x2c, shape, 0u32])
                .u32();
            e.mem.set_u8(s + 0x17, u8::from(seen != 0));
            if seen == 0 {
                let allocator = router_allocator(e);
                e.call(MAP_INSERT, &args![this + 0x2c, allocator, shape, 1u32]);
            }
        }
        let mut count = 0;
        if e.mem.u8(this + 0x39) != 0 {
            count = e
                .call(MAP_GET_WITH_DEFAULT, &args![this + 0x14, shape, 0u32])
                .u32();
        }
        e.mem.set_u32(s + 0x38, s + 0x44);
        e.mem.set_u32(s + 0x3c, 0);
        e.mem.set_u32(s + 0x40, 0x8000_0008);
        e.mem.set_u8(s + 0x16, 1);
        if count == 0
            && e.mem.u8(s + 0x17) == 0
            && e.mem.u8(this + 0x3b) != 0
            && e.mem.u8(this + 0x3c) != 0
        {
            let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x70), 0x1136u32, 0u32)).addr();
            let first = e.mem.u32(found);
            let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x28), 0x1131u32, 0u32)).addr();
            let second = e.mem.u32(found);
            e.mem.set_u32(s + 0x20, second);
            if first == 0 && second == 0 {
                typed_call!(FAMILY,0x00dd_fb70, crate::havok::scalar::hkp_shape_display_builder_environment_constructor(e, Ptr::new(s + 0x20)));
                typed_call!(FAMILY,0x00dd_fb80, crate::havok::scalar::hkp_shape_display_builder_constructor(e, Ptr::new(s + 0x7c), Ptr::new(s + 0x20)));
                e.call(BUILD_DISPLAY_GEOMETRIES, &args![s + 0x7c, shape, s + 0x38]);
                let mut at = e.mem.i32(s + 0x3c) - 1;
                while at >= 0 {
                    let data = e.mem.u32(s + 0x38);
                    let geometry = e.mem.u32(data + 4 * at as u32);
                    if e.mem.u32(geometry + 0x50) == 6 && e.mem.u32(geometry + 8) == 0 {
                        typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(s + 0x28), s + 0x90, 0x200u32));
                        typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(s + 0x28), Ptr::new(BUILD_FAILED_TEXT)));
                        let sink: u32 = e.global(DIAGNOSTIC_SINK);
                        e.vcall(
                            sink,
                            0xc,
                            &args![0u32, 0xffff_ffffu32, s + 0x90, SOURCE_FILE_TEXT, 0x13cu32],
                        );
                        typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(s + 0x28)));
                        let last = e.mem.u32(s + 0x3c) - 1;
                        e.mem.set_u32(s + 0x3c, last);
                        if last != at as u32 {
                            let data = e.mem.u32(s + 0x38);
                            let moved = e.mem.u32(data + 4 * last);
                            e.mem.set_u32(data + 4 * at as u32, moved);
                        }
                    }
                    at -= 1;
                }
                let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x28), KEY_1135, 0u32)).addr();
                let current = e.mem.u32(found);
                if current != 0 && current == e.mem.u32(s + 0x68) {
                    e.call(REMOVE_REFERENCE, &args![current]);
                    typed_call!(FAMILY,0x00cd_2a50, crate::havok::sdk::hkpworldobject::hkp_world_object_remove_property(e, Ptr::new(body), Ptr::new(s + 0x28), KEY_1135));
                }
            } else {
                e.mem.set_u8(s + 0x16, u8::from(first == 0));
                if second != 0 {
                    typed_call!(FAMILY,0x00cd_2a50, crate::havok::sdk::hkpworldobject::hkp_world_object_remove_property(e, Ptr::new(body), Ptr::new(s + 0x68), 0x1131u32));
                }
                let allocator = router_allocator(e);
                let object = e.vcall(allocator, 4, &args![0x60u32]).u32();
                e.mem.set_u16(object + 4, 0x60);
                let source = if first == 0 {
                    e.mem.u32(s + 0x20)
                } else {
                    first
                };
                let convex = e
                    .call(DISPLAY_CONVEX_CONSTRUCTOR, &args![object, source])
                    .u32();
                store_bits(e, convex + 0x10, [0; 4]);
                store_bits(e, convex + 0x20, [0; 4]);
                store_bits(e, convex + 0x30, [0; 4]);
                e.mem.set_u32(convex + 0x10, 1.0f32.to_bits());
                e.mem.set_u32(convex + 0x24, 1.0f32.to_bits());
                e.mem.set_u32(convex + 0x38, 1.0f32.to_bits());
                store_bits(e, convex + 0x40, [0; 4]);
                let size = e.mem.u32(s + 0x3c);
                let data = e.mem.u32(s + 0x38);
                e.mem.set_u32(data + 4 * size, convex);
                e.mem.set_u32(s + 0x3c, size + 1);
            }
        }
        let id = e.call(0x00d6_6180, &args![body]).u32();
        e.mem.set_u32(s + 0x20, id);
        push_back(e, list + 4, id);
        let process_id: u32 = e.global(PROCESS_ID);
        if count != 0 {
            let previous = e
                .call(MAP_GET_WITH_DEFAULT, &args![this + 0x20, shape, 1u32])
                .u32();
            let allocator = router_allocator(e);
            e.call(
                MAP_INSERT,
                &args![this + 0x20, allocator, shape, previous.wrapping_add(1)],
            );
            let display = e.mem.u32(this - 0x10);
            e.vcall(
                display,
                8,
                &args![count, body + 0xf0, id, process_id, shape],
            );
        } else if e.mem.i32(s + 0x3c) > 0 || e.mem.u8(s + 0x17) != 0 || e.mem.u8(this + 0x3c) == 0 {
            let display = e.mem.u32(this - 0x10);
            e.vcall(
                display,
                4,
                &args![s + 0x38, body + 0xf0, id, process_id, shape],
            );
            if e.mem.u8(this + 0x39) != 0 {
                let allocator = router_allocator(e);
                e.call(MAP_INSERT, &args![this + 0x14, allocator, shape, id]);
                let allocator = router_allocator(e);
                e.call(MAP_INSERT, &args![this + 0x20, allocator, shape, 1u32]);
            }
            let found = typed_call!(FAMILY,0x00c6_d840, crate::havok::bodies::get_property(e, Ptr::new(body), Ptr::new(s + 0x28), 0x1130u32, 0u32)).addr();
            let mut colour = e.mem.u32(found);
            if e.mem.u8(this + 0x3d) != 0 && (e.mem.u8(this + 0x3e) != 0 || colour == 0) {
                colour = if e.mem.u8(body + 0xe8) == 5 {
                    e.mem.u32(this + 0x44)
                } else {
                    e.mem.u32(this + 0x48)
                };
            }
            if colour != 0 {
                let display = e.mem.u32(this - 0x10);
                e.vcall(display, 0xc, &args![colour, id, process_id]);
            }
        }
        let mut at = 0;
        while at < e.mem.i32(s + 0x3c) {
            let data = e.mem.u32(s + 0x38);
            let geometry = e.mem.u32(data + 4 * at as u32);
            if e.mem.u8(s + 0x16) == 0 {
                e.mem.set_u32(geometry + 8, 0);
            }
            let data = e.mem.u32(s + 0x38);
            let geometry = e.mem.u32(data + 4 * at as u32);
            if geometry != 0 {
                let vtable = e.mem.u32(geometry);
                let destructor = e.mem.u32(vtable);
                e.call(destructor, &args![geometry, 1u32]);
            }
            at += 1;
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(s + 0x40);
        e.mem.set_u32(s + 0x3c, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(s + 0x38);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
        }
    });
}
