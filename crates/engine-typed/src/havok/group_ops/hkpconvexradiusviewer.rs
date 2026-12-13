use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const APPROX_TRANSFORM_AT: u32 = 0x00c8_6490;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_VIEWER: u32 = 0x010d_2080;
const PROCESS_TAG: u32 = 0x0126_9010;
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
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_4420;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const ERROR_FILE: u32 = 0x010d_2104;
const ERROR_LINE: u32 = 0xa7;
const ERROR_MESSAGE: u32 = 0x010d_196c;
const ERROR_REPORTER: u32 = 0x0126_8360;
fn push_back_pointer(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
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
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size + 1);
}
const CREATE_VIEWER: u32 = 0x00d6_8e00;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_NAME: u32 = 0x010d_2070;
// Typed from 00d68970
pub fn hkp_convex_radius_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, world: Ptr) {
    let (this, world) = (this.addr(), world.addr());
    profile_record(e, LABEL_VIEWER);
    e.with_stack(0x40, |e, transform| {
        let transform = transform.addr();
        let mut island = 0;
        while island < e.mem.i32(world + 0x2c) {
            let islands = e.mem.u32(world + 0x28);
            let entities = e.mem.u32(islands + island as u32 * 4) + 0x48;
            let mut index = 0;
            while index < e.mem.i32(entities + 4) {
                let entity = e.mem.u32(e.mem.u32(entities) + index as u32 * 4);
                let time = typed_call!(
                    FAMILY,
                    0x00c9_1020,
                    crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
                );
                let time = x87_quiet(time);
                e.call(APPROX_TRANSFORM_AT, &args![entity + 0xe0, time, transform]);
                let handler = e.mem.u32(this - 0x14);
                let tag: u32 = e.global(PROCESS_TAG);
                e.vcall(handler, 0x10, &args![transform, entity + 0x13, tag]);
                index += 1;
            }
            island += 1;
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d68c00
pub fn hkp_convex_radius_viewer_entity_added_callback(e: &mut Engine, this: Ptr, entity: Ptr) {
    let (this, entity) = (this.addr(), entity.addr());
    let shape = e.mem.u32(entity + 0x10);
    if shape == 0 {
        return;
    }
    let key = e.mem.u32(entity + 8);
    let index = e
        .call(0x00d6_8a70, &args![Ptr::<()>::new(this - 0x28), key])
        .i32();
    if index < 0 {
        return;
    }
    let entry = e.mem.u32(e.mem.u32(this + 8) + index as u32 * 4);
    // The frame: the display array at +0x10, the setup record at +0x20, the message stream at
    // +0x24, the builder at +0x30 and the message buffer at +0x40.
    e.with_stack(0x240, |e, frame| {
        let frame = frame.addr();
        let displays = frame + 0x10;
        let setup = frame + 0x20;
        let stream = frame + 0x24;
        let builder = frame + 0x30;
        let buffer = frame + 0x40;
        e.mem.set_u32(displays, 0);
        e.mem.set_u32(displays + 4, 0);
        e.mem.set_u32(displays + 8, EMPTY_CAPACITY);
        typed_call!(FAMILY,0x00de_3050, crate::havok::sdk::support_101_the_setup_record_gets_the_default_float::the_setup_record_gets_the_default_float(e, Ptr::new(setup)));
        typed_call!(FAMILY,0x00de_3060, crate::havok::sdk::support_101_the_setup_record_gets_the_default_float::the_builder_constructor_stores_the_vtable_and_the_setup_word(e, Ptr::new(builder), Ptr::new(setup)));
        e.call(BUILD_DISPLAY_GEOMETRIES, &args![builder, shape, displays]);
        let mut position = e.mem.i32(displays + 4) - 1;
        while position >= 0 {
            let display = e.mem.u32(e.mem.u32(displays) + position as u32 * 4);
            if e.mem.u32(display + 0x50) == 6 && e.mem.u32(display + 8) == 0 {
                typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), buffer, 0x200u32));
                typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(ERROR_MESSAGE)));
                let reporter = e.mem.u32(ERROR_REPORTER);
                let arguments = args![0u32, -1i32, buffer, ERROR_FILE, ERROR_LINE];
                e.vcall(reporter, 0xc, &arguments);
                typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
                let last = e.mem.i32(displays + 4) - 1;
                e.mem.set_i32(displays + 4, last);
                if last != position {
                    let data = e.mem.u32(displays);
                    let moved = e.mem.u32(data + last as u32 * 4);
                    e.mem.set_u32(data + position as u32 * 4, moved);
                }
            }
            position -= 1;
        }
        if e.mem.i32(displays + 4) > 0 {
            let id = entity + 0x13;
            push_back_pointer(e, entry + 4, id);
            let handler = e.mem.u32(this - 0x10);
            let tag: u32 = e.global(PROCESS_TAG);
            e.vcall(handler, 4, &args![displays, entity + 0xf0, id, tag, 0u32]);
            let handler = e.mem.u32(this - 0x10);
            let colour = if e.mem.u8(entity + 0xe8) == 5 {
                e.mem.u32(this + 0x14)
            } else {
                e.mem.u32(this + 0x18)
            };
            let tag: u32 = e.global(PROCESS_TAG);
            e.vcall(handler, 0xc, &args![colour, id, tag]);
        }
        for position in 0..e.mem.i32(displays + 4) {
            let display = e.mem.u32(e.mem.u32(displays) + position as u32 * 4);
            if display != 0 {
                e.vcall(display, 0, &args![1u32]);
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(displays + 8);
        e.mem.set_u32(displays + 4, 0);
        if capacity & 0x8000_0000 == 0 {
            let data = e.mem.u32(displays);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK) << 2],
            );
        }
    });
}

// Typed from 00d68e40
pub fn hkp_convex_radius_viewer_register_viewer(e: &mut Engine) {
    let factory = e.mem.u32(PROCESS_FACTORY);
    let tag = typed_call!(
        FAMILY,
        0x00dd_9380,
        crate::havok::scene_ops::hkprocessfactory::hk_process_factory_register_process(
            e,
            Ptr::new(factory),
            PROCESS_NAME,
            CREATE_VIEWER
        )
    );
    e.set_global(PROCESS_TAG, tag);
}
