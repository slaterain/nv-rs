use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn class_has_vtable(e: &mut Engine, class: u32) -> bool {
    e.with_stack(4, |e, out| {
        let result = typed_call!(
            FAMILY,
            0x00d4_70f0,
            crate::havok::reflection::hk_class_has_vtable(e, Ptr::new(class), out)
        );
        e.mem.u8(result) != 0
    })
}
const BASE_VTABLE: u32 = 0x0102_e388;
const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;
const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;
const PLATFORM_WRITE_OBJECT: u32 = 0x00e0_2a80;
const STRUCTURE_LAYOUT_CONSTRUCT: u32 = 0x00dc_1670;
const PACKFILE_WRITER_VTABLE: u32 = 0x010d_6708;
fn destruct_array(e: &mut Engine, base: u32, fields: (u32, u32, u32), element: u32) {
    let (data, size, capacity) = fields;
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(base + capacity);
    e.mem.set_u32(base + size, 0);
    let array = e.mem.u32(base + data);
    free_owned(e, allocator, array, capacity_word, element);
    e.mem.set_u32(base + data, 0);
    e.mem.set_u32(base + capacity, NOT_OWNED);
}
fn map_destruct(e: &mut Engine, map: u32) {
    let allocator = router_allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
    e.call(NO_EFFECT, &args![map]);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const NOT_OWNED: u32 = 0x8000_0000;
const NO_EFFECT: u32 = 0x00a2_9680;
fn free_owned(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, element: u32) {
    if capacity_word & NOT_OWNED == 0 {
        let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00dbd9f0
pub fn get_exact_class(e: &mut Engine, class: u32, registry: u32, instance: u32) -> u32 {
    if !class_has_vtable(e, class) {
        return class;
    }
    if registry == 0 {
        return 0;
    }
    e.vcall(registry, 0x10, &args![instance]).u32()
}

// Typed from 00dbdb10
pub fn chase_pointers(e: &mut Engine, object: u32, class: u32, info: u32) {
    e.with_stack(0x24, |e, frame| {
        let layout = frame.addr();
        let stream = layout + 4;
        let writer = layout + 0x14;
        e.call(STRUCTURE_LAYOUT_CONSTRUCT, &args![layout]);
        e.call(PLATFORM_WRITER_CONSTRUCT, &args![writer, layout]);
        typed_call!(
            FAMILY,
            0x00e0_2ef0,
            crate::havok::sdk::hkoffsetonlystreamwriter::hk_offset_only_stream_writer_constructor(
                e,
                Ptr::new(stream)
            )
        );
        e.call(
            PLATFORM_WRITE_OBJECT,
            &args![writer, stream, object, class, info],
        );
        e.mem.set_u32(stream, BASE_VTABLE);
        e.call(PLATFORM_WRITER_DESTRUCT, &args![writer]);
    });
}

// Typed from 00dbdf60
pub fn destruct_tears_down_every_member_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PACKFILE_WRITER_VTABLE);
    let mut index = 0u32;
    if e.mem.i32(base + 0x68) > 0 {
        loop {
            let names = e.mem.u32(base + 0x64);
            let name = e.mem.u32(names.wrapping_add(index.wrapping_mul(4)));
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                    e, allocator, name
                )
            );
            index += 1;
            if index as i32 >= e.mem.i32(base + 0x68) {
                break;
            }
        }
    }
    map_destruct(e, base + 0xc4);
    destruct_array(e, base, (0xb8, 0xbc, 0xc0), 8);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(base + 0xa8))
    );
    map_destruct(e, base + 0x9c);
    destruct_array(e, base, (0x80, 0x84, 0x88), 8);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(base + 0x70))
    );
    destruct_array(e, base, (0x64, 0x68, 0x6c), 4);
    map_destruct(e, base + 0x58);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(base + 0x48))
    );
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(base + 0x38))
    );
    map_destruct(e, base + 0x2c);
    map_destruct(e, base + 0x20);
    map_destruct(e, base + 0x14);
    destruct_array(e, base, (8, 0xc, 0x10), 0x18);
    e.mem.set_u32(base, BASE_VTABLE);
}
