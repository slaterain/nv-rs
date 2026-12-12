use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPIER_COPY_OBJECT: u32 = 0x00e0_4920;
const COPIER_DESTRUCT: u32 = 0x00e0_3160;
const LAYOUT_CONSTRUCT_FROM_RULES: u32 = 0x00dc_1680;
const LAYOUT_RULES: u32 = 0x011b_7b88;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_DESTRUCT: u32 = 0x00a2_9680;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const MEM_CPY: u32 = 0x00cb_1260;
// Typed from 00dc12c0
pub fn copy_some_objects(
    e: &mut Engine,
    indices: Ptr,
    objects: Ptr,
    offsets: Ptr,
    sink: Ptr,
) -> u32 {
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let layout_one = f;
        let layout_two = f + 4;
        let pair_value = f + 8;
        let pair_key = f + 0xc;
        let bytes = f + 0x10;
        let map = f + 0x1c;
        let stream = f + 0x28;
        let copier = f + 0x34;
        let relocations = f + 0x4c;
        e.mem.set_u32(bytes, 0);
        e.mem.set_u32(bytes + 4, 0);
        e.mem.set_u32(bytes + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00cc_0630, crate::havok::service_ops::hkostream::hk_ostream_constructor_ov2(e, Ptr::new(stream), Ptr::new(bytes)));
        for array in 0..4u32 {
            let at = relocations + 0xc * array;
            e.mem.set_u32(at, 0);
            e.mem.set_u32(at + 4, 0);
            e.mem.set_u32(at + 8, 0x8000_0000);
        }
        e.mem.set_u32(relocations + 0x30, 0);
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
        let mut index = 0i32;
        while index < e.mem.i32(indices.addr() + 4) {
            let ray = e.mem.u32(
                e.mem
                    .u32(indices.addr())
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let offset = ray.wrapping_mul(8);
            let record = e.mem.u32(objects.addr()).wrapping_add(offset);
            e.call(
                LAYOUT_CONSTRUCT_FROM_RULES,
                &args![layout_one, LAYOUT_RULES],
            );
            e.call(
                LAYOUT_CONSTRUCT_FROM_RULES,
                &args![layout_two, LAYOUT_RULES],
            );
            typed_call!(FAMILY,0x00dc_1040, crate::havok::dispatch_ops::hkversionutil::the_copier_constructor_passes_a_zero_word_and_stores_its_vtable(e, Ptr::new(copier), layout_two, layout_one))
                .cast::<()>();
            let written = e.mem.u32(offsets.addr()).wrapping_add(offset);
            let previous = e.mem.u32(written + 4);
            let size = e.mem.u32(bytes + 4);
            e.mem.set_u32(written, size);
            let object = e.mem.u32(record);
            e.mem.set_u32(pair_value, size);
            e.mem.set_u32(pair_key, object);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.call(MAP_INSERT, &args![map, allocator, object, size]);
            let writer = e.mem.u32(stream + 8);
            let class = e.mem.u32(record + 4);
            e.call(
                COPIER_COPY_OBJECT,
                &args![copier, object, class, writer, previous, relocations],
            );
            e.call(COPIER_DESTRUCT, &args![copier]);
            index += 1;
        }
        let total = e.mem.u32(bytes + 4);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let mut block = 0u32;
        if total != 0 {
            block = e.vcall(allocator, 4, &args![total]).u32();
            e.vcall(sink.addr(), 0x10, &args![block, e.mem.u32(bytes + 4), 5u32]);
            let data = e.mem.u32(bytes);
            e.call(MEM_CPY, &args![block, data, e.mem.u32(bytes + 4)]);
            let mut index = 0i32;
            while index < e.mem.i32(indices.addr() + 4) {
                let ray = e.mem.u32(
                    e.mem
                        .u32(indices.addr())
                        .wrapping_add((index as u32).wrapping_mul(4)),
                );
                let slot = e.mem.u32(offsets.addr()).wrapping_add(ray.wrapping_mul(8));
                let moved = e.mem.u32(slot).wrapping_add(block);
                e.mem.set_u32(slot, moved);
                index += 1;
            }
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(relocations + 4) {
                let entry = e.mem.u32(relocations).wrapping_add(8 * index);
                let value = e.mem.u32(entry + 4).wrapping_add(block);
                let position = e.mem.u32(entry);
                e.mem.set_u32(block.wrapping_add(position), value);
                index += 1;
            }
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(relocations + 0x10) {
                let entry = e.mem.u32(relocations + 0xc).wrapping_add(0x10 * index);
                let first = e.mem.u32(entry);
                let second = e.mem.u32(entry + 4);
                e.vcall(sink.addr(), 0x14, &args![second, first.wrapping_add(block)]);
                index += 1;
            }
        }
        let map_allocator = if total != 0 {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.u32(router + 0x10)
        } else {
            allocator
        };
        e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, map_allocator]);
        e.call(MAP_DESTRUCT, &args![map]);
        typed_call!(FAMILY,0x00e0_28e0, crate::havok::service_ops::hkrelocationinfo::hk_relocation_info_destructor(e, Ptr::new(relocations)));
        typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(bytes + 8);
        e.mem.set_u32(bytes + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(bytes);
            e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
        }
        block
    })
}
