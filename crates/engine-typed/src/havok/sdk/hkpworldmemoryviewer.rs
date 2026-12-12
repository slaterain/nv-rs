use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLECTOR_CONSTRUCT: u32 = 0x00dd_f170;
const COLLECTOR_LIMIT: u32 = 500_000;
const VTABLE_PRIMARY: u32 = 0x010d_1794;
const VTABLE_SECONDARY: u32 = 0x010d_1774;
const VTABLE_STREAM: u32 = 0x010d_1764;
const STREAM_BEGIN: u32 = 0x00dd_f050;
const STREAM_END: u32 = 0x00dd_f040;
const STREAM_SET_FLAG: u32 = 0x00dd_f030;
const WORLD_TEXT: u32 = 0x0108_2c9c;
const PROCESS_CREATE: u32 = 0x00d6_32c0;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_8fc8;
const PROCESS_NAME: u32 = 0x010d_1750;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
// Typed from 00d63280
pub fn hkp_world_memory_viewer_construct(
    e: &mut Engine,
    this: Ptr,
    collector_arg: u32,
    process_contexts: Ptr,
) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            this,
            process_contexts
        )
    );
    e.mem.set_u32(me, VTABLE_PRIMARY);
    e.mem.set_u32(me + 8, VTABLE_SECONDARY);
    e.mem.set_u32(me + 0x20, VTABLE_STREAM);
    e.call(
        COLLECTOR_CONSTRUCT,
        &args![me + 0x28, collector_arg, COLLECTOR_LIMIT],
    );
    this
}

// Typed from 00d63300
pub fn each_world_entry_goes_to_the_embedded_object(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut world = e.mem.u32(me + 0x1c);
    if world == 0 {
        return;
    }
    let mut index = 0i32;
    if e.mem.i32(world + 0x70) <= index {
        return;
    }
    loop {
        let array = e.mem.u32(world + 0x6c);
        let entry = e.mem.u32(array + index as u32 * 4);
        e.vcall(me + 0x18, 4, &args![entry]);
        world = e.mem.u32(me + 0x1c);
        index += 1;
        if index >= e.mem.i32(world + 0x70) {
            break;
        }
    }
}

// Typed from 00d63370
pub fn dump_writes_each_world_entry_and_hands_the_stream_data_on(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
) {
    let me = this.addr();
    let stream = me + 0x20;
    e.call(STREAM_BEGIN, &args![stream]);
    e.call(STREAM_SET_FLAG, &args![stream, 0u32]);
    let mut world = e.mem.u32(me + 0x1c);
    let mut index = 0i32;
    if e.mem.i32(world + 0x70) > index {
        loop {
            let array = e.mem.u32(world + 0x6c);
            let entry = e.mem.u32(array + index as u32 * 4);
            e.vcall(stream, 0xc, &args![WORLD_TEXT, entry, 0u32]);
            world = e.mem.u32(me + 0x1c);
            index += 1;
            if index >= e.mem.i32(world + 0x70) {
                break;
            }
        }
    }
    e.call(STREAM_END, &args![stream]);
    if e.mem.i32(stream + 0x18) > 0 && e.mem.u32(stream + 0x14) != 0 {
        let size = e.mem.u32(me + 0x38);
        let sink = e.mem.u32(me + 0x10);
        if e.mem.i32(stream + 0x18) > 0 {
            let data = e.mem.u32(stream + 0x14);
            e.vcall(sink, 0x40, &args![data, size]);
        } else {
            e.vcall(sink, 0x40, &args![0u32, size]);
        }
    }
}

// Typed from 00d63400
pub fn hkp_world_memory_viewer_register_viewer(e: &mut Engine) {
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, PROCESS_NAME, PROCESS_CREATE],
        )
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}
