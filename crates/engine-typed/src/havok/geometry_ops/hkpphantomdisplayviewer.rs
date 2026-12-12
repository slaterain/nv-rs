use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DISPLAY_AABB_SIZE: u32 = 0x80;
const HANDLER_WORD_A: u32 = 0x0126_8ff0;
const HANDLER_WORD_B: u32 = 0x0126_8ff4;
const PROFILE_BEGIN_VIEWER: u32 = 0x010d_1c38;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn destroy_display_boxes(e: &mut Engine, first: u32, count: i32) {
    for index in 0..count.max(0) as u32 {
        e.vcall(
            first.wrapping_add(index * DISPLAY_AABB_SIZE),
            0,
            &args![0u32],
        );
    }
}
fn open_stack_array(
    e: &mut Engine,
    array: u32,
    count_at: u32,
    element_size: u32,
    shift: u32,
) -> i32 {
    let wanted = e.mem.u32(count_at);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let rounded = (wanted << shift).wrapping_add(0x7f) & 0xffff_ff80;
    let top = take_temporary_stack(e, rounded);
    e.mem.set_u32(array + 8, wanted | 0x8000_0000);
    let second_count = e.mem.i32(count_at);
    e.mem.set_u32(array, top);
    e.mem.set_u32(array + 0xc, top);
    let heap = allocator(e);
    let have = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if have < second_count {
        let capacity = grown_capacity(have, second_count);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                capacity,
                element_size as i32
            )
        );
    }
    second_count
}
fn grown_capacity(capacity: i32, wanted: i32) -> i32 {
    let doubled = capacity.wrapping_add(capacity);
    if wanted < doubled {
        doubled
    } else {
        wanted
    }
}
fn take_temporary_stack(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(router, top.wrapping_add(bytes));
    top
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
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d667b0
pub fn hkp_phantom_display_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, step: Ptr) {
    let listener = this.addr();
    let step = step.addr();
    profile_record(e, PROFILE_BEGIN_VIEWER);
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        let boxes = frame + 0x20;
        let pointers = frame + 0x30;
        let extents = frame + 0x40;
        let count = open_stack_array(e, boxes, step + 0x114, DISPLAY_AABB_SIZE, 7);
        let old_size = e.mem.i32(boxes + 4);
        let mut display = e
            .mem
            .u32(boxes)
            .wrapping_add((old_size as u32).wrapping_mul(DISPLAY_AABB_SIZE));
        for _ in 0..count.wrapping_sub(old_size).max(0) {
            if display != 0 {
                typed_call!(
                    FAMILY,
                    0x00de_1210,
                    crate::havok::sdk::hkdisplayaabb::hk_display_aabb_construct(
                        e,
                        Ptr::new(display)
                    )
                );
            }
            display = display.wrapping_add(DISPLAY_AABB_SIZE);
        }
        e.mem.set_i32(boxes + 4, count);
        let count = open_stack_array(e, pointers, step + 0x114, 4, 2);
        e.mem.set_i32(pointers + 4, count);
        let mut index = 0u32;
        let mut offset = 0u32;
        if e.mem.i32(step + 0x114) > 0 {
            loop {
                let phantoms = e.mem.u32(step + 0x110);
                let phantom = e.mem.u32(phantoms + index * 4);
                e.vcall(phantom, 0x18, &args![extents]);
                let data = e.mem.u32(boxes);
                typed_call!(
                    FAMILY,
                    0x00de_1170,
                    crate::havok::sdk::hkdisplayaabb::hk_display_aabb_set_extents(
                        e,
                        Ptr::new(data.wrapping_add(offset)),
                        Ptr::new(extents),
                        Ptr::new(extents + 0x10)
                    )
                );
                let data = e.mem.u32(boxes);
                let list = e.mem.u32(pointers);
                e.mem.set_u32(list + index * 4, data.wrapping_add(offset));
                index += 1;
                offset = offset.wrapping_add(DISPLAY_AABB_SIZE);
                if index as i32 >= e.mem.i32(step + 0x114) {
                    break;
                }
            }
        }
        let handler = e.mem.u32(listener.wrapping_sub(0x14));
        let word_a: u32 = e.global(HANDLER_WORD_A);
        let word_b: u32 = e.global(HANDLER_WORD_B);
        e.vcall(handler, 0x38, &args![pointers, word_b, 0u32, word_a]);
        // The pointer array goes back.
        let saved = e.mem.u32(pointers + 0xc);
        if saved == e.mem.u32(pointers) {
            e.mem.set_u32(pointers + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        let heap = allocator(e);
        let capacity = e.mem.u32(pointers + 8);
        e.mem.set_u32(pointers + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(pointers);
            e.vcall(
                heap,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        e.mem.set_u32(pointers, 0);
        e.mem.set_u32(pointers + 8, 0x8000_0000);
        // The display boxes go back.
        let first = e.mem.u32(boxes);
        if e.mem.u32(boxes + 0xc) == first {
            let size = e.mem.i32(boxes + 4);
            destroy_display_boxes(e, first, size);
            e.mem.set_u32(boxes + 4, 0);
        }
        let saved = e.mem.u32(boxes + 0xc);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        let heap = allocator(e);
        let size = e.mem.i32(boxes + 4);
        let first = e.mem.u32(boxes);
        destroy_display_boxes(e, first, size);
        let capacity = e.mem.u32(boxes + 8);
        e.mem.set_u32(boxes + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(boxes);
            e.vcall(heap, 0x10, &args![data, (capacity & 0x3fff_ffff) << 7]);
        }
        // Everything the listener shows is brought up to date.
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(listener + 8) {
            let list = e.mem.u32(listener + 4);
            let shown = e.mem.u32(list + index * 4);
            let handler = e.mem.u32(listener.wrapping_sub(0x14));
            let word_a: u32 = e.global(HANDLER_WORD_A);
            let owner = e.mem.u32(shown + 0x18);
            e.vcall(handler, 0x10, &args![owner, shown + 0x10, word_a]);
            index += 1;
        }
    });
    profile_record(e, PROFILE_END);
}
