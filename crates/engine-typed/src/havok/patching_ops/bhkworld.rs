use super::layouts::BhkWorld;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REFERENCE_OWNER_NOTIFY: u32 = 0x0055_33f0;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
fn clear_pointers(e: &mut Engine, array: u32, count: u32) {
    e.call(MEMSET, &args![array, 0u32, count.wrapping_mul(4)]);
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + SCOPE_WORD);
    e.mem.set_u32(tls + SCOPE_WORD, 0x10);
    (tls, saved)
}
fn free_array_buffer(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, bytes: u32) {
    if capacity_word & 0x8000_0000 == 0 {
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}
fn hk_world(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_GET_HK_WORLD, &[]).u32()
}
fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}
const MEMSET: u32 = 0x00ec_61c0;
const SCOPE_WORD: u32 = 0x2b4;
const SLOT_GET_HK_WORLD: u32 = 0x94;
// Typed from 00c68750
pub fn scaled_broad_phase_shift_scales_the_input_with_a_zero_w(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    input: Ptr,
) {
    let scale = e.global::<f32>(0x0126_77d8);
    let x = e.mem.f32(input.addr()) * scale;
    let y = e.mem.f32(input.addr() + 4) * scale;
    let z = scale * e.mem.f32(input.addr() + 8);
    e.with_stack(16, |e, vector| {
        e.mem.set_f32(vector.addr(), x);
        e.mem.set_f32(vector.addr() + 4, y);
        e.mem.set_f32(vector.addr() + 8, z);
        e.mem.set_f32(vector.addr() + 12, 0.0);
        typed_call!(
            FAMILY,
            0x00c6_6c00,
            crate::havok::dispatch_ops::bhkworld::bhk_world_shift_broad_phase(
                e,
                this.cast(),
                vector
            )
        );
    });
}

// Typed from 00c68900
pub fn scene_visit_marks_flags_calls_back_and_recurses_into_children(
    e: &mut Engine,
    object: Ptr,
    request: Ptr,
    callback: u32,
) {
    visit_scene_visit_marks_flags_calls_back_and_recurses_into_children(
        e, object, request, callback,
    )
}

fn visit_scene_visit_marks_flags_calls_back_and_recurses_into_children(
    e: &mut Engine,
    object: Ptr,
    request: Ptr,
    callback: u32,
) {
    if object.is_null() {
        return;
    }
    let holder = e.mem.u32(object.addr() + 0x1c);
    let found = if holder != 0 {
        e.vcall(holder, 0x38, &[]).u32()
    } else {
        0
    };
    if e.mem.u32(request.addr() + 8) == 0 {
        let flags = e.mem.u32(object.addr() + 0x30);
        e.mem.set_u32(object.addr() + 0x30, (flags & !0x10) | 6);
    }
    if found != 0 {
        e.call(callback, &args![found, request]);
    }
    if e.mem.u8(request.addr() + 4) != 0 {
        let node = e.vcall(object.addr(), 0xc, &[]).u32();
        if node != 0 {
            let mut index = 0;
            while index < e.mem.u16(node + 0xa6) as u32 {
                let children = e.mem.u32(node + 0xa0);
                let child = e.mem.u32(children + index * 4);
                visit_scene_visit_marks_flags_calls_back_and_recurses_into_children(
                    e,
                    Ptr::new(child),
                    request,
                    callback,
                );
                index += 1;
            }
        }
    }
}

// Typed from 00c68e90
pub fn request_callback_table_dispatches_by_kind(e: &mut Engine, object: Ptr, request: Ptr) {
    let kind = e.mem.u32(request.addr() + 8);
    let callback = e.mem.u32(kind.wrapping_mul(4).wrapping_add(0x011a_fe88));
    if callback != 0 {
        typed_call!(FAMILY,0x00c6_8900, crate::havok::patching_ops::bhkworld::scene_visit_marks_flags_calls_back_and_recurses_into_children(e, object, request, callback));
    }
}

// Typed from 00c6a620
pub fn notifies_and_stores_the_value(e: &mut Engine, this: Ptr, value: u32) {
    e.call(REFERENCE_OWNER_NOTIFY, &args![this, value]);
    e.mem.set_u32(this.addr() + 0x24, value);
}

// Typed from 00c6aac0
pub fn action_batch_flush_clamps_and_skips_without_a_world(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iActionBatchCount);
    if count == 0 {
        leave_scope(e, scope);
        return;
    }
    if count >= 100 {
        e.set(this, BhkWorld::iActionBatchCount, 100);
    }
    let world = hk_world(e, this.cast());
    if world == 0 {
        leave_scope(e, scope);
        return;
    }
    let mut index = 0;
    while index < e.get(this, BhkWorld::iActionBatchCount) {
        let array = e.get(this, BhkWorld::pActionBatch).addr();
        let action = e.mem.u32(array + index * 4);
        if action != 0 && e.mem.u32(action + 8) == 0 {
            e.with_stack(12, |e, entities| {
                let base = entities.addr();
                e.mem.set_u32(base, 0);
                e.mem.set_u32(base + 4, 0);
                e.mem.set_u32(base + 8, 0x8000_0000);
                e.vcall(action, 0x10, &args![entities]);
                let listed = e.mem.i32(base + 4);
                let data = e.mem.u32(base);
                let mut all_in_world = true;
                let mut entry = 0;
                while entry < listed && all_in_world {
                    let item = e.mem.u32(data + entry as u32 * 4);
                    all_in_world = e.mem.u32(item + 8) == world;
                    entry += 1;
                }
                if listed <= 0 || all_in_world {
                    let array = e.get(this, BhkWorld::pActionBatch).addr();
                    let action = e.mem.u32(array + index * 4);
                    typed_call!(
                        FAMILY,
                        0x00c9_7370,
                        crate::havok::hkpworld_i::add_action(e, Ptr::new(world), action)
                    );
                }
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                let capacity_word = e.mem.u32(base + 8);
                e.mem.set_u32(base + 4, 0);
                free_array_buffer(
                    e,
                    allocator,
                    data,
                    capacity_word,
                    (capacity_word & 0x3fff_ffff) * 4,
                );
            });
        }
        let array = e.get(this, BhkWorld::pActionBatch).addr();
        let action = e.mem.u32(array + index * 4);
        if action != 0 {
            e.call(HAVOK_RELEASE, &args![action]);
        }
        index += 1;
    }
    let array = e.get(this, BhkWorld::pActionBatch).addr();
    let count = e.get(this, BhkWorld::iActionBatchCount);
    clear_pointers(e, array, count);
    e.set(this, BhkWorld::iActionBatchCount, 0);
    leave_scope(e, scope);
}
